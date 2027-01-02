use rustmage as _;
use rustmage_core::engine::{Action, Game};

mod support;

mod dgm_draw_engine_regression;
mod dgm_events_engine_regression;
mod dgm_graveyard_engine_regression;

fn passes(game: &mut Game) {
    support::act(game, Action::Pass);
    support::act(game, Action::Pass);
}
