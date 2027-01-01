//! Permissions to spend mana as another type never change the cost symbols
//! themselves. Keep a nongeneric restriction after those permissions apply.
use super::*;
use mana_lots::{Lot, Purpose};
use targeting::SpellAlternative;

const SNOW: u8 = 1 << 6;
const GENERIC: u8 = 1 << 7;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct NongenericPaymentConstraint {
    /// Fixed symbols before mana-type substitution.
    pub symbols: Mana,
    /// The eligible pool's subset that cannot be spent on generic mana.
    pub restricted: Mana,
    /// Intersection of that subset with mana from snow sources.
    pub restricted_snow: Mana,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Cost {
    symbols: Mana,
    generic: u64,
    snow: u32,
    any: u8,
    snow_as_any: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Cost {
    pub(super) fn contains_colorless(self) -> bool {
        self.symbols[5] != 0
    }

    pub(super) fn adjusted(
        symbols: Mana,
        adjusted: cast_origins::PaymentRequirements,
        snow: u32,
        snow_as_any: bool,
    ) -> Self {
        let converted = symbols
            .into_iter()
            .zip(adjusted.required)
            .map(|(fixed, due)| u64::from(fixed - due))
            .sum::<u64>();
        let any = if converted == 0 {
            0
        } else if symbols[5] != adjusted.required[5] {
            63
        } else {
            31
        };
        Self {
            symbols,
            generic: adjusted.generic - converted - u64::from(snow),
            snow,
            any,
            snow_as_any,
        }
    }
    fn total(self) -> u64 {
        self.symbols.into_iter().map(u64::from).sum::<u64>() + self.generic + u64::from(self.snow)
    }
    fn demand(self, mask: u8) -> u128 {
        let mut due = 0;
        for (i, amount) in self.symbols.into_iter().enumerate() {
            if mask & (1 << i) != 0 {
                due += u128::from(amount);
            }
        }
        if mask & GENERIC != 0 {
            due += u128::from(self.generic);
        }
        if mask & SNOW != 0 {
            due += u128::from(self.snow);
        }
        due
    }
    fn mask(self) -> u8 {
        let mut mask = 0;
        for (i, amount) in self.symbols.into_iter().enumerate() {
            if amount != 0 {
                mask |= 1 << i;
            }
        }
        if self.generic != 0 {
            mask |= GENERIC;
        }
        if self.snow != 0 {
            mask |= SNOW;
        }
        mask
    }
}

/// Quantities in the speculative funding graph can exceed concrete pool storage.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Supply {
    total: [u128; 6],
    locked: [u128; 6],
    snow: [u128; 6],
    locked_snow: [u128; 6],
}

pub(super) fn checks_colorless_cost(lots: &[Lot]) -> bool {
    legality_work::charge(lots.len());
    lots.iter().any(|lot| {
        lot.quality.restriction
            == ManaRestrictionView::ColorlessSpellOrPermanentActivationOrColorlessCost
    })
}

pub(super) fn restricted(lots: &[Lot]) -> bool {
    legality_work::charge(lots.len());
    lots.iter()
        .any(|lot| lot.quality.restriction == ManaRestrictionView::Nongeneric)
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Supply {
    fn with_total(total: [u128; 6]) -> Self {
        Self {
            total,
            locked: [0; 6],
            snow: [0; 6],
            locked_snow: [0; 6],
        }
    }
    fn add(&mut self, lot: &Lot, amounts: [u128; 6]) {
        let locked = lot.quality.restriction == ManaRestrictionView::Nongeneric;
        for (i, amount) in amounts.into_iter().enumerate() {
            if locked {
                self.locked[i] += amount;
            }
            if lot.quality.snow_source {
                self.snow[i] += amount;
                if locked {
                    self.locked_snow[i] += amount;
                }
            }
        }
    }
    /// The caller supplies the pool after purpose restrictions.
    pub(super) fn eligible(total: [u128; 6], lots: &[Lot], purpose: Purpose) -> Option<Self> {
        if !restricted(lots) {
            return None;
        }
        let supply = Self::for_purpose(total, lots, purpose);
        (supply.locked != [0; 6]).then_some(supply)
    }
    pub(super) fn for_purpose(total: [u128; 6], lots: &[Lot], purpose: Purpose) -> Self {
        let mut supply = Self::with_total(total);
        for lot in legality_work::rows(lots)
            .iter()
            .filter(|lot| lot.quality.eligible(purpose))
        {
            supply.add(lot, lot.amounts);
        }
        supply
    }
    #[cfg(feature = "test-support")]
    pub(super) fn nongeneric(&self) -> [u128; 6] {
        self.locked
    }
    // No other type can absorb these excess units. Capping each color
    // separately keeps the usual interval domain exact in the common case.
    fn separable(&self, cost: Cost) -> bool {
        cost.any == 0 && ((cost.snow == 0 && !cost.snow_as_any) || self.locked_snow == [0; 6])
    }
    fn capped(&self, cost: Cost) -> [u128; 6] {
        std::array::from_fn(|i| {
            self.total[i] - self.locked[i].saturating_sub(u128::from(cost.symbols[i]))
        })
    }
    pub(super) fn constrain(&self, domain: &mut ManaPaymentDomain, symbols: Mana) {
        let cost = domain_cost(*domain, symbols);
        if self.separable(cost) {
            domain.available = self
                .capped(cost)
                .map(|n| u32::try_from(n).capacity("concrete pool"));
        } else {
            domain.nongeneric = Some(NongenericPaymentConstraint {
                symbols,
                restricted: self
                    .locked
                    .map(|n| u32::try_from(n).capacity("concrete pool")),
                restricted_snow: self
                    .locked_snow
                    .map(|n| u32::try_from(n).capacity("concrete pool")),
            });
        }
    }
    // Number of actual units of type i that can satisfy at least one symbol
    // in mask. Each unit is counted exactly once even if it has several uses.
    fn compatible(&self, i: usize, mask: u8, cost: Cost) -> u128 {
        if mask & (cost.any | 1 << i) != 0 {
            return self.total[i];
        }
        let snow = mask & SNOW != 0 || cost.snow_as_any && mask & 31 != 0;
        match (mask & GENERIC != 0, snow) {
            (true, true) => self.total[i] - self.locked[i] + self.locked_snow[i],
            (true, false) => self.total[i] - self.locked[i],
            (false, true) => self.snow[i],
            (false, false) => 0,
        }
    }

    /// Hall's condition with lower and upper bounds on the amount spent of
    /// each type. For every subset of symbols, enough eligible units must
    /// reach that subset, and forced debits which cannot reach it must fit
    /// in its complement. At most 256 cuts, independent of mana quantities.
    /// When selecting one component, the same cuts yield its exact interval.
    fn interval(
        &self,
        cost: Cost,
        lower: [u128; 6],
        upper: [u128; 6],
        select: Option<usize>,
        contributors: Option<&[u64; 32]>,
    ) -> Option<(u128, u128)> {
        let mut minimum = 0;
        let mut maximum = select.map_or(0, |i| upper[i]);
        let total = u128::from(cost.total());
        let active = cost.mask();
        let mut mask = active;
        loop {
            let demand = cost.demand(mask);
            let mut reachable = 0u128;
            let mut displaced = 0u128;
            for i in 0..6 {
                if Some(i) == select {
                    continue;
                }
                let available = self.compatible(i, mask, cost);
                reachable = reachable.saturating_add(upper[i].min(available));
                displaced = displaced.saturating_add(lower[i].saturating_sub(available));
            }
            if let Some(contributors) = contributors {
                for (colors, count) in contributors.iter().enumerate() {
                    if mask & (colors as u8 | GENERIC) != 0 {
                        reachable = reachable.saturating_add(u128::from(*count));
                    }
                }
            }
            let capacity = select.map_or(0, |i| self.compatible(i, mask, cost));
            let missing = demand.saturating_sub(reachable);
            if missing > capacity {
                return None;
            }
            minimum = minimum.max(missing);
            maximum =
                maximum.min(capacity.saturating_add((total - demand).checked_sub(displaced)?));
            if minimum > maximum {
                return None;
            }
            if mask == 0 {
                break;
            }
            mask = (mask - 1) & active;
        }
        Some((minimum, maximum))
    }
    pub(super) fn payable(&self, cost: Cost, contributors: Option<&[u64; 32]>) -> bool {
        self.interval(cost, [0; 6], self.total, None, contributors)
            .is_some()
    }
    pub(super) fn accepts(&self, cost: Cost, payment: [u64; 6]) -> bool {
        if payment.into_iter().map(u128::from).sum::<u128>() != u128::from(cost.total()) {
            return false;
        }
        let paid = payment.map(u128::from);
        self.interval(cost, paid, paid, None, None).is_some()
    }
}

fn domain_cost(domain: ManaPaymentDomain, symbols: Mana) -> Cost {
    Cost::adjusted(
        symbols,
        cast_origins::PaymentRequirements {
            required: domain.required,
            generic: domain.generic_total(),
        },
        domain.snow.map_or(0, |s| s.required),
        domain.snow_as_any_color.is_some(),
    )
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl NongenericPaymentConstraint {
    fn supply(self, domain: ManaPaymentDomain) -> Supply {
        let snow = domain
            .snow_as_any_color
            .or_else(|| domain.snow.map(|s| s.available))
            .unwrap_or_default();
        Supply {
            total: domain.available.map(u128::from),
            locked: self.restricted.map(u128::from),
            snow: snow.map(u128::from),
            locked_snow: self.restricted_snow.map(u128::from),
        }
    }
    pub(super) fn contains(self, domain: ManaPaymentDomain, payment: Mana) -> bool {
        self.supply(domain)
            .accepts(domain_cost(domain, self.symbols), payment.map(u64::from))
    }
    pub(super) fn representatives(self, domain: ManaPaymentDomain, mut emit: impl FnMut(Mana)) {
        let supply = self.supply(domain);
        let cost = domain_cost(domain, self.symbols);
        let mut remaining = 64;
        supply.visit_allocations(cost, |paid| {
            emit(paid);
            remaining -= 1;
            remaining == 0
        });
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Supply {
    /// Every prefix extends to a real allocation. Special payment menus
    /// can stream the whole domain, ordinary menus request a bounded prefix.
    pub(super) fn visit_allocations(&self, cost: Cost, mut emit: impl FnMut(Mana) -> bool) -> bool {
        let mut paid = [0u32; 6];
        let mut last = [0u32; 6];
        let mut start = 0;
        // The interval oracle guarantees a completion for each prefix.
        // Advance the last component with slack and refill its suffix.
        loop {
            paid[start..].fill(0);
            for i in start..6 {
                let lower = paid.map(u128::from);
                let mut upper = self.total;
                upper[..i].copy_from_slice(&lower[..i]);
                let Some((lo, hi)) = self.interval(cost, lower, upper, Some(i), None) else {
                    return false;
                };
                paid[i] = u32::try_from(lo).capacity("concrete pool");
                last[i] = u32::try_from(hi).capacity("concrete pool");
            }
            if emit(paid) {
                return true;
            }
            let Some(i) = (0..6).rev().find(|&i| paid[i] < last[i]) else {
                return false;
            };
            paid[i] += 1;
            start = i + 1;
        }
    }
}

/// A fixed payment splits into six color totals. At each lot the player
/// chooses one debit. Maintain the amount already forced and the capacity
/// that is still free, instead of enumerating allocations of other lots.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Allocation {
    paid: Supply,
    free: Supply,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Allocation {
    pub(super) fn new<'a>(
        ordinary: [u128; 6],
        lots: impl Iterator<Item = &'a Lot>,
        purpose: Purpose,
    ) -> Self {
        let mut free = Supply::with_total(ordinary);
        for lot in lots.filter(|lot| lot.quality.eligible(purpose)) {
            for (held, amount) in free.total.iter_mut().zip(lot.amounts) {
                *held += amount;
            }
            free.add(lot, lot.amounts);
        }
        Self {
            paid: Supply::with_total([0; 6]),
            free,
        }
    }

    pub(super) fn commit(&mut self, lot: &Lot, color: usize, amount: u128) {
        let held = lot.amounts[color];
        self.free.total[color] -= held;
        self.paid.total[color] += amount;
        let locked = lot.quality.restriction == ManaRestrictionView::Nongeneric;
        if locked {
            self.free.locked[color] -= held;
            self.paid.locked[color] += amount;
        }
        if lot.quality.snow_source {
            self.free.snow[color] -= held;
            self.paid.snow[color] += amount;
            if locked {
                self.free.locked_snow[color] -= held;
                self.paid.locked_snow[color] += amount;
            }
        }
    }

    /// Each of the 256 fixed symbol masks imposes one interval. The flexible
    /// remainder of a color can credit at most its compatible free supply.
    /// If this lot is compatible, its debit must cover any shortfall after
    /// later lots. Otherwise, the debit must leave that many units open.
    pub(super) fn bounds(
        &self,
        lot: &Lot,
        color: usize,
        left: [u128; 6],
        cost: Option<Cost>,
    ) -> Option<(u128, u128)> {
        let held = lot.amounts[color];
        let mut lo = left[color].saturating_sub(self.free.total[color] - held);
        let mut hi = left[color].min(held);
        if let Some(cost) = cost {
            let mut current = Supply::with_total(lot.amounts);
            current.add(lot, lot.amounts);
            let active = cost.mask();
            let mut mask = active;
            while mask != 0 {
                let mut credit = 0;
                for (i, remaining) in left.into_iter().enumerate() {
                    credit += self.paid.compatible(i, mask, cost);
                    if i != color {
                        credit += remaining.min(self.free.compatible(i, mask, cost));
                    }
                }
                let due = cost.demand(mask).saturating_sub(credit);
                let capacity = self.free.compatible(color, mask, cost);
                if due > capacity || due > left[color] {
                    return None;
                }
                if current.compatible(color, mask, cost) == 0 {
                    hi = hi.min(left[color] - due);
                } else {
                    lo = lo.max(due.saturating_sub(capacity - held));
                }
                if lo > hi {
                    return None;
                }
                mask = (mask - 1) & active;
            }
        }
        (lo <= hi).then_some((lo, hi))
    }
}

/// Only spells with a distinct casting choice need this check. A shortcut
/// may cover several hybrid assignments, but they must agree on the choice.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) struct DirectCastRoutes {
    costs: legality_work::Rows<(Cost, SpellAlternative)>,
    supply: Supply,
    colorless: Option<Box<Supply>>,
}

impl DirectCastRoutes {
    pub(super) fn choice(&self, payment: Mana) -> Option<SpellAlternative> {
        let mut found = None;
        for &(cost, alternative) in self.costs.iter() {
            let supply = if cost.contains_colorless() {
                self.colorless.as_deref().unwrap_or(&self.supply)
            } else {
                &self.supply
            };
            if supply.accepts(cost, payment.map(u64::from)) {
                if found.is_some_and(|prior| prior != alternative) {
                    return None;
                }
                found = Some(alternative);
            }
        }
        found
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    fn direct_spell_costs<'a>(
        &'a self,
        actor: Player,
        card: CardId,
        targets: &'a [BoundTarget],
        reduction: spell_costs::SpellCostReduction,
    ) -> impl Iterator<Item = (ManaCost, SpellAlternative)> + 'a {
        let definition = self.effective_spell_card(card);
        let first_evoke = targeting::evoke_start(definition);
        definition
            .cost_options()
            .enumerate()
            .filter_map(move |(index, base)| {
                let alternative = SpellAlternative::for_base(index, first_evoke);
                let total = if definition.has_target_cost_modifier() {
                    self.target_spell_cost(actor, card, base, targets)?
                } else {
                    reduction.apply_to_printed(base)
                };
                Some((total, alternative))
            })
    }

    pub(super) fn direct_cast_routes(
        &self,
        actor: Player,
        card: CardId,
        targets: &[BoundTarget],
        purpose: Purpose,
        reduction: spell_costs::SpellCostReduction,
    ) -> Option<Box<DirectCastRoutes>> {
        if self.state.objects[card as usize]
            .card
            .evoke_costs()
            .is_empty()
        {
            return None;
        }
        // Cache the fixed set of prices and eligible pools once per menu,
        // independent of the number of ways to distribute generic mana.
        let purpose = purpose.with_live_characteristics(self, actor);
        let costs: legality_work::Rows<_> = self
            .direct_spell_costs(actor, card, targets, reduction)
            .map(|(total, alternative)| {
                (
                    self.payment_symbol_cost(actor, purpose, total, 0),
                    alternative,
                )
            })
            .collect();
        let colorless = costs
            .iter()
            .any(|(cost, _)| cost.contains_colorless())
            .then(|| Box::new(self.symbol_supply(actor, purpose.with_colorless_cost(true))));
        Some(Box::new(DirectCastRoutes {
            costs,
            supply: self.symbol_supply(actor, purpose.with_colorless_cost(false)),
            colorless,
        }))
    }

    fn payment_symbol_cost(
        &self,
        actor: Player,
        purpose: Purpose,
        total: ManaCost,
        snow: u32,
    ) -> Cost {
        let adjusted =
            cast_origins::payment_requirements(self, actor, purpose, total.colored, total.generic);
        Cost::adjusted(
            total.colored,
            adjusted,
            snow,
            adjusted.required[..5] != [0; 5]
                && cast_origins::spends_snow_as_any_color(self, actor, purpose),
        )
    }

    /// Direct shortcuts do not encode their chosen hybrid assignment. Check
    /// each legal equivalent and retain the union of matching allocations.
    fn payment_symbol_costs(
        &self,
        actor: Player,
        action: &Action,
        purpose: Purpose,
        mut emit: impl FnMut(Cost) -> bool,
    ) -> bool {
        let mut offer = |total: ManaCost, snow: u32| {
            emit(self.payment_symbol_cost(actor, purpose, total, snow))
        };
        match *action {
            Action::Cast { card, .. } | Action::BeginCast { card, .. } => {
                let definition = self.effective_spell_card(card);
                let bound = match action {
                    Action::Cast {
                        target: Some(target),
                        ..
                    } => Some(self.bind_target(*target)),
                    _ => None,
                };
                let reduction = self.direct_spell_reduction(
                    actor,
                    card,
                    definition.cost_options().any(|cost| cost.generic != 0),
                );
                self.direct_spell_costs(actor, card, bound.as_slice(), reduction)
                    .any(|(cost, _)| offer(cost, 0))
            }
            Action::Activate {
                card,
                ability,
                target: Some(target),
                ref counter_payment,
                ..
            } => {
                let packet = self.activation_packet(actor, card, ability);
                let mut proposal =
                    self.payment_announcement(packet, counter_payment.clone(), None, None);
                let count = proposal.cost_options().count();
                (0..count).any(|i| {
                    proposal.select_cost(i);
                    self.activation_target_totals(&proposal, target)
                        .into_iter()
                        .flatten()
                        .any(|total| offer(total, 0))
                })
            }
            Action::Activate { card, ability, .. }
            | Action::BeginActivate { card, ability, .. }
            | Action::ActivateMana { card, ability, .. } => {
                let definition = self.state.objects[card as usize].card;
                self.activation_mana_costs(actor, card, definition, ability, 0)
                    .any(|cost| offer(cost, definition.activation_snow_cost(ability)))
            }
            Action::ActivateBorrowedMana {
                card,
                exiled,
                ability,
                ..
            }
            | Action::ActivateGraveyardBorrowedMana {
                card,
                graveyard: exiled,
                ability,
                ..
            } => {
                let source = self.borrowed_descriptor(card, exiled, ability);
                self.activation_mana_costs(actor, card, source.definition, source.ability, 0)
                    .any(|cost| offer(cost, source.definition.activation_snow_cost(source.ability)))
            }
            Action::ActivateInheritedMana { source, slot, .. } => {
                inherited_activations::descriptor(self, source, slot).is_some_and(|descriptor| {
                    self.activation_mana_costs(
                        actor,
                        source.card,
                        descriptor.definition,
                        descriptor.ability,
                        0,
                    )
                    .any(|cost| {
                        offer(
                            cost,
                            descriptor
                                .definition
                                .activation_snow_cost(descriptor.ability),
                        )
                    })
                })
            }
            Action::PayResolutionMana { .. } => self
                .state
                .resolving
                .as_ref()
                .and_then(|r| r.mana_payment.as_ref())
                .is_some_and(|request| {
                    std::iter::once(request.remaining_mana())
                        .chain(request.alternatives.iter().copied())
                        .any(|cost| offer(cost, 0))
                }),
            Action::PayCosts { .. } => self.state.announcing.as_ref().is_some_and(|a| {
                let goal = self.funding_goal(a);
                let total = a.convoke.as_ref().map_or(
                    ManaCost {
                        colored: goal.required,
                        generic: goal.generic,
                    },
                    |frame| frame.remaining,
                );
                offer(total, goal.snow_cost())
            }),
            _ => self
                .guided_mana_goal(&self.state.pending)
                .is_some_and(|goal| {
                    offer(
                        ManaCost {
                            colored: goal.required,
                            generic: goal.generic,
                        },
                        0,
                    )
                }),
        }
    }

    pub(super) fn symbol_supply(&self, actor: Player, purpose: Purpose) -> Supply {
        let lots = self.mana_lots(actor);
        let available = mana_lots::available(
            self.state.players[actor.index()].mana.map(u128::from),
            lots,
            purpose,
        );
        Supply::for_purpose(available, lots, purpose)
    }

    pub(super) fn payment_symbols_allow(
        &self,
        actor: Player,
        action: &Action,
        purpose: Purpose,
        payment: Mana,
        supply: Option<&Supply>,
        colorless_cost: Option<&Supply>,
    ) -> bool {
        let Some(supply) = supply else {
            return true;
        };
        self.payment_symbol_costs(actor, action, purpose, |cost| {
            let eligible = if cost.contains_colorless() {
                colorless_cost.unwrap_or(supply)
            } else {
                supply
            };
            eligible.accepts(cost, payment.map(u64::from))
        })
    }

    /// Preserve exact symbol costs, never a vector per possible allocation.
    /// All equivalent printed alternatives are independent of pool size.
    pub(super) fn prepare_symbol_allocations(&mut self, actor: Player, action: &Action) {
        let Some(state) = self.state.mana_lots.as_ref() else {
            return;
        };
        if state.replay.is_some() || state.pools[actor.index()].is_empty() {
            return;
        }
        let lots = self.mana_lots(actor);
        let snow = matches!(action, Action::PayCosts { .. })
            && self
                .mana_payment_domain()
                .is_some_and(|d| d.snow.is_some() || d.snow_as_any_color.is_some());
        let checks_colorless = checks_colorless_cost(lots);
        if !snow && !checks_colorless && !restricted(lots) {
            return;
        }
        let Ok(Some((payment, purpose))) = self.action_payment(actor, action) else {
            return;
        };
        if payment == [0; 6] {
            return;
        }
        let mut purpose = purpose.with_live_characteristics(self, actor);
        // A spend vector alone cannot tell us whether the selected price
        // contained {C}. Retain that fact across cost mutations and replay.
        let supply = if checks_colorless {
            let with_symbol = purpose.with_colorless_cost(true);
            let tagged = self.symbol_supply(actor, with_symbol);
            if self.payment_symbol_costs(actor, action, purpose, |cost| {
                cost.contains_colorless() && tagged.accepts(cost, payment.map(u64::from))
            }) {
                purpose = with_symbol;
                tagged
            } else {
                purpose = purpose.with_colorless_cost(false);
                self.symbol_supply(actor, purpose)
            }
        } else {
            self.symbol_supply(actor, purpose)
        };
        if !snow && !checks_colorless && supply.locked == [0; 6] {
            return;
        }
        let mut viable = Vec::new();
        self.payment_symbol_costs(actor, action, purpose, |cost| {
            if (!checks_colorless || purpose.has_colorless_cost() == cost.contains_colorless())
                && supply.accepts(cost, payment.map(u64::from))
                && !viable.contains(&cost)
            {
                viable.push(cost);
            }
            false
        });
        assert!(!viable.is_empty(), "validated symbol payment has a cost");
        self.state
            .mana_lots
            .as_mut()
            .or_rollback("mana lots")
            .prepared = Some(viable.into());
    }
}
