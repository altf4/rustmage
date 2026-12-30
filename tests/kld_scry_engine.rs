//! Simultaneous optional scry decisions, private looks, and deferred moves.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const SCRY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may_for(PlayerSet::Active, 1),
        Instruction::ArrangeLibrary {
            player: PlayerSet::Active,
            operation: LibraryArrangement::Scry,
            amount: AmountValue::Fixed(1),
        },
        Instruction::may_for(PlayerSet::Nonactive, 1),
        Instruction::ArrangeLibrary {
            player: PlayerSet::Nonactive,
            operation: LibraryArrangement::Scry,
            amount: AmountValue::Fixed(1),
        },
    ])],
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
