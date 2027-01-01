//! Resolution-owned payments and exact stack associations.
use super::*;
use crate::cards::{ResolutionCost, ResolutionObjectCost};
use ability_world::CharacteristicWorld;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) struct VariableResolutionManaPayment {
    /// None preserves the existing reflexive payment behavior.
    unpaid_skip: Option<usize>,
    pub(super) maximum: Option<u32>,
    unit: ManaCost,
    base: ManaCost,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl VariableResolutionManaPayment {
    pub(super) fn cost(&self, count: u32) -> ManaCost {
        ManaCost {
            generic: self
                .unit
                .generic
                .checked_mul(count)
                .and_then(|scaled| self.base.generic.checked_add(scaled))
                .or_rollback("validated mana count"),
            colored: std::array::from_fn(|index| {
                self.unit.colored[index]
                    .checked_mul(count)
                    .and_then(|scaled| self.base.colored[index].checked_add(scaled))
                    .or_rollback("validated mana count")
            }),
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn previous_resolution_instruction(&self) -> Option<Instruction> {
        let resolution = self.state.resolving.as_ref()?;
        resolution
            .program
            .get(resolution.pc.checked_sub(1)?)
            .copied()
    }

    pub(super) fn variable_resolution_mana_payment(&self) -> Option<VariableResolutionManaPayment> {
        let generic_unit = ManaCost {
            generic: 1,
            ..ManaCost::ZERO
        };
        match self.previous_resolution_instruction()? {
            Instruction::PayXReflexive { .. } | Instruction::PayXReflexiveForEntrant { .. } => {
                Some(VariableResolutionManaPayment {
                    unpaid_skip: None,
                    maximum: None,
                    unit: generic_unit,
                    base: ManaCost::ZERO,
                })
            }
            Instruction::PayXReflexiveLimited { maximum, .. } => {
                Some(VariableResolutionManaPayment {
                    unpaid_skip: None,
                    maximum: Some(maximum),
                    unit: generic_unit,
                    base: ManaCost::ZERO,
                })
            }
            instruction @ (Instruction::PayColoredUnitsReflexive { color, .. }
            | Instruction::MayPayColoredUnitsReflexive { color, .. }) => {
                let maximum = match instruction {
                    Instruction::PayColoredUnitsReflexive { maximum, .. } => Some(maximum),
                    _ => None,
                };
                let mut unit = ManaCost::ZERO;
                unit.colored[color.index()] = 1;
                Some(VariableResolutionManaPayment {
                    unpaid_skip: None,
                    maximum,
                    unit,
                    base: ManaCost::ZERO,
                })
            }
            Instruction::PayRepeatedManaReflexive { unit, .. } => {
                let largest = unit.colored.into_iter().fold(unit.generic, u32::max);
                Some(VariableResolutionManaPayment {
                    unpaid_skip: None,
                    maximum: Some(u32::MAX.checked_div(largest)?),
                    unit,
                    base: ManaCost::ZERO,
                })
            }
            Instruction::MayPayGenericX { maximum, skip } => Some(VariableResolutionManaPayment {
                unpaid_skip: Some(skip),
                maximum: maximum.map(|value| {
                    let item = &self.state.active_resolution().item;
                    self.item_amount(value, item).min(u128::from(u32::MAX)) as u32
                }),
                unit: generic_unit,
                base: ManaCost::ZERO,
            }),
            Instruction::MayPayManaPlusX { cost, skip } => Some(VariableResolutionManaPayment {
                unpaid_skip: Some(skip),
                maximum: Some(u32::MAX - cost.generic),
                unit: generic_unit,
                base: cost,
            }),
            _ => None,
        }
    }

    pub(super) fn can_decline_variable_resolution_mana(&self) -> bool {
        matches!(
            self.previous_resolution_instruction(),
            Some(
                Instruction::MayPayGenericX { .. }
                    | Instruction::MayPayManaPlusX { .. }
                    | Instruction::MayPayColoredUnitsReflexive { .. }
            )
        )
    }

    pub(super) fn decline_variable_resolution_mana(&mut self) {
        let skip = match self.previous_resolution_instruction() {
            Some(
                Instruction::MayPayGenericX { skip, .. }
                | Instruction::MayPayManaPlusX { skip, .. },
            ) => skip,
            Some(Instruction::MayPayColoredUnitsReflexive { .. }) => 0,
            _ => unreachable!("only optional variable costs can be declined before choosing X"),
        };
        let resolution = self.state.active_resolution_mut();
        resolution.pc = resolution
            .pc
            .checked_add(skip)
            .or_rollback("program offset");
        assert!(resolution.pc <= resolution.program.len());
        self.run_program();
    }

    pub(super) fn choose_variable_resolution_mana_amount(&mut self, count: u32) {
        let payment = self
            .variable_resolution_mana_payment()
            .or_rollback("variable mana declaration");
        let optional_colored = matches!(
            self.previous_resolution_instruction(),
            Some(Instruction::MayPayColoredUnitsReflexive { .. })
        );
        let resolution = self.state.active_resolution_mut();
        let payer = resolution.item.controller;
        match payment.unpaid_skip {
            None if optional_colored => {
                self.start_optional_resolution_payment(payer, payment.cost(count), 0);
            }
            None => {
                resolution.item.x = Some(count);
                if count == 0 && payment.maximum.is_some() {
                    self.run_program();
                } else {
                    self.start_optional_resolution_payment(payer, payment.cost(count), 0);
                }
            }
            Some(_) if count == 0 && payment.base == ManaCost::ZERO => {
                resolution
                    .facts
                    .get_or_insert_with(Default::default)
                    .resolution_x = Some(0);
                self.run_program();
            }
            Some(skip) => {
                self.start_optional_resolution_payment(payer, payment.cost(count), skip);
            }
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ResolutionPayment {
    pub payer: Player,
    pub cost: ManaCost,
    pub alternatives: &'static [ManaCost],
    pub life: Option<i128>,
    pub discard: bool,
    pub discard_only: bool,
    pub victim: Option<u64>,
    pub exile: bool,
    pub unpaid_pc: usize,
    pub choices: Option<ResolutionCostChoices>,
    pub waterbend: Option<ResolutionWaterbend>,
    pub stack_payment: Option<StackPaymentView>,
}

/// Public exact stack items protected together by a single mana payment.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct StackPaymentView {
    pub generic_each: u32,
    pub selected: Vec<u64>,
    pub confirmed: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ResolutionWaterbend {
    pub amount: u32,
    /// Some only after the mana-ability window has closed.
    pub selected: Option<legality_work::Rows<ObjectRef>>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ResolutionCostChoices {
    pub options: legality_work::Rows<ResolutionCostView>,
    pub selected: Option<u16>,
    pub objects: legality_work::Rows<ObjectRef>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ResolutionCostView {
    pub mana: ManaCost,
    pub life: Option<i128>,
    pub objects: Option<ResolutionObjectCost>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ResolutionPayment {
    /// Returns true when the only remaining decision is whether to pay life.
    fn set_cost(&mut self, choice: ResolutionCostView) -> bool {
        self.cost = choice.mana;
        self.life = choice.life;
        self.choices
            .as_ref()
            .is_none_or(|choices| choices.options.len() == 1)
            && choice.mana == ManaCost::ZERO
            && choice.life.is_some()
            && choice.objects.is_none()
    }

    pub(super) fn remaining_mana(&self) -> ManaCost {
        let selected = self
            .waterbend
            .as_ref()
            .and_then(|cost| cost.selected.as_ref())
            .map_or(0, legality_work::Rows::len);
        ManaCost {
            generic: self
                .cost
                .generic
                .checked_sub(selected.try_into().capacity("waterbend count"))
                .or_rollback("selected payment fits"),
            ..self.cost
        }
    }

    fn object_cost(&self) -> Option<ResolutionObjectCost> {
        let choices = self.choices.as_ref()?;
        choices.options[usize::from(choices.selected?)].objects
    }

    pub(super) fn route_selected(&self) -> bool {
        self.choices
            .as_ref()
            .is_none_or(|choices| choices.selected.is_some())
    }

    pub(super) fn view(&self, private: bool) -> ResolutionPaymentView {
        ResolutionPaymentView {
            payer: self.payer,
            cost: self.cost,
            alternatives: self.alternatives.to_vec(),
            life: self.life,
            discard_only: self.discard_only,
            stack_payment: self.stack_payment.clone(),
            victim: self.victim,
            exile: self.exile,
            costs: self
                .choices
                .as_ref()
                .map_or_else(Vec::new, |c| c.options.to_vec()),
            selected_cost: self.choices.as_ref().and_then(|c| c.selected),
            selected_objects: self
                .choices
                .as_ref()
                .filter(|_| private)
                .map_or_else(Vec::new, |c| c.objects.to_vec()),
        }
    }

    pub(super) fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self
                .waterbend
                .as_ref()
                .and_then(|cost| cost.selected.as_ref())
                .map_or(0, |selection| std::mem::size_of_val(selection.as_slice()))
            + self.stack_payment.as_ref().map_or(0, |selection| {
                std::mem::size_of_val(selection.selected.as_slice())
            })
            + self.choices.as_ref().map_or(0, |choices| {
                std::mem::size_of_val(choices.options.as_slice())
                    + std::mem::size_of_val(choices.objects.as_slice())
            })
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct ResolutionPaymentView {
    pub payer: Player,
    pub cost: ManaCost,
    pub alternatives: Vec<ManaCost>,
    pub life: Option<i128>,
    #[serde(skip_serializing_if = "is_false")]
    pub discard_only: bool,
    pub victim: Option<u64>,
    pub exile: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub costs: Vec<ResolutionCostView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selected_cost: Option<u16>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub selected_objects: Vec<ObjectRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stack_payment: Option<StackPaymentView>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn is_false(value: &bool) -> bool {
    !*value
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn stack_item_is_counterable(&self, victim: &SpellView) -> bool {
        if self.state.static_sources.iter().any(|&id| {
            self.active_rule_fragment(id, |fragment| {
                matches!(
                    fragment,
                    crate::cards::StaticAbilityFragment::StackItemsCannotBeCountered
                ) || (victim.kind == StackKind::Spell && match *fragment {
                    crate::cards::StaticAbilityFragment::SpellsCannotBeCountered => true,
                    crate::cards::StaticAbilityFragment::ControlledKeywordSpellsUncounterable(
                        keyword,
                    ) => {
                        self.state.objects[id as usize].controller == victim.controller
                            && victim
                                .source
                                .is_some_and(|source| self.keywords(source.id).contains(keyword))
                    }
                    _ => false,
                })
            })
        }) {
            return false;
        }
        victim.kind != StackKind::Spell
            || victim.source.is_some_and(|source| {
                !self
                    .state
                    .uncounterable_spell_ids
                    .as_deref()
                    .is_some_and(|ids| ids.contains(&victim.id))
                    && !source.card.cannot_be_countered_at_x(victim.x)
                    && !(source
                        .card
                        .uncounterable_if_cast_with_revealed_or_controlled_subtype()
                        && victim
                            .cast
                            .is_some_and(CastInfo::revealed_or_controlled_subtype))
                    && !source
                        .card
                        .uncounterable_stat_minimum()
                        .is_some_and(|(stat, minimum)| {
                            self.stat_value(stat, source.object, victim.controller)
                                >= i128::from(minimum)
                        })
                    && !self.controlled_spells_uncounterable(victim, source.id)
            })
    }
    pub(super) fn start_stack_payment(&mut self, payer: Player, generic_each: u32) -> bool {
        if !self.state.stack.iter().any(|item| item.controller == payer) {
            return false;
        }
        self.start_optional_resolution_payment(payer, ManaCost::ZERO, 0);
        let request = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .mana_payment
            .as_mut()
            .or_rollback("mana payment");
        request.stack_payment = Some(StackPaymentView {
            generic_each,
            selected: Vec::new(),
            confirmed: false,
        });
        true
    }

    pub(super) fn select_stack_payment(&mut self, id: Option<u64>) {
        let request = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .mana_payment
            .as_mut()
            .or_rollback("mana payment");
        let payment = request.stack_payment.as_mut().or_rollback("stack payment");
        if let Some(id) = id {
            payment.selected.push(id);
            request.cost.generic = request
                .cost
                .generic
                .checked_add(payment.generic_each)
                .capacity("stack payment exhausted");
        } else {
            payment.confirmed = true;
        }
    }

    pub(super) fn forget_spell_counter_source(&mut self, id: CardId) {
        if let Some(roles) = &mut self.state.roles
            && let Some(sources) = &mut roles.spell_counter_sources
            && sources.contains(&id)
        {
            sources.retain(|&source| source != id);
            if sources.is_empty() {
                roles.spell_counter_sources = None;
            }
        }
    }

    /// The acting stack item's controller is independent of the payer or target.
    fn spells_countered(&mut self, count: usize) {
        if count == 0 {
            return;
        }
        let Some(sources) = self
            .state
            .roles
            .as_ref()
            .and_then(|roles| roles.spell_counter_sources.as_ref())
        else {
            return;
        };
        let Some(cause) = self
            .state
            .resolving
            .as_ref()
            .map(|resolution| &resolution.item)
        else {
            return;
        };
        if !matches!(
            cause.kind,
            StackKind::Spell
                | StackKind::ActivatedAbility { .. }
                | StackKind::TriggeredAbility { .. }
        ) {
            return;
        }

        let controller = cause.controller;
        for (source, grant) in self.indexed_trigger_sources(sources) {
            if source.controller != controller {
                continue;
            }
            for (index, ability) in source.trigger_templates_from(grant.as_ref()) {
                if ability.condition.event() == TriggerCondition::ControlledStackItemCounteredSpell
                {
                    for _ in 0..count {
                        self.queue_trigger_from(&source, index, grant.map(Box::new));
                    }
                }
            }
        }
    }

    /// One simultaneous counter event; copies and abilities each count once.
    pub(super) fn counter_opponents_counted(&mut self, controller: Player, protected: &[u64]) {
        let victims: Vec<_> = self
            .state
            .stack
            .iter()
            .filter(|victim| {
                victim.controller != controller
                    && !protected.contains(&victim.id)
                    && self.stack_item_is_counterable(victim)
            })
            .cloned()
            .collect();
        let spells: Vec<_> = victims
            .iter()
            .filter(|victim| victim.kind == StackKind::Spell)
            .filter_map(|victim| victim.source.map(|source| source.id))
            .collect();
        for victim in victims
            .iter()
            .filter(|victim| victim.kind != StackKind::Spell)
        {
            self.retain_departing_stack_for_triggers(victim);
        }
        self.state.stack.retain(|item| {
            !victims
                .iter()
                .any(|victim| victim.id == item.id && victim.kind != StackKind::Spell)
        });
        let events = self.move_objects_raw(&spells, Zone::Graveyard);
        let spells_countered = events.iter().filter(|event| event.moved).count();
        self.state.active_resolution_mut().moved_count = Some(
            (victims.len() - spells.len() + spells_countered)
                .try_into()
                .capacity("countered item count exhausted"),
        );
        self.finish_zone_events(&events, &[]);
        self.spells_countered(spells_countered);
        if victims.iter().any(SpellView::is_original_state_trigger) {
            self.queue_state_triggers();
        }
    }
    pub(super) fn exile_spells_and_counter_abilities(&mut self) {
        let mut spells = Vec::new();
        legality_work::stack_spell_batch_rows(self.state.stack.len());
        for item in &self.state.stack {
            if item.kind == StackKind::Spell
                && let Some(source) = item.source
            {
                spells.push(source.id);
            }
        }
        if !spells.is_empty() {
            let events = self.exile_stack_spell_batch(&spells);
            self.finish_zone_events(&events, &[]);
        }
        // A spell exile is a move, not a counter. Only the ability part
        // respects the one active rule that can forbid ability counters.
        if self.state.static_sources.iter().any(|&id| {
            self.active_rule_fragment(id, |fragment| {
                matches!(
                    fragment,
                    crate::cards::StaticAbilityFragment::StackItemsCannotBeCountered
                )
            })
        }) {
            return;
        }
        legality_work::stack_spell_batch_rows(self.state.stack.len());
        let abilities = self
            .state
            .stack
            .extract_if(.., |item| item.kind != StackKind::Spell)
            .collect::<Vec<_>>();
        self.retain_stack_batch_for_triggers(&abilities);
        if abilities.iter().any(SpellView::is_original_state_trigger) {
            self.queue_state_triggers();
        }
    }

    /// Explicit counters share one check. Abilities are independent of their source spell.
    pub(super) fn counter_stack_item(&mut self, id: u64, exile: bool) -> bool {
        self.counter_stack_item_to(id, if exile { Zone::Exile } else { Zone::Graveyard })
    }
    pub(super) fn counter_stack_item_to(&mut self, id: u64, destination: Zone) -> bool {
        let Some(index) = self.state.stack.iter().position(|s| s.id == id) else {
            return false;
        };
        let victim = &self.state.stack[index];
        if !self.stack_item_is_counterable(victim) {
            return false;
        }
        if victim.kind == StackKind::Spell {
            let Some(source) = victim.source else {
                return false;
            };
            let moved = self.move_object(source.id, destination).moved;
            if moved {
                self.spells_countered(1);
            }
            return moved;
        } else {
            let departed = self.state.stack.remove(index);
            self.retain_departing_stack_for_triggers(&departed);
            // CR603.8: the state ability may trigger now, even when this
            // effect will remove the source's abilities after countering it.
            if departed.is_original_state_trigger() {
                self.queue_state_triggers();
            }
        }
        true
    }

    pub(super) fn counter_exile_cast(&mut self, item: &SpellView, permanents_only: bool) {
        for bound in &item.targets {
            let Some(victim) = self.bound_stack_item(bound).cloned() else {
                continue;
            };
            let Some(source) = victim.source else {
                continue;
            };
            let exile = victim.kind == StackKind::Spell
                && (!permanents_only
                    || PermanentType::ALL
                        .into_iter()
                        .any(|kind| source.card.kind_mask() & kind.mask() != 0));
            if self.counter_stack_item(victim.id, exile) && exile && !victim.is_copy {
                let after = self.object_ref(source.id);
                if after != source.object && self.is_exact_face_up_exile_card(after) {
                    self.grant_exile_free_permission(item.controller, after);
                }
            }
        }
    }

    pub(super) fn counter_spell_and_capture_for_copy(&mut self, item: &SpellView) {
        let template = item
            .targets
            .first()
            .and_then(|bound| self.bound_stack_item(bound))
            .filter(|victim| victim.kind == StackKind::Spell)
            .cloned();
        let receipt = template
            .filter(|spell| self.counter_stack_item(spell.id, false))
            .filter(|spell| {
                spell
                    .source
                    .is_some_and(|source| !source.card.spell_cannot_be_copied())
            })
            .map(|spell| Box::new(CopyEvent { spell, amount: 1 }));
        self.state.active_resolution_mut().item.copy_event = receipt;
    }

    fn has_static_ward_provider(&self) -> bool {
        // The active layer-one definition is materialized for copied providers.
        // Keep blank providers in this conservative gate: restored abilities
        // must work without reacquiring or rebuilding a derived ward cache.
        use crate::cards::StaticAbilityFragment::*;
        self.state.static_sources.iter().any(|&provider| {
            let provider = &self.state.objects[provider as usize];
            (provider.zone == Zone::Battlefield
                || provider.zone == Zone::Command && provider.card.is_emblem())
                && provider.card.static_fragments().any(|fragment| {
                    matches!(
                        fragment,
                        SourceConditionalWard { .. }
                            | ConditionalWard { .. }
                            | CounterBearingPermanentWard { .. }
                            | ControlledPermanentWard { .. }
                            | OwnTurnSourceAndKindCreatureWard { .. }
                            | ControlledTransformedKeywordsAndWard { .. }
                            | ControlledCreatureTrigger { .. }
                            | ControlledArtifactCreatureTrigger { .. }
                            | OtherControlledColoredCreatureTapTrigger { .. }
                    )
                })
        })
    }

    fn has_granted_ward_provider(&self) -> bool {
        self.state.temporary_abilities.is_some()
            || self.has_static_ward_provider()
            || self.state.attachment_sources.iter().any(|&id| {
                self.has_trigger(id, |ability| {
                    ability.condition.is_granted()
                        && ability.condition.event() == TriggerCondition::Ward
                })
            })
    }

    pub(super) fn target_acquisition_event(
        &mut self,
        item: &SpellView,
        bound: BoundTarget,
        previous: ability_target_events::PreviousTargetAcquisitions,
        observers: Option<&std::cell::OnceCell<ability_target_events::TargetObserverIndex>>,
        history_updates: Option<&mut Vec<CardId>>,
    ) {
        if !previous.binding {
            self.controlled_ability_target_acquired(item, bound, observers);
        }
        if !previous.object {
            self.backup_target_acquired(item, bound);
        }
        if !previous.binding {
            self.controlled_target_acquired(item, bound, previous.controller, observers);
        }
        let Target::Card(id) = bound.target else {
            return;
        };
        let Some(reference) = bound.object else {
            return;
        };
        if !self.on_battlefield(id) || self.object_ref(id) != reference || previous.object {
            return;
        }
        // Announcement and stack copies retain the chosen face rather than the physical front.
        let aura_spell = item.kind == StackKind::Spell
            && item
                .source
                .is_some_and(|source| source.card.has_subtype("Aura"));
        let local = std::cell::OnceCell::new();
        let target_index = observers.unwrap_or(&local);
        self.enchanted_creature_targeted(item, reference, aura_spell, target_index);
        if let Some(index) = local.get() {
            index.finish(self);
        }
        let bit = 1 << item.controller.index();
        let history = self.state.objects[id as usize].targeted_this_turn_by;
        let first_for_controller = history & bit == 0;
        let first_this_turn = history == 0;
        if first_for_controller {
            if let Some(updates) = history_updates {
                updates.push(id);
            } else {
                self.state.objects[id as usize].targeted_this_turn_by |= bit;
            }
        }
        let direct;
        let source = if let Some(view) = target_index.get().and_then(|i| i.target_view(reference)) {
            view
        } else {
            direct = self.object_view(id);
            &direct
        };
        let ward_suppressed = std::cell::OnceCell::new();
        let ward_triggers = |game: &Game| {
            source.controller != item.controller
                && !*ward_suppressed.get_or_init(|| {
                    game.opposing_creature_hexproof_and_ward_disabled(id, item.controller)
                })
        };
        for (index, ability) in source.trigger_templates() {
            let event = ability.condition.event();
            let matched = match event {
                TriggerCondition::Ward => ward_triggers(self),
                TriggerCondition::SelfEntersOrTargetedByAuraSpell {
                    enchanted_creature: false,
                } => aura_spell,
                TriggerCondition::FirstTargetedByEitherPlayer => first_this_turn,
                TriggerCondition::FirstTargetedByController => {
                    first_for_controller && source.controller == item.controller
                }
                TriggerCondition::SelfTargeted { .. } => {
                    if !ability.condition.is_granted() {
                        self.queue_self_targeted(source, index, ability, None, item);
                    }
                    continue;
                }
                _ => false,
            };
            if matched && self.queue_trigger(source, index) {
                let packet = self.state.pending_trigger_mut();
                packet.refer_sources(item.semantic_stack_reference());
                if !matches!(
                    event,
                    TriggerCondition::Ward | TriggerCondition::FirstTargetedByEitherPlayer
                ) {
                    continue;
                }
                packet.related_stack = Some(StackLink {
                    id: item.id,
                    controller: item.controller,
                });
            }
        }
        if source.controller != item.controller
            && target_index.get().is_some_and(|index| {
                !*index
                    .granted_ward
                    .get_or_init(|| self.has_granted_ward_provider())
            })
        {
            return;
        }
        if ward_triggers(self) {
            let temporary: Vec<_> = self
                .state
                .temporary_abilities
                .as_deref()
                .into_iter()
                .flatten()
                .copied()
                .filter(|grant| {
                    grant.recipient == reference
                        && (grant.permanent || grant.expires_turn == self.state.turn)
                        && grant.granting_card.triggers()[usize::from(grant.ability)]
                            .condition
                            .event()
                            == TriggerCondition::Ward
                        && source.grant_available(
                            grant.grantor,
                            grant.granting_card,
                            grant.ability,
                            Some(grant.timestamp),
                        )
                })
                .collect();
            for grant in temporary {
                self.queue_granted_ward(source, usize::from(grant.ability), grant.context(), item);
            }
            let has_static_ward = self.has_static_ward_provider();
            let static_grants = if has_static_ward {
                self.characteristic_query().static_ward_grants(id)
            } else {
                Vec::new()
            };
            for grant in static_grants {
                let event = AttachmentTriggerView {
                    grantor: grant.grantor,
                    granting_card: grant.granting_card,
                    recipient: reference,
                    defender: None,
                    static_origin: None,
                    granted: true,
                    origin: self.copied_grant_origin(grant.grantor),
                };
                self.queue_granted_ward(
                    source,
                    usize::from(
                        grant
                            .ability
                            .or_rollback("static ward has a trigger template"),
                    ),
                    event,
                    item,
                );
            }
            let grants: Vec<_> = self
                .state
                .attachment_sources
                .iter()
                .filter(|&&id| {
                    self.state.objects[id as usize].attached_to == Some(reference)
                        && self.has_trigger(id, |ability| {
                            ability.condition.is_granted()
                                && ability.condition.event() == TriggerCondition::Ward
                        })
                        && self.attachment_recipient(id) == Some(reference)
                })
                .map(|&id| self.object_view(id))
                .collect();
            for giver in grants {
                for (index, ability) in giver.card.triggers().iter().enumerate() {
                    if ability.condition.is_granted()
                        && ability.condition.event() == TriggerCondition::Ward
                        && let Some((_, grants)) = self.attachment_trigger_source(&giver, index)
                    {
                        for grant in grants {
                            self.queue_granted_ward(source, index, grant, item);
                        }
                    }
                }
            }
        }
    }
    pub(super) fn queue_self_targeted(
        &mut self,
        source: &ObjectView,
        index: usize,
        ability: &crate::cards::TriggeredAbility,
        grant: Option<(
            AttachmentTriggerView,
            Option<usize>,
            &copy_grant_origins::BatchProviders,
        )>,
        item: &SpellView,
    ) {
        if let TriggerCondition::SelfTargeted {
            relation,
            spells_only,
        } = ability.condition.event()
            && (!spells_only || item.kind == StackKind::Spell)
            && !matches!(item.kind, StackKind::InherentRule { .. })
            && relation.matches(source.controller, item.controller)
            && self.queue_trigger_with_batch_guards(
                source,
                index,
                grant.map(|(event, _, _)| Box::new(event)),
                grant.and_then(|(_, slot, _)| slot),
                grant.map(|(_, _, providers)| steps::TriggerGuardBatch::Targets(providers)),
            )
        {
            let packet = self.state.pending_trigger_mut();
            packet.refer_sources(item.semantic_stack_reference());
            if ability.program.iter().any(|op| {
                matches!(
                    op,
                    Instruction::DamagePlayers(PlayerSet::RelatedStackController, _)
                        | Instruction::CounterRelatedUnlessDiscard { .. }
                )
            }) {
                packet.related_stack = Some(StackLink {
                    id: item.id,
                    controller: item.controller,
                });
            }
        }
    }

    fn queue_granted_ward(
        &mut self,
        bearer: &ObjectView,
        ability: usize,
        grant: AttachmentTriggerView,
        item: &SpellView,
    ) {
        if self.queue_trigger_from(bearer, ability, Some(Box::new(grant))) {
            let trigger = self.state.pending_trigger_mut();
            trigger.refer_sources(item.semantic_stack_reference());
            trigger.related_stack = Some(StackLink {
                id: item.id,
                controller: item.controller,
            });
        }
    }

    pub(super) fn start_ward_discard(
        &mut self,
        item: &SpellView,
        alternative: Option<ManaCost>,
    ) -> bool {
        // Ward refers to the triggering opponent. A spell's controller, in
        // contrast, is determined when the discard payment is offered.
        let subject = if matches!(
            item.triggered_ability().condition.event(),
            TriggerCondition::SelfTargeted { .. }
        ) {
            CounterSubject::RelatedAbilityController
        } else {
            CounterSubject::Related
        };
        let related = self
            .resolution_payment_subject(item, subject)
            .or_rollback("discard payment spell");
        let prohibited = self.resolution_discard_or_sacrifice_prohibited(related.controller);
        if prohibited && alternative.is_none() {
            self.counter_stack_item(related.id, false);
            return false;
        }
        if !self.start_resolution_payment(
            item,
            alternative.unwrap_or(ManaCost::ZERO),
            subject,
            false,
            0,
        ) {
            return false;
        }
        if !prohibited {
            let payment = self
                .state
                .active_resolution_mut()
                .mana_payment
                .as_mut()
                .or_rollback("mana payment");
            payment.discard = true;
            payment.discard_only = alternative.is_none();
            self.start_ward_discard_choice(item, related.controller);
        }
        true
    }

    pub(super) fn start_ward_random_discard(&mut self, item: &SpellView) -> bool {
        let related = item.related_stack.or_rollback("ward stack association");
        if self.resolution_discard_or_sacrifice_prohibited(related.controller)
            || !self.state.objects.iter().any(|object| {
                object.owner == related.controller && object.zone == Zone::Hand && object.is_card()
            })
        {
            self.counter_stack_item(related.id, false);
            return false;
        }
        self.state.pending = Pending::EffectOptional {
            player: related.controller,
            skip_to: self.state.active_resolution().pc,
        };
        true
    }

    pub(super) fn finish_ward_random_discard(&mut self, accept: bool) -> bool {
        let resolution = self.state.active_resolution();
        if !resolution.pc.checked_sub(1).is_some_and(|previous| {
            matches!(
                resolution.program[previous],
                Instruction::CounterRelatedUnlessDiscardRandom
            )
        }) {
            return false;
        }
        let cause = resolution.item.controller;
        let related = resolution
            .item
            .related_stack
            .or_rollback("ward stack association");
        if accept {
            let mut selected = Vec::new();
            self.select_random_hand_cards(related.controller, 1, &mut selected);
            self.discard_batch_caused(&selected, None, Some(cause));
        } else {
            self.counter_stack_item(related.id, false);
        }
        self.run_program();
        true
    }

    pub(super) fn finish_ward_discard(&mut self, card: CardId) {
        let resolution = self.state.active_resolution_mut();
        let request = resolution.mana_payment.take().or_rollback("mana payment");
        assert!(request.discard);
        resolution.choice = None;
        let cause = resolution.item.controller;
        self.discard_batch_caused(&[card], None, Some(cause));
        self.run_program();
    }
    pub(super) fn current_or_last_stack_link(&self, item: &SpellView) -> Option<StackLink> {
        let related = item.related_stack?;
        Some(
            self.state
                .stack
                .iter()
                .find(|packet| packet.id == related.id)
                .map_or(related, |packet| StackLink {
                    id: packet.id,
                    controller: packet.controller,
                }),
        )
    }

    fn resolution_payment_subject(
        &self,
        item: &SpellView,
        subject: CounterSubject,
    ) -> Option<StackLink> {
        match subject {
            // The triggering payer is fixed even if the stack item leaves or changes
            // controller before this payment is offered (CR 118.12a).
            CounterSubject::Related => Some(item.related_stack?),
            CounterSubject::RelatedAbilityController => self.current_or_last_stack_link(item),
            CounterSubject::Targets => item.targets.iter().find_map(|target| {
                self.bound_stack_item(target).map(|s| StackLink {
                    id: s.id,
                    controller: s.controller,
                })
            }),
        }
    }

    pub(super) fn start_resolution_payment(
        &mut self,
        item: &SpellView,
        cost: ManaCost,
        subject: CounterSubject,
        exile: bool,
        unpaid_skip: usize,
    ) -> bool {
        let victim = self.resolution_payment_subject(item, subject);
        let resolution = self.state.active_resolution_mut();
        let unpaid_pc = resolution
            .pc
            .checked_add(unpaid_skip)
            .or_rollback("program offset");
        assert!(unpaid_pc <= resolution.program.len());
        let Some(victim) = victim else {
            resolution.pc = unpaid_pc;
            return false;
        };
        resolution.mana_payment = Some(Box::new(ResolutionPayment {
            payer: victim.controller,
            cost,
            alternatives: &[],
            life: None,
            discard: false,
            discard_only: false,
            victim: Some(victim.id),
            exile,
            unpaid_pc,
            choices: None,
            waterbend: None,
            stack_payment: None,
        }));
        self.state.pending = Pending::ResolutionMana {
            player: victim.controller,
        };
        true
    }
    pub(super) fn start_optional_resolution_payment(
        &mut self,
        payer: Player,
        cost: ManaCost,
        skip: usize,
    ) {
        let resolution = self.state.active_resolution_mut();
        let unpaid_pc = resolution
            .pc
            .checked_add(skip)
            .or_rollback("program offset");
        assert!(unpaid_pc <= resolution.program.len());
        resolution.mana_payment = Some(Box::new(ResolutionPayment {
            payer,
            cost,
            alternatives: &[],
            life: None,
            discard: false,
            discard_only: false,
            victim: None,
            exile: false,
            unpaid_pc,
            choices: None,
            waterbend: None,
            stack_payment: None,
        }));
        self.state.pending = Pending::ResolutionMana { player: payer };
    }
    pub(super) fn enable_resolution_waterbend(&mut self, amount: u32) {
        let request = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .mana_payment
            .as_mut()
            .or_rollback("mana payment");
        request.waterbend = Some(ResolutionWaterbend {
            amount,
            selected: None,
        });
    }
    pub(super) fn start_optional_resolution_life(
        &mut self,
        payer: Player,
        amount: i128,
        unpaid_skip: usize,
    ) -> bool {
        if !self.resolution_life_available(payer, Some(amount)) {
            return false;
        }
        self.start_optional_resolution_payment(payer, ManaCost::ZERO, unpaid_skip);
        self.set_resolution_life(amount);
        true
    }
    fn set_resolution_life(&mut self, amount: i128) {
        let request = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .mana_payment
            .as_mut()
            .or_rollback("mana payment");
        request.life = Some(amount);
        self.state.pending = Pending::ResolutionLife {
            player: request.payer,
        };
    }

    pub(super) fn start_resolution_costs(
        &mut self,
        item: &SpellView,
        payer: Player,
        subject: Option<CounterSubject>,
        costs: &'static [ResolutionCost],
        exile: bool,
        unpaid_skip: usize,
    ) -> bool {
        assert!(!costs.is_empty() && costs.len() <= usize::from(u16::MAX));
        if let Some(subject) = subject {
            if !self.start_resolution_payment(item, ManaCost::ZERO, subject, exile, unpaid_skip) {
                return false;
            }
        } else {
            self.start_optional_resolution_payment(payer, ManaCost::ZERO, unpaid_skip);
        }
        let evaluate = |cost: &ResolutionCost| {
            let extra = cost.extra_generic.map_or(0, |amount| {
                u32::try_from(self.item_amount(amount, item))
                    .capacity("resolution mana cost exhausted")
            });
            ResolutionCostView {
                mana: ManaCost {
                    generic: cost
                        .mana
                        .generic
                        .checked_add(extra)
                        .capacity("resolution mana cost exhausted"),
                    ..cost.mana
                },
                life: cost.life.map(|amount| {
                    i128::try_from(self.item_amount(amount, item))
                        .capacity("life payment exhausted")
                }),
                objects: cost.objects.inspect(|requirement| {
                    assert!(
                        matches!(
                            requirement.cost.kind.payment_kind(),
                            EffectChoiceKind::Sacrifice
                                | EffectChoiceKind::SacrificePermanents(_)
                                | EffectChoiceKind::Discard
                                | EffectChoiceKind::DiscardNamed(_)
                                | EffectChoiceKind::DiscardMatchingLegendary
                                | EffectChoiceKind::DiscardLegendary
                                | EffectChoiceKind::ExileGraveyard
                                | EffectChoiceKind::ExileGraveyardCards(_)
                                | EffectChoiceKind::ExileControlled
                                | EffectChoiceKind::ExileControlledOrGraveyard
                                | EffectChoiceKind::TapPermanents(_)
                                | EffectChoiceKind::RemoveCreatureCounter(_)
                                | EffectChoiceKind::ReturnToHand
                        ),
                        "unsupported fixed object payment"
                    );
                }),
            }
        };
        // A single cost without object selection needs no choices allocation.
        // Announce both amounts together even when one of them is zero.
        if let [cost] = costs
            && cost.objects.is_none()
        {
            let choice = evaluate(cost);
            let request = self
                .state
                .active_resolution_mut()
                .mana_payment
                .as_mut()
                .or_rollback("mana payment");
            if request.set_cost(choice) {
                self.state.pending = Pending::ResolutionLife {
                    player: request.payer,
                };
            }
            return true;
        }
        let options = costs.iter().map(evaluate).collect();
        self.state
            .active_resolution_mut()
            .mana_payment
            .as_mut()
            .or_rollback("mana payment")
            .choices = Some(ResolutionCostChoices {
            options,
            selected: None,
            objects: Default::default(),
        });
        if costs.len() == 1 {
            self.choose_resolution_cost(0);
        }
        true
    }

    pub(super) fn choose_resolution_cost(&mut self, index: u16) {
        let request = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .mana_payment
            .as_mut()
            .or_rollback("mana payment");
        let choices = request.choices.as_mut().or_rollback("choices");
        assert_ne!(choices.selected, Some(index));
        let choice = choices.options[usize::from(index)];
        choices.selected = Some(index);
        choices.objects.clear();
        if request.set_cost(choice) {
            self.state.pending = Pending::ResolutionLife {
                player: request.payer,
            };
        }
    }

    fn resolution_cost_objects_in_world<W: ability_world::CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        payer: Player,
        source: ObjectRef,
        required: AdditionalCost,
    ) -> Vec<ObjectRef> {
        if discard_events::is_discard_or_sacrifice(required.kind)
            && discard_events::discard_or_sacrifice_prohibited(
                world,
                payer,
                Some(self.state.active_resolution().item.controller),
            )
        {
            return Vec::new();
        }
        // Preserve the current payment projection while sharing the
        // prohibition inventory across all candidates in this menu.
        let query = characteristic_query::CharacteristicQuery::in_world(world);
        let query = if required.kind.sacrifices_permanent_as_cost() {
            query.with_contributor_index()
        } else {
            query
        };
        self.state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, _)| {
                let object = world.reference(id as CardId);
                self.additional_candidate_in_world(
                    &query,
                    required,
                    payer,
                    source,
                    object,
                    additional_costs::CandidatePurpose::Resolution,
                )
                .then_some(object)
            })
            .collect()
    }

    fn resolution_cost_objects(
        &self,
        payer: Player,
        life: Option<i128>,
        required: ResolutionObjectCost,
    ) -> Vec<ObjectRef> {
        let Some(source) = self.state.active_resolution().item.source else {
            return Vec::new();
        };
        if required.count == 0 || !self.resolution_life_available(payer, life) {
            return Vec::new();
        }
        if let Some(life) = life.filter(|&life| life > 0) {
            // As in the shared payment projection, life paid before another
            // component can change which objects satisfy its live filter.
            let mut choices = Vec::new();
            self.visit_resolution_life(payer, life, &mut |world| {
                choices.extend(self.resolution_cost_objects_in_world(
                    world,
                    payer,
                    source.object,
                    required.cost,
                ));
                false
            });
            linear::order(&mut choices, |&r| linear::identity(Some(r)));
            choices.dedup();
            choices
        } else {
            self.resolution_cost_objects_in_world(self, payer, source.object, required.cost)
        }
    }

    pub(super) fn resolution_life_available(&self, payer: Player, life: Option<i128>) -> bool {
        life.is_none_or(|amount| amount == 0 || self.state.players[payer.index()].life >= amount)
    }

    pub(super) fn visit_resolution_cost_selections(
        &self,
        request: &ResolutionPayment,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let Some(choices) = &request.choices else {
            return false;
        };
        if choices.options.len() > 1
            && choices.options.iter().enumerate().any(|(index, option)| {
                let index = index as u16;
                choices.selected != Some(index)
                    && self.resolution_life_available(request.payer, option.life)
                    && option.objects.is_none_or(|required| {
                        self.resolution_cost_objects(request.payer, option.life, required)
                            .len()
                            >= usize::from(required.count)
                    })
                    && emit(Action::ChooseResolutionCost { index })
            })
        {
            return true;
        }
        let Some(required) = request.object_cost() else {
            return false;
        };
        let candidates = self.resolution_cost_objects(request.payer, request.life, required);
        let available = linear::IdSet::objects(&candidates);
        let selected = choices
            .objects
            .iter()
            .filter(|&&r| available.contains(linear::identity(Some(r))))
            .count();
        let used = linear::IdSet::objects(&choices.objects);
        candidates.len() >= usize::from(required.count)
            && selected < usize::from(required.count)
            && candidates.into_iter().any(|object| {
                !used.contains(linear::identity(Some(object)))
                    && emit(Action::ChooseAdditionalCost { object })
            })
    }

    pub(super) fn resolution_objects_ready(&self, request: &ResolutionPayment) -> bool {
        request.object_cost().is_none_or(|required| {
            let objects = &request.choices.as_ref().or_rollback("choices").objects;
            objects.len() == usize::from(required.count)
                && (objects.is_empty() || {
                    let candidates =
                        self.resolution_cost_objects(request.payer, request.life, required);
                    objects.iter().all(|object| candidates.contains(object))
                })
        })
    }

    pub(super) fn choose_resolution_cost_object(&mut self, object: ObjectRef) {
        let request = self
            .state
            .resolving
            .as_ref()
            .or_rollback("active resolution")
            .mana_payment
            .as_ref()
            .or_rollback("mana payment");
        let required = request.object_cost().or_rollback("object cost");
        let candidates = self.resolution_cost_objects(request.payer, request.life, required);
        let request = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .mana_payment
            .as_mut()
            .or_rollback("mana payment");
        let objects = &mut request.choices.as_mut().or_rollback("choices").objects;
        objects.retain(|selected| candidates.contains(selected));
        assert!(objects.len() < usize::from(required.count) && !objects.contains(&object));
        objects.push(object);
    }

    fn pay_resolution_objects(
        &mut self,
        payer: Player,
        required: AdditionalCost,
        objects: &[ObjectRef],
    ) {
        let cards: Vec<_> = objects.iter().map(|object| object.card).collect();
        match required.kind.payment_kind() {
            EffectChoiceKind::Sacrifice | EffectChoiceKind::SacrificePermanents(_) => {
                let sacrifices: Vec<_> = cards.into_iter().map(|card| (payer, card)).collect();
                assert!(
                    self.sacrifice_cost_batch_atomic(&sacrifices),
                    "legal sacrifice cost"
                );
            }
            EffectChoiceKind::Discard
            | EffectChoiceKind::DiscardNamed(_)
            | EffectChoiceKind::DiscardMatchingLegendary
            | EffectChoiceKind::DiscardLegendary => {
                let cause = self.state.active_resolution().item.controller;
                self.discard_batch_with_after(
                    &cards,
                    None,
                    Some(cause),
                    Some(discard_events::DiscardAfter::RememberPaidManaValue),
                );
            }
            EffectChoiceKind::ExileGraveyard
            | EffectChoiceKind::ExileGraveyardCards(_)
            | EffectChoiceKind::ExileControlled
            | EffectChoiceKind::ExileControlledOrGraveyard => {
                let events = self.move_objects_raw(&cards, Zone::Exile);
                self.finish_zone_events(&events, &[]);
            }
            EffectChoiceKind::TapPermanents(_) => self.tap_objects_as(payer, &cards),
            EffectChoiceKind::RemoveCreatureCounter(kind) => {
                let payment = Counters::of(kind, 1);
                for card in cards {
                    self.pay_counters(card, &payment);
                }
            }
            EffectChoiceKind::ReturnToHand => {
                let events = self.move_objects_raw(&cards, Zone::Hand);
                self.finish_zone_events(&events, &[]);
            }
            _ => unreachable!("unsupported resolution object cost"),
        }
    }
    pub(super) fn can_pay_resolution_life(&self) -> bool {
        let Some(resolution) = self.state.resolving.as_ref() else {
            return false;
        };
        let Some(request) = resolution.mana_payment.as_ref() else {
            return false;
        };
        self.resolution_life_available(request.payer, request.life)
            && (!matches!(
                resolution.program.get(resolution.pc.saturating_sub(1)),
                Some(Instruction::MayPayLifeExileDeathAndCopy { .. })
            ) || self.can_exile_death_copy_cards(&resolution.item))
    }
    pub(super) fn finish_resolution_life(&mut self, pay: bool) {
        let request = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .mana_payment
            .take()
            .or_rollback("mana payment");
        if pay {
            let resolution = self.state.active_resolution();
            if let Some(Instruction::MayPayLifeExileDeathAndCopy { exceptions, .. }) =
                resolution.program.get(resolution.pc.saturating_sub(1))
            {
                let item = resolution.item.clone();
                self.pay_life_exile_death_and_copy(
                    &item,
                    request.life.or_rollback("life"),
                    **exceptions,
                );
            } else {
                self.pay_life(request.payer, request.life.or_rollback("life"));
            }
        } else {
            self.decline_resolution_payment(&request);
        }
        self.finish_revealed_library_life_card(pay);
        self.run_program();
    }
    fn decline_resolution_payment(&mut self, request: &ResolutionPayment) {
        self.state.active_resolution_mut().pc = request.unpaid_pc;
        if let Some(victim) = request.victim {
            self.counter_stack_item(victim, request.exile);
        }
    }
    pub(super) fn finish_resolution_payment(&mut self, payment: Option<Mana>) {
        let request = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .mana_payment
            .take()
            .or_rollback("mana payment");
        if request.discard {
            self.state.active_resolution_mut().choice = None;
        }
        if let Some(payment) = payment {
            self.spend_mana(request.payer, payment);
            if let Some(waterbend) = &request.waterbend {
                if let Some(selected) = &waterbend.selected {
                    let ids: Vec<_> = selected.iter().map(|object| object.card).collect();
                    self.tap_objects_as(request.payer, &ids);
                }
                self.record_bend(request.payer, bending::BendKind::Water);
            }
            if let Some(life) = request.life {
                self.pay_life(request.payer, life);
            }
            if let Some(required) = request.object_cost() {
                let objects = &request.choices.as_ref().or_rollback("choices").objects;
                self.pay_resolution_objects(request.payer, required.cost, objects);
            }
            match self.previous_resolution_instruction() {
                Some(
                    instruction @ (Instruction::MayPayGenericX { .. }
                    | Instruction::MayPayManaPlusX { .. }),
                ) => {
                    let base_generic = match instruction {
                        Instruction::MayPayManaPlusX { cost, .. } => cost.generic,
                        _ => 0,
                    };
                    self.state
                        .active_resolution_mut()
                        .facts
                        .get_or_insert_with(Default::default)
                        .resolution_x = Some(request.cost.generic - base_generic);
                }
                Some(Instruction::PayXReflexiveForEntrant { ability }) => {
                    let item = self.state.active_resolution().item.clone();
                    let index = self.state.pending_triggers.len();
                    self.queue_reflexive(&item, ability, None);
                    if let Some(trigger) = self.state.pending_triggers.get_mut(index) {
                        trigger.entering_object = item.entering_object;
                    }
                }
                Some(
                    Instruction::PayXReflexive { ability }
                    | Instruction::PayXReflexiveLimited { ability, .. }
                    | Instruction::PayColoredUnitsReflexive { ability, .. }
                    | Instruction::PayRepeatedManaReflexive { ability, .. },
                ) => {
                    let item = self.state.active_resolution().item.clone();
                    self.queue_reflexive(&item, ability, None);
                }
                Some(Instruction::MayPayColoredUnitsReflexive { ability, color }) => {
                    let mut item = self.state.active_resolution().item.clone();
                    item.x = Some(request.cost.colored[color.index()]);
                    self.queue_reflexive(&item, ability, None);
                }
                _ => (),
            }
        } else {
            self.decline_resolution_payment(&request);
        }
        if let Some(group) = request.stack_payment {
            let protected = if payment.is_some() {
                group.selected.as_slice()
            } else {
                &[]
            };
            self.counter_opponents_counted(request.payer.other(), protected);
        }
        self.run_program();
    }
}
