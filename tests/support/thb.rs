//! Shared action and cost checks for Theros cards and rule fixtures.
use crate::support::pay;
use rustmage_core::engine::*;

#[path = "iko.rs"]
mod shared;
pub(crate) use shared::{aim, branch};

pub(crate) fn escape_action(game: &Game, card: CardId, granted: Option<u16>) -> Action {
    Action::AnnounceEscape {
        object: game.object_ref(card),
        face: CastFace::Normal,
        granted,
        flash_surcharge: false,
    }
}

pub(crate) fn choose_clause(game: &mut Game, cost: CastCostClause) {
    let view = game.observe(game.actor().unwrap()).cast_costs.unwrap();
    let index = view
        .clauses
        .iter()
        .position(|row| row.clause == cost && !row.paid)
        .unwrap();
    branch(
        game,
        Action::ChooseCastCost {
            clause: index as u16,
        },
    );
}

pub(crate) fn pay_card(game: &mut Game, card: CardId) {
    let object = game.object_ref(card);
    branch(game, Action::ChooseAdditionalCost { object });
}

/// Pay a normal escape group after targets are chosen. Keep the spell on
/// the stack so the caller can check costs and responses before resolution.
pub(crate) fn pay_escape(game: &mut Game, fuel: &[CardId]) {
    branch(game, Action::BeginOrderedCosts);
    choose_clause(game, CastCostClause::Escape(fuel.len().try_into().unwrap()));
    for &id in fuel {
        pay_card(game, id);
    }
    choose_clause(game, CastCostClause::Mana);
    pay(game);
}
