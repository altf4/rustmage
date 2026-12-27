//! Pauper cards in isolated Freeform scenarios and complete Constructed games.
use rustmage as _;

#[path = "../support/otj_e_l.rs"]
mod flows;
#[path = "../support/mod.rs"]
mod support;

mod batch;
mod games;
mod interactions;
mod mechanics;
mod payments;
