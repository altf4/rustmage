//! Publicly revealed cards can be reordered without making the new top public.
use crate::support::*;
use rustmage_core::{cards::*, engine::*, rng::Rng};

fn private_scry_top(player: Player, lower: Option<&str>) -> (Game, CardId, Option<CardId>) {
    let mut game = scenario(player);
    while let Some(card) = game.top_library_card(player) {
        game.move_object(card, Zone::Exile);
    }
    let lower = lower.map(|name| put(&mut game, player, name, Zone::Library));
    let old_top = put(&mut game, player, "Shock", Zone::Library);
    let temple = put(&mut game, player, "Temple of Mystery", Zone::Hand);
    act(&mut game, Action::PlayLand { card: temple });
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: old_top,
            destination: LibraryDestination::Top,
        },
    );
    let own = game.observe(player).known_library_top[player.index()].unwrap();
    assert_eq!(own.object, game.object_ref(old_top));
    assert!(game.observe(player.other()).known_library_top[player.index()].is_none());
    (game, old_top, lower)
}

fn announce_awakening(game: &mut Game, player: Player, value: u32) {
    let awakening = put(game, player, "Animist's Awakening", Zone::Hand);
    act(game, Action::AnnounceCast { card: awakening });
    act(game, Action::ChooseX { value });
    pay(game);
    act(game, Action::Pass);
}

#[test]
fn animists_random_bottom_conceals_both_permutations_after_a_private_scry() {
    for player in [Player::P0, Player::P1] {
        let (mut game, old_top, lower) = private_scry_top(player, Some("Opt"));
        let lower = lower.unwrap();
        announce_awakening(&mut game, player, 2);
        for (seed, expected_top) in [(0, old_top), (2, lower)] {
            let mut raw = game.clone();
            raw.state.rng = Rng(seed);
            let checkpoint = raw.snapshot();
            let mut indexed = raw.clone();
            let pass = Action::Pass;
            let index = raw
                .legal_actions()
                .iter()
                .position(|action| *action == pass)
                .unwrap();
            indexed
                .apply_index(raw.actor().unwrap(), raw.revision(), index)
                .unwrap();
            act(&mut raw, pass.clone());
            assert_eq!(raw.snapshot(), indexed.snapshot());
            indexed.restore(&checkpoint).unwrap();
            act(&mut indexed, pass);
            assert_eq!(raw.snapshot(), indexed.snapshot());
            assert_eq!(raw.top_library_card(player), Some(expected_top));

            for viewer in [player, player.other()] {
                let view = raw.observe(viewer);
                let reveals: Vec<_> = view.zone_reveals.iter().map(|event| event.card).collect();
                assert_eq!(
                    reveals,
                    [raw.object_view(old_top).card, raw.object_view(lower).card]
                );
                assert!(
                    view.known_library_top[player.index()].is_none(),
                    "{viewer:?} learned if seed {seed} kept the original top"
                );
            }
        }
    }
}

#[test]
fn animists_bottom_preserves_an_unmoved_witness_and_reveals_a_deducible_singleton() {
    let player = Player::P0;
    let opponent = player.other();
    let (mut untouched, top, _) = private_scry_top(player, Some("Opt"));
    announce_awakening(&mut untouched, player, 0);
    act(&mut untouched, Action::Pass);
    assert_eq!(
        untouched.observe(player).known_library_top[player.index()]
            .unwrap()
            .object,
        untouched.object_ref(top)
    );
    assert!(untouched.observe(opponent).known_library_top[player.index()].is_none());

    let (mut singleton, top, _) = private_scry_top(player, None);
    let prior = singleton.object_ref(top);
    let rng = singleton.state.rng;
    announce_awakening(&mut singleton, player, 1);
    act(&mut singleton, Action::Pass);
    assert_eq!(singleton.state.rng, rng);
    let own = singleton.observe(player).known_library_top[player.index()].unwrap();
    assert_eq!(own.object, prior);
    let known = singleton.observe(opponent).known_library_top[player.index()].unwrap();
    assert_eq!(known.object, RevealedLibraryCard::FACE_ONLY);
    assert_eq!(known.card, own.card);
}
