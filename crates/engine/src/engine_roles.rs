//! Snapshot-owned Role timestamps and predefined attachment creation (CR303.7/704.5).
use super::*;

/// The closed exile-loop proof may alpha-rename acquisition timestamps only
/// when they have no layer/order consumers and refer to live loop objects.
pub(super) fn same_inert_loop_timestamps(before: &State, after: &State, ids: &[CardId]) -> bool {
    fn key(state: &State, ids: &[CardId]) -> Option<Vec<CardId>> {
        let mut value = state.roles.as_deref().cloned().unwrap_or_default();
        let mut sources: Vec<_> = value
            .ability_timestamps
            .iter()
            .map(|r| r.source.card)
            .collect();
        if value.ability_timestamps.iter().any(|r| {
            !ids.contains(&r.source.card)
                || r.source.generation != state.objects[r.source.card as usize].generation
        }) {
            return None;
        }
        linear::order(&mut sources, |&id| u128::from(id));
        value.clock = 0;
        value.ability_timestamps.clear();
        (value == RoleState::default()).then_some(sources)
    }
    match (key(before, ids), key(after, ids)) {
        (Some(a), Some(b)) => a == b,
        _ => false,
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct OwnerCastProhibitionView {
    pub player: Player,
    pub name: &'static str,
    pub until_next_turn_of: Player,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RoleTimestampView {
    pub aura: ObjectRef,
    pub recipient: ObjectRef,
    pub timestamp: u64,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RoleGroupView {
    pub controller: Player,
    pub recipient: ObjectRef,
    pub objects: Vec<ObjectRef>,
    pub keep: Option<ObjectRef>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct RoleState {
    clock: u64,
    /// Only true while an entry transaction assigns one simultaneous timestamp group.
    pub deferred_timestamps: bool,
    /// Rule effect on players, independent of a fixed creature set or its source.
    pub toughness_combat_damage: [bool; 2],
    /// Exact sources of resolved replacement effects, indexed by affected controller.
    pub land_entry_tap_sources: Option<SharedVec<(Player, ObjectRef)>>,
    /// One representative of identical resolved uncast-entry replacements this turn.
    pub uncast_creature_entry_exile: Option<ObjectRef>,
    pub uncast_creature_token_entry_exile: Option<ObjectRef>,
    /// Additional +1/+1 counters on every qualifying member of the next entry batch.
    pub next_enchantment_creature_entry_counters: [u64; 2],
    pub next_entry_copies: Option<SharedVec<next_entry_copies::NextEntryCopyView>>,
    pub creature_flash_and_entry_counters: [u64; 2],
    /// Controller-owned creature entry awards, cleared in cleanup.
    pub creature_entry_counters_this_turn: [u64; 2],
    /// Each controller's rule lasts until that controller's next turn begins.
    pub prohibit_opponent_nonhand_casts: [bool; 2],
    /// Generic increases indexed by the controller whose turn ends them.
    pub opposing_noncreature_tax_until_next_turn: [u64; 2],
    /// Indexed by the controller whose next turn ends the prohibitions.
    pub prohibited_opponent_cast_values: Option<Box<[legality_work::Rows<u64>; 2]>>,
    pub opponent_spell_targeting_colors_this_turn: [u8; 2],
    /// Each named spell restriction expires with its resolving controller's next turn.
    pub prohibited_opponent_cast_names: Option<SharedVec<(Player, crate::CardName)>>,
    /// The target's owner and the player ending this effect may be the same.
    pub owner_cast_prohibitions: Option<SharedVec<OwnerCastProhibitionView>>,
    pub attached: legality_work::Rows<RoleTimestampView>,
    /// Cold rows only for attachments that have dispatched a duration trigger.
    pub attachment_origins: legality_work::Rows<(ObjectRef, u64)>,
    /// Sorted exact permanent incarnations with nonempty historic delve payments.
    pub delved_keywords: Option<SharedVec<(ObjectRef, Keywords)>>,
    /// Frozen layer-one values, keyed by the incarnation of the selecting Aura.
    pub attachment_copy_recipes: Option<SharedVec<temporary_copy::AttachmentCopyChoice>>,
    pub base_stats: legality_work::Rows<BaseStatsEffectView>,
    pub until_next_turn_stats: legality_work::Rows<UntilNextTurnStatsView>,
    /// Indexed by card slot. An occupied row records the exact incarnation with odd parity.
    pub power_toughness_switches: Option<SharedVec<Option<ObjectRef>>>,
    pub live_static: legality_work::Rows<LiveStaticSourceView>,
    pub stat_subjects: legality_work::Rows<ResolvedStatSubjectView>,
    pub ability_timestamps: legality_work::Rows<AbilitySourceTimestampView>,
    pub creature_types: legality_work::Rows<subtypes::CreatureTypesEffectView>,
    pub basic_land_types: legality_work::Rows<subtypes::BasicLandTypesEffectView>,
    pub animations: legality_work::Rows<AnimationView>,
    pub returned_auras: Option<SharedVec<returned_auras::Row>>,
    pub keyword_effects: legality_work::Rows<KeywordEffectView>,
    pub source_linked_effects: legality_work::Rows<SourceLinkedEffectView>,
    /// Exact source durations indexed by the permanent or player that cannot receive counters.
    pub counter_prohibitions: Option<std::sync::Arc<source_linked_effects::CounterProhibitions>>,
    pub phase_in_holds: Option<SharedVec<phasing::PhaseInHold>>,
    /// Sorted by object, with one entry per remaining untap step.
    pub next_controller_untap_locks: legality_work::Rows<ObjectRef>,
    /// Seat of the next actual untap step, then card slot of the exact locked permanent.
    pub next_players_untap_locks: [legality_work::Rows<Option<ObjectRef>>; 2],
    pub next_untap_kind_locks: [u16; 2],
    /// Exact paid exile objects cast while their grant activation is still pending.
    pub exile_grant_cast_history: legality_work::Rows<ObjectRef>,
    pub resolved_ability_modifications: legality_work::Rows<ResolvedAbilityModificationView>,
    pub ability_removal_sources: legality_work::Rows<ObjectRef>,
    pub characteristic_sources: legality_work::Rows<ObjectRef>,
    pub control_change_sources: Option<SharedVec<CardId>>,
    pub spell_counter_sources: Option<SharedVec<CardId>>,
    pub fight_sources: stats::SparseSources,
    pub melded_permanents: legality_work::Rows<meld::MeldedPermanent>,
    pub merge_departure_orders: legality_work::Rows<MergeDepartureOrder>,
    pub merged: Option<SharedVec<mutate::MergedPermanent>>,
    pub merge_activations: Option<SharedVec<SharedVec<Card>>>,
    pub meld_departure_orders: legality_work::Rows<MeldDepartureOrder>,
    pub harnessed: legality_work::Rows<ObjectRef>,
    pub regeneration_shields: legality_work::Rows<shield_harness::RegenerationShieldView>,
    /// Sorted current incarnations that cannot regenerate, regardless of shield creation time.
    pub regeneration_prohibited_this_turn: Option<SharedVec<ObjectRef>>,
    pub source_prevention: Option<Box<source_prevention::SourcePreventionState>>,
    pub damage_life_floors: legality_work::Rows<life_loss::DamageLifeFloorView>,
    pub player_damage_shields: legality_work::Rows<return_links::PlayerDamageShieldView>,
    pub creature_damage_shields: legality_work::Rows<CreatureDamageShieldView>,
    /// The spell has left the stack when it deals additional damage.
    pub prevention_damage_shields: Option<SharedVec<PreventionDamageShieldView>>,
    /// A Human source cannot see any candidate from this independent family.
    pub nonhuman_source_damage_shields: legality_work::Rows<CreatureDamageShieldView>,
    pub damage_doublers: legality_work::Rows<DamageDoublerView>,
    pub controlled_damage_doublers: legality_work::Rows<ControlledDamageDoublerView>,
    pub creature_damage_redirections: Option<SharedVec<CreatureDamageRedirectionView>>,
    pub token_doublers: legality_work::Rows<TokenDoublerView>,
    pub token_redirections: legality_work::Rows<TokenRedirectionView>,
    pub noncombat_damage_increases: legality_work::Rows<NoncombatDamageIncreaseView>,
    pub color_damage_increases: Option<legality_work::Rows<ColorDamageIncreaseView>>,
    pub player_or_battle_damage_increases: legality_work::Rows<PlayerOrBattleDamageIncreaseView>,
    pub creature_counter_increases: legality_work::Rows<CreatureCounterIncreaseView>,
    pub permanent_counter_increases: legality_work::Rows<PermanentCounterIncreaseView>,
    pub chosen_creature_links: legality_work::Rows<ChosenCreatureLinkView>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl RoleState {
    pub(super) fn next_timestamp(&mut self) -> u64 {
        if self.deferred_timestamps {
            return 0;
        }
        self.clock = self
            .clock
            .checked_add(1)
            .capacity("Role timestamps exhausted");
        self.clock
    }
    /// Ability acquisitions need distinct origins even during deferred entry timestamps.
    pub(super) fn next_acquisition(&mut self) -> u64 {
        self.clock = self
            .clock
            .checked_add(1)
            .capacity("Ability origins exhausted");
        self.clock
    }
    pub(super) fn attachment_origin(&self, source: ObjectRef) -> Option<u64> {
        self.attachment_origins
            .iter()
            .find(|(object, _)| *object == source)
            .map(|(_, origin)| *origin)
    }
    pub fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.next_entry_copies.as_ref().map_or(0, |rows| {
                rows.len() * std::mem::size_of::<next_entry_copies::NextEntryCopyView>()
            })
            + self
                .prohibited_opponent_cast_values
                .as_ref()
                .map_or(0, |values| {
                    std::mem::size_of::<[Vec<u64>; 2]>()
                        + values
                            .iter()
                            .map(|row| row.len() * std::mem::size_of::<u64>())
                            .sum::<usize>()
                })
            + self
                .prohibited_opponent_cast_names
                .as_ref()
                .map_or(0, |names| {
                    std::mem::size_of::<Vec<(Player, crate::CardName)>>()
                        + names.len() * std::mem::size_of::<(Player, crate::CardName)>()
                })
            + self.owner_cast_prohibitions.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<OwnerCastProhibitionView>>()
                    + rows.len() * std::mem::size_of::<OwnerCastProhibitionView>()
            })
            + self.land_entry_tap_sources.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<(Player, ObjectRef)>>()
                    + rows.len() * std::mem::size_of::<(Player, ObjectRef)>()
            })
            + self.attached.len() * std::mem::size_of::<RoleTimestampView>()
            + self.attachment_origins.len() * std::mem::size_of::<(ObjectRef, u64)>()
            + self.delved_keywords.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<(ObjectRef, Keywords)>>()
                    + rows.len() * std::mem::size_of::<(ObjectRef, Keywords)>()
            })
            + self.attachment_copy_recipes.as_ref().map_or(0, |rows| {
                rows.len() * std::mem::size_of::<temporary_copy::AttachmentCopyChoice>()
                    + rows
                        .iter()
                        .filter_map(|choice| choice.suspended.as_ref()?.1.covered.as_deref())
                        .map(std::mem::size_of_val)
                        .sum::<usize>()
            })
            + self.base_stats.len() * std::mem::size_of::<BaseStatsEffectView>()
            + self.until_next_turn_stats.len() * std::mem::size_of::<UntilNextTurnStatsView>()
            + self.live_static.len() * std::mem::size_of::<LiveStaticSourceView>()
            + self.stat_subjects.len() * std::mem::size_of::<ResolvedStatSubjectView>()
            + self.ability_timestamps.len() * std::mem::size_of::<AbilitySourceTimestampView>()
            + self.creature_types.len() * std::mem::size_of::<subtypes::CreatureTypesEffectView>()
            + self.basic_land_types.len()
                * std::mem::size_of::<subtypes::BasicLandTypesEffectView>()
            + self.animations.len() * std::mem::size_of::<AnimationView>()
            + self.power_toughness_switches.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<Option<ObjectRef>>>()
                    + rows.len() * std::mem::size_of::<Option<ObjectRef>>()
            })
            + self.returned_auras.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<returned_auras::Row>>()
                    + rows.len() * std::mem::size_of::<returned_auras::Row>()
            })
            + self.keyword_effects.len() * std::mem::size_of::<KeywordEffectView>()
            + self.source_linked_effects.len() * std::mem::size_of::<SourceLinkedEffectView>()
            + self
                .counter_prohibitions
                .as_ref()
                .map_or(0, |index| index.bytes())
            + self.phase_in_holds.as_ref().map_or(0, |rows| {
                rows.iter().map(phasing::PhaseInHold::bytes).sum::<usize>()
            })
            + self.next_controller_untap_locks.len() * std::mem::size_of::<ObjectRef>()
            + (self.next_players_untap_locks[0].len() + self.next_players_untap_locks[1].len())
                * std::mem::size_of::<Option<ObjectRef>>()
            + self.damage_life_floors.len() * std::mem::size_of::<life_loss::DamageLifeFloorView>()
            + self.player_damage_shields.len()
                * std::mem::size_of::<return_links::PlayerDamageShieldView>()
            + self.creature_damage_shields.len() * std::mem::size_of::<CreatureDamageShieldView>()
            + self.nonhuman_source_damage_shields.len()
                * std::mem::size_of::<CreatureDamageShieldView>()
            + self.prevention_damage_shields.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<PreventionDamageShieldView>>()
                    + rows.len() * std::mem::size_of::<PreventionDamageShieldView>()
            })
            + self.damage_doublers.len() * std::mem::size_of::<DamageDoublerView>()
            + self.controlled_damage_doublers.len()
                * std::mem::size_of::<ControlledDamageDoublerView>()
            + self
                .creature_damage_redirections
                .as_ref()
                .map_or(0, |rows| {
                    std::mem::size_of::<Vec<CreatureDamageRedirectionView>>()
                        + rows.len() * std::mem::size_of::<CreatureDamageRedirectionView>()
                })
            + self.token_doublers.len() * std::mem::size_of::<TokenDoublerView>()
            + self.token_redirections.len() * std::mem::size_of::<TokenRedirectionView>()
            + self.noncombat_damage_increases.len()
                * std::mem::size_of::<NoncombatDamageIncreaseView>()
            + self.color_damage_increases.as_ref().map_or(0, |rows| {
                rows.len() * std::mem::size_of::<ColorDamageIncreaseView>()
            })
            + self.player_or_battle_damage_increases.len()
                * std::mem::size_of::<PlayerOrBattleDamageIncreaseView>()
            + self.creature_counter_increases.len()
                * std::mem::size_of::<CreatureCounterIncreaseView>()
            + self.permanent_counter_increases.len()
                * std::mem::size_of::<PermanentCounterIncreaseView>()
            + self.chosen_creature_links.len() * std::mem::size_of::<ChosenCreatureLinkView>()
            + self.exile_grant_cast_history.len() * std::mem::size_of::<ObjectRef>()
            + self.resolved_ability_modifications.len()
                * std::mem::size_of::<ResolvedAbilityModificationView>()
            + self.ability_removal_sources.len() * std::mem::size_of::<ObjectRef>()
            + self.characteristic_sources.len() * std::mem::size_of::<ObjectRef>()
            + self.spell_counter_sources.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<CardId>>() + rows.len() * std::mem::size_of::<CardId>()
            })
            + self.fight_sources.owned_bytes()
            + self.control_change_sources.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<CardId>>() + rows.len() * std::mem::size_of::<CardId>()
            })
            + self.melded_permanents.len() * std::mem::size_of::<meld::MeldedPermanent>()
            + mutate::owned_bytes(&self.merged)
            + self
                .merge_departure_orders
                .iter()
                .map(|row| {
                    std::mem::size_of::<MergeDepartureOrder>()
                        + std::mem::size_of_val(row.cards.as_slice())
                })
                .sum::<usize>()
            + mutate::activation_bytes(&self.merge_activations)
            + self.meld_departure_orders.len() * std::mem::size_of::<MeldDepartureOrder>()
            + self.harnessed.len() * std::mem::size_of::<ObjectRef>()
            + self.regeneration_shields.len()
                * std::mem::size_of::<shield_harness::RegenerationShieldView>()
            + self
                .regeneration_prohibited_this_turn
                .as_ref()
                .map_or(0, |rows| {
                    std::mem::size_of::<Vec<ObjectRef>>()
                        + rows.len() * std::mem::size_of::<ObjectRef>()
                })
            + self
                .source_prevention
                .as_ref()
                .map_or(0, |state| state.bytes())
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ReflexiveAction {
    Sacrifice,
    Discard,
    Mill,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn prohibited_cast_values(&self, caster: Player) -> &[u64] {
        self.state
            .roles
            .as_ref()
            .and_then(|r| r.prohibited_opponent_cast_values.as_deref())
            .map_or(&[], |values| &values[caster.other().index()])
    }
    pub(super) fn prohibit_opponent_cast_value(&mut self, controller: Player, mana_value: u64) {
        let values = &mut self
            .state
            .roles
            .get_or_insert_default()
            .prohibited_opponent_cast_values
            .get_or_insert_default()[controller.index()];
        if let Err(at) = values.binary_search(&mana_value) {
            values.insert(at, mana_value);
        }
    }
    pub(super) fn prohibit_opponents_casting_name(
        &mut self,
        controller: Player,
        name: crate::CardName,
    ) {
        let rows = self
            .state
            .roles
            .get_or_insert_default()
            .prohibited_opponent_cast_names
            .get_or_insert_default();
        if !rows.contains(&(controller, name)) {
            rows.push((controller, name));
        }
    }
    pub(super) fn prohibit_owner_casting_name(
        &mut self,
        controller: Player,
        owner: Player,
        name: &'static str,
    ) {
        if name.is_empty() {
            return;
        }
        self.state
            .roles
            .get_or_insert_default()
            .owner_cast_prohibitions
            .get_or_insert_default()
            .push(OwnerCastProhibitionView {
                player: owner,
                name,
                until_next_turn_of: controller,
            });
    }
    pub(super) fn nonhand_cast_prohibited(&self, player: Player) -> bool {
        self.state
            .roles
            .as_ref()
            .is_some_and(|roles| roles.prohibit_opponent_nonhand_casts[player.other().index()])
            || self.static_cast_restrictions(player).nonhand
    }

    pub(super) fn capture_reflexive_zone_action(
        &mut self,
        events: &[ZoneChange],
        action: ReflexiveAction,
    ) {
        let Some(resolving) = self.state.resolving.as_ref() else {
            return;
        };
        let instruction = resolving.program.get(resolving.pc.saturating_sub(1));
        let follows = resolving.program[resolving.pc..]
            .iter()
            .any(|i| matches!(i, Instruction::Reflexive { .. }));
        let matches_action = match (action, instruction) {
            (
                ReflexiveAction::Sacrifice,
                Some(Instruction::SacrificeSourceOrSkip { .. } | Instruction::MaySacrifice { .. }),
            ) => follows,
            (ReflexiveAction::Mill, Some(Instruction::MillThenReflexive { .. })) => true,
            (ReflexiveAction::Sacrifice, Some(Instruction::ChooseObjects { kind, .. })) => {
                follows
                    && matches!(
                        kind.payment_kind(),
                        EffectChoiceKind::Sacrifice
                            | EffectChoiceKind::SacrificeGreatestManaValue
                            | EffectChoiceKind::SacrificeOrDiscard { .. }
                    )
            }
            (ReflexiveAction::Discard, Some(Instruction::ChooseObjects { kind, .. })) => {
                follows
                    && matches!(
                        kind.payment_kind(),
                        EffectChoiceKind::Discard | EffectChoiceKind::SacrificeOrDiscard { .. }
                    )
            }
            _ => false,
        };
        if !matches_action {
            return;
        }
        let mut objects = Vec::new();
        for event in events {
            if action != ReflexiveAction::Mill {
                objects.push(event.before.reference);
            }
            if event.moved
                && matches!(
                    event.destination,
                    Zone::Battlefield | Zone::Stack | Zone::Graveyard | Zone::Exile | Zone::Command
                )
            {
                objects.push(event.after);
            }
        }
        let item = &mut self.state.active_resolution_mut().item;
        item.set_reflexive_action_objects(objects);
    }
    pub(super) fn queue_reflexive(
        &mut self,
        item: &SpellView,
        ability: u16,
        subject: Option<ObjectRef>,
    ) {
        self.queue_reflexive_objects(item, ability, subject);
    }
    pub(super) fn flip_coin_for_captured_spell(&mut self, item: &SpellView, win: u16, loss: u16) {
        let ability = if self.flip_coins(item.controller, 1) == 1 {
            win
        } else {
            loss
        };
        let before = self.state.pending_triggers.len();
        self.queue_reflexive(item, ability, None);
        if let Some(trigger) = self.state.pending_triggers.get_mut(before) {
            trigger.copy_event = item.copy_event.clone();
            trigger.cast_event = item.cast_event.clone();
            if let Some(event) = trigger.cast_event.as_deref() {
                trigger.refer_objects([event.object]);
            }
        }
    }
    pub(super) fn queue_reflexive_objects(
        &mut self,
        item: &SpellView,
        ability: u16,
        subjects: impl IntoIterator<Item = ObjectRef>,
    ) {
        let mut subjects = subjects.into_iter();
        let subject = subjects.next();
        let Some(source) = item.source else {
            return;
        };
        let condition = item.trigger_definition().triggers()[usize::from(ability)].condition;
        if matches!(condition, TriggerCondition::InterveningIf { .. })
            && !self.trigger_guards_hold(
                condition,
                item.controller,
                source.object,
                item.source_tapped,
                item.source_attachment,
                source.facts.enchanted_or_equipped,
            )
        {
            return;
        }
        let mut reflexive = item.clone();
        // A reflexive clause is a new ability. The original event is not its
        // condition; retain scalar/fact inputs but rebind its own action objects.
        reflexive.clear_initiating_event_references();
        reflexive.damage_event = item.damage_event; // amount / damaged-player scalar
        reflexive.return_link = None;
        reflexive.exiled_trigger_cards = None;
        reflexive.exiled_symbol_cards = None;
        reflexive.craft_materials = None;
        reflexive.id = self.next_stack_id();
        reflexive.kind = StackKind::TriggeredAbility { ability };
        reflexive.is_copy = false;
        reflexive.additional_triggers = 0;
        reflexive.targets.clear();
        reflexive.target_type_slots = None;
        reflexive.mode = None;
        if let Some((targets, program)) = reflexive.program()
            && let Some(facts) = card_quantities::counter_quantity_facts(program, targets, |kind| {
                self.source_counter_quantity_live(source.object, kind)
                    .unwrap_or_else(|| {
                        item.source_counter_lki
                            .as_ref()
                            .and_then(|rows| rows.iter().find(|row| row.kind == kind))
                            .map_or(0, |row| row.count)
                    })
            })
        {
            reflexive.source_counter_lki = Some(facts);
        }
        if let TriggerCondition::InterveningIf {
            guard:
                StepGuard::Expression {
                    value: StatValue::SourceCounters(kind),
                    ..
                },
            ..
        } = condition
        {
            let count = self
                .source_counter_quantity_live(source.object, kind)
                .unwrap_or(0);
            let facts = reflexive
                .source_counter_lki
                .get_or_insert_with(Default::default);
            if let Some(fact) = facts.iter_mut().find(|fact| fact.kind == kind) {
                fact.count = count;
            } else {
                facts.push(card_quantities::SourceCounterQuantityView { kind, count });
            }
        }
        reflexive.reflexive_subject = subject.map(|object| {
            Box::new(ReflexiveSubjectView {
                object,
                action: false,
                additional_objects: subjects.collect(),
            })
        });
        if reflexive
            .program()
            .is_some_and(|(_, program)| program.iter().any(Instruction::uses_event_damage_actor))
            && let Some(object) = subject
        {
            reflexive.set_event_object(EventObjectView {
                object,
                facts: EventObjectFacts::DamageActor(self.damage_source(object.card)),
                semantic_objects: None,
                conniver_creature: None,
                subtype_lki: None,
            });
        }
        self.state.pending_triggers.push(reflexive);
    }
    pub(super) fn exact_source_can_tap(&self, item: &SpellView) -> bool {
        item.source.is_some_and(|source| {
            self.on_battlefield(source.id)
                && self.object_ref(source.id) == source.object
                && !self.state.objects[source.id as usize].tapped
        })
    }
    pub(super) fn complete_optional_source_tap(&mut self) {
        let resolution = self.state.active_resolution();
        if let Some(&Instruction::MayTapSourceReflexive { ability }) =
            resolution.program.get(resolution.pc.saturating_sub(1))
            && self.exact_source_can_tap(&resolution.item)
        {
            let item = resolution.item.clone();
            let source = item.source.or_rollback("tap source was checked");
            self.tap_objects_as(item.controller, &[source.id]);
            if self.on_battlefield(source.id)
                && self.object_ref(source.id) == source.object
                && self.state.objects[source.id as usize].tapped
            {
                self.queue_reflexive(&item, ability, None);
            }
        }
    }
    pub(super) fn resolve_role_reflexive(&mut self, item: &SpellView, token: Card, ability: u16) {
        assert!(
            token.role().is_some(),
            "Role-success instruction requires a Role factory"
        );
        for bound in &item.targets {
            if self.same_target_object(*bound)
                && let Target::Card(id) = bound.target
            {
                let recipient = self.object_ref(id);
                if self.aura_can_enchant(token, item.controller, recipient) {
                    self.stage_token_creation(
                        item.controller,
                        token,
                        1,
                        false,
                        replacements::TokenCompletion::RoleReflexive(Box::new(
                            replacements::RoleReflexiveCompletion {
                                recipient,
                                token,
                                item: item.clone(),
                                ability,
                            },
                        )),
                    );
                }
            }
        }
    }
    pub(super) fn resolve_roles_matching(
        &mut self,
        item: &SpellView,
        token: Card,
        filter: CreatureFilter,
    ) {
        let Some(source) = item.source else {
            return;
        };
        assert!(token.role().is_some(), "predefined Role factory required");
        let recipients = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, _)| {
                let id = id as CardId;
                let recipient = self.object_ref(id);
                (self.creature_matches(filter, item.controller, source.object, id)
                    && self.aura_can_enchant(token, item.controller, recipient))
                .then_some(recipient)
            })
            .collect();
        self.stage_role_creation(item.controller, token, recipients);
    }

    pub(super) fn next_role_timestamp(&mut self) -> u64 {
        let r = self.state.roles.get_or_insert_with(Default::default);
        r.next_timestamp()
    }
    pub(super) fn static_source_timestamp(&mut self, source: ObjectRef) -> u64 {
        // All continuous abilities of a permanent share its most recent timestamp.
        if let Some(r) = &self.state.roles {
            if let Some(v) = r.ability_timestamps.iter().find(|v| v.source == source) {
                return v.timestamp;
            }
            if let Some(v) = r
                .base_stats
                .iter()
                .find(|v| v.static_source && v.source == source)
            {
                return v.timestamp;
            }
            if let Some(v) = r.live_static.iter().find(|v| v.source == source) {
                return v.timestamp;
            }
        }
        self.next_role_timestamp()
    }
    pub(super) fn assign_static_source_timestamp(&mut self, source: ObjectRef) {
        if self.retimestamp_temporary_copy(source) {
            return;
        }
        let timestamp = self.next_role_timestamp();
        if let Some(r) = &mut self.state.roles {
            for row in &mut r.keyword_effects {
                if row.recipient == source
                    && row.timestamp == 0
                    && matches!(row.origin, KeywordEffectOrigin::Counter { .. })
                {
                    row.timestamp = timestamp;
                }
            }
            // Return modifications are resolution-created effects on the
            // entering incarnation, not abilities of their historical source.
            // Only deferred rows acquire the entry timestamp: later provider
            // retimestamps must preserve an ordinary resolution grant's time.
            for row in &mut r.creature_types {
                if row.recipient == source && row.timestamp == 0 {
                    row.timestamp = timestamp;
                }
            }
            for row in &mut r.basic_land_types {
                if row.recipient == source && row.timestamp == 0 {
                    row.timestamp = timestamp;
                }
            }
            for v in &mut r.ability_timestamps {
                if v.source == source {
                    v.timestamp = timestamp;
                }
            }
            for v in &mut r.base_stats {
                if v.static_source && v.source == source {
                    v.timestamp = timestamp;
                }
            }
            for v in &mut r.live_static {
                if v.source == source {
                    v.timestamp = timestamp;
                }
            }
            for v in &mut r.attached {
                if v.aura == source {
                    v.timestamp = timestamp;
                }
            }
        }
        self.retimestamp_self_granted_statics(source);
    }
    pub(super) fn record_role(&mut self, aura: ObjectRef, recipient: ObjectRef, timestamp: u64) {
        let r = self.state.roles.get_or_insert_with(Default::default);
        for v in &mut r.ability_timestamps {
            if v.source == aura {
                v.timestamp = timestamp;
            }
        }
        r.attached.retain(|v| v.aura != aura);
        r.attached.push(RoleTimestampView {
            aura,
            recipient,
            timestamp,
        });
    }
    pub(super) fn forget_role(&mut self, aura: ObjectRef) {
        if let Some(r) = &mut self.state.roles {
            r.attached.retain(|v| v.aura != aura);
        }
    }

    pub(super) fn resolve_role(&mut self, item: &SpellView, token: Card, subject: Subject) {
        if item.source.is_none() {
            return;
        }
        assert!(
            token.role().is_some(),
            "Role instruction requires a predefined Role factory"
        );
        let recipients = self.characteristic_subjects(item, subject);
        for recipient in recipients {
            if self.aura_can_enchant(token, item.controller, recipient) {
                self.stage_token_creation(
                    item.controller,
                    token,
                    1,
                    false,
                    replacements::TokenCompletion::RoleAttach(recipient),
                );
            }
        }
    }
    pub(super) fn create_attached_role_groups(
        &mut self,
        controller: Player,
        groups: &[TokenGroupView],
        recipient: ObjectRef,
    ) -> Vec<ObjectRef> {
        self.create_token_groups_attached(controller, groups, None, false, Some(recipient))
    }
    /// CR 704.5z counts Roles that are still attached, even if a concurrent
    /// state-based action puts one of those Auras into its owner's graveyard.
    pub(super) fn collect_role_choices(&self, deaths: &mut Vec<CardId>) -> Vec<RoleGroupView> {
        let Some(state) = &self.state.roles else {
            return Vec::new();
        };
        let mut groups: Vec<(Player, ObjectRef, Vec<&RoleTimestampView>)> = Vec::new();
        let mut locations = linear::IdIndex::default();
        for v in &state.attached {
            if !self.on_battlefield(v.aura.card) || self.object_ref(v.aura.card) != v.aura {
                continue;
            }
            let aura = &self.state.objects[v.aura.card as usize];
            if aura.attached_to != Some(v.recipient)
                || !self.on_battlefield(v.recipient.card)
                || self.object_ref(v.recipient.card) != v.recipient
                || !self.has_subtype(v.aura.card, "Role")
            {
                continue;
            }
            let key = (linear::identity(Some(v.recipient)) << 1) | aura.controller.index() as u128;
            if let Some(i) = locations.insert(key, groups.len()) {
                groups[i].2.push(v);
            } else {
                groups.push((aura.controller, v.recipient, vec![v]));
            }
        }
        let mut choices = Vec::new();
        for (controller, recipient, roles) in groups {
            if roles.len() < 2 {
                continue;
            }
            let newest = roles
                .iter()
                .map(|v| v.timestamp)
                .max()
                .or_rollback("collect role choices");
            deaths.extend(
                roles
                    .iter()
                    .filter(|v| v.timestamp < newest)
                    .map(|v| v.aura.card),
            );
            let objects: Vec<_> = roles
                .iter()
                .filter(|v| v.timestamp == newest)
                .map(|v| v.aura)
                .collect();
            if objects.len() > 1 {
                choices.push(RoleGroupView {
                    controller,
                    recipient,
                    objects,
                    keep: None,
                });
            }
        }
        choices
    }
    pub(super) fn keep_role(&mut self, object: ObjectRef) {
        let batch = self.state.sba_batch.as_mut().or_rollback("sba batch");
        batch
            .roles
            .iter_mut()
            .find(|g| g.keep.is_none() && g.objects.contains(&object))
            .or_rollback("keep role")
            .keep = Some(object);
        self.advance_sba_choices();
    }
}
