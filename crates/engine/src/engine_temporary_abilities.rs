//! Sparse exact-incarnation grants reuse static programs and owned trigger packets.
use super::*;

fn reads_departure_mana_value(program: &[Instruction]) -> bool {
    linear::reads_amount(program, |value| {
        matches!(value, AmountValue::DepartureManaValue)
    })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct TemporaryAbilityView {
    pub recipient: ObjectRef,
    /// Historical spell/ability source; departure never revokes the grant.
    pub grantor: ObjectRef,
    pub granting_card: Card,
    pub ability: u16,
    pub grantor_controller: Player,
    pub expires_turn: u32,
    pub permanent: bool,
    /// Only this spell or land can carry the grant into its next incarnation.
    #[serde(skip)]
    pub(super) follow_entry: bool,
    pub timestamp: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<u64>,
}

impl TemporaryAbilityView {
    pub(super) fn context(self) -> AttachmentTriggerView {
        AttachmentTriggerView {
            grantor: self.grantor,
            granting_card: self.granting_card,
            recipient: self.recipient,
            defender: None,
            static_origin: None,
            granted: true,
            origin: self.origin,
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn grant_source_permanent_trigger(
        &mut self,
        item: &SpellView,
        ability: u16,
        timestamp: u64,
    ) {
        let Some(source) = item.source else {
            return;
        };
        self.grant_permanent_triggers(item, source.object, &[ability], timestamp);
    }

    pub(super) fn grant_permanent_triggers(
        &mut self,
        item: &SpellView,
        recipient: ObjectRef,
        abilities: &[u16],
        timestamp: u64,
    ) {
        let Some(source) = item.source else {
            return;
        };
        let granting_card = item.trigger_definition();
        let turn = self.state.turn;
        self.state
            .temporary_abilities
            .get_or_insert_default()
            .extend(abilities.iter().map(|&ability| {
                assert!(
                    granting_card.triggers()[usize::from(ability)]
                        .condition
                        .is_granted()
                );
                TemporaryAbilityView {
                    recipient,
                    grantor: source.object,
                    granting_card,
                    ability,
                    grantor_controller: item.controller,
                    expires_turn: turn,
                    permanent: true,
                    follow_entry: false,
                    timestamp,
                    origin: Some(timestamp),
                }
            }));
    }
    pub(super) fn grant_trigger_to_entering_object(
        &mut self,
        recipient: ObjectRef,
        grantor: ObjectRef,
        definition: Card,
        grantor_controller: Player,
        ability: u16,
    ) {
        assert!(
            definition.triggers()[usize::from(ability)]
                .condition
                .is_granted()
        );
        let timestamp = self.next_role_timestamp();
        self.state
            .temporary_abilities
            .get_or_insert_default()
            .push(TemporaryAbilityView {
                recipient,
                grantor,
                granting_card: definition,
                grantor_controller,
                ability,
                expires_turn: self.state.turn,
                permanent: true,
                follow_entry: true,
                timestamp,
                origin: Some(timestamp),
            });
    }

    pub(super) fn continue_entering_trigger_grants(
        &mut self,
        before: ObjectRef,
        after: ObjectRef,
        destination: Zone,
    ) {
        let Some(grants) = &mut self.state.temporary_abilities else {
            return;
        };
        grants.retain_mut(|grant| {
            if grant.recipient != before || !grant.follow_entry {
                return true;
            }
            if destination != Zone::Battlefield {
                return false;
            }
            grant.recipient = after;
            grant.follow_entry = false;
            true
        });
        if grants.is_empty() {
            self.state.temporary_abilities = None;
        }
    }

    /// A resolved self-tap trigger is a real acquired ability. It observes the
    /// same completed tap event as printed triggers and keeps its own timestamp.
    pub(super) fn temporary_self_tap_triggers(&mut self, recipient: ObjectRef) {
        let Some(rows) = &self.state.temporary_abilities else {
            return;
        };
        let matching: Vec<_> = rows
            .iter()
            .copied()
            .filter(|grant| {
                grant.recipient == recipient
                    && (grant.permanent || grant.expires_turn == self.state.turn)
                    && grant.granting_card.triggers()[usize::from(grant.ability)]
                        .condition
                        .event()
                        == TriggerCondition::SelfBecomesTapped
            })
            .collect();
        if matching.is_empty() {
            return;
        }
        let source = self.object_view(recipient.card);
        for grant in matching {
            if source.grant_available(
                grant.grantor,
                grant.granting_card,
                grant.ability,
                Some(grant.timestamp),
            ) {
                self.queue_trigger_from(
                    &source,
                    usize::from(grant.ability),
                    Some(Box::new(grant.context())),
                );
            }
        }
    }
    /// Each stored grant identifies one ability. Scanning its definition's whole
    /// trigger array would duplicate independent grants from the same card.
    pub(super) fn temporary_cast_triggers(
        &mut self,
        caster: Player,
        card: Card,
        stack: Option<usize>,
        spell_traits: programs::SpellCastTraits,
    ) {
        let Some(rows) = self.state.temporary_abilities.as_ref() else {
            return;
        };
        let rows = rows.to_vec();
        let event = stack.and_then(|index| self.state.stack[index].actual_cast_event());
        let owner = event
            .as_ref()
            .map(|e| self.state.objects[e.object.card as usize].owner);
        let origin = stack
            .and_then(|index| self.state.stack[index].cast)
            .map(|cast| (cast.origin, owner == Some(caster)));
        for grant in rows {
            if !(grant.permanent || grant.expires_turn == self.state.turn)
                || !self.on_battlefield(grant.recipient.card)
                || self.object_ref(grant.recipient.card) != grant.recipient
            {
                continue;
            }
            let ability = grant.granting_card.triggers()[usize::from(grant.ability)];
            let TriggerCondition::SpellCast {
                relation,
                filter,
                ordinal,
            } = ability.condition.event()
            else {
                continue;
            };
            let source = self.object_view(grant.recipient.card);
            let related = match relation {
                CastRelation::You => source.controller == caster,
                CastRelation::Opponent => source.controller != caster,
                CastRelation::Any => true,
            };
            if !related
                || !ability.condition.matches_play_origin(origin)
                || !source.grant_available(
                    grant.grantor,
                    grant.granting_card,
                    grant.ability,
                    Some(grant.timestamp),
                )
                || ordinal
                    .is_some_and(|n| n != self.state.players[caster.index()].spells_cast_this_turn)
                || !self.cast_payment_condition(
                    ability.condition,
                    source.reference,
                    event.as_ref(),
                    None,
                    None,
                    false,
                )
                || (ability.condition.requires_opponents_turn()
                    && self.state.active == source.controller)
                || !self.cast_filter_matches_value(
                    owner,
                    filter,
                    card,
                    event.map_or_else(|| card.fixed_mana_value(), |e| e.mana_value),
                    caster,
                    &source,
                    stack.map_or(&[][..], |i| self.state.stack[i].targets.as_slice()),
                    spell_traits,
                )
            {
                continue;
            }
            let context = Box::new(AttachmentTriggerView {
                grantor: grant.grantor,
                granting_card: grant.granting_card,
                recipient: grant.recipient,
                defender: None,
                static_origin: None,
                granted: true,
                origin: grant.origin,
            });
            if self.queue_trigger_from(&source, usize::from(grant.ability), Some(context)) {
                let chosen_x = stack.and_then(|i| self.state.stack[i].x);
                let objects = stack.map_or_else(Vec::new, |i| {
                    self.cast_semantic_targets(
                        self.state.stack[i]
                            .source
                            .map(|s| self.state.objects[s.id as usize].owner),
                        filter,
                        card,
                        event.map_or_else(|| card.fixed_mana_value(), |e| e.mana_value),
                        caster,
                        &source,
                        &self.state.stack[i].targets,
                        spell_traits,
                    )
                });
                let item = self.state.pending_trigger_mut();
                item.refer_objects(objects);
                item.x = chosen_x;
                item.cast_event = event.map(Box::new);
            }
        }
    }
    pub(super) fn grant_temporary_ability(&mut self, item: &SpellView, ability: u16) {
        let ids = item
            .targets
            .iter()
            .filter(|&&bound| self.same_target_object(bound))
            .filter_map(|bound| {
                if let Target::Card(id) = bound.target {
                    self.on_battlefield(id).then_some(id)
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        self.grant_temporary_ability_to(item, ability, &ids);
    }
    pub(super) fn grant_temporary_ability_to(
        &mut self,
        item: &SpellView,
        ability: u16,
        ids: &[CardId],
    ) {
        if item.source.is_none() {
            return;
        }
        assert!(
            item.trigger_definition().triggers()[usize::from(ability)]
                .condition
                .is_granted()
        );
        let timestamp = self.next_role_timestamp();
        for &id in ids {
            self.record_temporary_trigger(item, ability, self.object_ref(id), timestamp);
        }
    }

    pub(super) fn record_temporary_trigger(
        &mut self,
        item: &SpellView,
        ability: u16,
        recipient: ObjectRef,
        timestamp: u64,
    ) {
        let grant = TemporaryAbilityView {
            recipient,
            grantor: item
                .source
                .or_rollback("temporary trigger has a source")
                .object,
            granting_card: item.trigger_definition(),
            ability,
            grantor_controller: item.controller,
            expires_turn: self.state.turn,
            permanent: false,
            follow_entry: false,
            timestamp,
            origin: Some(timestamp),
        };
        self.state
            .temporary_abilities
            .get_or_insert_default()
            .push(grant);
    }
    /// Preserve each active grant's exact recipient, slot and timestamp.
    pub(super) fn temporary_damage_trigger_sources(
        &self,
        matches: impl Fn(TriggerCondition) -> bool,
    ) -> Vec<(ObjectView, AttachmentTriggerView, usize)> {
        self.state
            .temporary_abilities
            .iter()
            .flat_map(|rows| rows.iter())
            .filter_map(|grant| {
                let index = usize::from(grant.ability);
                let condition = grant.granting_card.triggers()[index].condition.event();
                if !matches(condition)
                    || (!grant.permanent && grant.expires_turn != self.state.turn)
                    || !self.on_battlefield(grant.recipient.card)
                    || self.object_ref(grant.recipient.card) != grant.recipient
                {
                    return None;
                }
                let recipient = self.object_view(grant.recipient.card);
                recipient
                    .grant_available(
                        grant.grantor,
                        grant.granting_card,
                        grant.ability,
                        Some(grant.timestamp),
                    )
                    .then(|| (recipient, grant.context(), index))
            })
            .collect()
    }

    pub(super) fn has_temporary_trigger(
        &self,
        context: &AttachmentTriggerView,
        ability: u16,
    ) -> bool {
        self.state
            .temporary_abilities
            .as_deref()
            .is_some_and(|rows| {
                rows.iter().any(|row| {
                    row.ability == ability
                        && row.recipient == context.recipient
                        && row.grantor == context.grantor
                        && row.granting_card == context.granting_card
                        && row.origin == context.origin
                        && (row.permanent || row.expires_turn == self.state.turn)
                })
            })
    }

    pub(super) fn temporary_entry_triggers(
        &mut self,
        event: &ZoneChange,
        entered: &ObjectView,
        entry_rules: entry_batch_triggers::EntryTriggerRules,
    ) {
        let land_entry = entered.kinds & 2 != 0;
        // These are the two origins that can carry an exact grant through entry.
        let can_inherit_grant = matches!(event.before.zone, Zone::Stack | Zone::Graveyard);
        if !land_entry && !can_inherit_grant {
            return;
        }
        let grants: Vec<_> = self
            .state
            .temporary_abilities
            .as_deref()
            .into_iter()
            .flatten()
            .copied()
            .filter(|grant| {
                if !grant.permanent && grant.expires_turn != self.state.turn {
                    return false;
                }
                match grant.granting_card.triggers()[usize::from(grant.ability)]
                    .condition
                    .event()
                {
                    TriggerCondition::SelfEnters => {
                        can_inherit_grant && grant.recipient == entered.reference
                    }
                    TriggerCondition::LandEntersYou => {
                        land_entry
                            && self.on_battlefield(grant.recipient.card)
                            && self.object_ref(grant.recipient.card) == grant.recipient
                            && self.state.objects[grant.recipient.card as usize].controller
                                == entered.controller
                    }
                    _ => false,
                }
            })
            .collect();
        for grant in grants {
            let source = self.object_view(grant.recipient.card);
            if entry_rules.suppresses_source(&source)
                || !source.grant_available(
                    grant.grantor,
                    grant.granting_card,
                    grant.ability,
                    Some(grant.timestamp),
                )
            {
                continue;
            }
            if self.queue_zone_trigger_from(
                &source,
                usize::from(grant.ability),
                event,
                Some(Box::new(grant.context())),
            ) {
                self.add_entry_trigger_multiplicity(
                    &source,
                    std::slice::from_ref(&entered.reference),
                );
                let packet = self.state.pending_trigger_mut();
                packet.entering_object = Some(entered.reference);
                if source.reference == entered.reference {
                    packet.cast_event = event.cast_event.clone();
                }
            }
        }
    }
    pub(super) fn temporary_attack_triggers(
        &mut self,
        actor: Player,
        declared: &[AttackDeclaration],
    ) {
        let grants = self
            .state
            .temporary_abilities
            .as_deref()
            .into_iter()
            .flatten()
            .copied()
            .filter_map(|grant| {
                if !(grant.permanent || grant.expires_turn == self.state.turn)
                    || !self.on_battlefield(grant.recipient.card)
                    || self.object_ref(grant.recipient.card) != grant.recipient
                    || self.state.objects[grant.recipient.card as usize].controller != actor
                {
                    return None;
                }
                let attack = declared
                    .iter()
                    .find(|attack| attack.card == grant.recipient.card)?;
                let event = grant.granting_card.triggers()[usize::from(grant.ability)]
                    .condition
                    .event();
                match event {
                    TriggerCondition::SelfAttacks
                    | TriggerCondition::SelfAttacksDefendingPlayer => {}
                    TriggerCondition::SelfAttacksBattle
                        if self.is_battle_defender(attack.defender) => {}
                    _ => return None,
                }
                Some((grant, self.defending_player_for_attack(attack.defender)))
            })
            .collect::<Vec<_>>();
        for (grant, defender) in grants {
            let source = self.object_view(grant.recipient.card);
            if !source.grant_available(
                grant.grantor,
                grant.granting_card,
                grant.ability,
                Some(grant.timestamp),
            ) {
                continue;
            }
            self.queue_attack_trigger_from(
                &source,
                usize::from(grant.ability),
                Some(Box::new(AttachmentTriggerView {
                    grantor: grant.grantor,
                    granting_card: grant.granting_card,
                    recipient: grant.recipient,
                    defender: Some(defender),
                    static_origin: None,
                    granted: true,
                    origin: grant.origin,
                })),
            );
        }
    }
    pub(super) fn temporary_step_triggers(&mut self, step: Step) {
        let Some(rows) = &self.state.temporary_abilities else {
            return;
        };
        let matching: Vec<_> = rows
            .iter()
            .copied()
            .filter(|grant| {
                let object = &self.state.objects[grant.recipient.card as usize];
                (grant.permanent || grant.expires_turn == self.state.turn)
                    && object.zone == Zone::Battlefield
                    && self.object_ref(grant.recipient.card) == grant.recipient
                    && self.step_event_matches(
                        grant.granting_card.triggers()[usize::from(grant.ability)].condition,
                        step,
                        object.controller,
                    )
            })
            .collect();
        for grant in matching {
            let source = self.object_view(grant.recipient.card);
            if source.grant_available(
                grant.grantor,
                grant.granting_card,
                grant.ability,
                Some(grant.timestamp),
            ) {
                self.queue_trigger_from(
                    &source,
                    usize::from(grant.ability),
                    Some(Box::new(grant.context())),
                );
            }
        }
    }

    pub(super) fn granted_departure_mana_value(&self, before: &ObjectView) -> u64 {
        let needs_mana_value = self.state.temporary_abilities.as_ref().is_some_and(|rows| {
            rows.iter().any(|grant| {
                grant.recipient == before.reference
                    && (grant.permanent || grant.expires_turn == self.state.turn)
                    && reads_departure_mana_value(
                        grant.granting_card.triggers()[usize::from(grant.ability)].program,
                    )
                    && before.grant_available(
                        grant.grantor,
                        grant.granting_card,
                        grant.ability,
                        Some(grant.timestamp),
                    )
            })
        });
        if needs_mana_value {
            self.object_mana_value(before.id)
        } else {
            0
        }
    }

    pub(super) fn temporary_departure_triggers(&mut self, event: &ZoneChange) {
        if event.before.zone != Zone::Battlefield || !event.moved {
            return;
        }
        let Some(rows) = &self.state.temporary_abilities else {
            return;
        };
        let matching: Vec<_> = rows
            .iter()
            .copied()
            .filter(|grant| {
                grant.recipient == event.before.reference
                    && (grant.permanent || grant.expires_turn == self.state.turn)
                    && event.before.grant_available(
                        grant.grantor,
                        grant.granting_card,
                        grant.ability,
                        Some(grant.timestamp),
                    )
            })
            .collect();
        for grant in matching {
            let ability = grant.granting_card.triggers()[usize::from(grant.ability)];
            let return_death = match ability.condition.event() {
                TriggerCondition::SelfLeaves => None,
                TriggerCondition::BattlefieldDeparture(rule)
                    if rule.subject == crate::cards::DepartureSubject::SelfOnly
                        && rule.matches(&event.before, event) =>
                {
                    None
                }
                TriggerCondition::SelfDies if event.destination == Zone::Graveyard => None,
                TriggerCondition::ReturnDeath(filter)
                    if event.destination == Zone::Graveyard
                        && self.return_death_matches(filter, &event.before, event) =>
                {
                    Some(filter)
                }
                _ => continue,
            };
            if !self.queue_zone_trigger_from(
                &event.before,
                usize::from(grant.ability),
                event,
                Some(Box::new(grant.context())),
            ) {
                continue;
            }
            let captured = self.capture_token_entry_departure_facts(event, ability.program);
            if let Some(filter) = return_death {
                self.capture_return_death(event, filter);
            } else if !captured && reads_departure_mana_value(ability.program) {
                self.state
                    .pending_trigger_mut()
                    .set_event_object(EventObjectView {
                        object: event.before.reference,
                        facts: EventObjectFacts::DepartureManaValue(
                            event.granted_departure_mana_value,
                        ),
                        semantic_objects: None,
                        conniver_creature: None,
                        subtype_lki: None,
                    });
            }
        }
        // Dispatch before erasing the exact old incarnation, including each
        // member of a simultaneous departure batch. Other recipients survive.
        if let Some(grants) = &mut self.state.temporary_abilities {
            grants.retain(|grant| grant.recipient != event.before.reference);
        }
        if self
            .state
            .temporary_abilities
            .as_ref()
            .is_some_and(|grants| grants.is_empty())
        {
            self.state.temporary_abilities = None;
        }
    }
    pub(super) fn return_granted_source(
        &mut self,
        item: &SpellView,
        counter: Option<(CounterKind, u64)>,
        role: Option<Card>,
        tapped: bool,
    ) {
        let moves: Vec<_> = self
            .departed_source_in_graveyard(item)
            .filter_map(|id| {
                let kinds = self.state.objects[id as usize].card.kind_mask();
                // An instant or sorcery that was face down stays in the graveyard.
                if kinds & (4 | 8) != 0
                    || !PermanentType::ALL
                        .into_iter()
                        .any(|kind| kind.mask() & kinds != 0)
                {
                    return None;
                }
                let mut movement = self.granted_return_move(id, tapped);
                movement.effect_counter = counter;
                movement.role_after = role.map(|token| (token, item.controller));
                Some(movement)
            })
            .collect();
        if !moves.is_empty() {
            self.stage_entries(moves, None);
        }
    }
    pub(super) fn granted_source_entry(&self, item: &SpellView) -> Option<entries::EntryMove> {
        let expected = item.target_source();
        let object = self.state.objects.get(expected.card as usize)?;
        if object.zone != Zone::Graveyard || self.object_ref(expected.card) != expected {
            return None;
        }
        Some(self.granted_return_move(expected.card, true))
    }
    fn granted_return_move(&self, id: CardId, tapped: bool) -> entries::EntryMove {
        let mut movement = self.entry_move(id, Zone::Battlefield, tapped);
        movement.controller = movement.before.owner;
        movement
    }
    pub(super) fn temporary_ability_bytes(&self) -> usize {
        self.state.temporary_abilities.as_ref().map_or(0, |grants| {
            std::mem::size_of::<Vec<TemporaryAbilityView>>()
                + grants.len() * std::mem::size_of::<TemporaryAbilityView>()
        })
    }
}
