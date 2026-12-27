//! Shared Core Set 2019 black and red rules.
use rustmage_core::{cards::*, engine::*};

#[test]
fn gold_corpse_and_phylactery_use_distinct_named_counter_storage_and_actions() {
    let kinds = [
        CounterKind::Gold,
        CounterKind::Corpse,
        CounterKind::Phylactery,
    ];
    let mut counters = Counters::of(CounterKind::Hit, 1);
    for (index, kind) in kinds.into_iter().enumerate() {
        counters.add(kind, index as u64 + 2);
        let action = Action::ChooseTargetCounterKindToPut { counter: kind };
        let wire = serde_json::to_value(&action).unwrap();
        assert_eq!(serde_json::from_value::<Action>(wire).unwrap(), action);
        assert!(kind.is_named());
    }
    let wire = serde_json::to_value(&counters).unwrap();
    assert_eq!(
        wire["named"],
        serde_json::json!([["Hit", 1], ["Gold", 2], ["Corpse", 3], ["Phylactery", 4]])
    );
    assert_eq!(serde_json::from_value::<Counters>(wire).unwrap(), counters);
}
