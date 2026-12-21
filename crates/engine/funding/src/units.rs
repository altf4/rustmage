//! Allocate fixed unit production without visiting permutations of taps.
//!
//! A physical tap is one slot, even when there are several ways to use it.
//! A slot may trade its ordinary uses for an output with another cost. Select
//! counts of those trades, then match *all* requirements, including inputs,
//! against the remaining capacities. Identities are needed only to replay.
use rustmage_core::engine::funding::planner::{
    Payment, Search,
    units::{GENERIC, INPUT, Inventory, OBJECT, Plan, Step, UnitCost, record_allocation},
};

const SYMBOLS: usize = u16::BITS as usize;
type Counts = [u64; SYMBOLS];

struct Class {
    ordinary: u16,
    trade: Option<(UnitCost, u16)>,
    members: Vec<usize>,
    selected: usize,
    limit: usize,
}

struct Supply {
    mask: u16,
    free: u64,
    used: Counts,
}

impl Supply {
    fn new(mask: u16, free: u64) -> Self {
        Self {
            mask,
            free,
            used: [0; SYMBOLS],
        }
    }
}

// One augmenting path through the residual assignment. At most SYMBOLS
// levels, moving a whole bottleneck quantity even for a very large pool.
fn augment(supply: &mut [Supply], symbol: usize, limit: u64, seen: &mut u16) -> u64 {
    let bit = 1 << symbol;
    *seen |= bit;
    for group in supply.iter_mut() {
        if group.mask & bit != 0 && group.free != 0 {
            let amount = limit.min(group.free);
            group.free -= amount;
            group.used[symbol] += amount;
            return amount;
        }
    }
    for i in 0..supply.len() {
        if supply[i].mask & bit == 0 {
            continue;
        }
        for other in 0..SYMBOLS {
            let movable = supply[i].used[other];
            if movable != 0 && *seen & (1 << other) == 0 {
                let amount = augment(supply, other, limit.min(movable), seen);
                if amount != 0 {
                    supply[i].used[other] -= amount;
                    supply[i].used[symbol] += amount;
                    return amount;
                }
            }
        }
    }
    0
}

fn allocate(classes: &[Class], payment: &Payment, inventory: &Inventory) -> Option<Plan> {
    record_allocation();
    let mut need = [0; SYMBOLS];
    for (n, cost) in need.iter_mut().zip(payment.required) {
        *n = u64::from(cost);
    }
    need[GENERIC.trailing_zeros() as usize] = payment.generic;

    let mut supply = Vec::with_capacity(2 * classes.len());
    if inventory.pool != [0; 6] {
        let cap = |n| u64::try_from(n).unwrap_or(u64::MAX);
        for (i, held) in inventory.pool.into_iter().enumerate() {
            // Prefer consuming symbol-only mana for a symbol and
            // activation-only mana for an input. Preserve their colors.
            let locked = inventory.nongeneric[i];
            supply.push(Supply::new(1 << i, cap(locked)));
            supply.push(Supply::new(INPUT, cap(held - payment.pool[i])));
            supply.push(Supply::new(
                1 << i | GENERIC | INPUT,
                cap(payment.pool[i] - locked),
            ));
        }
    }
    let initial = supply.len();
    let mut life = inventory.life;

    for class in classes {
        let n = class.selected as u64;
        let (cost, output) = class.trade.unwrap_or_default();
        supply.push(Supply::new(class.ordinary, class.members.len() as u64 - n));
        supply.push(Supply::new(output, n));
        life = life.checked_sub(u128::from(n) * u128::from(cost.life))?;
        if cost.input != 0 {
            need[cost.input.trailing_zeros() as usize] += n;
        }
    }
    for (symbol, mut count) in need.into_iter().enumerate() {
        while count != 0 {
            let moved = augment(&mut supply, symbol, count, &mut 0);
            if moved == 0 {
                return None;
            }
            count -= moved;
        }
    }

    // A consumed tap cannot also produce mana. Assign each physical member
    // once, retaining the concrete payment objects for the engine.
    let mut objects = [const { Vec::new() }; SYMBOLS];
    let mut plan = Plan::default();
    for (i, lots) in supply[..initial].as_chunks::<3>().0.iter().enumerate() {
        plan.inputs[i] = lots
            .iter()
            .map(|s| s.used[INPUT.trailing_zeros() as usize])
            .sum();
    }
    for (class, uses) in classes.iter().zip(supply[initial..].as_chunks::<2>().0) {
        let mut members = class.members.iter().copied();
        for (role, bucket) in uses.iter().enumerate() {
            let cost = if role == 1 {
                class.trade.unwrap_or_default().0
            } else {
                UnitCost::default()
            };
            for (symbol, n) in bucket.used.into_iter().enumerate() {
                for _ in 0..n {
                    let source = members.next().unwrap();
                    match 1 << symbol {
                        role if role >= OBJECT => objects[symbol].push(source),
                        output => plan.steps.push(Step {
                            source,
                            output,
                            cost,
                            object: None,
                        }),
                    }
                }
            }
        }
    }
    for step in &mut plan.steps {
        if step.cost.input >= OBJECT {
            step.object = objects[step.cost.input.trailing_zeros() as usize].pop();
        }
    }
    // Only manual conversions require ordering. Automatic proofs have
    // no conversion inputs and keep the original order of free sources.
    if need[INPUT.trailing_zeros() as usize] != 0 {
        plan.steps
            .sort_by_key(|s| (s.output != INPUT, s.cost.input != INPUT));
    }
    Some(plan)
}

pub(super) fn solve(search: &mut Search<'_, '_>, payment: &Payment) -> Option<bool> {
    let inventory = search.unit_inventory(payment)?;
    let mut classes: Vec<Class> = Vec::new();
    for slot in &inventory.slots {
        if let Some(class) = classes
            .iter_mut()
            .find(|c| c.ordinary == slot.ordinary && c.trade == slot.trade)
        {
            class.members.push(slot.source);
        } else {
            classes.push(Class {
                ordinary: slot.ordinary,
                trade: slot.trade,
                members: vec![slot.source],
                selected: 0,
                limit: 0,
            });
        }
    }

    // Each useful activation supplies a final symbol directly or via
    // a converter. Count distinct eligible payment objects and life too.
    let units = payment
        .required
        .into_iter()
        .map(u64::from)
        .sum::<u64>()
        .saturating_add(payment.generic);
    let units = usize::try_from(units).unwrap_or(usize::MAX);
    for c in &mut classes {
        if let Some((cost, _)) = c.trade {
            c.limit = c.members.len().min(units);
            if let Some(count) = inventory.life.checked_div(u128::from(cost.life)) {
                c.limit = c.limit.min(usize::try_from(count).unwrap_or(usize::MAX));
            }
            if cost.input >= OBJECT {
                let eligible = inventory
                    .slots
                    .iter()
                    .filter(|s| s.ordinary & cost.input != 0)
                    .count();
                c.limit = c.limit.min(eligible);
            }
        }
    }

    // Zero first. A complex activation that is not needed adds no branches
    // to a successful ordinary proof. Within each class only the number of
    // commitments matters for a negative proof, never the permutations.
    let mut uncertain = !inventory.complete;
    loop {
        if let Some(plan) = allocate(&classes, payment, &inventory) {
            if search.replay_units(plan) {
                return Some(true);
            }
            // The relaxation ignores some restrictions. A failed witness
            // cannot disprove payment, even if all other counts fail.
            uncertain = true;
        }
        let mut next = classes.iter_mut().filter(|c| c.limit != 0);
        loop {
            let Some(c) = next.next() else {
                return (!uncertain).then_some(false);
            };
            if c.selected < c.limit {
                search.require_manual_search();
                c.selected += 1;
                break;
            }
            c.selected = 0;
        }
    }
}
