use crate::support::*;
use rustmage_core::{
    CardName,
    cards::{authored::CardRules, *},
    engine::*,
};

const REVEAL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseCardName { nonland: true },
            Instruction::RevealNamedTopToHandOthersToGraveyard(4),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn the_public_named_reveal_moves_all_exact_matches_and_only_the_top_four_cards() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &REVEAL)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let hidden = put(&mut game, player, "Candy Trail", Zone::Library);
        let land = put(&mut game, player, "Forest", Zone::Library);
        let first = put(&mut game, player, "Bear Cub", Zone::Library);
        let wrong = put(&mut game, player, "Opt", Zone::Library);
        let second = put(&mut game, player, "Bear Cub", Zone::Library);
        let spell = spawn(&mut game, player, Card::Divination, Zone::Hand);
        cast(&mut game, spell, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let choose = |name| Action::ChooseEntryValue {
            value: EntryChoiceValue::CardName(CardName::from_name(name).unwrap()),
        };
        reject(&mut game, choose("Forest"));
        let pick = choose("Bear Cub");
        let index = game
            .legal_actions()
            .iter()
            .position(|a| a == &pick)
            .unwrap();
        let snapshot = game.snapshot();
        let mut branch = game.clone();
        branch
            .apply_index(player, branch.revision(), index)
            .unwrap();
        act(&mut game, pick);
        assert_eq!(branch.snapshot(), game.snapshot());
        assert_eq!(game.top_library_card(player), Some(hidden));
        let other = game.observe(player.other());
        assert_eq!(other.zone_reveals.len(), 4);
        for object in [first, second] {
            assert_eq!(game.object_view(object).zone, Zone::Hand);
            assert!(other.known_hand.contains(&game.object_ref(object)));
        }
        for object in [land, wrong] {
            assert_eq!(game.object_view(object).zone, Zone::Graveyard);
        }
        assert!(other.known_library_top[player.index()].is_none());
        branch.restore(&snapshot).unwrap();
        assert_eq!(branch.snapshot(), snapshot);
    }
}
