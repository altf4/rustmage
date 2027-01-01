use rustmage as _;
use rustmage_core::engine::{Action, Game};

#[path = "support/otj_e_l.rs"]
mod flows;
#[path = "support/iko.rs"]
mod forks;
mod support;

mod ths_block_history_engine;
mod ths_choice_engine;
mod ths_combat_engine;
mod ths_damage_engine;
mod ths_delayed_returns_engine;
mod ths_divided_engine;
mod ths_exile_engine;
mod ths_fate_engine;
mod ths_funding_engine;
mod ths_grants_engine;
mod ths_lands_engine;
mod ths_layers_engine;
mod ths_ordeal_engine;
mod ths_reprint_combat;
mod ths_reprint_effects;
mod ths_reprint_interactions;
mod ths_reprint_searches;
mod ths_returns_engine;
mod ths_sacrifice_returns_engine;
mod ths_turns_engine;

fn passes(game: &mut Game) {
    support::act(game, Action::Pass);
    support::act(game, Action::Pass);
}
