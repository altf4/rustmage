//! Exact assignment of distinct card-type slots to objects.
//!
//! This is a matching primitive only. Callers must separately enforce target
//! identity, zone, ownership and the actual card's targeting rules.

/// Whether each mask can be assigned a distinct set bit. A multi-type object
/// occupies one chosen slot, not every slot it supports. The reassignment step
/// avoids making the answer depend on the order of earlier choices.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn distinct_type_assignment(masks: &[u16]) -> bool {
    masks.len() <= u16::BITS as usize && maximum_distinct_type_count(masks) as usize == masks.len()
}

/// Maximum number of different type slots the available objects can fill.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn maximum_distinct_type_count(masks: &[u16]) -> u32 {
    super::linear::filled_slots(masks.iter().copied().map(u64::from), u16::BITS as usize) as u32
}
