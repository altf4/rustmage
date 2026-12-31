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
pub(super) mod card_18372 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/token_kor_ally.rs"));
const _: () = assert!(matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18373 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/captain_s_claws.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18374 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/chitinous_cloak.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18375 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/corrupted_crossroads.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18376 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/deceiver_of_form.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18377 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/eldrazi_mimic.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18378 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/endbringer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18379 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/hissing_quagmire.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18380 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/kozilek_s_pathfinder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18381 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/kozilek_the_great_distortion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18382 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/matter_reshaper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18383 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/mirrorpool.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18384 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/needle_spires.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18385 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/reality_smasher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18386 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/ruins_of_oran_rief.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18387 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/sea_gate_wreckage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18388 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/spatial_contortion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18389 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/stoneforge_masterwork.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18390 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/thought_knot_seer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18391 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/walker_of_the_wastes.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18392 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/wandering_fumarole.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18393 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/warping_wail.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18394 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/token_knight_ally.rs"));
const _: () = assert!(matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18395 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/token_octopus.rs"));
const _: () = assert!(matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18396 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/abstruse_interference.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18397 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/allied_reinforcements.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18398 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/blinding_drone.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18399 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/call_the_gatewatch.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18400 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/comparative_analysis.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18401 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/containment_membrane.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18402 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/crush_of_tentacles.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18403 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/cultivator_drone.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18404 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/cyclone_sire.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18405 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/dazzling_reflection.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18406 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/deepfathom_skulker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18407 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/dimensional_infiltrator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18408 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/eldrazi_displacer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18409 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/expedition_raptor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18410 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/general_tazri.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18411 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/gift_of_tusks.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18412 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/gravity_negator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18413 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/grip_of_the_roil.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18414 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/hedron_alignment.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18415 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/immolating_glare.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18416 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/iona_s_blessing.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18417 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/jwar_isle_avenger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18418 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/linvala_the_preserver.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18419 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/munda_s_vanguard.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18420 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/oath_of_gideon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18421 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/oath_of_jace.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18422 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/ondu_war_cleric.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18423 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/overwhelming_denial.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18424 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/prophet_of_distortion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18425 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/relief_captain.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18426 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/roiling_waters.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18427 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/shoulder_to_shoulder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18428 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/slip_through_space.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18429 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/spawnbinder_mage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18430 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/steppe_glider.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18431 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/stone_haven_outfitter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18432 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/stoneforge_acolyte.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18433 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/sweep_away.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18434 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/thought_harvester.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18435 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/unity_of_purpose.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18436 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/void_shatter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18437 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/wall_of_resurgence.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18438 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/token_red_elemental.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18439 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/akoum_flameseeker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18440 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/bearer_of_silence.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18441 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/boulder_salvo.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18442 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/chandra_flamecaller.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18443 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/consuming_sinkhole.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18444 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/devour_in_flames.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18445 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/drana_s_chosen.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18446 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/dread_defiler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18447 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/eldrazi_aggressor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18448 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/eldrazi_obligator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18449 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/embodiment_of_fury.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18450 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/essence_depleter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18451 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/fall_of_the_titans.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18452 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/flaying_tendrils.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18453 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/goblin_dark_dwellers.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18454 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/goblin_freerunner.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18455 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/havoc_sower.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18456 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/immobilizer_eldrazi.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18457 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/inverter_of_truth.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18458 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/kalitas_traitor_of_ghet.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18459 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/kazuul_s_toll_collector.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18460 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/kozilek_s_return.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18461 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/kozilek_s_shrieker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18462 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/kozilek_s_translator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18463 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/malakir_soothsayer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18464 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/maw_of_kozilek.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18465 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/null_caller.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18466 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/oath_of_chandra.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18467 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/oblivion_strike.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18468 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/press_into_service.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18469 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/pyromancer_s_assault.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18470 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/reality_hemorrhage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18471 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/reaver_drone.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18472 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/reckless_bushwhacker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18473 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/remorseless_punishment.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18474 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/sifter_of_skulls.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18475 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/sky_scourer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18476 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/slaughter_drone.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18477 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/tears_of_valakut.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18478 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/tyrant_of_valakut.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18479 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/unnatural_endurance.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18480 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/visions_of_brutality.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18481 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/witness_the_end.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18482 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/zada_s_commando.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18483 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/zulaport_chainmage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18484 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/baloth_null.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18485 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/baloth_pup.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18486 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/birthing_hulk.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18487 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/bonds_of_mortality.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18488 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/cliffhaven_vampire.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18489 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/embodiment_of_insight.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18490 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/flayer_drone.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18491 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/gladehart_cavalry.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18492 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/harvester_troll.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18493 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/joraga_auxiliary.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18494 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/jori_en_ruin_diver.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18495 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/lead_by_example.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18496 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/mina_and_denn_wildborn.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18497 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/mindmelter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18498 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/nissa_s_judgment.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18499 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/nissa_voice_of_zendikar.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18500 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/oath_of_nissa.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18501 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/reflector_mage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18502 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/relentless_hunter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18503 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/ruin_in_their_wake.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18504 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/saddleback_lagac.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18505 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/scion_summoner.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18506 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/seed_guardian.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18507 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/stalking_drone.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18508 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/stormchaser_mage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18509 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/sylvan_advocate.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18510 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/vile_redeemer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18511 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/void_grafter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18512 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/weapons_trainer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18513 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/world_breaker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18514 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ogw/zendikar_resurgent.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
}
#[rustfmt::skip]
pub static ENTRIES: [CatalogueEntry; 143] = [
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/ogw-kor-ally", oracle_id: None, mana_cost: "", type_line: "Creature — Kor Ally", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18372::RULES.keywords, deck_limit: authored::card_18372::RULES.deck_limit }, effect: authored::card_18372::RULES.checked_effect(), triggers: authored::card_18372::RULES.triggers, activated: authored::card_18372::RULES.activated, enters: authored::card_18372::RULES.enters, entry: authored::card_18372::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18372::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Captain's Claws", oracle_id: Some("4cacd7de-83ac-4767-b6f2-f5a89f04a0b9"), mana_cost: "{2}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18373::RULES.keywords, deck_limit: authored::card_18373::RULES.deck_limit }, effect: authored::card_18373::RULES.checked_effect(), triggers: authored::card_18373::RULES.triggers, activated: authored::card_18373::RULES.activated, enters: authored::card_18373::RULES.enters, entry: authored::card_18373::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18373::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Chitinous Cloak", oracle_id: Some("d5487098-fd24-49af-9634-4827a5c2eac4"), mana_cost: "{3}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18374::RULES.keywords, deck_limit: authored::card_18374::RULES.deck_limit }, effect: authored::card_18374::RULES.checked_effect(), triggers: authored::card_18374::RULES.triggers, activated: authored::card_18374::RULES.activated, enters: authored::card_18374::RULES.enters, entry: authored::card_18374::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18374::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Corrupted Crossroads", oracle_id: Some("6276a985-7630-476d-a94f-6c6adc88f6c4"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18375::RULES.keywords, deck_limit: authored::card_18375::RULES.deck_limit }, effect: authored::card_18375::RULES.checked_effect(), triggers: authored::card_18375::RULES.triggers, activated: authored::card_18375::RULES.activated, enters: authored::card_18375::RULES.enters, entry: authored::card_18375::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18375::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deceiver of Form", oracle_id: Some("18c58328-518f-4228-bb1b-2433f3fb21f2"), mana_cost: "{6}{C}", type_line: "Creature — Eldrazi", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18376::RULES.keywords, deck_limit: authored::card_18376::RULES.deck_limit }, effect: authored::card_18376::RULES.checked_effect(), triggers: authored::card_18376::RULES.triggers, activated: authored::card_18376::RULES.activated, enters: authored::card_18376::RULES.enters, entry: authored::card_18376::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 1], generic: 6 }, rules: &authored::card_18376::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Eldrazi Mimic", oracle_id: Some("cddb3ec4-01a2-4f4d-a690-3486c73c3df8"), mana_cost: "{2}", type_line: "Creature — Eldrazi", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18377::RULES.keywords, deck_limit: authored::card_18377::RULES.deck_limit }, effect: authored::card_18377::RULES.checked_effect(), triggers: authored::card_18377::RULES.triggers, activated: authored::card_18377::RULES.activated, enters: authored::card_18377::RULES.enters, entry: authored::card_18377::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18377::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Endbringer", oracle_id: Some("db1ea6e0-4076-49dd-92f7-7e6d7eb65a27"), mana_cost: "{5}{C}", type_line: "Creature — Eldrazi", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18378::RULES.keywords, deck_limit: authored::card_18378::RULES.deck_limit }, effect: authored::card_18378::RULES.checked_effect(), triggers: authored::card_18378::RULES.triggers, activated: authored::card_18378::RULES.activated, enters: authored::card_18378::RULES.enters, entry: authored::card_18378::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 1], generic: 5 }, rules: &authored::card_18378::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hissing Quagmire", oracle_id: Some("7fff5224-c002-4a32-86fe-9a4b18d78b50"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18379::RULES.keywords, deck_limit: authored::card_18379::RULES.deck_limit }, effect: authored::card_18379::RULES.checked_effect(), triggers: authored::card_18379::RULES.triggers, activated: authored::card_18379::RULES.activated, enters: authored::card_18379::RULES.enters, entry: authored::card_18379::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18379::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kozilek's Pathfinder", oracle_id: Some("de5a8edb-c41a-4f3a-9231-c54486ba7739"), mana_cost: "{6}", type_line: "Creature — Eldrazi", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18380::RULES.keywords, deck_limit: authored::card_18380::RULES.deck_limit }, effect: authored::card_18380::RULES.checked_effect(), triggers: authored::card_18380::RULES.triggers, activated: authored::card_18380::RULES.activated, enters: authored::card_18380::RULES.enters, entry: authored::card_18380::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 6 }, rules: &authored::card_18380::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kozilek, the Great Distortion", oracle_id: Some("4c1c1537-e519-4e2f-9bc2-d34b289d4487"), mana_cost: "{8}{C}{C}", type_line: "Legendary Creature — Eldrazi", oracle_keywords: &["Menace"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18381::RULES.keywords, deck_limit: authored::card_18381::RULES.deck_limit }, effect: authored::card_18381::RULES.checked_effect(), triggers: authored::card_18381::RULES.triggers, activated: authored::card_18381::RULES.activated, enters: authored::card_18381::RULES.enters, entry: authored::card_18381::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 2], generic: 8 }, rules: &authored::card_18381::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Matter Reshaper", oracle_id: Some("38538aff-b6f9-4c30-992e-7fd78da3c44a"), mana_cost: "{2}{C}", type_line: "Creature — Eldrazi", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18382::RULES.keywords, deck_limit: authored::card_18382::RULES.deck_limit }, effect: authored::card_18382::RULES.checked_effect(), triggers: authored::card_18382::RULES.triggers, activated: authored::card_18382::RULES.activated, enters: authored::card_18382::RULES.enters, entry: authored::card_18382::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 1], generic: 2 }, rules: &authored::card_18382::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mirrorpool", oracle_id: Some("57b86d5c-3269-44bc-a838-3c5439d820d9"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18383::RULES.keywords, deck_limit: authored::card_18383::RULES.deck_limit }, effect: authored::card_18383::RULES.checked_effect(), triggers: authored::card_18383::RULES.triggers, activated: authored::card_18383::RULES.activated, enters: authored::card_18383::RULES.enters, entry: authored::card_18383::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18383::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Needle Spires", oracle_id: Some("e7bb8160-0a4b-4e46-b196-7a19fb388d8e"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18384::RULES.keywords, deck_limit: authored::card_18384::RULES.deck_limit }, effect: authored::card_18384::RULES.checked_effect(), triggers: authored::card_18384::RULES.triggers, activated: authored::card_18384::RULES.activated, enters: authored::card_18384::RULES.enters, entry: authored::card_18384::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18384::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Reality Smasher", oracle_id: Some("17c651c7-da4e-45e9-9a64-fad3e873123d"), mana_cost: "{4}{C}", type_line: "Creature — Eldrazi", oracle_keywords: &["Haste", "Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18385::RULES.keywords, deck_limit: authored::card_18385::RULES.deck_limit }, effect: authored::card_18385::RULES.checked_effect(), triggers: authored::card_18385::RULES.triggers, activated: authored::card_18385::RULES.activated, enters: authored::card_18385::RULES.enters, entry: authored::card_18385::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 1], generic: 4 }, rules: &authored::card_18385::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ruins of Oran-Rief", oracle_id: Some("7140f396-1bfa-4b28-ba28-fa15eba74652"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18386::RULES.keywords, deck_limit: authored::card_18386::RULES.deck_limit }, effect: authored::card_18386::RULES.checked_effect(), triggers: authored::card_18386::RULES.triggers, activated: authored::card_18386::RULES.activated, enters: authored::card_18386::RULES.enters, entry: authored::card_18386::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18386::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sea Gate Wreckage", oracle_id: Some("91f34686-cb96-49c0-b4a7-49dd1fd076e2"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18387::RULES.keywords, deck_limit: authored::card_18387::RULES.deck_limit }, effect: authored::card_18387::RULES.checked_effect(), triggers: authored::card_18387::RULES.triggers, activated: authored::card_18387::RULES.activated, enters: authored::card_18387::RULES.enters, entry: authored::card_18387::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18387::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spatial Contortion", oracle_id: Some("7346337e-ac12-4dd2-826d-77ec0013e74f"), mana_cost: "{1}{C}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18388::RULES.keywords, deck_limit: authored::card_18388::RULES.deck_limit }, effect: authored::card_18388::RULES.checked_effect(), triggers: authored::card_18388::RULES.triggers, activated: authored::card_18388::RULES.activated, enters: authored::card_18388::RULES.enters, entry: authored::card_18388::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 1], generic: 1 }, rules: &authored::card_18388::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stoneforge Masterwork", oracle_id: Some("83db5c28-e172-4a4d-9324-ed5ade5255bc"), mana_cost: "{1}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18389::RULES.keywords, deck_limit: authored::card_18389::RULES.deck_limit }, effect: authored::card_18389::RULES.checked_effect(), triggers: authored::card_18389::RULES.triggers, activated: authored::card_18389::RULES.activated, enters: authored::card_18389::RULES.enters, entry: authored::card_18389::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18389::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thought-Knot Seer", oracle_id: Some("cef7396d-2168-4282-bf38-670ca9eebd91"), mana_cost: "{3}{C}", type_line: "Creature — Eldrazi", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18390::RULES.keywords, deck_limit: authored::card_18390::RULES.deck_limit }, effect: authored::card_18390::RULES.checked_effect(), triggers: authored::card_18390::RULES.triggers, activated: authored::card_18390::RULES.activated, enters: authored::card_18390::RULES.enters, entry: authored::card_18390::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 1], generic: 3 }, rules: &authored::card_18390::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Walker of the Wastes", oracle_id: Some("fb818376-6e87-4aa3-a050-4b5f82942593"), mana_cost: "{4}{C}", type_line: "Creature — Eldrazi", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18391::RULES.keywords, deck_limit: authored::card_18391::RULES.deck_limit }, effect: authored::card_18391::RULES.checked_effect(), triggers: authored::card_18391::RULES.triggers, activated: authored::card_18391::RULES.activated, enters: authored::card_18391::RULES.enters, entry: authored::card_18391::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 1], generic: 4 }, rules: &authored::card_18391::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wandering Fumarole", oracle_id: Some("741c51f1-cfbe-4c29-ac8f-ca6bcd2652f9"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18392::RULES.keywords, deck_limit: authored::card_18392::RULES.deck_limit }, effect: authored::card_18392::RULES.checked_effect(), triggers: authored::card_18392::RULES.triggers, activated: authored::card_18392::RULES.activated, enters: authored::card_18392::RULES.enters, entry: authored::card_18392::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18392::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Warping Wail", oracle_id: Some("c8b9fa02-0a0c-4a87-9a00-3c1c7e2f4bfd"), mana_cost: "{1}{C}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18393::RULES.keywords, deck_limit: authored::card_18393::RULES.deck_limit }, effect: authored::card_18393::RULES.checked_effect(), triggers: authored::card_18393::RULES.triggers, activated: authored::card_18393::RULES.activated, enters: authored::card_18393::RULES.enters, entry: authored::card_18393::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 1], generic: 1 }, rules: &authored::card_18393::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/ogw-knight-ally", oracle_id: None, mana_cost: "", type_line: "Creature — Knight Ally", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18394::RULES.keywords, deck_limit: authored::card_18394::RULES.deck_limit }, effect: authored::card_18394::RULES.checked_effect(), triggers: authored::card_18394::RULES.triggers, activated: authored::card_18394::RULES.activated, enters: authored::card_18394::RULES.enters, entry: authored::card_18394::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18394::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/ogw-octopus", oracle_id: None, mana_cost: "", type_line: "Creature — Octopus", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18395::RULES.keywords, deck_limit: authored::card_18395::RULES.deck_limit }, effect: authored::card_18395::RULES.checked_effect(), triggers: authored::card_18395::RULES.triggers, activated: authored::card_18395::RULES.activated, enters: authored::card_18395::RULES.enters, entry: authored::card_18395::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18395::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Abstruse Interference", oracle_id: Some("e8ebf5cb-3a26-4bbd-812b-414c129e4bb7"), mana_cost: "{2}{U}", type_line: "Instant", oracle_keywords: &["Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18396::RULES.keywords, deck_limit: authored::card_18396::RULES.deck_limit }, effect: authored::card_18396::RULES.checked_effect(), triggers: authored::card_18396::RULES.triggers, activated: authored::card_18396::RULES.activated, enters: authored::card_18396::RULES.enters, entry: authored::card_18396::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18396::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Allied Reinforcements", oracle_id: Some("2baf2ee6-e290-4a2b-89a0-0e725edde06d"), mana_cost: "{3}{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18397::RULES.keywords, deck_limit: authored::card_18397::RULES.deck_limit }, effect: authored::card_18397::RULES.checked_effect(), triggers: authored::card_18397::RULES.triggers, activated: authored::card_18397::RULES.activated, enters: authored::card_18397::RULES.enters, entry: authored::card_18397::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18397::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Blinding Drone", oracle_id: Some("c924e240-02a0-46b5-b004-d5c42db277ec"), mana_cost: "{1}{U}", type_line: "Creature — Eldrazi Drone", oracle_keywords: &["Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18398::RULES.keywords, deck_limit: authored::card_18398::RULES.deck_limit }, effect: authored::card_18398::RULES.checked_effect(), triggers: authored::card_18398::RULES.triggers, activated: authored::card_18398::RULES.activated, enters: authored::card_18398::RULES.enters, entry: authored::card_18398::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18398::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Call the Gatewatch", oracle_id: Some("652bfa31-b2eb-4cba-850f-1db02a83bb35"), mana_cost: "{2}{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18399::RULES.keywords, deck_limit: authored::card_18399::RULES.deck_limit }, effect: authored::card_18399::RULES.checked_effect(), triggers: authored::card_18399::RULES.triggers, activated: authored::card_18399::RULES.activated, enters: authored::card_18399::RULES.enters, entry: authored::card_18399::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18399::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Comparative Analysis", oracle_id: Some("59b869b9-cb48-4152-ad91-52f582e2df5b"), mana_cost: "{3}{U}", type_line: "Instant", oracle_keywords: &["Surge"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18400::RULES.keywords, deck_limit: authored::card_18400::RULES.deck_limit }, effect: authored::card_18400::RULES.checked_effect(), triggers: authored::card_18400::RULES.triggers, activated: authored::card_18400::RULES.activated, enters: authored::card_18400::RULES.enters, entry: authored::card_18400::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18400::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Containment Membrane", oracle_id: Some("e3bf1a95-4363-4915-8f43-b423714861ec"), mana_cost: "{2}{U}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant", "Surge"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18401::RULES.keywords, deck_limit: authored::card_18401::RULES.deck_limit }, effect: authored::card_18401::RULES.checked_effect(), triggers: authored::card_18401::RULES.triggers, activated: authored::card_18401::RULES.activated, enters: authored::card_18401::RULES.enters, entry: authored::card_18401::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18401::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Crush of Tentacles", oracle_id: Some("4ede153c-89cb-4121-bf23-a1d213d6f238"), mana_cost: "{4}{U}{U}", type_line: "Sorcery", oracle_keywords: &["Surge"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18402::RULES.keywords, deck_limit: authored::card_18402::RULES.deck_limit }, effect: authored::card_18402::RULES.checked_effect(), triggers: authored::card_18402::RULES.triggers, activated: authored::card_18402::RULES.activated, enters: authored::card_18402::RULES.enters, entry: authored::card_18402::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_18402::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cultivator Drone", oracle_id: Some("6e62d553-d0d0-400e-a423-f0c3c1fdc911"), mana_cost: "{2}{U}", type_line: "Creature — Eldrazi Drone", oracle_keywords: &["Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18403::RULES.keywords, deck_limit: authored::card_18403::RULES.deck_limit }, effect: authored::card_18403::RULES.checked_effect(), triggers: authored::card_18403::RULES.triggers, activated: authored::card_18403::RULES.activated, enters: authored::card_18403::RULES.enters, entry: authored::card_18403::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18403::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cyclone Sire", oracle_id: Some("4b1c5278-76a9-4c96-b13a-0737aefb79d9"), mana_cost: "{4}{U}", type_line: "Creature — Elemental", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18404::RULES.keywords, deck_limit: authored::card_18404::RULES.deck_limit }, effect: authored::card_18404::RULES.checked_effect(), triggers: authored::card_18404::RULES.triggers, activated: authored::card_18404::RULES.activated, enters: authored::card_18404::RULES.enters, entry: authored::card_18404::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_18404::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dazzling Reflection", oracle_id: Some("44db1ff5-7082-4da4-8f4f-4a2d2e3d7666"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18405::RULES.keywords, deck_limit: authored::card_18405::RULES.deck_limit }, effect: authored::card_18405::RULES.checked_effect(), triggers: authored::card_18405::RULES.triggers, activated: authored::card_18405::RULES.activated, enters: authored::card_18405::RULES.enters, entry: authored::card_18405::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18405::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deepfathom Skulker", oracle_id: Some("a09a4556-8913-495c-8768-e05413c48f0b"), mana_cost: "{5}{U}", type_line: "Creature — Eldrazi", oracle_keywords: &["Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18406::RULES.keywords, deck_limit: authored::card_18406::RULES.deck_limit }, effect: authored::card_18406::RULES.checked_effect(), triggers: authored::card_18406::RULES.triggers, activated: authored::card_18406::RULES.activated, enters: authored::card_18406::RULES.enters, entry: authored::card_18406::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_18406::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dimensional Infiltrator", oracle_id: Some("b93732e4-7aeb-4c37-a415-2b0ff46e2056"), mana_cost: "{1}{U}", type_line: "Creature — Eldrazi", oracle_keywords: &["Flying", "Devoid", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18407::RULES.keywords, deck_limit: authored::card_18407::RULES.deck_limit }, effect: authored::card_18407::RULES.checked_effect(), triggers: authored::card_18407::RULES.triggers, activated: authored::card_18407::RULES.activated, enters: authored::card_18407::RULES.enters, entry: authored::card_18407::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18407::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Eldrazi Displacer", oracle_id: Some("9b1f552a-bddc-4fcb-ac67-b4a65b2f48ba"), mana_cost: "{2}{W}", type_line: "Creature — Eldrazi", oracle_keywords: &["Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18408::RULES.keywords, deck_limit: authored::card_18408::RULES.deck_limit }, effect: authored::card_18408::RULES.checked_effect(), triggers: authored::card_18408::RULES.triggers, activated: authored::card_18408::RULES.activated, enters: authored::card_18408::RULES.enters, entry: authored::card_18408::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18408::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Expedition Raptor", oracle_id: Some("0a44da1d-7914-4592-a00f-7e40e0d07f91"), mana_cost: "{3}{W}{W}", type_line: "Creature — Bird", oracle_keywords: &["Flying", "Support"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18409::RULES.keywords, deck_limit: authored::card_18409::RULES.deck_limit }, effect: authored::card_18409::RULES.checked_effect(), triggers: authored::card_18409::RULES.triggers, activated: authored::card_18409::RULES.activated, enters: authored::card_18409::RULES.enters, entry: authored::card_18409::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18409::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "General Tazri", oracle_id: Some("b0f19cba-1339-4518-8320-d7b1dcaf2eb0"), mana_cost: "{4}{W}", type_line: "Legendary Creature — Human Ally", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18410::RULES.keywords, deck_limit: authored::card_18410::RULES.deck_limit }, effect: authored::card_18410::RULES.checked_effect(), triggers: authored::card_18410::RULES.triggers, activated: authored::card_18410::RULES.activated, enters: authored::card_18410::RULES.enters, entry: authored::card_18410::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_18410::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gift of Tusks", oracle_id: Some("c0307f8d-b39a-4180-8a45-ddc019ee39f6"), mana_cost: "{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18411::RULES.keywords, deck_limit: authored::card_18411::RULES.deck_limit }, effect: authored::card_18411::RULES.checked_effect(), triggers: authored::card_18411::RULES.triggers, activated: authored::card_18411::RULES.activated, enters: authored::card_18411::RULES.enters, entry: authored::card_18411::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18411::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gravity Negator", oracle_id: Some("18dcf3db-d6c6-4780-a931-546e71a3ae3f"), mana_cost: "{3}{U}", type_line: "Creature — Eldrazi Drone", oracle_keywords: &["Flying", "Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18412::RULES.keywords, deck_limit: authored::card_18412::RULES.deck_limit }, effect: authored::card_18412::RULES.checked_effect(), triggers: authored::card_18412::RULES.triggers, activated: authored::card_18412::RULES.activated, enters: authored::card_18412::RULES.enters, entry: authored::card_18412::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18412::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Grip of the Roil", oracle_id: Some("c3c87292-2fc8-4759-b7b6-18a8b539b5d1"), mana_cost: "{2}{U}", type_line: "Instant", oracle_keywords: &["Surge"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18413::RULES.keywords, deck_limit: authored::card_18413::RULES.deck_limit }, effect: authored::card_18413::RULES.checked_effect(), triggers: authored::card_18413::RULES.triggers, activated: authored::card_18413::RULES.activated, enters: authored::card_18413::RULES.enters, entry: authored::card_18413::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18413::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hedron Alignment", oracle_id: Some("7cdc9df9-ac6c-49c7-a521-921588696b17"), mana_cost: "{2}{U}", type_line: "Enchantment", oracle_keywords: &["Hexproof", "Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18414::RULES.keywords, deck_limit: authored::card_18414::RULES.deck_limit }, effect: authored::card_18414::RULES.checked_effect(), triggers: authored::card_18414::RULES.triggers, activated: authored::card_18414::RULES.activated, enters: authored::card_18414::RULES.enters, entry: authored::card_18414::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18414::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Immolating Glare", oracle_id: Some("046b6989-5b56-4b52-a655-109b1eb26a93"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18415::RULES.keywords, deck_limit: authored::card_18415::RULES.deck_limit }, effect: authored::card_18415::RULES.checked_effect(), triggers: authored::card_18415::RULES.triggers, activated: authored::card_18415::RULES.activated, enters: authored::card_18415::RULES.enters, entry: authored::card_18415::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18415::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Iona's Blessing", oracle_id: Some("fc5bde87-231e-424a-a8fa-cd9910a09d43"), mana_cost: "{3}{W}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18416::RULES.keywords, deck_limit: authored::card_18416::RULES.deck_limit }, effect: authored::card_18416::RULES.checked_effect(), triggers: authored::card_18416::RULES.triggers, activated: authored::card_18416::RULES.activated, enters: authored::card_18416::RULES.enters, entry: authored::card_18416::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18416::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Jwar Isle Avenger", oracle_id: Some("2db8fc61-13af-4227-83f9-9f426ab978d3"), mana_cost: "{4}{U}", type_line: "Creature — Sphinx", oracle_keywords: &["Flying", "Surge"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18417::RULES.keywords, deck_limit: authored::card_18417::RULES.deck_limit }, effect: authored::card_18417::RULES.checked_effect(), triggers: authored::card_18417::RULES.triggers, activated: authored::card_18417::RULES.activated, enters: authored::card_18417::RULES.enters, entry: authored::card_18417::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_18417::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Linvala, the Preserver", oracle_id: Some("64f5689d-504d-40e9-bdb5-36dcefd257e2"), mana_cost: "{4}{W}{W}", type_line: "Legendary Creature — Angel", oracle_keywords: &["Flying"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18418::RULES.keywords, deck_limit: authored::card_18418::RULES.deck_limit }, effect: authored::card_18418::RULES.checked_effect(), triggers: authored::card_18418::RULES.triggers, activated: authored::card_18418::RULES.activated, enters: authored::card_18418::RULES.enters, entry: authored::card_18418::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_18418::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Munda's Vanguard", oracle_id: Some("1d7ee372-3a3d-4e23-a1ce-b8b8cdd4bdae"), mana_cost: "{4}{W}", type_line: "Creature — Kor Knight Ally", oracle_keywords: &["Cohort"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18419::RULES.keywords, deck_limit: authored::card_18419::RULES.deck_limit }, effect: authored::card_18419::RULES.checked_effect(), triggers: authored::card_18419::RULES.triggers, activated: authored::card_18419::RULES.activated, enters: authored::card_18419::RULES.enters, entry: authored::card_18419::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_18419::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Oath of Gideon", oracle_id: Some("ea168acc-22a1-4ba5-affd-fb813b93535a"), mana_cost: "{2}{W}", type_line: "Legendary Enchantment", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18420::RULES.keywords, deck_limit: authored::card_18420::RULES.deck_limit }, effect: authored::card_18420::RULES.checked_effect(), triggers: authored::card_18420::RULES.triggers, activated: authored::card_18420::RULES.activated, enters: authored::card_18420::RULES.enters, entry: authored::card_18420::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18420::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Oath of Jace", oracle_id: Some("dc92b420-8ac7-4478-a287-3d897357be08"), mana_cost: "{2}{U}", type_line: "Legendary Enchantment", oracle_keywords: &["Scry"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18421::RULES.keywords, deck_limit: authored::card_18421::RULES.deck_limit }, effect: authored::card_18421::RULES.checked_effect(), triggers: authored::card_18421::RULES.triggers, activated: authored::card_18421::RULES.activated, enters: authored::card_18421::RULES.enters, entry: authored::card_18421::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18421::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ondu War Cleric", oracle_id: Some("d011153e-d12a-4eb1-b105-64729e37be12"), mana_cost: "{1}{W}", type_line: "Creature — Human Cleric Ally", oracle_keywords: &["Cohort"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18422::RULES.keywords, deck_limit: authored::card_18422::RULES.deck_limit }, effect: authored::card_18422::RULES.checked_effect(), triggers: authored::card_18422::RULES.triggers, activated: authored::card_18422::RULES.activated, enters: authored::card_18422::RULES.enters, entry: authored::card_18422::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18422::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Overwhelming Denial", oracle_id: Some("45aa8bdb-54da-4069-bd6c-c63396154464"), mana_cost: "{2}{U}{U}", type_line: "Instant", oracle_keywords: &["Surge"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18423::RULES.keywords, deck_limit: authored::card_18423::RULES.deck_limit }, effect: authored::card_18423::RULES.checked_effect(), triggers: authored::card_18423::RULES.triggers, activated: authored::card_18423::RULES.activated, enters: authored::card_18423::RULES.enters, entry: authored::card_18423::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18423::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Prophet of Distortion", oracle_id: Some("6bc82093-0246-4c60-bf30-0b605bef01cd"), mana_cost: "{U}", type_line: "Creature — Eldrazi Drone", oracle_keywords: &["Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18424::RULES.keywords, deck_limit: authored::card_18424::RULES.deck_limit }, effect: authored::card_18424::RULES.checked_effect(), triggers: authored::card_18424::RULES.triggers, activated: authored::card_18424::RULES.activated, enters: authored::card_18424::RULES.enters, entry: authored::card_18424::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18424::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Relief Captain", oracle_id: Some("97e088a3-65eb-42f5-85b8-6aeb770a3f56"), mana_cost: "{2}{W}{W}", type_line: "Creature — Kor Knight Ally", oracle_keywords: &["Support"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18425::RULES.keywords, deck_limit: authored::card_18425::RULES.deck_limit }, effect: authored::card_18425::RULES.checked_effect(), triggers: authored::card_18425::RULES.triggers, activated: authored::card_18425::RULES.activated, enters: authored::card_18425::RULES.enters, entry: authored::card_18425::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18425::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Roiling Waters", oracle_id: Some("77fef82d-e8d0-444b-8d76-68e9b533f38b"), mana_cost: "{5}{U}{U}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18426::RULES.keywords, deck_limit: authored::card_18426::RULES.deck_limit }, effect: authored::card_18426::RULES.checked_effect(), triggers: authored::card_18426::RULES.triggers, activated: authored::card_18426::RULES.activated, enters: authored::card_18426::RULES.enters, entry: authored::card_18426::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_18426::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shoulder to Shoulder", oracle_id: Some("4ffa7cc8-4774-430d-b898-5bd26366e124"), mana_cost: "{2}{W}", type_line: "Sorcery", oracle_keywords: &["Support"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18427::RULES.keywords, deck_limit: authored::card_18427::RULES.deck_limit }, effect: authored::card_18427::RULES.checked_effect(), triggers: authored::card_18427::RULES.triggers, activated: authored::card_18427::RULES.activated, enters: authored::card_18427::RULES.enters, entry: authored::card_18427::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18427::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Slip Through Space", oracle_id: Some("2516949d-75bb-4aea-a41d-0298bb129471"), mana_cost: "{U}", type_line: "Sorcery", oracle_keywords: &["Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18428::RULES.keywords, deck_limit: authored::card_18428::RULES.deck_limit }, effect: authored::card_18428::RULES.checked_effect(), triggers: authored::card_18428::RULES.triggers, activated: authored::card_18428::RULES.activated, enters: authored::card_18428::RULES.enters, entry: authored::card_18428::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18428::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spawnbinder Mage", oracle_id: Some("2d49c50b-3e2d-4e74-9b8a-c2f9a495e470"), mana_cost: "{3}{W}", type_line: "Creature — Human Wizard Ally", oracle_keywords: &["Cohort"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18429::RULES.keywords, deck_limit: authored::card_18429::RULES.deck_limit }, effect: authored::card_18429::RULES.checked_effect(), triggers: authored::card_18429::RULES.triggers, activated: authored::card_18429::RULES.activated, enters: authored::card_18429::RULES.enters, entry: authored::card_18429::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18429::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Steppe Glider", oracle_id: Some("85eddd5e-1117-4d58-ac47-ba651050550f"), mana_cost: "{4}{W}", type_line: "Creature — Elemental", oracle_keywords: &["Flying", "Vigilance"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18430::RULES.keywords, deck_limit: authored::card_18430::RULES.deck_limit }, effect: authored::card_18430::RULES.checked_effect(), triggers: authored::card_18430::RULES.triggers, activated: authored::card_18430::RULES.activated, enters: authored::card_18430::RULES.enters, entry: authored::card_18430::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_18430::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stone Haven Outfitter", oracle_id: Some("8e646a6b-77ba-4f7d-8ee9-b0b084453f77"), mana_cost: "{1}{W}", type_line: "Creature — Kor Artificer Ally", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18431::RULES.keywords, deck_limit: authored::card_18431::RULES.deck_limit }, effect: authored::card_18431::RULES.checked_effect(), triggers: authored::card_18431::RULES.triggers, activated: authored::card_18431::RULES.activated, enters: authored::card_18431::RULES.enters, entry: authored::card_18431::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18431::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stoneforge Acolyte", oracle_id: Some("c3c40f93-7e10-4139-b9e0-b6dfff8b8038"), mana_cost: "{W}", type_line: "Creature — Kor Artificer Ally", oracle_keywords: &["Cohort"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18432::RULES.keywords, deck_limit: authored::card_18432::RULES.deck_limit }, effect: authored::card_18432::RULES.checked_effect(), triggers: authored::card_18432::RULES.triggers, activated: authored::card_18432::RULES.activated, enters: authored::card_18432::RULES.enters, entry: authored::card_18432::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18432::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sweep Away", oracle_id: Some("c6901a89-ac7d-4797-a027-97bb1cf42e60"), mana_cost: "{2}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18433::RULES.keywords, deck_limit: authored::card_18433::RULES.deck_limit }, effect: authored::card_18433::RULES.checked_effect(), triggers: authored::card_18433::RULES.triggers, activated: authored::card_18433::RULES.activated, enters: authored::card_18433::RULES.enters, entry: authored::card_18433::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18433::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thought Harvester", oracle_id: Some("13f9a845-d0e9-4790-99e0-b857204ad1da"), mana_cost: "{3}{U}", type_line: "Creature — Eldrazi Drone", oracle_keywords: &["Flying", "Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18434::RULES.keywords, deck_limit: authored::card_18434::RULES.deck_limit }, effect: authored::card_18434::RULES.checked_effect(), triggers: authored::card_18434::RULES.triggers, activated: authored::card_18434::RULES.activated, enters: authored::card_18434::RULES.enters, entry: authored::card_18434::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18434::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Unity of Purpose", oracle_id: Some("9fbcae6e-5523-47a3-b0ff-ab7a8bb72822"), mana_cost: "{3}{U}", type_line: "Instant", oracle_keywords: &["Support"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18435::RULES.keywords, deck_limit: authored::card_18435::RULES.deck_limit }, effect: authored::card_18435::RULES.checked_effect(), triggers: authored::card_18435::RULES.triggers, activated: authored::card_18435::RULES.activated, enters: authored::card_18435::RULES.enters, entry: authored::card_18435::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18435::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Void Shatter", oracle_id: Some("3d9f854e-1ee5-4aa1-a33b-d3ae08f15dd0"), mana_cost: "{1}{U}{U}", type_line: "Instant", oracle_keywords: &["Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18436::RULES.keywords, deck_limit: authored::card_18436::RULES.deck_limit }, effect: authored::card_18436::RULES.checked_effect(), triggers: authored::card_18436::RULES.triggers, activated: authored::card_18436::RULES.activated, enters: authored::card_18436::RULES.enters, entry: authored::card_18436::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18436::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wall of Resurgence", oracle_id: Some("8771e241-e69b-4e21-9108-223a9488e9c7"), mana_cost: "{2}{W}", type_line: "Creature — Wall", oracle_keywords: &["Defender"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18437::RULES.keywords, deck_limit: authored::card_18437::RULES.deck_limit }, effect: authored::card_18437::RULES.checked_effect(), triggers: authored::card_18437::RULES.triggers, activated: authored::card_18437::RULES.activated, enters: authored::card_18437::RULES.enters, entry: authored::card_18437::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18437::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/ogw-red-elemental", oracle_id: None, mana_cost: "", type_line: "Creature — Elemental", oracle_keywords: &["Haste"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18438::RULES.keywords, deck_limit: authored::card_18438::RULES.deck_limit }, effect: authored::card_18438::RULES.checked_effect(), triggers: authored::card_18438::RULES.triggers, activated: authored::card_18438::RULES.activated, enters: authored::card_18438::RULES.enters, entry: authored::card_18438::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18438::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Akoum Flameseeker", oracle_id: Some("efae637f-3232-46f2-9839-f3386e2f447d"), mana_cost: "{2}{R}", type_line: "Creature — Human Shaman Ally", oracle_keywords: &["Cohort"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18439::RULES.keywords, deck_limit: authored::card_18439::RULES.deck_limit }, effect: authored::card_18439::RULES.checked_effect(), triggers: authored::card_18439::RULES.triggers, activated: authored::card_18439::RULES.activated, enters: authored::card_18439::RULES.enters, entry: authored::card_18439::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_18439::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bearer of Silence", oracle_id: Some("d69c8c55-6433-4cc5-bdc7-9722f121b8e2"), mana_cost: "{1}{B}", type_line: "Creature — Eldrazi", oracle_keywords: &["Flying", "Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18440::RULES.keywords, deck_limit: authored::card_18440::RULES.deck_limit }, effect: authored::card_18440::RULES.checked_effect(), triggers: authored::card_18440::RULES.triggers, activated: authored::card_18440::RULES.activated, enters: authored::card_18440::RULES.enters, entry: authored::card_18440::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_18440::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Boulder Salvo", oracle_id: Some("16df20e2-5228-4543-84b7-74a3170d9d31"), mana_cost: "{4}{R}", type_line: "Sorcery", oracle_keywords: &["Surge"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18441::RULES.keywords, deck_limit: authored::card_18441::RULES.deck_limit }, effect: authored::card_18441::RULES.checked_effect(), triggers: authored::card_18441::RULES.triggers, activated: authored::card_18441::RULES.activated, enters: authored::card_18441::RULES.enters, entry: authored::card_18441::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 4 }, rules: &authored::card_18441::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Chandra, Flamecaller", oracle_id: Some("0c2a9131-f3d7-4f71-8bcc-3c169574b2e3"), mana_cost: "{4}{R}{R}", type_line: "Legendary Planeswalker — Chandra", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18442::RULES.keywords, deck_limit: authored::card_18442::RULES.deck_limit }, effect: authored::card_18442::RULES.checked_effect(), triggers: authored::card_18442::RULES.triggers, activated: authored::card_18442::RULES.activated, enters: authored::card_18442::RULES.enters, entry: authored::card_18442::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 4 }, rules: &authored::card_18442::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Consuming Sinkhole", oracle_id: Some("03fde598-5b6b-4c7f-ba13-c06ed1fa918a"), mana_cost: "{3}{R}", type_line: "Instant", oracle_keywords: &["Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18443::RULES.keywords, deck_limit: authored::card_18443::RULES.deck_limit }, effect: authored::card_18443::RULES.checked_effect(), triggers: authored::card_18443::RULES.triggers, activated: authored::card_18443::RULES.activated, enters: authored::card_18443::RULES.enters, entry: authored::card_18443::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_18443::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Devour in Flames", oracle_id: Some("ea1fc580-a640-4f49-8f29-405c2830eca8"), mana_cost: "{2}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18444::RULES.keywords, deck_limit: authored::card_18444::RULES.deck_limit }, effect: authored::card_18444::RULES.checked_effect(), triggers: authored::card_18444::RULES.triggers, activated: authored::card_18444::RULES.activated, enters: authored::card_18444::RULES.enters, entry: authored::card_18444::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_18444::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Drana's Chosen", oracle_id: Some("185b3b9f-f798-4ca4-af99-b17a24fcc1c6"), mana_cost: "{3}{B}", type_line: "Creature — Vampire Shaman Ally", oracle_keywords: &["Cohort"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18445::RULES.keywords, deck_limit: authored::card_18445::RULES.deck_limit }, effect: authored::card_18445::RULES.checked_effect(), triggers: authored::card_18445::RULES.triggers, activated: authored::card_18445::RULES.activated, enters: authored::card_18445::RULES.enters, entry: authored::card_18445::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_18445::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dread Defiler", oracle_id: Some("ebdd0027-3340-459e-a598-dd416e76744f"), mana_cost: "{6}{B}", type_line: "Creature — Eldrazi", oracle_keywords: &["Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18446::RULES.keywords, deck_limit: authored::card_18446::RULES.deck_limit }, effect: authored::card_18446::RULES.checked_effect(), triggers: authored::card_18446::RULES.triggers, activated: authored::card_18446::RULES.activated, enters: authored::card_18446::RULES.enters, entry: authored::card_18446::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 6 }, rules: &authored::card_18446::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Eldrazi Aggressor", oracle_id: Some("aa0c6fea-c90c-4b65-aa1e-18e5b34ea6e3"), mana_cost: "{2}{R}", type_line: "Creature — Eldrazi Drone", oracle_keywords: &["Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18447::RULES.keywords, deck_limit: authored::card_18447::RULES.deck_limit }, effect: authored::card_18447::RULES.checked_effect(), triggers: authored::card_18447::RULES.triggers, activated: authored::card_18447::RULES.activated, enters: authored::card_18447::RULES.enters, entry: authored::card_18447::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_18447::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Eldrazi Obligator", oracle_id: Some("d09402cb-cf64-493e-a82d-244b31700710"), mana_cost: "{2}{R}", type_line: "Creature — Eldrazi", oracle_keywords: &["Devoid", "Haste"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18448::RULES.keywords, deck_limit: authored::card_18448::RULES.deck_limit }, effect: authored::card_18448::RULES.checked_effect(), triggers: authored::card_18448::RULES.triggers, activated: authored::card_18448::RULES.activated, enters: authored::card_18448::RULES.enters, entry: authored::card_18448::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_18448::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Embodiment of Fury", oracle_id: Some("0e8adf34-0834-4027-9cda-18df69239e2b"), mana_cost: "{3}{R}", type_line: "Creature — Elemental", oracle_keywords: &["Trample", "Landfall"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18449::RULES.keywords, deck_limit: authored::card_18449::RULES.deck_limit }, effect: authored::card_18449::RULES.checked_effect(), triggers: authored::card_18449::RULES.triggers, activated: authored::card_18449::RULES.activated, enters: authored::card_18449::RULES.enters, entry: authored::card_18449::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_18449::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Essence Depleter", oracle_id: Some("19ea37cc-e715-4a3c-87f3-5ed9d44f42d9"), mana_cost: "{2}{B}", type_line: "Creature — Eldrazi Drone", oracle_keywords: &["Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18450::RULES.keywords, deck_limit: authored::card_18450::RULES.deck_limit }, effect: authored::card_18450::RULES.checked_effect(), triggers: authored::card_18450::RULES.triggers, activated: authored::card_18450::RULES.activated, enters: authored::card_18450::RULES.enters, entry: authored::card_18450::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_18450::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fall of the Titans", oracle_id: Some("55e564b4-7c08-4109-bd67-da5f31fe002e"), mana_cost: "{X}{X}{R}", type_line: "Instant", oracle_keywords: &["Surge"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18451::RULES.keywords, deck_limit: authored::card_18451::RULES.deck_limit }, effect: authored::card_18451::RULES.checked_effect(), triggers: authored::card_18451::RULES.triggers, activated: authored::card_18451::RULES.activated, enters: authored::card_18451::RULES.enters, entry: authored::card_18451::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_18451::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Flaying Tendrils", oracle_id: Some("cc2d016a-af44-427b-a25a-593274369449"), mana_cost: "{1}{B}{B}", type_line: "Sorcery", oracle_keywords: &["Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18452::RULES.keywords, deck_limit: authored::card_18452::RULES.deck_limit }, effect: authored::card_18452::RULES.checked_effect(), triggers: authored::card_18452::RULES.triggers, activated: authored::card_18452::RULES.activated, enters: authored::card_18452::RULES.enters, entry: authored::card_18452::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 1 }, rules: &authored::card_18452::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Goblin Dark-Dwellers", oracle_id: Some("bab0ab8d-74d2-49a3-b258-b93d19925d99"), mana_cost: "{3}{R}{R}", type_line: "Creature — Goblin", oracle_keywords: &["Menace"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18453::RULES.keywords, deck_limit: authored::card_18453::RULES.deck_limit }, effect: authored::card_18453::RULES.checked_effect(), triggers: authored::card_18453::RULES.triggers, activated: authored::card_18453::RULES.activated, enters: authored::card_18453::RULES.enters, entry: authored::card_18453::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_18453::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Goblin Freerunner", oracle_id: Some("372094f8-86dc-4c78-a5d0-444ffbf02630"), mana_cost: "{3}{R}", type_line: "Creature — Goblin Warrior Ally", oracle_keywords: &["Menace", "Surge"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18454::RULES.keywords, deck_limit: authored::card_18454::RULES.deck_limit }, effect: authored::card_18454::RULES.checked_effect(), triggers: authored::card_18454::RULES.triggers, activated: authored::card_18454::RULES.activated, enters: authored::card_18454::RULES.enters, entry: authored::card_18454::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_18454::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Havoc Sower", oracle_id: Some("098e6926-4a6a-4bbb-96bc-1f35cc7982ae"), mana_cost: "{3}{B}", type_line: "Creature — Eldrazi Drone", oracle_keywords: &["Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18455::RULES.keywords, deck_limit: authored::card_18455::RULES.deck_limit }, effect: authored::card_18455::RULES.checked_effect(), triggers: authored::card_18455::RULES.triggers, activated: authored::card_18455::RULES.activated, enters: authored::card_18455::RULES.enters, entry: authored::card_18455::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_18455::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Immobilizer Eldrazi", oracle_id: Some("416f9656-9247-4ef2-971b-1515fc8e031b"), mana_cost: "{1}{R}", type_line: "Creature — Eldrazi Drone", oracle_keywords: &["Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18456::RULES.keywords, deck_limit: authored::card_18456::RULES.deck_limit }, effect: authored::card_18456::RULES.checked_effect(), triggers: authored::card_18456::RULES.triggers, activated: authored::card_18456::RULES.activated, enters: authored::card_18456::RULES.enters, entry: authored::card_18456::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_18456::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Inverter of Truth", oracle_id: Some("941350ba-30e2-4549-865f-ca1bd7626782"), mana_cost: "{2}{B}{B}", type_line: "Creature — Eldrazi", oracle_keywords: &["Flying", "Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18457::RULES.keywords, deck_limit: authored::card_18457::RULES.deck_limit }, effect: authored::card_18457::RULES.checked_effect(), triggers: authored::card_18457::RULES.triggers, activated: authored::card_18457::RULES.activated, enters: authored::card_18457::RULES.enters, entry: authored::card_18457::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 2 }, rules: &authored::card_18457::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kalitas, Traitor of Ghet", oracle_id: Some("e1cfd1cb-44a5-429f-a5c1-e6d29bad1c71"), mana_cost: "{2}{B}{B}", type_line: "Legendary Creature — Vampire Warrior", oracle_keywords: &["Lifelink"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18458::RULES.keywords, deck_limit: authored::card_18458::RULES.deck_limit }, effect: authored::card_18458::RULES.checked_effect(), triggers: authored::card_18458::RULES.triggers, activated: authored::card_18458::RULES.activated, enters: authored::card_18458::RULES.enters, entry: authored::card_18458::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 2 }, rules: &authored::card_18458::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kazuul's Toll Collector", oracle_id: Some("3b0694ff-aa92-4a2e-a366-69fdf5a57c4b"), mana_cost: "{2}{R}", type_line: "Creature — Ogre Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18459::RULES.keywords, deck_limit: authored::card_18459::RULES.deck_limit }, effect: authored::card_18459::RULES.checked_effect(), triggers: authored::card_18459::RULES.triggers, activated: authored::card_18459::RULES.activated, enters: authored::card_18459::RULES.enters, entry: authored::card_18459::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_18459::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kozilek's Return", oracle_id: Some("6caafe5a-884d-49e8-a62a-7bf609f0ce53"), mana_cost: "{2}{R}", type_line: "Instant", oracle_keywords: &["Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18460::RULES.keywords, deck_limit: authored::card_18460::RULES.deck_limit }, effect: authored::card_18460::RULES.checked_effect(), triggers: authored::card_18460::RULES.triggers, activated: authored::card_18460::RULES.activated, enters: authored::card_18460::RULES.enters, entry: authored::card_18460::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_18460::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kozilek's Shrieker", oracle_id: Some("b2b5683b-f8ea-4af6-b847-953ab4a267c4"), mana_cost: "{2}{B}", type_line: "Creature — Eldrazi Drone", oracle_keywords: &["Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18461::RULES.keywords, deck_limit: authored::card_18461::RULES.deck_limit }, effect: authored::card_18461::RULES.checked_effect(), triggers: authored::card_18461::RULES.triggers, activated: authored::card_18461::RULES.activated, enters: authored::card_18461::RULES.enters, entry: authored::card_18461::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_18461::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kozilek's Translator", oracle_id: Some("6766c5e4-baa7-4db4-a900-c08fbcd98f5d"), mana_cost: "{4}{B}", type_line: "Creature — Eldrazi Drone", oracle_keywords: &["Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18462::RULES.keywords, deck_limit: authored::card_18462::RULES.deck_limit }, effect: authored::card_18462::RULES.checked_effect(), triggers: authored::card_18462::RULES.triggers, activated: authored::card_18462::RULES.activated, enters: authored::card_18462::RULES.enters, entry: authored::card_18462::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_18462::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Malakir Soothsayer", oracle_id: Some("6ebfce76-82a2-4168-bd64-99cf16882dee"), mana_cost: "{4}{B}", type_line: "Creature — Vampire Shaman Ally", oracle_keywords: &["Cohort"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18463::RULES.keywords, deck_limit: authored::card_18463::RULES.deck_limit }, effect: authored::card_18463::RULES.checked_effect(), triggers: authored::card_18463::RULES.triggers, activated: authored::card_18463::RULES.activated, enters: authored::card_18463::RULES.enters, entry: authored::card_18463::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_18463::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Maw of Kozilek", oracle_id: Some("11b529f0-e365-4500-b54a-44e2ac6e709f"), mana_cost: "{3}{R}", type_line: "Creature — Eldrazi Drone", oracle_keywords: &["Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18464::RULES.keywords, deck_limit: authored::card_18464::RULES.deck_limit }, effect: authored::card_18464::RULES.checked_effect(), triggers: authored::card_18464::RULES.triggers, activated: authored::card_18464::RULES.activated, enters: authored::card_18464::RULES.enters, entry: authored::card_18464::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_18464::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Null Caller", oracle_id: Some("b9d75969-15ac-4509-b95c-a762fc2b99f9"), mana_cost: "{3}{B}", type_line: "Creature — Vampire Shaman", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18465::RULES.keywords, deck_limit: authored::card_18465::RULES.deck_limit }, effect: authored::card_18465::RULES.checked_effect(), triggers: authored::card_18465::RULES.triggers, activated: authored::card_18465::RULES.activated, enters: authored::card_18465::RULES.enters, entry: authored::card_18465::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_18465::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Oath of Chandra", oracle_id: Some("53a0923f-7da8-4e31-a231-9b275916e2a2"), mana_cost: "{1}{R}", type_line: "Legendary Enchantment", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18466::RULES.keywords, deck_limit: authored::card_18466::RULES.deck_limit }, effect: authored::card_18466::RULES.checked_effect(), triggers: authored::card_18466::RULES.triggers, activated: authored::card_18466::RULES.activated, enters: authored::card_18466::RULES.enters, entry: authored::card_18466::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_18466::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Oblivion Strike", oracle_id: Some("ad3564f5-11f7-456b-8881-4db00a18a2ed"), mana_cost: "{3}{B}", type_line: "Sorcery", oracle_keywords: &["Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18467::RULES.keywords, deck_limit: authored::card_18467::RULES.deck_limit }, effect: authored::card_18467::RULES.checked_effect(), triggers: authored::card_18467::RULES.triggers, activated: authored::card_18467::RULES.activated, enters: authored::card_18467::RULES.enters, entry: authored::card_18467::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_18467::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Press into Service", oracle_id: Some("a729a684-9171-4ca9-83ad-1d199afad7bb"), mana_cost: "{4}{R}", type_line: "Sorcery", oracle_keywords: &["Support"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18468::RULES.keywords, deck_limit: authored::card_18468::RULES.deck_limit }, effect: authored::card_18468::RULES.checked_effect(), triggers: authored::card_18468::RULES.triggers, activated: authored::card_18468::RULES.activated, enters: authored::card_18468::RULES.enters, entry: authored::card_18468::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 4 }, rules: &authored::card_18468::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pyromancer's Assault", oracle_id: Some("87038d1b-0fa9-4604-b119-1de56db30144"), mana_cost: "{3}{R}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18469::RULES.keywords, deck_limit: authored::card_18469::RULES.deck_limit }, effect: authored::card_18469::RULES.checked_effect(), triggers: authored::card_18469::RULES.triggers, activated: authored::card_18469::RULES.activated, enters: authored::card_18469::RULES.enters, entry: authored::card_18469::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_18469::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Reality Hemorrhage", oracle_id: Some("21465dcd-c93a-4a2c-ae10-e22ebd5cae2f"), mana_cost: "{1}{R}", type_line: "Instant", oracle_keywords: &["Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18470::RULES.keywords, deck_limit: authored::card_18470::RULES.deck_limit }, effect: authored::card_18470::RULES.checked_effect(), triggers: authored::card_18470::RULES.triggers, activated: authored::card_18470::RULES.activated, enters: authored::card_18470::RULES.enters, entry: authored::card_18470::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_18470::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Reaver Drone", oracle_id: Some("6dd887be-484b-4ecc-8c02-8cce7e43ec89"), mana_cost: "{B}", type_line: "Creature — Eldrazi Drone", oracle_keywords: &["Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18471::RULES.keywords, deck_limit: authored::card_18471::RULES.deck_limit }, effect: authored::card_18471::RULES.checked_effect(), triggers: authored::card_18471::RULES.triggers, activated: authored::card_18471::RULES.activated, enters: authored::card_18471::RULES.enters, entry: authored::card_18471::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_18471::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Reckless Bushwhacker", oracle_id: Some("4fb83127-00cf-4ce7-aedf-cb0b2740c66f"), mana_cost: "{2}{R}", type_line: "Creature — Goblin Warrior Ally", oracle_keywords: &["Haste", "Surge"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18472::RULES.keywords, deck_limit: authored::card_18472::RULES.deck_limit }, effect: authored::card_18472::RULES.checked_effect(), triggers: authored::card_18472::RULES.triggers, activated: authored::card_18472::RULES.activated, enters: authored::card_18472::RULES.enters, entry: authored::card_18472::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_18472::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Remorseless Punishment", oracle_id: Some("42e07167-b490-46ad-9b5c-b483a4bb64e3"), mana_cost: "{3}{B}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18473::RULES.keywords, deck_limit: authored::card_18473::RULES.deck_limit }, effect: authored::card_18473::RULES.checked_effect(), triggers: authored::card_18473::RULES.triggers, activated: authored::card_18473::RULES.activated, enters: authored::card_18473::RULES.enters, entry: authored::card_18473::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 3 }, rules: &authored::card_18473::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sifter of Skulls", oracle_id: Some("688e5e19-8f28-45c4-ace4-a38144f494f1"), mana_cost: "{3}{B}", type_line: "Creature — Eldrazi", oracle_keywords: &["Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18474::RULES.keywords, deck_limit: authored::card_18474::RULES.deck_limit }, effect: authored::card_18474::RULES.checked_effect(), triggers: authored::card_18474::RULES.triggers, activated: authored::card_18474::RULES.activated, enters: authored::card_18474::RULES.enters, entry: authored::card_18474::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_18474::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sky Scourer", oracle_id: Some("d816df03-c79b-4c63-913f-41b38afc173c"), mana_cost: "{1}{B}", type_line: "Creature — Eldrazi Drone", oracle_keywords: &["Flying", "Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18475::RULES.keywords, deck_limit: authored::card_18475::RULES.deck_limit }, effect: authored::card_18475::RULES.checked_effect(), triggers: authored::card_18475::RULES.triggers, activated: authored::card_18475::RULES.activated, enters: authored::card_18475::RULES.enters, entry: authored::card_18475::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_18475::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Slaughter Drone", oracle_id: Some("047e09c0-cbd9-45ba-9729-bf35ebe24e69"), mana_cost: "{1}{B}", type_line: "Creature — Eldrazi Drone", oracle_keywords: &["Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18476::RULES.keywords, deck_limit: authored::card_18476::RULES.deck_limit }, effect: authored::card_18476::RULES.checked_effect(), triggers: authored::card_18476::RULES.triggers, activated: authored::card_18476::RULES.activated, enters: authored::card_18476::RULES.enters, entry: authored::card_18476::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_18476::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tears of Valakut", oracle_id: Some("fce335fb-bc67-4fa4-8d38-097f2a661332"), mana_cost: "{1}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18477::RULES.keywords, deck_limit: authored::card_18477::RULES.deck_limit }, effect: authored::card_18477::RULES.checked_effect(), triggers: authored::card_18477::RULES.triggers, activated: authored::card_18477::RULES.activated, enters: authored::card_18477::RULES.enters, entry: authored::card_18477::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_18477::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tyrant of Valakut", oracle_id: Some("a4ddd9e2-ea59-4bba-bb2f-a655cabbb65c"), mana_cost: "{5}{R}{R}", type_line: "Creature — Dragon", oracle_keywords: &["Flying", "Surge"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18478::RULES.keywords, deck_limit: authored::card_18478::RULES.deck_limit }, effect: authored::card_18478::RULES.checked_effect(), triggers: authored::card_18478::RULES.triggers, activated: authored::card_18478::RULES.activated, enters: authored::card_18478::RULES.enters, entry: authored::card_18478::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 5 }, rules: &authored::card_18478::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Unnatural Endurance", oracle_id: Some("63701aa6-d3b8-4af2-96a4-2dec27d6a661"), mana_cost: "{B}", type_line: "Instant", oracle_keywords: &["Devoid", "Regenerate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18479::RULES.keywords, deck_limit: authored::card_18479::RULES.deck_limit }, effect: authored::card_18479::RULES.checked_effect(), triggers: authored::card_18479::RULES.triggers, activated: authored::card_18479::RULES.activated, enters: authored::card_18479::RULES.enters, entry: authored::card_18479::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_18479::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Visions of Brutality", oracle_id: Some("66553485-4e9d-4049-9e80-3ac903f8127a"), mana_cost: "{1}{B}", type_line: "Enchantment — Aura", oracle_keywords: &["Devoid", "Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18480::RULES.keywords, deck_limit: authored::card_18480::RULES.deck_limit }, effect: authored::card_18480::RULES.checked_effect(), triggers: authored::card_18480::RULES.triggers, activated: authored::card_18480::RULES.activated, enters: authored::card_18480::RULES.enters, entry: authored::card_18480::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_18480::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Witness the End", oracle_id: Some("340d2261-9454-4ab0-827c-49c7e76c7781"), mana_cost: "{3}{B}", type_line: "Sorcery", oracle_keywords: &["Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18481::RULES.keywords, deck_limit: authored::card_18481::RULES.deck_limit }, effect: authored::card_18481::RULES.checked_effect(), triggers: authored::card_18481::RULES.triggers, activated: authored::card_18481::RULES.activated, enters: authored::card_18481::RULES.enters, entry: authored::card_18481::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_18481::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Zada's Commando", oracle_id: Some("d57d1988-5962-4df9-8342-cf04233fd6c7"), mana_cost: "{1}{R}", type_line: "Creature — Goblin Archer Ally", oracle_keywords: &["First strike", "Cohort"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18482::RULES.keywords, deck_limit: authored::card_18482::RULES.deck_limit }, effect: authored::card_18482::RULES.checked_effect(), triggers: authored::card_18482::RULES.triggers, activated: authored::card_18482::RULES.activated, enters: authored::card_18482::RULES.enters, entry: authored::card_18482::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_18482::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Zulaport Chainmage", oracle_id: Some("017f4471-db5a-4ad0-97b3-b1f12b52578a"), mana_cost: "{3}{B}", type_line: "Creature — Human Shaman Ally", oracle_keywords: &["Cohort"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18483::RULES.keywords, deck_limit: authored::card_18483::RULES.deck_limit }, effect: authored::card_18483::RULES.checked_effect(), triggers: authored::card_18483::RULES.triggers, activated: authored::card_18483::RULES.activated, enters: authored::card_18483::RULES.enters, entry: authored::card_18483::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_18483::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Baloth Null", oracle_id: Some("55a0a40c-cb40-469d-9bf3-9c33b378f4f7"), mana_cost: "{4}{B}{G}", type_line: "Creature — Zombie Beast", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18484::RULES.keywords, deck_limit: authored::card_18484::RULES.deck_limit }, effect: authored::card_18484::RULES.checked_effect(), triggers: authored::card_18484::RULES.triggers, activated: authored::card_18484::RULES.activated, enters: authored::card_18484::RULES.enters, entry: authored::card_18484::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 4 }, rules: &authored::card_18484::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Baloth Pup", oracle_id: Some("cb06cf58-3cc6-429a-9bb0-be4b1c53de30"), mana_cost: "{1}{G}", type_line: "Creature — Beast", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18485::RULES.keywords, deck_limit: authored::card_18485::RULES.deck_limit }, effect: authored::card_18485::RULES.checked_effect(), triggers: authored::card_18485::RULES.triggers, activated: authored::card_18485::RULES.activated, enters: authored::card_18485::RULES.enters, entry: authored::card_18485::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_18485::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Birthing Hulk", oracle_id: Some("33899675-0de2-4adb-bf3f-55e18b493015"), mana_cost: "{6}{G}", type_line: "Creature — Eldrazi Drone", oracle_keywords: &["Devoid", "Regenerate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18486::RULES.keywords, deck_limit: authored::card_18486::RULES.deck_limit }, effect: authored::card_18486::RULES.checked_effect(), triggers: authored::card_18486::RULES.triggers, activated: authored::card_18486::RULES.activated, enters: authored::card_18486::RULES.enters, entry: authored::card_18486::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 6 }, rules: &authored::card_18486::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bonds of Mortality", oracle_id: Some("d93ba2f2-bf9b-444b-adbb-3835662734e7"), mana_cost: "{1}{G}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18487::RULES.keywords, deck_limit: authored::card_18487::RULES.deck_limit }, effect: authored::card_18487::RULES.checked_effect(), triggers: authored::card_18487::RULES.triggers, activated: authored::card_18487::RULES.activated, enters: authored::card_18487::RULES.enters, entry: authored::card_18487::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_18487::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cliffhaven Vampire", oracle_id: Some("1915a311-209b-4628-8122-af3055a78fed"), mana_cost: "{2}{W}{B}", type_line: "Creature — Vampire Warrior Ally", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18488::RULES.keywords, deck_limit: authored::card_18488::RULES.deck_limit }, effect: authored::card_18488::RULES.checked_effect(), triggers: authored::card_18488::RULES.triggers, activated: authored::card_18488::RULES.activated, enters: authored::card_18488::RULES.enters, entry: authored::card_18488::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_18488::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Embodiment of Insight", oracle_id: Some("ee1c7532-dc97-432d-964f-1c4087ab5248"), mana_cost: "{4}{G}", type_line: "Creature — Elemental", oracle_keywords: &["Vigilance", "Landfall"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18489::RULES.keywords, deck_limit: authored::card_18489::RULES.deck_limit }, effect: authored::card_18489::RULES.checked_effect(), triggers: authored::card_18489::RULES.triggers, activated: authored::card_18489::RULES.activated, enters: authored::card_18489::RULES.enters, entry: authored::card_18489::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_18489::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Flayer Drone", oracle_id: Some("9e275428-3562-4ed6-8a49-3bb202a5130a"), mana_cost: "{1}{B}{R}", type_line: "Creature — Eldrazi Drone", oracle_keywords: &["Devoid", "First strike"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18490::RULES.keywords, deck_limit: authored::card_18490::RULES.deck_limit }, effect: authored::card_18490::RULES.checked_effect(), triggers: authored::card_18490::RULES.triggers, activated: authored::card_18490::RULES.activated, enters: authored::card_18490::RULES.enters, entry: authored::card_18490::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 1 }, rules: &authored::card_18490::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gladehart Cavalry", oracle_id: Some("4d937ea3-bfd4-4cdf-b722-08f2b99ea2a5"), mana_cost: "{5}{G}{G}", type_line: "Creature — Elf Knight", oracle_keywords: &["Support"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18491::RULES.keywords, deck_limit: authored::card_18491::RULES.deck_limit }, effect: authored::card_18491::RULES.checked_effect(), triggers: authored::card_18491::RULES.triggers, activated: authored::card_18491::RULES.activated, enters: authored::card_18491::RULES.enters, entry: authored::card_18491::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 5 }, rules: &authored::card_18491::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Harvester Troll", oracle_id: Some("28c44f88-1d47-4894-86ce-4089bd761360"), mana_cost: "{3}{G}", type_line: "Creature — Troll", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18492::RULES.keywords, deck_limit: authored::card_18492::RULES.deck_limit }, effect: authored::card_18492::RULES.checked_effect(), triggers: authored::card_18492::RULES.triggers, activated: authored::card_18492::RULES.activated, enters: authored::card_18492::RULES.enters, entry: authored::card_18492::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_18492::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Joraga Auxiliary", oracle_id: Some("b74082da-435c-4e45-9424-1188ad7ef5b3"), mana_cost: "{1}{G}{W}", type_line: "Creature — Elf Soldier Ally", oracle_keywords: &["Support"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18493::RULES.keywords, deck_limit: authored::card_18493::RULES.deck_limit }, effect: authored::card_18493::RULES.checked_effect(), triggers: authored::card_18493::RULES.triggers, activated: authored::card_18493::RULES.activated, enters: authored::card_18493::RULES.enters, entry: authored::card_18493::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_18493::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Jori En, Ruin Diver", oracle_id: Some("4cd9b48e-5774-4a1c-857f-9f4a92db9b41"), mana_cost: "{1}{U}{R}", type_line: "Legendary Creature — Merfolk Wizard", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18494::RULES.keywords, deck_limit: authored::card_18494::RULES.deck_limit }, effect: authored::card_18494::RULES.checked_effect(), triggers: authored::card_18494::RULES.triggers, activated: authored::card_18494::RULES.activated, enters: authored::card_18494::RULES.enters, entry: authored::card_18494::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_18494::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lead by Example", oracle_id: Some("9a50418c-3cdc-4e3e-b02c-6da646093120"), mana_cost: "{1}{G}", type_line: "Instant", oracle_keywords: &["Support"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18495::RULES.keywords, deck_limit: authored::card_18495::RULES.deck_limit }, effect: authored::card_18495::RULES.checked_effect(), triggers: authored::card_18495::RULES.triggers, activated: authored::card_18495::RULES.activated, enters: authored::card_18495::RULES.enters, entry: authored::card_18495::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_18495::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mina and Denn, Wildborn", oracle_id: Some("e091718c-0c26-46d9-b694-f95effbac3e5"), mana_cost: "{2}{R}{G}", type_line: "Legendary Creature — Elf Ally", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18496::RULES.keywords, deck_limit: authored::card_18496::RULES.deck_limit }, effect: authored::card_18496::RULES.checked_effect(), triggers: authored::card_18496::RULES.triggers, activated: authored::card_18496::RULES.activated, enters: authored::card_18496::RULES.enters, entry: authored::card_18496::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 2 }, rules: &authored::card_18496::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mindmelter", oracle_id: Some("dbcceed6-51a9-4ab4-b9a8-d65140661195"), mana_cost: "{1}{U}{B}", type_line: "Creature — Eldrazi Drone", oracle_keywords: &["Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18497::RULES.keywords, deck_limit: authored::card_18497::RULES.deck_limit }, effect: authored::card_18497::RULES.checked_effect(), triggers: authored::card_18497::RULES.triggers, activated: authored::card_18497::RULES.activated, enters: authored::card_18497::RULES.enters, entry: authored::card_18497::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_18497::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nissa's Judgment", oracle_id: Some("14247820-5ecb-40bd-8dee-0625cc745ec2"), mana_cost: "{4}{G}", type_line: "Sorcery", oracle_keywords: &["Support"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18498::RULES.keywords, deck_limit: authored::card_18498::RULES.deck_limit }, effect: authored::card_18498::RULES.checked_effect(), triggers: authored::card_18498::RULES.triggers, activated: authored::card_18498::RULES.activated, enters: authored::card_18498::RULES.enters, entry: authored::card_18498::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_18498::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nissa, Voice of Zendikar", oracle_id: Some("b0f36bf7-bdde-4576-9eca-ec02d41326ab"), mana_cost: "{1}{G}{G}", type_line: "Legendary Planeswalker — Nissa", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18499::RULES.keywords, deck_limit: authored::card_18499::RULES.deck_limit }, effect: authored::card_18499::RULES.checked_effect(), triggers: authored::card_18499::RULES.triggers, activated: authored::card_18499::RULES.activated, enters: authored::card_18499::RULES.enters, entry: authored::card_18499::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 1 }, rules: &authored::card_18499::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Oath of Nissa", oracle_id: Some("c4efdbab-711d-4269-9b24-b05d36f7e5c7"), mana_cost: "{G}", type_line: "Legendary Enchantment", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18500::RULES.keywords, deck_limit: authored::card_18500::RULES.deck_limit }, effect: authored::card_18500::RULES.checked_effect(), triggers: authored::card_18500::RULES.triggers, activated: authored::card_18500::RULES.activated, enters: authored::card_18500::RULES.enters, entry: authored::card_18500::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_18500::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Reflector Mage", oracle_id: Some("5398362d-c45e-4d56-a622-8be1124730b9"), mana_cost: "{1}{W}{U}", type_line: "Creature — Human Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18501::RULES.keywords, deck_limit: authored::card_18501::RULES.deck_limit }, effect: authored::card_18501::RULES.checked_effect(), triggers: authored::card_18501::RULES.triggers, activated: authored::card_18501::RULES.activated, enters: authored::card_18501::RULES.enters, entry: authored::card_18501::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18501::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Relentless Hunter", oracle_id: Some("6881e3ac-9e3d-49d2-b2ac-63feb6f0f2ff"), mana_cost: "{1}{R}{G}", type_line: "Creature — Human Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18502::RULES.keywords, deck_limit: authored::card_18502::RULES.deck_limit }, effect: authored::card_18502::RULES.checked_effect(), triggers: authored::card_18502::RULES.triggers, activated: authored::card_18502::RULES.activated, enters: authored::card_18502::RULES.enters, entry: authored::card_18502::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 1 }, rules: &authored::card_18502::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ruin in Their Wake", oracle_id: Some("68adbc52-34dd-47c4-bb1c-0c51033fe7cc"), mana_cost: "{1}{G}", type_line: "Sorcery", oracle_keywords: &["Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18503::RULES.keywords, deck_limit: authored::card_18503::RULES.deck_limit }, effect: authored::card_18503::RULES.checked_effect(), triggers: authored::card_18503::RULES.triggers, activated: authored::card_18503::RULES.activated, enters: authored::card_18503::RULES.enters, entry: authored::card_18503::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_18503::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Saddleback Lagac", oracle_id: Some("3d720d55-3df8-40fd-bc93-ad99c1105249"), mana_cost: "{3}{G}", type_line: "Creature — Lizard", oracle_keywords: &["Support"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18504::RULES.keywords, deck_limit: authored::card_18504::RULES.deck_limit }, effect: authored::card_18504::RULES.checked_effect(), triggers: authored::card_18504::RULES.triggers, activated: authored::card_18504::RULES.activated, enters: authored::card_18504::RULES.enters, entry: authored::card_18504::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_18504::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Scion Summoner", oracle_id: Some("fa60f3a6-5834-4059-adea-dd17366b7885"), mana_cost: "{2}{G}", type_line: "Creature — Eldrazi Drone", oracle_keywords: &["Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18505::RULES.keywords, deck_limit: authored::card_18505::RULES.deck_limit }, effect: authored::card_18505::RULES.checked_effect(), triggers: authored::card_18505::RULES.triggers, activated: authored::card_18505::RULES.activated, enters: authored::card_18505::RULES.enters, entry: authored::card_18505::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_18505::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Seed Guardian", oracle_id: Some("728045bf-0959-44ff-8de9-16ec35fd248f"), mana_cost: "{2}{G}{G}", type_line: "Creature — Elemental", oracle_keywords: &["Reach"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18506::RULES.keywords, deck_limit: authored::card_18506::RULES.deck_limit }, effect: authored::card_18506::RULES.checked_effect(), triggers: authored::card_18506::RULES.triggers, activated: authored::card_18506::RULES.activated, enters: authored::card_18506::RULES.enters, entry: authored::card_18506::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 2 }, rules: &authored::card_18506::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stalking Drone", oracle_id: Some("2659cc53-d20d-476f-bc64-4b35a4288d0e"), mana_cost: "{1}{G}", type_line: "Creature — Eldrazi Drone", oracle_keywords: &["Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18507::RULES.keywords, deck_limit: authored::card_18507::RULES.deck_limit }, effect: authored::card_18507::RULES.checked_effect(), triggers: authored::card_18507::RULES.triggers, activated: authored::card_18507::RULES.activated, enters: authored::card_18507::RULES.enters, entry: authored::card_18507::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_18507::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stormchaser Mage", oracle_id: Some("32902854-2c64-431e-9d9c-9a23e52afb1b"), mana_cost: "{U}{R}", type_line: "Creature — Human Wizard", oracle_keywords: &["Flying", "Prowess", "Haste"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18508::RULES.keywords, deck_limit: authored::card_18508::RULES.deck_limit }, effect: authored::card_18508::RULES.checked_effect(), triggers: authored::card_18508::RULES.triggers, activated: authored::card_18508::RULES.activated, enters: authored::card_18508::RULES.enters, entry: authored::card_18508::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_18508::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sylvan Advocate", oracle_id: Some("beaf7a85-426a-4a33-80c8-33ad01614ad3"), mana_cost: "{1}{G}", type_line: "Creature — Elf Druid Ally", oracle_keywords: &["Vigilance"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18509::RULES.keywords, deck_limit: authored::card_18509::RULES.deck_limit }, effect: authored::card_18509::RULES.checked_effect(), triggers: authored::card_18509::RULES.triggers, activated: authored::card_18509::RULES.activated, enters: authored::card_18509::RULES.enters, entry: authored::card_18509::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_18509::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vile Redeemer", oracle_id: Some("a7a88bcc-eac2-4f74-804f-b49d16560184"), mana_cost: "{2}{G}", type_line: "Creature — Eldrazi", oracle_keywords: &["Devoid", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18510::RULES.keywords, deck_limit: authored::card_18510::RULES.deck_limit }, effect: authored::card_18510::RULES.checked_effect(), triggers: authored::card_18510::RULES.triggers, activated: authored::card_18510::RULES.activated, enters: authored::card_18510::RULES.enters, entry: authored::card_18510::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_18510::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Void Grafter", oracle_id: Some("01d202b9-1ac6-484c-a208-a8bc69bccdb2"), mana_cost: "{1}{G}{U}", type_line: "Creature — Eldrazi Drone", oracle_keywords: &["Devoid", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18511::RULES.keywords, deck_limit: authored::card_18511::RULES.deck_limit }, effect: authored::card_18511::RULES.checked_effect(), triggers: authored::card_18511::RULES.triggers, activated: authored::card_18511::RULES.activated, enters: authored::card_18511::RULES.enters, entry: authored::card_18511::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_18511::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Weapons Trainer", oracle_id: Some("d193f3b7-d205-4c49-ae52-6a095282e0b3"), mana_cost: "{R}{W}", type_line: "Creature — Human Soldier Ally", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18512::RULES.keywords, deck_limit: authored::card_18512::RULES.deck_limit }, effect: authored::card_18512::RULES.checked_effect(), triggers: authored::card_18512::RULES.triggers, activated: authored::card_18512::RULES.activated, enters: authored::card_18512::RULES.enters, entry: authored::card_18512::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_18512::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "World Breaker", oracle_id: Some("deeb7e22-b207-42de-b9d4-f790403d52a9"), mana_cost: "{6}{G}", type_line: "Creature — Eldrazi", oracle_keywords: &["Reach", "Devoid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18513::RULES.keywords, deck_limit: authored::card_18513::RULES.deck_limit }, effect: authored::card_18513::RULES.checked_effect(), triggers: authored::card_18513::RULES.triggers, activated: authored::card_18513::RULES.activated, enters: authored::card_18513::RULES.enters, entry: authored::card_18513::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 6 }, rules: &authored::card_18513::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Zendikar Resurgent", oracle_id: Some("a0af158b-f42a-4022-a438-e0a2e1fd6d9e"), mana_cost: "{5}{G}{G}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18514::RULES.keywords, deck_limit: authored::card_18514::RULES.deck_limit }, effect: authored::card_18514::RULES.checked_effect(), triggers: authored::card_18514::RULES.triggers, activated: authored::card_18514::RULES.activated, enters: authored::card_18514::RULES.enters, entry: authored::card_18514::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 5 }, rules: &authored::card_18514::RULES },
];
}
pub use cards::ENTRIES;
