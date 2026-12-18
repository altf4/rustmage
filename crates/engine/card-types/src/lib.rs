//! Typed card definitions shared by the set crates and the gameplay runtime.
//! The public assembly supplies the immutable catalogue at link time.
//! The source paths below are also used by the catalogue and trait exporters.
#[path = "../../src/capacity.rs"]
pub mod capacity;
#[path = "../../src/card_names.rs"]
pub mod card_names;
#[path = "../../src/cards.rs"]
pub mod cards;
pub mod engine;
mod methods;
#[path = "../../src/permanent_type.rs"]
pub mod permanent_type;

pub use card_names::CardName;
pub use cards::{CREATURE_TYPES, Card};
pub use permanent_type::PermanentType;
