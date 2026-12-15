use rustmage as _;
use rustmage_core::cards::EntryChoiceValue;
use rustmage_core::engine::*;
use support::*;

#[path = "support/otj_e_l.rs"]
mod flows;
mod support;

#[path = "iko_cards_b/counters.rs"]
mod counters;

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

#[path = "iko_cards_b/cycling.rs"]
mod cycling;

#[path = "iko_cards_b/cycle_spells.rs"]
mod cycle_spells;

#[path = "iko_cards_b/mutation.rs"]
mod mutation;

#[path = "iko_cards_b/deaths.rs"]
mod deaths;

#[path = "iko_cards_b/grave.rs"]
mod grave;

#[path = "iko_cards_b/removal.rs"]
mod removal;

#[path = "iko_cards_b/combat_spells.rs"]
mod combat_spells;

#[path = "iko_cards_b/noncreature.rs"]
mod noncreature;

#[path = "iko_cards_b/lukka.rs"]
mod lukka;

#[path = "iko_cards_b/vadrok.rs"]
mod vadrok;
