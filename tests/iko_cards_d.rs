//! Ikoria hybrid spells, artifacts and lands.
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

#[path = "support/iko.rs"]
mod iko;
#[path = "support/iko_mana.rs"]
mod iko_mana;
mod support;
use iko::branch;
use support::*;

#[path = "iko_cards_d/mana.rs"]
mod mana;
#[path = "iko_cards_d/tools.rs"]
mod tools;

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}
