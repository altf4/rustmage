//! Resolution-created continuous effects with exact, irreversible source durations.
use super::ability_world::CharacteristicWorld;
use super::*;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub enum SourceLinkedEffectKind {
    RemoveAbilities,
    /// Replace types and abilities with those of a Treasure while the source remains.
    Treasure,
    /// The recipient alone anchors the Treasure type and ability replacement.
    TreasureForIncarnation,
    /// Source-independent Treasure form and mana grant for the exact returned permanent.
    ReturnedTreasure,
    /// Type replacement and blue mana grant, ending at the captured controller's next turn.
    LandUntilControllerNextTurn,
    /// Source-independent removal lasting until cleanup.
    RemoveAbilitiesUntilEndOfTurn,
    /// Source-independent removal ending at the captured controller's next actual turn.
    RemoveAbilitiesUntilNextTurn,
    /// Lose all land subtypes and abilities, then gain a colorless mana ability.
    BlankLandWhileBlighted,
    GrantHexproof,
    GrantKeywordsWhileSourceControlled(Keywords),
    /// Independent land grant, ending when the captured exile incarnation is cast.
    GrantTwoColorlessUntilSourceCast,
    GrantLandManaUntilCleanup {
        colors: u8,
    },
    /// Independent choice of one mana, ending on the same exact exile cast.
    GrantManaChoiceUntilSourceCast {
        colors: u8,
    },
    PreventDamageBy,
    PreventPermanentCounters,
    /// Uses the source as the permanent lifetime anchor for the player recipient.
    PreventPlayerCounters(Player),
    PreventUntap,
    PreventControllerUntapWhileSourceControlled,
    /// The recipient cannot phase in while the resolving controller controls the source.
    PreventPhaseIn,
    /// Source-independent prohibition ending at the recipient’s first untap.
    PreventActivationsUntilUntapped,
    PreventActivationsUntilNextTurn,
    PreventActivationsUntilCleanup,
    /// One extra instance of each trigger of this exact creature while the
    /// original source remains tapped; an untap ends the duration permanently.
    DoubleRecipientTriggersWhileSourceTapped,
    PreventControllerUntapWhileSourceTapped,
    Control,
    /// All three parts last until the source leaves, even across changes in its control.
    ControlWithoutAbilitiesOrCombat,
    /// The fixed resolving controller retains the recipient only while controlling the source.
    ControlWhileSourceControlled,
    /// One fixed resolving controller; losing source control ends both effects forever.
    ControlAndCombatLockWhileControlled,
    /// The recipient cannot attack or block while the caster controls the exact source.
    CombatLockWhileSourceControlled,
    /// Independent attack and block restriction until the captured controller's next turn.
    CombatLockUntilNextTurn,
    /// Only attacking is prohibited until the resolving controller's next turn.
    AttackLockUntilNextTurn,
    CombatLockUntilCleanup,
    AttackLockUntilCleanup,
    /// Exact player-qualified attack requirement until the captured controller's next turn.
    AttackPlayerUntilNextTurn,
    /// CR 701.15. One designation per recipient and goading player.
    Goad,
}
impl SourceLinkedEffectKind {
    pub(super) fn while_source_tapped(self) -> bool {
        matches!(
            self,
            Self::DoubleRecipientTriggersWhileSourceTapped
                | Self::PreventControllerUntapWhileSourceTapped
        )
    }
    pub(super) fn removes_abilities(self) -> bool {
        matches!(
            self,
            Self::RemoveAbilities
                | Self::ControlWithoutAbilitiesOrCombat
                | Self::Treasure
                | Self::TreasureForIncarnation
                | Self::RemoveAbilitiesUntilEndOfTurn
                | Self::RemoveAbilitiesUntilNextTurn
                | Self::BlankLandWhileBlighted
        )
    }
    pub(super) fn grants_treasure_mana(self) -> bool {
        matches!(
            self,
            Self::Treasure | Self::TreasureForIncarnation | Self::ReturnedTreasure
        )
    }

    pub(super) fn land_tap_production(self) -> Option<ManaProduction> {
        match self {
            Self::LandUntilControllerNextTurn => Some(ManaProduction::Fixed([0, 1, 0, 0, 0, 0])),
            Self::GrantTwoColorlessUntilSourceCast => {
                Some(ManaProduction::Fixed([0, 0, 0, 0, 0, 2]))
            }
            Self::GrantLandManaUntilCleanup { colors }
            | Self::GrantManaChoiceUntilSourceCast { colors } => Some(ManaProduction::Choice {
                mask: colors,
                amount: 1,
            }),
            _ => None,
        }
    }

    fn ends_on_exile_cast(self) -> bool {
        matches!(
            self,
            Self::GrantTwoColorlessUntilSourceCast | Self::GrantManaChoiceUntilSourceCast { .. }
        )
    }
    pub(super) fn changes_control(self) -> bool {
        matches!(
            self,
            Self::Control
                | Self::ControlWithoutAbilitiesOrCombat
                | Self::ControlWhileSourceControlled
                | Self::ControlAndCombatLockWhileControlled
        )
    }

    pub(super) fn ends_on_source_control_loss(self) -> bool {
        matches!(
            self,
            Self::PreventUntap
                | Self::PreventControllerUntapWhileSourceControlled
                | Self::GrantKeywordsWhileSourceControlled(_)
                | Self::PreventPhaseIn
                | Self::ControlWhileSourceControlled
                | Self::ControlAndCombatLockWhileControlled
                | Self::CombatLockWhileSourceControlled
        )
    }

    fn tracks_source_presence(self) -> bool {
        matches!(
            self,
            Self::ControlWithoutAbilitiesOrCombat
                | Self::PreventPermanentCounters
                | Self::PreventPlayerCounters(_)
        )
    }

    fn survives_source_departure(self) -> bool {
        matches!(
            self,
            Self::ReturnedTreasure
                | Self::TreasureForIncarnation
                | Self::RemoveAbilitiesUntilEndOfTurn
                | Self::RemoveAbilitiesUntilNextTurn
                | Self::BlankLandWhileBlighted
                | Self::GrantLandManaUntilCleanup { .. }
                | Self::GrantTwoColorlessUntilSourceCast
                | Self::GrantManaChoiceUntilSourceCast { .. }
                | Self::PreventActivationsUntilUntapped
                | Self::PreventActivationsUntilNextTurn
                | Self::PreventActivationsUntilCleanup
                | Self::CombatLockUntilNextTurn
                | Self::AttackLockUntilNextTurn
                | Self::CombatLockUntilCleanup
                | Self::AttackLockUntilCleanup
                | Self::AttackPlayerUntilNextTurn
                | Self::Goad
        )
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct SourceLinkedEffectView {
    pub source: ObjectRef,
    pub recipient: ObjectRef,
    pub controller: Player,
    pub kind: SourceLinkedEffectKind,
    pub timestamp: u64,
}
/// Resolved prohibitions with the same source, recipient, and duration are identical.
type CounterProhibitionRows = BTreeMap<ObjectRef, SourceLinkedEffectView>;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum CounterProhibitionRecipient {
    Permanent(ObjectRef),
    Player(Player),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct CounterProhibitions {
    permanents: BTreeMap<ObjectRef, CounterProhibitionRows>,
    players: [CounterProhibitionRows; 2],
    recipients: BTreeMap<ObjectRef, BTreeSet<CounterProhibitionRecipient>>,
}

impl CounterProhibitions {
    fn insert(&mut self, row: SourceLinkedEffectView) {
        let (recipient, rows) = match row.kind {
            SourceLinkedEffectKind::PreventPermanentCounters => (
                CounterProhibitionRecipient::Permanent(row.recipient),
                self.permanents.entry(row.recipient).or_default(),
            ),
            SourceLinkedEffectKind::PreventPlayerCounters(player) => (
                CounterProhibitionRecipient::Player(player),
                &mut self.players[player.index()],
            ),
            _ => unreachable!("counter prohibition kind"),
        };
        rows.entry(row.source).or_insert(row);
        self.recipients
            .entry(row.source)
            .or_default()
            .insert(recipient);
    }

    fn forget_sources(&mut self, sources: &[ObjectRef]) {
        for source in sources {
            let Some(recipients) = self.recipients.remove(source) else {
                continue;
            };
            for recipient in recipients {
                legality_work::charge(1);
                match recipient {
                    CounterProhibitionRecipient::Permanent(object) => {
                        if let Some(rows) = self.permanents.get_mut(&object) {
                            rows.remove(source);
                            if rows.is_empty() {
                                self.permanents.remove(&object);
                            }
                        }
                    }
                    CounterProhibitionRecipient::Player(player) => {
                        self.players[player.index()].remove(source);
                    }
                }
            }
        }
    }

    fn forget_permanent(&mut self, object: ObjectRef) {
        if let Some(rows) = self.permanents.remove(&object) {
            for source in rows.keys() {
                legality_work::charge(1);
                if let Some(recipients) = self.recipients.get_mut(source) {
                    recipients.remove(&CounterProhibitionRecipient::Permanent(object));
                    if recipients.is_empty() {
                        self.recipients.remove(source);
                    }
                }
            }
        }
    }

    fn is_empty(&self) -> bool {
        self.recipients.is_empty()
    }

    fn rows(&self) -> impl Iterator<Item = &SourceLinkedEffectView> {
        self.permanents
            .values()
            .chain(&self.players)
            .flat_map(BTreeMap::values)
    }

    pub(super) fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.permanents.len() * std::mem::size_of::<(ObjectRef, CounterProhibitionRows)>()
            + self.recipients.len()
                * std::mem::size_of::<(ObjectRef, BTreeSet<CounterProhibitionRecipient>)>()
            + self.rows().count()
                * (std::mem::size_of::<(ObjectRef, SourceLinkedEffectView)>()
                    + std::mem::size_of::<CounterProhibitionRecipient>())
    }
}

fn any_counter_prohibition<W: CharacteristicWorld + ?Sized>(
    world: &W,
    rows: &CounterProhibitionRows,
) -> bool {
    rows.values().any(|row| {
        legality_work::charge(1);
        active(world, row)
    })
}

pub(super) fn permanent_counters_prohibited<W: CharacteristicWorld + ?Sized>(
    world: &W,
    recipient: ObjectRef,
) -> bool {
    world
        .roles()
        .and_then(|roles| roles.counter_prohibitions.as_ref())
        .and_then(|prohibitions| prohibitions.permanents.get(&recipient))
        .is_some_and(|rows| any_counter_prohibition(world, rows))
}

pub(super) fn player_counters_prohibited<W: CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
) -> bool {
    world
        .roles()
        .and_then(|roles| roles.counter_prohibitions.as_ref())
        .is_some_and(|prohibitions| {
            any_counter_prohibition(world, &prohibitions.players[player.index()])
        })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl roles::RoleState {
    pub(super) fn grant_returned_treasure(
        &mut self,
        recipient: ObjectRef,
        source: ObjectRef,
        controller: Player,
    ) {
        let timestamp = self.next_timestamp();
        self.source_linked_effects.push(SourceLinkedEffectView {
            source,
            recipient,
            controller,
            kind: SourceLinkedEffectKind::ReturnedTreasure,
            timestamp,
        });
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn active<W: CharacteristicWorld + ?Sized>(
    world: &W,
    row: &SourceLinkedEffectView,
) -> bool {
    (row.kind.survives_source_departure()
        || (world.object(row.source.card).zone == Zone::Battlefield
            && world.reference(row.source.card) == row.source))
        && (row.kind == SourceLinkedEffectKind::PreventDamageBy
            || ((world.object(row.recipient.card).zone == Zone::Battlefield
                || (matches!(
                    row.kind,
                    SourceLinkedEffectKind::PreventPhaseIn
                        | SourceLinkedEffectKind::ControlWhileSourceControlled
                ) && world.object(row.recipient.card).zone == Zone::PhasedOut))
                && world.reference(row.recipient.card) == row.recipient))
        && (!row.kind.ends_on_source_control_loss()
            || world.object(row.source.card).controller == row.controller)
        && (row.kind != SourceLinkedEffectKind::PreventActivationsUntilUntapped
            || world.object(row.recipient.card).tapped)
        && (!row.kind.while_source_tapped() || world.object(row.source.card).tapped)
        && (row.kind != SourceLinkedEffectKind::BlankLandWhileBlighted
            || world.counter_count(row.recipient.card, CounterKind::Blight) != 0)
}

fn blights(row: &SourceLinkedEffectView, recipient: ObjectRef) -> bool {
    row.recipient == recipient && row.kind == SourceLinkedEffectKind::BlankLandWhileBlighted
}

pub(super) fn blighted_land_expired<W: CharacteristicWorld + ?Sized>(
    world: &W,
    recipient: ObjectRef,
) -> bool {
    world.roles().is_some_and(|roles| {
        roles
            .source_linked_effects
            .iter()
            .any(|row| blights(row, recipient))
    }) && world.counter_count(recipient.card, CounterKind::Blight) == 0
}

impl roles::RoleState {
    pub(super) fn forget_blighted_land(&mut self, recipient: ObjectRef) {
        self.source_linked_effects
            .retain(|row| !blights(row, recipient));
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn resolve_source_linked_effect(
        &mut self,
        item: &SpellView,
        kind: SourceLinkedEffectKind,
    ) {
        self.resolve_source_linked_effect_to(item, kind, Subject::Targets);
    }

    pub(super) fn resolve_source_linked_effect_to(
        &mut self,
        item: &SpellView,
        kind: SourceLinkedEffectKind,
        subject: Subject,
    ) {
        let Some(source) = item.source else {
            return;
        };
        // CR 611.2b: an already-ended duration never starts.
        if kind.tracks_source_presence()
            && item
                .source_quantity_lki
                .as_ref()
                .is_some_and(|facts| facts.source_presence_lost == Some(true))
        {
            return;
        }
        if kind.ends_on_source_control_loss()
            && item
                .source_quantity_lki
                .as_ref()
                .is_some_and(|facts| facts.source_control_lost == Some(true))
        {
            return;
        }
        if !kind.survives_source_departure()
            && (!self.on_battlefield(source.object.card)
                || self.object_ref(source.object.card) != source.object
                || (kind.ends_on_source_control_loss()
                    && self.state.objects[source.object.card as usize].controller
                        != item.controller))
            || (kind.while_source_tapped()
                && (!self.state.objects[source.object.card as usize].tapped
                    || item
                        .source_quantity_lki
                        .as_ref()
                        .is_some_and(|facts| facts.source_tap_duration_ended == Some(true))))
        {
            return;
        }
        if kind == SourceLinkedEffectKind::PreventPermanentCounters {
            for player in self.program_players(PlayerSet::Targeted, item) {
                self.install_source_linked_effects(
                    source.object,
                    item.controller,
                    SourceLinkedEffectKind::PreventPlayerCounters(player),
                    vec![source.object],
                );
            }
        }
        let recipients: Vec<_> = if kind == SourceLinkedEffectKind::CombatLockWhileSourceControlled
        {
            self.captured_entry_result().into_iter().collect()
        } else {
            self.permanent_subjects(item, subject)
                .into_iter()
                .filter(|&id| {
                    self.on_battlefield(id)
                        && (kind != SourceLinkedEffectKind::BlankLandWhileBlighted
                            || self.counter_count(id, CounterKind::Blight) != 0)
                })
                .map(|id| self.object_ref(id))
                .collect()
        };
        self.install_source_linked_effects(source.object, item.controller, kind, recipients);
    }

    pub(super) fn detain_opposing_nonlands(&mut self, item: &SpellView, maximum: u64) {
        let Some(source) = item.source else {
            return;
        };
        let recipients: Vec<_> = {
            let query = self.characteristic_query();
            self.state
                .objects
                .iter()
                .enumerate()
                .filter_map(|(index, object)| {
                    let id = index as CardId;
                    (object.zone == Zone::Battlefield
                        && object.controller != item.controller
                        && query.kinds(id) & crate::cards::LAND_KIND == 0
                        && query.mana_value(id) <= maximum)
                        .then(|| query.reference(id))
                })
                .collect()
        };
        // Both restrictions refer to the same snapshot, even for permanents
        // that only become creatures after the ability resolves.
        self.install_source_linked_effects(
            source.object,
            item.controller,
            SourceLinkedEffectKind::CombatLockUntilNextTurn,
            recipients.clone(),
        );
        self.install_source_linked_effects(
            source.object,
            item.controller,
            SourceLinkedEffectKind::PreventActivationsUntilNextTurn,
            recipients,
        );
    }

    fn install_source_linked_effects(
        &mut self,
        source: ObjectRef,
        controller: Player,
        kind: SourceLinkedEffectKind,
        recipients: Vec<ObjectRef>,
    ) {
        if recipients.is_empty() {
            return;
        }
        if kind.changes_control() {
            for &recipient in &recipients {
                self.ensure_control_base(recipient);
            }
        }
        let keywords = match kind {
            SourceLinkedEffectKind::GrantHexproof => Keywords::HEXPROOF,
            SourceLinkedEffectKind::GrantKeywordsWhileSourceControlled(keys) => keys,
            _ => Keywords::NONE,
        };
        let prohibitions = ability_evaluation::KeywordProhibitions::for_grant(self, keywords);
        let timestamp = self.next_role_timestamp();
        let roles = self.state.roles.as_mut().or_rollback("active roles");
        for recipient in recipients {
            let mut kind = kind;
            if keywords != Keywords::NONE {
                let allowed = prohibitions.allowed(recipient.card, keywords);
                if allowed == Keywords::NONE {
                    continue;
                }
                if allowed != keywords {
                    kind = SourceLinkedEffectKind::GrantKeywordsWhileSourceControlled(allowed);
                }
            }
            // Repeated goads by the same player do not add requirements,
            // even if they come from different sources.
            if kind == SourceLinkedEffectKind::Goad
                && roles.source_linked_effects.iter().any(|row| {
                    row.kind == kind && row.recipient == recipient && row.controller == controller
                })
            {
                continue;
            }
            let row = SourceLinkedEffectView {
                source,
                recipient,
                controller,
                kind,
                timestamp,
            };
            if matches!(
                kind,
                SourceLinkedEffectKind::PreventPermanentCounters
                    | SourceLinkedEffectKind::PreventPlayerCounters(_)
            ) {
                Arc::make_mut(roles.counter_prohibitions.get_or_insert_default()).insert(row);
            } else {
                roles.source_linked_effects.push(row);
            }
        }
        if kind.changes_control() {
            self.refresh_controllers();
        } else {
            self.refresh_copy_grant_availability();
        }
    }
    pub(super) fn grant_land_mana_until_cleanup(&mut self, item: &SpellView, colors: u8) {
        let Some(source) = item.source else {
            return;
        };
        let query = self.characteristic_query();
        let recipients = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(id, o)| {
                o.zone == Zone::Battlefield
                    && o.controller == item.controller
                    && query.kinds(*id as CardId) & 2 != 0
            })
            .map(|(id, _)| self.object_ref(id as CardId))
            .collect();
        self.install_source_linked_effects(
            source.object,
            item.controller,
            SourceLinkedEffectKind::GrantLandManaUntilCleanup { colors },
            recipients,
        );
    }
    pub(super) fn grant_land_mana_until_paid_source_cast(
        &mut self,
        item: &SpellView,
        kind: SourceLinkedEffectKind,
    ) {
        debug_assert!(kind.ends_on_exile_cast());
        let Some(source_move) = item.source_move.as_ref() else {
            return;
        };
        // A replacement can change or prevent the exile event while the cost
        // remains paid (CR 118.11). The exact resulting incarnation anchors
        // the duration; exile permission is separately conditional below.
        if source_move.origin != Zone::Hand {
            return;
        }
        let source = source_move.after;
        if self
            .state
            .roles
            .as_ref()
            .is_some_and(|roles| roles.exile_grant_cast_history.contains(&source))
        {
            return;
        }
        let recipients: Vec<_> = self
            .permanent_subjects(item, Subject::Targets)
            .into_iter()
            .filter(|&id| self.on_battlefield(id) && self.current_kinds(id) & 2 != 0)
            .map(|id| self.object_ref(id))
            .collect();
        if recipients.is_empty() {
            return;
        }
        let timestamp = self.next_role_timestamp();
        for recipient in recipients {
            self.state
                .roles
                .get_or_insert_default()
                .source_linked_effects
                .push(SourceLinkedEffectView {
                    source,
                    recipient,
                    controller: item.controller,
                    kind,
                    timestamp,
                });
        }
        if let Some(permission) = self.grant_exile_play_permission_with_expiry(
            item.controller,
            source,
            None,
            ExilePlayExpiry::WhileExiled,
        ) {
            permission.cast_only = true;
        }
    }
    pub(super) fn expire_land_mana_on_exile_cast(&mut self, item: &SpellView) {
        if !item.cast.is_some_and(|cast| cast.origin == Zone::Exile) {
            return;
        }
        let Some(source) = item.source else {
            return;
        };
        let Some(generation) = source.object.generation.checked_sub(1) else {
            return;
        };
        let before = ObjectRef {
            card: source.object.card,
            generation,
        };
        // Retain the exact pre-cast incarnation even when an ability copy is
        // nested inside a continuation rather than directly on the stack.
        let rows = &mut self
            .state
            .roles
            .get_or_insert_default()
            .exile_grant_cast_history;
        if !rows.contains(&before) {
            rows.push(before);
        }
        if let Some(roles) = &mut self.state.roles {
            roles
                .source_linked_effects
                .retain(|row| !row.kind.ends_on_exile_cast() || row.source != before);
        }
    }
    /// Reclaim history only at a quiescent boundary where no retained spell
    /// packet or rollback can later recreate a pending hand ability.
    pub(super) fn prune_exile_grant_cast_history(&mut self) {
        if !self.state.stack.is_empty()
            || !self.state.pending_triggers.is_empty()
            || !self.state.ordering_triggers.is_empty()
            || self.state.resolving.is_some()
            || self.state.announcing.is_some()
            || self.state.mana_announcement_stack.is_some()
            || self.state.cast_rollback.is_some()
            || self.state.stack_copy_data.is_some()
            || self.state.delayed_target_events.is_some()
            || self.state.paradigm.is_some()
            || self.state.entry_batch.is_some()
            || self
                .state
                .zone_rules
                .as_ref()
                .is_some_and(|z| z.has_checkpoint())
            || self.state.sba_batch.is_some()
            || self.state.trigger_multiplicity.is_some()
            || self.state.resolution_free_casts.is_some()
            || self.state.miracle.is_some()
            || self.state.mobilize.is_some()
            || self.state.warp.is_some()
            || self
                .state
                .delayed_sacrifices
                .as_ref()
                .is_some_and(|rows| !rows.is_empty())
            || self.state.replacements.is_some()
            || self.state.linked_choices.is_some()
            || self
                .state
                .delayed_artifact_copies
                .as_ref()
                .is_some_and(|rows| !rows.is_empty())
            || self.state.combat_rules.as_ref().is_some_and(|rules| {
                !rules.turn_callbacks.is_empty()
                    || rules
                        .begin_combat_this_turn
                        .as_ref()
                        .is_some_and(|rows| !rows.is_empty())
            })
            || self
                .state
                .delayed_attack_this_turn
                .as_ref()
                .is_some_and(|rows| !rows.is_empty())
            || self
                .state
                .delayed_opponent_attack_until_next_turn
                .as_ref()
                .is_some_and(|rows| !rows.is_empty())
            || self
                .state
                .delayed_main_mana
                .as_ref()
                .is_some_and(|rows| !rows.is_empty())
            || self
                .state
                .delayed_upkeep_tokens
                .as_ref()
                .is_some_and(|rows| !rows.is_empty())
            || self
                .state
                .delayed_returns
                .as_ref()
                .is_some_and(|rows| !rows.is_empty())
            || self
                .state
                .earthbend_returns
                .as_ref()
                .is_some_and(|rows| !rows.is_empty())
            || self
                .state
                .manifest
                .as_ref()
                .is_some_and(|m| !m.deaths.is_empty())
        {
            return;
        }
        if let Some(roles) = &mut self.state.roles {
            roles.exile_grant_cast_history.clear();
        }
    }
    pub(super) fn remove_target_abilities_until_end_of_turn(&mut self, item: &SpellView) {
        let Some(source) = item.source else {
            return;
        };
        let recipients: Vec<_> = self
            .permanent_subjects(item, Subject::Targets)
            .into_iter()
            .filter(|&id| self.on_battlefield(id))
            .map(|id| self.object_ref(id))
            .collect();
        if recipients.is_empty() {
            return;
        }
        let timestamp = self.next_role_timestamp();
        let rows = &mut self
            .state
            .roles
            .as_mut()
            .or_rollback("active roles")
            .source_linked_effects;
        for recipient in recipients {
            rows.push(SourceLinkedEffectView {
                source: source.object,
                recipient,
                controller: item.controller,
                kind: SourceLinkedEffectKind::RemoveAbilitiesUntilEndOfTurn,
                timestamp,
            });
        }
        self.refresh_copy_grant_availability();
    }
    pub(super) fn expire_cleanup_source_effects(&mut self) {
        let changed = if let Some(roles) = &mut self.state.roles {
            let mut abilities_changed = false;
            roles.source_linked_effects.retain(|row| match row.kind {
                SourceLinkedEffectKind::GrantLandManaUntilCleanup { .. }
                | SourceLinkedEffectKind::RemoveAbilitiesUntilEndOfTurn => {
                    abilities_changed = true;
                    false
                }
                SourceLinkedEffectKind::CombatLockUntilCleanup
                | SourceLinkedEffectKind::AttackLockUntilCleanup
                | SourceLinkedEffectKind::PreventActivationsUntilCleanup => false,
                _ => true,
            });
            abilities_changed
        } else {
            false
        };
        if changed {
            self.refresh_copy_grant_availability();
        }
    }
    pub(super) fn prevent_target_activations_until_untapped(&mut self, item: &SpellView) {
        let Some(source) = item.source else { return };
        let recipients: Vec<_> = self
            .permanent_subjects(item, Subject::Targets)
            .into_iter()
            .filter(|&id| self.on_battlefield(id) && self.state.objects[id as usize].tapped)
            .map(|id| self.object_ref(id))
            .collect();
        if recipients.is_empty() {
            return;
        }
        let timestamp = self.next_role_timestamp();
        for recipient in recipients {
            self.state
                .roles
                .as_mut()
                .or_rollback("active roles")
                .source_linked_effects
                .push(SourceLinkedEffectView {
                    source: source.object,
                    recipient,
                    controller: item.controller,
                    kind: SourceLinkedEffectKind::PreventActivationsUntilUntapped,
                    timestamp,
                });
        }
    }

    pub(super) fn forget_untapped_source_effects(&mut self, untapped: &[ObjectRef]) {
        if let Some(state) = &mut self.state.roles {
            state.source_linked_effects.retain(|row| match row.kind {
                SourceLinkedEffectKind::PreventActivationsUntilUntapped => {
                    !untapped.contains(&row.recipient)
                }
                kind if kind.while_source_tapped() => !untapped.contains(&row.source),
                _ => true,
            });
            state.animations.retain(|row| {
                row.while_source_tapped
                    .is_none_or(|source| !untapped.contains(&source))
            });
        }
    }
    pub(super) fn forget_phased_source_effects(&mut self, phased: &[ObjectRef]) {
        if let Some(state) = &mut self.state.roles {
            if let Some(index) = &mut state.counter_prohibitions
                && phased
                    .iter()
                    .any(|source| index.recipients.contains_key(source))
            {
                let prohibitions = Arc::make_mut(index);
                prohibitions.forget_sources(phased);
                if prohibitions.is_empty() {
                    state.counter_prohibitions = None;
                }
            }
            state.source_linked_effects.retain(|row| {
                !(row.kind.while_source_tapped()
                    || row.kind.tracks_source_presence()
                    || matches!(
                        row.kind,
                        SourceLinkedEffectKind::PreventPhaseIn
                            | SourceLinkedEffectKind::PreventControllerUntapWhileSourceControlled
                            | SourceLinkedEffectKind::ControlWhileSourceControlled
                            | SourceLinkedEffectKind::CombatLockWhileSourceControlled
                    ))
                    || !phased.contains(&row.source)
            });
        }
    }
    pub(super) fn forget_source_linked_effects(&mut self, reference: ObjectRef) {
        if let Some(state) = &mut self.state.roles {
            if let Some(index) = &mut state.counter_prohibitions
                && (index.permanents.contains_key(&reference)
                    || index.recipients.contains_key(&reference))
            {
                let prohibitions = Arc::make_mut(index);
                prohibitions.forget_permanent(reference);
                prohibitions.forget_sources(&[reference]);
                if prohibitions.is_empty() {
                    state.counter_prohibitions = None;
                }
            }
            state.source_linked_effects.retain(|row| {
                (row.source != reference || row.kind.survives_source_departure())
                    && (row.recipient != reference
                        || row.kind == SourceLinkedEffectKind::PreventDamageBy)
            });
        }
    }
    pub(super) fn end_control_linked_effects(&mut self, reference: ObjectRef) {
        if let Some(state) = &mut self.state.roles {
            state
                .source_linked_effects
                .retain(|row| row.source != reference || !row.kind.ends_on_source_control_loss());
        }
    }
    pub(super) fn source_linked_effect_views(&self) -> Option<Vec<SourceLinkedEffectView>> {
        let roles = self.state.roles.as_ref()?;
        let mut rows: Vec<_> = roles
            .source_linked_effects
            .iter()
            .filter(|row| active(self, row))
            .copied()
            .collect();
        if let Some(prohibitions) = &roles.counter_prohibitions {
            rows.extend(prohibitions.rows().filter(|row| active(self, row)).copied());
            linear::order(&mut rows, |row| u128::from(row.timestamp));
        }
        (!rows.is_empty()).then_some(rows)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl std::hash::Hash for SourceLinkedEffectView {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.source.hash(state);
        self.recipient.hash(state);
        self.controller.index().hash(state);
        self.kind.hash(state);
        self.timestamp.hash(state);
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn counter_ability_and_remove_source_abilities(&mut self, item: &SpellView) {
        for bound in &item.targets {
            let Some(victim) = self.bound_stack_item(bound).cloned() else {
                continue;
            };
            if victim.kind == StackKind::Spell {
                continue;
            }
            let recipient = victim.source.and_then(|source| {
                (self.on_battlefield(source.object.card)
                    && self.object_ref(source.object.card) == source.object
                    && self.current_kinds(source.object.card) & (1 | 16 | 64) != 0)
                    .then_some(source.object)
            });
            if !self.counter_stack_item(victim.id, false) {
                continue;
            }
            if let Some(recipient) = recipient {
                let mut removal = item.clone();
                removal.targets = vec![BoundTarget {
                    group: 0,
                    target: Target::Card(recipient.card),
                    object: Some(recipient),
                }];
                self.resolve_source_linked_effect(
                    &removal,
                    SourceLinkedEffectKind::RemoveAbilities,
                );
            }
        }
    }

    pub(super) fn remove_abilities_then_destroy_creatures_mana_at_most(
        &mut self,
        item: &SpellView,
        amount: AmountValue,
    ) {
        let maximum = self.item_amount(amount, item);
        // Freeze the affected group before ability removal changes characteristics.
        let ids: Vec<_> = (0..self.state.objects.len())
            .map(|id| id as CardId)
            .filter(|&id| {
                self.on_battlefield(id)
                    && self.is_creature(id)
                    && u128::from(self.object_mana_value(id)) <= maximum
            })
            .collect();
        let mut removal = item.clone();
        removal.targets = ids
            .iter()
            .map(|&id| BoundTarget {
                group: 0,
                target: Target::Card(id),
                object: Some(self.object_ref(id)),
            })
            .collect();
        self.remove_target_abilities_until_end_of_turn(&removal);
        let (events, sources) = self.destroy_ids_batch(ids);
        self.finish_zone_events(&events, &sources);
    }
    pub(super) fn source_land_until_next_turn(&mut self, item: &SpellView) {
        let Some(source) = item.source else {
            return;
        };
        let mut effect = item.clone();
        effect.targets = vec![BoundTarget {
            group: 0,
            target: Target::Card(source.id),
            object: Some(source.object),
        }];
        self.resolve_source_linked_effect(
            &effect,
            SourceLinkedEffectKind::LandUntilControllerNextTurn,
        );
    }
    pub(super) fn expire_next_turn_source_effects(&mut self, player: Player) {
        let changed = self.state.roles.as_mut().is_some_and(|roles| {
            let before = roles.source_linked_effects.len();
            roles.source_linked_effects.retain(|row| {
                !matches!(
                    row.kind,
                    SourceLinkedEffectKind::LandUntilControllerNextTurn
                        | SourceLinkedEffectKind::RemoveAbilitiesUntilNextTurn
                        | SourceLinkedEffectKind::PreventActivationsUntilNextTurn
                        | SourceLinkedEffectKind::CombatLockUntilNextTurn
                        | SourceLinkedEffectKind::AttackLockUntilNextTurn
                        | SourceLinkedEffectKind::AttackPlayerUntilNextTurn
                        | SourceLinkedEffectKind::Goad
                ) || row.controller != player
            });
            before != roles.source_linked_effects.len()
        });
        if changed {
            self.refresh_copy_grant_availability();
        }
    }
}
