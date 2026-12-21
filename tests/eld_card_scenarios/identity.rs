//! Physical identities and their spell faces share a single deck slot.
use rustmage_core::cards::Card;
use serde_json::Value;
use std::collections::BTreeSet;

#[test]
fn all_paper_printings_resolve_to_one_physical_identity_per_oracle_id() {
    let set: Value = serde_json::from_str(include_str!("../../data/sets/eld.json")).unwrap();
    let mut numbers = BTreeSet::new();
    let mut cards = BTreeSet::new();
    let mut insets = BTreeSet::new();
    for row in set["cards"].as_array().unwrap() {
        let full = row["name"].as_str().unwrap();
        let id = row["oracle_id"].as_str().unwrap();
        let card = Card::from_name(full).unwrap_or_else(|| panic!("missing {full}"));
        assert_eq!(card.info().oracle_id, Some(id));
        assert!(cards.insert(card.index()), "duplicate {full}");
        for number in row["printings"].as_array().unwrap() {
            assert!(
                numbers.insert(number.as_str().unwrap()),
                "reused printing {number}"
            );
        }
        if let Some((front, spell)) = full.split_once(" // ") {
            assert_eq!(Card::from_name(front), Some(card));
            assert_eq!(card.name(), front);
            let inset = Card::from_name(spell).unwrap_or_else(|| panic!("missing {spell}"));
            assert!(insets.insert(inset.index()));
            assert_eq!(inset.info().oracle_id, Some(id));
            assert!(inset.has_subtype("Adventure"));
            assert!(!inset.is_standard_legal());
            assert!(card.is_creature());
            assert_eq!(card.is_supported(), inset.is_supported());
        } else {
            assert_eq!(card.name(), full);
        }
    }
    assert!(cards.is_disjoint(&insets));
    assert_eq!((numbers.len(), cards.len(), insets.len()), (397, 285, 30));
}
