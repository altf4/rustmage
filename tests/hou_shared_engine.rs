//! Shared rule scenarios for Hour of Devastation.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::authored::{CardExtras, CardRules},
    cards::*,
    engine::*,
};

const OWN_GRAVEYARD: CountFilter = CountFilter {
    zone: CountZone::Graveyard,
    relation: 0,
    kind: 0,
    exclude: 0,
    subtype: None,
    basic: false,
    other: false,
    cards_only: true,
};
const GRAVEYARD_SIZE: StatExpr = StatExpr {
    value: StatValue::Count(OWN_GRAVEYARD),
    multiplier: 1,
    offset: 0,
};
const GRAVEYARD_CREATURE_STATS: DynamicStats = DynamicStats {
    power: Some(GRAVEYARD_SIZE),
    toughness: Some(GRAVEYARD_SIZE),
};
const GRAVEYARD_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(
            0,
            GRAVEYARD_CREATURE_STATS,
        )],
    }],
    extras: &CardExtras {
        dynamic_stats: Some(GRAVEYARD_CREATURE_STATS),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn board_observation_shares_graveyard_count_across_creatures_and_both_axes() {
    let player = Player::P0;
    let creature = Card::from_name("Grizzly Bears").unwrap();
    let _fixture = fixture_rules::activate(&[(creature, &GRAVEYARD_CREATURE)]);
    let mut game = scenario(player);
    let owned: Vec<_> = (0..8)
        .map(|_| put(&mut game, player, "Island", Zone::Graveyard))
        .collect();
    for _ in 0..5 {
        put(&mut game, player.other(), "Opt", Zone::Graveyard);
    }
    let observers: Vec<_> = (0..64)
        .map(|index| {
            let owner = if index < 48 { player } else { player.other() };
            (spawn(&mut game, owner, creature, Zone::Battlefield), owner)
        })
        .collect();
    let arena_rows = game.state.objects.len();
    let assert_observation = |game: &Game, own_size: i128| {
        Game::take_graveyard_count_rows();
        let observed = game.observe(player);
        for (id, owner) in &observers {
            let actual = observed.objects.iter().find(|row| row.id == *id).unwrap();
            let expected = if *owner == player { own_size } else { 5 };
            assert_eq!((actual.power, actual.toughness), (expected, expected));
        }
        let work = Game::take_graveyard_count_rows();
        assert_eq!(
            work,
            2 * arena_rows,
            "one graveyard walk per player, got {work}"
        );
    };
    assert_observation(&game, 8);
    game.move_object(owned[0], Zone::Exile);
    assert_observation(&game, 7);
}
