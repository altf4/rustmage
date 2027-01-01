//! Price independent mana modes once for a concrete cost. Every mode on a
//! physical source belongs to one slot. No part of this query chooses a
//! payment object or follows an activation to discover more resources.
use super::*;

pub const PRICES: usize = 8;
pub const UNAVAILABLE: u32 = u32::MAX;
const SNOW: usize = 6;
const GENERIC: usize = 7;
pub type Price = [u32; PRICES];

pub struct Slot {
    pub amount: u64,
    pub price: Price,
    pub mode: [Option<usize>; PRICES],
}
impl Slot {
    fn new(amount: u64) -> Self {
        Self {
            amount,
            price: [UNAVAILABLE; PRICES],
            mode: [None; PRICES],
        }
    }
    fn offer(&mut self, symbol: usize, life: u32, mode: Option<usize>) {
        if life < self.price[symbol] {
            self.price[symbol] = life;
            self.mode[symbol] = mode;
        }
    }
    fn add(
        &mut self,
        color: usize,
        snow: bool,
        locked: bool,
        life: u32,
        mode: Option<usize>,
        snow_as_any: bool,
    ) {
        self.offer(color, life, mode);
        if snow {
            self.offer(SNOW, life, mode);
            if snow_as_any {
                for i in 0..5 {
                    self.offer(i, life, mode);
                }
            }
        }
        if !locked {
            self.offer(GENERIC, life, mode);
        }
    }
}

#[derive(Clone)]
pub struct Output {
    source: usize,
    pub life: u32,
    sacrifice: bool,
    // A color that requires the paid source itself to reach the actor's graveyard.
    arrival_color: u8,
    tap: bool,
    mana: Mana,
    bonus: mana_tap_bonus::TapBonusOutput,
    quality: Option<mana_lots::Quality>,
}

impl Output {
    pub fn production(&self) -> [u64; 6] {
        std::array::from_fn(|i| u64::from(self.mana[i]) + u64::from(self.bonus.total[i]))
    }
}

pub type ChooseBundle = fn(&[Output], [u64; 6], u64, Option<&[u128; 64]>) -> Option<usize>;

pub struct Inventory {
    pub need: [u64; PRICES],
    pub slots: Vec<Slot>,
    pub contributions: bool,
    snow_as_any: bool,
    outputs: Vec<Output>,
}

#[cfg(feature = "test-support")]
thread_local! {
    /// Rows read by all ordinary payment allocations on this thread.
    pub static TEST_UNIT_STEPS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub static TEST_UNIT_ALLOCATIONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[inline]
pub fn record_allocation() {
    #[cfg(feature = "test-support")]
    TEST_UNIT_ALLOCATIONS.set(TEST_UNIT_ALLOCATIONS.get() + 1);
}

impl Inventory {
    fn pool(&mut self, world: &FundingState<'_>, payment: &Payment) {
        let mut snow = [0u128; 6];
        let mut locked = [0u128; 6];
        let mut both = [0u128; 6];
        for lot in &world.lots {
            let q = lot.quality;
            if !q.eligible(payment.purpose) {
                continue;
            }
            let totals = match (
                q.snow_source,
                q.restriction == mana_lots::ManaRestrictionView::Nongeneric,
            ) {
                (true, true) => &mut both,
                (true, false) => &mut snow,
                (false, true) => &mut locked,
                (false, false) => continue,
            };
            for (total, amount) in totals.iter_mut().zip(lot.amounts) {
                *total += amount;
            }
        }
        for (color, amount) in payment.pool.into_iter().enumerate() {
            let plain = amount - both[color] - locked[color] - snow[color];
            for (n, frozen, restricted) in [
                (both[color], true, true),
                (locked[color], false, true),
                (snow[color], true, false),
                (plain, false, false),
            ] {
                if n != 0 {
                    let mut slot = Slot::new(u64::try_from(n).unwrap_or(u64::MAX));
                    slot.add(color, frozen, restricted, 0, None, self.snow_as_any);
                    self.slots.push(slot);
                }
            }
        }
    }

    fn finish_source(
        &mut self,
        range: std::ops::Range<usize>,
        purpose: mana_lots::Purpose,
        outstanding: &mut [u64; 6],
        flexible: Option<&[u128; 64]>,
        preserve_sources: bool,
    ) {
        let start = range.start;
        let modes = &self.outputs[range];
        let mut choice = Slot::new(1);
        // Multiple mana from a single choice cannot be split between
        // mutually exclusive modes. Commit to one concrete bundle if one
        // is needed, using the still outstanding symbols as a tie breaker.
        let bundled = modes.iter().any(|m| {
            m.mana
                .into_iter()
                .chain(m.bonus.total)
                .map(u64::from)
                .sum::<u64>()
                > 1
        });
        if bundled {
            let mut mode =
                (linked_planner().choose_bundle)(modes, *outstanding, self.need[GENERIC], flexible)
                    .or_rollback("finish source");
            let chosen = &modes[mode];
            if preserve_sources
                && chosen.sacrifice
                && let Some(other) = modes.iter().position(|m| {
                    !m.sacrifice
                        && m.life == chosen.life
                        && m.mana == chosen.mana
                        && m.quality == chosen.quality
                        && m.bonus.total == chosen.bonus.total
                        && m.bonus.lots == chosen.bonus.lots
                })
            {
                mode = other;
            }
            let output = &modes[mode];
            // Record triggered mana separately so it keeps its own snow
            // status and spending restriction.
            let mut plain = output.bonus.total;
            for (_, lot) in &output.bonus.lots {
                for (total, n) in plain.iter_mut().zip(lot) {
                    *total -= *n;
                }
            }
            let packets = [(output.quality, output.mana), (None, plain)]
                .into_iter()
                .chain(output.bonus.lots.iter().map(|&(q, mana)| (Some(q), mana)));
            for (quality, mana) in packets {
                if quality.is_some_and(|q| !q.eligible(purpose)) {
                    continue;
                }
                let snow = quality.is_some_and(|q| q.snow_source);
                let locked = quality
                    .is_some_and(|q| q.restriction == mana_lots::ManaRestrictionView::Nongeneric);
                for (color, amount) in mana.into_iter().enumerate() {
                    if amount == 0 {
                        continue;
                    }
                    let mut fixed = Slot::new(u64::from(amount));
                    fixed.add(
                        color,
                        snow,
                        locked,
                        output.life,
                        Some(start + mode),
                        self.snow_as_any,
                    );
                    self.slots.push(fixed);
                    outstanding[color] = outstanding[color].saturating_sub(u64::from(amount));
                }
            }
            return;
        }
        // A slot retains the first mode at each lowest life price. While
        // an attack still needs enchantments, give taps the tie even when
        // sacrifice is printed first. Retain all distinct prices and colors.
        let preferred = modes
            .iter()
            .enumerate()
            .filter(|(_, m)| !preserve_sources || !m.sacrifice);
        let deferred = if preserve_sources { modes } else { &[] };
        let sacrifices = deferred.iter().enumerate().filter(|(_, m)| m.sacrifice);
        for (i, output) in preferred.chain(sacrifices) {
            let snow = output.quality.is_some_and(|q| q.snow_source);
            let locked = output
                .quality
                .is_some_and(|q| q.restriction == mana_lots::ManaRestrictionView::Nongeneric);
            for (color, amount) in output.mana.into_iter().enumerate() {
                if amount != 0 {
                    choice.add(
                        color,
                        snow,
                        locked,
                        output.life,
                        Some(start + i),
                        self.snow_as_any,
                    );
                }
            }
        }
        if choice.price != [UNAVAILABLE; PRICES] {
            self.slots.push(choice);
        }
    }
}

impl<'g> Search<'_, 'g> {
    pub fn unit_inventory(&self, payment: &Payment) -> Option<Inventory> {
        let w = self.world;
        if !w.mana_window_open(self.goal) {
            return None;
        }
        let mut inventory = Inventory {
            need: [0; PRICES],
            slots: Vec::with_capacity(w.resources.len()),
            outputs: Vec::new(),
            contributions: w.has_contributions(),
            snow_as_any: payment.required[..5] != [0; 5]
                && cast_origins::spends_snow_as_any_color(w, w.actor, payment.purpose),
        };
        inventory.need[..6].copy_from_slice(&payment.required.map(u64::from));
        inventory.need[SNOW] = u64::from(self.goal.snow_cost());
        inventory.need[GENERIC] = payment.generic.checked_sub(inventory.need[SNOW])?;
        inventory.pool(w, payment);
        // Keep the allocator's goal intact. A later bundle only ranks colors
        // still missing after floating mana and earlier fixed production.
        let mut outstanding = std::array::from_fn(|i| {
            inventory.need[i].saturating_sub(u64::try_from(payment.pool[i]).unwrap_or(u64::MAX))
        });
        let mut last = None;
        let mut starts = Vec::new();
        let mut reserved = legality_work::table(false, w.resource_by_id.len());
        let mut taps = legality_work::table(false, reserved.len());
        // If every enchantment is needed for the attack, preserve each
        // against sacrifice. Their tap modes still fund generic attack taxes.
        let due = w.game.attack_returns_due();
        if due != 0 {
            let candidates: Vec<_> = Game::attack_return_candidates(w, w.actor)
                .take(due + 1)
                .collect();
            if candidates.len() == due {
                for id in candidates {
                    reserved[id as usize] = true;
                }
            }
        }
        for r in w.game.enlist_contributors() {
            reserved[r.card as usize] = true;
            taps[r.card as usize] = true;
        }
        for r in w.game.chosen_attack_exertions() {
            if w.reference(r.card) == r {
                reserved[r.card as usize] = true;
            }
        }
        // Eligibility, tap receipts, reservations and the chosen assignment
        // below still depend on this particular proposal.
        // Contribution mechanics can change how SourceClasses groups lands.
        let shared = self.modes.filter(|_| !inventory.contributions);
        let local;
        let modes = if let Some(modes) = shared.and_then(OnceCell::get) {
            modes
        } else {
            let found = if shared.is_some() {
                w.priority_moves(self.goal)
            } else {
                w.mana_moves_for(self.goal, None, None)
            };
            if let Some(cache) = shared
                && !found.goal_specific
            {
                cache.get_or_init(|| found.steps)
            } else {
                local = found.steps;
                &local
            }
        };
        if let Some(context) = &w.cast_costs {
            context.reserve_taps(w, modes, &mut taps);
        }
        if let Some((spec, refs)) = &w.cost_group {
            for r in refs {
                if matches!(spec.kind.payment_kind(), EffectChoiceKind::TapPermanents(_)) {
                    taps[r.card as usize] = true;
                }
                if spec.kind.payment_kind().sacrifices_permanent_as_cost() {
                    reserved[r.card as usize] = true;
                }
            }
        }
        for r in &w.sacrifice_group {
            reserved[r.card as usize] = true;
        }
        // The producer is still one physical slot. Replace only its source
        // identity when the first mode already priced the same tap event.
        let mut priced: Vec<Option<usize>> = legality_work::table(None, modes.len());
        // All color choices of the same tap have one event. Whether
        // the producer sacrifices itself can change that event.
        let reserved_tap = shared.and_then(|_| {
            let (source, index, _, definition, ..) = self.goal.source.as_ref()?;
            (definition.activation(*index).cost.tap && w.reference(source.card) == *source)
                .then_some(source.card)
        });
        let mut receipts = [None, None];
        for (index, step) in modes.iter().enumerate() {
            let source = step.resource;
            let entry = &w.resources[source];
            let production = step.production;
            let deferred_graveyard = production == [0; 6]
                && step.output.as_ref().is_some_and(|o| {
                    matches!(o.recipe.base(), ManaProduction::GraveyardCardColors)
                });
            if (production == [0; 6] && !deferred_graveyard) || taps[entry.id as usize] {
                continue;
            }
            if last != Some(source) {
                starts.push(inventory.outputs.len());
                last = Some(source);
                receipts = [None, None];
            }
            // Identical producers can have different obligations in an
            // activation. Price each physical copy even if its exemplar was
            // reserved or unable to sacrifice itself.
            if step.proof != index && self.goal.source.is_none() {
                if let Some(prior) = priced[step.proof] {
                    let mut result = inventory.outputs[prior].clone();
                    result.source = source;
                    result.quality = step.quality;
                    inventory.outputs.push(result);
                }
                continue;
            }
            let cost = step.ability.map_or(
                ActivationCost {
                    tap: true,
                    ..ActivationCost::ZERO
                },
                |index| {
                    step.frozen
                        .as_ref()
                        .map_or(entry.object.card, |f| f.definition)
                        .activation(index)
                        .cost
                },
            );
            if cost.tap && reserved_tap == Some(entry.id) {
                continue;
            }
            let sacrifice = cost.sacrifice || step.sacrifices_granted_source();
            if sacrifice
                && (w.sacrifice_payment_prohibited(entry.id)
                    || self.goal.reserve.is_some_and(|(r, _)| r.card == entry.id)
                    || self
                        .goal
                        .source
                        .as_ref()
                        .is_some_and(|(r, i, _, definition, ..)| {
                            r.card == entry.id && requires_source(definition.activation(*i))
                        })
                    || reserved[entry.id as usize])
            {
                continue;
            }
            // Concrete choices already cover all colors present before costs.
            // Price only new colors of a sacrificed physical card here. Check
            // the actual destination and color on the one selected assignment.
            let mut arrival_colors = if deferred_graveyard {
                if !sacrifice
                    || !entry.object.is_card()
                    || entry.object.owner != w.actor
                    || !w.sacrifice_reaches_graveyard(entry.id)
                {
                    continue;
                }
                let present = ability_evaluation::graveyard_card_colors(w)[w.actor.index()];
                w.game().physical_definition(entry.id).front_face().colors() & !present & 0b1_1111
            } else {
                0
            };
            let mut price = |production: Mana, arrival_color: u8| {
                let quality = step.quality.or_else(|| {
                    mana_lots::quality_from_world(w, ManaProduction::Fixed(production), entry.id)
                });
                let (mana, bonus) = if cost.tap {
                    let event = receipts[usize::from(sacrifice)].get_or_insert_with(|| {
                        mana_tap_bonus::capture(w, w.actor, entry.id, sacrifice).payment_event(
                            w,
                            w.actor,
                            Some(w.reference(entry.id)),
                            sacrifice,
                        )
                    });
                    let Some(amount) = event.replace_production(production) else {
                        return;
                    };
                    (amount, event.singleton(amount).unwrap_or_default())
                } else {
                    (production, Default::default())
                };
                // A restricted producer can still trigger unrestricted mana.
                // The base and each bonus lot are tested independently in finish_source.
                if quality.is_some_and(|q| !q.eligible(payment.purpose)) && bonus.total == [0; 6] {
                    return;
                }
                let Ok(life) =
                    u32::try_from(step.mana_activation_life_increase + u64::from(cost.life))
                else {
                    return;
                };
                if life == UNAVAILABLE {
                    return;
                }
                priced[index] = Some(inventory.outputs.len());
                inventory.outputs.push(Output {
                    source,
                    life,
                    sacrifice,
                    arrival_color,
                    tap: cost.tap,
                    mana,
                    bonus,
                    quality,
                });
            };
            if !deferred_graveyard {
                price(production, 0);
            }
            while arrival_colors != 0 {
                let color = arrival_colors.trailing_zeros() as usize;
                arrival_colors &= arrival_colors - 1;
                let mut unit = [0; 6];
                unit[color] = 1;
                price(unit, 1 << color);
            }
        }
        starts.push(inventory.outputs.len());
        let groups = starts
            .windows(2)
            .map(|p| p[0]..p[1])
            .filter(|r| !r.is_empty());
        // Index each ordinary source once, before choosing any indivisible
        // bundle. A single-color source can always cover its own color.
        // Keep alternatives together so a dual land can never count twice.
        let mut flexible = None;
        for range in groups.clone() {
            let mut mask = 0usize;
            for output in &inventory.outputs[range] {
                if output.bonus.total != [0; 6]
                    || output.mana.into_iter().map(u64::from).sum::<u64>() != 1
                {
                    mask = 0;
                    break;
                }
                if let Some(color) = output.mana.iter().position(|&n| n == 1) {
                    mask |= 1 << color;
                }
            }
            if mask.is_power_of_two() {
                let need = &mut outstanding[mask.trailing_zeros() as usize];
                *need = need.saturating_sub(1);
            } else if mask != 0 {
                flexible.get_or_insert([0u128; 64])[mask] += 1;
            }
        }
        for range in groups {
            inventory.finish_source(
                range,
                payment.purpose,
                &mut outstanding,
                flexible.as_ref(),
                due != 0,
            );
        }
        // Preserve an Aura, type grant or other material when an equivalent
        // payment can use a tap that leaves its producer on the battlefield.
        if inventory.outputs.iter().any(|m| m.sacrifice) {
            linear::order(&mut inventory.slots, |slot| {
                u128::from(
                    slot.mode
                        .iter()
                        .flatten()
                        .any(|&i| inventory.outputs[i].sacrifice),
                )
            });
        }
        #[cfg(feature = "test-support")]
        TEST_UNIT_STEPS.set(TEST_UNIT_STEPS.get() + w.resources.len());
        Some(inventory)
    }

    /// Check a single joint assignment on one owned copy. Mark its costs
    /// directly. No cloning or evaluating the entire world per selected tap.
    pub fn check_units(&mut self, inventory: Inventory, plan: Vec<usize>) -> bool {
        if plan.is_empty() {
            return false;
        }
        #[cfg(feature = "test-support")]
        TEST_PAYMENT_PROJECTIONS.set(TEST_PAYMENT_PROJECTIONS.get() + 1);
        crate::engine::auto_tap::limits::charge();
        let mut next = self.world.clone();
        let mut used = legality_work::table(false, next.resources.len());
        let mut departing = Vec::new();
        let mut required_arrivals = Vec::new();
        let mut providers = None;
        let mut leaving_provider = false;
        let material = next.cast_costs.is_some()
            || next.cost_group.is_some()
            || next.has_contributions()
            || !next.sacrifice_group.is_empty()
            || self.goal.reserve.is_some();
        for i in plan {
            let m = &inventory.outputs[i];
            if std::mem::replace(&mut used[m.source], true) {
                continue;
            }
            if !next.completed_mana_fits(m.mana, m.bonus.total) {
                return false;
            }
            let object = &mut next.resources[m.source].object;
            if m.tap {
                object.tapped = true;
            }
            if m.sacrifice {
                // Price any number of ordinary Treasures and at most one departing
                // static provider. It can be sacrificed last. Crediting two against
                // the initial board would, for example, let two Nyxbloom Ancients
                // returned as Treasures triple each other's production. The player
                // can always activate the first one before declaring the spell.
                if providers
                    .get_or_insert_with(|| linear::IdSet::cards(self.world.static_sources()))
                    .contains(self.world.resources[m.source].id)
                    && std::mem::replace(&mut leaving_provider, true)
                {
                    return false;
                }
                // A token or an object exiled instead of dying is not a
                // reusable graveyard material. Consult the existing zone
                // rules once for the selected batch when this can matter.
                if m.arrival_color != 0 {
                    required_arrivals.push((self.world.resources[m.source].id, m.arrival_color));
                }
                if material || m.arrival_color != 0 {
                    departing.push(next.reference(next.resources[m.source].id));
                } else {
                    let controller = object.controller;
                    FundingState::set_projected_zone_and_controller(
                        &mut next.controlled_permanents,
                        object,
                        Zone::Outside,
                        controller,
                    );
                }
            }
            next.life -= i128::from(m.life);
            if next.life < 0 && m.life != 0 {
                return false;
            }
            for ((held, amount), extra) in next.mana.iter_mut().zip(m.mana).zip(m.bonus.total) {
                *held += u128::from(amount) + u128::from(extra);
            }
            for &(quality, mana) in &m.bonus.lots {
                next.lots.push(mana_lots::Lot {
                    quality,
                    amounts: mana.map(u128::from),
                });
            }
            // One ephemeral lot per source. Merging each one into the list
            // would scan an ever-growing prefix. The real game handles its
            // own event, triggers, lot identity and spending when activated.
            if let Some(quality) = m.quality {
                next.lots.push(mana_lots::Lot {
                    quality,
                    amounts: m.mana.map(u128::from),
                });
            }
        }
        let mut finish = |world: &FundingState<'g>| {
            ability_evaluation::during_visit(world, || {
                required_arrivals.iter().all(|&(id, color)| {
                    let object = world.object(id);
                    object.zone == Zone::Graveyard
                        && object.owner == world.actor
                        && object.is_card()
                        && world.colors(id) & color != 0
                }) && world.obligations(self.goal)
                    && world.can_finish(self.goal, self.evidence, &world.planner_payment(self.goal))
                    && (self.completion)(world)
            })
        };
        if departing.is_empty() {
            finish(&next)
        } else {
            next.cost_departures(&departing, Zone::Graveyard, &mut finish)
        }
    }
}
