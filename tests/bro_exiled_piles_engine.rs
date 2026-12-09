//! Two successive hidden exile piles stay private until one is turned face up.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const PILES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileTopInTwoPiles(3),
            Instruction::LoseLife(PlayerSet::Controller, 3),
        ],
    ),
    ..CardRules::EMPTY
};

fn start(player: Player, count: usize) -> (Game, Vec<CardId>) {
    let mut game = scenario(player);
    while let Some(id) = game.state.players[player.index()].library.last().copied() {
        game.move_object(id, Zone::Hand);
    }
    let cards: Vec<_> = [
        "Island",
        "Mountain",
        "Swamp",
        "Plains",
        "Grizzly Bears",
        "Short Bow",
        "Forest",
    ]
    .into_iter()
    .take(count)
    .rev()
    .map(|name| put(&mut game, player, name, Zone::Library))
    .collect::<Vec<_>>()
    .into_iter()
    .rev()
    .collect();
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(player));
    (game, cards)
}

fn apply_both(game: &mut Game, action: Action) {
    let before = game.snapshot();
    let revision = game.revision();
    let actor = game.actor().unwrap();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(actor, revision, index).unwrap();
    act(game, action);
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&before).unwrap();
    assert_eq!(indexed.snapshot(), before);
}

#[test]
fn partial_and_empty_piles_can_be_revealed_and_given_away() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &PILES)]);
    for player in [Player::P0, Player::P1] {
        for count in [0, 2, 4, 7] {
            let (game, cards) = start(player, count);
            let opp = player.other();
            let first = count.min(3);
            let end = count.min(6);
            let known = game
                .observe(player)
                .library_piles
                .unwrap()
                .concealed_piles
                .unwrap();
            assert_eq!(
                known[0].iter().map(|o| o.id).collect::<Vec<_>>(),
                cards[..first]
            );
            assert_eq!(
                known[1].iter().map(|o| o.id).collect::<Vec<_>>(),
                cards[first..end]
            );
            let observer = game.observe(opp);
            let view = observer.library_piles.unwrap();
            assert_eq!(view.concealed_pile_sizes, Some([first, end - first]));
            assert!(
                view.concealed_piles.is_none()
                    && view.face_down.is_none()
                    && view.face_up.is_empty()
            );
            for &id in &cards[..end] {
                assert_eq!(game.object_view(id).zone, Zone::Exile);
                assert!(!observer.objects.iter().any(|o| o.id == id));
            }
            for reveal_first in [true, false] {
                let mut revealed = game.clone();
                let (up, down) = if reveal_first {
                    (&cards[..first], &cards[first..end])
                } else {
                    (&cards[first..end], &cards[..first])
                };
                let pile = if reveal_first {
                    LibraryPile::First
                } else {
                    LibraryPile::Second
                };
                apply_both(&mut revealed, Action::ChooseLibraryPile { pile });
                assert_eq!(revealed.actor(), Some(opp));
                let observer = revealed.observe(opp);
                let view = observer.library_piles.unwrap();
                assert_eq!(view.face_up.iter().map(|o| o.id).collect::<Vec<_>>(), up);
                assert_eq!(view.face_down_count, down.len());
                assert!(view.face_down.is_none());
                assert!(
                    down.iter()
                        .all(|id| !observer.objects.iter().any(|o| o.id == *id))
                );
                for choose_up in [false, true] {
                    let mut result = revealed.clone();
                    let pile = if choose_up {
                        LibraryPile::FaceUp
                    } else {
                        LibraryPile::FaceDown
                    };
                    apply_both(&mut result, Action::ChooseLibraryPile { pile });
                    settle(&mut result);
                    assert_eq!(result.state.players[player.index()].life, 17);
                    let observer = result.observe(opp);
                    for &id in &cards[..end] {
                        let hand = up.contains(&id) == choose_up;
                        assert_eq!(
                            result.object_view(id).zone,
                            if hand { Zone::Hand } else { Zone::Graveyard }
                        );
                        if hand {
                            assert_eq!(
                                observer.known_hand.contains(&result.object_ref(id)),
                                choose_up
                            );
                        }
                    }
                    if count > end {
                        assert_eq!(result.object_view(cards[end]).zone, Zone::Library);
                    }
                }
            }
        }
    }
}
