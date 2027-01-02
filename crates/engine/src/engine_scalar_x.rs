//! Price a fixed number of distinct intervals, each using at most a
//! fixed number of probes per bit of a u32. Never iterate up to X.
use super::*;
use crate::cards::CastFilter;

const SCALAR_X_END: u64 = u32::MAX as u64 + 1;
/// Probe near the board size before bisecting a vast numeric range.
/// This is a hint, never a ceiling. If the probe succeeds, the rest
/// of the range stays available, including a full u32 mana pool.
fn last_payable(mut low: u32, mut high: u32, objects: usize, can_pay: impl Fn(u32) -> bool) -> u32 {
    let hint = u32::try_from(objects)
        .unwrap_or(u32::MAX)
        .saturating_mul(2)
        .max(16);
    if hint < (high - low) / 2 {
        let pivot = low + hint;
        if can_pay(pivot) {
            low = pivot;
        } else {
            high = pivot - 1;
        }
    }
    while low < high {
        let mid = low + (high - low).div_ceil(2);
        if can_pay(mid) {
            low = mid;
        } else {
            high = mid - 1;
        }
    }
    low
}

pub(super) trait ScalarXFilter {
    fn add_scalar_x_cuts(self, card: Card, cuts: &mut Vec<u64>);
}

impl ScalarXFilter for CastFilter {
    fn add_scalar_x_cuts(self, card: Card, cuts: &mut Vec<u64>) {
        let symbols = u64::from(card.x_symbols());
        if symbols == 0 {
            return;
        }
        let cut = |mana_value: u64| {
            mana_value
                .saturating_sub(card.fixed_mana_value())
                .div_ceil(symbols)
                .min(SCALAR_X_END)
        };
        let mut pending = vec![self];
        while let Some(value) = pending.pop() {
            match value {
                Self::ManaValueMinimum { filter, minimum } => {
                    cuts.push(cut(minimum));
                    pending.push(*filter);
                }
                Self::ManaValueMaximum { filter, maximum } => {
                    if let Some(first_excluded) = maximum.checked_add(1) {
                        cuts.push(cut(first_excluded));
                    }
                    pending.push(*filter);
                }
                Self::AnyOf(filters) => {
                    for filter in filters {
                        pending.push(*filter);
                    }
                }
                Self::Colors { filter, .. }
                | Self::ManaSymbols { filter, .. }
                | Self::TargetCount { filter, .. }
                | Self::Targeted { filter, .. }
                | Self::CasterMainPhase { filter }
                | Self::CasterOffTurn { filter } => pending.push(*filter),
                _ => {}
            }
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    fn scalar_x_end(&self, card: Card) -> u64 {
        if card.cast_x_at_most_players() {
            // The game ends on a player loss, so an active game has both seats.
            self.state.players.len() as u64 + 1
        } else {
            SCALAR_X_END
        }
    }
    pub(super) fn scalar_x_total(
        &self,
        actor: Player,
        id: CardId,
        base: ManaCost,
        x: u32,
    ) -> Option<ManaCost> {
        let extra = self
            .state
            .announcing
            .as_ref()
            .filter(|a| {
                a.item
                    .source
                    .or_rollback("cost announcement has object source")
                    .id
                    == id
                    && a.item.controller == actor
            })
            .map_or(0, Self::announcement_optional_reduction);
        self.scalar_x_total_with_extra(actor, id, base, x, self.effective_spell_card(id), extra)
    }
    pub(super) fn scalar_x_total_for_definition(
        &self,
        actor: Player,
        id: CardId,
        base: ManaCost,
        x: u32,
        card: Card,
    ) -> Option<ManaCost> {
        self.scalar_x_total_with_extra(actor, id, base, x, card, 0)
    }
    pub(super) fn scalar_x_total_with_extra(
        &self,
        actor: Player,
        id: CardId,
        base: ManaCost,
        x: u32,
        card: Card,
        reduction: u64,
    ) -> Option<ManaCost> {
        let a = self.state.announcing.as_ref().filter(|a| {
            a.item.kind == StackKind::Spell
                && a.item.controller == actor
                && a.item.source.is_some_and(|s| s.id == id && s.card == card)
        });
        self.scalar_x_total_with_symbols(
            actor,
            id,
            base,
            x,
            card,
            a.map_or(u32::from(card.x_symbols()), Announcement::payment_x_symbols),
            a.map_or(&[], |a| a.item.targets.as_slice()),
            reduction,
        )
    }
    #[allow(clippy::too_many_arguments)] // Keep printed value, payment symbols and target discounts independent.
    pub(super) fn scalar_x_total_with_symbols(
        &self,
        actor: Player,
        id: CardId,
        base: ManaCost,
        x: u32,
        card: Card,
        payment_symbols: u32,
        targets: &[BoundTarget],
        reduction: u64,
    ) -> Option<ManaCost> {
        if u64::from(x) >= self.scalar_x_end(card) {
            return None;
        }
        let base = Self::with_additional_target_mana(base, card, targets.len())?;
        let (per_target_increase, per_target_reduction) =
            self.spell_target_adjustments(actor, Some(card), targets, None);
        let extra = (u64::from(payment_symbols) * u64::from(x))
            .checked_add(self.target_spell_increase(actor, id, card, targets))?;
        let mana_value = card.fixed_mana_value() + u64::from(card.x_symbols()) * u64::from(x);
        let discount = card
            .target_cost_reduction()
            .filter(|r| {
                targets.iter().any(|b| {
                    self.same_target_object(*b)
                        && self.cast_target_matches(
                            r.rule,
                            actor,
                            self.object_ref(id),
                            card,
                            b.target,
                        )
                })
            })
            .map_or(
                ManaCost {
                    colored: [0; 6],
                    generic: 0,
                },
                |r| r.discount,
            );
        self.spell_total_with_reductions(
            actor,
            id,
            base,
            card,
            mana_value,
            extra.checked_add(per_target_increase)?,
            discount,
            reduction.saturating_add(per_target_reduction),
        )
    }
    pub(super) fn scalar_x_intervals(&self, actor: Player, id: CardId) -> XChoiceView {
        self.scalar_x_intervals_for_definition(actor, id, self.effective_spell_card(id))
    }
    pub(super) fn scalar_x_intervals_for_definition(
        &self,
        actor: Player,
        id: CardId,
        card: Card,
    ) -> XChoiceView {
        let current = self.state.announcing.as_ref().filter(|a| {
            a.item.kind == StackKind::Spell
                && a.item.controller == actor
                && a.item.source.is_some_and(|s| s.id == id && s.card == card)
        });
        self.scalar_x_intervals_with_announcement(actor, id, card, current)
    }
    // Before announcing X, even an otherwise fixed target plan may have no
    // legal subjects at X = 0. Availability is decided by the funded domain.
    pub(super) fn parity_depends_on_x(&self, card: Card) -> bool {
        card.x_symbols() % 2 == 1
            && self.state.entry_values.as_ref().is_some_and(|choices| {
                choices.iter().any(|row| {
                    matches!(row.value, EntryChoiceValue::ManaValueParity(_))
                        && self.object_ref(row.object.card) == row.object
                        && self.on_battlefield(row.object.card)
                        && self
                            .keywords(row.object.card)
                            .intersects(Keywords::PROTECTION_EVEN.union(Keywords::PROTECTION_ODD))
                })
            })
            && matches!(
                card.effect(),
                Effect::Spell(..) | Effect::Aura(..) | Effect::Modal(_)
            )
    }

    pub(super) fn protection_depends_on_x(&self, card: Card) -> bool {
        self.parity_depends_on_x(card)
            || (card.x_symbols() != 0 && self.value_protection_exceptions().next().is_some())
    }

    fn value_protection_exceptions(&self) -> impl Iterator<Item = u64> + '_ {
        self.state
            .entry_values
            .iter()
            .flat_map(|rows| rows.iter())
            .filter_map(|row| {
                if matches!(row.value, EntryChoiceValue::Number(_))
                    && self.on_battlefield(row.object.card)
                {
                    ability_world::CharacteristicWorld::protection_exception(self, row.object.card)
                } else {
                    None
                }
            })
    }

    pub(super) fn scalar_x_intervals_with_announcement(
        &self,
        actor: Player,
        id: CardId,
        card: Card,
        current: Option<&Announcement>,
    ) -> XChoiceView {
        let symbols = u64::from(card.x_symbols());
        let mut domain = XChoiceView {
            card: self.object_ref(id),
            intervals: Vec::new(),
            alternating: Vec::new(),
        };
        let counter_x = current.is_some_and(Announcement::flashback_counter_x);
        if !counter_x && current.map_or(symbols, |a| u64::from(a.payment_x_symbols())) == 0 {
            return domain;
        }
        let ordinary_library = current.map_or_else(
            || self.state.objects[id as usize].zone == Zone::Library,
            |a| {
                a.item.cast.is_some_and(|cast| {
                    cast.origin == Zone::Library && cast.method != CastMethod::LibraryLife
                }) && a.library_top_cast_permission().is_none()
            },
        ) && self.state.resolving.is_none()
            && !(self.state.objects[id as usize].owner != actor
                && self.state.players[actor.index()].opposing_library_top_play);
        let plan = current.map_or_else(
            || match card.effect() {
                Effect::Spell(plan, _) | Effect::Aura(plan) => plan,
                _ => TargetPlan::NONE,
            },
            |announcement| announcement.plan,
        );
        let source = self.object_ref(id);
        let minimum = if current.is_none_or(|announcement| announcement.item.mode.is_none())
            && let Effect::Modal(modes) = card.effect()
            && modes
                .iter()
                .any(|mode| mode.targets.chosen_x_target_ceiling().is_some())
        {
            modes
                .iter()
                .enumerate()
                .filter(|(index, mode)| {
                    self.spell_mode_eligible(actor, source, card, *index)
                        && self.cast_definition_targets_available(mode.targets, actor, source, card)
                })
                .filter_map(|(_, mode)| {
                    self.minimum_cast_target_x(mode.targets, actor, source, card)
                })
                .min()
        } else {
            self.minimum_cast_target_x(plan, actor, source, card)
        };
        let Some(minimum) = minimum else {
            return domain;
        };
        let Some((cast_minimum, cast_maximum)) = self.cast_x_bounds(actor, source, card) else {
            return domain;
        };
        let minimum = u64::from(
            minimum.max(u32::from(counter_x)).max(cast_minimum).max(
                current
                    .and_then(Announcement::kicker_x_minimum)
                    .unwrap_or(0),
            ),
        );
        let mut end = self.scalar_x_end(card).min(u64::from(cast_maximum) + 1);
        if let Some(maximum) = current.and_then(|a| a.maximum_timing_x) {
            end = end.min(u64::from(maximum) + 1);
        }
        if symbols != 0
            && let Some(maximum) = current
                .and_then(|a| a.limited_cast_permission.as_deref().copied())
                .and_then(LimitedCastPermission::maximum_mana_value)
        {
            let Some(remaining) = maximum.checked_sub(card.fixed_mana_value()) else {
                return domain;
            };
            end = end.min((remaining / symbols).saturating_add(1));
        }
        if minimum >= end {
            return domain;
        }
        let mut cuts = vec![minimum, end];
        let forbidden = self.prohibited_cast_values(actor);
        if symbols != 0 {
            for &value in forbidden {
                if let Some(delta) = value.checked_sub(card.fixed_mana_value())
                    && delta.is_multiple_of(symbols)
                {
                    let x = delta / symbols;
                    cuts.extend([x, x.saturating_add(1)]);
                }
            }
        }
        if ordinary_library {
            cast_origins::add_library_spell_value_cuts(self, actor, card, &mut cuts);
        }
        for rule in card.cost_reductions() {
            rule.filter.add_scalar_x_cuts(card, &mut cuts);
        }
        for &source in &self.state.static_sources {
            let o = &self.state.objects[source as usize];
            if o.controller == actor {
                for rule in o.card.cost_reductions() {
                    rule.filter.add_scalar_x_cuts(card, &mut cuts);
                }
            }
        }
        if symbols > 0 {
            let mut add_minimum = |minimum: u64| {
                cuts.push(
                    minimum
                        .saturating_sub(card.fixed_mana_value())
                        .div_ceil(symbols)
                        .min(SCALAR_X_END),
                )
            };
            self.visit_spell_tax_mana_value_thresholds(actor, source, card, &mut add_minimum);
            if let Some(state) = &self.state.mana_lots {
                for lot in &state.pools[actor.index()] {
                    if let mana_lots::ManaRestrictionView::SpellManaValueAtLeast(minimum) =
                        lot.quality.restriction
                    {
                        add_minimum(minimum);
                    }
                }
            }
            // A threshold also matters before the restricted producer has been tapped.
            for object in self.state.objects.iter() {
                for ability in object.card.activations() {
                    if let Some(ManaProduction::Tagged { quality, .. }) = ability.mana_production()
                        && let crate::cards::ManaRestriction::SpellManaValueAtLeast(minimum) =
                            quality.restriction
                    {
                        add_minimum(minimum);
                    }
                }
            }
        }
        // Parity can alternate at every X. Search each progression separately
        // without enumerating X, and only when a parity choice is present.
        let parity_protection = self.parity_depends_on_x(card);
        let parity = parity_protection
            || (!symbols.is_multiple_of(2) && self.spell_cast_requires_odd_mana_value(actor));
        // Exact-value protection may admit just one X, even when the
        // adjacent lower and higher costs have no legal target.
        let mut check_protection = parity_protection;
        if symbols != 0 {
            for value in self.value_protection_exceptions() {
                check_protection = true;
                if let Some(delta) = value.checked_sub(card.fixed_mana_value())
                    && delta.is_multiple_of(symbols)
                {
                    let x = delta / symbols;
                    cuts.extend([x, x.saturating_add(1)]);
                }
            }
        }
        let modes = match card.effect() {
            Effect::Modal(modes) if current.is_none_or(|a| a.item.mode.is_none()) => Some(modes),
            _ => None,
        };
        if check_protection
            && (plan.has_chosen_x_target_value()
                || modes.is_some_and(|modes| {
                    modes
                        .iter()
                        .any(|mode| mode.targets.has_chosen_x_target_value())
                }))
        {
            // Only battlefield sources can add parity-dependent eligibility
            // boundaries. Never split an observed range at a hidden card's value.
            for (index, object) in self.state.objects.iter().enumerate() {
                if object.zone == Zone::Battlefield {
                    let value = self.object_mana_value(index as CardId);
                    cuts.extend([value, value.saturating_add(1)]);
                }
            }
        }
        let count_discount = current.is_some_and(|a| self.add_target_price_x_cuts(a, &mut cuts));
        cuts.retain(|&cut| (minimum..=end).contains(&cut));
        linear::order(&mut cuts, |&v| u128::from(v));
        cuts.dedup();
        let fundable = |x| {
            if check_protection {
                if let Some(modes) = modes {
                    if !modes.iter().enumerate().any(|(index, mode)| {
                        self.spell_mode_eligible(actor, source, card, index)
                            && self.cast_targets_at_x(mode.targets, actor, source, card, x)
                    }) {
                        return false;
                    }
                } else if current.is_none() && !self.cast_targets_at_x(plan, actor, source, card, x)
                {
                    return false;
                }
            }
            if let Some(a) = current {
                let mut candidate = a.clone();
                candidate.item.x = Some(x);
                candidate.plan = self.chosen_x_target_plan(&candidate, x);
                if check_protection
                    && modes.is_none()
                    && !self.item_targets_available(&candidate.item, candidate.plan)
                {
                    return false;
                }
                return candidate
                    .cost_options()
                    .filter(|cost| a.cost.is_none_or(|locked| locked == *cost))
                    .any(|cost| self.announced_x_fundable(&candidate, cost));
            }
            card.cost_options()
                .filter(|&base| {
                    self.spell_cost_option_available_for_definition(actor, id, base, card)
                })
                .any(|base| {
                    self.scalar_x_total_for_definition(actor, id, base, x, card)
                        .is_some_and(|cost| {
                            self.spell_can_fund_total_at_value(
                                actor,
                                id,
                                cost,
                                None,
                                card,
                                Some(card.fixed_mana_value() + symbols * u64::from(x)),
                            )
                        })
                })
        };
        for ends in linear::price_bands(cuts.windows(2)) {
            let lo = ends[0] as u32;
            let hi = (ends[1] - 1) as u32;
            if ordinary_library
                && !cast_origins::library_spell_value_permission(
                    self,
                    actor,
                    card,
                    card.fixed_mana_value() + symbols * u64::from(lo),
                )
            {
                continue;
            }
            if forbidden.contains(&(card.fixed_mana_value() + symbols * u64::from(lo))) {
                continue;
            }
            let search = |first: u32, stride: u32| {
                let value = |i: u32| first + i * stride;
                let (mut left, mut right) = (0, (hi - first) / stride);
                if fundable(first) {
                    let left = last_payable(left, right, self.state.objects.len(), |i| {
                        fundable(value(i))
                    });
                    Some(XInterval {
                        minimum: first,
                        maximum: value(left),
                    })
                } else if count_discount && right > 0 && fundable(value(right)) {
                    // Newly available targets can reduce the total by more than
                    // the next X symbol increases it. Locate the first payable value.
                    let maximum = value(right);
                    while left < right {
                        let mid = left + (right - left) / 2;
                        if fundable(value(mid)) {
                            right = mid;
                        } else {
                            left = mid + 1;
                        }
                    }
                    Some(XInterval {
                        minimum: value(left),
                        maximum,
                    })
                } else {
                    None
                }
            };
            let range = if parity && lo != hi {
                match (search(lo, 2), search(lo + 1, 2)) {
                    (None, None) => continue,
                    (Some(a), Some(b))
                        if a.minimum.abs_diff(b.minimum) == 1
                            && a.maximum.abs_diff(b.maximum) == 1 =>
                    {
                        XInterval {
                            minimum: a.minimum.min(b.minimum),
                            maximum: a.maximum.max(b.maximum),
                        }
                    }
                    (Some(a), None) | (None, Some(a)) if a.minimum == a.maximum => a,
                    (a, b) => {
                        domain.alternating.extend(a.into_iter().chain(b));
                        continue;
                    }
                }
            } else if let Some(range) = search(lo, 1) {
                range
            } else {
                continue;
            };
            if let Some(last) = domain.intervals.last_mut()
                && u64::from(last.maximum) + 1 == u64::from(range.minimum)
            {
                last.maximum = range.maximum;
            } else {
                domain.intervals.push(range);
            }
        }
        domain
    }
    pub(super) fn activation_x_intervals(&self, a: &Announcement) -> Vec<XInterval> {
        let StackKind::ActivatedAbility { ability } = a.item.kind else {
            unreachable!("activation X announcement")
        };
        let source = a.item.source.or_rollback("activation source");
        let definition = source.card.activation(ability);
        let minimum = definition.minimum_x();
        let counted_objects = definition.counted_object_x_cost();
        let ceiling = definition.targets.chosen_x_target_ceiling();
        let fundable = |value: u32| {
            let mut probe = a.clone();
            probe.declare_x(value);
            if definition.quantity_x_cost() || ceiling.is_some() {
                probe.plan = self.target_spec(&probe.item);
                if !self.item_targets_available(&probe.item, probe.plan) {
                    return false;
                }
            }
            probe
                .cost_options()
                .any(|cost| self.announced_x_fundable(&probe, cost))
        };
        // Each contributor to a grouped tap, sacrifice, exile or discard cost is a distinct object,
        // including cards that could enter during an intervening mana ability.
        let mut upper = if counted_objects {
            u32::try_from(self.state.objects.len()).unwrap_or(u32::MAX)
        } else {
            u32::MAX
        };
        if let Some(kind) = a.item.source_counter_mana_x() {
            let available = self.counter_count(source.id, kind);
            upper = upper.min(u32::try_from(available).unwrap_or(u32::MAX));
        }
        if minimum > upper {
            return Vec::new();
        }
        if let Some((spec, base)) = ceiling
            && *base == TargetRule::CREATURE
            && spec.min == 1
            && spec.max == 1
            && matches!(spec.rule, TargetRule::PowerAtMostX { x: None, .. })
            && definition
                .cost
                .additional
                .is_some_and(|cost| cost.kind == EffectChoiceKind::TapXPermanents)
            && !a.item.has_scaled_division()
            && self.exact_x_target_group(&a.item).is_none()
            && !Self::activation_target_sensitive(source.card, ability)
            && !self.item_has_equipment_activation_target_discount(&a.item)
            && !self.item_has_activation_subtype_target_tax(&a.item)
        {
            // Once the first legal creature is reachable, larger X values
            // only add targets. Payability can only shrink as the tap group
            // grows, so every value through the payable maximum is legal.
            let mut first = None::<u32>;
            self.visit_item_targets(&a.item, *base, |target| {
                if let Target::Card(card) = target
                    && let Ok(bound) = u32::try_from(Self::target_x_bound(self, spec.rule, card))
                    && bound <= upper
                {
                    let bound = bound.max(minimum);
                    first = Some(first.map_or(bound, |old| old.min(bound)));
                }
                first == Some(minimum)
            });
            let Some(first) = first.filter(|&first| fundable(first)) else {
                return Vec::new();
            };
            return vec![XInterval {
                minimum: first,
                maximum: last_payable(first, upper, self.state.objects.len(), fundable),
            }];
        }
        let end = u64::from(upper) + 1;
        let mut boundaries = vec![u64::from(minimum), end];
        if let Some((spec, base)) = ceiling {
            // A newly legal target can change the achievable price, so funding is
            // monotone only between values at which the target set changes.
            self.visit_item_targets(&a.item, *base, |target| {
                if let Target::Card(card) = target {
                    let bound = Self::target_x_bound(self, spec.rule, card);
                    if u64::from(minimum) < bound && bound < end {
                        boundaries.push(bound);
                    }
                }
                false
            });
            linear::order(&mut boundaries, |&v| u128::from(v));
            boundaries.dedup();
        }
        let mut intervals: Vec<XInterval> = Vec::new();
        for pair in linear::price_bands(boundaries.windows(2)) {
            let low = pair[0] as u32;
            if !fundable(low) {
                continue;
            }
            let payable = last_payable(
                low,
                (pair[1] - 1) as u32,
                self.state.objects.len(),
                fundable,
            );
            if let Some(last) = intervals.last_mut()
                && last.maximum.checked_add(1) == Some(low)
            {
                last.maximum = payable;
            } else {
                intervals.push(XInterval {
                    minimum: low,
                    maximum: payable,
                });
            }
        }
        intervals
    }
    fn life_x_intervals(&self, a: &Announcement) -> Vec<XInterval> {
        // Keep the full announcement, including any cost of casting from
        // another zone. The chosen life payment is in addition to those costs.
        let cost = Self::announcement_base_cost(a);
        let fundable = |x| {
            let mut proposal = a.clone();
            proposal.declare_x(x);
            proposal.add_life_cost(x);
            self.announced_x_fundable(&proposal, cost)
        };
        let Some(source) = a.item.source else {
            return Vec::new();
        };
        let Some((minimum, maximum)) =
            self.cast_x_bounds(a.item.controller, source.object, source.card)
        else {
            return Vec::new();
        };
        if !fundable(minimum) {
            return Vec::new();
        }
        vec![XInterval {
            minimum,
            maximum: last_payable(minimum, maximum, self.state.objects.len(), fundable),
        }]
    }
    fn casualty_x_intervals(&self) -> Vec<XInterval> {
        if !self.casualty_x_fundable(0) {
            return Vec::new();
        }
        // Higher X only restricts the eligible payer set. Finding a tight bracket
        // first keeps ordinary low-power declarations cheap.
        let (mut low, mut high) = (0u32, 1u32);
        while self.casualty_x_fundable(high) {
            low = high;
            if high == u32::MAX {
                break;
            }
            high = high.saturating_mul(2);
        }
        while low < high {
            let mid = low + (high - low).div_ceil(2);
            if self.casualty_x_fundable(mid) {
                low = mid;
            } else {
                high = mid - 1;
            }
        }
        vec![XInterval {
            minimum: 0,
            maximum: low,
        }]
    }

    pub(super) fn visit_x_actions(&self, emit: &mut impl FnMut(Action) -> bool) -> bool {
        self.x_choice().is_some_and(|domain| {
            domain
                .intervals
                .into_iter()
                .map(|r| (r, 1u32))
                .chain(domain.alternating.into_iter().map(|r| (r, 2)))
                .any(|(range, stride)| {
                    let count = (range.maximum - range.minimum) / stride;
                    let mut visit = |i| {
                        emit(Action::ChooseX {
                            value: range.minimum + i * stride,
                        })
                    };
                    if count <= 64 {
                        (0..=count).any(visit)
                    } else {
                        visit(0) || visit(count / 2) || visit(count)
                    }
                })
        })
    }

    pub fn x_choice(&self) -> Option<XChoiceView> {
        self.choice_hint(|| self.read_x_choice())
    }
    fn read_x_choice(&self) -> Option<XChoiceView> {
        if matches!(self.state.pending, Pending::FaceUpPayment { .. }) {
            return self.face_up_x_choice();
        }
        if matches!(self.state.pending, Pending::PlotX { .. }) {
            return self.plot_x_choice();
        }
        if let Pending::ResolutionX { player } = self.state.pending {
            if self.choosing_evidence_x() {
                return Some(XChoiceView {
                    alternating: Vec::new(),
                    card: self.state.resolving.as_ref()?.item.source?.object,
                    intervals: vec![XInterval {
                        minimum: 0,
                        maximum: self.maximum_evidence_x(player),
                    }],
                });
            }
            let payment = self.variable_resolution_mana_payment()?;
            let fundable = |cost: ManaCost| {
                self.can_fund(FundingGoal {
                    actor: player,
                    required: cost.colored,
                    generic: cost.generic,
                    reserve: None,
                    source: None,
                })
            };
            let base = payment.cost(0);
            let card = self.state.resolving.as_ref()?.item.source?.object;
            if base != ManaCost::ZERO && !fundable(base) {
                return Some(XChoiceView {
                    alternating: Vec::new(),
                    card,
                    intervals: Vec::new(),
                });
            }
            let mut lo = 0u64;
            let mut hi = u64::from(payment.maximum.unwrap_or(u32::MAX)) + 1;
            while lo + 1 < hi {
                let mid = lo + (hi - lo) / 2;
                if fundable(payment.cost(mid as u32)) {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            return Some(XChoiceView {
                alternating: Vec::new(),
                card,
                intervals: vec![XInterval {
                    minimum: 0,
                    maximum: lo as u32,
                }],
            });
        }
        if !matches!(self.state.pending, Pending::X { .. }) {
            return None;
        }
        let a = self.state.announcing.as_ref()?;
        let intervals = if a.needs_casualty_x() {
            self.casualty_x_intervals()
        } else if a.needs_cost_discount_count() {
            self.cost_discount_intervals(a)
        } else if a.blight_x_cost() {
            self.blight_x_intervals(a)
        } else if a.spell_card_count_x() {
            self.card_count_spell_x_intervals(a)
        } else if a.spell_sacrifice_mana_value_x() {
            self.sacrifice_value_x_intervals(a)
        } else if a.declares_target_value_x() {
            self.target_value_x_intervals(a)
        } else if a.item.kind == StackKind::Spell && a.item.source?.card.life_x_cost() {
            self.life_x_intervals(a)
        } else if a.item.kind == StackKind::Spell {
            return Some(self.scalar_x_intervals(a.item.controller, a.item.source?.id));
        } else {
            self.activation_x_intervals(a)
        };
        Some(XChoiceView {
            alternating: Vec::new(),
            card: a.item.source?.object,
            intervals,
        })
    }
    pub(super) fn item_amount(&self, value: AmountValue, item: &SpellView) -> u128 {
        if let AmountValue::Fixed(amount) = value {
            return u128::from(amount);
        }
        let moved_count = || {
            u128::from(
                self.state
                    .active_resolution()
                    .moved_count
                    .or_rollback("quantity requires a saved resolution count"),
            )
        };
        let source_counter = |kind| {
            item.source
                .and_then(|source| self.source_counter_quantity_live(source.object, kind))
                .map(u128::from)
                .unwrap_or_else(|| {
                    item.source_counter_lki
                        .as_ref()
                        .and_then(|facts| facts.iter().find(|fact| fact.kind == kind))
                        .map_or(0, |fact| u128::from(fact.count))
                })
        };
        let x = || {
            u128::from(
                item.paid_additional_cost
                    .as_ref()
                    .and_then(|cost| cost.total_mana_value)
                    .or(item.loyalty_x)
                    .unwrap_or_else(|| u64::from(item.x.unwrap_or(0))),
            )
        };
        linear::amount(value, |value| {
            match value {
            AmountValue::Opponents => {
                self.program_players(PlayerSet::Opponent, item).count() as u128
            }
            AmountValue::KickerCount => u128::from(item.cast.as_ref().map_or_else(
                || item.entry_kicker_count.map_or(0, std::num::NonZeroU8::get),
                CastInfo::kicker_count,
            )),
            AmountValue::PaidAdditionalCostSelectionCount => item
                .paid_additional_cost
                .as_ref()
                .map_or(0, |paid| u128::from(paid.selected)),
            AmountValue::PaidAdditionalCostCount => item
                .paid_additional_cost
                .as_ref()
                .map_or(0, |paid| u128::from(paid.count)),
            AmountValue::PaidCreatureSacrificeCount => item
                .paid_additional_cost
                .as_ref()
                .and_then(|paid| paid.sacrificed_creatures)
                .map_or(0, |count| u128::from(count.get())),
            AmountValue::DiscardEventAmount => item
                .discard_event
                .map_or(0, |event| u128::from(event.amount)),
            AmountValue::EventObjectCount => item.event_object.as_ref().map_or(0, |event| {
                1 + event.semantic_objects.as_deref().map_or(0, Vec::len) as u128
            }),
            AmountValue::ReflexiveSubjectCount => item
                .reflexive_subject
                .as_ref()
                .map_or(0, |row| 1 + row.additional_objects.len() as u128),
            AmountValue::LinkedExileCardsOfKinds(kinds) => self
                .linked_exile_for_item(item)
                .into_iter()
                .filter(|&object| {
                    self.state.objects[object.card as usize].is_card()
                        && !self.exiled_face_down(object)
                        && self.current_kinds(object.card) & kinds != 0
                })
                .count() as u128,
            AmountValue::MovedCount => moved_count(),
            AmountValue::RevealedCreaturePower | AmountValue::RevealedCreatureToughness => self
                .state
                .resolving
                .as_ref()
                .and_then(|resolution| resolution.facts.as_ref())
                .and_then(|facts| facts.revealed_creature_stats)
                .map_or(0, |stats| {
                    let value = if value == AmountValue::RevealedCreaturePower {
                        stats.power
                    } else {
                        stats.toughness
                    };
                    value.max(0) as u128
                }),
            AmountValue::PaidPlayerCounters => self
                .state
                .resolving
                .as_ref()
                .map_or(0, |resolution| u128::from(resolution.paid_player_counters)),
            AmountValue::RememberedControllerCount => self
                .state
                .resolving
                .as_ref()
                .and_then(|resolution| resolution.facts.as_ref())
                .map_or(0, |facts| {
                    u128::from(facts.remembered_controller_counts[item.controller.index()])
                }),
            AmountValue::MovedCountShortfall(target) => {
                u128::from(target).saturating_sub(moved_count())
            }
            AmountValue::RememberedExileManaValue => self
                .exact_remembered_exile()
                .map_or(0, |object| u128::from(self.object_mana_value(object.card))),
            AmountValue::CapturedEntryResultCount => u128::from(
                self.state
                    .resolving
                    .as_ref()
                    .and_then(|resolution| resolution.search_result.as_ref())
                    .is_some_and(|frame| {
                        frame.entered.is_some()
                            || frame
                                .blink_companions
                                .iter()
                                .any(|(_, entry)| entry.is_some())
                    }),
            ),
            AmountValue::TargetPlayerLibraryToGraveyardThisTurn => item
                .targets
                .iter()
                .find_map(|bound| {
                    if let Target::Player(player) = bound.target {
                        Some(u128::from(
                            self.state.players[player.index()].cards_library_to_graveyard_this_turn,
                        ))
                    } else {
                        None
                    }
                })
                .unwrap_or(0),
            AmountValue::EnchantedPlayerGraveyardArrivalsThisTurn => self
                .program_players(PlayerSet::EnchantedPlayer, item)
                .next()
                .map_or(0, |player| {
                    u128::from(self.state.players[player.index()].cards_entered_graveyard_this_turn)
                }),
            AmountValue::TargetPlayerHandSize => item
                .targets
                .iter()
                .find_map(|bound| {
                    if let Target::Player(player) = bound.target {
                        Some(self.hand_count(player) as u128)
                    } else {
                        None
                    }
                })
                .unwrap_or(0),
            AmountValue::TargetPlayerStat { group, value } => item
                .targets
                .iter()
                .filter(|bound| bound.group == group)
                .find_map(|bound| match bound.target {
                    Target::Player(player) => Some(player),
                    _ => None,
                })
                .zip(item.source)
                .map_or(0, |(player, source)| {
                    self.stat_value(value, source.object, player).max(0) as u128
                }),
            AmountValue::TargetPlayerCounterDeficit { kind, total } => {
                item.targets
                    .iter()
                    .find_map(|bound| match bound.target {
                        Target::Player(player) => Some(u128::from(total.saturating_sub(
                            self.state.players[player.index()].player_counter(kind),
                        ))),
                        _ => None,
                    })
                    .unwrap_or(0)
            }
            AmountValue::TargetPermanentStat { group, value } => item
                .targets
                .iter()
                .filter(|bound| bound.group == group)
                .filter_map(|bound| bound.object)
                .find(|object| {
                    self.on_battlefield(object.card) && self.object_ref(object.card) == *object
                })
                .map_or(0, |object| {
                    let controller = self.state.objects[object.card as usize].controller;
                    self.stat_value(value, object, controller).max(0) as u128
                }),
            AmountValue::CountExceptSubject { filter, subject } => self
                .single_permanent_subject(item, subject)
                .map_or(0, |id| {
                    self.stat_value(
                        StatValue::Count(crate::cards::CountFilter {
                            other: true,
                            ..filter
                        }),
                        self.object_ref(id),
                        item.controller,
                    ) as u128
                }),
            AmountValue::TargetPermanentManaValue(group)
            | AmountValue::TargetCardManaValue(group) => item
                .targets
                .iter()
                .find_map(|&bound| {
                    let Target::Card(id) = bound.target else {
                        return None;
                    };
                    (bound.group == group
                        && (!matches!(value, AmountValue::TargetPermanentManaValue(_))
                            || self.on_battlefield(id))
                        && self.same_target_object(bound))
                    .then(|| u128::from(self.object_mana_value(id)))
                })
                .unwrap_or(0),
            AmountValue::TargetSpellManaValue(group) => item
                .targets
                .iter()
                .find(|bound| {
                    bound.group == group
                        && matches!(bound.target, Target::Spell(_) | Target::Stack(_))
                })
                .and_then(|bound| self.bound_stack_item(bound))
                .filter(|target| target.kind == StackKind::Spell)
                .map_or(0, |target| u128::from(target.mana_value())),
            AmountValue::TargetCardsTotalManaValue(group) => item
                .targets
                .iter()
                .filter_map(|&bound| {
                    let Target::Card(id) = bound.target else {
                        return None;
                    };
                    (bound.group == group && self.same_target_object(bound))
                        .then(|| u128::from(self.object_mana_value(id)))
                })
                .try_fold(0u128, u128::checked_add)
                .capacity("target mana values exhausted"),
            AmountValue::TargetDamagedThisTurn(group) => {
                u128::from(item.targets.iter().any(|&bound| {
                    bound.group == group
                        && self.same_target_object(bound)
                        && matches!(
                            bound.target,
                            Target::Card(id) if self.state.objects[id as usize].turn_history.damaged()
                        )
                }))
            }
            AmountValue::TargetNoncombatDamagedThisTurn(group) => {
                u128::from(item.targets.iter().any(|&bound| {
                    bound.group == group
                        && self.same_target_object(bound)
                        && bound.object.is_some_and(|object| {
                            self.on_battlefield(object.card)
                                && self.took_noncombat_damage_this_turn(object)
                        })
                }))
            }
            AmountValue::DelayedExiledCardCount => self.count_delayed_exiled_cards(item) as u128,
            AmountValue::ControllerLandSurplusOverTarget => self
                .program_players(crate::cards::PlayerSet::Targeted, item)
                .next()
                .map_or(0, |target| {
                    let counts = stat_values::land_counts_in_world(self);
                    counts[item.controller.index()].saturating_sub(counts[target.index()]) as u128
                }),
            AmountValue::TargetPlayerGreatestCreaturePower => {
                let target = item.targets.iter().find_map(|bound| match bound.target {
                    Target::Player(player) => Some(player),
                    _ => None,
                });
                target.map_or(0, |player| {
                    let query = self.characteristic_query();
                    self.state
                        .objects
                        .iter()
                        .enumerate()
                        .filter(|(id, object)| {
                            object.zone == Zone::Battlefield
                                && object.controller == player
                                && ability_world::CharacteristicWorld::kinds(&query, *id as CardId)
                                    & 1
                                    != 0
                        })
                        .map(|(id, _)| query.stats(id as CardId).power)
                        .fold(0, i128::max) as u128
                })
            }
            AmountValue::TargetPlayerCreatureCount | AmountValue::TargetPlayersCreatureCount => {
                let mut chosen = 0u8;
                for player in item.targets.iter().filter_map(|bound| match bound.target {
                    Target::Player(player) => Some(player),
                    _ => None,
                }) {
                    chosen |= 1 << player.index();
                    if value == AmountValue::TargetPlayerCreatureCount {
                        break;
                    }
                }
                self.state
                    .objects
                    .iter()
                    .enumerate()
                    .filter(|(id, object)| {
                        object.zone == Zone::Battlefield
                            && chosen & (1 << object.controller.index()) != 0
                            && self.is_creature(*id as CardId)
                    })
                    .count() as u128
            }
            AmountValue::UntapStepCount => item.event_object.as_ref().map_or(0, |event| {
                if let EventObjectFacts::UntapStepCount(amount) = event.facts {
                    u128::from(amount)
                } else {
                    0
                }
            }),
            AmountValue::ManaSpentOfColor(color) => {
                u128::from(self.item_cast_payment(item)[color.index()])
            }
            AmountValue::ManaSpent => u128::from(
                self.item_cast_payment(item)
                    .into_iter()
                    .map(u64::from)
                    .sum::<u64>(),
            ),
            AmountValue::DiscoverEventAmount => {
                item.event_object
                    .as_ref()
                    .map_or(0, |event| match event.facts {
                        EventObjectFacts::DiscoverAmount(amount) => u128::from(amount),
                        _ => 0,
                    })
            }
            AmountValue::DiscoverManaValueShortfall => self.discover_mana_value_shortfall(),
            AmountValue::TreasureManaSpent => u128::from(
                item.cast_event
                    .as_ref()
                    .map(|event| event.treasure_mana_units)
                    .or_else(|| item.cast.map(|cast| cast.treasure_mana_units))
                    .unwrap_or(item.activation_mana_payment.treasure_units),
            ),
            AmountValue::CaveManaSpent => item
                .cast_event
                .as_ref()
                .map_or(0, |event| u128::from(event.cave_mana_spent)),
            AmountValue::SnowManaSpent => u128::from(
                item.cast_event
                    .as_ref()
                    .map_or_else(|| item.snow_mana_spent(), |event| event.snow_mana_spent),
            ),
            AmountValue::ConvokingCreatures => {
                u128::from(item.convokers().map_or(0, |objects| objects.len() as u64))
            }
            AmountValue::CastSpellManaValue => item
                .cast_event
                .as_ref()
                .map_or(0, |e| u128::from(e.mana_value)),
            AmountValue::ControllerCyclingCardsInGraveyard => {
                self.cycling_cards_in_graveyard(item.controller)
            }
            AmountValue::ControllerLibrarySize => self.library_card_count(item.controller) as u128,
            AmountValue::CastOrCopySpellManaValue => match item.event_object.as_deref() {
                Some(EventObjectView {
                    facts: EventObjectFacts::InstantSorcerySpell { mana_value, .. },
                    ..
                }) => u128::from(*mana_value),
                _ => 0,
            },
            AmountValue::OtherSpellsCastThisTurn => {
                let own_cast =
                    !item.is_copy && item.cast.is_some_and(|cast| cast.caster == item.controller);
                u128::from(
                    self.state.players[item.controller.index()]
                        .spells_cast_this_turn
                        .saturating_sub(u64::from(own_cast)),
                )
            }
            AmountValue::NoncreatureSpellsCastByCastingPlayer => {
                item.cast_event.as_ref().map_or(0, |event| {
                    let player = &self.state.players[event.controller.index()];
                    u128::from(
                        player
                            .spells_cast_this_turn
                            .saturating_sub(player.creature_spells_cast_this_turn),
                    )
                })
            }
            AmountValue::ModifiedCreaturesAtCast => item
                .cast
                .map_or(0, |cast| u128::from(cast.modified_creatures_at_cast)),
            AmountValue::CastCardTypeCount => u128::from(
                self.state.players[item.controller.index()]
                    .turn_facts
                    .cast_card_kinds
                    .count_ones(),
            ),
            AmountValue::CastSpellManaSymbols(color) => {
                item.cast_event.as_ref().map_or(0, |event| {
                    u128::from(event.card.mana_symbols_of_color(item.words().color(color)))
                })
            }
            AmountValue::SpellColors => item.cast_event.as_ref().map_or(0, |event| {
                let colors = self.live_cast_spell(item).map_or(event.colors, |object| {
                    ability_world::CharacteristicWorld::colors(self, object.card)
                });
                u128::from(colors.count_ones())
            }),
            AmountValue::ColorsSpent => (0..5)
                .filter(|&i| self.item_cast_payment(item)[i] > 0)
                .count() as u128,
            AmountValue::SacrificedPower => self
                .state
                .resolving
                .as_ref()
                .or_rollback("active resolution")
                .sacrificed_power
                .as_deref()
                .copied()
                .unwrap_or(0)
                .max(0) as u128,
            AmountValue::SacrificeCostPower => item
                .sacrificed_power
                .as_deref()
                .copied()
                .unwrap_or(0)
                .max(0) as u128,
            AmountValue::ResolutionSacrificedManaValue => u128::from(
                self.state
                    .active_resolution()
                    .sacrificed_mana_value
                    .or_rollback("paid sacrifice cost during this resolution"),
            ),
            AmountValue::ExiledCostManaValue => item
                .event_object
                .as_ref()
                .and_then(|event| event.facts.departure_mana_value())
                .map_or(0, u128::from),
            AmountValue::SacrificeCostManaValueWithBonus(bonus) => item
                .sacrificed_mana_value
                .as_deref()
                .map_or(0, |value| u128::from(*value) + u128::from(bonus)),
            AmountValue::OtherZombieEntriesThisTurn => self.other_zombie_entries_this_turn(item),
            AmountValue::SubtypeEntriesThisTurn(subtype) => self
                .state
                .entered_this_turn
                .iter()
                .flat_map(|entries| entries.iter())
                .filter(|entry| {
                    entry.controller == item.controller && entry.creature_types.contains(subtype)
                })
                .count() as u128,
            AmountValue::EventObjectTotalCounters => {
                item.event_object.as_ref().map_or(0, |event| {
                    if self.on_battlefield(event.object.card)
                        && self.object_ref(event.object.card) == event.object
                    {
                        self.counter_amounts(event.object.card).total()
                    } else if let EventObjectFacts::CounterTotal(total) = event.facts {
                        total
                    } else {
                        0
                    }
                })
            }
            AmountValue::ChosenCostCreaturePower => {
                self.chosen_cost_creature_power(item).max(0) as u128
            }
            AmountValue::TappedCostCreaturePower => {
                let event = item
                    .event_object
                    .as_ref()
                    .or_rollback("tapped cost subject");
                let EventObjectFacts::CreatureComparison(saved) = event.facts else {
                    unreachable!()
                };
                let facts = self.comparison_facts(event.object, saved);
                if !facts.creature {
                    return 0;
                }
                let station_with_toughness = |fragment: &crate::cards::StaticAbilityFragment| {
                    matches!(
                        fragment,
                        crate::cards::StaticAbilityFragment::ControlledStationWithGreaterToughness
                    )
                };
                let contribution = if facts.controller == item.controller
                    && facts.toughness > facts.power
                    && self.state.static_sources.iter().copied().any(|source| {
                        let provider = &self.state.objects[source as usize];
                        self.on_battlefield(source)
                            && provider.controller == item.controller
                            && provider.card.static_fragments().any(station_with_toughness)
                            && self.continuous_fragment_available(source, station_with_toughness)
                    }) {
                    facts.toughness
                } else {
                    facts.power
                };
                contribution.max(0) as u128
            }
            AmountValue::TargetCreaturePower => {
                let r = self.state.active_resolution();
                r.target_facts()
                    .iter()
                    .find(|f| f.group == r.target_group)
                    .map_or(0, |f| f.power.max(0) as u128)
            }
            AmountValue::EnteringCreaturePower => self
                .entering_subject(item)
                .filter(|&id| self.is_creature(id))
                .map_or(0, |id| self.stats(id).power.max(0) as u128),
            AmountValue::EnteringCreatureToughness => {
                let Some(event) = &item.event_object else {
                    return 0;
                };
                let EventObjectFacts::CreatureComparison(saved) = event.facts else {
                    return 0;
                };
                let current = self.comparison_facts(event.object, saved);
                if current.creature {
                    current.toughness.max(0) as u128
                } else {
                    0
                }
            }
            AmountValue::SacrificedToughness => item
                .sacrificed_toughness
                .as_deref()
                .copied()
                .unwrap_or(0)
                .max(0) as u128,
            AmountValue::DiscardedCardManaValue => {
                match item.event_object.as_deref().map(|event| &event.facts) {
                    Some(EventObjectFacts::DiscardedManaValue(amount)) => u128::from(*amount),
                    _ => unreachable!("discard amount requires its frozen event"),
                }
            }
            AmountValue::PlusOneCountersPutOnControlledCreaturesThisTurn => {
                self.plus_one_counters_put_on_controlled_creatures(item.controller)
            }
            AmountValue::CounterPlacementAmount => {
                if let Some(placement) = item.counter_placement.as_deref() {
                    return placement.amount;
                }
                match item.event_object.as_deref().map(|event| &event.facts) {
                    Some(EventObjectFacts::CountersPlaced { amount }) => u128::from(*amount),
                    Some(EventObjectFacts::CounterPlacementGroup { amount }) => *amount,
                    _ => unreachable!("counter-placement amount requires its frozen event"),
                }
            }
            AmountValue::ResolutionRemovedCounters => self
                .state
                .active_resolution()
                .facts
                .as_ref()
                .map_or(0, |facts| facts.removed_counter_amount),
            AmountValue::CounterRemovalAmount => {
                match item.event_object.as_deref().map(|event| &event.facts) {
                    Some(EventObjectFacts::CountersRemoved { amount }) => u128::from(*amount),
                    _ => unreachable!("counter-removal amount requires its frozen event"),
                }
            }
            AmountValue::ManaAbilityOutput => {
                match item.event_object.as_deref().map(|event| &event.facts) {
                    Some(EventObjectFacts::ManaAbilityOutput(amount)) => u128::from(*amount),
                    _ => unreachable!("mana ability output requires its frozen event"),
                }
            }
            AmountValue::DepartureCounterCount(kind) => item
                .event_object
                .as_ref()
                .and_then(|event| event.facts.departure_counters())
                .map_or(0, |counters| u128::from(counters.get(kind))),
            AmountValue::DeathPowerAboveSource => {
                let source = self.signed_source_power(item);
                item.event_object
                    .as_ref()
                    .and_then(|event| event.facts.departure_creature())
                    .filter(|dead| dead.creature && dead.power > source)
                    .map_or(0, |dead| dead.power.abs_diff(source))
            }
            AmountValue::DeathEventControlledAuras => {
                match item.event_object.as_ref().map(|event| &event.facts) {
                    Some(EventObjectFacts::DepartureAuras(counts)) => {
                        u128::from(counts[item.controller.index()])
                    }
                    _ => 0,
                }
            }
            AmountValue::DeathEventPower => item
                .event_object
                .as_ref()
                .and_then(|event| event.facts.departure_creature())
                .filter(|facts| facts.creature)
                .map_or(0, |facts| facts.power.max(0) as u128),
            AmountValue::SacrificeEventManaValue => item
                .event_object
                .as_ref()
                .and_then(|event| event.facts.sacrifice_mana_value())
                .map_or(0, u128::from),
            AmountValue::DeathEventCounterTotal => item
                .event_object
                .as_ref()
                .and_then(|event| event.facts.departure_counters())
                .map_or(0, Counters::total),
            AmountValue::DeathEventToughness => item
                .event_object
                .as_ref()
                .and_then(|event| event.facts.departure_creature())
                .map_or(0, |facts| facts.toughness.max(0) as u128),
            AmountValue::DamageReceivedAmount => {
                item.damage_received
                    .as_ref()
                    .or_rollback("damage-received amount requires its frozen packet")
                    .amount
            }
            AmountValue::DamagedPlayerStat(value) => {
                item.source
                    .zip(item.damage_event)
                    .map_or(0, |(source, event)| {
                        self.stat_value(value, source.object, event.player).max(0) as u128
                    })
            }
            AmountValue::EventPlayerStat(value) => item
                .source
                .zip(item.event_player)
                .map_or(0, |(source, player)| {
                    self.stat_value(value, source.object, player).max(0) as u128
                }),
            AmountValue::DepartureManaValue => u128::from(
                item.event_object
                    .as_ref()
                    .and_then(|event| event.facts.departure_mana_value())
                    .or_rollback("departure amount requires the saved battlefield mana value"),
            ),
            AmountValue::EnteringPower => self
                .resolved_stat_value(item, ResolvedStatValue::EnteringPower)
                .unwrap_or(0)
                .max(0) as u128,
            AmountValue::ExcessDamage => self
                .state
                .resolving
                .as_ref()
                .filter(|r| r.item.id == item.id)
                .and_then(|r| r.facts.as_ref()?.excess.as_deref())
                .map_or(0, combat_allocations::ExcessDamage::amount),
            AmountValue::ExcessDamageEventAmount => {
                match item.event_object.as_deref().map(|event| &event.facts) {
                    Some(EventObjectFacts::ExcessDamage { amount }) => *amount,
                    _ => panic!("excess damage amount requires its recipient event"),
                }
            }
            AmountValue::DamageEventAmount => {
                match item.event_object.as_deref().map(|event| &event.facts) {
                    Some(
                        EventObjectFacts::DamageDealt { amount }
                        | EventObjectFacts::DamageDealtWithController { amount, .. }
                        | EventObjectFacts::CombatDamageCohort { amount, .. },
                    ) => *amount,
                    _ => item
                        .damage_event
                        .map(|event| event.amount)
                        .or_else(|| {
                            item.creature_combat_event
                                .as_ref()
                                .map(|event| event.amount)
                        })
                        .or_rollback("saved damage event"),
                }
            }
            AmountValue::DamageDealtThisWay => {
                self.state
                    .resolving
                    .as_ref()
                    .filter(|r| r.item.id == item.id)
                    .and_then(|r| r.facts.as_ref()?.damage.as_ref())
                    .or_rollback("damage quantity requires a preceding damage receipt")
                    .amount
            }
            AmountValue::CountersRemovedByPrevention => {
                let Some(EventObjectFacts::CountersRemovedByPrevention { amount, .. }) =
                    item.event_object.as_deref().map(|event| &event.facts)
                else {
                    unreachable!("counter-removal prevention trigger needs a receipt")
                };
                *amount
            }
            AmountValue::PreventedDamageAmount => {
                let Some(EventObjectFacts::DamagePrevented { amount }) =
                    item.event_object.as_deref().map(|event| &event.facts)
                else {
                    unreachable!("prevention trigger requires actual prevented damage");
                };
                *amount
            }
            AmountValue::PaidSourceCounterQuantity(kind) => item
                .source_counter_payment
                .filter(|payment| payment.paid && payment.kind == kind)
                .map_or(0, |payment| u128::from(payment.amount)),
            AmountValue::SourceTotalCounters => {
                CounterKind::ALL.into_iter().map(source_counter).sum()
            }
            AmountValue::SourceCounterQuantity(kind) => source_counter(kind),
            AmountValue::SourceToughness => self.source_toughness(item),
            AmountValue::EquippedCreaturesYouControl => {
                self.equipped_creature_count(item.controller)
            }
            AmountValue::DeclaredAttackerCount => item.declared_attacker_count(),
            AmountValue::SourceEquipmentCount => self.source_equipment_quantity(item),
            AmountValue::SourceAuraOrEquipmentCount => self.source_aura_or_equipment_quantity(item),
            AmountValue::PaidDiscardManaValue => self
                .state
                .resolving
                .as_ref()
                .filter(|resolution| resolution.item.id == item.id)
                .and_then(|resolution| resolution.facts.as_deref())
                .and_then(|facts| facts.resolution_discard_mana_value)
                .or_else(|| {
                    item.paid_additional_cost
                        .as_ref()
                        .and_then(|paid| paid.discarded_mana_value)
                })
                .map_or(0, u128::from),
            AmountValue::SourcePower => self.signed_source_power(item).max(0) as u128,
            AmountValue::SourceMutations => {
                let source = item.source.or_rollback("source mutation quantity").object;
                if self.object_ref(source.card) == source {
                    u128::from(self.mutation_count(source))
                } else {
                    u128::from(
                        item.source_quantity_lki
                            .as_ref()
                            .and_then(|view| view.mutations)
                            .unwrap_or(0),
                    )
                }
            }
            AmountValue::LifeEventAmount => item
                .life_event
                .or_rollback("saved life event")
                .amount
                .max(0) as u128,
            AmountValue::ReflexiveTargetLimit => {
                u128::from(item.reflexive_target_limit.unwrap_or(0))
            }
            AmountValue::ResolutionManaPaid => u128::from(
                self.state
                    .resolving
                    .as_ref()
                    .filter(|resolution| resolution.item.id == item.id)
                    .and_then(|resolution| resolution.facts.as_deref())
                    .and_then(|facts| facts.resolution_x)
                    .unwrap_or(0),
            ),
            AmountValue::ChosenX => x(),
            AmountValue::MadnessXOr(default) => {
                if item
                    .cast
                    .is_some_and(|cast| cast.method == CastMethod::Madness)
                {
                    u128::from(item.x.unwrap_or(0))
                } else {
                    u128::from(default)
                }
            }
            AmountValue::ChosenXWithThresholdMultiplier { minimum, factor } => {
                let x = x();
                x * if x >= u128::from(minimum) {
                    u128::from(factor)
                } else {
                    1
                }
            }
            AmountValue::MilledCreatures => self
                .state
                .resolving
                .as_ref()
                .or_rollback("active resolution")
                .milled
                .iter()
                .filter(|reference| {
                    let object = &self.state.objects[reference.card as usize];
                    object.generation == reference.generation
                        && object.zone == Zone::Graveyard
                        && object.card.is_creature()
                })
                .count() as u128,
            AmountValue::MilledGraveyardCardKinds(kinds) => self
                .state
                .active_resolution()
                .milled
                .iter()
                .filter(|reference| {
                    let object = &self.state.objects[reference.card as usize];
                    object.generation == reference.generation
                        && object.zone == Zone::Graveyard
                        && object.is_card()
                        && self.current_kinds(reference.card) & kinds != 0
                })
                .count() as u128,
            AmountValue::MilledCardKinds { any, excluded } => self
                .state
                .resolving
                .as_ref()
                .or_rollback("active resolution")
                .milled
                .iter()
                .copied()
                .filter(|&reference| {
                    if !self.public_milled_object(reference) || self.exiled_face_down(reference) {
                        return false;
                    }
                    let kinds = self.current_kinds(reference.card);
                    (any == 0 || kinds & any != 0) && kinds & excluded == 0
                })
                .count() as u128,
            AmountValue::MilledCardsOfColor(color) => {
                let color = item.words().color(color);
                let query = self.characteristic_query();
                self.state
                    .active_resolution()
                    .milled
                    .iter()
                    .copied()
                    .filter(|&reference| {
                        self.public_milled_object(reference)
                            && ability_world::CharacteristicWorld::colors(&query, reference.card)
                                & (1 << color.index())
                                != 0
                    })
                    .count() as u128
            }
            AmountValue::MilledSubtypeCount(subtype) => self
                .state
                .resolving
                .as_ref()
                .or_rollback("active resolution")
                .milled
                .iter()
                .copied()
                .filter(|&reference| {
                    self.public_milled_object(reference)
                        && !self.exiled_face_down(reference)
                        && self.has_subtype(reference.card, item.words().subtype(subtype))
                })
                .count() as u128,
            AmountValue::Divided { .. }
            | AmountValue::Reduced { .. }
            | AmountValue::Multiple { .. }
            | AmountValue::Sum(_) => {
                unreachable!()
            }
            AmountValue::Stat(value) => item.source.map_or(0, |source| {
                self.stat_with_words(
                    self,
                    value,
                    source.object,
                    item.controller,
                    &|| self.craft_material_power(self, source.object),
                    item.words(),
                )
                .max(0) as u128
            }),
            other => item.source.map_or(0, |source| {
                self.amount_value(other, source.object, item.controller)
            }),
        }
        })
    }
}
