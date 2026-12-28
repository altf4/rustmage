//! Projected and whole-board stat reads share only their own hand quantities.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const HAND_SCALE: StatExpr = StatExpr {
    value: StatValue::ControllerHandSize,
    multiplier: 1,
    offset: 0,
};
const HAND_STATS: DynamicStats = DynamicStats {
    power: Some(HAND_SCALE),
    toughness: Some(HAND_SCALE),
};
const HAND_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(0, HAND_STATS)],
    }],
    extras: &CardExtras {
        dynamic_stats: Some(HAND_STATS),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn triumph_shares_one_exact_hand_count_across_hand_scaled_creatures() {
    let definition = Card::from_name("Territorial Maro").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &HAND_CREATURE)]);
    let player = Player::P0;
    let opponent = player.other();
    let target = |card| Action::ChooseTarget {
        target: Target::Card(card),
    };
    for (width, unrelated) in [(8, 96), (64, 224)] {
        let mut game = scenario(player);
        let first = spawn(&mut game, player, definition, Zone::Hand);
        let triumph = put(&mut game, player, "Triumph of Gerrard", Zone::Hand);
        for _ in 0..3 {
            put(&mut game, player, "Forest", Zone::Hand);
        }
        put(&mut game, opponent, "Island", Zone::Hand);
        cast(&mut game, first, None);
        settle(&mut game);
        assert_eq!(game.object_view(first).power, 4);
        assert_eq!(game.object_view(first).toughness, 4);

        for _ in 0..unrelated {
            put(&mut game, opponent, "Forest", Zone::Library);
        }
        let other: Vec<_> = (1..width)
            .map(|_| spawn(&mut game, player, definition, Zone::Battlefield))
            .collect();
        let last = *other.last().unwrap();
        let lower = other[0];
        game.add_counter(first, CounterKind::PlusOne, 1);
        game.add_counter(last, CounterKind::PlusOne, 1);

        let source = game.object_ref(first);
        assert_eq!(
            game.stat_value(StatValue::ControllerHandSize, source, player),
            4
        );
        let cast_world = game
            .cast_departure(game.object_ref(triumph), player)
            .unwrap();
        assert_eq!(
            game.stat_value_in_world(&cast_world, StatValue::ControllerHandSize, source, player),
            3
        );
        assert_eq!(
            game.stat_value_in_world(&cast_world, StatValue::OpponentHandSize, source, player),
            1
        );
        assert_eq!(
            game.stat_value(StatValue::ControllerHandSize, source, player),
            4
        );

        cast(&mut game, triumph, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        Game::take_hand_count_rows();
        let menu = game.legal_actions();
        assert_eq!(
            Game::take_hand_count_rows(),
            game.state.objects.len(),
            "{width} creatures should share one hand walk"
        );
        assert_eq!(
            menu.into_iter()
                .filter(|action| matches!(action, Action::ChooseTarget { .. }))
                .collect::<Vec<_>>(),
            [target(first), target(last)]
        );
        assert_eq!(game.object_view(lower).power, 3);
        assert_eq!(game.object_view(first).toughness, 4);
        reject(&mut game, target(lower));
        act(&mut game, target(last));
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        settle(&mut game);
        assert_eq!(game.counter_count(first, CounterKind::PlusOne), 1);
        assert_eq!(game.counter_count(last, CounterKind::PlusOne), 2);
    }
}
