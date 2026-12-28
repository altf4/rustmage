//! Equip cost modifiers and committed player history, separate from attachment effects.
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn discard_cost() -> AdditionalCost {
    AdditionalCost {
        kind: EffectChoiceKind::Discard,
        filter: evidence::cost(0).filter,
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// Cost readiness may use a declared replacement, while timing, guards and
    /// usage limits still belong to the actual acquired ability instance.
    pub(super) fn activation_readiness(
        &self,
        actor: Player,
        ability: &ActivatedAbility,
    ) -> ActivatedAbility {
        let mut readiness = *ability;
        if readiness.exhaust && exhaust::reuse_available(self, actor) {
            readiness.exhaust = false;
        }
        if self.first_equip_zero_available(actor, ability) {
            readiness.cost = ActivationCost::ZERO;
        }
        readiness
    }
    pub(super) fn visit_activation_counter_payments(
        &self,
        actor: Player,
        ability: &ActivatedAbility,
        available: CounterAmounts<'_>,
        mut emit: impl FnMut(Counters) -> bool,
    ) -> bool {
        // A waived printed fixed-counter cost must not prevent declaration.
        (ability.cost.remove.is_some()
            && self.first_equip_zero_available(actor, ability)
            && emit(Counters::default()))
            || activations::counter_payments(ability.cost, available, emit)
    }
    pub(super) fn activation_subtype_target_tax_applies(
        &self,
        actor: Player,
        plan: TargetPlan,
        ability: &ActivatedAbility,
    ) -> bool {
        let targeted = |plan: TargetPlan| match plan {
            TargetPlan::Single(spec) => targeting::can_target_opposing_permanent(spec),
            TargetPlan::Groups(groups) => groups
                .iter()
                .copied()
                .any(targeting::can_target_opposing_permanent),
        };
        ability.mana_production().is_none()
            && (targeted(plan)
                || ability
                    .modes()
                    .is_some_and(|modes| modes.iter().any(|mode| targeted(mode.targets))))
            && !ability_evaluation::subtype_target_taxes(self, actor).is_empty()
    }

    pub(super) fn item_has_activation_subtype_target_tax(&self, item: &SpellView) -> bool {
        let StackKind::ActivatedAbility { ability } = item.kind else {
            return false;
        };
        !item.is_copy
            && item.source.is_some_and(|source| {
                self.activation_subtype_target_tax_applies(
                    item.controller,
                    item.program()
                        .map_or(TargetPlan::NONE, |(targets, _)| targets),
                    source.card.activation(ability),
                )
            })
    }

    pub(super) fn activation_target_sensitive(definition: Card, ability: u16) -> bool {
        definition.activation(ability).is_equip()
            || definition
                .activation(ability)
                .cost
                .additional
                .is_some_and(|cost| cost.kind.uses_target_mana_value())
            || definition.activation_target_reduction(ability).is_some()
            || definition
                .activation_target_counter_discount(ability)
                .is_some()
            || definition.activation_target_color_discount(ability) != 0
    }
    pub(super) fn first_equip_zero_available(
        &self,
        actor: Player,
        ability: &ActivatedAbility,
    ) -> bool {
        ability.is_equip()
            && !self.state.players[actor.index()].equip_activated_this_turn
            && self.state.static_sources.iter().any(|&id| {
                let object = &self.state.objects[id as usize];
                object.zone == Zone::Battlefield
                    && object.controller == actor
                    && object.card.static_ability_groups().iter().any(|group| {
                        group.fragments.iter().any(|fragment| {
                            if let crate::cards::StaticAbilityFragment::FirstEquipZeroCost {
                                condition,
                            } = fragment
                            {
                                self.continuous_fragment_available(id, |f| matches!(f, crate::cards::StaticAbilityFragment::FirstEquipZeroCost { condition: c } if c == condition))
                                    && self.stat_value(*condition, self.object_ref(id), actor) != 0
                            } else {
                                false
                            }
                        })
                    })
            })
    }
    /// Keep the ordinary payment-major action order when no new target-side
    /// mechanic can apply. The existing static index is sparse and incarnation-safe.
    pub(super) fn active_target_equip_reducer(
        &self,
        actor: Player,
        definition: Card,
        ability: u16,
    ) -> bool {
        if !definition.activation(ability).is_equip() {
            return false;
        }
        let query = self.characteristic_query();
        self.state.static_sources.iter().any(|&id| {
            query.equip_target_reduction(actor, definition, ability, Target::Card(id)) != 0
        })
    }
    pub(super) fn item_first_equip_zero_available(&self, item: &SpellView) -> bool {
        if let StackKind::ActivatedAbility { ability } = item.kind {
            !item.is_copy
                && self.first_equip_zero_available(
                    item.controller,
                    match item.source {
                        Some(value) => value,
                        None => return false,
                    }
                    .card
                    .activation(ability),
                )
        } else {
            false
        }
    }
    pub(super) fn equipment_activation_controller(&self, source: ObjectRef) -> Option<Player> {
        (self.on_battlefield(source.card)
            && self.object_ref(source.card) == source
            && ability_world::CharacteristicWorld::is_equipment(self, source.card))
        .then(|| self.state.objects[source.card as usize].controller)
    }

    pub(super) fn item_has_equipment_activation_target_discount(&self, item: &SpellView) -> bool {
        let (StackKind::ActivatedAbility { ability }, Some(source)) = (item.kind, item.source)
        else {
            return false;
        };
        self.active_equipment_activation_target_reduction(
            source.object,
            source.card.activation(ability),
        )
    }

    pub(super) fn active_equipment_activation_target_reduction(
        &self,
        source: ObjectRef,
        ability: &ActivatedAbility,
    ) -> bool {
        if !ability.targets.has_targets()
            && ability
                .modes()
                .is_none_or(|modes| modes.iter().all(|mode| !mode.targets.has_targets()))
        {
            return false;
        }
        let Some(controller) = self.equipment_activation_controller(source) else {
            return false;
        };
        let query = self.characteristic_query();
        self.state
            .static_sources
            .iter()
            .any(|&id| query.equipment_target_reduction_for_controller(controller, id) != 0)
    }
}
impl characteristic_query::CharacteristicQuery<'_> {
    pub(super) fn equip_target_reduction(
        &self,
        actor: Player,
        definition: Card,
        ability: u16,
        target: Target,
    ) -> u32 {
        if !definition.activation(ability).is_equip() {
            return 0;
        }
        let Target::Card(id) = target else {
            return 0;
        };
        let Some(object) = self.state.objects.get(id as usize) else {
            return 0;
        };
        if object.zone != Zone::Battlefield || object.controller != actor {
            return 0;
        }
        object
            .card
            .static_ability_groups()
            .iter()
            .flat_map(|g| g.fragments)
            .filter_map(|fragment| {
                if let crate::cards::StaticAbilityFragment::EquipTargetReduction(generic) = fragment
                {
                    self.continuous_fragment_available(id, |f| matches!(f, crate::cards::StaticAbilityFragment::EquipTargetReduction(g) if g == generic))
                        .then_some(*generic)
                } else {
                    None
                }
            })
            .fold(0u32, u32::saturating_add)
    }
    pub(super) fn equipment_target_reduction_for_controller(
        &self,
        controller: Player,
        id: CardId,
    ) -> u64 {
        let Some(object) = self.state.objects.get(id as usize) else {
            return 0;
        };
        if object.zone != Zone::Battlefield || object.controller != controller {
            return 0;
        }
        object
            .card
            .static_ability_groups()
            .iter()
            .flat_map(|group| group.fragments)
            .filter_map(|fragment| {
                let crate::cards::StaticAbilityFragment::EquipmentAbilityTargetReduction(amount) =
                    *fragment
                else {
                    return None;
                };
                self.continuous_fragment_available(id, |candidate| {
                    std::ptr::eq(candidate, fragment)
                })
                .then_some(u64::from(amount))
            })
            .fold(0, u64::saturating_add)
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn selected_spell_route(
        &self,
        a: &Announcement,
        index: usize,
    ) -> Option<Announcement> {
        if a.independent_additional_mana().is_some() {
            let source = a.item.source?;
            let cast = a.item.cast?;
            if cast.method.allows_printed_alternative()
                && a.source_mana_alternative().is_none()
                && !self.spell_cost_option_available_for_definition(
                    a.item.controller,
                    source.id,
                    a.cast_base_cost_for_index(index)?,
                    source.card,
                )
            {
                return None;
            }
        }
        let mut proposal = a.clone();
        proposal.select_cost(index);
        Some(proposal)
    }
    pub(super) fn announcement_cost_choice_fundable(&self, a: &Announcement, index: usize) -> bool {
        if let Some(totals) = a.activation_order_costs() {
            return index < totals.len();
        }
        let Some(cost) = a.cost_options().nth(index) else {
            return false;
        };
        if a.independent_additional_mana().is_some() || a.has_phyrexian_spell_cost() {
            return self
                .selected_spell_route(a, index)
                .is_some_and(|proposal| self.announcement_cost_fundable(&proposal, cost));
        }
        if matches!(a.item.kind, StackKind::ActivatedAbility { .. }) {
            let mut proposal = a.clone();
            proposal.select_cost(index);
            if a.has_equip_discard_alternative() || a.equip_pays_life_for_hand() {
                return self.announcement_activation_target_fundable(&proposal, None, false);
            }
            if a.equip_zero_available
                && proposal.activation_cost_route == ActivationCostRoute::Printed
                && let StackKind::ActivatedAbility { ability } = proposal.item.kind
                && match proposal.item.source {
                    Some(value) => value,
                    None => return false,
                }
                .card
                .activation(ability)
                .cost
                .remove
                .is_some()
                && !activations::counter_payments(
                    match proposal.item.source {
                        Some(value) => value,
                        None => return false,
                    }
                    .card
                    .activation(ability)
                    .cost,
                    self.counter_amounts(
                        match proposal.item.source {
                            Some(value) => value,
                            None => return false,
                        }
                        .id,
                    ),
                    |payment| payment == proposal.counter_payment,
                )
            {
                return false;
            }
            self.announcement_cost_fundable(&proposal, cost)
                || proposal.untargeted_activation_totals()[1]
                    .is_some_and(|alternate| self.announcement_cost_fundable(&proposal, alternate))
        } else {
            self.announcement_cost_fundable(a, cost)
        }
    }
}
