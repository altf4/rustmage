//! Resolution-created abilities belong to exact recipients, not printed definitions.
use super::ability_world::CharacteristicWorld;
use super::*;

pub use rustmage_card_types::engine::SelfGrantedAbilityKind;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct SourceControlDuration {
    pub source: ObjectRef,
    pub controller: Player,
}

impl SourceControlDuration {
    pub(super) fn active<W: CharacteristicWorld + ?Sized>(self, world: &W) -> bool {
        let source = world.object(self.source.card);
        source.zone == Zone::Battlefield
            && source.controller == self.controller
            && world.reference(self.source.card) == self.source
    }
}

#[derive(Clone, Copy)]
pub(super) enum Recipients {
    Permanents,
    Creatures,
    AttackingCreatures,
}

#[derive(Clone, Copy)]
enum GrantDuration {
    Incarnation,
    UntilCleanup(u32),
    UntilNextTurn(Player),
    WhileSourceControlled(SourceControlDuration),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Row {
    pub recipient: ObjectRef,
    pub granting_card: Card,
    pub kind: SelfGrantedAbilityKind,
    pub timestamp: u64,
    /// Generated static-effect chronology, independent of ability acquisition.
    pub effect_timestamp: Option<u64>,
    pub expires_turn: Option<u32>,
    pub expires_at_next_turn_of: Option<Player>,
    pub source_control: Option<SourceControlDuration>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct SelfGrantedAbilityView {
    pub recipient: ObjectRef,
    pub granting_card: Card,
    pub kind: SelfGrantedAbilityKind,
    pub timestamp: u64,
    /// Generated static-effect chronology, independent of ability acquisition.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effect_timestamp: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_turn: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at_next_turn_of: Option<Player>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_control: Option<SourceControlDuration>,
    pub available: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Row {
    pub(super) fn tap_mana_grant<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        id: CardId,
    ) -> Option<ability_order::GrantedManaAbility> {
        let (kinds, production) = self.kind.controlled_tap_mana()?;
        let source = world.object(self.recipient.card);
        let recipient = world.object(id);
        (source.zone == Zone::Battlefield
            && world.reference(self.recipient.card) == self.recipient
            && self
                .expires_turn
                .is_none_or(|turn| turn == world.game().state.turn)
            && recipient.zone == Zone::Battlefield
            && recipient.controller == source.controller
            && world.kinds(id) & kinds != 0)
            .then_some(ability_order::GrantedManaAbility {
                source: self.recipient,
                production,
                sacrifice: false,
                subtype_derived: false,
                origin: None,
            })
    }
}

// Preserve the optional cold-state allocation used by State.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[allow(clippy::box_collection)]
pub(super) fn owned_bytes(rows: &Option<Box<legality_work::Rows<Row>>>) -> usize {
    rows.as_ref().map_or(0, |rows| {
        std::mem::size_of::<Vec<Row>>() + rows.len() * std::mem::size_of::<Row>()
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn grant_target_activation(
        &mut self,
        item: &SpellView,
        ability: u16,
        while_source_controlled: bool,
    ) {
        let definition = item.trigger_definition();
        let duration = if while_source_controlled {
            let Some(source) = item.source else {
                return;
            };
            let condition = SourceControlDuration {
                source: source.object,
                controller: item.controller,
            };
            if !condition.active(self) {
                return;
            }
            assert!(definition.self_granted_activation_template(ability));
            GrantDuration::WhileSourceControlled(condition)
        } else {
            GrantDuration::UntilCleanup(self.state.turn)
        };
        let mut timestamp = None;
        for (index, &target) in item.targets.iter().enumerate() {
            if let (Target::Card(id), Some(recipient)) = (target.target, target.object)
                && self.on_battlefield(id)
                && self.same_target_object(target)
                && !item.targets[..index]
                    .iter()
                    .any(|earlier| earlier.object == Some(recipient))
            {
                let timestamp = *timestamp.get_or_insert_with(|| self.next_role_timestamp());
                if definition.self_granted_activation_template(ability) {
                    self.record_recipient_ability(
                        recipient,
                        definition,
                        SelfGrantedAbilityKind::Activated { ability },
                        timestamp,
                        duration,
                    );
                } else {
                    self.grant_printed_activation(recipient, definition, ability, timestamp);
                }
            }
        }
    }

    pub(super) fn grant_controlled_permanent_activation(
        &mut self,
        item: &SpellView,
        ability: u16,
        subtype: Option<&str>,
        colors: Option<crate::cards::ColorCount>,
        scope: Recipients,
        until_next_turn: bool,
    ) {
        // CR611.2c: lock in the complete group before changing any abilities.
        let world = self.characteristic_query();
        let recipients: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(index, object)| {
                let id = index as CardId;
                (object.zone == Zone::Battlefield
                    && object.controller == item.controller
                    && (matches!(scope, Recipients::Permanents) || world.kinds(id) & 1 != 0)
                    && (!matches!(scope, Recipients::AttackingCreatures) || world.attacking(id))
                    && colors.is_none_or(|count| count.matches(world.colors(id)))
                    && subtype
                        .is_none_or(|kind| world.subtypes(id).has(world.definition(id), kind)))
                .then(|| self.object_ref(id))
            })
            .collect();
        if recipients.is_empty() {
            return;
        }
        let definition = item.trigger_definition();
        let timestamp = self.next_role_timestamp();
        assert!(definition.self_granted_activation_template(ability));
        let kind = SelfGrantedAbilityKind::Activated { ability };
        let duration = if until_next_turn {
            GrantDuration::UntilNextTurn(item.controller)
        } else {
            GrantDuration::UntilCleanup(self.state.turn)
        };
        for recipient in recipients {
            self.record_recipient_ability(recipient, definition, kind, timestamp, duration);
        }
    }

    pub(super) fn grant_printed_activation(
        &mut self,
        recipient: ObjectRef,
        definition: Card,
        ability: u16,
        timestamp: u64,
    ) {
        assert!(
            usize::from(ability) < definition.activations().len()
                && !definition.activation_is_template(ability),
            "target activation grant requires an ordinary printed activation"
        );
        self.record_recipient_ability(
            recipient,
            definition,
            SelfGrantedAbilityKind::Activated { ability },
            timestamp,
            GrantDuration::UntilCleanup(self.state.turn),
        );
    }

    pub(super) fn has_recipient_grant(&self, id: CardId, kind: SelfGrantedAbilityKind) -> bool {
        self.state
            .self_granted_abilities
            .as_ref()
            .is_some_and(|rows| {
                rows.iter().any(|row| {
                    row.recipient.card == id
                        && row.kind == kind
                        && row.expires_turn.is_none_or(|turn| turn == self.state.turn)
                        && self
                            .characteristic_query()
                            .self_grant_available(row.recipient, row.timestamp)
                })
            })
    }
    pub(super) fn grant_self_ability(&mut self, item: &SpellView, kind: SelfGrantedAbilityKind) {
        let Some(source) = item.source else {
            return;
        };
        if !self.on_battlefield(source.object.card)
            || self.object_ref(source.object.card) != source.object
        {
            return;
        }
        let timestamp = self.next_role_timestamp();
        self.grant_self_ability_at(item, kind, timestamp);
    }
    pub(super) fn grant_permanent_self_ability(
        &mut self,
        item: &SpellView,
        kind: SelfGrantedAbilityKind,
    ) {
        let Some(source) = item.source else {
            return;
        };
        if !self.on_battlefield(source.object.card)
            || self.object_ref(source.object.card) != source.object
        {
            return;
        }
        let timestamp = self.next_role_timestamp();
        self.grant_self_ability_with_expiry(item, kind, timestamp, None);
    }
    /// One resolving continuous effect may bestow animation and an ability at
    /// the same timestamp; callers supply that effect's already allocated time.
    pub(super) fn grant_self_ability_at(
        &mut self,
        item: &SpellView,
        kind: SelfGrantedAbilityKind,
        timestamp: u64,
    ) {
        self.grant_self_ability_with_expiry(item, kind, timestamp, Some(self.state.turn));
    }
    fn grant_self_ability_with_expiry(
        &mut self,
        item: &SpellView,
        kind: SelfGrantedAbilityKind,
        timestamp: u64,
        expires_turn: Option<u32>,
    ) {
        let Some(source) = item.source else {
            return;
        };
        self.grant_recipient_ability(
            source.object,
            item.trigger_definition(),
            kind,
            timestamp,
            expires_turn,
        );
    }
    pub(super) fn grant_recipient_ability(
        &mut self,
        recipient: ObjectRef,
        definition: Card,
        kind: SelfGrantedAbilityKind,
        timestamp: u64,
        expires_turn: Option<u32>,
    ) {
        if !self.on_battlefield(recipient.card) || self.object_ref(recipient.card) != recipient {
            return;
        }
        if let Some(ability) = kind.activation() {
            assert!(definition.self_granted_activation_template(ability));
        }
        let duration = expires_turn.map_or(GrantDuration::Incarnation, GrantDuration::UntilCleanup);
        self.record_recipient_ability(recipient, definition, kind, timestamp, duration);
    }
    fn record_recipient_ability(
        &mut self,
        recipient: ObjectRef,
        definition: Card,
        kind: SelfGrantedAbilityKind,
        timestamp: u64,
        duration: GrantDuration,
    ) {
        if let Some(ability) = kind.activation() {
            let rules = definition.activation(ability);
            // The recipient can have a zone-restricted ability on the battlefield.
            // Activation checks use its printed source zone, and a move ends this grant.
            assert!(
                !definition.power_up_abilities().contains(&ability),
                "unsupported granted power-up lifecycle"
            );
            if matches!(kind, SelfGrantedAbilityKind::EquipAndBoost { .. }) {
                assert!(
                    rules.is_equip(),
                    "Equipment form requires an equip template"
                );
            }
        }
        let (expires_turn, expires_at_next_turn_of, source_control) = match duration {
            GrantDuration::Incarnation => (None, None, None),
            GrantDuration::UntilCleanup(turn) => (Some(turn), None, None),
            GrantDuration::UntilNextTurn(player) => (None, Some(player), None),
            GrantDuration::WhileSourceControlled(condition) => (None, None, Some(condition)),
        };
        self.state
            .self_granted_abilities
            .get_or_insert_default()
            .push(Row {
                recipient,
                granting_card: definition,
                kind,
                timestamp,
                effect_timestamp: if matches!(
                    kind,
                    SelfGrantedAbilityKind::Activated { .. }
                        | SelfGrantedAbilityKind::AttacksEachCombat
                        | SelfGrantedAbilityKind::CombatDamageAsUnblocked
                        | SelfGrantedAbilityKind::Intimidate
                        | SelfGrantedAbilityKind::ExileOnLeavingBattlefield
                        | SelfGrantedAbilityKind::ExileOnDeath
                ) {
                    None
                } else {
                    Some(timestamp)
                },
                expires_turn,
                expires_at_next_turn_of,
                source_control,
            });
    }
    pub(super) fn retimestamp_self_granted_statics(&mut self, source: ObjectRef) {
        let Some(rows) = &self.state.self_granted_abilities else {
            return;
        };
        let mut indices: Vec<_> = rows
            .iter()
            .enumerate()
            .filter(|(_, row)| row.recipient == source && row.effect_timestamp.is_some())
            .map(|(index, row)| (row.effect_timestamp.or_rollback("effect timestamp"), index))
            .collect();
        linear::order(&mut indices, |&(time, _)| u128::from(time));
        // CR613.7a: retain relative static-effect order without reacquiring any ability.
        for (_, index) in indices {
            let timestamp = self.next_role_timestamp();
            self.state
                .self_granted_abilities
                .as_mut()
                .or_rollback("self granted abilities")[index]
                .effect_timestamp = Some(timestamp);
        }
    }
    pub(super) fn forget_self_grants(&mut self, event: &ZoneChange) {
        if !event.moved {
            return;
        }
        if let Some(rows) = &mut self.state.self_granted_abilities {
            let departed = event.before.reference;
            rows.retain(|row| {
                row.recipient != departed
                    && row
                        .source_control
                        .is_none_or(|condition| condition.source != departed)
            });
            if rows.is_empty() {
                self.state.self_granted_abilities = None;
            }
        }
    }
    pub(super) fn expire_source_control_grants(&mut self, sources: &[ObjectRef]) {
        if let Some(rows) = &mut self.state.self_granted_abilities {
            let sources = linear::IdSet::objects(sources);
            rows.retain(|row| {
                row.source_control.is_none_or(|condition| {
                    !sources.contains(linear::identity(Some(condition.source)))
                })
            });
            if rows.is_empty() {
                self.state.self_granted_abilities = None;
            }
        }
    }
    pub(super) fn expire_next_turn_self_grants(&mut self, player: Player) {
        if let Some(rows) = &mut self.state.self_granted_abilities {
            rows.retain(|row| row.expires_at_next_turn_of != Some(player));
            if rows.is_empty() {
                self.state.self_granted_abilities = None;
            }
        }
    }

    pub(super) fn self_granted_ability_views(&self) -> Option<Vec<SelfGrantedAbilityView>> {
        let rows = self.state.self_granted_abilities.as_ref()?;
        let query = self.characteristic_query();
        Some(
            rows.iter()
                .map(|row| SelfGrantedAbilityView {
                    recipient: row.recipient,
                    granting_card: row.granting_card,
                    kind: row.kind,
                    timestamp: row.timestamp,
                    effect_timestamp: row.effect_timestamp,
                    expires_turn: row.expires_turn,
                    expires_at_next_turn_of: row.expires_at_next_turn_of,
                    source_control: row.source_control,
                    available: row.expires_turn.is_none_or(|turn| turn == self.state.turn)
                        && query.self_grant_available(row.recipient, row.timestamp),
                })
                .collect(),
        )
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl<W: CharacteristicWorld + ?Sized> characteristic_query::CharacteristicQuery<'_, W> {
    pub(super) fn self_granted_equipment_bonus(&self, id: CardId) -> Stats {
        let mut stats = Stats::default();
        let Some(rows) = &self.game().state.self_granted_abilities else {
            return stats;
        };
        let target = self.reference(id);
        for row in rows.iter() {
            let SelfGrantedAbilityKind::EquipAndBoost {
                power, toughness, ..
            } = row.kind
            else {
                continue;
            };
            if self.attachment_link(row.recipient, target)
                && self.kinds(row.recipient.card) & 1 == 0
                && self.is_equipment(row.recipient.card)
                && self.kinds(id) & 1 != 0
                && row
                    .expires_turn
                    .is_none_or(|turn| turn == self.game().state.turn)
                && self.self_grant_available(row.recipient, row.timestamp)
            {
                stats += Stats {
                    power: i128::from(power),
                    toughness: i128::from(toughness),
                };
            }
        }
        stats
    }

    pub(super) fn self_granted_artifact_bonus(&self, id: CardId) -> Stats {
        let Some(rows) = &self.game().state.self_granted_abilities else {
            return Stats::default();
        };
        let recipient = self.reference(id);
        let count = rows
            .iter()
            .filter(|row| {
                row.recipient == recipient
                    && row.kind == SelfGrantedAbilityKind::ControllerArtifactBonus
                    && row
                        .expires_turn
                        .is_none_or(|turn| turn == self.game().state.turn)
                    && self.self_grant_available(recipient, row.timestamp)
            })
            .count();
        if count == 0 {
            return Stats::default();
        }
        let controller = self.object(id).controller;
        let artifacts = (0..self.game().state.objects.len())
            .filter(|&id| {
                let id = id as CardId;
                let object = self.object(id);
                object.zone == Zone::Battlefield
                    && object.controller == controller
                    && self.kinds(id) & 16 != 0
            })
            .count() as i128;
        let bonus = artifacts
            .checked_mul(count as i128)
            .capacity("self-granted artifact bonus exhausted");
        Stats {
            power: bonus,
            toughness: bonus,
        }
    }
}
