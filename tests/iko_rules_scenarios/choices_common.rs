//! Branch and target helpers shared by resolution-choice scenarios.
use crate::support::*;
use rustmage as _;
use rustmage_core::engine::*;

pub(super) fn resolve(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

pub(super) use crate::iko::{aim, branch};

pub(super) fn pick(game: &Game, card: CardId) -> Action {
    Action::ChooseEffectObject {
        object: game.object_ref(card),
    }
}
