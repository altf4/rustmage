use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const ARLINN: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::ControlledCreatureSubtypeEntryCounters {
                subtypes: &["Wolf", "Werewolf"],
                kind: CounterKind::PlusOne,
                amount: 1,
            },
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn wolves_and_werewolves_form_one_prospective_creature_entry_group_per_provider() {
    let provider = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &ARLINN)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let first = spawn(&mut game, player, provider, Zone::Battlefield);
        spawn(&mut game, player, provider, Zone::Battlefield);
        spawn(&mut game, player.other(), provider, Zone::Battlefield);
        let ordinary = put(&mut game, player, "Bear Cub", Zone::Hand);
        cast(&mut game, ordinary, None);
        settle(&mut game);
        assert_eq!(game.counter_count(ordinary, CounterKind::PlusOne), 0);
        let pretender = put(&mut game, player, "Bloodline Pretender", Zone::Hand);
        cast(&mut game, pretender, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        choose(
            &mut game,
            |action| matches!(action, Action::ChooseEntryValue { value: EntryChoiceValue::CreatureType(kind) } if kind.name() == "Elf"),
        );
        settle(&mut game);
        assert!(game.has_subtype(pretender, "Wolf") && game.has_subtype(pretender, "Werewolf"));
        assert_eq!(game.counter_count(pretender, CounterKind::PlusOne), 2);
        game.move_object(first, Zone::Graveyard);
        let wolf = put(&mut game, player, "Ferocious Pup", Zone::Hand);
        cast(&mut game, wolf, None);
        settle(&mut game);
        assert_eq!(game.counter_count(wolf, CounterKind::PlusOne), 1);
        let werewolf = put(
            &mut game,
            player,
            "Kessig Naturalist // Lord of the Ulvenwald",
            Zone::Hand,
        );
        cast(&mut game, werewolf, None);
        settle(&mut game);
        assert!(game.has_subtype(werewolf, "Werewolf"));
        assert!(!game.has_subtype(werewolf, "Wolf"));
        assert_eq!(game.counter_count(werewolf, CounterKind::PlusOne), 1);
    }
}
