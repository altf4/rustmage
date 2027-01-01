use rustmage as _;
use rustmage_core::engine::{Action, Game};

#[path = "support/otj_e_l.rs"]
mod flows;
#[path = "support/iko.rs"]
mod forks;
mod support;

mod ths_reprint_combat;
mod ths_reprint_effects;
mod ths_reprint_interactions;
mod ths_reprint_searches;

fn passes(game: &mut Game) {
    support::act(game, Action::Pass);
    support::act(game, Action::Pass);
}
