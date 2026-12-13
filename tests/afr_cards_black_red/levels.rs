use crate::{replay_observed_choice, support::*};
use rustmage_core::{
    cards::{Card, Counters, Keywords},
    engine::*,
};

fn level(class: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card: class,
        ability,
        counter_payment: Counters::default(),
    }
}

#[test]
fn the_second_warlock_level_opens_one_private_three_card_choice() {
    const WARLOCK_CLASS: Card = Card::from_catalogue_id(8545);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let class = spawn(&mut game, player, WARLOCK_CLASS, Zone::Battlefield);
        let outside = put(&mut game, player, "Swamp", Zone::Library);
        let looked = ["Mountain", "Grizzly Bears", "Island"]
            .map(|name| put(&mut game, player, name, Zone::Library));
        game.state.players[player.index()].mana = [0, 0, 1, 0, 0, 0];
        reject(&mut game, level(class, 0));
        game.state.players[player.index()].mana[5] = 1;
        act(&mut game, level(class, 0));
        let request = game.observe(player).payment_request.unwrap();
        assert_eq!((request.required, request.generic), ([0, 0, 1, 0, 0, 0], 1));
        pay(&mut game);
        assert_eq!(
            game.observe(player.other())
                .objects
                .iter()
                .find(|o| o.id == class)
                .unwrap()
                .class_level,
            Some(1)
        );
        for _ in 0..6 {
            if game.observe(player).library_selection.is_some() {
                break;
            }
            assert!(!game.observe(player).stack.is_empty());
            act(&mut game, Action::Pass);
        }
        let view = game.observe(player);
        let selection = view.library_selection.unwrap();
        assert_eq!(selection.minimum, 1);
        assert_eq!(selection.maximum, 1);
        let mut candidates: Vec<_> = selection.candidates.iter().map(|r| r.card).collect();
        candidates.sort_unstable();
        assert_eq!(candidates, looked);
        assert!(game.observe(player.other()).library_selection.is_none());
        reject(&mut game, Action::SelectLibrary { card: outside });
        replay_observed_choice(&mut game, Action::SelectLibrary { card: looked[1] });
        if game
            .legal_actions()
            .contains(&Action::FinishLibrarySelection)
        {
            act(&mut game, Action::FinishLibrarySelection);
        }
        settle(&mut game);
        let own = game.observe(player);
        let other = game.observe(player.other());
        assert_eq!(
            own.objects
                .iter()
                .find(|o| o.id == class)
                .unwrap()
                .class_level,
            Some(2)
        );
        assert_eq!(
            own.objects.iter().find(|o| o.id == looked[1]).unwrap().zone,
            Zone::Hand
        );
        assert!(other.objects.iter().all(|o| o.id != looked[1]));
        for id in [looked[0], looked[2]] {
            assert_eq!(
                other.objects.iter().find(|o| o.id == id).unwrap().zone,
                Zone::Graveyard
            );
        }
    }
}

#[test]
fn class_levels_are_ordered_sorcery_activations_and_the_final_grant_tracks_the_controller() {
    const BARBARIAN_CLASS: Card = Card::from_catalogue_id(8551);
    let player = Player::P1;
    let mut game = scenario(player);
    let class = spawn(&mut game, player, BARBARIAN_CLASS, Zone::Battlefield);
    let own = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let opposing = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    game.state.players[player.index()].mana = [0, 0, 0, 2, 0, 3];
    game.state.step = Step::End;
    reject(&mut game, level(class, 0));
    game.state.step = Step::Main2;
    reject(&mut game, level(class, 1));
    for (ability, generic) in [(0, 1), (1, 2)] {
        act(&mut game, level(class, ability));
        let request = game.observe(player).payment_request.unwrap();
        assert_eq!(
            (request.required, request.generic),
            ([0, 0, 0, 1, 0, 0], generic)
        );
        let mut payment = [0; 6];
        payment[3] = 1;
        payment[5] = generic;
        replay_observed_choice(&mut game, Action::PayCosts { payment });
        settle(&mut game);
        let view = game.observe(player.other());
        assert_eq!(
            view.objects
                .iter()
                .find(|o| o.id == class)
                .unwrap()
                .class_level,
            Some(ability as u8 + 2)
        );
        assert_eq!(
            view.objects
                .iter()
                .find(|o| o.id == own)
                .unwrap()
                .keywords
                .contains(Keywords::HASTE),
            ability == 1
        );
        assert!(
            !view
                .objects
                .iter()
                .find(|o| o.id == opposing)
                .unwrap()
                .keywords
                .contains(Keywords::HASTE)
        );
    }
}
