use rustmage as _;
use rustmage_core::cards::EntryChoiceValue;
use rustmage_core::engine::*;
use support::*;

#[path = "../support/otj_e_l.rs"]
mod flows;
#[path = "../support/mod.rs"]
mod support;

mod combat_spells;
mod counters;
mod cycle_spells;
mod cycling;
mod deaths;
mod grave;
mod lukka;
mod mutation;
mod noncreature;
mod removal;
mod vadrok;

fn cast_named(game: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let card = put(game, game.actor().unwrap(), name, Zone::Hand);
    cast(game, card, target);
    card
}

fn play(game: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let card = cast_named(game, name, target);
    flows::resolve(game);
    card
}

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn next_turn(game: &mut Game) {
    game.state.step = Step::End;
    passes(game);
}

fn entry_mode(index: u16) -> Action {
    Action::ChooseEntryValue {
        value: EntryChoiceValue::NamedMode(index),
    }
}
