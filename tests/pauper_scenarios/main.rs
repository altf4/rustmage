//! Pauper cards in isolated Freeform scenarios and complete Constructed games.
use rustmage as _;

#[path = "../support/otj_e_l.rs"]
mod flows;
#[path = "../support/mod.rs"]
mod support;

mod activated;
mod activated2;
mod activated3;
mod activated4;
mod activated5;
mod batch;
mod cascade_madness;
mod combat_spells;
mod counterspells;
mod games;
mod hand_library;
mod interactions;
mod keywords;
mod lands;
mod life_and_mana;
mod mechanics;
mod payments;
mod permanents;
mod statics;
mod tricks;
mod triggered;
mod triggered2;
mod triggered3;
mod triggered4;
mod zone_changes;
