use rustmage as _;

#[allow(dead_code)]
#[path = "../support/iko.rs"]
mod eld;
use eld as iko;
#[path = "../support/iko_mana.rs"]
mod iko_mana;
#[path = "../support/mod.rs"]
mod support;

mod common;
mod foundry;
mod identity;
mod relics;
mod wu_adventures;
