//! Owned spell-copy packets, delayed cast triggers, and changes to existing targets.
use super::ability_world::CharacteristicWorld;
use super::*;
use crate::cards::{CapturedSpellModification, CastFilter, SpellCopyCount};
use std::cell::OnceCell;

struct SpellCopyObserver {
    source: ObjectView,
    grant: Option<AttachmentTriggerView>,
    ability: usize,
    instant_or_sorcery_only: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CopyEvent {
    pub spell: SpellView,
    pub amount: u64,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Retarget {
    item: SpellView,
    template: SpellView,
    remaining: u64,
    victim: Option<(u64, bool)>,
    required_target: Option<ObjectRef>,
    keywords: Keywords,
}
#[derive(Default)]
struct RetargetRelations {
    groups: Vec<RetargetGroup>,
    mana_value_counts: linear::IdMap<usize>,
}

#[derive(Default)]
struct RetargetGroup {
    amount: i128,
    seats: u8,
    invalid_kind: bool,
}

fn retarget_mana_value(group: u16, value: u64) -> u128 {
    (u128::from(group) << 64) | u128::from(value)
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RetargetView {
    pub item: SpellView,
    pub original: Vec<BoundTarget>,
    pub victim: Option<u64>,
    /// If present, selecting one legal slot commits its replacement immediately.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required_target: Option<ObjectRef>,
    pub remaining_copies: u64,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct SpellCopyOrderView {
    pub original: u64,
    pub remaining: u16,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct CopyState {
    /// Source-independent stack event callbacks, including one-shot cast triggers.
    delayed: legality_work::Rows<SpellView>,
    retarget: Option<Retarget>,
    cohort: legality_work::Rows<SpellCopyOrderView>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CopyState {
    pub(super) fn delayed_count(&self) -> usize {
        self.delayed.len()
    }

    pub(super) fn visit_owned_packets(&mut self, visit: &mut impl FnMut(&mut SpellView)) {
        self.delayed.iter_mut().for_each(&mut *visit);
        if let Some(retarget) = &mut self.retarget {
            visit(&mut retarget.item);
            visit(&mut retarget.template);
        }
    }
    #[cfg(feature = "test-support")]
    pub(super) fn test_retarget(item: SpellView, template: SpellView) -> Self {
        Self {
            delayed: Default::default(),
            cohort: Default::default(),
            retarget: Some(Retarget {
                item,
                template,
                remaining: 0,
                victim: None,
                required_target: None,
                keywords: Keywords::NONE,
            }),
        }
    }
    #[cfg(feature = "test-support")]
    pub(super) fn packets(&self) -> impl Iterator<Item = &SpellView> {
        self.delayed
            .iter()
            .chain(self.retarget.iter().flat_map(|r| [&r.item, &r.template]))
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn owned_bytes(state: &Option<Box<CopyState>>) -> usize {
    state.as_ref().map_or(0, |state| {
        std::mem::size_of::<CopyState>()
            + std::mem::size_of_val(state.cohort.as_slice())
            + state
                .delayed
                .iter()
                .map(|item| std::mem::size_of::<SpellView>() + item.owned_bytes())
                .sum::<usize>()
            + state.retarget.as_ref().map_or(0, |r| {
                std::mem::size_of::<Retarget>() + r.item.owned_bytes() + r.template.owned_bytes()
            })
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn delayed_copy_reads_source_power(item: &SpellView) -> bool {
    matches!(
        item.kind,
        StackKind::TriggeredAbility { ability }
            if item.trigger_definition().triggers()[usize::from(ability)]
                .condition.event() == TriggerCondition::DelayedSpellCastSourcePower
    )
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn delayed_stack_event(item: &SpellView) -> Option<TriggerCondition> {
    let StackKind::TriggeredAbility { ability } = item.kind else {
        return None;
    };
    Some(
        item.trigger_definition().triggers()[usize::from(ability)]
            .condition
            .event(),
    )
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn delayed_copy_all_spells(item: &SpellView) -> bool {
    matches!(
        item.kind,
        StackKind::TriggeredAbility { ability }
            if matches!(
                item.trigger_definition().triggers()[usize::from(ability)].condition,
                TriggerCondition::Granted(&TriggerCondition::SpellCast {
                    relation: CastRelation::You,
                    filter: crate::cards::CastFilter::Any,
                    ordinal: None,
                })
            )
    )
}
impl SpellView {
    pub(super) fn captured_caster(&self) -> Option<Player> {
        Some(self.copy_event.as_ref()?.spell.cast?.caster)
    }

    pub(super) fn with_captured_copies(&self) -> impl Iterator<Item = &SpellView> {
        std::iter::successors(Some(self), |item| {
            item.copy_event.as_deref().map(|event| &event.spell)
        })
    }

    pub(super) fn visit_with_captured_copies_mut(&mut self, mut visit: impl FnMut(&mut SpellView)) {
        let mut item = self;
        loop {
            visit(item);
            let Some(event) = item.copy_event.as_deref_mut() else {
                break;
            };
            item = &mut event.spell;
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// Retain the last controller and chosen spell or ability values for
    /// pending packets without repeatedly traversing the remaining stack.
    pub(super) fn retain_departing_stack_for_triggers(&mut self, departed: &SpellView) {
        self.retain_departing_stack_packets(|id| (departed.id == id).then_some(departed), false);
    }

    pub(super) fn retain_stack_batch_for_triggers(&mut self, departed: &[SpellView]) {
        if departed.is_empty() {
            return;
        }
        let mut packets = linear::IdMap::<Option<&SpellView>>::default();
        for item in legality_work::rows(departed) {
            legality_work::stack_spell_batch_rows(1);
            *packets.entry(u128::from(item.id)) = Some(item);
        }
        self.retain_departing_stack_packets(
            |id| packets.get(u128::from(id)).copied().flatten(),
            true,
        );
    }

    fn retain_departing_stack_packets<'a>(
        &mut self,
        departed: impl Fn(u64) -> Option<&'a SpellView>,
        include_spells: bool,
    ) {
        let retain = |packet: &mut SpellView, spell_values: bool| {
            legality_work::stack_spell_batch_rows(1);
            if let Some(related) = packet.related_stack
                && let Some(old) = departed(related.id)
                && related.controller != old.controller
                && packet.program().is_some_and(|(_, program)| {
                    program.iter().any(|instruction| {
                        matches!(
                            instruction,
                            Instruction::CounterUnlessPay {
                                subject: crate::cards::CounterSubject::RelatedAbilityController,
                                ..
                            } | Instruction::DamagePlayers(PlayerSet::RelatedStackController, _)
                        ) || matches!(instruction, Instruction::CounterRelatedUnlessDiscard { .. })
                            && matches!(packet.kind, StackKind::TriggeredAbility { .. })
                            && matches!(
                                packet.triggered_ability().condition.event(),
                                TriggerCondition::SelfTargeted { .. }
                            )
                    })
                })
            {
                packet.related_stack = Some(StackLink {
                    id: old.id,
                    controller: old.controller,
                });
            }
            if let Some(event) = packet.copy_event.as_mut()
                && let Some(old) = departed(event.spell.id)
                && (spell_values
                    || matches!(
                        old.kind,
                        StackKind::ActivatedAbility { .. }
                            | StackKind::TriggeredAbility { .. }
                            | StackKind::GrantedMadness
                            | StackKind::DecayedAttack
                    ))
            {
                event.spell = old.clone();
            }
        };
        for packet in self
            .state
            .stack
            .iter_mut()
            .chain(&mut self.state.pending_triggers)
            .chain(&mut self.state.ordering_triggers)
        {
            retain(packet, include_spells);
        }
        if let Some(copies) = self.state.stack_copy_data.as_mut() {
            for packet in &mut copies.delayed {
                retain(packet, false);
            }
            if let Some(retarget) = &mut copies.retarget {
                retain(&mut retarget.item, false);
                retain(&mut retarget.template, false);
            }
        }
    }

    pub(super) fn prepare_stack_spell_departures<'a>(
        &mut self,
        views: impl Iterator<Item = &'a ObjectView>,
    ) {
        let mut departures = linear::IdMap::<Option<&ObjectView>>::default();
        for view in views {
            legality_work::stack_spell_batch_rows(1);
            *departures.entry(linear::identity(Some(view.reference))) = Some(view);
        }
        if departures.values().is_empty() {
            return;
        }
        self.capture_waiting_stack_source_types(&departures);
        legality_work::stack_spell_batch_rows(self.state.stack.len());
        let departed = self
            .state
            .stack
            .extract_if(.., |packet| {
                packet.kind == StackKind::Spell
                    && departures
                        .get(linear::identity(packet.source.map(|source| source.object)))
                        .is_some()
            })
            .collect::<Vec<_>>();
        self.retain_stack_batch_for_triggers(&departed);
        let exact = |object| {
            departures
                .get(linear::identity(Some(object)))
                .copied()
                .flatten()
        };
        // Copy observers now retain their departing spell packets. Update those
        // witnesses and the remaining independent sources before committing moves.
        self.capture_mana_copy_source_departures(exact);
        self.capture_turn_callback_source_departures(exact);
        self.capture_source_prevention_departures(exact);
        self.capture_source_counter_departures(exact);
        self.forget_stack_zone_replacement_marks(|object| exact(object).is_some());
    }

    pub(super) fn stack_target_rule_matches<W: ability_world::CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        rule: TargetRule,
        item: &SpellView,
        controller: Player,
    ) -> bool {
        let spell_kinds = |relevant_kinds| {
            if item.kind != StackKind::Spell {
                return None;
            }
            let source = item.source?;
            // The controller's stack type effect can only add artifact.
            Some(if relevant_kinds & PermanentType::Artifact.mask() == 0 {
                self.spell_face_kinds(source.object, source.card)
            } else {
                self.spell_face_kinds_for(item.controller, source.object, source.card)
            })
        };
        let spell_colors = || {
            let source = item.source?;
            let live = self
                .state
                .objects
                .get(source.id as usize)
                .is_some_and(|object| {
                    object.zone == Zone::Stack && object.generation == source.object.generation
                });
            Some(if live {
                characteristic_layers::stack_colors(world, source.id, source.card)
            } else {
                source.card.colors()
            })
        };
        // Inspect each packet's bindings directly. A projected permanent
        // must still be the exact object targeted by that spell.
        let targets_permanent = |relation: CastRelation, kinds: u16| {
            legality_work::rows(&item.targets).iter().any(|bound| {
                let Target::Card(id) = bound.target else {
                    return false;
                };
                let object = world.object(id);
                bound.object == Some(world.reference(id))
                    && object.zone == Zone::Battlefield
                    && relation.matches(controller, object.controller)
                    && ability_evaluation::stack_target_matches(world, id, kinds)
            })
        };
        let targets_player = |relation: CastRelation| {
            legality_work::rows(&item.targets).iter().any(|bound| {
                matches!(bound.target, Target::Player(player) if relation.matches(controller, player))
            })
        };
        match rule {
            TargetRule::YourAbilityFromSourceKinds { kinds } => {
                item.kind != StackKind::Spell
                    && item.controller == controller
                    && self.ability_source_kinds(item) & kinds != 0
            }
            TargetRule::SingleTargetStackObject => item.targets.len() == 1,
            TargetRule::Ability {
                controller: relation,
                triggered_only,
            } => {
                // All stack objects other than spells and activated abilities
                // are triggers, including inherent rules with no object source.
                item.kind != StackKind::Spell
                    && (!triggered_only || !matches!(item.kind, StackKind::ActivatedAbility { .. }))
                    && relation.matches(controller, item.controller)
            }
            TargetRule::Spell {
                kinds,
                excluded,
                controller: relation,
            } => {
                item.kind == StackKind::Spell
                    && relation.matches(controller, item.controller)
                    && (kinds | excluded == 0
                        || spell_kinds(kinds | excluded).is_some_and(|current| {
                            (kinds == 0 || current & kinds != 0) && current & excluded == 0
                        }))
            }
            TargetRule::SpellNotCastFromHand => {
                item.kind == StackKind::Spell
                    && (item.is_copy || item.cast.is_none_or(|cast| cast.origin != Zone::Hand))
            }
            TargetRule::YourUncastSpell => {
                item.kind == StackKind::Spell && item.controller == controller && item.is_copy
            }
            TargetRule::SpellTargetsPermanent {
                controller: relation,
                kinds,
            } => item.kind == StackKind::Spell && targets_permanent(relation, kinds),
            TargetRule::SpellTargetsPlayer(relation) => {
                item.kind == StackKind::Spell && targets_player(relation)
            }
            TargetRule::SpellOfKindsTargetsPlayer { kinds, relation } => {
                spell_kinds(kinds).is_some_and(|current| current & kinds != 0)
                    && targets_player(relation)
            }
            TargetRule::LegendarySpell => {
                item.kind == StackKind::Spell
                    && item
                        .source
                        .is_some_and(|source| self.spell_face_legendary(source.object, source.card))
            }
            TargetRule::SpellOrAbilityTargetsYouOrControlledCreature => {
                targets_player(CastRelation::You) || targets_permanent(CastRelation::You, 1)
            }
            TargetRule::CreatureOrLegendarySpell => {
                item.kind == StackKind::Spell
                    && (match item.source {
                        Some(value) => value,
                        None => return false,
                    }
                    .card
                    .kind_mask()
                        & 1
                        != 0
                        || match item.source {
                            Some(value) => value,
                            None => return false,
                        }
                        .card
                        .is_legendary())
            }
            TargetRule::SpellTypes {
                kinds,
                subtypes,
                excluded_subtypes,
                targets_controlled_permanent,
            } => {
                let Some(current) = spell_kinds(kinds) else {
                    return false;
                };
                let Some(source) = item.source else {
                    return false;
                };
                let matches = |subtype: &&str| self.has_subtype(source.id, subtype);
                ((kinds == 0 && subtypes.is_empty())
                    || current & kinds != 0
                    || subtypes.iter().any(matches))
                    && !excluded_subtypes.iter().any(matches)
                    && (!targets_controlled_permanent || targets_permanent(CastRelation::You, 0))
            }
            TargetRule::MulticoloredSpell => {
                item.kind == StackKind::Spell
                    && spell_colors().is_some_and(|colors| colors.count_ones() >= 2)
            }
            TargetRule::ColorlessSpell => {
                item.kind == StackKind::Spell && spell_colors() == Some(0)
            }
            TargetRule::SpellManaValueAtMostControlledSubtype(subtype) => {
                item.kind == StackKind::Spell
                    && item.source.is_some_and(|spell| {
                        let filter = crate::cards::CountFilter {
                            subtype: Some(subtype),
                            ..crate::cards::CountFilter::controlled(0)
                        };
                        i128::from(item.mana_value())
                            <= self.count_filter_in_world(world, filter, spell.object, controller)
                    })
            }
            TargetRule::SpellCharacteristics {
                colors,
                min_mana,
                max_mana,
            } => {
                item.kind == StackKind::Spell
                    && (colors == 0 || spell_colors().is_some_and(|actual| actual & colors != 0))
                    && (min_mana..=max_mana).contains(&item.mana_value())
            }
            _ => false,
        }
    }
    pub(super) fn capture_stack_copy_departure(&mut self, card: CardId) {
        let Some(spell) = self
            .state
            .stack
            .iter()
            .find(|s| {
                s.kind == StackKind::Spell && s.source.is_some_and(|source| source.id == card)
            })
            .cloned()
        else {
            return;
        };
        for item in self
            .state
            .stack
            .iter_mut()
            .chain(self.state.pending_triggers.iter_mut())
            .chain(self.state.ordering_triggers.iter_mut())
        {
            if let Some(event) = &mut item.copy_event
                && event.spell.id == spell.id
            {
                event.spell = spell.clone();
            }
        }
    }
    /// Resolution owns the top packet separately, but it is a stack object
    /// until its resolution finishes.
    pub(super) fn stack_items_for_targets(&self) -> impl Iterator<Item = &SpellView> {
        let resolving = self.state.resolving.iter().map(|r| &r.item).filter(|item| {
            item.kind != StackKind::Spell
                || item.source.is_some_and(|source| {
                    self.state
                        .objects
                        .get(source.id as usize)
                        .is_some_and(|object| {
                            object.zone == Zone::Stack
                                && object.generation == source.object.generation
                        })
                })
        });
        legality_work::rows(&self.state.stack)
            .iter()
            .chain(resolving)
    }
    pub(super) fn bound_stack_item(&self, bound: &BoundTarget) -> Option<&SpellView> {
        self.stack_items_for_targets()
            .find(|item| match bound.target {
                Target::Stack(id) => item.id == id,
                Target::Spell(card) => {
                    item.kind == StackKind::Spell
                        && item.source.is_some_and(|source| {
                            source.id == card && Some(source.object) == bound.object
                        })
                }
                _ => false,
            })
    }

    pub(super) fn offer_target_spell_controller_exile(&mut self, item: &SpellView) {
        let controller = item.targets.iter().find_map(|bound| {
            self.bound_stack_item(bound)
                .filter(|spell| spell.kind == StackKind::Spell)
                .map(|spell| spell.controller)
        });
        let resolution = self.state.resolving.as_mut().or_rollback("resolving spell");
        if let Some(player) = controller {
            // The following instruction offers the caster a filtered free cast.
            self.state.pending = Pending::EffectOptional {
                player,
                skip_to: resolution.pc + 1,
            };
        } else {
            // A vanished target cannot grant the free cast either.
            resolution.pc += 1;
        }
    }

    pub(super) fn complete_target_spell_controller_exile(&mut self, accept: bool) -> bool {
        let Pending::EffectOptional { skip_to, .. } = self.state.pending else {
            return false;
        };
        let Some(resolution) = self.state.resolving.as_ref() else {
            return false;
        };
        if resolution.program.get(resolution.pc.saturating_sub(1))
            != Some(&Instruction::MayTargetSpellControllerExile)
        {
            return false;
        }
        let bound = resolution.item.targets.first().copied();
        let exiled = if accept {
            bound
                .and_then(|bound| self.bound_stack_item(&bound))
                .filter(|spell| spell.kind == StackKind::Spell)
                .and_then(|spell| spell.source)
                .is_some_and(|source| {
                    let event = self.move_object(source.id, Zone::Exile);
                    event.moved && event.destination == Zone::Exile
                })
        } else {
            false
        };
        if exiled {
            self.state.active_resolution_mut().pc = skip_to;
        }
        self.run_program();
        true
    }
    pub(super) fn register_delayed_stack_trigger(&mut self, item: &SpellView, ability: u16) {
        let mut delayed = item.clone();
        delayed.kind = StackKind::TriggeredAbility { ability };
        // CR 603.2d: multipliers for the initiating ability do not apply here.
        delayed.additional_triggers = 0;
        delayed.cast = None;
        delayed.is_copy = false;
        delayed.targets.clear();
        delayed.clear_initiating_event_references();
        delayed.target_type_slots = None;
        self.record_cast_mana_delayed_stack_trigger(&delayed);
        self.push_delayed_stack_trigger(delayed);
    }
    pub(super) fn push_delayed_stack_trigger(&mut self, delayed: SpellView) {
        self.state
            .stack_copy_data
            .get_or_insert_with(Default::default)
            .delayed
            .push(delayed);
    }
    /// Abandon only active choices; future delayed copy abilities keep their duration.
    pub(super) fn abandon_copy_continuations(&mut self) {
        let choice = self
            .state
            .stack_copy_data
            .as_mut()
            .and_then(|s| s.retarget.take());
        if let Some(state) = &mut self.state.stack_copy_data {
            state.cohort.clear();
        }
        self.state.nightmare_cull = None;
        if let Some(r) = choice
            && r.victim.is_none()
            && r.item.is_copy
            && r.item.kind == StackKind::Spell
            && let Some(source) = r.item.source
            && self.object_ref(source.id) == source.object
            && self.state.objects[source.id as usize].zone == Zone::Stack
            && !self.state.stack.iter().any(|s| s.id == r.item.id)
        {
            self.move_object(source.id, Zone::Exile);
        }
        self.release_stack_copy_state();
    }
    pub(super) fn expire_spell_copies(&mut self) {
        self.abandon_copy_continuations();
        if let Some(state) = &mut self.state.stack_copy_data {
            state.delayed.clear();
        }
        self.release_stack_copy_state();
    }
    fn release_stack_copy_state(&mut self) {
        if self
            .state
            .stack_copy_data
            .as_ref()
            .is_some_and(|s| s.delayed.is_empty() && s.retarget.is_none() && s.cohort.is_empty())
        {
            self.state.stack_copy_data = None;
        }
    }
    pub(super) fn capture_delayed_activation_copies(
        &mut self,
        activation: &SpellView,
        condition: TriggerCondition,
    ) {
        let Some(state) = &mut self.state.stack_copy_data else {
            return;
        };
        let mut delayed = std::mem::take(&mut state.delayed);
        let mut retained = Vec::new();
        for mut trigger in delayed.drain(..) {
            if trigger.controller == activation.controller
                && delayed_stack_event(&trigger) == Some(condition)
            {
                trigger.id = self.next_stack_id();
                trigger.copy_event = Some(Box::new(CopyEvent {
                    spell: activation.clone(),
                    amount: 1,
                }));
                self.state.pending_triggers.push(trigger);
            } else {
                retained.push(trigger);
            }
        }
        self.state
            .stack_copy_data
            .as_mut()
            .or_rollback("stack copy data")
            .delayed = retained.into();
        self.release_stack_copy_state();
    }
    pub(super) fn capture_mana_copies(&mut self, index: usize) {
        let Some(sources) = self.state.stack[index].mana_copy_sources.take() else {
            return;
        };
        // A single lot can hold arbitrarily many units, even after its
        // multipliers have left play. Each unit would clone the entire
        // spell. Hand off before expanding a packed count into triggers.
        if auto_tap::limits::active()
            && (sources.len() > auto_tap::limits::MAX_INTERACTIONS
                || sources.iter().any(|(_, amount)| *amount > 1))
        {
            auto_tap::limits::hand_off();
        }
        let spell = self.state.stack[index].clone();
        for (mut source, amount) in *sources {
            if self
                .state
                .objects
                .get(source.object.card as usize)
                .is_some_and(|o| {
                    o.zone == Zone::Battlefield
                        && self.object_ref(source.object.card) == source.object
                })
            {
                let view = self.object_view(source.object.card);
                source.facts = DamageFacts::from_view(&view);
                source.keywords = view.keywords;
                source.tapped = view.tapped;
            }
            for _ in 0..amount {
                let mut trigger = spell.clone();
                trigger.id = self.next_stack_id();
                trigger.kind = StackKind::TriggeredAbility { ability: 0 };
                trigger.source = Some(StackSourceView {
                    text_changes: self.text_at(source.object),
                    id: source.object.card,
                    object: source.object,
                    card: source.definition,
                    facts: source.facts,
                    target_lki: None,
                });
                trigger.source_keywords = source.keywords;
                trigger.source_tapped = source.tapped;
                trigger.source_attachment = None;
                trigger.source_attached_player = None;
                trigger.cast = None;
                trigger.mode = None;
                trigger.x = None;
                trigger.loyalty_x = None;
                trigger.gift = None;
                trigger.cast_event = None;
                trigger.mana_copy_sources = None;
                trigger.mana_provenance = None;
                trigger.source_counter_lki = None;
                trigger.source_quantity_lki = None;
                trigger.event_object = None;
                trigger.target_controller_lki = None;
                trigger.targeting_lki = None;
                trigger.is_copy = false;
                trigger.targets.clear();
                trigger.target_type_slots = None;
                trigger.controller = source.controller;
                trigger.copy_event = Some(Box::new(CopyEvent {
                    spell: spell.clone(),
                    amount: 1,
                }));
                self.state.pending_triggers.push(trigger);
            }
        }
    }
    pub(super) fn capture_cast_callbacks(
        &mut self,
        stack: Option<usize>,
        first_trigger: usize,
        cast_event: Option<CastPaymentEvent>,
        spell_subtypes: GrantedSubtypes,
    ) {
        let Some(index) = stack else { return };
        let spell = self.state.stack[index].clone();
        let instant_or_sorcery = CastFilter::InstantSorcery.matches(
            spell
                .source
                .or_rollback("object-backed spell or trigger")
                .card,
        );
        let repeated = self
            .state
            .stack_copy_data
            .as_ref()
            .map_or_else(Vec::new, |state| {
                state
                    .delayed
                    .iter()
                    .filter(|trigger| {
                        trigger.controller == spell.controller && delayed_copy_all_spells(trigger)
                    })
                    .cloned()
                    .collect::<Vec<_>>()
            });
        // Repeated triggers, like printed ones, capture the causing spell
        // below. Their trigger filter determines which casts reach this point.
        for mut trigger in repeated {
            trigger.id = self.next_stack_id();
            self.state.pending_triggers.push(trigger);
        }
        let prior = self.state.players[spell.controller.index()]
            .instant_sorcery_cast_this_turn
            .saturating_sub(1);
        let earlier_spells = self.earlier_spells_this_turn();
        let copy_count = |count| match count {
            SpellCopyCount::Fixed(amount) => Some(u64::from(amount)),
            SpellCopyCount::EarlierSpellsThisTurn => Some(earlier_spells),
            SpellCopyCount::EarlierInstantsAndSorceries => instant_or_sorcery.then_some(prior),
            SpellCopyCount::ChosenX => {
                instant_or_sorcery.then_some(u64::from(spell.x.unwrap_or(0)))
            }
            SpellCopyCount::RangedSacrifices => spell.cast.map(|cast| cast.ranged_sacrifices),
        };
        for trigger in &mut self.state.pending_triggers[first_trigger..] {
            if let Some(event) = cast_event
                && let StackKind::TriggeredAbility { ability } = trigger.kind
                && trigger.source.is_some()
                && let Some(template) = trigger
                    .trigger_definition()
                    .triggers()
                    .get(usize::from(ability))
            {
                trigger.bind_cast_spell_subtypes(template.program, event, spell_subtypes);
            }
            let Some((_, program)) = trigger.program() else {
                continue;
            };
            if let Some(amount) = program.iter().find_map(|i| match i {
                Instruction::CopyCapturedSpell { count, .. } => copy_count(*count),
                Instruction::CopyCastSpellForOtherInstantsSorceriesThisTurn
                    if instant_or_sorcery =>
                {
                    // The spell must be captured even when nobody has cast another spell yet.
                    Some(prior)
                }
                Instruction::FlipCoinForCapturedSpell { .. }
                | Instruction::MayCopyCastSpellWithKeywords(_)
                | Instruction::MayCopyCastSpellTargetingSource
                | Instruction::CopyOneOtherControlledCastTarget
                | Instruction::CopyCastSpellToOtherCreature
                | Instruction::CopyCastSpellToEachOtherCreature
                | Instruction::CopyCastSpellToEachOtherCreatureYouControl => Some(1),
                _ => None,
            }) {
                trigger.copy_event = Some(Box::new(CopyEvent {
                    spell: spell.clone(),
                    amount,
                }));
            }
        }
        let Some(state) = &mut self.state.stack_copy_data else {
            return;
        };
        let creature_cast = cast_event.filter(|event| CastFilter::Creature.matches(event.card));
        let mut delayed = std::mem::take(&mut state.delayed);
        let mut retained = Vec::new();
        for mut trigger in delayed.drain(..) {
            let StackKind::TriggeredAbility { ability } = trigger.kind else {
                unreachable!("registered delayed callback is a triggered ability");
            };
            let ability = &trigger.trigger_definition().triggers()[usize::from(ability)];
            let condition = ability.condition.event();
            let matching_type = match condition {
                TriggerCondition::DelayedSpellCastCreature => creature_cast.is_some(),
                TriggerCondition::DelayedInstantSorceryCastFromOwnHand => {
                    instant_or_sorcery && cast_event.is_some_and(|event| event.cast_from_own_hand)
                }
                TriggerCondition::DelayedInstantSorceryCastManaValueAtMost { maximum } => {
                    instant_or_sorcery
                        && !spell.is_copy
                        && cast_event.is_some_and(|event| event.mana_value <= maximum)
                }
                TriggerCondition::DelayedSpellCastAny => true,
                TriggerCondition::DelayedExhaustAbilityActivated => false,
                TriggerCondition::DelayedInstantSorceryOrLoyalty => {
                    instant_or_sorcery && !spell.is_copy
                }
                TriggerCondition::DelayedSpellCastSubtype(subtype) => {
                    cast_event.is_some_and(|event| spell_subtypes.has(event.card, subtype))
                }
                _ => instant_or_sorcery,
            };
            if delayed_copy_all_spells(&trigger) || !matching_type {
                retained.push(trigger);
                continue;
            }
            if trigger.controller == spell.controller
                && (!delayed_copy_reads_source_power(&trigger) || {
                    let power = if self.on_battlefield(
                        trigger
                            .source
                            .or_rollback("object-backed spell or trigger")
                            .object
                            .card,
                    ) && self.object_ref(
                        trigger
                            .source
                            .or_rollback("object-backed spell or trigger")
                            .object
                            .card,
                    ) == trigger
                        .source
                        .or_rollback("object-backed spell or trigger")
                        .object
                    {
                        self.stats(
                            trigger
                                .source
                                .or_rollback("object-backed spell or trigger")
                                .object
                                .card,
                        )
                        .power
                    } else {
                        trigger
                            .source
                            .or_rollback("object-backed spell or trigger")
                            .facts
                            .power
                    };
                    i128::from(spell.mana_value()) <= power
                })
            {
                trigger.id = self.next_stack_id();
                let needs_cast_event = matches!(
                    condition,
                    TriggerCondition::DelayedSpellCastCreature
                        | TriggerCondition::DelayedInstantSorceryCastFromOwnHand
                );
                if needs_cast_event {
                    let event = cast_event.or_rollback("matched committed cast");
                    trigger.refer_objects([event.object]);
                    trigger.cast_event = Some(Box::new(event));
                    trigger.x = spell.x;
                }
                let copy_amount =
                    ability
                        .program
                        .iter()
                        .find_map(|instruction| match instruction {
                            Instruction::CopyCapturedSpell { count, .. } => copy_count(*count),
                            _ => None,
                        });
                if !needs_cast_event || copy_amount.is_some() {
                    trigger.copy_event = Some(Box::new(CopyEvent {
                        spell: spell.clone(),
                        amount: copy_amount.unwrap_or(1),
                    }));
                }
                self.state.pending_triggers.push(trigger);
            } else {
                retained.push(trigger);
            }
        }
        self.state
            .stack_copy_data
            .as_mut()
            .or_rollback("stack copy data")
            .delayed = retained.into();
        self.release_stack_copy_state();
    }
    pub(super) fn allocate_spell_copy(
        &mut self,
        template: &SpellView,
        controller: Player,
    ) -> SpellView {
        assert_eq!(template.kind, StackKind::Spell);
        let (card, generation) = if let Some(slot) = self.replay_frozen_mana_copy_slot() {
            slot
        } else if let Some(id) = self.state.free_tokens.pop() {
            (id, self.state.objects[id as usize].generation)
        } else {
            (
                CardId::try_from(self.state.objects.len()).capacity("object slots exhausted"),
                0,
            )
        };
        self.record_cast_mana_allocation(card, generation);
        let object = Object {
            card: template
                .source
                .or_rollback("object-backed spell or trigger")
                .card,
            copy_kind: CopyKind::Spell,
            owner: controller,
            controller,
            zone: Zone::Stack,
            generation,
            phased_out_under: None,
            phased_out_indirectly: false,
            tapped: false,
            summoning_sick: false,
            flashback: false,
            entered_from_cast_spell: false,
            entered_kicked: false,
            cast_marker: None,
            damage: 0,
            damaged_this_turn: false,
            damage_dealt_this_turn: DamageDealtThisTurn::None,
            targeted_this_turn_by: 0,
            exerted_this_turn: false,
            incarnation_history: IncarnationHistory::EMPTY,
            deathtouch_since_sba: false,
            growth: Stats::default(),
            gained_keywords: Keywords::NONE,
            text_changes: Default::default(),
            counters: InitialCounters::default(),
            used_abilities: 0,
            loyalty_usage: LoyaltyUsage::UNUSED,
            class_level: 1,
            attached_to: None,
            attached_to_player: None,
        };
        if card as usize == self.state.objects.len() {
            self.state.objects.push(object);
        } else {
            self.state.objects[card as usize] = object;
        }
        let mut copy = template.clone();
        copy.id = self.next_stack_id();
        let source = copy
            .source
            .as_mut()
            .or_rollback("a copied spell has an object source");
        source.id = card;
        source.object = self.object_ref(card);
        source.facts.controller = controller;
        copy.controller = controller;
        copy.is_copy = true;
        if let Some(cast) = &mut copy.cast {
            cast.record_payment([0; 6], 0);
            cast.first_spell_cast_this_game = false;
            cast.cast_ordinal = 0;
            cast.cast_from_own_hand = false;
            cast.was_foretold = false;
            cast.cast_during_casters_main_phase = false;
            cast.controlled_subtype_at_cast = false;
            cast.modified_creatures_at_cast = 0;
            cast.behold_exiled = None;
            // The permission-created replacement is external to copiable values.
            cast.exile_on_graveyard = false;
            cast.permission_enters_tapped = false;
            cast.bottom_on_graveyard = false;
            cast.return_to_hand_on_resolution = false;
            cast.spend_any_mana = false;
            cast.treasure_mana_only = false;
            cast.color_payment_source = None;
            cast.spend_any_color = false;
        }
        copy.copy_event = None;
        copy.mana_copy_sources = None;
        copy.mana_provenance = None;
        copy.record_delved_keywords(template.delved_keywords());
        copy.cast_event = None;
        if template
            .source
            .or_rollback("object-backed spell or trigger")
            .card
            .kind_mask()
            & crate::cards::PERMANENT_KINDS
            != 0
        {
            let recipe = template
                .source_copy_recipe
                .as_deref()
                .copied()
                .unwrap_or_else(|| {
                    CopyRecipe::new(
                        template
                            .source
                            .or_rollback("object-backed spell or trigger")
                            .card,
                    )
                });
            self.set_copy_recipe(
                copy.source
                    .or_rollback("object-backed spell or trigger")
                    .object,
                recipe,
            );
            copy.source_copy_recipe = Some(Box::new(recipe));
        }
        // Source keywords are an LKI snapshot, not copied characteristics.
        // Evaluate after installing the recipe so the new spell has its own
        // copiable values and the continuous effects of its own controller.
        copy.source_keywords = self.keywords(card);
        copy.source
            .as_mut()
            .or_rollback("object source")
            .facts
            .granted_subtypes = self.granted_subtypes(card);
        copy
    }
    pub(super) fn copy_target_spell(
        &mut self,
        item: &SpellView,
        group: u16,
        copier: Option<Player>,
        retarget: bool,
        exceptions: CopyExceptions,
    ) -> bool {
        let Some(template) = item
            .targets
            .iter()
            .find(|b| b.group == group)
            .and_then(|b| self.bound_stack_item(b))
            .cloned()
        else {
            return false;
        };
        if template
            .source
            .or_rollback("object-backed spell or trigger")
            .card
            .spell_cannot_be_copied()
        {
            return false;
        }
        // The targeted spell can change hands between announcement and
        // resolution. Read its controller from the exact live stack entry.
        let mut copy = self.allocate_spell_copy(&template, copier.unwrap_or(template.controller));
        if exceptions != CopyExceptions::NONE {
            let mut recipe = copy
                .source_copy_recipe
                .as_deref()
                .copied()
                .unwrap_or_else(|| {
                    CopyRecipe::new(
                        copy.source
                            .or_rollback("object-backed spell or trigger")
                            .card,
                    )
                });
            recipe = recipe.with_exceptions(exceptions);
            self.set_copy_recipe(
                copy.source
                    .or_rollback("object-backed spell or trigger")
                    .object,
                recipe,
            );
            copy.source_copy_recipe = Some(Box::new(recipe));
            if exceptions.sacrifice_abilities != 0
                || exceptions.conditional_sacrifice_abilities != 0
            {
                copy.source_keywords = copy.source_keywords.union(Keywords::HASTE);
            }
        }
        self.state.stack_copy_data.get_or_insert_default().retarget = Some(Retarget {
            item: copy,
            template,
            remaining: 0,
            victim: None,
            required_target: None,
            keywords: Keywords::NONE,
        });
        if retarget {
            self.advance_copy_targets()
        } else {
            self.commit_stack_targets();
            self.release_stack_copy_state();
            false
        }
    }
    pub(super) fn copy_target_spell_or_ability(&mut self, item: &SpellView, group: u16) -> bool {
        let Some(kind) = item
            .targets
            .iter()
            .find(|bound| bound.group == group)
            .and_then(|bound| self.bound_stack_item(bound))
            .map(|target| target.kind)
        else {
            return false;
        };
        if kind == StackKind::Spell {
            self.copy_target_spell(
                item,
                group,
                Some(item.controller),
                true,
                CopyExceptions::NONE,
            )
        } else {
            self.copy_target_ability(item, group, 1)
        }
    }

    pub(super) fn copy_target_ability(
        &mut self,
        item: &SpellView,
        group: u16,
        amount: u64,
    ) -> bool {
        let Some(template) = item
            .targets
            .iter()
            .find(|bound| bound.group == group)
            .and_then(|bound| self.bound_stack_item(bound))
            .cloned()
        else {
            return false;
        };
        self.begin_ability_copies(template, item.controller, amount)
    }

    pub(super) fn copy_captured_activated_ability(
        &mut self,
        item: &SpellView,
        amount: u64,
    ) -> bool {
        let Some(event) = item.copy_event.as_ref() else {
            return false;
        };
        let template = self
            .state
            .stack
            .iter()
            .find(|candidate| {
                candidate.id == event.spell.id
                    && matches!(candidate.kind, StackKind::ActivatedAbility { .. })
            })
            .cloned()
            .unwrap_or_else(|| event.spell.clone());
        if !matches!(template.kind, StackKind::ActivatedAbility { .. }) {
            return false;
        }
        self.begin_ability_copies(template, item.controller, amount)
    }

    pub(super) fn copy_captured_stack_object(&mut self, item: &SpellView, amount: u16) -> bool {
        let Some(event) = item.copy_event.as_deref() else {
            return false;
        };
        let amount = u64::from(amount);
        match event.spell.kind {
            StackKind::Spell => self.copy_event_amount(
                event,
                amount,
                item.controller,
                true,
                CapturedSpellModification::None,
            ),
            StackKind::ActivatedAbility { .. } => {
                self.copy_captured_activated_ability(item, amount)
            }
            _ => false,
        }
    }

    pub(super) fn capture_observed_trigger(&self, item: &mut SpellView) {
        // The first APNAP pass has announced the cause's choices by now. An
        // ability removed during announcement has no copyable stack packet.
        if let Some(original) = self.live_related_triggered_ability(item) {
            item.copy_event = Some(Box::new(CopyEvent {
                spell: original.clone(),
                amount: 1,
            }));
        }
    }

    fn live_related_triggered_ability(&self, item: &SpellView) -> Option<&SpellView> {
        let link = item.related_stack?;
        self.state.stack.iter().find(|candidate| {
            candidate.id == link.id
                && matches!(
                    candidate.kind,
                    StackKind::TriggeredAbility { .. }
                        | StackKind::GrantedMadness
                        | StackKind::DecayedAttack
                )
        })
    }

    pub(super) fn related_triggered_ability<'a>(
        &'a self,
        item: &'a SpellView,
    ) -> Option<&'a SpellView> {
        self.live_related_triggered_ability(item)
            .or_else(|| item.copy_event.as_deref().map(|event| &event.spell))
    }

    pub(super) fn copy_related_triggered_ability(&mut self, item: &SpellView) -> bool {
        self.related_triggered_ability(item)
            .cloned()
            .is_some_and(|template| self.begin_ability_copies(template, item.controller, 1))
    }

    fn begin_ability_copies(
        &mut self,
        template: SpellView,
        controller: Player,
        amount: u64,
    ) -> bool {
        if amount == 0 || template.kind == StackKind::Spell {
            return false;
        }
        if let StackKind::ActivatedAbility { ability } = template.kind
            && template.source.is_some_and(|source| {
                source
                    .card
                    .activation(ability)
                    .program
                    .contains(&Instruction::ActivationCannotBeCopied)
            })
        {
            return false;
        }
        let copy = self.allocate_ability_copy(&template, controller);
        self.state.stack_copy_data.get_or_insert_default().retarget = Some(Retarget {
            item: copy,
            template,
            remaining: amount - 1,
            victim: None,
            required_target: None,
            keywords: Keywords::NONE,
        });
        self.advance_copy_targets()
    }

    /// Copies retain the physical source, paid-cost facts and declared choices.
    fn allocate_ability_copy(&mut self, template: &SpellView, controller: Player) -> SpellView {
        let mut copy = template.clone();
        copy.id = self.next_stack_id();
        if let Some(facts) = &mut copy.source_quantity_lki
            && facts.source_tap_duration_ended.is_some()
        {
            facts.source_tap_duration_ended = Some(copy.source.is_none_or(|source| {
                !self.on_battlefield(source.id)
                    || self.object_ref(source.id) != source.object
                    || !self.state.objects[source.id as usize].tapped
            }));
        }
        if let Some(facts) = &mut copy.source_quantity_lki
            && facts.source_presence_lost.is_some()
        {
            facts.source_presence_lost = Some(copy.source.is_none_or(|source| {
                !self.on_battlefield(source.id) || self.object_ref(source.id) != source.object
            }));
        }
        if let Some(facts) = &mut copy.source_quantity_lki
            && facts.source_control_lost.is_some()
        {
            facts.source_control_lost = Some(copy.source.is_none_or(|source| {
                !self.on_battlefield(source.id)
                    || self.object_ref(source.id) != source.object
                    || self.state.objects[source.id as usize].controller != controller
            }));
        }
        copy.controller = controller;
        copy.is_copy = true;
        copy.activation_mana_payment = Default::default();
        copy
    }

    fn ability_source_kinds(&self, item: &SpellView) -> u16 {
        let Some(source) = item.source() else {
            return 0;
        };
        self.state
            .objects
            .get(source.object.card as usize)
            .filter(|object| object.generation == source.object.generation)
            .map_or(source.facts.kinds, |_| {
                self.current_kinds(source.object.card)
            })
    }
    pub(super) fn captured_copy_template<'a>(
        &'a self,
        item: &'a SpellView,
    ) -> Option<&'a SpellView> {
        let event = item
            .copy_event
            .as_deref()
            .filter(|event| event.amount > 0)?;
        self.copyable_event_template(event)
    }

    /// A permanent can remain a spell's target even after becoming illegal for that spell.
    /// Use the spell's latest target declarations, including its final declarations on departure.
    pub(super) fn is_other_controlled_cast_target(
        &self,
        item: &SpellView,
        object: ObjectRef,
    ) -> bool {
        let Some(event) = &item.copy_event else {
            return false;
        };
        let spell = self
            .state
            .stack
            .iter()
            .find(|spell| spell.id == event.spell.id)
            .unwrap_or(&event.spell);
        item.source.is_some_and(|source| source.object != object)
            && self.on_battlefield(object.card)
            && self.object_ref(object.card) == object
            && self.state.objects[object.card as usize].controller == item.controller
            && spell.targets.iter().any(|bound| {
                bound.object == Some(object) && bound.target == Target::Card(object.card)
            })
    }

    fn copyable_event_template<'a>(&'a self, event: &'a CopyEvent) -> Option<&'a SpellView> {
        let template = self
            .state
            .stack
            .iter()
            .find(|spell| spell.id == event.spell.id)
            .unwrap_or(&event.spell);
        (!template.source?.card.spell_cannot_be_copied()).then_some(template)
    }

    pub(super) fn copy_resolving_spell(&mut self, spell: SpellView, controller: Player) -> bool {
        self.copy_event_amount(
            &CopyEvent { spell, amount: 1 },
            1,
            controller,
            true,
            CapturedSpellModification::None,
        )
    }

    pub(super) fn copy_captured_spell(
        &mut self,
        item: &SpellView,
        retarget: bool,
        modification: CapturedSpellModification,
    ) -> bool {
        let Some(event) = item.copy_event.as_deref() else {
            return false;
        };
        self.copy_event_amount(event, event.amount, item.controller, retarget, modification)
    }

    pub(super) fn copy_for_other_instants_sorceries(&mut self, item: &SpellView) -> bool {
        let Some(event) = item.copy_event.as_deref() else {
            return false;
        };
        let casts = self.state.players[item.controller.index()].instant_sorcery_cast_this_turn;
        let own_original = event
            .spell
            .cast
            .is_some_and(|cast| cast.caster == item.controller);
        self.copy_event_amount(
            event,
            casts.saturating_sub(u64::from(own_original)),
            item.controller,
            true,
            CapturedSpellModification::None,
        )
    }

    fn copy_event_amount(
        &mut self,
        event: &CopyEvent,
        amount: u64,
        controller: Player,
        retarget: bool,
        modification: CapturedSpellModification,
    ) -> bool {
        if amount == 0 {
            return false;
        }
        let Some(template) = self.copyable_event_template(event).cloned() else {
            return false;
        };
        let mut copy = self.allocate_spell_copy(&template, controller);
        let copy_source = copy.source.or_rollback("allocated spell copy has a source");
        let keywords = match modification {
            CapturedSpellModification::Nonlegendary
            | CapturedSpellModification::NonlegendaryWithStartingLoyalty(_)
            | CapturedSpellModification::AddType(_) => {
                debug_assert_eq!(amount, 1);
                let mut recipe = copy
                    .source_copy_recipe
                    .as_deref()
                    .copied()
                    .unwrap_or_else(|| CopyRecipe::new(copy_source.card));
                if let CapturedSpellModification::AddType(kind) = modification {
                    recipe = recipe.with_exceptions(CopyExceptions {
                        add_card_types: kind.mask(),
                        ..CopyExceptions::NONE
                    });
                } else {
                    let mut overrides = recipe.overrides.unwrap_or(CopyOverrides::NONE);
                    overrides.legendary = Some(false);
                    recipe.overrides = Some(overrides);
                    if let CapturedSpellModification::NonlegendaryWithStartingLoyalty(loyalty) =
                        modification
                    {
                        recipe.starting_loyalty = Some(loyalty);
                    }
                }
                self.set_copy_recipe(copy_source.object, recipe);
                copy.source_copy_recipe = Some(Box::new(recipe));
                Keywords::NONE
            }
            CapturedSpellModification::PermanentHaste => {
                debug_assert_eq!(amount, 1);
                if PermanentType::ALL
                    .into_iter()
                    .any(|kind| copy_source.card.kind_mask() & kind.mask() != 0)
                {
                    self.grant_stack_keywords_expiring(copy_source.object, Keywords::HASTE, None);
                }
                Keywords::NONE
            }
            CapturedSpellModification::OriginalAndCopies(keywords) => keywords,
            CapturedSpellModification::None => Keywords::NONE,
        };
        // These are ordinary ability grants, not copiable values. The original
        // receives its grant only while its exact stack incarnation still exists.
        if keywords != Keywords::NONE {
            if let Some(original) = self
                .state
                .stack
                .iter()
                .find(|spell| spell.id == event.spell.id)
                .and_then(|spell| spell.source)
            {
                self.grant_stack_keywords_expiring(original.object, keywords, None);
            }
            self.grant_stack_keywords_expiring(
                copy.source.or_rollback("object source").object,
                keywords,
                None,
            );
        }
        self.state
            .stack_copy_data
            .get_or_insert_with(Default::default)
            .retarget = Some(Retarget {
            item: copy,
            template,
            remaining: amount - 1,
            victim: None,
            required_target: None,
            keywords,
        });
        if retarget {
            self.advance_copy_targets()
        } else {
            // Targets, modes, X and distributions are inherited verbatim, even
            // if targets became illegal. No target-choice Pending is exposed.
            while self
                .state
                .stack_copy_data
                .as_ref()
                .is_some_and(|s| s.retarget.is_some())
            {
                self.commit_stack_targets();
            }
            self.release_stack_copy_state();
            false
        }
    }
    pub(super) fn change_single_stack_target(&mut self, item: &SpellView) -> bool {
        let Some(victim) = item
            .targets
            .first()
            .and_then(|b| self.bound_stack_item(b))
            .filter(|v| v.targets.len() == 1)
            .cloned()
        else {
            return false;
        };
        self.start_existing_spell_retarget(victim, false, None)
    }

    pub(super) fn change_one_stack_target_to_source(&mut self, item: &SpellView) -> bool {
        let Some(source) = item.source.map(|source| source.object) else {
            return false;
        };
        if !self.on_battlefield(source.card) || self.object_ref(source.card) != source {
            return false;
        }
        let Some(victim) = item
            .targets
            .first()
            .and_then(|bound| self.bound_stack_item(bound))
            .filter(|victim| !victim.targets.is_empty())
            .cloned()
        else {
            return false;
        };
        self.start_existing_spell_retarget(victim, true, Some(source))
    }

    pub(super) fn change_target_spell_targets(&mut self, item: &SpellView) -> bool {
        let [bound] = item.targets.as_slice() else {
            return false;
        };
        let Some(victim) = self
            .bound_stack_item(bound)
            .filter(|victim| victim.kind == StackKind::Spell && !victim.targets.is_empty())
            .cloned()
        else {
            return false;
        };
        self.start_existing_spell_retarget(victim, true, None)
    }

    /// Targeting copy callbacks retain the exact source's departure types.
    /// Callbacks that read source power also retain the remaining facts.
    pub(super) fn capture_delayed_copy_source_departure(&mut self, before: &ObjectView) {
        if let Some(state) = &mut self.state.stack_copy_data {
            for item in &mut state.delayed {
                if item.remember_source_types_at_departure(before)
                    && delayed_copy_reads_source_power(item)
                {
                    item.source
                        .as_mut()
                        .or_rollback("delayed source exists")
                        .facts = DamageFacts::from_view(before);
                    item.source_keywords = before.keywords;
                    item.source_tapped = before.tapped;
                }
            }
        }
    }
    pub(super) fn cast_spell_exchange(&self, item: &SpellView) -> Option<(ObjectRef, usize)> {
        let (source, _) = item.source_identity()?;
        let event = item.cast_event.as_deref()?;
        let index = self.state.stack.iter().position(|spell| {
            spell.kind == StackKind::Spell
                && spell.id == event.stack_id
                && spell
                    .source
                    .is_some_and(|origin| origin.object == event.object)
        })?;
        (self.on_battlefield(source.card)
            && self.object_ref(source.card) == source
            && self.state.objects[event.object.card as usize].zone == Zone::Stack
            && self.object_ref(event.object.card) == event.object
            && self.state.objects[source.card as usize].controller
                != self.state.stack[index].controller)
            .then_some((source, index))
    }

    pub(super) fn exchange_control_with_cast_spell(&mut self, item: &SpellView) -> bool {
        let Some((source, index)) = self.cast_spell_exchange(item) else {
            return false;
        };
        // Preserve the original caster and cost receipt. Only the spell changes
        // controller, never an ability with a coincident source on the stack.
        let controller = self.state.objects[source.card as usize].controller;
        let spell = &self.state.stack[index];
        let old = spell.controller;
        let object = spell.source.or_rollback("cast spell source").object;
        self.begin_control_transfer(object, controller);
        self.state.stack[index].controller = controller;
        self.state.objects[object.card as usize].controller = controller;
        self.record_fixed_control_batch([(source, old)]);
        // The trigger's controller chooses. Relations are evaluated for the
        // spell's new controller, including when no targets can be changed.
        self.change_cast_spell_targets(item)
    }

    pub(super) fn change_cast_spell_targets(&mut self, item: &SpellView) -> bool {
        let Some(victim) = item
            .cast_event
            .as_ref()
            .and_then(|event| {
                self.state
                    .stack
                    .iter()
                    .find(|spell| spell.kind == StackKind::Spell && spell.id == event.stack_id)
            })
            .cloned()
        else {
            return false;
        };
        self.start_existing_spell_retarget(victim, true, None)
    }

    fn start_existing_spell_retarget(
        &mut self,
        victim: SpellView,
        optional: bool,
        required_target: Option<ObjectRef>,
    ) -> bool {
        let id = victim.id;
        self.state.stack_copy_data.get_or_insert_default().retarget = Some(Retarget {
            item: victim.clone(),
            template: victim,
            remaining: 0,
            victim: Some((id, optional)),
            required_target,
            keywords: Keywords::NONE,
        });
        self.advance_copy_targets()
    }

    pub(super) fn change_single_cast_spell_target_to_attached(&mut self, item: &SpellView) {
        let (Some(cast), Some(recipient)) = (&item.cast_event, self.attached_permanent(item))
        else {
            return;
        };
        let Some(index) = legality_work::rows(&self.state.stack)
            .iter()
            .position(|spell| spell.kind == StackKind::Spell && spell.id == cast.stack_id)
        else {
            return;
        };
        let template = &self.state.stack[index];
        let [old] = template.targets.as_slice() else {
            return;
        };
        let target = Target::Card(recipient);
        let mut new = self.bind_target(target);
        new.group = old.group;
        if new == *old {
            return;
        }
        let Some(spec) = self.target_spec(template).group(old.group) else {
            return;
        };
        if !self.item_target_matches(template, spec.rule, target)
            || self.target_fits_assigned_slot(template, 0, spec.rule, target) == Some(false)
        {
            return;
        }
        let previous = [*old];
        let mut changed = template.clone();
        changed.retarget_allocation(template, 0, new);
        changed.targets[0] = new;
        if !self.stack_target_relations_hold(&changed, 0) {
            return;
        }
        self.acquire_stack_target_set(&changed, &previous, None);
        self.state.stack[index] = changed;
    }

    pub(super) fn delayed_spell_copy_view(&self) -> Vec<SpellView> {
        self.state
            .stack_copy_data
            .as_ref()
            .map_or_else(Vec::new, |s| s.delayed.to_vec())
    }
    pub(super) fn retarget_view(&self) -> Option<RetargetView> {
        let r = self.state.stack_copy_data.as_ref()?.retarget.as_ref()?;
        Some(RetargetView {
            item: r.item.clone(),
            original: r.template.targets.clone(),
            victim: r.victim.map(|(id, _)| id),
            required_target: r.required_target,
            remaining_copies: r.remaining,
        })
    }
    fn stack_target_relations_hold(&self, item: &SpellView, index: usize) -> bool {
        let bound = item.targets[index];
        let plan = self.target_spec(item);
        let Some(spec) = plan.group(bound.group) else {
            return false;
        };
        if let Some(fits) = self.target_fits_assigned_slot(item, index, spec.rule, bound.target) {
            return self.same_target_object(bound) && fits;
        }
        if matches!(
            spec.rule.group_constraint(),
            Some(
                TargetGroupConstraint::TotalManaValueAtMost(_)
                    | TargetGroupConstraint::TotalPowerAtMost(_)
            )
        ) {
            // A retained target can be illegal (for example, it gained
            // hexproof) while still being part of the final target set. Count
            // its current value when checking a newly selected target.
            // CR 115.7d–e and XMage's total-value helper support this reading;
            // neither is a card-specific ruling for this interaction. Targets
            // that left the zone or changed incarnation remain excluded.
            let other_present: Vec<_> = legality_work::rows(&item.targets)
                .iter()
                .enumerate()
                .filter(|(i, other)| *i != index && self.same_target_object(**other))
                .map(|(_, bound)| *bound)
                .collect();
            return self.target_group_compatible(
                spec.rule,
                bound.group,
                &other_present,
                bound.target,
            );
        }
        if matches!(
            spec.rule.group_constraint(),
            Some(
                TargetGroupConstraint::SameGraveyard
                    | TargetGroupConstraint::SharedCardType
                    | TargetGroupConstraint::SharesCardTypeWithGroup(_)
                    | TargetGroupConstraint::SharedPermanentType
                    | TargetGroupConstraint::OtherThanGroup(_)
                    | TargetGroupConstraint::OptionalOtherThanEarlierGroups
                    | TargetGroupConstraint::DistinctOccurrences
            )
        ) {
            self.target_group_compatible(
                spec.rule,
                bound.group,
                &legality_work::rows(&item.targets)
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| *i != index)
                    .map(|(_, b)| *b)
                    .collect::<Vec<_>>(),
                bound.target,
            )
        } else {
            self.resolution_target_relations_hold(item, bound, plan, false)
        }
    }
    /// CR 115.7 permits unchanged illegal targets. A changed slot cannot
    /// duplicate another target in its group, including an inherited one.
    /// Two stable radix passes preserve the entire object incarnation and
    /// stack serial without probing the other targets once per changed slot.
    fn distinct_stack_targets(item: &SpellView, template: Option<&SpellView>) -> bool {
        if item.targets.len() < 2 {
            return true;
        }
        let mut indices: Vec<_> = (0..item.targets.len()).collect();
        linear::order(&mut indices, |&i| linear::identity(item.targets[i].object));
        linear::order(&mut indices, |&i| linear::bound(&item.targets[i]));
        indices.windows(2).all(|pair| {
            let (i, j) = (pair[0], pair[1]);
            item.targets[i] != item.targets[j]
                || template.is_some_and(|old| {
                    item.targets[i] == old.targets[i] && item.targets[j] == old.targets[j]
                })
        })
    }

    fn retarget_relations(&self, item: &SpellView, plan: TargetPlan) -> RetargetRelations {
        use TargetGroupConstraint::*;
        let mut relations = RetargetRelations::default();
        let stats = std::cell::OnceCell::new();
        for &bound in &item.targets {
            let Some(constraint) = plan
                .group(bound.group)
                .and_then(|spec| spec.rule.group_constraint())
            else {
                continue;
            };
            if !matches!(
                constraint,
                TotalPowerAtMost(_)
                    | TotalManaValueAtMost(_)
                    | DistinctManaValues
                    | SameGraveyard
                    | SameController
            ) {
                continue;
            }
            let group = usize::from(bound.group);
            legality_work::grow_with(&mut relations.groups, group + 1, RetargetGroup::default);
            let facts = &mut relations.groups[group];
            // SameGraveyard uses the physical owner even when a target left.
            // The other constraints count only retained live incarnations.
            if constraint != SameGraveyard && !self.same_target_object(bound) {
                continue;
            }
            let Target::Card(id) = bound.target else {
                facts.invalid_kind = true;
                continue;
            };
            match constraint {
                TotalPowerAtMost(_) => {
                    let query = stats
                        .get_or_init(|| self.characteristic_query().with_stat_provider_index());
                    facts.amount = facts
                        .amount
                        .checked_add(query.stats(id).power)
                        .capacity("target power total exhausted");
                }
                TotalManaValueAtMost(_) => {
                    facts.amount += i128::from(self.object_mana_value(id));
                }
                DistinctManaValues => {
                    let key = retarget_mana_value(bound.group, self.object_mana_value(id));
                    *relations.mana_value_counts.entry(key) += 1;
                }
                SameGraveyard => {
                    if let Some(object) = self.state.objects.get(id as usize) {
                        facts.seats |= 1 << object.owner.index();
                    } else {
                        facts.invalid_kind = true;
                    }
                }
                SameController => {
                    let object = &self.state.objects[id as usize];
                    if object.zone == Zone::Battlefield {
                        facts.seats |= 1 << object.controller.index();
                    }
                }
                _ => unreachable!(),
            }
        }
        relations
    }

    fn retarget_group_holds(
        &self,
        item: &SpellView,
        index: usize,
        rule: TargetRule,
        relations: &RetargetRelations,
    ) -> bool {
        use TargetGroupConstraint::*;
        let bound = item.targets[index];
        let Some(constraint) = rule.group_constraint() else {
            return true;
        };
        if !matches!(
            constraint,
            TotalPowerAtMost(_)
                | TotalManaValueAtMost(_)
                | DistinctManaValues
                | SameGraveyard
                | SameController
        ) {
            return self.stack_target_relations_hold(item, index);
        }
        let Some(facts) = relations.groups.get(usize::from(bound.group)) else {
            return false;
        };
        let Target::Card(id) = bound.target else {
            return false;
        };
        if facts.invalid_kind {
            return false;
        }
        match constraint {
            TotalPowerAtMost(maximum) => facts.amount <= i128::from(maximum),
            TotalManaValueAtMost(maximum) => facts.amount <= i128::from(maximum),
            DistinctManaValues => {
                self.same_target_object(bound)
                    && relations
                        .mana_value_counts
                        .get(retarget_mana_value(bound.group, self.object_mana_value(id)))
                        == Some(&1)
            }
            SameGraveyard => {
                let object = &self.state.objects[id as usize];
                object.zone == Zone::Graveyard && facts.seats == 1 << object.owner.index()
            }
            SameController => {
                let object = &self.state.objects[id as usize];
                object.zone == Zone::Battlefield
                    && self.same_target_object(bound)
                    && facts.seats == 1 << object.controller.index()
            }
            _ => unreachable!(),
        }
    }

    fn stack_targets_finished(&self, r: &Retarget) -> bool {
        let changed = r
            .item
            .targets
            .iter()
            .zip(&r.template.targets)
            .any(|(a, b)| a != b);
        if !changed {
            // CR 115.7d permits retaining the complete original binding set,
            // even if individual inherited targets have become illegal.
            return r.victim.is_none_or(|(_, optional)| optional);
        }
        if !Self::distinct_stack_targets(&r.item, Some(&r.template)) {
            return false;
        }
        let plan = self.target_spec(&r.item);
        // CR 115.7d–e still counts a retained live target toward its
        // group's budget, even if it gained hexproof. An incarnation that
        // left does not consume the budget. Share these facts across slots.
        let relations = self.retarget_relations(&r.item, plan);
        let originals = self.retarget_relations(&r.template, plan);
        r.item.targets.iter().enumerate().all(|(index, bound)| {
            let spec = plan.group(bound.group).or_rollback("group");
            if *bound == r.template.targets[index] {
                // An inherited illegal target may remain. A new choice cannot
                // invalidate an unchanged target that was legal before the edits.
                let was_legal = self.same_target_object(*bound)
                    && self.item_target_matches(&r.template, spec.rule, bound.target)
                    && self.retarget_group_holds(&r.template, index, spec.rule, &originals);
                return !was_legal
                    || self.retarget_group_holds(&r.item, index, spec.rule, &relations);
            }
            self.item_target_matches(&r.item, spec.rule, bound.target)
                && self.retarget_group_holds(&r.item, index, spec.rule, &relations)
        })
    }

    fn changed_stack_target_legal(&self, item: &SpellView, index: usize, rule: TargetRule) -> bool {
        let bound = item.targets[index];
        self.item_target_matches(item, rule, bound.target)
            && self.stack_target_relations_hold(item, index)
    }

    fn visit_required_retarget_slots(
        &self,
        r: &Retarget,
        source: ObjectRef,
        proposed: Option<&Action>,
        mut emit: impl FnMut(Action) -> bool,
    ) -> bool {
        if !self.on_battlefield(source.card) || self.object_ref(source.card) != source {
            return false;
        }
        let target = Target::Card(source.card);
        let range = match proposed {
            None => 0..r.item.targets.len(),
            Some(Action::SetStackTarget {
                index,
                target: requested,
            }) if *requested == target && (*index as usize) < r.item.targets.len() => {
                *index as usize..*index as usize + 1
            }
            _ => return false,
        };
        // A target already named in a group cannot replace a different slot
        // of that group. Separate groups keep their independent target rules.
        let mut bound_groups = linear::IdSet::default();
        let mut first_bound_group = u16::MAX;
        let mut retained_exclusions = Vec::new();
        let plan = self.target_spec(&r.item);
        let mut other_relations = false;
        for bound in legality_work::rows(&r.item.targets) {
            let is_source = bound.target == target && bound.object == Some(source);
            if is_source {
                bound_groups.insert(u128::from(bound.group));
                first_bound_group = first_bound_group.min(bound.group);
            }
            let Some(spec) = plan.group(bound.group) else {
                continue;
            };
            match spec.rule.group_constraint() {
                Some(
                    TargetGroupConstraint::OtherThanGroup(_)
                    | TargetGroupConstraint::OptionalOtherThanEarlierGroups,
                ) if is_source => retained_exclusions.push((bound.group, spec.rule)),
                None
                | Some(
                    TargetGroupConstraint::OtherThanGroup(_)
                    | TargetGroupConstraint::OptionalOtherThanEarlierGroups,
                ) => {}
                Some(_) => other_relations = true,
            }
        }

        let excludes_source = |group, rule: TargetRule| match rule.group_constraint() {
            Some(TargetGroupConstraint::OtherThanGroup(other)) => {
                other != group && bound_groups.contains(u128::from(other))
            }
            Some(TargetGroupConstraint::OptionalOtherThanEarlierGroups) => {
                first_bound_group < group
            }
            _ => false,
        };
        let mut excluded_groups = linear::IdSet::default();
        let mut excluded_before = 0;
        if !other_relations {
            // Removing the old binding can only relax these exclusions.
            // Adding the new binding can only invalidate a retained
            // occurrence of this same exact object that was already legal.
            for &(group, rule) in legality_work::rows(&retained_exclusions) {
                if excludes_source(group, rule) || !self.item_target_matches(&r.item, rule, target)
                {
                    continue;
                }
                match rule.group_constraint() {
                    Some(TargetGroupConstraint::OtherThanGroup(other)) => {
                        excluded_groups.insert(u128::from(other));
                    }
                    Some(TargetGroupConstraint::OptionalOtherThanEarlierGroups) => {
                        excluded_before = excluded_before.max(group);
                    }
                    _ => unreachable!("target exclusion"),
                }
            }
        }

        let mut cached = None;
        for index in range {
            let group = r.item.targets[index].group;
            if bound_groups.contains(u128::from(group)) {
                continue;
            }
            let Some(spec) = plan.group(group) else {
                continue;
            };
            if cached.is_none_or(|(previous, _)| previous != group) {
                let group_allowed = other_relations
                    || (group >= excluded_before
                        && !excluded_groups.contains(u128::from(group))
                        && !excludes_source(group, spec.rule));
                let legal = group_allowed
                    && self.visit_retarget_candidates(&r.item, spec.rule, Some(target), |_| true);
                cached = Some((group, legal));
            }
            if cached.is_some_and(|(_, legal)| !legal)
                || self.target_fits_assigned_slot(&r.item, index, spec.rule, target) == Some(false)
            {
                continue;
            }
            if other_relations {
                let mut trial = r.clone();
                let new = BoundTarget {
                    target,
                    object: Some(source),
                    group,
                };
                trial.item.retarget_allocation(&trial.template, index, new);
                trial.item.targets[index] = new;
                if !self.stack_targets_finished(&trial) {
                    continue;
                }
            }
            if emit(Action::SetStackTarget {
                index: index as u32,
                target,
            }) {
                return true;
            }
        }
        false
    }

    pub(super) fn visit_retarget_actions(
        &self,
        proposed: Option<&Action>,
        mut emit: impl FnMut(Action) -> bool,
    ) -> bool {
        let r = match match self.state.stack_copy_data.as_ref() {
            Some(value) => value,
            None => return false,
        }
        .retarget
        .as_ref()
        {
            Some(value) => value,
            None => return false,
        };
        if proposed.is_none_or(|a| matches!(a, Action::FinishStackTargets))
            && self.stack_targets_finished(r)
            && emit(Action::FinishStackTargets)
        {
            return true;
        }
        if let Some(source) = r.required_target {
            return self.visit_required_retarget_slots(r, source, proposed, emit);
        }
        let (range, requested) = match proposed {
            None => (0..r.item.targets.len(), None),
            Some(Action::SetStackTarget { index, target })
                if (*index as usize) < r.item.targets.len() =>
            {
                (*index as usize..*index as usize + 1, Some(*target))
            }
            Some(Action::RestoreStackTarget { index }) => {
                let index = *index as usize;
                return r
                    .item
                    .targets
                    .get(index)
                    .is_some_and(|old| r.template.targets[index] != *old)
                    && emit(Action::RestoreStackTarget {
                        index: index as u32,
                    });
            }
            _ => return false,
        };
        let plan = self.target_spec(&r.item);
        let mut cached_group = None;
        let mut cached = Vec::new();
        for index in range {
            let old = &r.item.targets[index];
            // Restoring an inherited target is allowed even if it has become illegal.
            if proposed.is_none()
                && r.template.targets[index] != *old
                && emit(Action::RestoreStackTarget {
                    index: index as u32,
                })
            {
                return true;
            }
            let Some(spec) = plan.group(old.group) else {
                return false;
            };
            let mut offer = |target| {
                (target != old.target
                    || self.bind_target(target) != (BoundTarget { group: 0, ..*old }))
                    && self.target_fits_assigned_slot(&r.item, index, spec.rule, target)
                        != Some(false)
                    && emit(Action::SetStackTarget {
                        index: index as u32,
                        target,
                    })
            };
            if requested.is_some() {
                // Raw validation only visits the named slot and requested target.
                if self.visit_retarget_candidates(&r.item, spec.rule, requested, offer) {
                    return true;
                }
            } else if cached_group == Some(old.group) {
                for &target in legality_work::rows(&cached) {
                    if offer(target) {
                        return true;
                    }
                }
            } else {
                // Bindings remain in group order. Stream the first slot so an
                // indexed lookup can stop early; later slots reuse this group.
                cached_group = Some(old.group);
                cached.clear();
                if self.visit_retarget_candidates(&r.item, spec.rule, None, |target| {
                    cached.push(target);
                    offer(target)
                }) {
                    return true;
                }
            }
        }
        false
    }
    pub(super) fn set_stack_target(&mut self, index: u32, target: Target) {
        let index = index as usize;
        let mut bound = self.bind_target(target);
        let r = self
            .state
            .stack_copy_data
            .as_mut()
            .or_rollback("stack copy data")
            .retarget
            .as_mut()
            .or_rollback("retarget");
        bound.group = r.item.targets[index].group;
        r.item.retarget_allocation(&r.template, index, bound);
        r.item.targets[index] = bound;
        if r.required_target.is_some() {
            self.finish_stack_targets();
        }
    }
    pub(super) fn restore_stack_target(&mut self, index: u32) {
        let r = self
            .state
            .stack_copy_data
            .as_mut()
            .or_rollback("stack copy data")
            .retarget
            .as_mut()
            .or_rollback("retarget");
        let index = index as usize;
        let restored = r.template.targets[index];
        r.item.retarget_allocation(&r.template, index, restored);
        r.item.targets[index] = restored;
    }
    pub(super) fn finish_stack_targets(&mut self) {
        self.commit_stack_targets();
        if !self.advance_copy_targets() {
            self.run_program();
        }
    }
    fn commit_stack_targets(&mut self) {
        let r = self
            .state
            .stack_copy_data
            .as_ref()
            .or_rollback("stack copy data")
            .retarget
            .as_ref()
            .or_rollback("retarget")
            .clone();
        if let Some((id, _)) = r.victim {
            if let Some(index) = self.state.stack.iter().position(|s| s.id == id) {
                let previous = self.state.stack[index].clone();
                self.acquire_stack_target_set(&r.item, &previous.targets, None);
                self.state.stack[index] = r.item.clone();
            }
        } else {
            self.push_targeted_stack_copy(r.item.clone());
        }
        let state = self
            .state
            .stack_copy_data
            .as_mut()
            .or_rollback("stack copy data");
        if r.remaining == 0 {
            state.retarget = None;
        } else {
            let copy = if r.template.kind == StackKind::Spell {
                let copy = self.allocate_spell_copy(&r.template, r.item.controller);
                self.grant_stack_keywords_expiring(
                    copy.source.or_rollback("object source").object,
                    r.keywords,
                    None,
                );
                copy
            } else {
                self.allocate_ability_copy(&r.template, r.item.controller)
            };
            self.state
                .stack_copy_data
                .as_mut()
                .or_rollback("stack copy data")
                .retarget = Some(Retarget {
                item: copy,
                remaining: r.remaining - 1,
                ..r
            });
        }
    }
    pub(super) fn queue_instant_sorcery_trigger(
        &mut self,
        observer: &ObjectView,
        ability: usize,
        grant: Option<AttachmentTriggerView>,
        position: usize,
    ) {
        if !self.queue_trigger_from(observer, ability, grant.map(Box::new)) {
            return;
        }
        let spell = &self.state.stack[position];
        let source = spell.source.or_rollback("committed spell has an object");
        let packet = self
            .state
            .pending_triggers
            .last_mut()
            .or_rollback("pending trigger");
        packet.event_player = Some(spell.controller);
        packet.related_stack = Some(StackLink {
            id: spell.id,
            controller: spell.controller,
        });
        packet.x = spell.x;
        packet.set_event_object(EventObjectView {
            object: source.object,
            facts: EventObjectFacts::InstantSorcerySpell {
                card: source.card,
                mana_value: spell.mana_value(),
            },
            semantic_objects: None,
            conniver_creature: None,
            subtype_lki: None,
        });
    }

    fn insert_targeted_stack_copy(
        &mut self,
        mut copy: SpellView,
        target_observers: Option<&OnceCell<ability_target_events::TargetObserverIndex>>,
    ) -> usize {
        self.capture_transform_stack_serial(&mut copy);
        self.acquire_stack_target_set(&copy, &[], target_observers);
        let position = self.state.stack.len();
        self.state.stack.push(copy);
        position
    }

    fn push_targeted_stack_copy(&mut self, copy: SpellView) {
        let copied_by = (copy.kind == StackKind::Spell).then_some(copy.controller);
        let position = self.insert_targeted_stack_copy(copy, None);
        if let Some(player) = copied_by
            && !self.state.cast_sources.is_empty()
        {
            let observers = self.spell_copy_observers(player);
            self.dispatch_spell_copy_observers(player, position, &observers, &OnceCell::new());
        }
    }

    fn spell_copy_observers(&self, player: Player) -> Vec<SpellCopyObserver> {
        legality_work::relation_reads(self.state.cast_sources.len());
        let mut observers = Vec::new();
        for (source, grant, exact) in self.spell_trigger_sources(player, true) {
            for (ability, template) in source.trigger_templates_from(grant.as_ref()) {
                if exact.is_some_and(|slot| slot != ability) {
                    continue;
                }
                let instant_or_sorcery_only = match template.condition.event() {
                    TriggerCondition::InstantSorceryCastOrCopied(relation)
                        if relation.matches(source.controller, player) =>
                    {
                        true
                    }
                    TriggerCondition::EnchantedPlayerCastsNonfirstOrCopiesSpell
                        if source.attached_to_player == Some(player) =>
                    {
                        false
                    }
                    _ => continue,
                };
                observers.push(SpellCopyObserver {
                    source: source.clone(),
                    grant,
                    ability,
                    instant_or_sorcery_only,
                });
            }
        }
        observers
    }

    fn dispatch_spell_copy_observers(
        &mut self,
        player: Player,
        position: usize,
        observers: &[SpellCopyObserver],
        spell_kinds: &OnceCell<u16>,
    ) {
        for observer in legality_work::rows(observers) {
            if observer.instant_or_sorcery_only {
                let kinds = spell_kinds.get_or_init(|| {
                    let copy = &self.state.stack[position];
                    self.current_kinds(copy.source.or_rollback("copied spell source").id)
                });
                if *kinds & (4 | 8) != 0 {
                    self.queue_instant_sorcery_trigger(
                        &observer.source,
                        observer.ability,
                        observer.grant,
                        position,
                    );
                }
            } else if self.queue_trigger_from(
                &observer.source,
                observer.ability,
                observer.grant.map(Box::new),
            ) {
                self.state.pending_trigger_mut().event_player = Some(player);
            }
        }
    }

    fn allocate_cast_spell_copy_to_source(&mut self, item: &SpellView) -> Option<SpellView> {
        let source = item.source?.object;
        if !self.on_battlefield(source.card) || self.object_ref(source.card) != source {
            return None;
        }
        let template = self.captured_copy_template(item)?.clone();
        if template.targets.is_empty() {
            return None;
        }
        let mut copy = self.allocate_spell_copy(&template, item.controller);
        Self::set_fixed_copy_targets(&mut copy, &template, source);
        Some(copy)
    }

    fn set_fixed_copy_targets(copy: &mut SpellView, template: &SpellView, recipient: ObjectRef) {
        for (index, previous) in template.targets.iter().enumerate() {
            let bound = BoundTarget {
                target: Target::Card(recipient.card),
                object: Some(recipient),
                group: previous.group,
            };
            copy.retarget_allocation(template, index, bound);
            copy.targets[index] = bound;
        }
    }

    fn fixed_copy_targets_legal(&self, copy: &SpellView) -> bool {
        let plan = self.target_spec(copy);
        Self::distinct_stack_targets(copy, None)
            && legality_work::rows(&copy.targets)
                .iter()
                .enumerate()
                .all(|(index, bound)| {
                    plan.group(bound.group)
                        .is_some_and(|spec| self.changed_stack_target_legal(copy, index, spec.rule))
                })
    }

    pub(super) fn cast_spell_copy_to_source_available(&self, item: &SpellView) -> bool {
        // Target restrictions read the copied spell's own source and controller.
        let mut probe = self.clone();
        probe
            .allocate_cast_spell_copy_to_source(item)
            .is_some_and(|copy| probe.fixed_copy_targets_legal(&copy))
    }

    pub(super) fn visit_cast_copy_creature_destinations(
        &self,
        template: &SpellView,
        controller: Player,
        excluded: ObjectRef,
        mut emit: impl FnMut(ObjectRef) -> bool,
    ) -> bool {
        if template.targets.is_empty()
            || template
                .source
                .is_none_or(|source| source.card.spell_cannot_be_copied())
        {
            return false;
        }
        let query = self.characteristic_query();
        let mut candidates = self
            .state
            .objects
            .rows()
            .enumerate()
            .filter_map(|(id, object)| {
                let id = id as CardId;
                (object.zone == Zone::Battlefield && object.controller == controller)
                    .then(|| self.object_ref(id))
                    .filter(|&recipient| recipient != excluded && query.kinds(id) & 1 != 0)
            })
            .peekable();
        if candidates.peek().is_none() {
            return false;
        }
        let mut probe = self.clone();
        let mut copy = probe.allocate_spell_copy(template, controller);
        ability_evaluation::during_visit(&probe, || {
            candidates.any(|recipient| {
                Self::set_fixed_copy_targets(&mut copy, template, recipient);
                probe.fixed_copy_targets_legal(&copy) && emit(recipient)
            })
        })
    }

    pub(super) fn copy_cast_spell_to_creature(&mut self, item: &SpellView, recipient: ObjectRef) {
        self.copy_cast_spell_to_creatures(item, item.controller, &[recipient]);
    }

    pub(super) fn copy_cast_spell_to_creatures(
        &mut self,
        item: &SpellView,
        controller: Player,
        recipients: &[ObjectRef],
    ) {
        let template = self
            .captured_copy_template(item)
            .or_rollback("validated cast spell copy")
            .clone();
        let target_observers = OnceCell::new();
        if recipients.len() > 1 {
            ability_target_events::TargetObserverIndex::prepare_target_grants(
                self,
                controller,
                legality_work::rows(recipients).iter().copied(),
                &target_observers,
            );
        }
        // All copies are placed in one resolution, without priority. The
        // observers enqueue abilities but cannot alter the frozen cohorts.
        let copy_observers = (recipients.len() > 1).then(|| self.spell_copy_observers(controller));
        let spell_kinds = OnceCell::new();
        for &recipient in legality_work::rows(recipients) {
            let mut copy = self.allocate_spell_copy(&template, controller);
            Self::set_fixed_copy_targets(&mut copy, &template, recipient);
            if let Some(observers) = &copy_observers {
                let position = self.insert_targeted_stack_copy(copy, Some(&target_observers));
                self.dispatch_spell_copy_observers(controller, position, observers, &spell_kinds);
            } else {
                self.push_targeted_stack_copy(copy);
            }
        }
        if let Some(index) = target_observers.get() {
            index.finish(self);
        }
    }

    pub(super) fn begin_resolution_spell_copies(&mut self, casts: &[u64], copies: u16) -> bool {
        if copies == 0 {
            return false;
        }
        let mut ids = linear::IdSet::default();
        for &cast in casts {
            ids.insert(cast);
        }
        let cohort = self
            .state
            .stack
            .iter()
            .filter_map(|spell| {
                (ids.contains(spell.id)
                    && spell.kind == StackKind::Spell
                    && spell
                        .source
                        .is_some_and(|source| !source.card.spell_cannot_be_copied()))
                .then_some(SpellCopyOrderView {
                    original: spell.id,
                    remaining: copies,
                })
            })
            .collect::<Vec<_>>();
        if cohort.is_empty() {
            return false;
        }
        self.state.stack_copy_data.get_or_insert_default().cohort = cohort.into();
        self.advance_copy_targets()
    }

    pub(super) fn spell_copy_order(&self) -> &[SpellCopyOrderView] {
        self.state
            .stack_copy_data
            .as_ref()
            .map_or(&[], |state| state.cohort.as_slice())
    }

    pub(super) fn choose_resolution_spell_copy(&mut self, original: u64) {
        self.stage_resolution_spell_copy(original, false);
        if !self.advance_copy_targets() {
            self.run_program();
        }
    }

    fn stage_resolution_spell_copy(&mut self, original: u64, all: bool) {
        let controller = self.state.active_resolution().item.controller;
        let state = self
            .state
            .stack_copy_data
            .as_mut()
            .or_rollback("spell copy order");
        let index = state
            .cohort
            .iter()
            .position(|entry| entry.original == original)
            .or_rollback("chosen spell copy");
        let last = all || state.cohort[index].remaining == 1;
        let remaining = if last {
            state.cohort.remove(index).remaining - 1
        } else {
            state.cohort[index].remaining -= 1;
            0
        };
        let template = self
            .state
            .stack
            .iter()
            .find(|spell| spell.id == original)
            .cloned()
            .or_rollback("live spell to copy");
        let item = self.allocate_spell_copy(&template, controller);
        self.state
            .stack_copy_data
            .as_mut()
            .or_rollback("spell copy order")
            .retarget = Some(Retarget {
            item,
            template,
            remaining: u64::from(remaining),
            victim: None,
            required_target: None,
            keywords: Keywords::NONE,
        });
    }

    fn advance_copy_targets(&mut self) -> bool {
        loop {
            let Some(r) = self
                .state
                .stack_copy_data
                .as_ref()
                .and_then(|s| s.retarget.as_ref())
            else {
                match self.spell_copy_order() {
                    [] => {
                        self.release_stack_copy_state();
                        return false;
                    }
                    [last] => {
                        self.stage_resolution_spell_copy(last.original, true);
                        continue;
                    }
                    _ => {
                        self.state.pending = Pending::SpellCopyOrder {
                            player: self.state.active_resolution().item.controller,
                        };
                        return true;
                    }
                }
            };
            let needs_targets = if let Some(source) = r.required_target {
                self.visit_required_retarget_slots(r, source, None, |_| true)
            } else {
                !r.item.targets.is_empty()
                    && (r.victim.is_none() || self.visit_retarget_actions(None, |_| true))
            };
            if needs_targets {
                // The player copying a spell chooses its new targets. An effect
                // changing an existing spell's targets keeps its own chooser.
                let player = if r.victim.is_some() {
                    self.state.active_resolution().item.controller
                } else {
                    r.item.controller
                };
                self.state.pending = Pending::Retarget { player };
                return true;
            }
            // A mandatory retarget with no alternatives leaves its target unchanged.
            self.commit_stack_targets();
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn complete_optional_spell_copy(&mut self, accept: bool) -> bool {
        let Some(resolution) = self.state.resolving.as_ref() else {
            return false;
        };
        let program = resolution.program;
        let Some(instruction) = resolution
            .pc
            .checked_sub(1)
            .and_then(|pc| program.get(pc))
            .copied()
        else {
            return false;
        };
        match instruction {
            Instruction::MayCopyCastSpellWithKeywords(keywords) => {
                let item = resolution.item.clone();
                if accept
                    && self.copy_captured_spell(
                        &item,
                        true,
                        CapturedSpellModification::OriginalAndCopies(keywords),
                    )
                {
                    return true;
                }
            }
            Instruction::MayCopyCastSpellTargetingSource => {
                if accept {
                    let item = resolution.item.clone();
                    let copy = self
                        .allocate_cast_spell_copy_to_source(&item)
                        .or_rollback("validated copy with a forced target");
                    self.push_targeted_stack_copy(copy);
                }
            }
            _ => return false,
        }
        self.run_program();
        true
    }
}
