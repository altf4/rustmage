//! Exact shared rules exercised by Rivals of Ixalan's white cards.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const LOCK: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ProhibitSpellKindsOnNextOwnTurn {
            players: PlayerSet::Opponent,
            kinds: 4 | 8,
        }],
    ),
    ..CardRules::EMPTY
};

fn main_at(game: &mut Game, turn: u32) {
    for _ in 0..128 {
        if game.state.turn == turn
            && game.state.step == Step::Main1
            && game.state.pending == Pending::Priority
        {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    panic!("did not reach main phase of turn {turn}");
}

fn cast_routes(game: &Game, card: CardId) -> Vec<Action> {
    game.legal_actions()
        .into_iter()
        .filter(|action| matches!(action, Action::AnnounceCast { card: announced } | Action::Cast { card: announced, .. } if *announced == card))
        .collect()
}

#[test]
fn spell_lock_only_applies_to_affected_players_actual_next_turn() {
    let controller = Player::P0;
    let opponent = controller.other();
    let spell = Card::from_name("Revitalize").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &LOCK)]);
    let mut game = scenario(opponent);
    let first_turn = game.state.turn;

    let opt = put(&mut game, opponent, "Opt", Zone::Hand);
    let bear = put(&mut game, opponent, "Grizzly Bears", Zone::Hand);
    let first = spawn(&mut game, controller, spell, Zone::Hand);
    let second = spawn(&mut game, controller, spell, Zone::Hand);
    let own = put(&mut game, controller, "Opt", Zone::Hand);

    act(&mut game, Action::Pass);
    cast(&mut game, first, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(opponent));
    game.state.players[opponent.index()].mana = [8; 6];
    assert!(!cast_routes(&game, opt).is_empty());

    main_at(&mut game, first_turn + 1);
    assert_eq!(game.actor(), Some(controller));
    game.state.players[controller.index()].mana = [8; 6];
    assert!(!cast_routes(&game, own).is_empty());
    cast(&mut game, second, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);

    main_at(&mut game, first_turn + 2);
    assert_eq!(game.actor(), Some(opponent));
    game.state.players[opponent.index()].mana = [8; 6];
    assert!(cast_routes(&game, opt).is_empty());
    reject(&mut game, Action::AnnounceCast { card: opt });
    assert!(!cast_routes(&game, bear).is_empty());
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(controller));
    game.state.players[controller.index()].mana = [8; 6];
    assert!(!cast_routes(&game, own).is_empty());

    main_at(&mut game, first_turn + 4);
    assert_eq!(game.actor(), Some(opponent));
    game.state.players[opponent.index()].mana = [8; 6];
    assert!(!cast_routes(&game, opt).is_empty());
}
