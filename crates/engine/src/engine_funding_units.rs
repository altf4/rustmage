//! Borrowed facts for matching one-use mana sources. Only the engine
//! interprets abilities or makes moves. The planner sees a resource index
//! and the alternative demands that a single unit can meet.
use super::*;

// Low six bits are WUBRGC. High bits distinguish shared object demands.
// An unfamiliar set of demands that won't fit leaves the proof incomplete.
pub const GENERIC: u16 = 1 << 6;
pub const INPUT: u16 = 1 << 7;
pub const OBJECT: u16 = 1 << 8;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct UnitCost {
    /// A converter input, a payment object, or zero when only life is due.
    pub input: u16,
    pub life: u16,
}

#[derive(Default)]
struct ObjectCosts(Vec<(Zone, crate::cards::SacrificeFilter)>);

impl ObjectCosts {
    fn demand(&mut self, zone: Zone, spec: AdditionalCost) -> Option<u16> {
        let key = (zone, spec.filter);
        let index = self
            .0
            .iter()
            .position(|k| *k == key)
            .unwrap_or(self.0.len());
        let bit = 1u16.checked_shl(OBJECT.trailing_zeros() + index as u32)?;
        if index == self.0.len() {
            self.0.push(key);
        }
        Some(bit)
    }

    // Kinds and token status stay fixed in this fragment. Other predicates
    // can only remove candidates. Recheck the full filter during replay.
    fn eligible(&self, world: &FundingState<'_>, source: usize) -> u16 {
        if self.0.is_empty() {
            return 0;
        }
        let entry = &world.resources[source];
        let mut mask = 0;
        let kinds = world.kinds(entry);
        for (i, &(zone, filter)) in self.0.iter().enumerate() {
            if entry.object.zone == zone
                && filter.matches_kinds_and_token(kinds, entry.object.is_token())
            {
                mask |= OBJECT << i;
            }
        }
        mask
    }
}

pub struct Slot {
    pub source: usize,
    pub ordinary: u16,
    /// Pay this cost in place of an ordinary use to get one of these outputs.
    pub trade: Option<(UnitCost, u16)>,
}

pub struct Inventory {
    pub pool: [u128; 6],
    pub nongeneric: [u128; 6],
    pub life: u128,
    pub slots: Vec<Slot>,
    /// A partial inventory can still demonstrate a legal payment.
    pub complete: bool,
}

#[derive(Default)]
pub struct Plan {
    pub steps: Vec<Step>,
    /// Units of the initial pool specifically allocated to conversions.
    pub inputs: [u64; 6],
}

pub struct Step {
    pub source: usize,
    pub output: u16,
    pub cost: UnitCost,
    pub object: Option<usize>,
}

#[cfg(feature = "test-support")]
thread_local! {
    /// Concrete steps attempted outside the ordinary search expansion count.
    pub static TEST_UNIT_STEPS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub static TEST_UNIT_ALLOCATIONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[inline]
pub fn record_allocation() {
    #[cfg(feature = "test-support")]
    TEST_UNIT_ALLOCATIONS.set(TEST_UNIT_ALLOCATIONS.get() + 1);
}

impl Slot {
    fn offer(&mut self, price: UnitCost, mask: u16) -> Option<()> {
        match &mut self.trade {
            Some((cost, output)) if *cost == price => *output |= mask,
            Some(_) => return None,
            None => self.trade = Some((price, mask)),
        }
        Some(())
    }
}

impl FundingState<'_> {
    fn unit_output(
        &self,
        id: CardId,
        recipe: ManaProduction,
        purpose: mana_lots::Purpose,
    ) -> Option<u16> {
        let colors = match recipe.base() {
            ManaProduction::Fixed(mana) if mana.into_iter().map(u64::from).sum::<u64>() == 1 => {
                1 << mana.iter().position(|n| *n == 1)?
            }
            ManaProduction::Choice { mask, amount: 1 }
            | ManaProduction::Combination { mask, amount: 1 } => u16::from(mask & 63),
            _ => return None,
        };
        // Preserve the option of paying a child even if the parent cannot
        // spend this unit. Replay checks that particular activation's purpose.
        if matches!(recipe, ManaProduction::Tagged { .. }) || purpose.treasure_only() {
            let quality = mana_lots::quality_from_world(self, recipe, id)?;
            if !quality.eligible(purpose) {
                return Some(INPUT);
            }
            if quality.restriction == mana_lots::ManaRestrictionView::Nongeneric {
                return Some(colors);
            }
        }
        Some(colors | GENERIC | INPUT)
    }

    fn add_unit_source(
        &self,
        goal: &FundingGoal,
        purpose: mana_lots::Purpose,
        source: usize,
        slots: &mut Vec<Slot>,
        objects: &mut ObjectCosts,
    ) -> Option<()> {
        let entry = &self.resources[source];
        let id = entry.id;
        let object = &entry.object;
        if object.zone == Zone::Graveyard && object.owner == self.actor && object.is_card() {
            if self.zone_move_prevented(self.reference(id), Zone::Exile) {
                return None;
            }
            slots.push(Slot {
                source,
                ordinary: OBJECT,
                trade: None,
            });
        }
        if object.zone != Zone::Battlefield || object.controller != self.actor {
            return Some(());
        }
        let untapped = !object.tapped && !goal.reserves_source_tap(self.reference(id));
        let mut tap = Slot {
            source,
            // Resolve the marker after collecting every object filter.
            ordinary: OBJECT,
            trade: None,
        };
        if untapped {
            if let Some(color) = self.intrinsic_mana_color(id) {
                tap.ordinary |= 1 << color | GENERIC | INPUT;
            }
            for grant in self.granted_mana(id) {
                if grant.sacrifice {
                    return None;
                }
                tap.ordinary |= self.unit_output(id, grant.production, purpose)?;
            }
        }
        for (index, ability, borrowed, acquired, template) in self.mana_activations(id) {
            let cost = ability.cost;
            if cost.tap && !untapped {
                continue;
            }
            // This fragment only taps, pays life, consumes a graveyard
            // card or sacrifices a plain token. No source can untap or
            // re-enter. Check non-tap abilities even on a tapped permanent.
            if borrowed.is_some()
                || acquired.is_some()
                || template.is_some()
                || cost.remove.is_some()
                || cost.loyalty.is_some()
                || cost.exile_self
                || cost.discard
                || ability.exhaust
                || object.card.activation_put_counter(index).is_some()
                || (cost.sacrifice
                    && (!cost.tap
                        || !object.is_token()
                        || !object.card.static_ability_groups().is_empty()
                        || !self.attachment_sources().is_empty()
                        || !self.game.state.exile_links.is_empty()))
            {
                return None;
            }
            let [Instruction::AddMana(recipe)] = ability.program else {
                return None;
            };
            let mask = self.unit_output(id, *recipe, purpose)?;
            if !cost.tap && !ability.once_per_turn {
                return None;
            }
            let input = if cost.mana_options().any(|cost| cost != ManaCost::ZERO) {
                if !cost.mana_component
                    || cost.generic != 1
                    || cost.colored != [0; 6]
                    || !cost.alternatives.is_empty()
                    || cost.additional.is_some()
                    || !self.no_activation_discount(id, index)
                {
                    return None;
                }
                // Chaining one-for-one filters can only consume the original
                // input. Allow every input for the final converter instead.
                INPUT
            } else if let Some(extra) = cost.additional {
                let zone = match extra.kind.payment_kind() {
                    EffectChoiceKind::TapPermanents(1) => Zone::Battlefield,
                    EffectChoiceKind::ExileGraveyard => Zone::Graveyard,
                    _ => return None,
                };
                objects.demand(zone, extra)?
            } else {
                0
            };
            let price = UnitCost {
                input,
                life: cost.life,
            };
            let output = if input == INPUT { mask & !INPUT } else { mask };
            let trade = (price != UnitCost::default()).then_some((price, output));
            if !cost.tap {
                if object.used_abilities & 1u64.checked_shl(u32::from(index))? == 0 {
                    slots.push(Slot {
                        source,
                        ordinary: if trade.is_none() { mask } else { 0 },
                        trade,
                    });
                }
            } else if let Some((price, output)) = trade {
                tap.offer(price, output)?;
            } else {
                tap.ordinary |= mask;
            }
        }
        if untapped {
            slots.push(tap);
        }
        Some(())
    }
}

impl Search<'_, '_> {
    /// Overestimate by ignoring guards and relaxing compound costs.
    /// If a cost can introduce new production or restore a discount, decline
    /// the entire proof. Exact search will reconsider each successor.
    pub fn unit_inventory(&self, payment: &Payment) -> Option<Inventory> {
        let w = self.world;
        // Gross sufficiency does not imply spendability when some units
        // cannot pay generic mana. Let matching see those lots too.
        if (payable(payment.pool, payment.required, payment.generic)
            && !payment_symbols::restricted(&w.lots))
            || !w.mana_window_open(self.goal)
            || w.has_contributions()
            || w.mana_inventory_can_change(self.goal)
            || w.needs_stationary_source_check()
            || w.dynamic_tap_context(self.goal)
            || w.cast_costs
                .as_ref()
                .is_some_and(|c| !c.only_mana_remaining())
            || self.goal.snow_cost() != 0
            || payment.required != self.goal.required
            || cast_origins::spends_snow_as_any_color(w, w.actor, payment.purpose)
            || w.tap_life_cost_can_be_replaced(true)
            // A library retained for a possible life replacement cannot
            // supply a borrower here. No admitted move touches that zone.
            || w.resources.iter().any(|r| {
                r.object.zone != Zone::Library && r.object.card.graveyard_activation_scope().is_some()
            })
            || w.active_melds().next().is_some()
            || w.active_merges().next().is_some()
            || returned_auras::has_rows(w)
            || w.game.state.objects.iter().enumerate().any(|(id, _)| {
                let id = id as CardId;
                let o = w.object(id);
                o.zone == Zone::Command
                    || o.zone == Zone::Battlefield && !w.fixed_tap_characteristics(id)
            })
        {
            return None;
        }
        let mut slots = Vec::with_capacity(w.resources.len());
        let mut objects = ObjectCosts::default();
        let mut complete = true;
        for source in 0..w.resources.len() {
            let before = slots.len();
            if w.add_unit_source(self.goal, payment.purpose, source, &mut slots, &mut objects)
                .is_none()
            {
                // A complex producer is optional. We can still try the
                // other sources, but cannot reject the goal on this basis.
                slots.truncate(before);
                complete = false;
            }
        }
        let automatic = crate::engine::auto_tap::limits::active();
        for slot in &mut slots {
            if automatic {
                // A nested query or a recorded menu may prove a payment with
                // free taps. Ignore optional trades and partner assignments.
                // This leaves only the 128 fixed color/generic masks. If any
                // route was omitted, failure is unknown, never a rejection.
                complete &= slot.trade.take().is_none();
                slot.ordinary &= INPUT - 1;
            } else if slot.ordinary & OBJECT != 0 {
                slot.ordinary = (slot.ordinary & !OBJECT) | objects.eligible(w, slot.source);
            }
        }
        let nongeneric = payment_symbols::Supply::eligible(payment.pool, &w.lots, payment.purpose)
            .map_or([0; 6], |s| s.nongeneric());
        Some(Inventory {
            pool: w.mana,
            life: u128::try_from(w.life).unwrap_or_default(),
            nongeneric,
            slots,
            complete,
        })
    }

    /// Never reuse a move built in another world. Generate only the selected
    /// source and pay its actual costs, including lot allocation and headroom.
    /// A failed candidate leaves ordinary search and its visited set untouched.
    pub fn replay_units(&mut self, mut plan: Plan) -> bool {
        let mut current = None;
        for choice in plan.steps {
            crate::engine::auto_tap::limits::charge();
            #[cfg(feature = "test-support")]
            TEST_UNIT_STEPS.set(TEST_UNIT_STEPS.get() + 1);
            let world = current.as_ref().unwrap_or(self.world);
            let object = choice
                .object
                .map(|slot| world.reference(world.resources[slot].id));
            let mut successor = None;
            for step in world.mana_moves_for(
                self.goal,
                false,
                Some(false),
                Some((choice.source, object)),
                None,
            ) {
                if (choice.output < GENERIC
                    && step.production[choice.output.trailing_zeros() as usize] == 0)
                    || (choice.cost.input == INPUT) != (step.payment != [0; 6])
                    || step
                        .payment
                        .iter()
                        .zip(plan.inputs)
                        .any(|(&n, reserved)| n > reserved)
                    || !match (&step.external, object) {
                        (None, None) => true,
                        (Some(cost), Some(object)) => cost.selection.objects() == [object],
                        _ => false,
                    }
                {
                    continue;
                }
                if world.visit_applied_for(&step, Some(self.goal), &mut |next| {
                    // The ordinary move order prioritizes missing colors.
                    // A generic slot must not spend life reserved for a
                    // different source's colored output.
                    if world.life.saturating_sub(next.life) > i128::from(choice.cost.life)
                        || !next.search_obligations(self.goal)
                    {
                        return false;
                    }
                    successor = Some(next.clone());
                    true
                }) {
                    // The child's generic payment must leave the parent's
                    // colored units untouched, including floating mana.
                    for (i, reserved) in plan.inputs.iter_mut().enumerate() {
                        *reserved -= step.payment[i];
                        if choice.output == INPUT {
                            *reserved += u64::from(step.production[i]);
                        }
                    }
                    break;
                }
            }
            if successor.is_none() {
                return false;
            }
            current = successor;
        }
        current.is_some_and(|world| {
            world.can_finish(self.goal, self.evidence, &world.planner_payment(self.goal))
                && (self.completion)(&world)
        })
    }
}
