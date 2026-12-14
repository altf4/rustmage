//! The ability's controller looks at another player's card without performing a mill.
use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const PLAYER: TargetPlan = one(TargetRule::Player {
    opponent_only: false,
});
const LOOK: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: PLAYER,
        program: &[
            Instruction::LookAtTargetLibraryTopMayPutInGraveyard,
            Instruction::DrawScaled(
                PlayerSet::Controller,
                AmountValue::MilledCardsOfColor(ChoiceColor::Blue),
            ),
        ],
    }],
    ..CardRules::EMPTY
};
const MILL: CardRules = CardRules {
    effect: Effect::Spell(
        PLAYER,
        &[
            Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(1)),
            Instruction::DrawScaled(
                PlayerSet::Controller,
                AmountValue::MilledCardsOfColor(ChoiceColor::Blue),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
fn attempt(game: &mut Game, controller: Player, owner: Player) {
    let source = put(game, controller, "Grizzly Bears", Zone::Hand);
    cast(game, source, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
    act(
        game,
        Action::ChooseTarget {
            target: Target::Player(owner),
        },
    );
    act(game, Action::Pass);
    act(game, Action::Pass);
}
fn known(game: &Game, viewer: Player, owner: Player) -> Option<ObjectRef> {
    game.observe(viewer).known_library_top[owner.index()].map(|card| card.object)
}
fn public_count(game: &Game, owner: Player, zone: Zone) -> usize {
    game.state
        .objects
        .iter()
        .filter(|o| o.owner == owner && o.zone == zone)
        .count()
}
#[test]
fn target_owns_the_library_but_the_controller_owns_the_private_choice_and_its_memory() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Grizzly Bears").unwrap(), &LOOK)]);
    for actor in [Player::P0, Player::P1] {
        for owner in [actor, actor.other()] {
            let mut g = scenario(actor);
            let under = put(&mut g, owner, "Hill Giant", Zone::Library);
            let card = put(&mut g, owner, "Opt", Zone::Library);
            let top = g.object_ref(card);
            attempt(&mut g, actor, owner);
            assert_eq!(g.actor(), Some(actor));
            assert_eq!(
                g.observe(actor).library_selection.unwrap().candidates,
                vec![top]
            );
            assert!(g.observe(actor.other()).library_selection.is_none());
            let observed = if actor == owner {
                top
            } else {
                RevealedLibraryCard::FACE_ONLY
            };
            assert_eq!(g.visible_library_top(actor, owner), Some(top));
            assert_eq!(known(&g, actor, owner), Some(observed));
            assert_eq!(known(&g, actor.other(), owner), None);
            reject(&mut g, Action::SelectLibrary { card: under });
            let checkpoint = g.snapshot();
            let mut kept = g.clone();
            act(&mut kept, Action::FinishLibrarySelection);
            settle(&mut kept);
            assert_eq!(kept.visible_library_top(actor, owner), Some(top));
            assert_eq!(known(&kept, actor, owner), Some(observed));
            assert_eq!(
                kept.observe(actor).known_library_top[owner.index()]
                    .unwrap()
                    .card,
                kept.object_view(card).card
            );
            assert_eq!(kept.visible_library_top(actor.other(), owner), None);
            assert_eq!(known(&kept, actor.other(), owner), None);
            assert_eq!(kept.object_view(card).zone, Zone::Library);
            let action = Action::SelectLibrary { card };
            let index = g.legal_actions().iter().position(|a| a == &action).unwrap();
            let mut indexed = g.clone();
            indexed.apply_index(actor, g.revision(), index).unwrap();
            act(&mut g, action);
            assert_eq!(g.snapshot(), indexed.snapshot());
            act(&mut g, Action::FinishLibrarySelection);
            settle(&mut g);
            assert_eq!(g.object_view(card).zone, Zone::Graveyard);
            assert_eq!(g.state.players[owner.index()].library.last(), Some(&under));
            assert_eq!(known(&g, actor, owner), None);
            assert_eq!(g.state.players[actor.index()].cards_drawn_this_turn, 0);
            indexed.restore(&checkpoint).unwrap();
            assert_eq!(
                indexed.observe(actor).library_selection.unwrap().candidates,
                vec![top]
            );
        }
    }
}
#[test]
fn an_empty_target_library_skips_the_choice_and_a_replaced_top_cannot_be_selected_or_committed() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Grizzly Bears").unwrap(), &LOOK)]);
    let p = Player::P1;
    let q = p.other();
    let mut g = scenario(p);
    let empty = g.state.players[q.index()].library.clone();
    for id in empty {
        g.move_object(id, Zone::Exile);
    }
    attempt(&mut g, p, q);
    settle(&mut g);
    assert!(g.observe(p).library_selection.is_none());
    let card = put(&mut g, q, "Opt", Zone::Library);
    attempt(&mut g, p, q);
    let previous = g.object_ref(card);
    for selected in [false, true] {
        let mut branch = g.clone();
        if selected {
            act(&mut branch, Action::SelectLibrary { card });
        }
        branch.move_object(card, Zone::Exile);
        branch.move_object(card, Zone::Library);
        assert_ne!(branch.object_ref(card), previous);
        let view = branch.observe(p).library_selection.unwrap();
        assert!(
            view.candidates.is_empty() && view.remaining.is_empty() && view.selected.is_empty()
        );
        reject(&mut branch, Action::SelectLibrary { card });
        act(&mut branch, Action::FinishLibrarySelection);
        settle(&mut branch);
        assert_eq!(branch.object_view(card).zone, Zone::Library);
        assert_eq!(known(&branch, p, q), None);
    }
}
#[test]
fn a_genuine_mill_gets_four_extra_cards_and_a_blue_mill_receipt_while_the_direct_move_gets_neither()
{
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Grizzly Bears").unwrap(), &LOOK),
        (Card::Divination, &MILL),
    ]);
    let p = Player::P0;
    let q = p.other();
    let mut look = scenario(p);
    put(&mut look, p, "The Water Crystal", Zone::Battlefield);
    let blue = put(&mut look, q, "Opt", Zone::Library);
    let mut mill = look.clone();
    attempt(&mut look, p, q);
    act(&mut look, Action::SelectLibrary { card: blue });
    act(&mut look, Action::FinishLibrarySelection);
    settle(&mut look);
    assert_eq!(
        (
            public_count(&look, q, Zone::Graveyard),
            look.state.players[p.index()].cards_drawn_this_turn
        ),
        (1, 0)
    );
    let spell = put(&mut mill, p, "Divination", Zone::Hand);
    cast(&mut mill, spell, Some(Target::Player(q)));
    settle(&mut mill);
    assert_eq!(
        (
            public_count(&mill, q, Zone::Graveyard),
            mill.state.players[p.index()].cards_drawn_this_turn
        ),
        (5, 1)
    );
}
