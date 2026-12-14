use rustmage as _;

#[path = "m21_cards_c/board_and_stack.rs"]
mod board_and_stack;
#[path = "m21_cards_c/foundations.rs"]
mod foundations;
#[path = "m21_cards_c/shrines_and_combat.rs"]
mod shrines_and_combat;
mod support;
#[path = "m21_cards_c/typed_mechanics.rs"]
mod typed_mechanics;

use rustmage_core::{Counters, engine::*};
use support::{act, pay};

fn activate(game: &mut Game, card: CardId, ability: u16, target: Option<Target>) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}
