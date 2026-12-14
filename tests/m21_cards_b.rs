use rustmage as _;

#[path = "support/otj_e_l.rs"]
mod flows;
mod support;

#[path = "m21_cards_b/basics.rs"]
mod basics;

#[path = "m21_cards_b/mechanics.rs"]
mod mechanics;

use rustmage_core::engine::*;
use support::*;

fn cast_named(game: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let card = put(game, game.actor().unwrap(), name, Zone::Hand);
    cast(game, card, target);
    card
}

fn activate(game: &mut Game, card: CardId, targets: &[Target]) {
    flows::announce_activation(game, card, 0);
    flows::choose_targets(game, targets);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
    flows::resolve(game);
}

fn next_turn(game: &mut Game) {
    game.state.step = Step::End;
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[path = "m21_cards_b/combat.rs"]
mod combat;

#[path = "m21_cards_b/resources.rs"]
mod resources;

#[path = "m21_cards_b/auras.rs"]
mod auras;

#[path = "m21_cards_b/planeswalkers.rs"]
mod planeswalkers;
