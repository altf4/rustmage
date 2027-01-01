//! Incremental ranged costs. The selected exact incarnations are reserved by
//! the same projected predicate used for fixed costs; no optional-subset search.
use super::*;

/// A tap/source cost and a ranged sacrifice clause share one sacrifice event.
pub(super) fn sacrifices_source_with_range(cost: ActivationCost) -> bool {
    cost.sacrifice
        && cost.additional.is_some_and(|additional| {
            matches!(
                additional.kind.payment_kind(),
                EffectChoiceKind::SacrificeRange { .. }
            )
        })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct PaidAdditionalCostView {
    /// Actual objects sacrificed, discarded, or exiled by this paid cost.
    pub count: u64,
    /// Actual creatures among the sacrificed permanents, using prepayment kinds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sacrificed_creatures: Option<std::num::NonZeroU64>,
    /// Declared cardinality, independent of replacement-modified outcomes.
    pub selected: u64,
    /// Full-width X sampled immediately before a mana-value exile payment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_mana_value: Option<u64>,
    /// Frozen immediately before an actual sacrifice, including redirected exile.
    pub sacrificed_vehicle: bool,
    /// An actual sacrificed object's effective subtypes included an outlaw type.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub sacrificed_outlaw: bool,
    /// An actual sacrificed object held the suspected designation before it moved.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub sacrificed_suspected: bool,
    /// Effective Klingon subtype of a creature actually sacrificed as this cost.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub sacrificed_klingon: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub sacrificed_legendary: bool,
    /// Effective card types and colors just before a single sacrifice cost was paid.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sacrificed_characteristics: Option<(u16, u8)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) sacrificed_creature_types: Option<subtypes::CreatureTypeSet>,
    /// Union of effective card types of actual discards with defined characteristics.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discarded_kinds: Option<u16>,
    /// Predeparture creature types, retained only when the resolving effect needs them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) discarded_creature_types: Option<subtypes::CreatureTypeSet>,
    /// Sum of predeparture mana values of actual discard-X materials with known characteristics.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discarded_mana_value: Option<u64>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    fn variable_cost_source_conflict(goal: &FundingGoal, object: ObjectRef) -> bool {
        goal.source
            .as_ref()
            .is_some_and(|(source, ability, _, definition, ..)| {
                let definition = definition.activation(*ability);
                let cost = definition.cost;
                *source == object
                    && (cost.sacrifice
                        || cost.exile_self
                        || definition.puts_source_on_library_bottom())
            })
    }
    pub(super) fn variable_cost_group_fundable(
        &self,
        goal: FundingGoal,
        purpose: mana_lots::Purpose,
        spec: AdditionalCost,
        source: ObjectRef,
        chosen: &[ObjectRef],
        exact: bool,
    ) -> bool {
        let minimum = usize::from(match spec.kind.variable_cost_minimum() {
            Some(value) => value,
            None => return false,
        });
        if exact && chosen.len() < minimum {
            return false;
        }
        let mut selected = chosen.to_vec();
        let mut used = legality_work::table(false, self.state.objects.len());
        let eligible = |r| {
            !Self::variable_cost_source_conflict(&goal, r)
                && self.additional_candidate_for_funding(spec, goal.actor, source, r)
        };
        for &r in chosen {
            if std::mem::replace(&mut used[r.card as usize], true) || !eligible(r) {
                return false;
            }
        }
        // Select only the missing minimum once. Optional extras remain
        // individual player choices and get checked with the same predicate.
        for (id, taken) in used.into_iter().enumerate() {
            if selected.len() >= minimum {
                break;
            }
            let r = self.object_ref(id as CardId);
            if !taken && eligible(r) {
                selected.push(r);
            }
        }
        selected.len() >= minimum && self.can_fund_cost_group(goal, purpose, spec, &selected)
    }
    pub(super) fn variable_cost_candidate_available(
        &self,
        a: &Announcement,
        spec: AdditionalCost,
        object: ObjectRef,
    ) -> bool {
        let mut selected = a.additional_group.as_deref().cloned().unwrap_or_default();
        if a.additional_group_complete || legality_work::rows(&selected).contains(&object) {
            return false;
        }
        let source = match a.item.source {
            Some(value) => value,
            None => return false,
        }
        .object;
        if !self.additional_candidate_for_funding(spec, a.item.controller, source, object) {
            return false;
        }
        selected.push(object);
        if self.cast_costs_mana_paid() {
            return self.cast_cost_group_fundable(&selected, false);
        }
        self.variable_cost_group_fundable(
            self.funding_goal(a),
            self.purpose_for_item(&a.item),
            spec,
            source,
            &selected,
            false,
        )
    }
    pub(super) fn variable_cost_selection_complete(&self) -> bool {
        let Some(a) = self.state.announcing.as_ref() else {
            return false;
        };
        let Some(spec) = a.additional_cost() else {
            return false;
        };
        let Some(minimum) = spec.kind.variable_cost_minimum() else {
            return false;
        };
        let selected = a
            .additional_group
            .as_deref()
            .map_or(&[][..], |rows| rows.as_slice());
        if a.additional_group_complete || selected.len() < usize::from(minimum) {
            return false;
        }
        if self.cast_costs_mana_paid() {
            return self.cast_cost_group_fundable(selected, true);
        }
        self.variable_cost_group_fundable(
            self.funding_goal(a),
            self.purpose_for_item(&a.item),
            spec,
            match a.item.source {
                Some(value) => value,
                None => return false,
            }
            .object,
            selected,
            true,
        )
    }
    pub(super) fn finish_additional_cost_group(&mut self) {
        assert!(
            self.variable_cost_selection_complete(),
            "incomplete ranged cost"
        );
        let a = self.state.active_announcement_mut();
        a.additional_group.get_or_insert_default();
        a.additional_group_complete = true;
        self.state.pending = Pending::PayCosts {
            player: a.item.controller,
        };
        self.resume_cast_cost_selection();
    }
    pub(super) fn pay_variable_additional_cost(
        &mut self,
        a: &mut Announcement,
        spec: AdditionalCost,
    ) {
        let source_details = a.item.source.or_rollback("cost source");
        let source = source_details.object;
        let selected = a
            .additional_group
            .as_deref()
            .or_rollback("selected ranged cost");
        assert!(a.additional_group_complete);
        if spec
            .kind
            .variable_cost_minimum()
            .is_none_or(|minimum| selected.len() < usize::from(minimum))
        {
            transaction::abort("incomplete variable cost");
        }
        let mut used = linear::IdSet::default();
        assert!(selected.iter().all(|&r| {
            used.insert(linear::identity(Some(r)))
                && self.additional_candidate(spec, a.item.controller, source, r)
        }));
        if self.object_ref(source.card) == source && self.on_battlefield(source.card) {
            a.item.source.as_mut().or_rollback("object source").facts =
                DamageFacts::from_view(&self.object_view(source.card));
            self.refresh_local_source_counter_quantities(&mut a.item);
        }
        let paid = match spec.kind.payment_kind() {
            EffectChoiceKind::SacrificeRange { .. } => {
                let captures_power = a.item.program().is_some_and(|(_, program)| {
                    program.iter().any(|op| {
                        matches!(op, Instruction::CreateTokenSizedFromSacrificedPower { .. })
                    })
                });
                let include_source = match a.item.kind {
                    StackKind::ActivatedAbility { ability }
                        if !a.activation_cost_route.replaces_printed_cost() =>
                    {
                        sacrifices_source_with_range(source_details.card.activation(ability).cost)
                    }
                    _ => false,
                };
                if include_source
                    && (!self.on_battlefield(source.card) || self.object_ref(source.card) != source)
                {
                    transaction::abort("combined sacrifice source unavailable");
                }
                let sacrifices: Vec<_> = include_source
                    .then_some(source)
                    .into_iter()
                    .chain(selected.iter().copied())
                    .map(|object| (a.item.controller, object.card))
                    .collect();
                let mut total_power = 0;
                let paid = self
                    .sacrifice_cost_outcome_and_power_caused_by(
                        &sacrifices,
                        captures_power.then_some(&mut total_power),
                        additional_costs::records_sacrificed_creature_types(&a.item),
                        self.white_instant_or_sorcery(&a.item),
                    )
                    .or_rollback("legal ranged sacrifice cost");
                if captures_power {
                    a.item.sacrificed_power = Some(Box::new(total_power));
                }
                if let Some(cast) = &mut a.item.cast {
                    cast.ranged_sacrifices = paid.count;
                }
                paid
            }
            EffectChoiceKind::ExileGraveyardRange { .. }
            | EffectChoiceKind::ExilePermanentsForTargetManaValue { .. } => {
                let total_mana_value = match spec.kind {
                    EffectChoiceKind::ExilePermanentsForTargetManaValue { minimum } => {
                        let value = selected
                            .iter()
                            .map(|r| self.object_mana_value(r.card))
                            .try_fold(0u64, u64::checked_add)
                            .capacity("exiled mana value exhausted");
                        if minimum.is_none_or(|minimum| value < minimum) {
                            transaction::abort("unpaid target mana value");
                        }
                        Some(value)
                    }
                    _ => None,
                };
                self.pay_exile_cost_group(a, selected, total_mana_value)
            }
            _ => unreachable!("ranged cost"),
        };
        if let Some(value) = paid.total_mana_value {
            a.item.x = u32::try_from(value).ok();
        }
        a.item.paid_additional_cost = Some(Box::new(paid));
        a.additional_paid = true;
    }

    pub(super) fn pay_exile_cost_group(
        &mut self,
        a: &Announcement,
        selected: &[ObjectRef],
        total_mana_value: Option<u64>,
    ) -> PaidAdditionalCostView {
        // Capture the owned prepayment announcement for entry-redirection
        // rollback. The actual chosen group remains frozen across choices.
        let mut checkpoint = self.atomic_zone_cost_checkpoint(None);
        checkpoint.before.announcing = Some(a.clone());
        let plans = self
            .plan_atomic_zone_cost(
                &selected
                    .iter()
                    .map(|&r| (r, Zone::Exile))
                    .collect::<Vec<_>>(),
            )
            .or_rollback("legal exile cost");
        if plans
            .iter()
            .any(|(_, plan)| !plan.prevented && plan.destination == Zone::Battlefield)
        {
            let paid = PaidAdditionalCostView {
                count: plans
                    .iter()
                    .filter(|(_, plan)| !plan.prevented && plan.destination == Zone::Exile)
                    .count() as u64,
                selected: selected.len() as u64,
                total_mana_value,
                sacrificed_creatures: None,
                sacrificed_vehicle: false,
                sacrificed_outlaw: false,
                sacrificed_suspected: false,
                sacrificed_klingon: false,
                sacrificed_legendary: false,
                sacrificed_characteristics: None,
                sacrificed_creature_types: None,
                discarded_kinds: None,
                discarded_creature_types: None,
                discarded_mana_value: None,
            };
            self.stage_atomic_zone_cost(plans, checkpoint);
            paid
        } else {
            let events = self
                .commit_atomic_zone_cost(plans)
                .or_rollback("valid exile batch");
            let paid = PaidAdditionalCostView {
                count: events
                    .iter()
                    .filter(|event| event.moved && event.destination == Zone::Exile)
                    .count() as u64,
                selected: selected.len() as u64,
                total_mana_value,
                sacrificed_creatures: None,
                sacrificed_vehicle: false,
                sacrificed_outlaw: false,
                sacrificed_suspected: false,
                sacrificed_klingon: false,
                sacrificed_legendary: false,
                sacrificed_characteristics: None,
                sacrificed_creature_types: None,
                discarded_kinds: None,
                discarded_creature_types: None,
                discarded_mana_value: None,
            };
            self.finish_zone_events(&events, &[]);
            paid
        }
    }
}
