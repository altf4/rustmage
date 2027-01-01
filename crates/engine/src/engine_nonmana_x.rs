//! Nonmana X declarations bounded by exact payable objects or their mana values.
use super::*;

pub(super) trait NonmanaSpell {
    fn spell_nonmana_x(self) -> bool;
    fn spell_card_count_x(self) -> bool;
    fn spell_sacrifice_mana_value_x(self) -> bool;
}

impl NonmanaSpell for Card {
    fn spell_nonmana_x(self) -> bool {
        self.additional_cost().is_some_and(|cost| {
            matches!(
                cost.kind,
                EffectChoiceKind::SacrificeManaValue { value: None }
                    | EffectChoiceKind::DiscardXCards(None)
                    | EffectChoiceKind::ExileXGraveyardCards
                    | EffectChoiceKind::SacrificeXPermanents
            )
        })
    }

    fn spell_card_count_x(self) -> bool {
        self.additional_cost().is_some_and(|cost| {
            matches!(
                cost.kind,
                EffectChoiceKind::DiscardXCards(None)
                    | EffectChoiceKind::ExileXGraveyardCards
                    | EffectChoiceKind::SacrificeXPermanents
            )
        })
    }

    fn spell_sacrifice_mana_value_x(self) -> bool {
        self.additional_cost().is_some_and(|cost| {
            matches!(
                cost.kind,
                EffectChoiceKind::SacrificeManaValue { value: None }
            )
        })
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn affine_x(value: AmountValue) -> Option<(u128, u128)> {
    let mut pending = vec![value];
    let (mut factor, mut offset) = (0u128, 0u128);
    while let Some(term) = pending.pop() {
        match term {
            AmountValue::ChosenX => factor = factor.checked_add(1)?,
            AmountValue::Fixed(n) => offset = offset.checked_add(u128::from(n))?,
            AmountValue::Sum(terms) => pending.extend_from_slice(terms),
            _ => return None,
        }
    }
    Some((factor, offset))
}

pub(super) trait NonmanaActivation {
    fn counter_target_ceiling(&self) -> Option<(CounterKind, TargetRule)>;
    fn declares_target_value_x(&self) -> bool;
}

impl NonmanaActivation for ActivatedAbility {
    fn counter_target_ceiling(&self) -> Option<(CounterKind, TargetRule)> {
        let spec = self.targets.single()?;
        if spec.min == 1
            && spec.max == 1
            && let TargetRule::ManaValueAtMost {
                base,
                amount: AmountValue::PaidSourceCounterQuantity(kind),
                ..
            } = spec.rule
            && self.source_counter_cost() == Some(kind)
        {
            Some((kind, *base))
        } else {
            None
        }
    }
    fn declares_target_value_x(&self) -> bool {
        self.nonmana_x()
            || self.counter_target_ceiling().is_some()
            || self.loyalty_target_value_base().is_some()
            || self.x_symbols() != 0
                && (self.targets.chosen_x_target_ceiling().is_some()
                    || self.targets.single().is_some_and(|spec| {
                        matches!(spec.rule, TargetRule::ManaValueExactly { amount, .. }
                            if affine_x(amount).is_some_and(|(factor, _)| factor != 0))
                    }))
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Announcement {
    pub(super) fn declares_target_value_x(&self) -> bool {
        matches!(self.item.kind, StackKind::ActivatedAbility { ability }
            if self.item.source.is_some_and(|source| source.card.activation(ability).declares_target_value_x()))
    }

    pub(super) fn nonmana_x(&self) -> bool {
        match self.item.kind {
            StackKind::Spell => self.item.source.is_some_and(|s| s.card.spell_nonmana_x()),
            StackKind::ActivatedAbility { ability } => match self.item.source {
                Some(value) => value,
                None => return false,
            }
            .card
            .activation(ability)
            .nonmana_x(),
            _ => false,
        }
    }

    pub(super) fn spell_card_count_x(&self) -> bool {
        self.item.kind == StackKind::Spell
            && self
                .item
                .source
                .is_some_and(|source| source.card.spell_card_count_x())
    }

    /// Inspect the printed cost even after the choice is bound to a count.
    pub(super) fn sacrifice_count_x_filter(&self) -> Option<SacrificeFilter> {
        let card = self.item.source?.card;
        let cost = match self.item.kind {
            StackKind::Spell => card.additional_cost()?,
            StackKind::ActivatedAbility { ability } => card.activation(ability).cost.additional?,
            _ => return None,
        };
        (cost.kind == EffectChoiceKind::SacrificeXPermanents).then_some(cost.filter)
    }

    pub(super) fn spell_sacrifice_mana_value_x(&self) -> bool {
        self.item.kind == StackKind::Spell
            && self
                .item
                .source
                .is_some_and(|source| source.card.spell_sacrifice_mana_value_x())
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn card_count_spell_x_fundable(&self, a: &Announcement, x: u32) -> bool {
        let mut proposal = a.clone();
        proposal.item.x = Some(x);
        proposal.plan = self.target_spec(&proposal.item);
        self.item_targets_available(&proposal.item, proposal.plan)
            && proposal
                .cost_options()
                .any(|cost| self.announcement_cost_fundable(&proposal, cost))
    }

    /// Each larger declaration requires one more distinct card at payment.
    /// A mana ability can change the cost inventory before the player
    /// selects the payment group. Price each probe through the owned cast
    /// transaction so the target and cost cohorts remain independent.
    pub(super) fn card_count_spell_x_intervals(&self, a: &Announcement) -> Vec<XInterval> {
        if !self.card_count_spell_x_fundable(a, 0) {
            return Vec::new();
        }
        let mut maximum = 0u32;
        let mut high = u32::try_from(self.state.objects.len()).unwrap_or(u32::MAX);
        if a.sacrifice_count_x_filter().is_some() {
            high = self.sacrifice_spell_target_ceiling(a).unwrap_or(high);
            if let Some(stationary) = self.stationary_sacrifice_count_ceiling(a) {
                high = high.min(stationary);
            }
            // The typical bound is attainable using ordinary taps. Verify
            // that witness once before falling back to controlled-cost probes.
            if high != 0 && self.card_count_spell_x_fundable(a, high) {
                maximum = high;
            }
        } else if let Some(stationary) = self.stationary_discard_spell_ceiling(a) {
            high = high.min(stationary);
            if high != 0 && self.card_count_spell_x_fundable(a, high) {
                maximum = high;
            }
        }
        while maximum < high {
            let probe = maximum + (high - maximum).div_ceil(2);
            if self.card_count_spell_x_fundable(a, probe) {
                maximum = probe;
            } else {
                high = probe - 1;
            }
        }
        vec![XInterval {
            minimum: 0,
            maximum,
        }]
    }

    fn sacrifice_spell_target_ceiling(&self, a: &Announcement) -> Option<u32> {
        let (plan, _) = a.item.program()?;
        let (group, _) = self.exact_x_target_group(&a.item)?;
        let spec = plan.group(group)?;
        if spec.rule != TargetRule::CREATURE {
            return None;
        }
        let mut count = 0u32;
        self.visit_item_targets(&a.item, spec.rule, |_| {
            count = count.saturating_add(1);
            false
        });
        if spec.max != 0 {
            count = count.min(u32::try_from(spec.max).unwrap_or(u32::MAX));
        }
        Some(count)
    }

    pub(super) fn visit_sacrifice_value_x(
        &self,
        a: &Announcement,
        mut emit: impl FnMut(u32) -> bool,
    ) -> bool {
        // A sacrifice is priced from the current battlefield. Other zones
        // (including hidden hands and libraries) cannot supply future material.
        let mut values = Vec::new();
        for (index, object) in self.state.objects.iter().enumerate() {
            if object.zone != Zone::Battlefield || object.controller != a.item.controller {
                continue;
            }
            let id = index as CardId;
            if let Ok(value) = u32::try_from(self.object_mana_value(id)) {
                values.push(value);
            }
        }
        linear::order(&mut values, |&v| u128::from(v));
        values.dedup();
        linear::price_bands(values.into_iter()).any(|value| {
            let mut proposal = a.clone();
            proposal.item.x = Some(value);
            if proposal
                .limited_cast_permission
                .as_deref()
                .copied()
                .and_then(LimitedCastPermission::maximum_mana_value)
                .is_some_and(|maximum| proposal.item.mana_value() > maximum)
            {
                return false;
            }
            self.capture_division(&mut proposal.item);
            proposal.plan = self.target_spec(&proposal.item);
            self.item_targets_available(&proposal.item, proposal.plan)
                && proposal
                    .cost_options()
                    .any(|cost| self.announcement_cost_fundable(&proposal, cost))
                && emit(value)
        })
    }

    pub(super) fn sacrifice_value_x_intervals(&self, a: &Announcement) -> Vec<XInterval> {
        let mut intervals: Vec<XInterval> = Vec::new();
        self.visit_sacrifice_value_x(a, |value| {
            if let Some(last) = intervals.last_mut()
                && last.maximum.checked_add(1) == Some(value)
            {
                last.maximum = value;
            } else {
                intervals.push(XInterval {
                    minimum: value,
                    maximum: value,
                });
            }
            false
        });
        intervals
    }

    pub(super) fn target_value_x_intervals(&self, a: &Announcement) -> Vec<XInterval> {
        let StackKind::ActivatedAbility { ability } = a.item.kind else {
            unreachable!("activation X");
        };
        let source = a.item.source.or_rollback("activation source");
        let definition = source.card.activation(ability);
        if definition.cost.additional.is_some_and(|additional| {
            matches!(
                additional.kind,
                EffectChoiceKind::SacrificeManaValue { value: None }
            )
        }) {
            return self.sacrifice_value_x_intervals(a);
        }
        if definition.quantity_x_cost() || definition.targets.chosen_x_target_ceiling().is_some() {
            return self.activation_x_intervals(a);
        }
        let Some((TargetPlan::Single(spec), _)) = a.item.program() else {
            return Vec::new();
        };
        let TargetRule::ManaValueExactly { base, amount, .. } = spec.rule else {
            return Vec::new();
        };
        let Some((factor, offset)) = affine_x(amount).filter(|(factor, _)| *factor > 0) else {
            return Vec::new();
        };
        let minimum = definition.minimum_x();
        // Exact legal targets bound the declarations before any costs are paid.
        let mut values = Vec::new();
        self.visit_item_target_mana_values(&a.item, *base, |value| {
            if let Some(delta) = u128::from(value).checked_sub(offset)
                && delta % factor == 0
                && let Ok(x) = u32::try_from(delta / factor)
                && x >= minimum
            {
                values.push(x);
            }
            false
        });
        linear::order(&mut values, |&v| u128::from(v));
        values.dedup();
        if values.is_empty() {
            return Vec::new();
        }
        if spec.min == 1
            && spec.max == 1
            && matches!(base, TargetRule::Spell { .. })
            && definition.cost
                == (ActivationCost {
                    additional: Some(AdditionalCost {
                        kind: EffectChoiceKind::DiscardManaValue { value: None },
                        ..AdditionalCost::DISCARD
                    }),
                    ..ActivationCost::ZERO
                })
            && definition.program.first() == Some(&Instruction::ActivationNonmanaX)
            && self.item_activation_generic_increase(&a.item, false) == 0
            && !self.item_has_activation_subtype_target_tax(&a.item)
        {
            // The sole payment is one card. Intersect the two ordered domains
            // once instead of rescanning the private hand for each stack value.
            let mut hand = Vec::new();
            for (i, object) in self.state.objects.iter().enumerate() {
                if object.zone == Zone::Hand
                    && object.owner == a.item.controller
                    && object.is_card()
                    && i != source.id as usize
                    && let Ok(value) = u32::try_from(self.object_mana_value(i as CardId))
                {
                    hand.push(value);
                }
            }
            linear::order(&mut hand, |&v| u128::from(v));
            let mut available = hand.into_iter().peekable();
            values.retain(|value| {
                while available.peek().is_some_and(|next| next < value) {
                    available.next();
                }
                available.peek() == Some(value)
            });
        } else if spec.min == 1
            && spec.max == 1
            && matches!(base, TargetRule::Object(_) | TargetRule::Spell { .. })
            && matches!(
                definition.program.first(),
                Some(Instruction::ActivationX | Instruction::ActivationXWithMinimum { .. })
            )
            && !a.item.has_scaled_division()
            && self.exact_x_target_group(&a.item).is_none()
            && !definition.life_x_cost()
            && definition.cost.additional.is_none()
            && !Self::activation_target_sensitive(source.card, ability)
            && !self.item_has_equipment_activation_target_discount(&a.item)
            && !self.item_has_activation_subtype_target_tax(&a.item)
        {
            // Each value already has a target witness. Uncoupled mana X has
            // one payable prefix, so a single pricing search bounds them all.
            let Some(payable) = self.activation_x_intervals(a).into_iter().next() else {
                return Vec::new();
            };
            values.truncate(values.partition_point(|&value| value <= payable.maximum));
        } else {
            values = linear::price_bands(values.into_iter())
                .filter(|&value| {
                    let mut proposal = a.clone();
                    proposal.item.x = Some(value);
                    proposal.plan = self.target_spec(&proposal.item);
                    self.item_targets_available(&proposal.item, proposal.plan)
                        && proposal
                            .cost_options()
                            .any(|cost| self.announcement_cost_fundable(&proposal, cost))
                })
                .collect();
        }
        let mut result: Vec<XInterval> = Vec::new();
        for value in values {
            if let Some(last) = result.last_mut()
                && last.maximum.checked_add(1) == Some(value)
            {
                last.maximum = value;
            } else {
                result.push(XInterval {
                    minimum: value,
                    maximum: value,
                });
            }
        }
        result
    }
}
