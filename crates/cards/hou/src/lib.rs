// Generated module links and metadata, never rule behavior.
#![allow(unused_imports)]
use rustmage_card_types::engine;
#[rustfmt::skip]
mod cards {
use rustmage_card_types as rustmage_core;
pub use rustmage_card_types::cards::*;
pub type Card = rustmage_card_types::Card;
#[allow(dead_code, non_snake_case)]
pub const fn Card(index: u16) -> Card { Card::from_catalogue_id(index) }
use rustmage_card_types::cards::authored::{CardRules, CardExtras, generic, one, object};
mod authored {
use super::*;
pub(super) mod card_17362 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/token_horse.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17363 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/token_snake.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17364 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/token_insect_flying_haste.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17365 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/abandoned_sarcophagus.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17366 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/crook_of_condemnation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17367 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/crypt_of_the_eternals.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17368 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/dagger_of_the_worthy.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17369 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/dunes_of_the_dead.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17370 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/endless_sands.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17371 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/god_pharaoh_s_gift.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17372 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/hashep_oasis.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17373 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/hollow_one.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17374 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/hostile_desert.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17375 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/ifnir_deadlands.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17376 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/ipnu_rivulet.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17377 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/mirage_mirror.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17378 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/ramunap_ruins.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17379 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/scavenger_grounds.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17380 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/shefet_dunes.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17381 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/sunset_pyramid.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17382 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/visage_of_bolas.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17383 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/wall_of_forgotten_pharaohs.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17384 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/act_of_heroism.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17385 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/adorned_pouncer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17386 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/angel_of_condemnation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17387 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/angel_of_the_god_pharaoh.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17388 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/champion_of_wits.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17389 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/crested_sunmare.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17390 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/cunning_survivor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17391 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/desert_s_hold.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17392 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/djeru_with_eyes_open.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17393 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/eternal_of_harsh_truths.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17394 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/farm_market.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_faces, Some([left, right]) if left.index() == 17395 && right.index() == 17396), "split faces differ from provenance");
}
pub(super) mod card_17395 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/farm.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 17394), "split face parent differs from provenance");
}
pub(super) mod card_17396 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/market.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 17394), "split face parent differs from provenance");
}
pub(super) mod card_17397 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/fraying_sanity.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17398 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/gideon_s_defeat.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17399 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/hour_of_eternity.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17400 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/hour_of_revelation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17401 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/imaginary_threats.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17402 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/jace_s_defeat.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17403 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/kefnet_s_last_word.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17404 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/nimble_obstructionist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17405 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/oketra_s_avenger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17406 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/oketra_s_last_mercy.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17407 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/ominous_sphinx.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17408 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/overwhelming_splendor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17409 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/proven_combatant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17410 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/saving_grace.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17411 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/sinuous_striker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17412 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/solemnity.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17413 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/solitary_camel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17414 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/spellweaver_eternal.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17415 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/steadfast_sentinel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17416 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/steward_of_solidarity.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17417 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/sunscourge_champion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17418 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/supreme_will.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17419 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/swarm_intelligence.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17420 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/tragic_lesson.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17421 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/unconventional_tactics.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17422 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/unesh_criosphinx_sovereign.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17423 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/unquenchable_thirst.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17424 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/vizier_of_the_anointed.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17425 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/vizier_of_the_true.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17426 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/accursed_horde.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17427 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/ammit_eternal.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17428 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/apocalypse_demon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17429 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/banewhip_punisher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17430 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/bontu_s_last_reckoning.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17431 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/burning_fist_minotaur.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17432 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/chandra_s_defeat.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17433 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/chaos_maw.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17434 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/claim_fame.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_faces, Some([left, right]) if left.index() == 17435 && right.index() == 17436), "split faces differ from provenance");
}
pub(super) mod card_17435 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/claim.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 17434), "split face parent differs from provenance");
}
pub(super) mod card_17436 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/fame.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 17434), "split face parent differs from provenance");
}
pub(super) mod card_17437 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/doomfall.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17438 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/dreamstealer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17439 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/earthshaker_khenra.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17440 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/fervent_paincaster.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17441 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/frontline_devastator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17442 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/gilded_cerodon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17443 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/grisly_survivor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17444 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/hazoret_s_undying_fury.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17445 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/hour_of_devastation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17446 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/hour_of_glory.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17447 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/imminent_doom.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17448 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/inferno_jet.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17449 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/khenra_eternal.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17450 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/khenra_scrapper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17451 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/lethal_sting.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17452 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/liliana_s_defeat.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17453 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/magmaroth.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17454 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/manticore_eternal.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17455 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/marauding_boneslasher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17456 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/merciless_eternal.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17457 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/neheb_the_eternal.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17458 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/razaketh_s_rite.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17459 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/razaketh_the_foulblooded.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17460 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/sand_strangler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17461 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/the_scorpion_god.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17462 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/torment_of_hailfire.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17463 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/torment_of_scarabs.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17464 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/torment_of_venom.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17465 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/vile_manifestation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17466 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/wasp_of_the_bitter_end.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17467 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/wildfire_eternal.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17468 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/wretched_camel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17469 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/appeal_authority.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_faces, Some([left, right]) if left.index() == 17470 && right.index() == 17471), "split faces differ from provenance");
}
pub(super) mod card_17470 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/appeal.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 17469), "split face parent differs from provenance");
}
pub(super) mod card_17471 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/authority.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 17469), "split face parent differs from provenance");
}
pub(super) mod card_17472 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/avid_reclaimer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17473 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/consign_oblivion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_faces, Some([left, right]) if left.index() == 17474 && right.index() == 17475), "split faces differ from provenance");
}
pub(super) mod card_17474 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/consign.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 17473), "split face parent differs from provenance");
}
pub(super) mod card_17475 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/oblivion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 17473), "split face parent differs from provenance");
}
pub(super) mod card_17476 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/devotee_of_strength.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17477 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/driven_despair.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_faces, Some([left, right]) if left.index() == 17478 && right.index() == 17479), "split faces differ from provenance");
}
pub(super) mod card_17478 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/driven.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 17477), "split face parent differs from provenance");
}
pub(super) mod card_17479 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/despair.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 17477), "split face parent differs from provenance");
}
pub(super) mod card_17480 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/dune_diviner.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17481 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/grind_dust.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_faces, Some([left, right]) if left.index() == 17482 && right.index() == 17483), "split faces differ from provenance");
}
pub(super) mod card_17482 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/grind.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 17481), "split face parent differs from provenance");
}
pub(super) mod card_17483 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/dust.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 17481), "split face parent differs from provenance");
}
pub(super) mod card_17484 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/hope_tender.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17485 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/hour_of_promise.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17486 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/leave_chance.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_faces, Some([left, right]) if left.index() == 17487 && right.index() == 17488), "split faces differ from provenance");
}
pub(super) mod card_17487 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/leave.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 17486), "split face parent differs from provenance");
}
pub(super) mod card_17488 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/chance.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 17486), "split face parent differs from provenance");
}
pub(super) mod card_17489 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/majestic_myriarch.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17490 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/nicol_bolas_god_pharaoh.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17491 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/nicol_bolas_the_deceiver.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17492 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/nissa_s_defeat.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17493 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/nissa_s_encouragement.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17494 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/nissa_genesis_mage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17495 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/obelisk_spider.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17496 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/pride_sovereign.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17497 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/quarry_beetle.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17498 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/ramunap_excavator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17499 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/ramunap_hydra.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17500 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/reason_believe.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_faces, Some([left, right]) if left.index() == 17501 && right.index() == 17502), "split faces differ from provenance");
}
pub(super) mod card_17501 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/reason.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 17500), "split face parent differs from provenance");
}
pub(super) mod card_17502 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/believe.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 17500), "split face parent differs from provenance");
}
pub(super) mod card_17503 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/refuse_cooperate.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_faces, Some([left, right]) if left.index() == 17504 && right.index() == 17505), "split faces differ from provenance");
}
pub(super) mod card_17504 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/refuse.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 17503), "split face parent differs from provenance");
}
pub(super) mod card_17505 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/cooperate.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 17503), "split face parent differs from provenance");
}
pub(super) mod card_17506 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/resilient_khenra.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17507 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/resolute_survivors.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17508 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/rhonas_s_last_stand.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17509 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/rhonas_s_stalwart.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17510 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/river_hoopoe.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17511 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/samut_the_tested.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17512 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/sidewinder_naga.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17513 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/sifter_wurm.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17514 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/struggle_survive.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_faces, Some([left, right]) if left.index() == 17515 && right.index() == 17516), "split faces differ from provenance");
}
pub(super) mod card_17515 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/struggle.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 17514), "split face parent differs from provenance");
}
pub(super) mod card_17516 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/survive.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 17514), "split face parent differs from provenance");
}
pub(super) mod card_17517 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/tenacious_hunter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17518 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/the_locust_god.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17519 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/the_scarab_god.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17520 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/uncage_the_menagerie.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17521 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/hou/unraveling_mummy.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
}
#[rustfmt::skip]
pub static ENTRIES: [CatalogueEntry; 160] = [
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/hou-horse", oracle_id: None, mana_cost: "", type_line: "Creature — Horse", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17362::RULES.keywords, deck_limit: authored::card_17362::RULES.deck_limit }, effect: authored::card_17362::RULES.checked_effect(), triggers: authored::card_17362::RULES.triggers, activated: authored::card_17362::RULES.activated, enters: authored::card_17362::RULES.enters, entry: authored::card_17362::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17362::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/hou-snake", oracle_id: None, mana_cost: "", type_line: "Creature — Snake", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17363::RULES.keywords, deck_limit: authored::card_17363::RULES.deck_limit }, effect: authored::card_17363::RULES.checked_effect(), triggers: authored::card_17363::RULES.triggers, activated: authored::card_17363::RULES.activated, enters: authored::card_17363::RULES.enters, entry: authored::card_17363::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17363::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/hou-insect-flying-haste", oracle_id: None, mana_cost: "", type_line: "Creature — Insect", oracle_keywords: &["Flying", "Haste"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17364::RULES.keywords, deck_limit: authored::card_17364::RULES.deck_limit }, effect: authored::card_17364::RULES.checked_effect(), triggers: authored::card_17364::RULES.triggers, activated: authored::card_17364::RULES.activated, enters: authored::card_17364::RULES.enters, entry: authored::card_17364::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17364::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Abandoned Sarcophagus", oracle_id: Some("a051dee0-60c8-4f58-84cb-55460c097115"), mana_cost: "{3}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17365::RULES.keywords, deck_limit: authored::card_17365::RULES.deck_limit }, effect: authored::card_17365::RULES.checked_effect(), triggers: authored::card_17365::RULES.triggers, activated: authored::card_17365::RULES.activated, enters: authored::card_17365::RULES.enters, entry: authored::card_17365::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17365::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Crook of Condemnation", oracle_id: Some("afc8df6d-7291-400e-b768-0c0c3e3fdc32"), mana_cost: "{2}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17366::RULES.keywords, deck_limit: authored::card_17366::RULES.deck_limit }, effect: authored::card_17366::RULES.checked_effect(), triggers: authored::card_17366::RULES.triggers, activated: authored::card_17366::RULES.activated, enters: authored::card_17366::RULES.enters, entry: authored::card_17366::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17366::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Crypt of the Eternals", oracle_id: Some("cc78776b-822b-4f11-8982-0805a25a9d36"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17367::RULES.keywords, deck_limit: authored::card_17367::RULES.deck_limit }, effect: authored::card_17367::RULES.checked_effect(), triggers: authored::card_17367::RULES.triggers, activated: authored::card_17367::RULES.activated, enters: authored::card_17367::RULES.enters, entry: authored::card_17367::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17367::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dagger of the Worthy", oracle_id: Some("459d7385-11b9-4f81-a6c1-0a77d163a0e5"), mana_cost: "{2}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17368::RULES.keywords, deck_limit: authored::card_17368::RULES.deck_limit }, effect: authored::card_17368::RULES.checked_effect(), triggers: authored::card_17368::RULES.triggers, activated: authored::card_17368::RULES.activated, enters: authored::card_17368::RULES.enters, entry: authored::card_17368::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17368::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dunes of the Dead", oracle_id: Some("c761f71c-785c-4533-a2b7-2da3667688b8"), mana_cost: "", type_line: "Land — Desert", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17369::RULES.keywords, deck_limit: authored::card_17369::RULES.deck_limit }, effect: authored::card_17369::RULES.checked_effect(), triggers: authored::card_17369::RULES.triggers, activated: authored::card_17369::RULES.activated, enters: authored::card_17369::RULES.enters, entry: authored::card_17369::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17369::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Endless Sands", oracle_id: Some("c4033d97-769f-4811-8b11-f85b8817b7a2"), mana_cost: "", type_line: "Land — Desert", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17370::RULES.keywords, deck_limit: authored::card_17370::RULES.deck_limit }, effect: authored::card_17370::RULES.checked_effect(), triggers: authored::card_17370::RULES.triggers, activated: authored::card_17370::RULES.activated, enters: authored::card_17370::RULES.enters, entry: authored::card_17370::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17370::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "God-Pharaoh's Gift", oracle_id: Some("9f2d2fda-f098-4375-8fe9-63f929e3928c"), mana_cost: "{7}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17371::RULES.keywords, deck_limit: authored::card_17371::RULES.deck_limit }, effect: authored::card_17371::RULES.checked_effect(), triggers: authored::card_17371::RULES.triggers, activated: authored::card_17371::RULES.activated, enters: authored::card_17371::RULES.enters, entry: authored::card_17371::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 7 }, rules: &authored::card_17371::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hashep Oasis", oracle_id: Some("eab70fff-6a9f-4f9f-89a2-b6910c199e46"), mana_cost: "", type_line: "Land — Desert", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17372::RULES.keywords, deck_limit: authored::card_17372::RULES.deck_limit }, effect: authored::card_17372::RULES.checked_effect(), triggers: authored::card_17372::RULES.triggers, activated: authored::card_17372::RULES.activated, enters: authored::card_17372::RULES.enters, entry: authored::card_17372::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17372::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hollow One", oracle_id: Some("b9e4d34a-ba91-4ad6-b886-daeeda6c9498"), mana_cost: "{5}", type_line: "Artifact Creature — Golem", oracle_keywords: &["Cycling"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17373::RULES.keywords, deck_limit: authored::card_17373::RULES.deck_limit }, effect: authored::card_17373::RULES.checked_effect(), triggers: authored::card_17373::RULES.triggers, activated: authored::card_17373::RULES.activated, enters: authored::card_17373::RULES.enters, entry: authored::card_17373::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_17373::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hostile Desert", oracle_id: Some("41459587-7509-404e-bd7d-fb8831dee789"), mana_cost: "", type_line: "Land — Desert", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17374::RULES.keywords, deck_limit: authored::card_17374::RULES.deck_limit }, effect: authored::card_17374::RULES.checked_effect(), triggers: authored::card_17374::RULES.triggers, activated: authored::card_17374::RULES.activated, enters: authored::card_17374::RULES.enters, entry: authored::card_17374::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17374::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ifnir Deadlands", oracle_id: Some("af698bd5-5f56-4d2a-9f02-8c3e781210cd"), mana_cost: "", type_line: "Land — Desert", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17375::RULES.keywords, deck_limit: authored::card_17375::RULES.deck_limit }, effect: authored::card_17375::RULES.checked_effect(), triggers: authored::card_17375::RULES.triggers, activated: authored::card_17375::RULES.activated, enters: authored::card_17375::RULES.enters, entry: authored::card_17375::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17375::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ipnu Rivulet", oracle_id: Some("c17d799f-adc9-4c41-87cf-b243b5ea3be1"), mana_cost: "", type_line: "Land — Desert", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17376::RULES.keywords, deck_limit: authored::card_17376::RULES.deck_limit }, effect: authored::card_17376::RULES.checked_effect(), triggers: authored::card_17376::RULES.triggers, activated: authored::card_17376::RULES.activated, enters: authored::card_17376::RULES.enters, entry: authored::card_17376::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17376::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mirage Mirror", oracle_id: Some("6a84eda1-7e72-4b5a-849f-b6e177565aeb"), mana_cost: "{3}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17377::RULES.keywords, deck_limit: authored::card_17377::RULES.deck_limit }, effect: authored::card_17377::RULES.checked_effect(), triggers: authored::card_17377::RULES.triggers, activated: authored::card_17377::RULES.activated, enters: authored::card_17377::RULES.enters, entry: authored::card_17377::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17377::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ramunap Ruins", oracle_id: Some("d0d35864-1edc-4af1-9b89-3d7e94908011"), mana_cost: "", type_line: "Land — Desert", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17378::RULES.keywords, deck_limit: authored::card_17378::RULES.deck_limit }, effect: authored::card_17378::RULES.checked_effect(), triggers: authored::card_17378::RULES.triggers, activated: authored::card_17378::RULES.activated, enters: authored::card_17378::RULES.enters, entry: authored::card_17378::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17378::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Scavenger Grounds", oracle_id: Some("5ece7d03-9ee7-4953-a06e-9d8e41874903"), mana_cost: "", type_line: "Land — Desert", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17379::RULES.keywords, deck_limit: authored::card_17379::RULES.deck_limit }, effect: authored::card_17379::RULES.checked_effect(), triggers: authored::card_17379::RULES.triggers, activated: authored::card_17379::RULES.activated, enters: authored::card_17379::RULES.enters, entry: authored::card_17379::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17379::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shefet Dunes", oracle_id: Some("8305715e-f711-47d6-8efe-d0efe4ced418"), mana_cost: "", type_line: "Land — Desert", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17380::RULES.keywords, deck_limit: authored::card_17380::RULES.deck_limit }, effect: authored::card_17380::RULES.checked_effect(), triggers: authored::card_17380::RULES.triggers, activated: authored::card_17380::RULES.activated, enters: authored::card_17380::RULES.enters, entry: authored::card_17380::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17380::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sunset Pyramid", oracle_id: Some("5972f426-4a51-4130-baf5-25407c1499f1"), mana_cost: "{2}", type_line: "Artifact", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17381::RULES.keywords, deck_limit: authored::card_17381::RULES.deck_limit }, effect: authored::card_17381::RULES.checked_effect(), triggers: authored::card_17381::RULES.triggers, activated: authored::card_17381::RULES.activated, enters: authored::card_17381::RULES.enters, entry: authored::card_17381::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17381::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Visage of Bolas", oracle_id: Some("21bb3c03-c1c0-40ec-8df4-8d0054c3742b"), mana_cost: "{4}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17382::RULES.keywords, deck_limit: authored::card_17382::RULES.deck_limit }, effect: authored::card_17382::RULES.checked_effect(), triggers: authored::card_17382::RULES.triggers, activated: authored::card_17382::RULES.activated, enters: authored::card_17382::RULES.enters, entry: authored::card_17382::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_17382::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wall of Forgotten Pharaohs", oracle_id: Some("7ab15fcd-8371-4b3c-b534-e9ef44249213"), mana_cost: "{2}", type_line: "Artifact Creature — Wall", oracle_keywords: &["Defender"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17383::RULES.keywords, deck_limit: authored::card_17383::RULES.deck_limit }, effect: authored::card_17383::RULES.checked_effect(), triggers: authored::card_17383::RULES.triggers, activated: authored::card_17383::RULES.activated, enters: authored::card_17383::RULES.enters, entry: authored::card_17383::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17383::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Act of Heroism", oracle_id: Some("25edb501-11b5-4617-8a65-2eb4869cccd5"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17384::RULES.keywords, deck_limit: authored::card_17384::RULES.deck_limit }, effect: authored::card_17384::RULES.checked_effect(), triggers: authored::card_17384::RULES.triggers, activated: authored::card_17384::RULES.activated, enters: authored::card_17384::RULES.enters, entry: authored::card_17384::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17384::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Adorned Pouncer", oracle_id: Some("80b8ee3d-4174-4f47-a533-a3db1e703382"), mana_cost: "{1}{W}", type_line: "Creature — Cat", oracle_keywords: &["Double strike", "Eternalize"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17385::RULES.keywords, deck_limit: authored::card_17385::RULES.deck_limit }, effect: authored::card_17385::RULES.checked_effect(), triggers: authored::card_17385::RULES.triggers, activated: authored::card_17385::RULES.activated, enters: authored::card_17385::RULES.enters, entry: authored::card_17385::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17385::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Angel of Condemnation", oracle_id: Some("2317a33f-665e-4cbc-bb5c-16b912ac2eef"), mana_cost: "{2}{W}{W}", type_line: "Creature — Angel", oracle_keywords: &["Flying", "Vigilance", "Exert"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17386::RULES.keywords, deck_limit: authored::card_17386::RULES.deck_limit }, effect: authored::card_17386::RULES.checked_effect(), triggers: authored::card_17386::RULES.triggers, activated: authored::card_17386::RULES.activated, enters: authored::card_17386::RULES.enters, entry: authored::card_17386::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17386::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Angel of the God-Pharaoh", oracle_id: Some("701912d5-9995-4ac7-9858-188f78b2b8a3"), mana_cost: "{4}{W}{W}", type_line: "Creature — Angel", oracle_keywords: &["Flying", "Cycling"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17387::RULES.keywords, deck_limit: authored::card_17387::RULES.deck_limit }, effect: authored::card_17387::RULES.checked_effect(), triggers: authored::card_17387::RULES.triggers, activated: authored::card_17387::RULES.activated, enters: authored::card_17387::RULES.enters, entry: authored::card_17387::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_17387::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Champion of Wits", oracle_id: Some("3fd8ba0c-75ec-43ea-8706-f71e6cf1d236"), mana_cost: "{2}{U}", type_line: "Creature — Snake Wizard", oracle_keywords: &["Eternalize"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17388::RULES.keywords, deck_limit: authored::card_17388::RULES.deck_limit }, effect: authored::card_17388::RULES.checked_effect(), triggers: authored::card_17388::RULES.triggers, activated: authored::card_17388::RULES.activated, enters: authored::card_17388::RULES.enters, entry: authored::card_17388::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17388::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Crested Sunmare", oracle_id: Some("054fedbb-062e-491e-9a94-594fda33094f"), mana_cost: "{3}{W}{W}", type_line: "Creature — Horse", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17389::RULES.keywords, deck_limit: authored::card_17389::RULES.deck_limit }, effect: authored::card_17389::RULES.checked_effect(), triggers: authored::card_17389::RULES.triggers, activated: authored::card_17389::RULES.activated, enters: authored::card_17389::RULES.enters, entry: authored::card_17389::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17389::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cunning Survivor", oracle_id: Some("e6dfac7c-72ed-4db8-97b0-371ed9108b00"), mana_cost: "{1}{U}", type_line: "Creature — Human Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17390::RULES.keywords, deck_limit: authored::card_17390::RULES.deck_limit }, effect: authored::card_17390::RULES.checked_effect(), triggers: authored::card_17390::RULES.triggers, activated: authored::card_17390::RULES.activated, enters: authored::card_17390::RULES.enters, entry: authored::card_17390::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17390::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Desert's Hold", oracle_id: Some("a3639381-e401-409e-8f07-0a3bc736c50d"), mana_cost: "{2}{W}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17391::RULES.keywords, deck_limit: authored::card_17391::RULES.deck_limit }, effect: authored::card_17391::RULES.checked_effect(), triggers: authored::card_17391::RULES.triggers, activated: authored::card_17391::RULES.activated, enters: authored::card_17391::RULES.enters, entry: authored::card_17391::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17391::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Djeru, With Eyes Open", oracle_id: Some("5d520dd4-7986-41fa-ab94-9226da751668"), mana_cost: "{3}{W}{W}", type_line: "Legendary Creature — Human Warrior", oracle_keywords: &["Vigilance"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17392::RULES.keywords, deck_limit: authored::card_17392::RULES.deck_limit }, effect: authored::card_17392::RULES.checked_effect(), triggers: authored::card_17392::RULES.triggers, activated: authored::card_17392::RULES.activated, enters: authored::card_17392::RULES.enters, entry: authored::card_17392::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17392::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Eternal of Harsh Truths", oracle_id: Some("5c09d646-afea-4fd0-9752-04820b81cc5b"), mana_cost: "{2}{U}", type_line: "Creature — Zombie Cleric", oracle_keywords: &["Afflict"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17393::RULES.keywords, deck_limit: authored::card_17393::RULES.deck_limit }, effect: authored::card_17393::RULES.checked_effect(), triggers: authored::card_17393::RULES.triggers, activated: authored::card_17393::RULES.activated, enters: authored::card_17393::RULES.enters, entry: authored::card_17393::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17393::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Farm // Market", oracle_id: Some("2ab857cc-64b9-4115-8fa5-6dfae9edbdb5"), mana_cost: "{2}{W} // {2}{U}", type_line: "Instant // Sorcery", oracle_keywords: &["Aftermath"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17394::RULES.keywords, deck_limit: authored::card_17394::RULES.deck_limit }, effect: authored::card_17394::RULES.checked_effect(), triggers: authored::card_17394::RULES.triggers, activated: authored::card_17394::RULES.activated, enters: authored::card_17394::RULES.enters, entry: authored::card_17394::RULES.entry, kind: 12, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17394::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Farm", oracle_id: Some("2ab857cc-64b9-4115-8fa5-6dfae9edbdb5"), mana_cost: "{2}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17395::RULES.keywords, deck_limit: authored::card_17395::RULES.deck_limit }, effect: authored::card_17395::RULES.checked_effect(), triggers: authored::card_17395::RULES.triggers, activated: authored::card_17395::RULES.activated, enters: authored::card_17395::RULES.enters, entry: authored::card_17395::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17395::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Market", oracle_id: Some("2ab857cc-64b9-4115-8fa5-6dfae9edbdb5"), mana_cost: "{2}{U}", type_line: "Sorcery", oracle_keywords: &["Aftermath"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17396::RULES.keywords, deck_limit: authored::card_17396::RULES.deck_limit }, effect: authored::card_17396::RULES.checked_effect(), triggers: authored::card_17396::RULES.triggers, activated: authored::card_17396::RULES.activated, enters: authored::card_17396::RULES.enters, entry: authored::card_17396::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17396::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fraying Sanity", oracle_id: Some("ab4e9284-7904-413e-97b0-69793be79cc5"), mana_cost: "{2}{U}", type_line: "Enchantment — Aura Curse", oracle_keywords: &["Enchant", "Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17397::RULES.keywords, deck_limit: authored::card_17397::RULES.deck_limit }, effect: authored::card_17397::RULES.checked_effect(), triggers: authored::card_17397::RULES.triggers, activated: authored::card_17397::RULES.activated, enters: authored::card_17397::RULES.enters, entry: authored::card_17397::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17397::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gideon's Defeat", oracle_id: Some("d9d76570-d951-4c09-aa0e-c204c3407aaf"), mana_cost: "{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17398::RULES.keywords, deck_limit: authored::card_17398::RULES.deck_limit }, effect: authored::card_17398::RULES.checked_effect(), triggers: authored::card_17398::RULES.triggers, activated: authored::card_17398::RULES.activated, enters: authored::card_17398::RULES.enters, entry: authored::card_17398::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17398::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hour of Eternity", oracle_id: Some("6fbaac3b-37ec-4815-a4ea-544c547e90b1"), mana_cost: "{X}{X}{U}{U}{U}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17399::RULES.keywords, deck_limit: authored::card_17399::RULES.deck_limit }, effect: authored::card_17399::RULES.checked_effect(), triggers: authored::card_17399::RULES.triggers, activated: authored::card_17399::RULES.activated, enters: authored::card_17399::RULES.enters, entry: authored::card_17399::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 3, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17399::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hour of Revelation", oracle_id: Some("920c1dd4-c3f6-4020-a6f0-2e8acad2c212"), mana_cost: "{3}{W}{W}{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17400::RULES.keywords, deck_limit: authored::card_17400::RULES.deck_limit }, effect: authored::card_17400::RULES.checked_effect(), triggers: authored::card_17400::RULES.triggers, activated: authored::card_17400::RULES.activated, enters: authored::card_17400::RULES.enters, entry: authored::card_17400::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [3, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17400::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Imaginary Threats", oracle_id: Some("b1bc4498-43c0-461c-afba-ef81d743e5aa"), mana_cost: "{2}{U}{U}", type_line: "Instant", oracle_keywords: &["Cycling"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17401::RULES.keywords, deck_limit: authored::card_17401::RULES.deck_limit }, effect: authored::card_17401::RULES.checked_effect(), triggers: authored::card_17401::RULES.triggers, activated: authored::card_17401::RULES.activated, enters: authored::card_17401::RULES.enters, entry: authored::card_17401::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17401::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Jace's Defeat", oracle_id: Some("8ed8e27b-2137-4e19-99bb-5e0d6d32e3af"), mana_cost: "{1}{U}", type_line: "Instant", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17402::RULES.keywords, deck_limit: authored::card_17402::RULES.deck_limit }, effect: authored::card_17402::RULES.checked_effect(), triggers: authored::card_17402::RULES.triggers, activated: authored::card_17402::RULES.activated, enters: authored::card_17402::RULES.enters, entry: authored::card_17402::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17402::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kefnet's Last Word", oracle_id: Some("67cf6ba1-55ad-4008-ba1f-96c363a96b16"), mana_cost: "{2}{U}{U}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17403::RULES.keywords, deck_limit: authored::card_17403::RULES.deck_limit }, effect: authored::card_17403::RULES.checked_effect(), triggers: authored::card_17403::RULES.triggers, activated: authored::card_17403::RULES.activated, enters: authored::card_17403::RULES.enters, entry: authored::card_17403::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17403::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nimble Obstructionist", oracle_id: Some("750d846e-2774-4296-8d9f-5207477d842d"), mana_cost: "{2}{U}", type_line: "Creature — Bird Wizard", oracle_keywords: &["Flying", "Flash", "Cycling"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17404::RULES.keywords, deck_limit: authored::card_17404::RULES.deck_limit }, effect: authored::card_17404::RULES.checked_effect(), triggers: authored::card_17404::RULES.triggers, activated: authored::card_17404::RULES.activated, enters: authored::card_17404::RULES.enters, entry: authored::card_17404::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17404::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Oketra's Avenger", oracle_id: Some("8f064160-3afe-408a-85b4-b335eae8571c"), mana_cost: "{1}{W}", type_line: "Creature — Human Warrior", oracle_keywords: &["Exert"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17405::RULES.keywords, deck_limit: authored::card_17405::RULES.deck_limit }, effect: authored::card_17405::RULES.checked_effect(), triggers: authored::card_17405::RULES.triggers, activated: authored::card_17405::RULES.activated, enters: authored::card_17405::RULES.enters, entry: authored::card_17405::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17405::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Oketra's Last Mercy", oracle_id: Some("b5e0aa12-920d-4700-a287-5ca24933abb1"), mana_cost: "{1}{W}{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17406::RULES.keywords, deck_limit: authored::card_17406::RULES.deck_limit }, effect: authored::card_17406::RULES.checked_effect(), triggers: authored::card_17406::RULES.triggers, activated: authored::card_17406::RULES.activated, enters: authored::card_17406::RULES.enters, entry: authored::card_17406::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17406::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ominous Sphinx", oracle_id: Some("2cb968c4-5b50-4242-8db7-dd1fa9ce4948"), mana_cost: "{3}{U}{U}", type_line: "Creature — Sphinx", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17407::RULES.keywords, deck_limit: authored::card_17407::RULES.deck_limit }, effect: authored::card_17407::RULES.checked_effect(), triggers: authored::card_17407::RULES.triggers, activated: authored::card_17407::RULES.activated, enters: authored::card_17407::RULES.enters, entry: authored::card_17407::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17407::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Overwhelming Splendor", oracle_id: Some("1099588c-cc26-4523-8bd2-90e1e1433f53"), mana_cost: "{6}{W}{W}", type_line: "Enchantment — Aura Curse", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17408::RULES.keywords, deck_limit: authored::card_17408::RULES.deck_limit }, effect: authored::card_17408::RULES.checked_effect(), triggers: authored::card_17408::RULES.triggers, activated: authored::card_17408::RULES.activated, enters: authored::card_17408::RULES.enters, entry: authored::card_17408::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 6 }, rules: &authored::card_17408::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Proven Combatant", oracle_id: Some("24ce3dbe-2b61-43a6-ab16-32b37e385127"), mana_cost: "{U}", type_line: "Creature — Human Warrior", oracle_keywords: &["Eternalize"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17409::RULES.keywords, deck_limit: authored::card_17409::RULES.deck_limit }, effect: authored::card_17409::RULES.checked_effect(), triggers: authored::card_17409::RULES.triggers, activated: authored::card_17409::RULES.activated, enters: authored::card_17409::RULES.enters, entry: authored::card_17409::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17409::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Saving Grace", oracle_id: Some("50ddbea3-7ef4-4f6a-83c9-0c3ea1dfa3c9"), mana_cost: "{1}{W}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17410::RULES.keywords, deck_limit: authored::card_17410::RULES.deck_limit }, effect: authored::card_17410::RULES.checked_effect(), triggers: authored::card_17410::RULES.triggers, activated: authored::card_17410::RULES.activated, enters: authored::card_17410::RULES.enters, entry: authored::card_17410::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17410::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sinuous Striker", oracle_id: Some("b4ed24b2-ba4f-492d-8b8d-44a5b21e4b33"), mana_cost: "{2}{U}", type_line: "Creature — Snake Warrior", oracle_keywords: &["Eternalize"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17411::RULES.keywords, deck_limit: authored::card_17411::RULES.deck_limit }, effect: authored::card_17411::RULES.checked_effect(), triggers: authored::card_17411::RULES.triggers, activated: authored::card_17411::RULES.activated, enters: authored::card_17411::RULES.enters, entry: authored::card_17411::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17411::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Solemnity", oracle_id: Some("f0b4331b-ddd3-4f11-ba16-67c651c8954c"), mana_cost: "{2}{W}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17412::RULES.keywords, deck_limit: authored::card_17412::RULES.deck_limit }, effect: authored::card_17412::RULES.checked_effect(), triggers: authored::card_17412::RULES.triggers, activated: authored::card_17412::RULES.activated, enters: authored::card_17412::RULES.enters, entry: authored::card_17412::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17412::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Solitary Camel", oracle_id: Some("2eac0c6a-b289-4b75-9571-59869e62d180"), mana_cost: "{2}{W}", type_line: "Creature — Camel", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17413::RULES.keywords, deck_limit: authored::card_17413::RULES.deck_limit }, effect: authored::card_17413::RULES.checked_effect(), triggers: authored::card_17413::RULES.triggers, activated: authored::card_17413::RULES.activated, enters: authored::card_17413::RULES.enters, entry: authored::card_17413::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17413::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spellweaver Eternal", oracle_id: Some("71f3d3d3-3f82-43f6-b2a9-d21afbdd7739"), mana_cost: "{1}{U}", type_line: "Creature — Zombie Snake Wizard", oracle_keywords: &["Prowess", "Afflict"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17414::RULES.keywords, deck_limit: authored::card_17414::RULES.deck_limit }, effect: authored::card_17414::RULES.checked_effect(), triggers: authored::card_17414::RULES.triggers, activated: authored::card_17414::RULES.activated, enters: authored::card_17414::RULES.enters, entry: authored::card_17414::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17414::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Steadfast Sentinel", oracle_id: Some("38bfc0bc-66a6-4d9e-9186-5ccaef773014"), mana_cost: "{3}{W}", type_line: "Creature — Human Cleric", oracle_keywords: &["Vigilance", "Eternalize"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17415::RULES.keywords, deck_limit: authored::card_17415::RULES.deck_limit }, effect: authored::card_17415::RULES.checked_effect(), triggers: authored::card_17415::RULES.triggers, activated: authored::card_17415::RULES.activated, enters: authored::card_17415::RULES.enters, entry: authored::card_17415::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17415::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Steward of Solidarity", oracle_id: Some("dcaf3c6f-06e2-4762-82aa-625113e375a1"), mana_cost: "{1}{W}", type_line: "Creature — Human Warrior", oracle_keywords: &["Exert"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17416::RULES.keywords, deck_limit: authored::card_17416::RULES.deck_limit }, effect: authored::card_17416::RULES.checked_effect(), triggers: authored::card_17416::RULES.triggers, activated: authored::card_17416::RULES.activated, enters: authored::card_17416::RULES.enters, entry: authored::card_17416::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17416::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sunscourge Champion", oracle_id: Some("f5e9c69f-b949-4e9a-91d8-e0d52f8d8d3e"), mana_cost: "{2}{W}", type_line: "Creature — Human Wizard", oracle_keywords: &["Eternalize"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17417::RULES.keywords, deck_limit: authored::card_17417::RULES.deck_limit }, effect: authored::card_17417::RULES.checked_effect(), triggers: authored::card_17417::RULES.triggers, activated: authored::card_17417::RULES.activated, enters: authored::card_17417::RULES.enters, entry: authored::card_17417::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17417::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Supreme Will", oracle_id: Some("75325029-e6f1-44af-88b2-53cc2b7233c0"), mana_cost: "{2}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17418::RULES.keywords, deck_limit: authored::card_17418::RULES.deck_limit }, effect: authored::card_17418::RULES.checked_effect(), triggers: authored::card_17418::RULES.triggers, activated: authored::card_17418::RULES.activated, enters: authored::card_17418::RULES.enters, entry: authored::card_17418::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17418::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Swarm Intelligence", oracle_id: Some("4a7a5ea9-b633-459f-bcd4-40de53afce0e"), mana_cost: "{6}{U}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17419::RULES.keywords, deck_limit: authored::card_17419::RULES.deck_limit }, effect: authored::card_17419::RULES.checked_effect(), triggers: authored::card_17419::RULES.triggers, activated: authored::card_17419::RULES.activated, enters: authored::card_17419::RULES.enters, entry: authored::card_17419::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 6 }, rules: &authored::card_17419::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tragic Lesson", oracle_id: Some("516d1ac4-e831-44b6-8266-131dde7fe802"), mana_cost: "{2}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17420::RULES.keywords, deck_limit: authored::card_17420::RULES.deck_limit }, effect: authored::card_17420::RULES.checked_effect(), triggers: authored::card_17420::RULES.triggers, activated: authored::card_17420::RULES.activated, enters: authored::card_17420::RULES.enters, entry: authored::card_17420::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17420::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Unconventional Tactics", oracle_id: Some("95ee46ec-4b60-4fea-a09b-d15c083916b3"), mana_cost: "{2}{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17421::RULES.keywords, deck_limit: authored::card_17421::RULES.deck_limit }, effect: authored::card_17421::RULES.checked_effect(), triggers: authored::card_17421::RULES.triggers, activated: authored::card_17421::RULES.activated, enters: authored::card_17421::RULES.enters, entry: authored::card_17421::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17421::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Unesh, Criosphinx Sovereign", oracle_id: Some("7492ea06-24d5-4a1f-a6ac-c33743e91aa7"), mana_cost: "{4}{U}{U}", type_line: "Legendary Creature — Sphinx", oracle_keywords: &["Flying"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17422::RULES.keywords, deck_limit: authored::card_17422::RULES.deck_limit }, effect: authored::card_17422::RULES.checked_effect(), triggers: authored::card_17422::RULES.triggers, activated: authored::card_17422::RULES.activated, enters: authored::card_17422::RULES.enters, entry: authored::card_17422::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_17422::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Unquenchable Thirst", oracle_id: Some("5f55d41a-ef93-4d4f-ab55-13ea887e7af2"), mana_cost: "{1}{U}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17423::RULES.keywords, deck_limit: authored::card_17423::RULES.deck_limit }, effect: authored::card_17423::RULES.checked_effect(), triggers: authored::card_17423::RULES.triggers, activated: authored::card_17423::RULES.activated, enters: authored::card_17423::RULES.enters, entry: authored::card_17423::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17423::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vizier of the Anointed", oracle_id: Some("cb5aa38e-6a76-4c0c-be14-3c546acd353d"), mana_cost: "{3}{U}", type_line: "Creature — Human Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17424::RULES.keywords, deck_limit: authored::card_17424::RULES.deck_limit }, effect: authored::card_17424::RULES.checked_effect(), triggers: authored::card_17424::RULES.triggers, activated: authored::card_17424::RULES.activated, enters: authored::card_17424::RULES.enters, entry: authored::card_17424::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17424::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vizier of the True", oracle_id: Some("0e31d70e-2b5e-4c32-81cf-aed2a13e8aa5"), mana_cost: "{3}{W}", type_line: "Creature — Human Cleric", oracle_keywords: &["Exert"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17425::RULES.keywords, deck_limit: authored::card_17425::RULES.deck_limit }, effect: authored::card_17425::RULES.checked_effect(), triggers: authored::card_17425::RULES.triggers, activated: authored::card_17425::RULES.activated, enters: authored::card_17425::RULES.enters, entry: authored::card_17425::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17425::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Accursed Horde", oracle_id: Some("8f3cba20-e7a4-47f4-8bce-90168ce9cc5c"), mana_cost: "{3}{B}", type_line: "Creature — Zombie", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17426::RULES.keywords, deck_limit: authored::card_17426::RULES.deck_limit }, effect: authored::card_17426::RULES.checked_effect(), triggers: authored::card_17426::RULES.triggers, activated: authored::card_17426::RULES.activated, enters: authored::card_17426::RULES.enters, entry: authored::card_17426::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_17426::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ammit Eternal", oracle_id: Some("c2f6ddc2-86bc-43da-9bdd-0c2af79c62fd"), mana_cost: "{2}{B}", type_line: "Creature — Zombie Crocodile Demon", oracle_keywords: &["Afflict"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17427::RULES.keywords, deck_limit: authored::card_17427::RULES.deck_limit }, effect: authored::card_17427::RULES.checked_effect(), triggers: authored::card_17427::RULES.triggers, activated: authored::card_17427::RULES.activated, enters: authored::card_17427::RULES.enters, entry: authored::card_17427::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_17427::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Apocalypse Demon", oracle_id: Some("5b8084b2-0c3c-4a54-86dc-41f4fe513e99"), mana_cost: "{4}{B}{B}", type_line: "Creature — Demon", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17428::RULES.keywords, deck_limit: authored::card_17428::RULES.deck_limit }, effect: authored::card_17428::RULES.checked_effect(), triggers: authored::card_17428::RULES.triggers, activated: authored::card_17428::RULES.activated, enters: authored::card_17428::RULES.enters, entry: authored::card_17428::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 4 }, rules: &authored::card_17428::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Banewhip Punisher", oracle_id: Some("d46c397c-e772-4a29-bbd2-1d7b47a461e8"), mana_cost: "{2}{B}", type_line: "Creature — Human Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17429::RULES.keywords, deck_limit: authored::card_17429::RULES.deck_limit }, effect: authored::card_17429::RULES.checked_effect(), triggers: authored::card_17429::RULES.triggers, activated: authored::card_17429::RULES.activated, enters: authored::card_17429::RULES.enters, entry: authored::card_17429::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_17429::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bontu's Last Reckoning", oracle_id: Some("c010d833-1873-4132-b4ff-8d78b3d7c2d7"), mana_cost: "{1}{B}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17430::RULES.keywords, deck_limit: authored::card_17430::RULES.deck_limit }, effect: authored::card_17430::RULES.checked_effect(), triggers: authored::card_17430::RULES.triggers, activated: authored::card_17430::RULES.activated, enters: authored::card_17430::RULES.enters, entry: authored::card_17430::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 1 }, rules: &authored::card_17430::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Burning-Fist Minotaur", oracle_id: Some("5460c76f-39dc-4db0-acf7-146d533d822b"), mana_cost: "{1}{R}", type_line: "Creature — Minotaur Wizard", oracle_keywords: &["First strike"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17431::RULES.keywords, deck_limit: authored::card_17431::RULES.deck_limit }, effect: authored::card_17431::RULES.checked_effect(), triggers: authored::card_17431::RULES.triggers, activated: authored::card_17431::RULES.activated, enters: authored::card_17431::RULES.enters, entry: authored::card_17431::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_17431::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Chandra's Defeat", oracle_id: Some("a57ad23b-cff3-45e5-98b3-1b20224aaa19"), mana_cost: "{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17432::RULES.keywords, deck_limit: authored::card_17432::RULES.deck_limit }, effect: authored::card_17432::RULES.checked_effect(), triggers: authored::card_17432::RULES.triggers, activated: authored::card_17432::RULES.activated, enters: authored::card_17432::RULES.enters, entry: authored::card_17432::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_17432::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Chaos Maw", oracle_id: Some("04f0c489-3d1e-4ee4-a0ab-7983ae643ecb"), mana_cost: "{5}{R}{R}", type_line: "Creature — Hellion", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17433::RULES.keywords, deck_limit: authored::card_17433::RULES.deck_limit }, effect: authored::card_17433::RULES.checked_effect(), triggers: authored::card_17433::RULES.triggers, activated: authored::card_17433::RULES.activated, enters: authored::card_17433::RULES.enters, entry: authored::card_17433::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 5 }, rules: &authored::card_17433::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Claim // Fame", oracle_id: Some("16da9e4b-c6ee-4e70-8653-31ca147f3b01"), mana_cost: "{B} // {1}{R}", type_line: "Sorcery // Sorcery", oracle_keywords: &["Aftermath"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17434::RULES.keywords, deck_limit: authored::card_17434::RULES.deck_limit }, effect: authored::card_17434::RULES.checked_effect(), triggers: authored::card_17434::RULES.triggers, activated: authored::card_17434::RULES.activated, enters: authored::card_17434::RULES.enters, entry: authored::card_17434::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17434::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Claim", oracle_id: Some("16da9e4b-c6ee-4e70-8653-31ca147f3b01"), mana_cost: "{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17435::RULES.keywords, deck_limit: authored::card_17435::RULES.deck_limit }, effect: authored::card_17435::RULES.checked_effect(), triggers: authored::card_17435::RULES.triggers, activated: authored::card_17435::RULES.activated, enters: authored::card_17435::RULES.enters, entry: authored::card_17435::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_17435::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fame", oracle_id: Some("16da9e4b-c6ee-4e70-8653-31ca147f3b01"), mana_cost: "{1}{R}", type_line: "Sorcery", oracle_keywords: &["Aftermath"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17436::RULES.keywords, deck_limit: authored::card_17436::RULES.deck_limit }, effect: authored::card_17436::RULES.checked_effect(), triggers: authored::card_17436::RULES.triggers, activated: authored::card_17436::RULES.activated, enters: authored::card_17436::RULES.enters, entry: authored::card_17436::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_17436::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Doomfall", oracle_id: Some("ba2c2a65-256a-46db-bf2b-b02b7d114a42"), mana_cost: "{2}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17437::RULES.keywords, deck_limit: authored::card_17437::RULES.deck_limit }, effect: authored::card_17437::RULES.checked_effect(), triggers: authored::card_17437::RULES.triggers, activated: authored::card_17437::RULES.activated, enters: authored::card_17437::RULES.enters, entry: authored::card_17437::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_17437::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dreamstealer", oracle_id: Some("bf7201e6-1b3f-40f1-9b79-44921b00b0de"), mana_cost: "{2}{B}", type_line: "Creature — Human Wizard", oracle_keywords: &["Menace", "Eternalize"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17438::RULES.keywords, deck_limit: authored::card_17438::RULES.deck_limit }, effect: authored::card_17438::RULES.checked_effect(), triggers: authored::card_17438::RULES.triggers, activated: authored::card_17438::RULES.activated, enters: authored::card_17438::RULES.enters, entry: authored::card_17438::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_17438::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Earthshaker Khenra", oracle_id: Some("df660a8e-39c2-455d-8860-522e2998a95e"), mana_cost: "{1}{R}", type_line: "Creature — Jackal Warrior", oracle_keywords: &["Haste", "Eternalize"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17439::RULES.keywords, deck_limit: authored::card_17439::RULES.deck_limit }, effect: authored::card_17439::RULES.checked_effect(), triggers: authored::card_17439::RULES.triggers, activated: authored::card_17439::RULES.activated, enters: authored::card_17439::RULES.enters, entry: authored::card_17439::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_17439::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fervent Paincaster", oracle_id: Some("1d569df1-23cf-4e01-8ef9-a1a8b815f11e"), mana_cost: "{2}{R}", type_line: "Creature — Human Wizard", oracle_keywords: &["Exert"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17440::RULES.keywords, deck_limit: authored::card_17440::RULES.deck_limit }, effect: authored::card_17440::RULES.checked_effect(), triggers: authored::card_17440::RULES.triggers, activated: authored::card_17440::RULES.activated, enters: authored::card_17440::RULES.enters, entry: authored::card_17440::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_17440::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Frontline Devastator", oracle_id: Some("5ace15b8-f853-4c44-b9c7-d307367b612c"), mana_cost: "{3}{R}", type_line: "Creature — Zombie Minotaur Warrior", oracle_keywords: &["Afflict"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17441::RULES.keywords, deck_limit: authored::card_17441::RULES.deck_limit }, effect: authored::card_17441::RULES.checked_effect(), triggers: authored::card_17441::RULES.triggers, activated: authored::card_17441::RULES.activated, enters: authored::card_17441::RULES.enters, entry: authored::card_17441::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_17441::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gilded Cerodon", oracle_id: Some("93dd5f2e-aa13-4616-bfe6-466524b274ff"), mana_cost: "{4}{R}", type_line: "Creature — Beast", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17442::RULES.keywords, deck_limit: authored::card_17442::RULES.deck_limit }, effect: authored::card_17442::RULES.checked_effect(), triggers: authored::card_17442::RULES.triggers, activated: authored::card_17442::RULES.activated, enters: authored::card_17442::RULES.enters, entry: authored::card_17442::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 4 }, rules: &authored::card_17442::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Grisly Survivor", oracle_id: Some("8fe1e619-f827-43f5-acaf-3b79aa671d1d"), mana_cost: "{2}{B}", type_line: "Creature — Minotaur Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17443::RULES.keywords, deck_limit: authored::card_17443::RULES.deck_limit }, effect: authored::card_17443::RULES.checked_effect(), triggers: authored::card_17443::RULES.triggers, activated: authored::card_17443::RULES.activated, enters: authored::card_17443::RULES.enters, entry: authored::card_17443::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_17443::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hazoret's Undying Fury", oracle_id: Some("af4d3489-6bba-4538-928c-50c9a7073813"), mana_cost: "{4}{R}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17444::RULES.keywords, deck_limit: authored::card_17444::RULES.deck_limit }, effect: authored::card_17444::RULES.checked_effect(), triggers: authored::card_17444::RULES.triggers, activated: authored::card_17444::RULES.activated, enters: authored::card_17444::RULES.enters, entry: authored::card_17444::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 4 }, rules: &authored::card_17444::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hour of Devastation", oracle_id: Some("b9ea0d4c-cd71-4817-8213-96899e1a14bb"), mana_cost: "{3}{R}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17445::RULES.keywords, deck_limit: authored::card_17445::RULES.deck_limit }, effect: authored::card_17445::RULES.checked_effect(), triggers: authored::card_17445::RULES.triggers, activated: authored::card_17445::RULES.activated, enters: authored::card_17445::RULES.enters, entry: authored::card_17445::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_17445::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hour of Glory", oracle_id: Some("d97fd43b-146f-4d13-9c45-51bceaff742e"), mana_cost: "{3}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17446::RULES.keywords, deck_limit: authored::card_17446::RULES.deck_limit }, effect: authored::card_17446::RULES.checked_effect(), triggers: authored::card_17446::RULES.triggers, activated: authored::card_17446::RULES.activated, enters: authored::card_17446::RULES.enters, entry: authored::card_17446::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_17446::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Imminent Doom", oracle_id: Some("6ded956d-30ed-49ca-8653-cbaaae676b0c"), mana_cost: "{2}{R}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17447::RULES.keywords, deck_limit: authored::card_17447::RULES.deck_limit }, effect: authored::card_17447::RULES.checked_effect(), triggers: authored::card_17447::RULES.triggers, activated: authored::card_17447::RULES.activated, enters: authored::card_17447::RULES.enters, entry: authored::card_17447::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_17447::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Inferno Jet", oracle_id: Some("50c13b38-9865-4c60-b2df-3fd6e3a9c6a2"), mana_cost: "{5}{R}", type_line: "Sorcery", oracle_keywords: &["Cycling"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17448::RULES.keywords, deck_limit: authored::card_17448::RULES.deck_limit }, effect: authored::card_17448::RULES.checked_effect(), triggers: authored::card_17448::RULES.triggers, activated: authored::card_17448::RULES.activated, enters: authored::card_17448::RULES.enters, entry: authored::card_17448::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 5 }, rules: &authored::card_17448::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Khenra Eternal", oracle_id: Some("91b46b22-8062-434b-8432-5ed1062ccaf9"), mana_cost: "{1}{B}", type_line: "Creature — Zombie Jackal Warrior", oracle_keywords: &["Afflict"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17449::RULES.keywords, deck_limit: authored::card_17449::RULES.deck_limit }, effect: authored::card_17449::RULES.checked_effect(), triggers: authored::card_17449::RULES.triggers, activated: authored::card_17449::RULES.activated, enters: authored::card_17449::RULES.enters, entry: authored::card_17449::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_17449::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Khenra Scrapper", oracle_id: Some("6ab8958b-10a2-4601-a609-7a372a47f36c"), mana_cost: "{2}{R}", type_line: "Creature — Jackal Warrior", oracle_keywords: &["Menace", "Exert"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17450::RULES.keywords, deck_limit: authored::card_17450::RULES.deck_limit }, effect: authored::card_17450::RULES.checked_effect(), triggers: authored::card_17450::RULES.triggers, activated: authored::card_17450::RULES.activated, enters: authored::card_17450::RULES.enters, entry: authored::card_17450::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_17450::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lethal Sting", oracle_id: Some("464749e1-9df2-47d0-8fcd-516f566022b5"), mana_cost: "{2}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17451::RULES.keywords, deck_limit: authored::card_17451::RULES.deck_limit }, effect: authored::card_17451::RULES.checked_effect(), triggers: authored::card_17451::RULES.triggers, activated: authored::card_17451::RULES.activated, enters: authored::card_17451::RULES.enters, entry: authored::card_17451::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_17451::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Liliana's Defeat", oracle_id: Some("7c8b38b3-b808-4ad8-b4e5-39e216063ff6"), mana_cost: "{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17452::RULES.keywords, deck_limit: authored::card_17452::RULES.deck_limit }, effect: authored::card_17452::RULES.checked_effect(), triggers: authored::card_17452::RULES.triggers, activated: authored::card_17452::RULES.activated, enters: authored::card_17452::RULES.enters, entry: authored::card_17452::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_17452::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Magmaroth", oracle_id: Some("ac5c2069-0706-4b85-a811-a522db016e3e"), mana_cost: "{3}{R}", type_line: "Creature — Elemental", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17453::RULES.keywords, deck_limit: authored::card_17453::RULES.deck_limit }, effect: authored::card_17453::RULES.checked_effect(), triggers: authored::card_17453::RULES.triggers, activated: authored::card_17453::RULES.activated, enters: authored::card_17453::RULES.enters, entry: authored::card_17453::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_17453::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Manticore Eternal", oracle_id: Some("d859e9b3-7804-418d-be95-e03a5de290ca"), mana_cost: "{3}{R}{R}", type_line: "Creature — Zombie Manticore", oracle_keywords: &["Afflict"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17454::RULES.keywords, deck_limit: authored::card_17454::RULES.deck_limit }, effect: authored::card_17454::RULES.checked_effect(), triggers: authored::card_17454::RULES.triggers, activated: authored::card_17454::RULES.activated, enters: authored::card_17454::RULES.enters, entry: authored::card_17454::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_17454::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Marauding Boneslasher", oracle_id: Some("a0bc9c88-8bec-4d92-a078-08883c82cb28"), mana_cost: "{2}{B}", type_line: "Creature — Zombie Minotaur", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17455::RULES.keywords, deck_limit: authored::card_17455::RULES.deck_limit }, effect: authored::card_17455::RULES.checked_effect(), triggers: authored::card_17455::RULES.triggers, activated: authored::card_17455::RULES.activated, enters: authored::card_17455::RULES.enters, entry: authored::card_17455::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_17455::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Merciless Eternal", oracle_id: Some("55c419e9-43f2-4d2d-8c13-057a48d47b53"), mana_cost: "{2}{B}", type_line: "Creature — Zombie Cleric", oracle_keywords: &["Afflict"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17456::RULES.keywords, deck_limit: authored::card_17456::RULES.deck_limit }, effect: authored::card_17456::RULES.checked_effect(), triggers: authored::card_17456::RULES.triggers, activated: authored::card_17456::RULES.activated, enters: authored::card_17456::RULES.enters, entry: authored::card_17456::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_17456::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Neheb, the Eternal", oracle_id: Some("b0d3fd57-1420-4dd1-8410-9d659655287f"), mana_cost: "{3}{R}{R}", type_line: "Legendary Creature — Zombie Minotaur Warrior", oracle_keywords: &["Afflict"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17457::RULES.keywords, deck_limit: authored::card_17457::RULES.deck_limit }, effect: authored::card_17457::RULES.checked_effect(), triggers: authored::card_17457::RULES.triggers, activated: authored::card_17457::RULES.activated, enters: authored::card_17457::RULES.enters, entry: authored::card_17457::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_17457::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Razaketh's Rite", oracle_id: Some("0ab0be8e-d6be-411b-827f-584bb5d03766"), mana_cost: "{3}{B}{B}", type_line: "Sorcery", oracle_keywords: &["Cycling"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17458::RULES.keywords, deck_limit: authored::card_17458::RULES.deck_limit }, effect: authored::card_17458::RULES.checked_effect(), triggers: authored::card_17458::RULES.triggers, activated: authored::card_17458::RULES.activated, enters: authored::card_17458::RULES.enters, entry: authored::card_17458::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 3 }, rules: &authored::card_17458::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Razaketh, the Foulblooded", oracle_id: Some("136c9ecb-59b4-4ef6-bcb2-7b8d3df3ee75"), mana_cost: "{5}{B}{B}{B}", type_line: "Legendary Creature — Demon", oracle_keywords: &["Flying", "Trample"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17459::RULES.keywords, deck_limit: authored::card_17459::RULES.deck_limit }, effect: authored::card_17459::RULES.checked_effect(), triggers: authored::card_17459::RULES.triggers, activated: authored::card_17459::RULES.activated, enters: authored::card_17459::RULES.enters, entry: authored::card_17459::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 3, 0, 0, 0], generic: 5 }, rules: &authored::card_17459::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sand Strangler", oracle_id: Some("c429716b-bd3a-4060-b8a3-82e3d6aecd88"), mana_cost: "{3}{R}", type_line: "Creature — Beast", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17460::RULES.keywords, deck_limit: authored::card_17460::RULES.deck_limit }, effect: authored::card_17460::RULES.checked_effect(), triggers: authored::card_17460::RULES.triggers, activated: authored::card_17460::RULES.activated, enters: authored::card_17460::RULES.enters, entry: authored::card_17460::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_17460::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Scorpion God", oracle_id: Some("aff223d4-6338-460d-a4d5-d45f522864dc"), mana_cost: "{3}{B}{R}", type_line: "Legendary Creature — God", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17461::RULES.keywords, deck_limit: authored::card_17461::RULES.deck_limit }, effect: authored::card_17461::RULES.checked_effect(), triggers: authored::card_17461::RULES.triggers, activated: authored::card_17461::RULES.activated, enters: authored::card_17461::RULES.enters, entry: authored::card_17461::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 3 }, rules: &authored::card_17461::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Torment of Hailfire", oracle_id: Some("30a0a6c2-1fbb-4784-ab96-22611d57e62c"), mana_cost: "{X}{B}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17462::RULES.keywords, deck_limit: authored::card_17462::RULES.deck_limit }, effect: authored::card_17462::RULES.checked_effect(), triggers: authored::card_17462::RULES.triggers, activated: authored::card_17462::RULES.activated, enters: authored::card_17462::RULES.enters, entry: authored::card_17462::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 0 }, rules: &authored::card_17462::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Torment of Scarabs", oracle_id: Some("4ba5bcee-fc95-4d05-965e-b1762529ec5f"), mana_cost: "{3}{B}", type_line: "Enchantment — Aura Curse", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17463::RULES.keywords, deck_limit: authored::card_17463::RULES.deck_limit }, effect: authored::card_17463::RULES.checked_effect(), triggers: authored::card_17463::RULES.triggers, activated: authored::card_17463::RULES.activated, enters: authored::card_17463::RULES.enters, entry: authored::card_17463::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_17463::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Torment of Venom", oracle_id: Some("9e9a7f0b-ffba-43d6-892a-95fd0b8b39f8"), mana_cost: "{2}{B}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17464::RULES.keywords, deck_limit: authored::card_17464::RULES.deck_limit }, effect: authored::card_17464::RULES.checked_effect(), triggers: authored::card_17464::RULES.triggers, activated: authored::card_17464::RULES.activated, enters: authored::card_17464::RULES.enters, entry: authored::card_17464::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 2 }, rules: &authored::card_17464::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vile Manifestation", oracle_id: Some("3d747c43-a09b-4209-b042-2b89156612d8"), mana_cost: "{1}{B}", type_line: "Creature — Horror", oracle_keywords: &["Cycling"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17465::RULES.keywords, deck_limit: authored::card_17465::RULES.deck_limit }, effect: authored::card_17465::RULES.checked_effect(), triggers: authored::card_17465::RULES.triggers, activated: authored::card_17465::RULES.activated, enters: authored::card_17465::RULES.enters, entry: authored::card_17465::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_17465::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wasp of the Bitter End", oracle_id: Some("9331cfd7-a818-45ed-9e4a-4d3c381052e0"), mana_cost: "{1}{B}", type_line: "Creature — Insect Horror", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17466::RULES.keywords, deck_limit: authored::card_17466::RULES.deck_limit }, effect: authored::card_17466::RULES.checked_effect(), triggers: authored::card_17466::RULES.triggers, activated: authored::card_17466::RULES.activated, enters: authored::card_17466::RULES.enters, entry: authored::card_17466::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_17466::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wildfire Eternal", oracle_id: Some("195736a9-d8b0-4c74-abe9-0289aa83c67d"), mana_cost: "{3}{R}", type_line: "Creature — Zombie Jackal Cleric", oracle_keywords: &["Afflict"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17467::RULES.keywords, deck_limit: authored::card_17467::RULES.deck_limit }, effect: authored::card_17467::RULES.checked_effect(), triggers: authored::card_17467::RULES.triggers, activated: authored::card_17467::RULES.activated, enters: authored::card_17467::RULES.enters, entry: authored::card_17467::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_17467::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wretched Camel", oracle_id: Some("525d1562-4fb6-4df3-ab6d-ab6a94c866e0"), mana_cost: "{1}{B}", type_line: "Creature — Zombie Camel", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17468::RULES.keywords, deck_limit: authored::card_17468::RULES.deck_limit }, effect: authored::card_17468::RULES.checked_effect(), triggers: authored::card_17468::RULES.triggers, activated: authored::card_17468::RULES.activated, enters: authored::card_17468::RULES.enters, entry: authored::card_17468::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_17468::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Appeal // Authority", oracle_id: Some("3ecc4b57-3e0c-48b8-9952-e4b63b6bc45d"), mana_cost: "{G} // {1}{W}", type_line: "Sorcery // Sorcery", oracle_keywords: &["Aftermath"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17469::RULES.keywords, deck_limit: authored::card_17469::RULES.deck_limit }, effect: authored::card_17469::RULES.checked_effect(), triggers: authored::card_17469::RULES.triggers, activated: authored::card_17469::RULES.activated, enters: authored::card_17469::RULES.enters, entry: authored::card_17469::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17469::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Appeal", oracle_id: Some("3ecc4b57-3e0c-48b8-9952-e4b63b6bc45d"), mana_cost: "{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17470::RULES.keywords, deck_limit: authored::card_17470::RULES.deck_limit }, effect: authored::card_17470::RULES.checked_effect(), triggers: authored::card_17470::RULES.triggers, activated: authored::card_17470::RULES.activated, enters: authored::card_17470::RULES.enters, entry: authored::card_17470::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_17470::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Authority", oracle_id: Some("3ecc4b57-3e0c-48b8-9952-e4b63b6bc45d"), mana_cost: "{1}{W}", type_line: "Sorcery", oracle_keywords: &["Aftermath"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17471::RULES.keywords, deck_limit: authored::card_17471::RULES.deck_limit }, effect: authored::card_17471::RULES.checked_effect(), triggers: authored::card_17471::RULES.triggers, activated: authored::card_17471::RULES.activated, enters: authored::card_17471::RULES.enters, entry: authored::card_17471::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17471::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Avid Reclaimer", oracle_id: Some("a94bb381-74e2-488f-896d-a017a2b568ab"), mana_cost: "{2}{G}", type_line: "Creature — Human Druid", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17472::RULES.keywords, deck_limit: authored::card_17472::RULES.deck_limit }, effect: authored::card_17472::RULES.checked_effect(), triggers: authored::card_17472::RULES.triggers, activated: authored::card_17472::RULES.activated, enters: authored::card_17472::RULES.enters, entry: authored::card_17472::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_17472::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Consign // Oblivion", oracle_id: Some("8fe7436b-2467-486e-8a2d-7cbf21a65da9"), mana_cost: "{1}{U} // {4}{B}", type_line: "Instant // Sorcery", oracle_keywords: &["Aftermath"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17473::RULES.keywords, deck_limit: authored::card_17473::RULES.deck_limit }, effect: authored::card_17473::RULES.checked_effect(), triggers: authored::card_17473::RULES.triggers, activated: authored::card_17473::RULES.activated, enters: authored::card_17473::RULES.enters, entry: authored::card_17473::RULES.entry, kind: 12, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17473::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Consign", oracle_id: Some("8fe7436b-2467-486e-8a2d-7cbf21a65da9"), mana_cost: "{1}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17474::RULES.keywords, deck_limit: authored::card_17474::RULES.deck_limit }, effect: authored::card_17474::RULES.checked_effect(), triggers: authored::card_17474::RULES.triggers, activated: authored::card_17474::RULES.activated, enters: authored::card_17474::RULES.enters, entry: authored::card_17474::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17474::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Oblivion", oracle_id: Some("8fe7436b-2467-486e-8a2d-7cbf21a65da9"), mana_cost: "{4}{B}", type_line: "Sorcery", oracle_keywords: &["Aftermath"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17475::RULES.keywords, deck_limit: authored::card_17475::RULES.deck_limit }, effect: authored::card_17475::RULES.checked_effect(), triggers: authored::card_17475::RULES.triggers, activated: authored::card_17475::RULES.activated, enters: authored::card_17475::RULES.enters, entry: authored::card_17475::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_17475::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Devotee of Strength", oracle_id: Some("a6d8f944-f516-49d7-9aa8-77b98e862d6a"), mana_cost: "{2}{G}", type_line: "Creature — Snake Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17476::RULES.keywords, deck_limit: authored::card_17476::RULES.deck_limit }, effect: authored::card_17476::RULES.checked_effect(), triggers: authored::card_17476::RULES.triggers, activated: authored::card_17476::RULES.activated, enters: authored::card_17476::RULES.enters, entry: authored::card_17476::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_17476::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Driven // Despair", oracle_id: Some("87fca901-678d-4c9a-be4a-9dce2a53074b"), mana_cost: "{1}{G} // {1}{B}", type_line: "Sorcery // Sorcery", oracle_keywords: &["Aftermath"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17477::RULES.keywords, deck_limit: authored::card_17477::RULES.deck_limit }, effect: authored::card_17477::RULES.checked_effect(), triggers: authored::card_17477::RULES.triggers, activated: authored::card_17477::RULES.activated, enters: authored::card_17477::RULES.enters, entry: authored::card_17477::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17477::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Driven", oracle_id: Some("87fca901-678d-4c9a-be4a-9dce2a53074b"), mana_cost: "{1}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17478::RULES.keywords, deck_limit: authored::card_17478::RULES.deck_limit }, effect: authored::card_17478::RULES.checked_effect(), triggers: authored::card_17478::RULES.triggers, activated: authored::card_17478::RULES.activated, enters: authored::card_17478::RULES.enters, entry: authored::card_17478::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_17478::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Despair", oracle_id: Some("87fca901-678d-4c9a-be4a-9dce2a53074b"), mana_cost: "{1}{B}", type_line: "Sorcery", oracle_keywords: &["Aftermath"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17479::RULES.keywords, deck_limit: authored::card_17479::RULES.deck_limit }, effect: authored::card_17479::RULES.checked_effect(), triggers: authored::card_17479::RULES.triggers, activated: authored::card_17479::RULES.activated, enters: authored::card_17479::RULES.enters, entry: authored::card_17479::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_17479::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dune Diviner", oracle_id: Some("4bf308fc-a54e-4fba-b0fd-3bedb4db3b18"), mana_cost: "{2}{G}", type_line: "Creature — Snake Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17480::RULES.keywords, deck_limit: authored::card_17480::RULES.deck_limit }, effect: authored::card_17480::RULES.checked_effect(), triggers: authored::card_17480::RULES.triggers, activated: authored::card_17480::RULES.activated, enters: authored::card_17480::RULES.enters, entry: authored::card_17480::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_17480::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Grind // Dust", oracle_id: Some("ab5b697b-ab62-4ee7-a10e-cc937fef3095"), mana_cost: "{1}{B} // {3}{W}", type_line: "Sorcery // Sorcery", oracle_keywords: &["Aftermath"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17481::RULES.keywords, deck_limit: authored::card_17481::RULES.deck_limit }, effect: authored::card_17481::RULES.checked_effect(), triggers: authored::card_17481::RULES.triggers, activated: authored::card_17481::RULES.activated, enters: authored::card_17481::RULES.enters, entry: authored::card_17481::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17481::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Grind", oracle_id: Some("ab5b697b-ab62-4ee7-a10e-cc937fef3095"), mana_cost: "{1}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17482::RULES.keywords, deck_limit: authored::card_17482::RULES.deck_limit }, effect: authored::card_17482::RULES.checked_effect(), triggers: authored::card_17482::RULES.triggers, activated: authored::card_17482::RULES.activated, enters: authored::card_17482::RULES.enters, entry: authored::card_17482::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_17482::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dust", oracle_id: Some("ab5b697b-ab62-4ee7-a10e-cc937fef3095"), mana_cost: "{3}{W}", type_line: "Sorcery", oracle_keywords: &["Aftermath"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17483::RULES.keywords, deck_limit: authored::card_17483::RULES.deck_limit }, effect: authored::card_17483::RULES.checked_effect(), triggers: authored::card_17483::RULES.triggers, activated: authored::card_17483::RULES.activated, enters: authored::card_17483::RULES.enters, entry: authored::card_17483::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17483::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hope Tender", oracle_id: Some("6f377da9-7d7b-4407-8846-75a12b4dd72d"), mana_cost: "{1}{G}", type_line: "Creature — Human Druid", oracle_keywords: &["Exert"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17484::RULES.keywords, deck_limit: authored::card_17484::RULES.deck_limit }, effect: authored::card_17484::RULES.checked_effect(), triggers: authored::card_17484::RULES.triggers, activated: authored::card_17484::RULES.activated, enters: authored::card_17484::RULES.enters, entry: authored::card_17484::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_17484::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hour of Promise", oracle_id: Some("51ff3e53-90bb-41bf-80e4-bb3fd51d574a"), mana_cost: "{4}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17485::RULES.keywords, deck_limit: authored::card_17485::RULES.deck_limit }, effect: authored::card_17485::RULES.checked_effect(), triggers: authored::card_17485::RULES.triggers, activated: authored::card_17485::RULES.activated, enters: authored::card_17485::RULES.enters, entry: authored::card_17485::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_17485::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Leave // Chance", oracle_id: Some("dff5d16f-3a41-4873-8188-076e77f18c75"), mana_cost: "{1}{W} // {3}{R}", type_line: "Instant // Sorcery", oracle_keywords: &["Aftermath"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17486::RULES.keywords, deck_limit: authored::card_17486::RULES.deck_limit }, effect: authored::card_17486::RULES.checked_effect(), triggers: authored::card_17486::RULES.triggers, activated: authored::card_17486::RULES.activated, enters: authored::card_17486::RULES.enters, entry: authored::card_17486::RULES.entry, kind: 12, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17486::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Leave", oracle_id: Some("dff5d16f-3a41-4873-8188-076e77f18c75"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17487::RULES.keywords, deck_limit: authored::card_17487::RULES.deck_limit }, effect: authored::card_17487::RULES.checked_effect(), triggers: authored::card_17487::RULES.triggers, activated: authored::card_17487::RULES.activated, enters: authored::card_17487::RULES.enters, entry: authored::card_17487::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17487::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Chance", oracle_id: Some("dff5d16f-3a41-4873-8188-076e77f18c75"), mana_cost: "{3}{R}", type_line: "Sorcery", oracle_keywords: &["Aftermath"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17488::RULES.keywords, deck_limit: authored::card_17488::RULES.deck_limit }, effect: authored::card_17488::RULES.checked_effect(), triggers: authored::card_17488::RULES.triggers, activated: authored::card_17488::RULES.activated, enters: authored::card_17488::RULES.enters, entry: authored::card_17488::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_17488::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Majestic Myriarch", oracle_id: Some("c39dca94-3849-4edb-bba9-e7a2eefa5021"), mana_cost: "{4}{G}", type_line: "Creature — Chimera", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17489::RULES.keywords, deck_limit: authored::card_17489::RULES.deck_limit }, effect: authored::card_17489::RULES.checked_effect(), triggers: authored::card_17489::RULES.triggers, activated: authored::card_17489::RULES.activated, enters: authored::card_17489::RULES.enters, entry: authored::card_17489::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_17489::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nicol Bolas, God-Pharaoh", oracle_id: Some("cb33e07b-9599-4979-991f-df0c43ddac31"), mana_cost: "{4}{U}{B}{R}", type_line: "Legendary Planeswalker — Bolas", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17490::RULES.keywords, deck_limit: authored::card_17490::RULES.deck_limit }, effect: authored::card_17490::RULES.checked_effect(), triggers: authored::card_17490::RULES.triggers, activated: authored::card_17490::RULES.activated, enters: authored::card_17490::RULES.enters, entry: authored::card_17490::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 1, 1, 1, 0, 0], generic: 4 }, rules: &authored::card_17490::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nicol Bolas, the Deceiver", oracle_id: Some("524b00ea-0372-40f9-a6a1-76a8497a1ea6"), mana_cost: "{5}{U}{B}{R}", type_line: "Legendary Planeswalker — Bolas", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17491::RULES.keywords, deck_limit: authored::card_17491::RULES.deck_limit }, effect: authored::card_17491::RULES.checked_effect(), triggers: authored::card_17491::RULES.triggers, activated: authored::card_17491::RULES.activated, enters: authored::card_17491::RULES.enters, entry: authored::card_17491::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 1, 1, 1, 0, 0], generic: 5 }, rules: &authored::card_17491::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nissa's Defeat", oracle_id: Some("5f808e3b-6b69-4b46-8a92-36d960527acc"), mana_cost: "{2}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17492::RULES.keywords, deck_limit: authored::card_17492::RULES.deck_limit }, effect: authored::card_17492::RULES.checked_effect(), triggers: authored::card_17492::RULES.triggers, activated: authored::card_17492::RULES.activated, enters: authored::card_17492::RULES.enters, entry: authored::card_17492::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_17492::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nissa's Encouragement", oracle_id: Some("55e897e9-5c70-4e32-8f24-3e0fefa319cd"), mana_cost: "{4}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17493::RULES.keywords, deck_limit: authored::card_17493::RULES.deck_limit }, effect: authored::card_17493::RULES.checked_effect(), triggers: authored::card_17493::RULES.triggers, activated: authored::card_17493::RULES.activated, enters: authored::card_17493::RULES.enters, entry: authored::card_17493::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_17493::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nissa, Genesis Mage", oracle_id: Some("ac905661-37c4-495a-ac76-96032c23a144"), mana_cost: "{5}{G}{G}", type_line: "Legendary Planeswalker — Nissa", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17494::RULES.keywords, deck_limit: authored::card_17494::RULES.deck_limit }, effect: authored::card_17494::RULES.checked_effect(), triggers: authored::card_17494::RULES.triggers, activated: authored::card_17494::RULES.activated, enters: authored::card_17494::RULES.enters, entry: authored::card_17494::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 5 }, rules: &authored::card_17494::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Obelisk Spider", oracle_id: Some("f7289e62-ce5e-4f11-8d64-9fb62531b578"), mana_cost: "{1}{B}{G}", type_line: "Creature — Spider", oracle_keywords: &["Reach"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17495::RULES.keywords, deck_limit: authored::card_17495::RULES.deck_limit }, effect: authored::card_17495::RULES.checked_effect(), triggers: authored::card_17495::RULES.triggers, activated: authored::card_17495::RULES.activated, enters: authored::card_17495::RULES.enters, entry: authored::card_17495::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 1 }, rules: &authored::card_17495::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pride Sovereign", oracle_id: Some("a131c32d-2b4f-4ee4-aab2-ab05ab010978"), mana_cost: "{2}{G}", type_line: "Creature — Cat", oracle_keywords: &["Exert"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17496::RULES.keywords, deck_limit: authored::card_17496::RULES.deck_limit }, effect: authored::card_17496::RULES.checked_effect(), triggers: authored::card_17496::RULES.triggers, activated: authored::card_17496::RULES.activated, enters: authored::card_17496::RULES.enters, entry: authored::card_17496::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_17496::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Quarry Beetle", oracle_id: Some("fff66029-24bb-4354-a650-99a205fd168f"), mana_cost: "{4}{G}", type_line: "Creature — Insect", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17497::RULES.keywords, deck_limit: authored::card_17497::RULES.deck_limit }, effect: authored::card_17497::RULES.checked_effect(), triggers: authored::card_17497::RULES.triggers, activated: authored::card_17497::RULES.activated, enters: authored::card_17497::RULES.enters, entry: authored::card_17497::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_17497::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ramunap Excavator", oracle_id: Some("4f819ba4-52ef-4fdd-8e4c-5ae3b2f44db5"), mana_cost: "{2}{G}", type_line: "Creature — Snake Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17498::RULES.keywords, deck_limit: authored::card_17498::RULES.deck_limit }, effect: authored::card_17498::RULES.checked_effect(), triggers: authored::card_17498::RULES.triggers, activated: authored::card_17498::RULES.activated, enters: authored::card_17498::RULES.enters, entry: authored::card_17498::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_17498::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ramunap Hydra", oracle_id: Some("a2dadaf5-eaa1-4c43-9e21-bb2334ceb918"), mana_cost: "{3}{G}", type_line: "Creature — Snake Hydra", oracle_keywords: &["Reach", "Vigilance", "Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17499::RULES.keywords, deck_limit: authored::card_17499::RULES.deck_limit }, effect: authored::card_17499::RULES.checked_effect(), triggers: authored::card_17499::RULES.triggers, activated: authored::card_17499::RULES.activated, enters: authored::card_17499::RULES.enters, entry: authored::card_17499::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_17499::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Reason // Believe", oracle_id: Some("e2b152ea-82d5-465e-8e13-3d62aacd6692"), mana_cost: "{U} // {4}{G}", type_line: "Sorcery // Sorcery", oracle_keywords: &["Aftermath", "Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17500::RULES.keywords, deck_limit: authored::card_17500::RULES.deck_limit }, effect: authored::card_17500::RULES.checked_effect(), triggers: authored::card_17500::RULES.triggers, activated: authored::card_17500::RULES.activated, enters: authored::card_17500::RULES.enters, entry: authored::card_17500::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17500::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Reason", oracle_id: Some("e2b152ea-82d5-465e-8e13-3d62aacd6692"), mana_cost: "{U}", type_line: "Sorcery", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17501::RULES.keywords, deck_limit: authored::card_17501::RULES.deck_limit }, effect: authored::card_17501::RULES.checked_effect(), triggers: authored::card_17501::RULES.triggers, activated: authored::card_17501::RULES.activated, enters: authored::card_17501::RULES.enters, entry: authored::card_17501::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17501::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Believe", oracle_id: Some("e2b152ea-82d5-465e-8e13-3d62aacd6692"), mana_cost: "{4}{G}", type_line: "Sorcery", oracle_keywords: &["Aftermath"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17502::RULES.keywords, deck_limit: authored::card_17502::RULES.deck_limit }, effect: authored::card_17502::RULES.checked_effect(), triggers: authored::card_17502::RULES.triggers, activated: authored::card_17502::RULES.activated, enters: authored::card_17502::RULES.enters, entry: authored::card_17502::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_17502::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Refuse // Cooperate", oracle_id: Some("7db22241-fe43-4071-9af9-de1cf394f7f5"), mana_cost: "{3}{R} // {2}{U}", type_line: "Instant // Instant", oracle_keywords: &["Aftermath"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17503::RULES.keywords, deck_limit: authored::card_17503::RULES.deck_limit }, effect: authored::card_17503::RULES.checked_effect(), triggers: authored::card_17503::RULES.triggers, activated: authored::card_17503::RULES.activated, enters: authored::card_17503::RULES.enters, entry: authored::card_17503::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17503::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Refuse", oracle_id: Some("7db22241-fe43-4071-9af9-de1cf394f7f5"), mana_cost: "{3}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17504::RULES.keywords, deck_limit: authored::card_17504::RULES.deck_limit }, effect: authored::card_17504::RULES.checked_effect(), triggers: authored::card_17504::RULES.triggers, activated: authored::card_17504::RULES.activated, enters: authored::card_17504::RULES.enters, entry: authored::card_17504::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_17504::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cooperate", oracle_id: Some("7db22241-fe43-4071-9af9-de1cf394f7f5"), mana_cost: "{2}{U}", type_line: "Instant", oracle_keywords: &["Aftermath"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17505::RULES.keywords, deck_limit: authored::card_17505::RULES.deck_limit }, effect: authored::card_17505::RULES.checked_effect(), triggers: authored::card_17505::RULES.triggers, activated: authored::card_17505::RULES.activated, enters: authored::card_17505::RULES.enters, entry: authored::card_17505::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17505::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Resilient Khenra", oracle_id: Some("eb23f999-e7f9-4082-b322-5b00ba64b458"), mana_cost: "{1}{G}", type_line: "Creature — Jackal Wizard", oracle_keywords: &["Eternalize"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17506::RULES.keywords, deck_limit: authored::card_17506::RULES.deck_limit }, effect: authored::card_17506::RULES.checked_effect(), triggers: authored::card_17506::RULES.triggers, activated: authored::card_17506::RULES.activated, enters: authored::card_17506::RULES.enters, entry: authored::card_17506::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_17506::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Resolute Survivors", oracle_id: Some("3d699db7-cc52-4ee3-947b-0ba291bf037a"), mana_cost: "{1}{R}{W}", type_line: "Creature — Human Warrior", oracle_keywords: &["Exert"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17507::RULES.keywords, deck_limit: authored::card_17507::RULES.deck_limit }, effect: authored::card_17507::RULES.checked_effect(), triggers: authored::card_17507::RULES.triggers, activated: authored::card_17507::RULES.activated, enters: authored::card_17507::RULES.enters, entry: authored::card_17507::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_17507::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rhonas's Last Stand", oracle_id: Some("01c729d7-9b80-479d-8d30-ae47c76c2c50"), mana_cost: "{G}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17508::RULES.keywords, deck_limit: authored::card_17508::RULES.deck_limit }, effect: authored::card_17508::RULES.checked_effect(), triggers: authored::card_17508::RULES.triggers, activated: authored::card_17508::RULES.activated, enters: authored::card_17508::RULES.enters, entry: authored::card_17508::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 0 }, rules: &authored::card_17508::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rhonas's Stalwart", oracle_id: Some("8c95230b-7a4a-4293-ab5f-2070d951082b"), mana_cost: "{1}{G}", type_line: "Creature — Human Warrior", oracle_keywords: &["Exert"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17509::RULES.keywords, deck_limit: authored::card_17509::RULES.deck_limit }, effect: authored::card_17509::RULES.checked_effect(), triggers: authored::card_17509::RULES.triggers, activated: authored::card_17509::RULES.activated, enters: authored::card_17509::RULES.enters, entry: authored::card_17509::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_17509::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "River Hoopoe", oracle_id: Some("058bbc0a-9c09-4c98-8735-83255a71bbca"), mana_cost: "{G}{U}", type_line: "Creature — Bird", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17510::RULES.keywords, deck_limit: authored::card_17510::RULES.deck_limit }, effect: authored::card_17510::RULES.checked_effect(), triggers: authored::card_17510::RULES.triggers, activated: authored::card_17510::RULES.activated, enters: authored::card_17510::RULES.enters, entry: authored::card_17510::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_17510::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Samut, the Tested", oracle_id: Some("fffdc2ac-bde4-4e4c-a5bd-0e6c6e49ad91"), mana_cost: "{2}{R}{G}", type_line: "Legendary Planeswalker — Samut", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17511::RULES.keywords, deck_limit: authored::card_17511::RULES.deck_limit }, effect: authored::card_17511::RULES.checked_effect(), triggers: authored::card_17511::RULES.triggers, activated: authored::card_17511::RULES.activated, enters: authored::card_17511::RULES.enters, entry: authored::card_17511::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 2 }, rules: &authored::card_17511::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sidewinder Naga", oracle_id: Some("92247856-35a4-4c1d-90bc-fa0d28524ecd"), mana_cost: "{2}{G}", type_line: "Creature — Snake Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17512::RULES.keywords, deck_limit: authored::card_17512::RULES.deck_limit }, effect: authored::card_17512::RULES.checked_effect(), triggers: authored::card_17512::RULES.triggers, activated: authored::card_17512::RULES.activated, enters: authored::card_17512::RULES.enters, entry: authored::card_17512::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_17512::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sifter Wurm", oracle_id: Some("ed36b1f6-2922-46a9-b48d-b9ebedb9a142"), mana_cost: "{5}{G}{G}", type_line: "Creature — Wurm", oracle_keywords: &["Trample", "Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17513::RULES.keywords, deck_limit: authored::card_17513::RULES.deck_limit }, effect: authored::card_17513::RULES.checked_effect(), triggers: authored::card_17513::RULES.triggers, activated: authored::card_17513::RULES.activated, enters: authored::card_17513::RULES.enters, entry: authored::card_17513::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 5 }, rules: &authored::card_17513::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Struggle // Survive", oracle_id: Some("0b1f2522-960c-405f-9622-4cadbc7ba545"), mana_cost: "{2}{R} // {1}{G}", type_line: "Instant // Sorcery", oracle_keywords: &["Aftermath"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17514::RULES.keywords, deck_limit: authored::card_17514::RULES.deck_limit }, effect: authored::card_17514::RULES.checked_effect(), triggers: authored::card_17514::RULES.triggers, activated: authored::card_17514::RULES.activated, enters: authored::card_17514::RULES.enters, entry: authored::card_17514::RULES.entry, kind: 12, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17514::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Struggle", oracle_id: Some("0b1f2522-960c-405f-9622-4cadbc7ba545"), mana_cost: "{2}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17515::RULES.keywords, deck_limit: authored::card_17515::RULES.deck_limit }, effect: authored::card_17515::RULES.checked_effect(), triggers: authored::card_17515::RULES.triggers, activated: authored::card_17515::RULES.activated, enters: authored::card_17515::RULES.enters, entry: authored::card_17515::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_17515::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Survive", oracle_id: Some("0b1f2522-960c-405f-9622-4cadbc7ba545"), mana_cost: "{1}{G}", type_line: "Sorcery", oracle_keywords: &["Aftermath"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17516::RULES.keywords, deck_limit: authored::card_17516::RULES.deck_limit }, effect: authored::card_17516::RULES.checked_effect(), triggers: authored::card_17516::RULES.triggers, activated: authored::card_17516::RULES.activated, enters: authored::card_17516::RULES.enters, entry: authored::card_17516::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_17516::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tenacious Hunter", oracle_id: Some("8c7436fa-4802-405b-ba45-4e14f14a3d8e"), mana_cost: "{2}{G}{G}", type_line: "Creature — Crocodile", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17517::RULES.keywords, deck_limit: authored::card_17517::RULES.deck_limit }, effect: authored::card_17517::RULES.checked_effect(), triggers: authored::card_17517::RULES.triggers, activated: authored::card_17517::RULES.activated, enters: authored::card_17517::RULES.enters, entry: authored::card_17517::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 2 }, rules: &authored::card_17517::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Locust God", oracle_id: Some("e025a714-02da-4b0c-8021-cf3e8dc9b19e"), mana_cost: "{4}{U}{R}", type_line: "Legendary Creature — God", oracle_keywords: &["Flying"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17518::RULES.keywords, deck_limit: authored::card_17518::RULES.deck_limit }, effect: authored::card_17518::RULES.checked_effect(), triggers: authored::card_17518::RULES.triggers, activated: authored::card_17518::RULES.activated, enters: authored::card_17518::RULES.enters, entry: authored::card_17518::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 4 }, rules: &authored::card_17518::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Scarab God", oracle_id: Some("c75e55f2-fd6c-4816-9d96-21eeb8369aff"), mana_cost: "{3}{U}{B}", type_line: "Legendary Creature — God", oracle_keywords: &["Scry"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17519::RULES.keywords, deck_limit: authored::card_17519::RULES.deck_limit }, effect: authored::card_17519::RULES.checked_effect(), triggers: authored::card_17519::RULES.triggers, activated: authored::card_17519::RULES.activated, enters: authored::card_17519::RULES.enters, entry: authored::card_17519::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_17519::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Uncage the Menagerie", oracle_id: Some("d2043685-f091-444f-9c35-d238afa24d7b"), mana_cost: "{X}{G}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17520::RULES.keywords, deck_limit: authored::card_17520::RULES.deck_limit }, effect: authored::card_17520::RULES.checked_effect(), triggers: authored::card_17520::RULES.triggers, activated: authored::card_17520::RULES.activated, enters: authored::card_17520::RULES.enters, entry: authored::card_17520::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 0 }, rules: &authored::card_17520::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Unraveling Mummy", oracle_id: Some("ea30f395-86fc-444f-8c9e-b9876287084e"), mana_cost: "{1}{W}{B}", type_line: "Creature — Zombie", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17521::RULES.keywords, deck_limit: authored::card_17521::RULES.deck_limit }, effect: authored::card_17521::RULES.checked_effect(), triggers: authored::card_17521::RULES.triggers, activated: authored::card_17521::RULES.activated, enters: authored::card_17521::RULES.enters, entry: authored::card_17521::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_17521::RULES },
];
}
pub use cards::ENTRIES;
