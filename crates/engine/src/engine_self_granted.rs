//! Resolution-created abilities belong to exact recipients, not printed definitions.
use super::ability_world::CharacteristicWorld;
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum SelfGrantedAbilityKind {
    /// A self-granted base-power setter is layer7b, not a CDA (CR604.3a).
    ControllerHandPower,
    /// Self-granted layer7b setter for both axes, using current controlled lands.
    ControllerLandStats,
    /// Source-owned layer7c bonus, counting current controlled artifacts.
    ControllerArtifactBonus,
    /// Source-independent granted attack requirement while this exact permanent remains.
    AttacksEachCombat,
    /// This creature's controller may assign its combat damage as though it were unblocked.
    CombatDamageAsUnblocked,
    /// Replace this permanent's departure from the battlefield with exile.
    ExileOnLeavingBattlefield,
    /// Replace this exact permanent’s move from battlefield to graveyard with exile.
    ExileOnDeath,
    /// This permanent has first strike on its current controller's turn.
    OwnTurnFirstStrike,
    /// Other creatures controlled by the current controller of this exact permanent.
    OtherControlledCreatureKeywords(Keywords),
    /// A resolved static ability allowing the current controller to play lands
    /// from their graveyard while this exact permanent retains the grant.
    PlayLandFromGraveyard,
    /// Each acquired instance increases the current controller's land allowance.
    AdditionalLandPlays(u16),
    /// A static ability granting controlled permanents one of these tap mana colors.
    ControlledPermanentTapMana { kinds: u16, colors: u8 },
    /// A real immutable activated template, independently acquired per grant.
    Activated { ability: u16 },
    /// Equip and the static bonus granted by the same Equipment form.
    EquipAndBoost {
        equip: u16,
        power: i32,
        toughness: i32,
    },
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SelfGrantedAbilityKind {
    pub(super) fn controlled_tap_mana(self) -> Option<(u16, ManaProduction)> {
        match self {
            Self::ControlledPermanentTapMana { kinds, colors } => Some((
                kinds,
                ManaProduction::Choice {
                    mask: colors,
                    amount: 1,
                },
            )),
            _ => None,
        }
    }

    pub(super) fn activation(self) -> Option<u16> {
        match self {
            Self::Activated { ability } => Some(ability),
            Self::EquipAndBoost { equip, .. } => Some(equip),
            _ => None,
        }
    }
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
pub(super) fn owned_bytes(rows: &Option<Box<Vec<Row>>>) -> usize {
    rows.as_ref().map_or(0, |rows| {
        std::mem::size_of::<Vec<Row>>() + rows.len() * std::mem::size_of::<Row>()
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn grant_target_activation(&mut self, item: &SpellView, ability: u16) {
        let definition = item.trigger_definition();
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
                    self.grant_recipient_ability(
                        recipient,
                        definition,
                        SelfGrantedAbilityKind::Activated { ability },
                        timestamp,
                        Some(self.state.turn),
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
        creatures_only: bool,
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
                    && (!creatures_only || world.kinds(id) & 1 != 0)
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
        let kind = SelfGrantedAbilityKind::Activated { ability };
        for recipient in recipients {
            self.grant_recipient_ability(
                recipient,
                definition,
                kind,
                timestamp,
                Some(self.state.turn),
            );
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
                && !definition.self_granted_activation_template(ability)
                && !definition.grants_activation(ability)
                && !definition.legacy_subtype_mana_activation(ability),
            "target activation grant requires an ordinary printed activation"
        );
        self.record_recipient_ability(
            recipient,
            definition,
            SelfGrantedAbilityKind::Activated { ability },
            timestamp,
            Some(self.state.turn),
        );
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
        self.record_recipient_ability(recipient, definition, kind, timestamp, expires_turn);
    }
    fn record_recipient_ability(
        &mut self,
        recipient: ObjectRef,
        definition: Card,
        kind: SelfGrantedAbilityKind,
        timestamp: u64,
        expires_turn: Option<u32>,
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
                        | SelfGrantedAbilityKind::ExileOnLeavingBattlefield
                        | SelfGrantedAbilityKind::ExileOnDeath
                ) {
                    None
                } else {
                    Some(timestamp)
                },
                expires_turn,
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
            .map(|(index, row)| (row.effect_timestamp.unwrap(), index))
            .collect();
        indices.sort_unstable();
        // CR613.7a: retain relative static-effect order without reacquiring any ability.
        for (_, index) in indices {
            let timestamp = self.next_role_timestamp();
            self.state.self_granted_abilities.as_mut().unwrap()[index].effect_timestamp =
                Some(timestamp);
        }
    }
    pub(super) fn forget_self_grants(&mut self, event: &ZoneChange) {
        if !event.moved {
            return;
        }
        if let Some(rows) = &mut self.state.self_granted_abilities {
            rows.retain(|row| row.recipient != event.before.reference);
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
