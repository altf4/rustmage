//! Fixed-size transportation problem for one payment. The only demand nodes
//! are W, U, B, R, G, C, snow and generic. An edge costs the life required
//! by that mode. No state transitions or permutations enter the allocator.
use rustmage_core::engine::funding::planner::{
    Payment, Search,
    units::{Inventory, Output, PRICES, Price, UNAVAILABLE, record_allocation},
};

/// Count each ordinary source once in every subset it can help pay.
/// Score a concrete bundle by the colored demand still left for later
/// bundles, even when none of the individual choices can finish the cost.
/// This is only a ranking. The allocator checks the complete assignment.
pub(super) fn choose_bundle(
    modes: &[Output],
    outstanding: [u64; 6],
    generic: u64,
    flexible: Option<&[u128; 64]>,
) -> Option<usize> {
    let mut deficits = Vec::new();
    if let Some(sources) = flexible {
        let mask = outstanding
            .iter()
            .enumerate()
            .fold(0u8, |mask, (i, &n)| mask | (u8::from(n != 0) << i));
        deficits.extend(super::color_deficits(outstanding, mask, [0; 6], sources));
    }
    (0..modes.len()).max_by_key(|&mode| {
        let output = &modes[mode];
        let production = output.production();
        let amount = production.into_iter().sum::<u64>();
        let colored = production
            .into_iter()
            .zip(outstanding)
            .map(|(n, due)| n.min(due))
            .sum::<u64>();
        let missing = deficits
            .iter()
            .map(|&(mask, demand)| {
                let supplied = production
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| mask & (1 << i) != 0)
                    .map(|(_, &n)| u128::from(n))
                    .sum::<u128>();
                demand.saturating_sub(supplied)
            })
            .max()
            .unwrap_or(0);
        (
            std::cmp::Reverse(missing),
            colored,
            amount.min(generic),
            std::cmp::Reverse(output.life),
            amount,
        )
    })
}

type Counts = [u64; PRICES];

struct Class {
    price: Price,
    free: u64,
    used: Counts,
    members: Vec<usize>,
}

// Bound the number of different mode/price combinations independently of
// how many copies are in play. Excess combinations require manual floating.
const MAX_CLASSES: usize = 256;

fn classify(inventory: &Inventory) -> Option<Vec<Class>> {
    let mut classes: Vec<Class> = Vec::new();
    for (i, slot) in inventory.slots.iter().enumerate() {
        if let Some(c) = classes.iter_mut().find(|c| c.price == slot.price) {
            c.free = c.free.saturating_add(slot.amount);
            c.members.push(i);
        } else if classes.len() < MAX_CLASSES {
            classes.push(Class {
                price: slot.price,
                free: slot.amount,
                used: [0; PRICES],
                members: vec![i],
            });
        } else {
            return None;
        }
    }
    Some(classes)
}

/// Cheapest residual path. A class that paid for another symbol may switch
/// to this symbol if a different class can handle the displaced demand.
/// Eight passes cover every simple path, including negative reverse edges.
fn assign(classes: &mut [Class], symbol: usize, limit: u64) -> u64 {
    let mut cost = [i64::MAX; PRICES];
    let mut previous = [None; PRICES];
    let mut best = None;
    let mut price = i64::MAX;
    cost[symbol] = 0;
    for _ in 0..PRICES {
        let mut changed = false;
        for from in 0..PRICES {
            if cost[from] == i64::MAX {
                continue;
            }
            for (i, c) in classes.iter().enumerate() {
                if c.price[from] == UNAVAILABLE {
                    continue;
                }
                let amount = cost[from] + i64::from(c.price[from]);
                if c.free > 0 && amount < price {
                    price = amount;
                    best = Some((i, from));
                }
                for (to, &used) in c.used.iter().enumerate() {
                    if used == 0 {
                        continue;
                    }
                    let delta = amount - i64::from(c.price[to]);
                    if delta < cost[to] {
                        cost[to] = delta;
                        previous[to] = Some((i, from));
                        changed = true;
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }
    let Some((free, dest)) = best else {
        return 0;
    };
    let mut last = dest;
    let mut n = limit.min(classes[free].free);
    let mut path = [(0, 0, 0); PRICES];
    let mut count = 0;
    while last != symbol {
        let Some((i, from)) = previous[last] else {
            return 0;
        };
        if count == PRICES {
            return 0;
        }
        path[count] = (i, from, last);
        n = n.min(classes[i].used[last]);
        last = from;
        count += 1;
    }
    classes[free].free -= n;
    classes[free].used[dest] += n;
    for &(i, from, to) in &path[..count] {
        classes[i].used[to] -= n;
        classes[i].used[from] += n;
    }
    n
}

pub(super) fn solve(query: &mut Search<'_, '_>, payment: &Payment) -> bool {
    let Some(inventory) = query.unit_inventory(payment) else {
        return false;
    };
    record_allocation();
    let Some(mut classes) = classify(&inventory) else {
        return false;
    };
    // Each augmentation moves a bottleneck quantity. Even adversarial
    // capacities cannot turn numeric mana in a pool into a loop bound.
    let mut allowance = PRICES * (inventory.slots.len() + PRICES);
    for (symbol, mut left) in inventory.need.into_iter().enumerate() {
        while left != 0 {
            if allowance == 0 {
                return false;
            }
            allowance -= 1;
            let n = assign(&mut classes, symbol, left);
            if n == 0 {
                break;
            }
            left -= n;
        }
        if left > 0 && !inventory.contributions {
            return false;
        }
    }
    // Read each physical source once. An indivisible multi-mana mode
    // appears in several slots but is committed at most once by the engine.
    let mut plan = Vec::new();
    for c in classes {
        let mut used = c.used;
        for i in c.members {
            let slot = &inventory.slots[i];
            let mut free = slot.amount;
            for (symbol, need) in used.iter_mut().enumerate() {
                let n = free.min(*need);
                if n != 0 {
                    if let Some(mode) = slot.mode[symbol] {
                        plan.push(mode);
                    }
                    *need -= n;
                    free -= n;
                }
            }
        }
    }
    query.check_units(inventory, plan)
}
