use crate::support::*;
use rustmage_core::{cards::*, engine::*};

mod choices;
mod combat;
mod core;
mod graveyard;
mod reprints;

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn next_turn(game: &mut Game) {
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
}

fn combat(game: &mut Game) {
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    pass_pair(game);
}
