use crate::{support::*, until};
use rustmage_core::{cards::*, engine::*};

fn cast_demon(game: &mut Game, controller: Player) {
    let demon = put(game, controller, "Burning-Rune Demon", Zone::Hand);
    cast(game, demon, None);
    until(game, |g| {
        g.legal_actions()
            .contains(&Action::ChooseOptional { accept: true })
    });
    assert_eq!(stats(game, demon), (6, 6));
    assert!(game.object_view(demon).keywords.contains(Keywords::FLYING));
}

#[test]
fn the_opponent_chooses_which_of_the_demons_two_revealed_cards_goes_to_hand() {
    let p = Player::P1;
    let q = p.other();
    let mut game = scenario(p);
    let self_named = put(&mut game, p, "Burning-Rune Demon", Zone::Library);
    let first = put(&mut game, p, "Swamp", Zone::Library);
    let duplicate = put(&mut game, p, "Swamp", Zone::Library);
    let second = put(&mut game, p, "Murder", Zone::Library);
    cast_demon(&mut game, p);

    act(&mut game, Action::ChooseOptional { accept: true });
    reject(&mut game, Action::ChooseSearch { card: self_named });
    act(&mut game, Action::ChooseSearch { card: first });
    reject(&mut game, Action::ChooseSearch { card: duplicate });
    act(&mut game, Action::ChooseSearch { card: second });
    assert!(game.observe(q).search_choice.is_none());
    assert!(game.observe(q).zone_reveals.is_empty());
    let mut shuffled_remainder: Vec<_> = game.state.players[p.index()]
        .library
        .iter()
        .copied()
        .filter(|id| ![first, second].contains(id))
        .collect();
    let mut expected_rng = game.state.rng;
    expected_rng.shuffle(&mut shuffled_remainder);

    act(&mut game, Action::FinishSearch);
    assert_eq!(game.actor(), Some(q));
    for viewer in [p, q] {
        let view = game.observe(viewer);
        assert_eq!(view.zone_reveals.len(), 2);
        let revealed: Vec<_> = view
            .search_distribution
            .unwrap()
            .candidates
            .iter()
            .map(|o| o.id)
            .collect();
        assert_eq!(revealed, [first, second]);
    }
    let wrong = game.object_ref(duplicate);
    reject(&mut game, Action::ChooseSearchHand { object: wrong });
    for (hand, graveyard) in [(first, second), (second, first)] {
        let mut branch = game.clone();
        let exact = branch.object_ref(hand);
        act(&mut branch, Action::ChooseSearchHand { object: exact });
        settle(&mut branch);
        assert_eq!(branch.object_view(hand).zone, Zone::Hand);
        assert_eq!(branch.object_view(graveyard).zone, Zone::Graveyard);
        assert!(
            branch
                .observe(q)
                .known_hand
                .contains(&branch.object_ref(hand))
        );
        assert_eq!(
            branch.state.players[p.index()].library.as_slice(),
            shuffled_remainder
        );
        assert_eq!(branch.state.rng, expected_rng);
    }
}

#[test]
fn declining_the_demon_preserves_the_library_and_finding_one_puts_it_in_hand() {
    let p = Player::P0;
    let mut game = scenario(p);
    let single = put(&mut game, p, "Draugr Thought-Thief", Zone::Library);
    cast_demon(&mut game, p);
    let order = game.state.players[p.index()].library.clone();
    let rng = game.state.rng;

    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    settle(&mut declined);
    assert_eq!(declined.state.players[p.index()].library, order);
    assert_eq!(declined.state.rng, rng);
    for found in [false, true] {
        let mut branch = game.clone();
        act(&mut branch, Action::ChooseOptional { accept: true });
        if found {
            act(&mut branch, Action::ChooseSearch { card: single });
        }
        act(&mut branch, Action::FinishSearch);
        settle(&mut branch);
        assert!(branch.observe(p.other()).search_distribution.is_none());
        let mut expected = order.clone();
        if found {
            expected.retain(|&id| id != single);
        }
        let mut expected_rng = rng;
        expected_rng.shuffle(&mut expected);
        assert_eq!(branch.state.players[p.index()].library, expected);
        assert_eq!(branch.state.rng, expected_rng);
        assert_eq!(
            branch.object_view(single).zone,
            if found { Zone::Hand } else { Zone::Library }
        );
    }
}
