use rustmage as _;
use rustmage_core::engine::{Action, Game};

mod dgm_draw_engine_regression;
mod dgm_events_engine_regression;
mod dgm_graveyard_engine_regression;
mod dgm_library_engine_miracle;
mod dgm_sacrifice_engine;
#[path = "support/iko.rs"]
mod forks;
mod support;

fn passes(game: &mut Game) {
    support::act(game, Action::Pass);
    support::act(game, Action::Pass);
}
