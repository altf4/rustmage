//! Simultaneous optional scry decisions, private looks, and deferred moves.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const SCRY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::MayScryOneEach])],
    ..CardRules::EMPTY
};

fn begin_scry(game: &mut Game, player: Player) {
    let source = spawn(game, player, Card::GrizzlyBears, Zone::Hand);
    cast(game, source, None);
    for _ in 0..4 {
        act(game, Action::Pass);
    }
}

fn bottom(card: CardId) -> Action {
    Action::ArrangeLibrary {
        card,
        destination: LibraryDestination::Bottom,
    }
}

#[test]
fn simultaneous_scry_defers_both_moves_until_after_both_arrangements() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SCRY)]);
    for active in [Player::P0, Player::P1] {
        let other = active.other();
        let mut game = scenario(active);
        let first = put(&mut game, active, "Island", Zone::Library);
        let second = put(&mut game, other, "Mountain", Zone::Library);
        let accept = Action::ChooseOptional { accept: true };
        begin_scry(&mut game, active);
        assert_eq!(game.actor(), Some(active));
        act(&mut game, accept.clone());
        assert_eq!(game.actor(), Some(other));
        assert!(game.observe(active).known_library_top[active.index()].is_none());
        act(&mut game, accept.clone());
        assert_eq!(game.actor(), Some(active));
        for (viewer, expected) in [(active, first), (other, second)] {
            let knowledge = game.observe(viewer).known_library_top;
            assert_eq!(
                knowledge[viewer.index()].map(|card| card.object.card),
                Some(expected)
            );
            assert!(knowledge[viewer.other().index()].is_none());
        }
        reject(&mut game, bottom(second));
        let before = game.snapshot();
        let mut indexed = game.clone();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == bottom(first))
            .unwrap();
        indexed
            .apply_index(active, indexed.revision(), index)
            .unwrap();
        act(&mut game, bottom(first));
        assert_eq!(indexed.snapshot(), game.snapshot());
        assert_eq!(game.actor(), Some(other));
        let choice = game.observe(other).simultaneous_scry.unwrap();
        assert_eq!(choice.accepted, [Some(true); 2]);
        assert_eq!(
            choice.destinations[active.index()],
            Some(LibraryDestination::Bottom)
        );
        assert_eq!(choice.destinations[other.index()], None);
        assert_eq!(game.top_library_card(active), Some(first));
        assert_eq!(game.top_library_card(other), Some(second));
        assert!(!game.state.players[active.index()].scried_or_surveilled_this_turn);
        assert!(!game.state.players[other.index()].scried_or_surveilled_this_turn);
        assert!(game.observe(other).known_library_top[active.index()].is_none());
        act(&mut game, bottom(second));
        assert_eq!(game.state.players[active.index()].library[0], first);
        assert_eq!(game.state.players[other.index()].library[0], second);
        assert!(game.state.players[active.index()].scried_or_surveilled_this_turn);
        assert!(game.state.players[other.index()].scried_or_surveilled_this_turn);
        game.restore(&before).unwrap();
        assert_eq!(game.snapshot(), before);
    }
}

#[test]
fn optional_scry_can_decline_or_complete_without_an_available_top_card() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SCRY)]);
    let active = Player::P1;
    let other = active.other();
    for accept_active in [false, true] {
        for accept_other in [false, true] {
            let mut game = scenario(active);
            let empty_library = game.state.players[active.index()].library.clone();
            for card in empty_library {
                game.move_object(card, Zone::Graveyard);
            }
            let other_top = put(&mut game, other, "Forest", Zone::Library);
            begin_scry(&mut game, active);
            act(
                &mut game,
                Action::ChooseOptional {
                    accept: accept_active,
                },
            );
            act(
                &mut game,
                Action::ChooseOptional {
                    accept: accept_other,
                },
            );
            if accept_other {
                assert_eq!(game.actor(), Some(other));
                assert!(matches!(game.state.pending, Pending::EffectLibrary { .. }));
                act(
                    &mut game,
                    Action::ArrangeLibrary {
                        card: other_top,
                        destination: LibraryDestination::Top,
                    },
                );
            }
            assert!(game.observe(active).simultaneous_scry.is_none());
            assert_eq!(game.top_library_card(active), None);
            assert_eq!(game.top_library_card(other), Some(other_top));
            assert_eq!(
                game.state.players[active.index()].scried_or_surveilled_this_turn,
                accept_active
            );
            assert_eq!(
                game.state.players[other.index()].scried_or_surveilled_this_turn,
                accept_other
            );
        }
    }
}
