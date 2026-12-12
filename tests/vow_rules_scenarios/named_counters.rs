use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

#[test]
fn crimson_vow_counters_remain_distinct_through_observation_copy_and_restore() {
    let player = Player::P0;
    let mut game = scenario(player);
    let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let baseline = game.snapshot();
    for (index, kind) in [
        CounterKind::Judgment,
        CounterKind::Invitation,
        CounterKind::Omen,
        CounterKind::Slime,
        CounterKind::Bloodline,
        CounterKind::Croak,
        CounterKind::Suspect,
    ]
    .into_iter()
    .enumerate()
    {
        let amount = index as u64 + 1;
        assert!(CounterKind::ALL.contains(&kind));
        game.add_counter(creature, kind, amount);
        let view = game.object_view(creature);
        let encoded = serde_json::to_value(&view.counters).unwrap();
        let decoded: Counters = serde_json::from_value(encoded).unwrap();
        assert_eq!(decoded.get(kind), amount);
        assert_eq!(decoded, view.counters);
    }
    let branch = game.clone();
    game.restore(&baseline).unwrap();
    assert_eq!(game.object_view(creature).counters, Counters::default());
    assert_eq!(
        branch
            .object_view(creature)
            .counters
            .get(CounterKind::Suspect),
        7
    );
}
