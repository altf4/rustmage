//! Exact assignment of distinct card-type slots to objects.
//!
//! This is a matching primitive only. Callers must separately enforce target
//! identity, zone, ownership and the actual card's targeting rules.

/// Whether each mask can be assigned a distinct set bit. A multi-type object
/// occupies one chosen slot, not every slot it supports. The reassignment step
/// avoids making the answer depend on the order of earlier choices.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn distinct_type_assignment(masks: &[u16]) -> bool {
    if masks.len() > u16::BITS as usize {
        return false;
    }
    let mut owners = [None; 16];
    for index in 0..masks.len() {
        if !augment(index, masks, &mut owners, &mut 0) {
            return false;
        }
    }
    true
}

/// Maximum number of different type slots the available objects can fill.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn maximum_distinct_type_count(masks: &[u16]) -> u32 {
    let mut owners = [None; 16];
    let mut count = 0;
    for index in 0..masks.len() {
        if augment(index, masks, &mut owners, &mut 0) {
            count += 1;
            if count == u16::BITS {
                break;
            }
        }
    }
    count
}

fn augment(index: usize, masks: &[u16], owners: &mut [Option<usize>; 16], seen: &mut u16) -> bool {
    let mut available = masks[index] & !*seen;
    while available != 0 {
        let bit = available.trailing_zeros() as usize;
        let flag = 1u16 << bit;
        available &= !flag;
        *seen |= flag;
        if owners[bit].is_none_or(|old| augment(old, masks, owners, seen)) {
            owners[bit] = Some(index);
            return true;
        }
    }
    false
}
