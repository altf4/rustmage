//! Draw-step event qualification and private knowledge of multiple libraries.

use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const FIRST_OWN_DRAW_STEP_DRAW: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::FirstCardDrawnInOwnDrawStep,
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

const DRAW_AND_LOOK: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Controller, 2),
            Instruction::LookAtLibraryTops(PlayerSet::Each),
        ],
    ),
    ..CardRules::EMPTY
};

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn first_draw_in_own_draw_step_is_independent_of_each_turn_draw_ordinals() {
    let _fixture = fixture_rules::activate(&[(card("Doubling Season"), &FIRST_OWN_DRAW_STEP_DRAW)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let source = put(&mut game, player, "Doubling Season", Zone::Battlefield);
        put(&mut game, opponent, "Doubling Season", Zone::Battlefield);
        let [bonus, ordinary, upkeep] =
            ["Island", "Plains", "Forest"].map(|name| put(&mut game, player, name, Zone::Library));

        game.begin_step(Step::Upkeep);
        game.draw(player);
        assert_eq!(game.object_view(upkeep).zone, Zone::Hand);
        assert!(game.state.pending_triggers.is_empty());
        pass_pair(&mut game);
        assert_eq!(game.state.step, Step::Draw);
        assert_eq!(game.object_view(ordinary).zone, Zone::Hand);
        assert_eq!(game.state.stack.len(), 1);
        let trigger = &game.state.stack[0];
        assert_eq!(trigger.source().unwrap().object, game.object_ref(source));
        assert_eq!(trigger.draw_event.unwrap().ordinal, 2);

        // The opponent's first draw during this draw step isn't their own draw step.
        game.draw(opponent);
        assert!(game.state.pending_triggers.is_empty());
        pass_pair(&mut game);
        assert_eq!(game.object_view(bonus).zone, Zone::Hand);
        assert!(game.state.stack.is_empty());
        assert!(game.state.pending_triggers.is_empty());

        // Each draw step resets the predicate even when it is still the same turn.
        game.begin_step(Step::Draw);
        game.draw(player);
        assert_eq!(game.state.pending_triggers.len(), 1);
        assert_eq!(
            game.state.pending_triggers[0].draw_event.unwrap().ordinal,
            4
        );
    }
}

fn seen_top(game: &Game, viewer: Player, owner: Player) -> Option<ObjectRef> {
    game.observe(viewer).known_library_top[owner.index()].map(|top| top.object)
}

#[test]
fn both_post_draw_tops_are_private_and_survive_owned_replay() {
    let _fixture = fixture_rules::activate(&[(card("Opt"), &DRAW_AND_LOOK)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let [new_top, first, second] =
        ["Island", "Mountain", "Plains"].map(|name| put(&mut game, player, name, Zone::Library));
    let opposing_top = put(&mut game, opponent, "Swamp", Zone::Library);
    let opposing_library = game.state.players[opponent.index()].library.to_vec();
    let spell = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    let before = game.snapshot();
    let actor = game.actor().unwrap();
    let pass = game
        .legal_actions()
        .iter()
        .position(|action| *action == Action::Pass)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(actor, game.revision(), pass).unwrap();
    act(&mut game, Action::Pass);
    assert_eq!(game.snapshot(), indexed.snapshot());

    for branch in [&game, &indexed] {
        assert_eq!(branch.object_view(first).zone, Zone::Hand);
        assert_eq!(branch.object_view(second).zone, Zone::Hand);
        assert_eq!(
            seen_top(branch, player, player),
            Some(branch.object_ref(new_top))
        );
        assert_eq!(
            branch.visible_library_top(player, opponent),
            Some(branch.object_ref(opposing_top))
        );
        let seen = branch.observe(player).known_library_top[opponent.index()].unwrap();
        assert_eq!(
            (seen.object, seen.card),
            (RevealedLibraryCard::FACE_ONLY, Card::Swamp)
        );
        assert_eq!(seen_top(branch, opponent, player), None);
        assert_eq!(seen_top(branch, opponent, opponent), None);
        assert_eq!(
            branch.state.players[opponent.index()].library.as_slice(),
            opposing_library
        );
    }
    game.draw(opponent);
    assert_eq!(seen_top(&game, player, opponent), None);
    assert_eq!(
        seen_top(&game, player, player),
        Some(game.object_ref(new_top))
    );

    indexed.restore(&before).unwrap();
    assert_eq!(seen_top(&indexed, player, player), None);
    assert_eq!(seen_top(&indexed, player, opponent), None);
    act(&mut indexed, Action::Pass);
    assert_eq!(
        indexed.visible_library_top(player, opponent),
        Some(indexed.object_ref(opposing_top))
    );
    assert_eq!(
        seen_top(&indexed, player, opponent),
        Some(RevealedLibraryCard::FACE_ONLY)
    );
}
