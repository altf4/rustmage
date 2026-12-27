//! Pauper cards in isolated Freeform scenarios and complete Constructed games.
use rustmage as _;

#[path = "../support/otj_e_l.rs"]
mod flows;
#[path = "../support/mod.rs"]
mod support;

mod activated;
mod activated2;
mod batch;
mod combat_spells;
mod counterspells;
mod games;
mod interactions;
mod keywords;
mod lands;
mod life_and_mana;
mod mechanics;
mod payments;
mod permanents;
mod triggered;
mod zone_changes;
