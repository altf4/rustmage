//! Exact mana search and numeric feasibility checks. The engine supplies
//! legal transitions and a borrowed view of the current payment only.
use rustmage_core::Mana;
use rustmage_core::engine::funding::{
    payable,
    planner::{Payment, Planner, Search, TapBounds},
};

mod auto_tap;
mod units;

pub const PLANNER: Planner = Planner {
    auto_tap: auto_tap::solve,
    reachable,
    visit_payments,
    convoke_payable,
    joint_colors_possible,
    paired_taps,
    tap_deficit,
};

fn reachable(mut search: Search<'_, '_>) -> bool {
    if !search.obligations_met() {
        return false;
    }
    let memo = search.record_continuation();
    if memo == Some(false) {
        return false;
    }

    let payment = search.payment();
    if search.try_complete(&payment) {
        return true;
    }
    // Ordinary cycles are checked after attempting completion. Continuation
    // queries already recorded this world together with its nesting depth.
    if !search.can_expand() {
        return false;
    }
    if !payable(payment.pool, payment.required, payment.generic)
        && let Some(answer) = units::solve(&mut search, &payment)
    {
        return answer;
    }
    if memo.is_none() && !search.record_visit() {
        return false;
    }
    // Try payable abilities before opening a nested payment. Preserve every
    // option and the relative order of ties, including restricted mana which
    // can still fund an intermediate step.
    for deferred in [false, true] {
        let mut moves = search.moves(deferred);
        moves.sort_by_key(|step| priority(&payment, payment.eligible_output(step)));
        for step in moves {
            if search.visit(&step, reachable) {
                return true;
            }
        }
    }
    false
}

fn priority(payment: &Payment, production: Option<Mana>) -> (bool, bool, u128) {
    let mut after = payment.pool;
    if let Some(production) = production {
        for (amount, produced) in after.iter_mut().zip(production) {
            *amount = amount.saturating_add(u128::from(produced));
        }
    }
    let missing = after
        .iter()
        .zip(payment.required)
        .fold(0u128, |sum, (&amount, required)| {
            sum.saturating_add(u128::from(required).saturating_sub(amount))
        });
    (
        production.is_none(),
        !payable(after, payment.required, payment.generic),
        missing,
    )
}

/// A source that needs a second tap to reach its maximum can use a spare
/// permanent or another such source. Each pair consumes two distinct taps.
/// Using an ordinary producer instead forfeits at least the one unit withheld
/// from the pair, so it cannot increase the bound. Ignore partner restrictions.
fn paired_taps(paired: u128, spare: u128) -> u128 {
    paired.min((paired + spare) / 2)
}

/// Reject impossible payments only. The exact search is responsible for
/// accepting a plan and checking that it completes every enclosing cost.
fn tap_deficit(bounds: &TapBounds) -> bool {
    match *bounds {
        TapBounds::Filters {
            quantity,
            free,
            required,
            spell_total,
            filter_taps,
            committed_inputs,
        } => {
            // Each missing symbol needs a distinct tap. A locked output is
            // already in the color bound but its input still has to be paid.
            let missing = required
                .into_iter()
                .zip(free)
                .map(|(need, free)| u128::from(need).saturating_sub(free))
                .sum::<u128>();
            let conversions = committed_inputs + missing;
            conversions > filter_taps || quantity < spell_total + conversions
        }
        TapBounds::Ordinary {
            mut quantity,
            mut colors,
            required,
            generic,
            ignore_colors,
            creatures,
            convoke,
            group_minimum,
            group_quantity,
            group_colors,
            tap_cap,
            contributors,
            nonproducers,
        } => {
            let mut group_gain = group_quantity;
            let group_uses = (creatures / group_minimum) as u128;
            let convoke_quantity = if convoke {
                // Each grouped activation consumes creatures that could otherwise
                // contribute one each. Only a gain above that can increase quantity.
                group_gain = group_gain.saturating_sub(group_minimum as u128);
                creatures as u128
            } else {
                0
            };
            quantity = quantity
                .saturating_add(convoke_quantity)
                .saturating_add(group_uses.saturating_mul(group_gain));
            for (bound, amount) in colors.iter_mut().zip(group_colors) {
                *bound = bound
                    .saturating_add(convoke_quantity)
                    .saturating_add(group_uses.saturating_mul(amount));
            }

            // A producer that can also contribute still has only one tap.
            // Only a nonproducer can increase total available mana.
            quantity = quantity.saturating_add(u128::from(nonproducers.min(tap_cap)));
            let total = u128::from(generic) + required.into_iter().map(u128::from).sum::<u128>();
            quantity < total
                || (!ignore_colors
                    && !payable(
                        colors,
                        required,
                        generic.saturating_sub(contributors.min(tap_cap)),
                    ))
        }
    }
}

/// A flexible producer can cover only one subset's share of its mana at a time.
fn joint_colors_possible(
    required: Mana,
    required_mask: u8,
    fixed: [u128; 6],
    flexible: &[u128; 64],
) -> bool {
    let mut subset = required_mask;
    while subset != 0 {
        let mut demand = 0u128;
        let mut capacity = 0u128;
        for (color, &amount) in fixed.iter().enumerate() {
            if subset & (1 << color) != 0 {
                demand += u128::from(required[color]);
                capacity = capacity.saturating_add(amount);
            }
        }
        for (mask, &amount) in flexible.iter().enumerate() {
            if usize::from(subset) & mask != 0 {
                capacity = capacity.saturating_add(amount);
            }
        }
        if capacity < demand {
            return false;
        }
        subset = (subset - 1) & required_mask;
    }
    true
}

/// Enumerate all six-component payments in order until the visitor accepts.
fn visit_payments(
    pool: [u128; 6],
    colored: Mana,
    generic: u64,
    emit: &mut dyn FnMut([u64; 6]) -> bool,
) -> bool {
    if (0..6).any(|i| pool[i] < u128::from(colored[i])) {
        return false;
    }
    if generic == 0 {
        return emit(colored.map(u64::from));
    }
    fn visit(
        i: usize,
        left: u64,
        pool: [u128; 6],
        later: [u128; 6],
        mut paid: [u64; 6],
        emit: &mut dyn FnMut([u64; 6]) -> bool,
    ) -> bool {
        if i == 5 {
            if pool[i] >= u128::from(left) {
                paid[i] += left;
                return emit(paid);
            }
            return false;
        }
        let first = u128::from(left).saturating_sub(later[i]) as u64;
        for amount in first..=pool[i].min(u128::from(left)) as u64 {
            paid[i] += amount;
            if visit(i + 1, left - amount, pool, later, paid, emit) {
                return true;
            }
            paid[i] -= amount;
        }
        false
    }
    let remaining = std::array::from_fn(|i| pool[i] - u128::from(colored[i]));
    let mut later = [0u128; 6];
    for i in (0..5).rev() {
        later[i] = later[i + 1].saturating_add(remaining[i + 1]);
    }
    visit(0, generic, remaining, later, colored.map(u64::from), emit)
}

/// Hall's theorem on the five-color bipartite matching problem. Only 32 masks
/// exist, so neither creature subsets nor numeric mana units are enumerated.
/// Real mana covers matching requirements first; exchanges preserve feasibility.
/// Colorless creatures pay generic only; required {C} always consumes real mana.
fn convoke_payable(pool: [u128; 6], required: Mana, generic: u32, masks: &[u64; 32]) -> bool {
    if pool[5] < u128::from(required[5]) {
        return false;
    }
    let deficits: [u64; 5] = std::array::from_fn(|i| {
        u64::try_from(u128::from(required[i]).saturating_sub(pool[i])).unwrap()
    });
    let mut subset = *masks;
    for bit in 0..5 {
        for mask in 0..32 {
            if mask & (1 << bit) != 0 {
                subset[mask] += subset[mask ^ (1 << bit)];
            }
        }
    }
    let total = subset[31];
    let mut needs = [0u64; 32];
    for mask in 1usize..32 {
        let i = mask.trailing_zeros() as usize;
        needs[mask] = needs[mask ^ (1 << i)] + deficits[i];
        if needs[mask] > total - subset[31 ^ mask] {
            return false;
        }
    }
    let mut left = u128::from(generic).saturating_sub(u128::from(total - needs[31]));
    for i in 0..6 {
        let spare = pool[i].saturating_sub(u128::from(required[i]));
        if spare >= left {
            return true;
        }
        left -= spare;
    }
    left == 0
}
