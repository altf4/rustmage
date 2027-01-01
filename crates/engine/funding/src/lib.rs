//! One allocation per proposed payment. The engine owns all actual actions.
use rustmage_core::Mana;
use rustmage_core::engine::funding::{
    payable,
    planner::{Planner, Search, TapBounds},
};

mod auto_tap;
mod units;

pub const PLANNER: Planner = Planner {
    auto_tap: auto_tap::solve,
    reachable,
    visit_payments,
    convoke_payable,
    joint_colors_possible,
    choose_bundle: units::choose_bundle,
    paired_taps,
    tap_deficit,
};

fn reachable(mut query: Search<'_, '_>) -> bool {
    if !query.obligations_met() {
        return false;
    }
    let payment = query.payment();
    query.try_complete(&payment) || units::solve(&mut query, &payment)
}

/// A source that needs a second tap to reach its maximum can use a spare
/// permanent or another such source. Each pair consumes two distinct taps.
/// Using an ordinary producer instead forfeits at least the one unit withheld
/// from the pair, so it cannot increase the bound. Ignore partner restrictions.
fn paired_taps(paired: u128, spare: u128) -> u128 {
    paired.min((paired + spare) / 2)
}

/// A negative bound only. A successful payment still needs a checked
/// allocation that meets every enclosing cost.
fn tap_deficit(bounds: &TapBounds) -> bool {
    match *bounds {
        TapBounds::Filters {
            quantity,
            free,
            required,
            spell_total,
            conversion_limit,
            committed_inputs,
        } => {
            // Each missing symbol needs a separate conversion. A tap filter
            // spends one input and a repeatable filter loses at least one net.
            // Locked outputs have already been credited against the colors.
            let missing = required
                .into_iter()
                .zip(free)
                .map(|(need, free)| u128::from(need).saturating_sub(free))
                .sum::<u128>();
            let conversions = committed_inputs + missing;
            conversions > conversion_limit || quantity < spell_total + conversions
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
    color_deficits(required.map(u64::from), required_mask, fixed, flexible)
        .next()
        .is_none()
}

/// The largest shortfall over the nonempty subsets of the six mana types
/// is the number of colored pips that no assignment of these sources covers.
fn color_deficits(
    required: [u64; 6],
    required_mask: u8,
    fixed: [u128; 6],
    flexible: &[u128; 64],
) -> impl Iterator<Item = (u8, u128)> + '_ {
    std::iter::successors(Some(required_mask), move |&mask| {
        mask.checked_sub(1).map(|next| next & required_mask)
    })
    .take_while(|&mask| mask != 0)
    .filter_map(move |subset| {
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
        (capacity < demand).then(|| (subset, demand - capacity))
    })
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
    let spare = std::array::from_fn(|i| {
        let available = pool[i] - u128::from(colored[i]);
        available.min(u128::from(generic)) as u64
    });
    rustmage_core::cards::visit_mana_splits(spare, generic, |extra| {
        emit(std::array::from_fn(|i| u64::from(colored[i]) + extra[i]))
    })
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
        // A deficit cannot exceed its u32 requirement.
        u128::from(required[i]).saturating_sub(pool[i]) as u64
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
