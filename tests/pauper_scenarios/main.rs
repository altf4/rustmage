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
mod activated6;
mod activated7;
mod activated8;
mod batch;
mod cascade_madness;
mod combat_spells;
mod counterspells;
mod creation;
mod damage;
mod games;
mod hand_library;
mod interactions;
mod keywords;
mod lands;
mod life_and_mana;
mod mechanics;
mod modal;
mod payments;
mod permanents;
mod permanents2;
mod permanents3;
mod sacrifices;
mod scaling;
mod statics;
mod statics2;
mod storm;
mod teams;
mod tricks;
mod triggered;
mod triggered2;
mod triggered3;
mod triggered4;
mod triggered5;
mod triggered6;
mod variable;
mod zone_changes;
