//! Exact declaration facts support turn-duration counts and opt-in combat guards.
//! Live attackers and creatures put onto the battlefield attacking do not count.
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DeclaredAttackHistoryView {
    pub object: ObjectRef,
    pub player: Player,
    /// Only queried public subtypes that were true at the declaration event.
    pub subtypes: Vec<&'static str>,
    /// Complete public characteristics, including declarations before an observer enters.
    pub definition: Card,
    pub granted_subtypes: GrantedSubtypes,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct DeclaredAttackRow {
    view: DeclaredAttackHistoryView,
    attacked_player: Option<Player>,
    attacked_battle: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct DeclaredAttackHistory {
    queried: Vec<&'static str>,
    rows: Vec<DeclaredAttackRow>,
    combat_start: usize,
    /// Actual player and planeswalker controller seats attacked by each player this turn.
    player_or_planeswalker_defenders: [u8; 2],
}

impl DeclaredAttackHistory {
    fn combat_rows(&self) -> &[DeclaredAttackRow] {
        &self.rows[self.combat_start..]
    }

    pub(super) fn combat_view(&self) -> Option<Vec<DeclaredAttackHistoryView>> {
        (!self.queried.is_empty()).then(|| {
            self.combat_rows()
                .iter()
                .map(|row| row.view.clone())
                .collect()
        })
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn collect(condition: TriggerCondition, result: &mut Vec<&'static str>) {
    fn guard(guard: StepGuard, result: &mut Vec<&'static str>) {
        if let StepGuard::DeclaredAttackSubtypesAll(types) = guard {
            for &typ in types {
                if !result.contains(&typ) {
                    result.push(typ);
                }
            }
        }
    }
    match condition {
        TriggerCondition::AtStep { guard: value, .. } => guard(value, result),
        TriggerCondition::When {
            guard: value,
            event,
        }
        | TriggerCondition::InterveningIf {
            guard: value,
            event,
        } => {
            guard(value, result);
            collect(*event, result);
        }
        TriggerCondition::InZone { event, .. }
        | TriggerCondition::Granted(event)
        | TriggerCondition::OncePerTurn(event)
        | TriggerCondition::OncePerIncarnation(event)
        | TriggerCondition::DuringOpponentsTurn(event)
        | TriggerCondition::CastFromHand(event)
        | TriggerCondition::CastFromExile(event)
        | TriggerCondition::CastFromOwnGraveyard(event)
        | TriggerCondition::PlayFromOutsideOwnHand(event)
        | TriggerCondition::TreasureManaSpent(event)
        | TriggerCondition::SnowManaMatchingSpellColor(event)
        | TriggerCondition::ManaSpent { event, .. }
        | TriggerCondition::CreatureManaSpent { event, .. } => collect(*event, result),
        _ => (),
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn record_declared_attack_history(
        &mut self,
        player: Player,
        declared: &[AttackDeclaration],
    ) {
        if declared.is_empty() {
            return;
        }
        let mut queried = self
            .state
            .declared_attack_history
            .as_ref()
            .map_or_else(Vec::new, |h| h.queried.clone());
        // Public definitions opt in even when currently suppressed: restoration
        // during the combat must not query newly changed live characteristics.
        for (id, object) in self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(_, o)| o.zone == Zone::Battlefield)
        {
            let id = id as CardId;
            let acquired =
                borrowed_activations::chosen_trigger_donor(self, id).map(|grant| grant.definition);
            for (_, ability) in granted_abilities::trigger_templates(
                object.card,
                acquired,
                copied_triggers::templates(self, id),
            ) {
                collect(ability.condition, &mut queried);
            }
        }
        for grant in self
            .state
            .temporary_abilities
            .as_deref()
            .into_iter()
            .flatten()
        {
            if self.on_battlefield(grant.recipient.card)
                && self.object_ref(grant.recipient.card) == grant.recipient
                && (grant.permanent || grant.expires_turn == self.state.turn)
            {
                collect(
                    grant.granting_card.triggers()[usize::from(grant.ability)].condition,
                    &mut queried,
                );
            }
        }
        let mut defenders = 0;
        let rows = declared
            .iter()
            .map(|attack| {
                if let Some(defender) = attack
                    .defender
                    .and_then(|d| self.player_or_planeswalker_defender(d))
                {
                    defenders |= 1 << defender.index();
                }
                DeclaredAttackRow {
                    view: DeclaredAttackHistoryView {
                        object: self.object_ref(attack.card),
                        player,
                        subtypes: queried
                            .iter()
                            .copied()
                            .filter(|typ| self.has_subtype(attack.card, typ))
                            .collect(),
                        definition: self.state.objects[attack.card as usize].card,
                        granted_subtypes: self.granted_subtypes(attack.card),
                    },
                    attacked_player: match attack.defender {
                        Some(CombatDefender::Player(player)) => Some(player),
                        _ => None,
                    },
                    attacked_battle: self.is_battle_defender(attack.defender),
                }
            })
            .collect::<Vec<_>>();
        let history = self.state.declared_attack_history.get_or_insert_with(|| {
            Box::new(DeclaredAttackHistory {
                queried: Vec::new(),
                rows: Vec::new(),
                combat_start: 0,
                player_or_planeswalker_defenders: [0; 2],
            })
        });
        history.queried = queried;
        history.rows.extend(rows);
        history.player_or_planeswalker_defenders[player.index()] |= defenders;
    }

    pub(super) fn attacked_player_or_planeswalker_controllers(&self, actor: Player) -> u8 {
        self.state
            .declared_attack_history
            .as_ref()
            .map_or(0, |history| {
                history.player_or_planeswalker_defenders[actor.index()]
            })
    }
    pub(super) fn finish_declared_attack_combat(&mut self) {
        if let Some(history) = &mut self.state.declared_attack_history {
            history.combat_start = history.rows.len();
            history.queried.clear();
        }
    }
    pub(super) fn declared_attackers_this_turn(&self, player: Player) -> usize {
        self.state
            .declared_attack_history
            .as_ref()
            .map_or(0, |history| {
                history
                    .rows
                    .iter()
                    .filter(|row| row.view.player == player)
                    .count()
            })
    }

    pub(super) fn declared_subtype_attackers(&self, player: Player, subtype: &str) -> usize {
        self.distinct_declared_attackers(player, Some(subtype))
    }

    pub(super) fn distinct_declared_attackers(
        &self,
        player: Player,
        subtype: Option<&str>,
    ) -> usize {
        let Some(history) = &self.state.declared_attack_history else {
            return 0;
        };
        let matches = |row: &DeclaredAttackRow| {
            row.view.player == player
                && subtype.is_none_or(|typ| row.view.granted_subtypes.has(row.view.definition, typ))
        };
        history
            .rows
            .iter()
            .enumerate()
            .filter(|(index, row)| {
                matches(row)
                    && !history.rows[..*index].iter().any(|previous| {
                        previous.view.object == row.view.object && matches(previous)
                    })
            })
            .count()
    }
    pub(super) fn declared_attack_this_combat(&self, object: ObjectRef) -> bool {
        self.state
            .declared_attack_history
            .as_ref()
            .is_some_and(|history| {
                history
                    .combat_rows()
                    .iter()
                    .any(|row| row.view.object == object)
            })
    }

    pub(super) fn declared_attack_against_battle_this_turn(&self, object: ObjectRef) -> bool {
        self.state
            .declared_attack_history
            .as_ref()
            .is_some_and(|history| {
                history
                    .rows
                    .iter()
                    .any(|row| row.view.object == object && row.attacked_battle)
            })
    }

    pub(super) fn source_attack_declarations_this_turn(&self, object: ObjectRef) -> usize {
        self.state
            .declared_attack_history
            .as_ref()
            .map_or(0, |history| {
                history
                    .rows
                    .iter()
                    .filter(|row| row.view.object == object)
                    .count()
            })
    }

    pub(super) fn players_attacked_by_source(&self, object: ObjectRef) -> u8 {
        self.state
            .declared_attack_history
            .as_ref()
            .map_or(0, |history| {
                history
                    .rows
                    .iter()
                    .filter(|row| row.view.object == object)
                    .filter_map(|row| row.attacked_player)
                    .fold(0, |mask, player| mask | (1 << player.index()))
            })
    }

    pub(super) fn declared_attack_subtypes_all(&self, player: Player, subtypes: &[&str]) -> bool {
        // Combat guards inspect only the subtypes registered at declaration.
        // Turn-long counts use the full frozen type information separately.
        subtypes.iter().all(|wanted| {
            self.state
                .declared_attack_history
                .as_ref()
                .is_some_and(|h| {
                    h.combat_rows()
                        .iter()
                        .any(|row| row.view.player == player && row.view.subtypes.contains(wanted))
                })
        })
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn owned_bytes(rows: &Option<Box<DeclaredAttackHistory>>) -> usize {
    rows.as_ref().map_or(0, |history| {
        std::mem::size_of::<DeclaredAttackHistory>()
            + history.queried.len() * std::mem::size_of::<&str>()
            + history
                .rows
                .iter()
                .map(|row| {
                    std::mem::size_of::<DeclaredAttackRow>()
                        + row.view.subtypes.len() * std::mem::size_of::<&str>()
                })
                .sum::<usize>()
    })
}
