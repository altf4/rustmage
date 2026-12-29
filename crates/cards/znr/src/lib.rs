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
pub(super) mod card_2042 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/highborn_vampire.rs"));
const _: () = assert!(matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9308 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/allied_assault.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9309 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/angel_of_destiny.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9310 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/angelheart_protector.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9311 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/archon_of_emeria.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9312 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/archpriest_of_iona.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9313 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/attended_healer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9314 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/canyon_jerboa.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9315 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/cliffhaven_sell_sword.rs"));
const _: () = assert!(matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9316 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/dauntless_unity.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9317 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/emeria_captain.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9318 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/emeria_s_call_emeria_shattered_skyclave.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9319 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/emeria_shattered_skyclave.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9320 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/expedition_healer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9321 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/farsight_adept.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9322 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/fearless_fledgling.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9323 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/journey_to_oblivion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9324 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/kabira_outrider.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9325 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/kabira_takedown_kabira_plateau.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9326 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/kabira_plateau.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9327 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/kitesail_cleric.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9328 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/kor_blademaster.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9329 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/kor_celebrant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9330 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/legion_angel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9331 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/luminarch_aspirant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9332 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/makindi_ox.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9333 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/makindi_stampede_makindi_mesas.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9334 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/makindi_mesas.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9335 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/maul_of_the_skyclaves.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9336 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/mesa_lynx.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9337 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/nahiri_s_binding.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9338 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/ondu_inversion_ondu_skyruins.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9339 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/ondu_skyruins.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9340 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/paired_tactician.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9341 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/practiced_tactics.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9342 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/pressure_point.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9343 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/prowling_felidar.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9344 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/resolute_strike.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9345 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/sea_gate_banneret.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9346 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/sejiri_shelter_sejiri_glacier.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9347 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/sejiri_glacier.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9348 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/shepherd_of_heroes.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9349 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/skyclave_apparition.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9350 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/skyclave_cleric_skyclave_basilica.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9351 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/skyclave_basilica.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9352 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/squad_commander.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9353 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/smite_the_monstrous.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9354 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/tazeem_raptor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9355 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/tazri_beacon_of_unity.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9356 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/anticognition.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9357 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/beyeen_veil_beyeen_coast.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9358 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/beyeen_coast.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9359 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/bubble_snare.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9360 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/cascade_seer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9361 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/charix_the_raging_isle.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9362 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/chilling_trap.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9363 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/cleric_of_chill_depths.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9364 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/concerted_defense.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9365 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/confounding_conundrum.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9366 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/coralhelm_chronicler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9367 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/cunning_geysermage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9368 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/deliberate.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9369 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/expedition_diviner.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9370 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/field_research.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9371 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/glacial_grasp.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9372 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/glasspool_mimic_glasspool_shore.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9373 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/glasspool_shore.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9374 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/inscription_of_insight.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9375 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/jace_mirror_mage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9376 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/jwari_disruption_jwari_ruins.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9377 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/jwari_ruins.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9378 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/living_tempest.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9379 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/lullmage_s_domination.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9380 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/maddening_cacophony.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9381 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/master_of_winds.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9382 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/merfolk_falconer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9383 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/merfolk_windrobber.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9384 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/nimble_trapfinder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9385 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/risen_riptide.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9386 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/roost_of_drakes.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9387 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/ruin_crab.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9388 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/sea_gate_restoration_sea_gate_reborn.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9389 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/sea_gate_reborn.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9390 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/sea_gate_stormcaller.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9391 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/seafloor_stalker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9392 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/shell_shield.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9393 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/silundi_vision_silundi_isle.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9394 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/silundi_isle.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9395 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/skyclave_plunder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9396 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/skyclave_squid.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9397 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/sure_footed_infiltrator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9398 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/tazeem_roilmage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9399 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/thieving_skydiver.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9400 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/umara_wizard_umara_skyfalls.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9401 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/umara_skyfalls.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9402 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/windrider_wizard.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9403 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/zulaport_duelist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9404 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/acquisitions_expert.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9405 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/agadeem_s_awakening_agadeem_the_undercrypt.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9406 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/agadeem_the_undercrypt.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9407 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/blackbloom_rogue_blackbloom_bog.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9408 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/blackbloom_bog.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9409 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/blood_beckoning.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9410 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/blood_price.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9411 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/bloodchief_s_thirst.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9412 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/coveted_prize.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9413 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/deadly_alliance.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9414 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/demon_s_disciple.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9415 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/drana_the_last_bloodchief.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9416 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/drana_s_silencer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9417 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/dreadwurm.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9418 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/expedition_skulker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9419 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/ghastly_gloomhunter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9420 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/guul_draz_mucklord.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9421 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/hagra_constrictor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9422 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/hagra_mauling_hagra_broodpit.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9423 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/hagra_broodpit.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9424 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/inscription_of_ruin.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9425 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/lithoform_blight.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9426 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/malakir_blood_priest.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9427 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/malakir_rebirth_malakir_mire.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9428 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/malakir_mire.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9429 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/mind_carver.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9430 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/mind_drain.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9431 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/nighthawk_scavenger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9432 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/nimana_skitter_sneak.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9433 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/nimana_skydancer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9434 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/oblivion_s_hunger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9435 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/pelakka_predation_pelakka_caverns.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9436 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/pelakka_caverns.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9437 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/scion_of_the_swarm.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9438 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/scourge_of_the_skyclaves.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9439 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/shadow_stinger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9440 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/shadows_verdict.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9441 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/skyclave_shade.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9442 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/skyclave_shadowcat.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9443 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/soul_shatter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9444 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/subtle_strike.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9445 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/taborax_hope_s_demise.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9446 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/thwart_the_grave.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9447 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/zof_consumption_zof_bloodbog.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9448 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/zof_bloodbog.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9449 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/akoum_hellhound.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9450 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/akoum_warrior_akoum_teeth.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9451 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/akoum_teeth.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9452 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/ardent_electromancer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9453 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/cinderclasm.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9454 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/cleansing_wildfire.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9455 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/expedition_champion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9456 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/fireblade_charger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9457 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/fissure_wizard.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9458 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/goma_fada_vanguard.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9459 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/grotag_bug_catcher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9460 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/grotag_night_runner.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9461 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/inordinate_rage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9462 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/kargan_intimidator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9463 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/kazuul_s_fury_kazuul_s_cliffs.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9464 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/kazuul_s_cliffs.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9465 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/leyline_tyrant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9466 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/magmatic_channeler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9467 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/molten_blast.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9468 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/moraug_fury_of_akoum.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9469 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/nahiri_s_lithoforming.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9470 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/pyroclastic_hellion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9471 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/relic_robber.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9472 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/rockslide_sorcerer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9473 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/roil_eruption.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9474 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/roiling_vortex.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9475 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/scavenged_blade.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9476 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/scorch_rider.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9477 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/shatterskull_charger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9478 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/shatterskull_minotaur.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9479 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/shatterskull_smashing_shatterskull_the_hammer_pass.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9480 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/shatterskull_the_hammer_pass.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9481 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/sizzling_barrage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9482 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/skyclave_geopede.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9483 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/sneaking_guide.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9484 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/song_mad_treachery_song_mad_ruins.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9485 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/song_mad_ruins.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9486 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/spikefield_hazard_spikefield_cave.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9487 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/spikefield_cave.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9488 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/synchronized_spellcraft.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9489 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/teeterpeak_ambusher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9490 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/thundering_rebuke.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9491 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/thundering_sparkmage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9492 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/tormenting_voice.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9493 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/tuktuk_rubblefort.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9494 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/valakut_awakening_valakut_stoneforge.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9495 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/valakut_stoneforge.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9496 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/valakut_exploration.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9497 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/wayward_guide_beast.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9498 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/adventure_awaits.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9499 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/ancient_greenwarden.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9500 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/ashaya_soul_of_the_wild.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9501 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/bala_ged_recovery_bala_ged_sanctuary.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9502 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/bala_ged_sanctuary.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9503 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/canopy_baloth.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9504 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/cragplate_baloth.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9505 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/dauntless_survivor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9506 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/inscription_of_abundance.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9507 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/iridescent_hornbeetle.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9508 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/joraga_visionary.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9509 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/kazandu_mammoth_kazandu_valley.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9510 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/kazandu_valley.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9511 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/kazandu_nectarpot.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9512 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/kazandu_stomper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9513 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/khalni_ambush_khalni_territory.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9514 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/khalni_territory.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9515 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/lotus_cobra.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9516 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/might_of_murasa.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9517 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/murasa_brute.rs"));
const _: () = assert!(matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9518 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/murasa_sproutling.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9519 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/nissa_s_zendikon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9520 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/oran_rief_ooze.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9521 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/reclaim_the_wastes.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9522 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/roiling_regrowth.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9523 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/scale_the_heights.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9524 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/scute_swarm.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9525 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/skyclave_pick_axe.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9526 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/springmantle_cleric.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9527 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/strength_of_solidarity.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9528 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/swarm_shambler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9529 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/tajuru_blightblade.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9530 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/tajuru_paragon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9531 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/tajuru_snarecaster.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9532 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/tangled_florahedron_tangled_vale.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9533 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/tangled_vale.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9534 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/taunting_arbormage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9535 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/territorial_scythecat.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9536 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/turntimber_ascetic.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9537 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/turntimber_symbiosis_turntimber_serpentine_wood.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9538 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/turntimber_serpentine_wood.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9539 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/vastwood_fortification_vastwood_thicket.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9540 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/vastwood_thicket.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9541 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/vastwood_surge.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9542 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/veteran_adventurer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9543 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/vine_gecko.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9544 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/akiri_fearless_voyager.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9545 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/brushfire_elemental.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9546 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/cleric_of_life_s_bond.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9547 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/grakmaw_skyclave_ravager.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9548 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/kargan_warleader.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9549 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/kaza_roil_chaser.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9550 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/linvala_shield_of_sea_gate.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9551 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/lullmage_s_familiar.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9552 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/moss_pit_skeleton.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9553 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/murasa_rootgrazer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9554 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/nahiri_heir_of_the_ancients.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9555 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/nissa_of_shadowed_boughs.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9556 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/omnath_locus_of_creation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9557 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/orah_skyclave_hierophant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9558 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/phylath_world_sculptor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9559 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/ravager_s_mace.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9560 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/soaring_thought_thief.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9561 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/spoils_of_adventure.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9562 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/umara_mystic.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9563 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/verazol_the_split_current.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9564 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/yasharn_implacable_earth.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9565 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/zagras_thief_of_heartbeats.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9566 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/zareth_san_the_trickster.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9567 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/cliffhaven_kitesail.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9568 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/forsaken_monument.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9569 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/lithoform_engine.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9570 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/myriad_construct.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9571 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/relic_amulet.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9572 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/relic_axe.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9573 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/relic_golem.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9574 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/relic_vial.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9575 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/sea_gate_colossus.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9576 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/skyclave_relic.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9577 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/skyclave_sentinel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9578 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/spare_supplies.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9579 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/stonework_packbeast.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9580 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/utility_knife.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9581 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/base_camp.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9582 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/branchloft_pathway_boulderloft_pathway.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9583 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/boulderloft_pathway.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9584 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/brightclimb_pathway_grimclimb_pathway.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9585 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/grimclimb_pathway.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9586 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/clearwater_pathway_murkwater_pathway.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9587 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/murkwater_pathway.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9588 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/cragcrown_pathway_timbercrown_pathway.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9589 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/timbercrown_pathway.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9590 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/needleverge_pathway_pillarverge_pathway.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9591 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/pillarverge_pathway.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9592 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/riverglide_pathway_lavaglide_pathway.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_9593 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/lavaglide_pathway.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_9594 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/znr/throne_of_makindi.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
}
#[rustfmt::skip]
pub static ENTRIES: [CatalogueEntry; 288] = [
CatalogueEntry { definition: Definition { info: CardInfo { name: "Highborn Vampire", oracle_id: Some("1adcf587-9035-4299-a2bd-62f805fdd897"), mana_cost: "{3}{B}", type_line: "Creature — Vampire Warrior", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2042::RULES.keywords, deck_limit: authored::card_2042::RULES.deck_limit }, effect: authored::card_2042::RULES.checked_effect(), triggers: authored::card_2042::RULES.triggers, activated: authored::card_2042::RULES.activated, enters: authored::card_2042::RULES.enters, entry: authored::card_2042::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_2042::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Allied Assault", oracle_id: Some("31d8c2c4-3309-4eee-a704-f760f381f080"), mana_cost: "{2}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9308::RULES.keywords, deck_limit: authored::card_9308::RULES.deck_limit }, effect: authored::card_9308::RULES.checked_effect(), triggers: authored::card_9308::RULES.triggers, activated: authored::card_9308::RULES.activated, enters: authored::card_9308::RULES.enters, entry: authored::card_9308::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_9308::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Angel of Destiny", oracle_id: Some("02f46271-c90d-4318-9004-74e7bee64a89"), mana_cost: "{3}{W}{W}", type_line: "Creature — Angel Cleric", oracle_keywords: &["Flying", "Double strike"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9309::RULES.keywords, deck_limit: authored::card_9309::RULES.deck_limit }, effect: authored::card_9309::RULES.checked_effect(), triggers: authored::card_9309::RULES.triggers, activated: authored::card_9309::RULES.activated, enters: authored::card_9309::RULES.enters, entry: authored::card_9309::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_9309::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Angelheart Protector", oracle_id: Some("42aa599f-de2f-411a-8cf3-f5cfb40568b3"), mana_cost: "{2}{W}", type_line: "Creature — Human Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9310::RULES.keywords, deck_limit: authored::card_9310::RULES.deck_limit }, effect: authored::card_9310::RULES.checked_effect(), triggers: authored::card_9310::RULES.triggers, activated: authored::card_9310::RULES.activated, enters: authored::card_9310::RULES.enters, entry: authored::card_9310::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_9310::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Archon of Emeria", oracle_id: Some("ceef2d5a-77ea-4e56-9806-fd1a2d5be400"), mana_cost: "{2}{W}", type_line: "Creature — Archon", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9311::RULES.keywords, deck_limit: authored::card_9311::RULES.deck_limit }, effect: authored::card_9311::RULES.checked_effect(), triggers: authored::card_9311::RULES.triggers, activated: authored::card_9311::RULES.activated, enters: authored::card_9311::RULES.enters, entry: authored::card_9311::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_9311::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Archpriest of Iona", oracle_id: Some("a8730922-3f47-4c07-bdd5-4a0f557a3d3d"), mana_cost: "{W}", type_line: "Creature — Human Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9312::RULES.keywords, deck_limit: authored::card_9312::RULES.deck_limit }, effect: authored::card_9312::RULES.checked_effect(), triggers: authored::card_9312::RULES.triggers, activated: authored::card_9312::RULES.activated, enters: authored::card_9312::RULES.enters, entry: authored::card_9312::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9312::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Attended Healer", oracle_id: Some("9442a18b-9093-4a10-ab61-6962f5af3bb6"), mana_cost: "{3}{W}", type_line: "Creature — Kor Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9313::RULES.keywords, deck_limit: authored::card_9313::RULES.deck_limit }, effect: authored::card_9313::RULES.checked_effect(), triggers: authored::card_9313::RULES.triggers, activated: authored::card_9313::RULES.activated, enters: authored::card_9313::RULES.enters, entry: authored::card_9313::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_9313::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Canyon Jerboa", oracle_id: Some("254d4918-de40-4ac4-b542-f5c67a5e21eb"), mana_cost: "{2}{W}", type_line: "Creature — Mouse", oracle_keywords: &["Landfall"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9314::RULES.keywords, deck_limit: authored::card_9314::RULES.deck_limit }, effect: authored::card_9314::RULES.checked_effect(), triggers: authored::card_9314::RULES.triggers, activated: authored::card_9314::RULES.activated, enters: authored::card_9314::RULES.enters, entry: authored::card_9314::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_9314::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cliffhaven Sell-Sword", oracle_id: Some("5f0c8c60-96f1-4b26-a9f6-386e1cec517d"), mana_cost: "{1}{W}", type_line: "Creature — Kor Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9315::RULES.keywords, deck_limit: authored::card_9315::RULES.deck_limit }, effect: authored::card_9315::RULES.checked_effect(), triggers: authored::card_9315::RULES.triggers, activated: authored::card_9315::RULES.activated, enters: authored::card_9315::RULES.enters, entry: authored::card_9315::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_9315::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dauntless Unity", oracle_id: Some("dc665ddc-4326-4860-94ba-c40ced8b0af6"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &["Kicker"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9316::RULES.keywords, deck_limit: authored::card_9316::RULES.deck_limit }, effect: authored::card_9316::RULES.checked_effect(), triggers: authored::card_9316::RULES.triggers, activated: authored::card_9316::RULES.activated, enters: authored::card_9316::RULES.enters, entry: authored::card_9316::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_9316::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Emeria Captain", oracle_id: Some("151cafcb-a589-4681-a914-7313246a7626"), mana_cost: "{3}{W}", type_line: "Creature — Angel Warrior", oracle_keywords: &["Flying", "Vigilance"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9317::RULES.keywords, deck_limit: authored::card_9317::RULES.deck_limit }, effect: authored::card_9317::RULES.checked_effect(), triggers: authored::card_9317::RULES.triggers, activated: authored::card_9317::RULES.activated, enters: authored::card_9317::RULES.enters, entry: authored::card_9317::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_9317::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Emeria's Call", oracle_id: Some("6ec2a242-9068-4ee2-8ac8-8341cc570f56"), mana_cost: "{4}{W}{W}{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9318::RULES.keywords, deck_limit: authored::card_9318::RULES.deck_limit }, effect: authored::card_9318::RULES.checked_effect(), triggers: authored::card_9318::RULES.triggers, activated: authored::card_9318::RULES.activated, enters: authored::card_9318::RULES.enters, entry: authored::card_9318::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [3, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_9318::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Emeria, Shattered Skyclave", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9319::RULES.keywords, deck_limit: authored::card_9319::RULES.deck_limit }, effect: authored::card_9319::RULES.checked_effect(), triggers: authored::card_9319::RULES.triggers, activated: authored::card_9319::RULES.activated, enters: authored::card_9319::RULES.enters, entry: authored::card_9319::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9319::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Expedition Healer", oracle_id: Some("e8fbdf4b-ef64-4b82-b67f-ae5568772256"), mana_cost: "{1}{W}", type_line: "Creature — Kor Cleric", oracle_keywords: &["Vigilance"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9320::RULES.keywords, deck_limit: authored::card_9320::RULES.deck_limit }, effect: authored::card_9320::RULES.checked_effect(), triggers: authored::card_9320::RULES.triggers, activated: authored::card_9320::RULES.activated, enters: authored::card_9320::RULES.enters, entry: authored::card_9320::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_9320::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Farsight Adept", oracle_id: Some("72b10cba-0f46-4b99-9634-e7173ac4c259"), mana_cost: "{2}{W}", type_line: "Creature — Kor Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9321::RULES.keywords, deck_limit: authored::card_9321::RULES.deck_limit }, effect: authored::card_9321::RULES.checked_effect(), triggers: authored::card_9321::RULES.triggers, activated: authored::card_9321::RULES.activated, enters: authored::card_9321::RULES.enters, entry: authored::card_9321::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_9321::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fearless Fledgling", oracle_id: Some("75ae9b87-7137-47a0-b3e1-8915ccd0edf1"), mana_cost: "{1}{W}", type_line: "Creature — Griffin", oracle_keywords: &["Landfall"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9322::RULES.keywords, deck_limit: authored::card_9322::RULES.deck_limit }, effect: authored::card_9322::RULES.checked_effect(), triggers: authored::card_9322::RULES.triggers, activated: authored::card_9322::RULES.activated, enters: authored::card_9322::RULES.enters, entry: authored::card_9322::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_9322::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Journey to Oblivion", oracle_id: Some("31e8c1e1-520a-4e64-a221-203afc819fcf"), mana_cost: "{4}{W}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9323::RULES.keywords, deck_limit: authored::card_9323::RULES.deck_limit }, effect: authored::card_9323::RULES.checked_effect(), triggers: authored::card_9323::RULES.triggers, activated: authored::card_9323::RULES.activated, enters: authored::card_9323::RULES.enters, entry: authored::card_9323::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_9323::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kabira Outrider", oracle_id: Some("69f9a2fc-4873-4d7f-8405-3fb9a2091de5"), mana_cost: "{3}{W}", type_line: "Creature — Human Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9324::RULES.keywords, deck_limit: authored::card_9324::RULES.deck_limit }, effect: authored::card_9324::RULES.checked_effect(), triggers: authored::card_9324::RULES.triggers, activated: authored::card_9324::RULES.activated, enters: authored::card_9324::RULES.enters, entry: authored::card_9324::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_9324::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kabira Takedown", oracle_id: Some("0bb73c07-0220-4ba9-8d85-3c357c223833"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9325::RULES.keywords, deck_limit: authored::card_9325::RULES.deck_limit }, effect: authored::card_9325::RULES.checked_effect(), triggers: authored::card_9325::RULES.triggers, activated: authored::card_9325::RULES.activated, enters: authored::card_9325::RULES.enters, entry: authored::card_9325::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_9325::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kabira Plateau", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9326::RULES.keywords, deck_limit: authored::card_9326::RULES.deck_limit }, effect: authored::card_9326::RULES.checked_effect(), triggers: authored::card_9326::RULES.triggers, activated: authored::card_9326::RULES.activated, enters: authored::card_9326::RULES.enters, entry: authored::card_9326::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9326::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kitesail Cleric", oracle_id: Some("0b9bb0d7-4139-46b6-a058-2f79be64aef2"), mana_cost: "{W}", type_line: "Creature — Kor Cleric", oracle_keywords: &["Kicker", "Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9327::RULES.keywords, deck_limit: authored::card_9327::RULES.deck_limit }, effect: authored::card_9327::RULES.checked_effect(), triggers: authored::card_9327::RULES.triggers, activated: authored::card_9327::RULES.activated, enters: authored::card_9327::RULES.enters, entry: authored::card_9327::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9327::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kor Blademaster", oracle_id: Some("194260af-aba5-4d18-a69b-eedb97ed4a4b"), mana_cost: "{1}{W}", type_line: "Creature — Kor Warrior", oracle_keywords: &["Double strike"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9328::RULES.keywords, deck_limit: authored::card_9328::RULES.deck_limit }, effect: authored::card_9328::RULES.checked_effect(), triggers: authored::card_9328::RULES.triggers, activated: authored::card_9328::RULES.activated, enters: authored::card_9328::RULES.enters, entry: authored::card_9328::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_9328::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kor Celebrant", oracle_id: Some("3f8f0ce9-d2ce-45cc-9fbf-0e2819b07a3e"), mana_cost: "{2}{W}", type_line: "Creature — Kor Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9329::RULES.keywords, deck_limit: authored::card_9329::RULES.deck_limit }, effect: authored::card_9329::RULES.checked_effect(), triggers: authored::card_9329::RULES.triggers, activated: authored::card_9329::RULES.activated, enters: authored::card_9329::RULES.enters, entry: authored::card_9329::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_9329::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Legion Angel", oracle_id: Some("843c9962-dee1-449d-8106-6383df32bcf6"), mana_cost: "{2}{W}{W}", type_line: "Creature — Angel Warrior", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9330::RULES.keywords, deck_limit: authored::card_9330::RULES.deck_limit }, effect: authored::card_9330::RULES.checked_effect(), triggers: authored::card_9330::RULES.triggers, activated: authored::card_9330::RULES.activated, enters: authored::card_9330::RULES.enters, entry: authored::card_9330::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_9330::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Luminarch Aspirant", oracle_id: Some("cb9994b9-924b-4e10-9075-9cfbec88f2bf"), mana_cost: "{1}{W}", type_line: "Creature — Human Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9331::RULES.keywords, deck_limit: authored::card_9331::RULES.deck_limit }, effect: authored::card_9331::RULES.checked_effect(), triggers: authored::card_9331::RULES.triggers, activated: authored::card_9331::RULES.activated, enters: authored::card_9331::RULES.enters, entry: authored::card_9331::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_9331::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Makindi Ox", oracle_id: Some("e4f0fa12-542b-485f-a792-3a8aba933522"), mana_cost: "{4}{W}", type_line: "Creature — Ox", oracle_keywords: &["Landfall"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9332::RULES.keywords, deck_limit: authored::card_9332::RULES.deck_limit }, effect: authored::card_9332::RULES.checked_effect(), triggers: authored::card_9332::RULES.triggers, activated: authored::card_9332::RULES.activated, enters: authored::card_9332::RULES.enters, entry: authored::card_9332::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_9332::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Makindi Stampede", oracle_id: Some("342e08f9-d4d0-4408-8621-66e087058616"), mana_cost: "{3}{W}{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9333::RULES.keywords, deck_limit: authored::card_9333::RULES.deck_limit }, effect: authored::card_9333::RULES.checked_effect(), triggers: authored::card_9333::RULES.triggers, activated: authored::card_9333::RULES.activated, enters: authored::card_9333::RULES.enters, entry: authored::card_9333::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_9333::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Makindi Mesas", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9334::RULES.keywords, deck_limit: authored::card_9334::RULES.deck_limit }, effect: authored::card_9334::RULES.checked_effect(), triggers: authored::card_9334::RULES.triggers, activated: authored::card_9334::RULES.activated, enters: authored::card_9334::RULES.enters, entry: authored::card_9334::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9334::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Maul of the Skyclaves", oracle_id: Some("088a1f56-198c-41a1-b244-ec1c7a771041"), mana_cost: "{2}{W}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9335::RULES.keywords, deck_limit: authored::card_9335::RULES.deck_limit }, effect: authored::card_9335::RULES.checked_effect(), triggers: authored::card_9335::RULES.triggers, activated: authored::card_9335::RULES.activated, enters: authored::card_9335::RULES.enters, entry: authored::card_9335::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_9335::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mesa Lynx", oracle_id: Some("211add65-b63d-43ad-8d69-b0598e003fef"), mana_cost: "{1}{W}", type_line: "Creature — Cat", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9336::RULES.keywords, deck_limit: authored::card_9336::RULES.deck_limit }, effect: authored::card_9336::RULES.checked_effect(), triggers: authored::card_9336::RULES.triggers, activated: authored::card_9336::RULES.activated, enters: authored::card_9336::RULES.enters, entry: authored::card_9336::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_9336::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nahiri's Binding", oracle_id: Some("8f674382-78b5-462c-9a7f-c5f613c317d4"), mana_cost: "{1}{W}{W}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9337::RULES.keywords, deck_limit: authored::card_9337::RULES.deck_limit }, effect: authored::card_9337::RULES.checked_effect(), triggers: authored::card_9337::RULES.triggers, activated: authored::card_9337::RULES.activated, enters: authored::card_9337::RULES.enters, entry: authored::card_9337::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_9337::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ondu Inversion", oracle_id: Some("15fc4e74-300e-4c2d-8ed7-004553b2f7c2"), mana_cost: "{6}{W}{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9338::RULES.keywords, deck_limit: authored::card_9338::RULES.deck_limit }, effect: authored::card_9338::RULES.checked_effect(), triggers: authored::card_9338::RULES.triggers, activated: authored::card_9338::RULES.activated, enters: authored::card_9338::RULES.enters, entry: authored::card_9338::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 6 }, rules: &authored::card_9338::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ondu Skyruins", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9339::RULES.keywords, deck_limit: authored::card_9339::RULES.deck_limit }, effect: authored::card_9339::RULES.checked_effect(), triggers: authored::card_9339::RULES.triggers, activated: authored::card_9339::RULES.activated, enters: authored::card_9339::RULES.enters, entry: authored::card_9339::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9339::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Paired Tactician", oracle_id: Some("99262e50-94c1-4796-a7bf-11d7b6164839"), mana_cost: "{2}{W}", type_line: "Creature — Human Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9340::RULES.keywords, deck_limit: authored::card_9340::RULES.deck_limit }, effect: authored::card_9340::RULES.checked_effect(), triggers: authored::card_9340::RULES.triggers, activated: authored::card_9340::RULES.activated, enters: authored::card_9340::RULES.enters, entry: authored::card_9340::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_9340::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Practiced Tactics", oracle_id: Some("612c9079-adae-4fe5-9a72-8efc09ddfe5c"), mana_cost: "{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9341::RULES.keywords, deck_limit: authored::card_9341::RULES.deck_limit }, effect: authored::card_9341::RULES.checked_effect(), triggers: authored::card_9341::RULES.triggers, activated: authored::card_9341::RULES.activated, enters: authored::card_9341::RULES.enters, entry: authored::card_9341::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9341::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pressure Point", oracle_id: Some("d4bbdd0c-e578-49ed-b2f7-b1decb04ee87"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9342::RULES.keywords, deck_limit: authored::card_9342::RULES.deck_limit }, effect: authored::card_9342::RULES.checked_effect(), triggers: authored::card_9342::RULES.triggers, activated: authored::card_9342::RULES.activated, enters: authored::card_9342::RULES.enters, entry: authored::card_9342::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_9342::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Prowling Felidar", oracle_id: Some("ed26f6bf-fcd6-4cf4-9b65-a492cb79f2df"), mana_cost: "{3}{W}", type_line: "Creature — Cat Beast", oracle_keywords: &["Vigilance", "Landfall"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9343::RULES.keywords, deck_limit: authored::card_9343::RULES.deck_limit }, effect: authored::card_9343::RULES.checked_effect(), triggers: authored::card_9343::RULES.triggers, activated: authored::card_9343::RULES.activated, enters: authored::card_9343::RULES.enters, entry: authored::card_9343::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_9343::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Resolute Strike", oracle_id: Some("563e9574-3f60-4558-88cb-aaf97caa7515"), mana_cost: "{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9344::RULES.keywords, deck_limit: authored::card_9344::RULES.deck_limit }, effect: authored::card_9344::RULES.checked_effect(), triggers: authored::card_9344::RULES.triggers, activated: authored::card_9344::RULES.activated, enters: authored::card_9344::RULES.enters, entry: authored::card_9344::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9344::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sea Gate Banneret", oracle_id: Some("ddf12758-b356-4ff8-b0ce-547083498335"), mana_cost: "{W}", type_line: "Creature — Kor Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9345::RULES.keywords, deck_limit: authored::card_9345::RULES.deck_limit }, effect: authored::card_9345::RULES.checked_effect(), triggers: authored::card_9345::RULES.triggers, activated: authored::card_9345::RULES.activated, enters: authored::card_9345::RULES.enters, entry: authored::card_9345::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9345::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sejiri Shelter", oracle_id: Some("d54e4e37-042b-44a5-918d-757308545d4d"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9346::RULES.keywords, deck_limit: authored::card_9346::RULES.deck_limit }, effect: authored::card_9346::RULES.checked_effect(), triggers: authored::card_9346::RULES.triggers, activated: authored::card_9346::RULES.activated, enters: authored::card_9346::RULES.enters, entry: authored::card_9346::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_9346::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sejiri Glacier", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9347::RULES.keywords, deck_limit: authored::card_9347::RULES.deck_limit }, effect: authored::card_9347::RULES.checked_effect(), triggers: authored::card_9347::RULES.triggers, activated: authored::card_9347::RULES.activated, enters: authored::card_9347::RULES.enters, entry: authored::card_9347::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9347::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shepherd of Heroes", oracle_id: Some("6a732900-6529-4d5c-ab94-52bd0048d483"), mana_cost: "{4}{W}", type_line: "Creature — Angel Cleric", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9348::RULES.keywords, deck_limit: authored::card_9348::RULES.deck_limit }, effect: authored::card_9348::RULES.checked_effect(), triggers: authored::card_9348::RULES.triggers, activated: authored::card_9348::RULES.activated, enters: authored::card_9348::RULES.enters, entry: authored::card_9348::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_9348::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Skyclave Apparition", oracle_id: Some("d90af00a-d322-4265-9954-7b1e80702e18"), mana_cost: "{1}{W}{W}", type_line: "Creature — Kor Spirit", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9349::RULES.keywords, deck_limit: authored::card_9349::RULES.deck_limit }, effect: authored::card_9349::RULES.checked_effect(), triggers: authored::card_9349::RULES.triggers, activated: authored::card_9349::RULES.activated, enters: authored::card_9349::RULES.enters, entry: authored::card_9349::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_9349::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Skyclave Cleric", oracle_id: Some("da9e3910-9a1c-43a9-9138-ca971b2bccae"), mana_cost: "{1}{W}", type_line: "Creature — Kor Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9350::RULES.keywords, deck_limit: authored::card_9350::RULES.deck_limit }, effect: authored::card_9350::RULES.checked_effect(), triggers: authored::card_9350::RULES.triggers, activated: authored::card_9350::RULES.activated, enters: authored::card_9350::RULES.enters, entry: authored::card_9350::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_9350::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Skyclave Basilica", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9351::RULES.keywords, deck_limit: authored::card_9351::RULES.deck_limit }, effect: authored::card_9351::RULES.checked_effect(), triggers: authored::card_9351::RULES.triggers, activated: authored::card_9351::RULES.activated, enters: authored::card_9351::RULES.enters, entry: authored::card_9351::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9351::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Squad Commander", oracle_id: Some("11f21b50-b4b6-449e-a66a-eedd2920ed93"), mana_cost: "{3}{W}", type_line: "Creature — Kor Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9352::RULES.keywords, deck_limit: authored::card_9352::RULES.deck_limit }, effect: authored::card_9352::RULES.checked_effect(), triggers: authored::card_9352::RULES.triggers, activated: authored::card_9352::RULES.activated, enters: authored::card_9352::RULES.enters, entry: authored::card_9352::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_9352::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Smite the Monstrous", oracle_id: Some("649512ed-4908-450a-9652-b2c80df5e24d"), mana_cost: "{3}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9353::RULES.keywords, deck_limit: authored::card_9353::RULES.deck_limit }, effect: authored::card_9353::RULES.checked_effect(), triggers: authored::card_9353::RULES.triggers, activated: authored::card_9353::RULES.activated, enters: authored::card_9353::RULES.enters, entry: authored::card_9353::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_9353::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tazeem Raptor", oracle_id: Some("3111f8b7-36af-4390-af99-5b8976b2f241"), mana_cost: "{2}{W}", type_line: "Creature — Bird", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9354::RULES.keywords, deck_limit: authored::card_9354::RULES.deck_limit }, effect: authored::card_9354::RULES.checked_effect(), triggers: authored::card_9354::RULES.triggers, activated: authored::card_9354::RULES.activated, enters: authored::card_9354::RULES.enters, entry: authored::card_9354::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_9354::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tazri, Beacon of Unity", oracle_id: Some("ce703e1d-b7b2-4b8b-a12c-714fc152d0a5"), mana_cost: "{4}{W}", type_line: "Legendary Creature — Human Warrior", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_9355::RULES.keywords, deck_limit: authored::card_9355::RULES.deck_limit }, effect: authored::card_9355::RULES.checked_effect(), triggers: authored::card_9355::RULES.triggers, activated: authored::card_9355::RULES.activated, enters: authored::card_9355::RULES.enters, entry: authored::card_9355::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_9355::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Anticognition", oracle_id: Some("4728e320-d29b-4019-8ab5-e45319c77c40"), mana_cost: "{1}{U}", type_line: "Instant", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9356::RULES.keywords, deck_limit: authored::card_9356::RULES.deck_limit }, effect: authored::card_9356::RULES.checked_effect(), triggers: authored::card_9356::RULES.triggers, activated: authored::card_9356::RULES.activated, enters: authored::card_9356::RULES.enters, entry: authored::card_9356::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_9356::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Beyeen Veil", oracle_id: Some("b03de49d-246f-44e2-9487-9e4e43ec7be4"), mana_cost: "{1}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9357::RULES.keywords, deck_limit: authored::card_9357::RULES.deck_limit }, effect: authored::card_9357::RULES.checked_effect(), triggers: authored::card_9357::RULES.triggers, activated: authored::card_9357::RULES.activated, enters: authored::card_9357::RULES.enters, entry: authored::card_9357::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_9357::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Beyeen Coast", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9358::RULES.keywords, deck_limit: authored::card_9358::RULES.deck_limit }, effect: authored::card_9358::RULES.checked_effect(), triggers: authored::card_9358::RULES.triggers, activated: authored::card_9358::RULES.activated, enters: authored::card_9358::RULES.enters, entry: authored::card_9358::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9358::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bubble Snare", oracle_id: Some("be315fa6-afb5-4ab6-a143-7bbf37046d15"), mana_cost: "{U}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant", "Kicker"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9359::RULES.keywords, deck_limit: authored::card_9359::RULES.deck_limit }, effect: authored::card_9359::RULES.checked_effect(), triggers: authored::card_9359::RULES.triggers, activated: authored::card_9359::RULES.activated, enters: authored::card_9359::RULES.enters, entry: authored::card_9359::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9359::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cascade Seer", oracle_id: Some("08992e72-49b5-4d40-8b44-cb5abfe5ce0d"), mana_cost: "{3}{U}", type_line: "Creature — Merfolk Wizard", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9360::RULES.keywords, deck_limit: authored::card_9360::RULES.deck_limit }, effect: authored::card_9360::RULES.checked_effect(), triggers: authored::card_9360::RULES.triggers, activated: authored::card_9360::RULES.activated, enters: authored::card_9360::RULES.enters, entry: authored::card_9360::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_9360::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Charix, the Raging Isle", oracle_id: Some("c38cc5fe-936a-4d61-a816-9be773ae1d02"), mana_cost: "{2}{U}{U}", type_line: "Legendary Creature — Leviathan Crab", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_9361::RULES.keywords, deck_limit: authored::card_9361::RULES.deck_limit }, effect: authored::card_9361::RULES.checked_effect(), triggers: authored::card_9361::RULES.triggers, activated: authored::card_9361::RULES.activated, enters: authored::card_9361::RULES.enters, entry: authored::card_9361::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_9361::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Chilling Trap", oracle_id: Some("7ac49129-7da2-4729-b48c-b6da279c212e"), mana_cost: "{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9362::RULES.keywords, deck_limit: authored::card_9362::RULES.deck_limit }, effect: authored::card_9362::RULES.checked_effect(), triggers: authored::card_9362::RULES.triggers, activated: authored::card_9362::RULES.activated, enters: authored::card_9362::RULES.enters, entry: authored::card_9362::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9362::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cleric of Chill Depths", oracle_id: Some("99c13f8d-7f18-48ce-86da-c74ddb6c1205"), mana_cost: "{1}{U}", type_line: "Creature — Merfolk Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9363::RULES.keywords, deck_limit: authored::card_9363::RULES.deck_limit }, effect: authored::card_9363::RULES.checked_effect(), triggers: authored::card_9363::RULES.triggers, activated: authored::card_9363::RULES.activated, enters: authored::card_9363::RULES.enters, entry: authored::card_9363::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_9363::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Concerted Defense", oracle_id: Some("77f02ae6-2411-4378-b5e0-cc1cf5964458"), mana_cost: "{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9364::RULES.keywords, deck_limit: authored::card_9364::RULES.deck_limit }, effect: authored::card_9364::RULES.checked_effect(), triggers: authored::card_9364::RULES.triggers, activated: authored::card_9364::RULES.activated, enters: authored::card_9364::RULES.enters, entry: authored::card_9364::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9364::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Confounding Conundrum", oracle_id: Some("f86b9a01-62fc-4120-8914-5054ed48d37e"), mana_cost: "{1}{U}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9365::RULES.keywords, deck_limit: authored::card_9365::RULES.deck_limit }, effect: authored::card_9365::RULES.checked_effect(), triggers: authored::card_9365::RULES.triggers, activated: authored::card_9365::RULES.activated, enters: authored::card_9365::RULES.enters, entry: authored::card_9365::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_9365::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Coralhelm Chronicler", oracle_id: Some("621fc513-b16a-4c09-93f8-424e688471e2"), mana_cost: "{2}{U}", type_line: "Creature — Merfolk Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9366::RULES.keywords, deck_limit: authored::card_9366::RULES.deck_limit }, effect: authored::card_9366::RULES.checked_effect(), triggers: authored::card_9366::RULES.triggers, activated: authored::card_9366::RULES.activated, enters: authored::card_9366::RULES.enters, entry: authored::card_9366::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_9366::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cunning Geysermage", oracle_id: Some("746768bc-9abc-495f-ad00-4b58497dce0d"), mana_cost: "{2}{U}", type_line: "Creature — Human Wizard", oracle_keywords: &["Kicker"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9367::RULES.keywords, deck_limit: authored::card_9367::RULES.deck_limit }, effect: authored::card_9367::RULES.checked_effect(), triggers: authored::card_9367::RULES.triggers, activated: authored::card_9367::RULES.activated, enters: authored::card_9367::RULES.enters, entry: authored::card_9367::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_9367::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deliberate", oracle_id: Some("362fc643-ab76-4160-a73e-73397464db40"), mana_cost: "{1}{U}", type_line: "Instant", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9368::RULES.keywords, deck_limit: authored::card_9368::RULES.deck_limit }, effect: authored::card_9368::RULES.checked_effect(), triggers: authored::card_9368::RULES.triggers, activated: authored::card_9368::RULES.activated, enters: authored::card_9368::RULES.enters, entry: authored::card_9368::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_9368::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Expedition Diviner", oracle_id: Some("bd6bc87d-fc75-43bc-a7d7-49d89dabcd3a"), mana_cost: "{3}{U}", type_line: "Creature — Merfolk Wizard", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9369::RULES.keywords, deck_limit: authored::card_9369::RULES.deck_limit }, effect: authored::card_9369::RULES.checked_effect(), triggers: authored::card_9369::RULES.triggers, activated: authored::card_9369::RULES.activated, enters: authored::card_9369::RULES.enters, entry: authored::card_9369::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_9369::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Field Research", oracle_id: Some("bb377cf8-29ee-489e-86a9-93f4dc2ae02e"), mana_cost: "{2}{U}", type_line: "Sorcery", oracle_keywords: &["Kicker"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9370::RULES.keywords, deck_limit: authored::card_9370::RULES.deck_limit }, effect: authored::card_9370::RULES.checked_effect(), triggers: authored::card_9370::RULES.triggers, activated: authored::card_9370::RULES.activated, enters: authored::card_9370::RULES.enters, entry: authored::card_9370::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_9370::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Glacial Grasp", oracle_id: Some("c3006be3-a796-4238-95dd-1e8e47c063b5"), mana_cost: "{2}{U}", type_line: "Instant", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9371::RULES.keywords, deck_limit: authored::card_9371::RULES.deck_limit }, effect: authored::card_9371::RULES.checked_effect(), triggers: authored::card_9371::RULES.triggers, activated: authored::card_9371::RULES.activated, enters: authored::card_9371::RULES.enters, entry: authored::card_9371::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_9371::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Glasspool Mimic", oracle_id: Some("c178953c-3888-4edd-9d0c-265bd82b1d24"), mana_cost: "{2}{U}", type_line: "Creature — Shapeshifter Rogue", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9372::RULES.keywords, deck_limit: authored::card_9372::RULES.deck_limit }, effect: authored::card_9372::RULES.checked_effect(), triggers: authored::card_9372::RULES.triggers, activated: authored::card_9372::RULES.activated, enters: authored::card_9372::RULES.enters, entry: authored::card_9372::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_9372::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Glasspool Shore", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9373::RULES.keywords, deck_limit: authored::card_9373::RULES.deck_limit }, effect: authored::card_9373::RULES.checked_effect(), triggers: authored::card_9373::RULES.triggers, activated: authored::card_9373::RULES.activated, enters: authored::card_9373::RULES.enters, entry: authored::card_9373::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9373::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Inscription of Insight", oracle_id: Some("1551fe97-437e-4e89-a0d2-c398cb2155e4"), mana_cost: "{3}{U}", type_line: "Sorcery", oracle_keywords: &["Kicker", "Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9374::RULES.keywords, deck_limit: authored::card_9374::RULES.deck_limit }, effect: authored::card_9374::RULES.checked_effect(), triggers: authored::card_9374::RULES.triggers, activated: authored::card_9374::RULES.activated, enters: authored::card_9374::RULES.enters, entry: authored::card_9374::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_9374::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Jace, Mirror Mage", oracle_id: Some("7ca99e2f-faf2-4301-a0ae-7cb880ba965b"), mana_cost: "{1}{U}{U}", type_line: "Legendary Planeswalker — Jace", oracle_keywords: &["Kicker", "Scry"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_9375::RULES.keywords, deck_limit: authored::card_9375::RULES.deck_limit }, effect: authored::card_9375::RULES.checked_effect(), triggers: authored::card_9375::RULES.triggers, activated: authored::card_9375::RULES.activated, enters: authored::card_9375::RULES.enters, entry: authored::card_9375::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_9375::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Jwari Disruption", oracle_id: Some("941a4b14-ea2a-4bd0-8cc2-d609f80df32c"), mana_cost: "{1}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9376::RULES.keywords, deck_limit: authored::card_9376::RULES.deck_limit }, effect: authored::card_9376::RULES.checked_effect(), triggers: authored::card_9376::RULES.triggers, activated: authored::card_9376::RULES.activated, enters: authored::card_9376::RULES.enters, entry: authored::card_9376::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_9376::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Jwari Ruins", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9377::RULES.keywords, deck_limit: authored::card_9377::RULES.deck_limit }, effect: authored::card_9377::RULES.checked_effect(), triggers: authored::card_9377::RULES.triggers, activated: authored::card_9377::RULES.activated, enters: authored::card_9377::RULES.enters, entry: authored::card_9377::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9377::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Living Tempest", oracle_id: Some("d684553a-f225-49af-90eb-399f55ef65df"), mana_cost: "{4}{U}", type_line: "Creature — Elemental", oracle_keywords: &["Flying", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9378::RULES.keywords, deck_limit: authored::card_9378::RULES.deck_limit }, effect: authored::card_9378::RULES.checked_effect(), triggers: authored::card_9378::RULES.triggers, activated: authored::card_9378::RULES.activated, enters: authored::card_9378::RULES.enters, entry: authored::card_9378::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_9378::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lullmage's Domination", oracle_id: Some("fdac480b-03b5-4ece-b42a-e6928b609419"), mana_cost: "{X}{U}{U}{U}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9379::RULES.keywords, deck_limit: authored::card_9379::RULES.deck_limit }, effect: authored::card_9379::RULES.checked_effect(), triggers: authored::card_9379::RULES.triggers, activated: authored::card_9379::RULES.activated, enters: authored::card_9379::RULES.enters, entry: authored::card_9379::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 3, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9379::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Maddening Cacophony", oracle_id: Some("e0f0f290-c83f-4d97-9f5d-786c7136b0d1"), mana_cost: "{1}{U}", type_line: "Sorcery", oracle_keywords: &["Mill", "Kicker"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9380::RULES.keywords, deck_limit: authored::card_9380::RULES.deck_limit }, effect: authored::card_9380::RULES.checked_effect(), triggers: authored::card_9380::RULES.triggers, activated: authored::card_9380::RULES.activated, enters: authored::card_9380::RULES.enters, entry: authored::card_9380::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_9380::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Master of Winds", oracle_id: Some("7accdc91-3140-4096-a71f-0cee38d29e96"), mana_cost: "{2}{U}{U}", type_line: "Creature — Sphinx Wizard", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9381::RULES.keywords, deck_limit: authored::card_9381::RULES.deck_limit }, effect: authored::card_9381::RULES.checked_effect(), triggers: authored::card_9381::RULES.triggers, activated: authored::card_9381::RULES.activated, enters: authored::card_9381::RULES.enters, entry: authored::card_9381::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_9381::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Merfolk Falconer", oracle_id: Some("77d5d435-d794-46c0-b630-a460973cf75a"), mana_cost: "{3}{U}{U}", type_line: "Creature — Merfolk Wizard", oracle_keywords: &["Scry", "Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9382::RULES.keywords, deck_limit: authored::card_9382::RULES.deck_limit }, effect: authored::card_9382::RULES.checked_effect(), triggers: authored::card_9382::RULES.triggers, activated: authored::card_9382::RULES.activated, enters: authored::card_9382::RULES.enters, entry: authored::card_9382::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_9382::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Merfolk Windrobber", oracle_id: Some("be8b9bef-a98d-40a8-bedd-d78f1f08f93b"), mana_cost: "{U}", type_line: "Creature — Merfolk Rogue", oracle_keywords: &["Flying", "Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9383::RULES.keywords, deck_limit: authored::card_9383::RULES.deck_limit }, effect: authored::card_9383::RULES.checked_effect(), triggers: authored::card_9383::RULES.triggers, activated: authored::card_9383::RULES.activated, enters: authored::card_9383::RULES.enters, entry: authored::card_9383::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9383::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nimble Trapfinder", oracle_id: Some("e95a9488-3f86-4598-9c6e-6b1b959f8570"), mana_cost: "{1}{U}", type_line: "Creature — Human Rogue", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9384::RULES.keywords, deck_limit: authored::card_9384::RULES.deck_limit }, effect: authored::card_9384::RULES.checked_effect(), triggers: authored::card_9384::RULES.triggers, activated: authored::card_9384::RULES.activated, enters: authored::card_9384::RULES.enters, entry: authored::card_9384::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_9384::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Risen Riptide", oracle_id: Some("e682ad51-001c-4465-951e-43df96b7d3b9"), mana_cost: "{2}{U}", type_line: "Creature — Elemental", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9385::RULES.keywords, deck_limit: authored::card_9385::RULES.deck_limit }, effect: authored::card_9385::RULES.checked_effect(), triggers: authored::card_9385::RULES.triggers, activated: authored::card_9385::RULES.activated, enters: authored::card_9385::RULES.enters, entry: authored::card_9385::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_9385::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Roost of Drakes", oracle_id: Some("05e73886-8311-4a0d-9c8d-4a03c7f20ea2"), mana_cost: "{U}", type_line: "Enchantment", oracle_keywords: &["Kicker"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9386::RULES.keywords, deck_limit: authored::card_9386::RULES.deck_limit }, effect: authored::card_9386::RULES.checked_effect(), triggers: authored::card_9386::RULES.triggers, activated: authored::card_9386::RULES.activated, enters: authored::card_9386::RULES.enters, entry: authored::card_9386::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9386::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ruin Crab", oracle_id: Some("8afc00d4-a1c6-4329-af2c-a7f58a0c33e7"), mana_cost: "{U}", type_line: "Creature — Crab", oracle_keywords: &["Mill", "Landfall"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9387::RULES.keywords, deck_limit: authored::card_9387::RULES.deck_limit }, effect: authored::card_9387::RULES.checked_effect(), triggers: authored::card_9387::RULES.triggers, activated: authored::card_9387::RULES.activated, enters: authored::card_9387::RULES.enters, entry: authored::card_9387::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9387::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sea Gate Restoration", oracle_id: Some("4a8d41fe-e04d-484b-a7d1-19be311e6ca7"), mana_cost: "{4}{U}{U}{U}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9388::RULES.keywords, deck_limit: authored::card_9388::RULES.deck_limit }, effect: authored::card_9388::RULES.checked_effect(), triggers: authored::card_9388::RULES.triggers, activated: authored::card_9388::RULES.activated, enters: authored::card_9388::RULES.enters, entry: authored::card_9388::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 3, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_9388::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sea Gate, Reborn", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9389::RULES.keywords, deck_limit: authored::card_9389::RULES.deck_limit }, effect: authored::card_9389::RULES.checked_effect(), triggers: authored::card_9389::RULES.triggers, activated: authored::card_9389::RULES.activated, enters: authored::card_9389::RULES.enters, entry: authored::card_9389::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9389::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sea Gate Stormcaller", oracle_id: Some("675de007-a71e-4036-8204-140c67871b7f"), mana_cost: "{1}{U}", type_line: "Creature — Human Wizard", oracle_keywords: &["Kicker"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9390::RULES.keywords, deck_limit: authored::card_9390::RULES.deck_limit }, effect: authored::card_9390::RULES.checked_effect(), triggers: authored::card_9390::RULES.triggers, activated: authored::card_9390::RULES.activated, enters: authored::card_9390::RULES.enters, entry: authored::card_9390::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_9390::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Seafloor Stalker", oracle_id: Some("d3ee7f5d-56b4-4d87-9642-dcd8449dfb45"), mana_cost: "{2}{U}", type_line: "Creature — Merfolk Rogue", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9391::RULES.keywords, deck_limit: authored::card_9391::RULES.deck_limit }, effect: authored::card_9391::RULES.checked_effect(), triggers: authored::card_9391::RULES.triggers, activated: authored::card_9391::RULES.activated, enters: authored::card_9391::RULES.enters, entry: authored::card_9391::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_9391::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shell Shield", oracle_id: Some("73535033-2875-4a82-98d5-84548e349f13"), mana_cost: "{U}", type_line: "Instant", oracle_keywords: &["Kicker"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9392::RULES.keywords, deck_limit: authored::card_9392::RULES.deck_limit }, effect: authored::card_9392::RULES.checked_effect(), triggers: authored::card_9392::RULES.triggers, activated: authored::card_9392::RULES.activated, enters: authored::card_9392::RULES.enters, entry: authored::card_9392::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9392::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Silundi Vision", oracle_id: Some("b0182ca0-f353-4012-9121-6f4ac9f7a046"), mana_cost: "{2}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9393::RULES.keywords, deck_limit: authored::card_9393::RULES.deck_limit }, effect: authored::card_9393::RULES.checked_effect(), triggers: authored::card_9393::RULES.triggers, activated: authored::card_9393::RULES.activated, enters: authored::card_9393::RULES.enters, entry: authored::card_9393::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_9393::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Silundi Isle", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9394::RULES.keywords, deck_limit: authored::card_9394::RULES.deck_limit }, effect: authored::card_9394::RULES.checked_effect(), triggers: authored::card_9394::RULES.triggers, activated: authored::card_9394::RULES.activated, enters: authored::card_9394::RULES.enters, entry: authored::card_9394::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9394::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Skyclave Plunder", oracle_id: Some("d2d5f9b8-7caf-42c8-934b-3f4b81468914"), mana_cost: "{4}{U}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9395::RULES.keywords, deck_limit: authored::card_9395::RULES.deck_limit }, effect: authored::card_9395::RULES.checked_effect(), triggers: authored::card_9395::RULES.triggers, activated: authored::card_9395::RULES.activated, enters: authored::card_9395::RULES.enters, entry: authored::card_9395::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_9395::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Skyclave Squid", oracle_id: Some("301d36e7-06ff-48ed-a7e8-c7d3c72e1e2f"), mana_cost: "{1}{U}", type_line: "Creature — Squid", oracle_keywords: &["Defender", "Landfall"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9396::RULES.keywords, deck_limit: authored::card_9396::RULES.deck_limit }, effect: authored::card_9396::RULES.checked_effect(), triggers: authored::card_9396::RULES.triggers, activated: authored::card_9396::RULES.activated, enters: authored::card_9396::RULES.enters, entry: authored::card_9396::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_9396::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sure-Footed Infiltrator", oracle_id: Some("e6108735-8370-4611-ad59-d7da7fd0323f"), mana_cost: "{3}{U}", type_line: "Creature — Merfolk Rogue", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9397::RULES.keywords, deck_limit: authored::card_9397::RULES.deck_limit }, effect: authored::card_9397::RULES.checked_effect(), triggers: authored::card_9397::RULES.triggers, activated: authored::card_9397::RULES.activated, enters: authored::card_9397::RULES.enters, entry: authored::card_9397::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_9397::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tazeem Roilmage", oracle_id: Some("55a277b4-575f-463b-913c-7857acad20be"), mana_cost: "{1}{U}", type_line: "Creature — Merfolk Wizard", oracle_keywords: &["Kicker"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9398::RULES.keywords, deck_limit: authored::card_9398::RULES.deck_limit }, effect: authored::card_9398::RULES.checked_effect(), triggers: authored::card_9398::RULES.triggers, activated: authored::card_9398::RULES.activated, enters: authored::card_9398::RULES.enters, entry: authored::card_9398::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_9398::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thieving Skydiver", oracle_id: Some("f509ac02-f22e-4d1a-9fe1-afa96dd7806d"), mana_cost: "{1}{U}", type_line: "Creature — Merfolk Rogue", oracle_keywords: &["Kicker", "Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9399::RULES.keywords, deck_limit: authored::card_9399::RULES.deck_limit }, effect: authored::card_9399::RULES.checked_effect(), triggers: authored::card_9399::RULES.triggers, activated: authored::card_9399::RULES.activated, enters: authored::card_9399::RULES.enters, entry: authored::card_9399::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_9399::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Umara Wizard", oracle_id: Some("6bc668f4-8fc7-4aaf-891b-277d8328b376"), mana_cost: "{4}{U}", type_line: "Creature — Merfolk Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9400::RULES.keywords, deck_limit: authored::card_9400::RULES.deck_limit }, effect: authored::card_9400::RULES.checked_effect(), triggers: authored::card_9400::RULES.triggers, activated: authored::card_9400::RULES.activated, enters: authored::card_9400::RULES.enters, entry: authored::card_9400::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_9400::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Umara Skyfalls", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9401::RULES.keywords, deck_limit: authored::card_9401::RULES.deck_limit }, effect: authored::card_9401::RULES.checked_effect(), triggers: authored::card_9401::RULES.triggers, activated: authored::card_9401::RULES.activated, enters: authored::card_9401::RULES.enters, entry: authored::card_9401::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9401::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Windrider Wizard", oracle_id: Some("78e65286-204d-43ab-8929-b8e2191b1fce"), mana_cost: "{2}{U}", type_line: "Creature — Human Wizard", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9402::RULES.keywords, deck_limit: authored::card_9402::RULES.deck_limit }, effect: authored::card_9402::RULES.checked_effect(), triggers: authored::card_9402::RULES.triggers, activated: authored::card_9402::RULES.activated, enters: authored::card_9402::RULES.enters, entry: authored::card_9402::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_9402::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Zulaport Duelist", oracle_id: Some("e8237d12-2860-4cc8-85a4-458e4c68e69a"), mana_cost: "{U}", type_line: "Creature — Human Rogue", oracle_keywords: &["Flash", "Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9403::RULES.keywords, deck_limit: authored::card_9403::RULES.deck_limit }, effect: authored::card_9403::RULES.checked_effect(), triggers: authored::card_9403::RULES.triggers, activated: authored::card_9403::RULES.activated, enters: authored::card_9403::RULES.enters, entry: authored::card_9403::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9403::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Acquisitions Expert", oracle_id: Some("07e5f59e-3a98-4e01-a368-0be60e0463ba"), mana_cost: "{1}{B}", type_line: "Creature — Human Rogue", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9404::RULES.keywords, deck_limit: authored::card_9404::RULES.deck_limit }, effect: authored::card_9404::RULES.checked_effect(), triggers: authored::card_9404::RULES.triggers, activated: authored::card_9404::RULES.activated, enters: authored::card_9404::RULES.enters, entry: authored::card_9404::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_9404::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Agadeem's Awakening", oracle_id: Some("562d71b9-1646-474e-9293-55da6947a758"), mana_cost: "{X}{B}{B}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9405::RULES.keywords, deck_limit: authored::card_9405::RULES.deck_limit }, effect: authored::card_9405::RULES.checked_effect(), triggers: authored::card_9405::RULES.triggers, activated: authored::card_9405::RULES.activated, enters: authored::card_9405::RULES.enters, entry: authored::card_9405::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 3, 0, 0, 0], generic: 0 }, rules: &authored::card_9405::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Agadeem, the Undercrypt", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9406::RULES.keywords, deck_limit: authored::card_9406::RULES.deck_limit }, effect: authored::card_9406::RULES.checked_effect(), triggers: authored::card_9406::RULES.triggers, activated: authored::card_9406::RULES.activated, enters: authored::card_9406::RULES.enters, entry: authored::card_9406::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9406::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Blackbloom Rogue", oracle_id: Some("34320ebf-da97-44a4-bbeb-a9da06548289"), mana_cost: "{2}{B}", type_line: "Creature — Human Rogue", oracle_keywords: &["Menace"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9407::RULES.keywords, deck_limit: authored::card_9407::RULES.deck_limit }, effect: authored::card_9407::RULES.checked_effect(), triggers: authored::card_9407::RULES.triggers, activated: authored::card_9407::RULES.activated, enters: authored::card_9407::RULES.enters, entry: authored::card_9407::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_9407::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Blackbloom Bog", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9408::RULES.keywords, deck_limit: authored::card_9408::RULES.deck_limit }, effect: authored::card_9408::RULES.checked_effect(), triggers: authored::card_9408::RULES.triggers, activated: authored::card_9408::RULES.activated, enters: authored::card_9408::RULES.enters, entry: authored::card_9408::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9408::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Blood Beckoning", oracle_id: Some("67a48e3f-2388-42a9-a8b1-97c08761f807"), mana_cost: "{B}", type_line: "Sorcery", oracle_keywords: &["Kicker"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9409::RULES.keywords, deck_limit: authored::card_9409::RULES.deck_limit }, effect: authored::card_9409::RULES.checked_effect(), triggers: authored::card_9409::RULES.triggers, activated: authored::card_9409::RULES.activated, enters: authored::card_9409::RULES.enters, entry: authored::card_9409::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_9409::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Blood Price", oracle_id: Some("93c6554f-096d-4556-81ca-e87e29265887"), mana_cost: "{3}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9410::RULES.keywords, deck_limit: authored::card_9410::RULES.deck_limit }, effect: authored::card_9410::RULES.checked_effect(), triggers: authored::card_9410::RULES.triggers, activated: authored::card_9410::RULES.activated, enters: authored::card_9410::RULES.enters, entry: authored::card_9410::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_9410::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bloodchief's Thirst", oracle_id: Some("4236851b-5366-43a1-bde4-f525b4fbcbce"), mana_cost: "{B}", type_line: "Sorcery", oracle_keywords: &["Kicker"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9411::RULES.keywords, deck_limit: authored::card_9411::RULES.deck_limit }, effect: authored::card_9411::RULES.checked_effect(), triggers: authored::card_9411::RULES.triggers, activated: authored::card_9411::RULES.activated, enters: authored::card_9411::RULES.enters, entry: authored::card_9411::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_9411::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Coveted Prize", oracle_id: Some("56204530-7ab5-4610-9570-fba2673725ad"), mana_cost: "{4}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9412::RULES.keywords, deck_limit: authored::card_9412::RULES.deck_limit }, effect: authored::card_9412::RULES.checked_effect(), triggers: authored::card_9412::RULES.triggers, activated: authored::card_9412::RULES.activated, enters: authored::card_9412::RULES.enters, entry: authored::card_9412::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_9412::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deadly Alliance", oracle_id: Some("0d2cdcc6-da65-4f66-ba38-111efad44919"), mana_cost: "{4}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9413::RULES.keywords, deck_limit: authored::card_9413::RULES.deck_limit }, effect: authored::card_9413::RULES.checked_effect(), triggers: authored::card_9413::RULES.triggers, activated: authored::card_9413::RULES.activated, enters: authored::card_9413::RULES.enters, entry: authored::card_9413::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_9413::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Demon's Disciple", oracle_id: Some("d5a33091-a348-4b13-8dbd-79ab0ad99afe"), mana_cost: "{2}{B}", type_line: "Creature — Human Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9414::RULES.keywords, deck_limit: authored::card_9414::RULES.deck_limit }, effect: authored::card_9414::RULES.checked_effect(), triggers: authored::card_9414::RULES.triggers, activated: authored::card_9414::RULES.activated, enters: authored::card_9414::RULES.enters, entry: authored::card_9414::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_9414::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Drana, the Last Bloodchief", oracle_id: Some("3ae3b901-4d36-40e2-b861-26209fa1e823"), mana_cost: "{3}{B}{B}", type_line: "Legendary Creature — Vampire Cleric", oracle_keywords: &["Flying"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_9415::RULES.keywords, deck_limit: authored::card_9415::RULES.deck_limit }, effect: authored::card_9415::RULES.checked_effect(), triggers: authored::card_9415::RULES.triggers, activated: authored::card_9415::RULES.activated, enters: authored::card_9415::RULES.enters, entry: authored::card_9415::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 3 }, rules: &authored::card_9415::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Drana's Silencer", oracle_id: Some("8e993c7a-606d-47f0-bdea-6ad197a59426"), mana_cost: "{5}{B}", type_line: "Creature — Vampire Rogue", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9416::RULES.keywords, deck_limit: authored::card_9416::RULES.deck_limit }, effect: authored::card_9416::RULES.checked_effect(), triggers: authored::card_9416::RULES.triggers, activated: authored::card_9416::RULES.activated, enters: authored::card_9416::RULES.enters, entry: authored::card_9416::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 5 }, rules: &authored::card_9416::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dreadwurm", oracle_id: Some("9feb7600-f844-4573-bcb7-d6b34473517b"), mana_cost: "{4}{B}", type_line: "Creature — Wurm Horror", oracle_keywords: &["Landfall"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9417::RULES.keywords, deck_limit: authored::card_9417::RULES.deck_limit }, effect: authored::card_9417::RULES.checked_effect(), triggers: authored::card_9417::RULES.triggers, activated: authored::card_9417::RULES.activated, enters: authored::card_9417::RULES.enters, entry: authored::card_9417::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_9417::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Expedition Skulker", oracle_id: Some("1b6e0d65-202e-4fd3-861e-8d2eaffe3269"), mana_cost: "{1}{B}", type_line: "Creature — Vampire Rogue", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9418::RULES.keywords, deck_limit: authored::card_9418::RULES.deck_limit }, effect: authored::card_9418::RULES.checked_effect(), triggers: authored::card_9418::RULES.triggers, activated: authored::card_9418::RULES.activated, enters: authored::card_9418::RULES.enters, entry: authored::card_9418::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_9418::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ghastly Gloomhunter", oracle_id: Some("70ab65ff-724f-4126-b472-97fa03ca3a34"), mana_cost: "{1}{B}", type_line: "Creature — Zombie Bat", oracle_keywords: &["Kicker", "Flying", "Lifelink"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9419::RULES.keywords, deck_limit: authored::card_9419::RULES.deck_limit }, effect: authored::card_9419::RULES.checked_effect(), triggers: authored::card_9419::RULES.triggers, activated: authored::card_9419::RULES.activated, enters: authored::card_9419::RULES.enters, entry: authored::card_9419::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_9419::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Guul Draz Mucklord", oracle_id: Some("ad62cd58-fe6f-4844-b3dc-5ba21327fc43"), mana_cost: "{2}{B}", type_line: "Creature — Crocodile", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9420::RULES.keywords, deck_limit: authored::card_9420::RULES.deck_limit }, effect: authored::card_9420::RULES.checked_effect(), triggers: authored::card_9420::RULES.triggers, activated: authored::card_9420::RULES.activated, enters: authored::card_9420::RULES.enters, entry: authored::card_9420::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_9420::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hagra Constrictor", oracle_id: Some("3282c7fb-b43d-4dd6-b5a3-cc7d93e01f19"), mana_cost: "{2}{B}", type_line: "Creature — Snake", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9421::RULES.keywords, deck_limit: authored::card_9421::RULES.deck_limit }, effect: authored::card_9421::RULES.checked_effect(), triggers: authored::card_9421::RULES.triggers, activated: authored::card_9421::RULES.activated, enters: authored::card_9421::RULES.enters, entry: authored::card_9421::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_9421::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hagra Mauling", oracle_id: Some("37783ce6-af58-4ef6-8ab4-587079970307"), mana_cost: "{2}{B}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9422::RULES.keywords, deck_limit: authored::card_9422::RULES.deck_limit }, effect: authored::card_9422::RULES.checked_effect(), triggers: authored::card_9422::RULES.triggers, activated: authored::card_9422::RULES.activated, enters: authored::card_9422::RULES.enters, entry: authored::card_9422::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 2 }, rules: &authored::card_9422::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hagra Broodpit", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9423::RULES.keywords, deck_limit: authored::card_9423::RULES.deck_limit }, effect: authored::card_9423::RULES.checked_effect(), triggers: authored::card_9423::RULES.triggers, activated: authored::card_9423::RULES.activated, enters: authored::card_9423::RULES.enters, entry: authored::card_9423::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9423::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Inscription of Ruin", oracle_id: Some("760e8561-4ec6-4594-ba5d-f79cb9f25fd0"), mana_cost: "{2}{B}", type_line: "Sorcery", oracle_keywords: &["Kicker"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9424::RULES.keywords, deck_limit: authored::card_9424::RULES.deck_limit }, effect: authored::card_9424::RULES.checked_effect(), triggers: authored::card_9424::RULES.triggers, activated: authored::card_9424::RULES.activated, enters: authored::card_9424::RULES.enters, entry: authored::card_9424::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_9424::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lithoform Blight", oracle_id: Some("b256c311-e37d-4b3c-889c-85443e3d5e7e"), mana_cost: "{1}{B}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9425::RULES.keywords, deck_limit: authored::card_9425::RULES.deck_limit }, effect: authored::card_9425::RULES.checked_effect(), triggers: authored::card_9425::RULES.triggers, activated: authored::card_9425::RULES.activated, enters: authored::card_9425::RULES.enters, entry: authored::card_9425::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_9425::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Malakir Blood-Priest", oracle_id: Some("3a3cb6fe-24ef-4c09-8ff8-f303fc472a8b"), mana_cost: "{1}{B}", type_line: "Creature — Vampire Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9426::RULES.keywords, deck_limit: authored::card_9426::RULES.deck_limit }, effect: authored::card_9426::RULES.checked_effect(), triggers: authored::card_9426::RULES.triggers, activated: authored::card_9426::RULES.activated, enters: authored::card_9426::RULES.enters, entry: authored::card_9426::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_9426::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Malakir Rebirth", oracle_id: Some("a731e87b-8d99-4b64-8ee3-8e540d652366"), mana_cost: "{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9427::RULES.keywords, deck_limit: authored::card_9427::RULES.deck_limit }, effect: authored::card_9427::RULES.checked_effect(), triggers: authored::card_9427::RULES.triggers, activated: authored::card_9427::RULES.activated, enters: authored::card_9427::RULES.enters, entry: authored::card_9427::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_9427::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Malakir Mire", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9428::RULES.keywords, deck_limit: authored::card_9428::RULES.deck_limit }, effect: authored::card_9428::RULES.checked_effect(), triggers: authored::card_9428::RULES.triggers, activated: authored::card_9428::RULES.activated, enters: authored::card_9428::RULES.enters, entry: authored::card_9428::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9428::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mind Carver", oracle_id: Some("65d6eae4-4318-4dbe-af7a-9f57bb587605"), mana_cost: "{B}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9429::RULES.keywords, deck_limit: authored::card_9429::RULES.deck_limit }, effect: authored::card_9429::RULES.checked_effect(), triggers: authored::card_9429::RULES.triggers, activated: authored::card_9429::RULES.activated, enters: authored::card_9429::RULES.enters, entry: authored::card_9429::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_9429::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mind Drain", oracle_id: Some("0a88d1b1-ac3c-41da-b3f5-b689af0e45d7"), mana_cost: "{2}{B}", type_line: "Sorcery", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9430::RULES.keywords, deck_limit: authored::card_9430::RULES.deck_limit }, effect: authored::card_9430::RULES.checked_effect(), triggers: authored::card_9430::RULES.triggers, activated: authored::card_9430::RULES.activated, enters: authored::card_9430::RULES.enters, entry: authored::card_9430::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_9430::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nighthawk Scavenger", oracle_id: Some("379ed4ec-8f2e-448b-9ed2-a3181e2f877e"), mana_cost: "{1}{B}{B}", type_line: "Creature — Vampire Rogue", oracle_keywords: &["Deathtouch", "Flying", "Lifelink"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9431::RULES.keywords, deck_limit: authored::card_9431::RULES.deck_limit }, effect: authored::card_9431::RULES.checked_effect(), triggers: authored::card_9431::RULES.triggers, activated: authored::card_9431::RULES.activated, enters: authored::card_9431::RULES.enters, entry: authored::card_9431::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 1 }, rules: &authored::card_9431::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nimana Skitter-Sneak", oracle_id: Some("d3168d01-12ea-4a93-9519-82a3544b5bf6"), mana_cost: "{3}{B}", type_line: "Creature — Human Rogue", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9432::RULES.keywords, deck_limit: authored::card_9432::RULES.deck_limit }, effect: authored::card_9432::RULES.checked_effect(), triggers: authored::card_9432::RULES.triggers, activated: authored::card_9432::RULES.activated, enters: authored::card_9432::RULES.enters, entry: authored::card_9432::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_9432::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nimana Skydancer", oracle_id: Some("27a66362-f2f5-4d46-9faf-a73752753304"), mana_cost: "{2}{B}", type_line: "Creature — Human Rogue", oracle_keywords: &["Flying", "Flash", "Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9433::RULES.keywords, deck_limit: authored::card_9433::RULES.deck_limit }, effect: authored::card_9433::RULES.checked_effect(), triggers: authored::card_9433::RULES.triggers, activated: authored::card_9433::RULES.activated, enters: authored::card_9433::RULES.enters, entry: authored::card_9433::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_9433::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Oblivion's Hunger", oracle_id: Some("517be4da-9aa0-4a83-a559-962df0450f2c"), mana_cost: "{1}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9434::RULES.keywords, deck_limit: authored::card_9434::RULES.deck_limit }, effect: authored::card_9434::RULES.checked_effect(), triggers: authored::card_9434::RULES.triggers, activated: authored::card_9434::RULES.activated, enters: authored::card_9434::RULES.enters, entry: authored::card_9434::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_9434::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pelakka Predation", oracle_id: Some("b0fd6889-20b4-439b-aa97-2e90aca1675a"), mana_cost: "{2}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9435::RULES.keywords, deck_limit: authored::card_9435::RULES.deck_limit }, effect: authored::card_9435::RULES.checked_effect(), triggers: authored::card_9435::RULES.triggers, activated: authored::card_9435::RULES.activated, enters: authored::card_9435::RULES.enters, entry: authored::card_9435::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_9435::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pelakka Caverns", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9436::RULES.keywords, deck_limit: authored::card_9436::RULES.deck_limit }, effect: authored::card_9436::RULES.checked_effect(), triggers: authored::card_9436::RULES.triggers, activated: authored::card_9436::RULES.activated, enters: authored::card_9436::RULES.enters, entry: authored::card_9436::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9436::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Scion of the Swarm", oracle_id: Some("ccaeabe1-42fa-4f29-bf80-d9b73498eec6"), mana_cost: "{3}{B}{B}", type_line: "Creature — Vampire Cleric", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9437::RULES.keywords, deck_limit: authored::card_9437::RULES.deck_limit }, effect: authored::card_9437::RULES.checked_effect(), triggers: authored::card_9437::RULES.triggers, activated: authored::card_9437::RULES.activated, enters: authored::card_9437::RULES.enters, entry: authored::card_9437::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 3 }, rules: &authored::card_9437::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Scourge of the Skyclaves", oracle_id: Some("c6dfc91f-bfac-40c2-99e5-0cec981f7f1f"), mana_cost: "{1}{B}", type_line: "Creature — Demon", oracle_keywords: &["Kicker"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9438::RULES.keywords, deck_limit: authored::card_9438::RULES.deck_limit }, effect: authored::card_9438::RULES.checked_effect(), triggers: authored::card_9438::RULES.triggers, activated: authored::card_9438::RULES.activated, enters: authored::card_9438::RULES.enters, entry: authored::card_9438::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_9438::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shadow Stinger", oracle_id: Some("214562b1-fdf0-4d5d-93f0-594b31b80bb3"), mana_cost: "{2}{B}", type_line: "Creature — Vampire Rogue", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9439::RULES.keywords, deck_limit: authored::card_9439::RULES.deck_limit }, effect: authored::card_9439::RULES.checked_effect(), triggers: authored::card_9439::RULES.triggers, activated: authored::card_9439::RULES.activated, enters: authored::card_9439::RULES.enters, entry: authored::card_9439::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_9439::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shadows' Verdict", oracle_id: Some("83e99691-bc25-4b3e-b828-670ef2027592"), mana_cost: "{3}{B}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9440::RULES.keywords, deck_limit: authored::card_9440::RULES.deck_limit }, effect: authored::card_9440::RULES.checked_effect(), triggers: authored::card_9440::RULES.triggers, activated: authored::card_9440::RULES.activated, enters: authored::card_9440::RULES.enters, entry: authored::card_9440::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 3 }, rules: &authored::card_9440::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Skyclave Shade", oracle_id: Some("2345b243-ed0d-4556-8017-d533db1fbc74"), mana_cost: "{1}{B}", type_line: "Creature — Shade", oracle_keywords: &["Kicker", "Landfall"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9441::RULES.keywords, deck_limit: authored::card_9441::RULES.deck_limit }, effect: authored::card_9441::RULES.checked_effect(), triggers: authored::card_9441::RULES.triggers, activated: authored::card_9441::RULES.activated, enters: authored::card_9441::RULES.enters, entry: authored::card_9441::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_9441::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Skyclave Shadowcat", oracle_id: Some("043ded41-2506-4dab-91c4-142d9287e7d7"), mana_cost: "{3}{B}", type_line: "Creature — Cat Horror", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9442::RULES.keywords, deck_limit: authored::card_9442::RULES.deck_limit }, effect: authored::card_9442::RULES.checked_effect(), triggers: authored::card_9442::RULES.triggers, activated: authored::card_9442::RULES.activated, enters: authored::card_9442::RULES.enters, entry: authored::card_9442::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_9442::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Soul Shatter", oracle_id: Some("615927c2-3fb0-4e64-a1a7-55fb56de1423"), mana_cost: "{2}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9443::RULES.keywords, deck_limit: authored::card_9443::RULES.deck_limit }, effect: authored::card_9443::RULES.checked_effect(), triggers: authored::card_9443::RULES.triggers, activated: authored::card_9443::RULES.activated, enters: authored::card_9443::RULES.enters, entry: authored::card_9443::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_9443::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Subtle Strike", oracle_id: Some("08122109-6287-4d78-9242-2da8a25022b0"), mana_cost: "{1}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9444::RULES.keywords, deck_limit: authored::card_9444::RULES.deck_limit }, effect: authored::card_9444::RULES.checked_effect(), triggers: authored::card_9444::RULES.triggers, activated: authored::card_9444::RULES.activated, enters: authored::card_9444::RULES.enters, entry: authored::card_9444::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_9444::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Taborax, Hope's Demise", oracle_id: Some("955abada-aba2-41c2-96ff-58e3679ad7e5"), mana_cost: "{2}{B}", type_line: "Legendary Creature — Demon Cleric", oracle_keywords: &["Flying"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_9445::RULES.keywords, deck_limit: authored::card_9445::RULES.deck_limit }, effect: authored::card_9445::RULES.checked_effect(), triggers: authored::card_9445::RULES.triggers, activated: authored::card_9445::RULES.activated, enters: authored::card_9445::RULES.enters, entry: authored::card_9445::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_9445::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thwart the Grave", oracle_id: Some("b545e26f-2034-409c-80cc-51b72e75e6e4"), mana_cost: "{4}{B}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9446::RULES.keywords, deck_limit: authored::card_9446::RULES.deck_limit }, effect: authored::card_9446::RULES.checked_effect(), triggers: authored::card_9446::RULES.triggers, activated: authored::card_9446::RULES.activated, enters: authored::card_9446::RULES.enters, entry: authored::card_9446::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 4 }, rules: &authored::card_9446::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Zof Consumption", oracle_id: Some("d9f11985-e460-425d-b083-9cb0edf1983a"), mana_cost: "{4}{B}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9447::RULES.keywords, deck_limit: authored::card_9447::RULES.deck_limit }, effect: authored::card_9447::RULES.checked_effect(), triggers: authored::card_9447::RULES.triggers, activated: authored::card_9447::RULES.activated, enters: authored::card_9447::RULES.enters, entry: authored::card_9447::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 4 }, rules: &authored::card_9447::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Zof Bloodbog", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9448::RULES.keywords, deck_limit: authored::card_9448::RULES.deck_limit }, effect: authored::card_9448::RULES.checked_effect(), triggers: authored::card_9448::RULES.triggers, activated: authored::card_9448::RULES.activated, enters: authored::card_9448::RULES.enters, entry: authored::card_9448::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9448::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Akoum Hellhound", oracle_id: Some("05074b68-6b31-4f9f-b3ec-bffe3e7eab47"), mana_cost: "{R}", type_line: "Creature — Elemental Dog", oracle_keywords: &["Landfall"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9449::RULES.keywords, deck_limit: authored::card_9449::RULES.deck_limit }, effect: authored::card_9449::RULES.checked_effect(), triggers: authored::card_9449::RULES.triggers, activated: authored::card_9449::RULES.activated, enters: authored::card_9449::RULES.enters, entry: authored::card_9449::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_9449::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Akoum Warrior", oracle_id: Some("afedce7b-0e18-40ad-a26a-1933fddb560d"), mana_cost: "{5}{R}", type_line: "Creature — Minotaur Warrior", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9450::RULES.keywords, deck_limit: authored::card_9450::RULES.deck_limit }, effect: authored::card_9450::RULES.checked_effect(), triggers: authored::card_9450::RULES.triggers, activated: authored::card_9450::RULES.activated, enters: authored::card_9450::RULES.enters, entry: authored::card_9450::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 5 }, rules: &authored::card_9450::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Akoum Teeth", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9451::RULES.keywords, deck_limit: authored::card_9451::RULES.deck_limit }, effect: authored::card_9451::RULES.checked_effect(), triggers: authored::card_9451::RULES.triggers, activated: authored::card_9451::RULES.activated, enters: authored::card_9451::RULES.enters, entry: authored::card_9451::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9451::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ardent Electromancer", oracle_id: Some("43827acb-70cf-44a3-8560-e9f7330c835e"), mana_cost: "{2}{R}", type_line: "Creature — Human Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9452::RULES.keywords, deck_limit: authored::card_9452::RULES.deck_limit }, effect: authored::card_9452::RULES.checked_effect(), triggers: authored::card_9452::RULES.triggers, activated: authored::card_9452::RULES.activated, enters: authored::card_9452::RULES.enters, entry: authored::card_9452::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_9452::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cinderclasm", oracle_id: Some("d7b49bee-2cb0-48e1-91c1-1e150a0da6ed"), mana_cost: "{1}{R}", type_line: "Instant", oracle_keywords: &["Kicker"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9453::RULES.keywords, deck_limit: authored::card_9453::RULES.deck_limit }, effect: authored::card_9453::RULES.checked_effect(), triggers: authored::card_9453::RULES.triggers, activated: authored::card_9453::RULES.activated, enters: authored::card_9453::RULES.enters, entry: authored::card_9453::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_9453::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cleansing Wildfire", oracle_id: Some("993b92f4-4160-4171-9e67-90dc935030fe"), mana_cost: "{1}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9454::RULES.keywords, deck_limit: authored::card_9454::RULES.deck_limit }, effect: authored::card_9454::RULES.checked_effect(), triggers: authored::card_9454::RULES.triggers, activated: authored::card_9454::RULES.activated, enters: authored::card_9454::RULES.enters, entry: authored::card_9454::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_9454::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Expedition Champion", oracle_id: Some("d432857f-cff6-421e-949b-ce2f65854e1d"), mana_cost: "{2}{R}", type_line: "Creature — Human Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9455::RULES.keywords, deck_limit: authored::card_9455::RULES.deck_limit }, effect: authored::card_9455::RULES.checked_effect(), triggers: authored::card_9455::RULES.triggers, activated: authored::card_9455::RULES.activated, enters: authored::card_9455::RULES.enters, entry: authored::card_9455::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_9455::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fireblade Charger", oracle_id: Some("4d83ad77-dbac-4a03-8034-43d950d0a18c"), mana_cost: "{R}", type_line: "Creature — Goblin Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9456::RULES.keywords, deck_limit: authored::card_9456::RULES.deck_limit }, effect: authored::card_9456::RULES.checked_effect(), triggers: authored::card_9456::RULES.triggers, activated: authored::card_9456::RULES.activated, enters: authored::card_9456::RULES.enters, entry: authored::card_9456::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_9456::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fissure Wizard", oracle_id: Some("e3474632-6d81-43a8-9329-4c7e0c631755"), mana_cost: "{1}{R}", type_line: "Creature — Goblin Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9457::RULES.keywords, deck_limit: authored::card_9457::RULES.deck_limit }, effect: authored::card_9457::RULES.checked_effect(), triggers: authored::card_9457::RULES.triggers, activated: authored::card_9457::RULES.activated, enters: authored::card_9457::RULES.enters, entry: authored::card_9457::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_9457::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Goma Fada Vanguard", oracle_id: Some("74027d31-6efb-471d-9499-cdb1cefc9eae"), mana_cost: "{1}{R}", type_line: "Creature — Human Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9458::RULES.keywords, deck_limit: authored::card_9458::RULES.deck_limit }, effect: authored::card_9458::RULES.checked_effect(), triggers: authored::card_9458::RULES.triggers, activated: authored::card_9458::RULES.activated, enters: authored::card_9458::RULES.enters, entry: authored::card_9458::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_9458::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Grotag Bug-Catcher", oracle_id: Some("1b6bfd22-2964-4274-a566-81964348b003"), mana_cost: "{1}{R}", type_line: "Creature — Goblin Warrior", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9459::RULES.keywords, deck_limit: authored::card_9459::RULES.deck_limit }, effect: authored::card_9459::RULES.checked_effect(), triggers: authored::card_9459::RULES.triggers, activated: authored::card_9459::RULES.activated, enters: authored::card_9459::RULES.enters, entry: authored::card_9459::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_9459::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Grotag Night-Runner", oracle_id: Some("623e261c-d4b9-4dea-930d-e0573a1deaee"), mana_cost: "{2}{R}", type_line: "Creature — Goblin Rogue", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9460::RULES.keywords, deck_limit: authored::card_9460::RULES.deck_limit }, effect: authored::card_9460::RULES.checked_effect(), triggers: authored::card_9460::RULES.triggers, activated: authored::card_9460::RULES.activated, enters: authored::card_9460::RULES.enters, entry: authored::card_9460::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_9460::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Inordinate Rage", oracle_id: Some("50402103-14ea-49b0-8e66-d2b7f7a69a41"), mana_cost: "{1}{R}", type_line: "Instant", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9461::RULES.keywords, deck_limit: authored::card_9461::RULES.deck_limit }, effect: authored::card_9461::RULES.checked_effect(), triggers: authored::card_9461::RULES.triggers, activated: authored::card_9461::RULES.activated, enters: authored::card_9461::RULES.enters, entry: authored::card_9461::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_9461::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kargan Intimidator", oracle_id: Some("045bf1fd-f375-47a0-9983-7e2ebfed7854"), mana_cost: "{1}{R}", type_line: "Creature — Human Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9462::RULES.keywords, deck_limit: authored::card_9462::RULES.deck_limit }, effect: authored::card_9462::RULES.checked_effect(), triggers: authored::card_9462::RULES.triggers, activated: authored::card_9462::RULES.activated, enters: authored::card_9462::RULES.enters, entry: authored::card_9462::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_9462::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kazuul's Fury", oracle_id: Some("f8410804-632b-4f18-9a73-6dccc7e4582d"), mana_cost: "{2}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9463::RULES.keywords, deck_limit: authored::card_9463::RULES.deck_limit }, effect: authored::card_9463::RULES.checked_effect(), triggers: authored::card_9463::RULES.triggers, activated: authored::card_9463::RULES.activated, enters: authored::card_9463::RULES.enters, entry: authored::card_9463::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_9463::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kazuul's Cliffs", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9464::RULES.keywords, deck_limit: authored::card_9464::RULES.deck_limit }, effect: authored::card_9464::RULES.checked_effect(), triggers: authored::card_9464::RULES.triggers, activated: authored::card_9464::RULES.activated, enters: authored::card_9464::RULES.enters, entry: authored::card_9464::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9464::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Leyline Tyrant", oracle_id: Some("f92aaa00-6ece-4033-b3df-b2fc2c4718d9"), mana_cost: "{2}{R}{R}", type_line: "Creature — Dragon", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9465::RULES.keywords, deck_limit: authored::card_9465::RULES.deck_limit }, effect: authored::card_9465::RULES.checked_effect(), triggers: authored::card_9465::RULES.triggers, activated: authored::card_9465::RULES.activated, enters: authored::card_9465::RULES.enters, entry: authored::card_9465::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 2 }, rules: &authored::card_9465::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Magmatic Channeler", oracle_id: Some("382267da-c63c-432e-8a11-f803cf0e3a3a"), mana_cost: "{1}{R}", type_line: "Creature — Human Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9466::RULES.keywords, deck_limit: authored::card_9466::RULES.deck_limit }, effect: authored::card_9466::RULES.checked_effect(), triggers: authored::card_9466::RULES.triggers, activated: authored::card_9466::RULES.activated, enters: authored::card_9466::RULES.enters, entry: authored::card_9466::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_9466::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Molten Blast", oracle_id: Some("5a680186-a84d-400f-9452-76f19bdfafa3"), mana_cost: "{2}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9467::RULES.keywords, deck_limit: authored::card_9467::RULES.deck_limit }, effect: authored::card_9467::RULES.checked_effect(), triggers: authored::card_9467::RULES.triggers, activated: authored::card_9467::RULES.activated, enters: authored::card_9467::RULES.enters, entry: authored::card_9467::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_9467::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Moraug, Fury of Akoum", oracle_id: Some("6288c0cb-cf32-4ae9-abf0-104ec71654fa"), mana_cost: "{4}{R}{R}", type_line: "Legendary Creature — Minotaur Warrior", oracle_keywords: &["Landfall"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_9468::RULES.keywords, deck_limit: authored::card_9468::RULES.deck_limit }, effect: authored::card_9468::RULES.checked_effect(), triggers: authored::card_9468::RULES.triggers, activated: authored::card_9468::RULES.activated, enters: authored::card_9468::RULES.enters, entry: authored::card_9468::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 4 }, rules: &authored::card_9468::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nahiri's Lithoforming", oracle_id: Some("888e711a-1251-4704-8ef1-b4b98ec54b5a"), mana_cost: "{X}{R}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9469::RULES.keywords, deck_limit: authored::card_9469::RULES.deck_limit }, effect: authored::card_9469::RULES.checked_effect(), triggers: authored::card_9469::RULES.triggers, activated: authored::card_9469::RULES.activated, enters: authored::card_9469::RULES.enters, entry: authored::card_9469::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 0 }, rules: &authored::card_9469::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pyroclastic Hellion", oracle_id: Some("b2151d51-39f6-49cc-a5cc-8202dd028336"), mana_cost: "{4}{R}", type_line: "Creature — Hellion", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9470::RULES.keywords, deck_limit: authored::card_9470::RULES.deck_limit }, effect: authored::card_9470::RULES.checked_effect(), triggers: authored::card_9470::RULES.triggers, activated: authored::card_9470::RULES.activated, enters: authored::card_9470::RULES.enters, entry: authored::card_9470::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 4 }, rules: &authored::card_9470::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Relic Robber", oracle_id: Some("85eafa00-51df-4070-9b2d-247457ba3364"), mana_cost: "{2}{R}", type_line: "Creature — Goblin Rogue", oracle_keywords: &["Haste"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9471::RULES.keywords, deck_limit: authored::card_9471::RULES.deck_limit }, effect: authored::card_9471::RULES.checked_effect(), triggers: authored::card_9471::RULES.triggers, activated: authored::card_9471::RULES.activated, enters: authored::card_9471::RULES.enters, entry: authored::card_9471::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_9471::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rockslide Sorcerer", oracle_id: Some("d8b7b78e-91b2-4ad5-aeb8-6ebdca363e71"), mana_cost: "{3}{R}", type_line: "Creature — Human Wizard Sorcerer", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9472::RULES.keywords, deck_limit: authored::card_9472::RULES.deck_limit }, effect: authored::card_9472::RULES.checked_effect(), triggers: authored::card_9472::RULES.triggers, activated: authored::card_9472::RULES.activated, enters: authored::card_9472::RULES.enters, entry: authored::card_9472::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_9472::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Roil Eruption", oracle_id: Some("6798163a-864f-4844-96b1-77585a7e7ab4"), mana_cost: "{1}{R}", type_line: "Sorcery", oracle_keywords: &["Kicker"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9473::RULES.keywords, deck_limit: authored::card_9473::RULES.deck_limit }, effect: authored::card_9473::RULES.checked_effect(), triggers: authored::card_9473::RULES.triggers, activated: authored::card_9473::RULES.activated, enters: authored::card_9473::RULES.enters, entry: authored::card_9473::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_9473::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Roiling Vortex", oracle_id: Some("34f83b7a-45a7-40a8-abcb-31d7aae4cea1"), mana_cost: "{1}{R}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9474::RULES.keywords, deck_limit: authored::card_9474::RULES.deck_limit }, effect: authored::card_9474::RULES.checked_effect(), triggers: authored::card_9474::RULES.triggers, activated: authored::card_9474::RULES.activated, enters: authored::card_9474::RULES.enters, entry: authored::card_9474::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_9474::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Scavenged Blade", oracle_id: Some("2e7b4df3-7c36-469f-8db8-b3081a2c5691"), mana_cost: "{1}{R}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9475::RULES.keywords, deck_limit: authored::card_9475::RULES.deck_limit }, effect: authored::card_9475::RULES.checked_effect(), triggers: authored::card_9475::RULES.triggers, activated: authored::card_9475::RULES.activated, enters: authored::card_9475::RULES.enters, entry: authored::card_9475::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_9475::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Scorch Rider", oracle_id: Some("8165acd4-ac62-47f1-97dd-01860aee29ee"), mana_cost: "{3}{R}", type_line: "Creature — Human Warrior", oracle_keywords: &["Kicker"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9476::RULES.keywords, deck_limit: authored::card_9476::RULES.deck_limit }, effect: authored::card_9476::RULES.checked_effect(), triggers: authored::card_9476::RULES.triggers, activated: authored::card_9476::RULES.activated, enters: authored::card_9476::RULES.enters, entry: authored::card_9476::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_9476::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shatterskull Charger", oracle_id: Some("571f9d80-9c37-474e-9524-400e7a238e2c"), mana_cost: "{1}{R}{R}", type_line: "Creature — Giant Warrior", oracle_keywords: &["Haste", "Trample", "Kicker"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9477::RULES.keywords, deck_limit: authored::card_9477::RULES.deck_limit }, effect: authored::card_9477::RULES.checked_effect(), triggers: authored::card_9477::RULES.triggers, activated: authored::card_9477::RULES.activated, enters: authored::card_9477::RULES.enters, entry: authored::card_9477::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 1 }, rules: &authored::card_9477::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shatterskull Minotaur", oracle_id: Some("2019004c-ebcf-4665-8736-f01ce7d8fcd2"), mana_cost: "{4}{R}{R}", type_line: "Creature — Minotaur Warrior", oracle_keywords: &["Haste"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9478::RULES.keywords, deck_limit: authored::card_9478::RULES.deck_limit }, effect: authored::card_9478::RULES.checked_effect(), triggers: authored::card_9478::RULES.triggers, activated: authored::card_9478::RULES.activated, enters: authored::card_9478::RULES.enters, entry: authored::card_9478::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 4 }, rules: &authored::card_9478::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shatterskull Smashing", oracle_id: Some("78301998-fd9b-4cd5-afad-dbcb43cac2a7"), mana_cost: "{X}{R}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9479::RULES.keywords, deck_limit: authored::card_9479::RULES.deck_limit }, effect: authored::card_9479::RULES.checked_effect(), triggers: authored::card_9479::RULES.triggers, activated: authored::card_9479::RULES.activated, enters: authored::card_9479::RULES.enters, entry: authored::card_9479::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 0 }, rules: &authored::card_9479::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shatterskull, the Hammer Pass", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9480::RULES.keywords, deck_limit: authored::card_9480::RULES.deck_limit }, effect: authored::card_9480::RULES.checked_effect(), triggers: authored::card_9480::RULES.triggers, activated: authored::card_9480::RULES.activated, enters: authored::card_9480::RULES.enters, entry: authored::card_9480::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9480::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sizzling Barrage", oracle_id: Some("26a55f91-91a1-4a1e-86fe-6551fd64ea87"), mana_cost: "{1}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9481::RULES.keywords, deck_limit: authored::card_9481::RULES.deck_limit }, effect: authored::card_9481::RULES.checked_effect(), triggers: authored::card_9481::RULES.triggers, activated: authored::card_9481::RULES.activated, enters: authored::card_9481::RULES.enters, entry: authored::card_9481::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_9481::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Skyclave Geopede", oracle_id: Some("e00d601f-ac73-47a6-8920-779d71b482c9"), mana_cost: "{2}{R}", type_line: "Creature — Insect", oracle_keywords: &["Trample", "Landfall"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9482::RULES.keywords, deck_limit: authored::card_9482::RULES.deck_limit }, effect: authored::card_9482::RULES.checked_effect(), triggers: authored::card_9482::RULES.triggers, activated: authored::card_9482::RULES.activated, enters: authored::card_9482::RULES.enters, entry: authored::card_9482::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_9482::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sneaking Guide", oracle_id: Some("3eabd27c-bd65-479a-9743-e90e4273c016"), mana_cost: "{R}", type_line: "Creature — Goblin Rogue", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9483::RULES.keywords, deck_limit: authored::card_9483::RULES.deck_limit }, effect: authored::card_9483::RULES.checked_effect(), triggers: authored::card_9483::RULES.triggers, activated: authored::card_9483::RULES.activated, enters: authored::card_9483::RULES.enters, entry: authored::card_9483::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_9483::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Song-Mad Treachery", oracle_id: Some("81b61770-2ed5-4a50-84d0-97790002fc5a"), mana_cost: "{3}{R}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9484::RULES.keywords, deck_limit: authored::card_9484::RULES.deck_limit }, effect: authored::card_9484::RULES.checked_effect(), triggers: authored::card_9484::RULES.triggers, activated: authored::card_9484::RULES.activated, enters: authored::card_9484::RULES.enters, entry: authored::card_9484::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_9484::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Song-Mad Ruins", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9485::RULES.keywords, deck_limit: authored::card_9485::RULES.deck_limit }, effect: authored::card_9485::RULES.checked_effect(), triggers: authored::card_9485::RULES.triggers, activated: authored::card_9485::RULES.activated, enters: authored::card_9485::RULES.enters, entry: authored::card_9485::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9485::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spikefield Hazard", oracle_id: Some("81036c9f-fe0a-45a7-bcd5-0d344f31055a"), mana_cost: "{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9486::RULES.keywords, deck_limit: authored::card_9486::RULES.deck_limit }, effect: authored::card_9486::RULES.checked_effect(), triggers: authored::card_9486::RULES.triggers, activated: authored::card_9486::RULES.activated, enters: authored::card_9486::RULES.enters, entry: authored::card_9486::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_9486::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spikefield Cave", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9487::RULES.keywords, deck_limit: authored::card_9487::RULES.deck_limit }, effect: authored::card_9487::RULES.checked_effect(), triggers: authored::card_9487::RULES.triggers, activated: authored::card_9487::RULES.activated, enters: authored::card_9487::RULES.enters, entry: authored::card_9487::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9487::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Synchronized Spellcraft", oracle_id: Some("bfdb13b9-7050-43a3-ac5f-d427942b1616"), mana_cost: "{4}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9488::RULES.keywords, deck_limit: authored::card_9488::RULES.deck_limit }, effect: authored::card_9488::RULES.checked_effect(), triggers: authored::card_9488::RULES.triggers, activated: authored::card_9488::RULES.activated, enters: authored::card_9488::RULES.enters, entry: authored::card_9488::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 4 }, rules: &authored::card_9488::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Teeterpeak Ambusher", oracle_id: Some("fe769071-3f99-411b-878a-57a2200649a0"), mana_cost: "{1}{R}", type_line: "Creature — Goblin Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9489::RULES.keywords, deck_limit: authored::card_9489::RULES.deck_limit }, effect: authored::card_9489::RULES.checked_effect(), triggers: authored::card_9489::RULES.triggers, activated: authored::card_9489::RULES.activated, enters: authored::card_9489::RULES.enters, entry: authored::card_9489::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_9489::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thundering Rebuke", oracle_id: Some("bb4d9770-f230-4413-a7a4-bb1f1303661a"), mana_cost: "{1}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9490::RULES.keywords, deck_limit: authored::card_9490::RULES.deck_limit }, effect: authored::card_9490::RULES.checked_effect(), triggers: authored::card_9490::RULES.triggers, activated: authored::card_9490::RULES.activated, enters: authored::card_9490::RULES.enters, entry: authored::card_9490::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_9490::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thundering Sparkmage", oracle_id: Some("a786e495-ae3a-4e15-ab32-661d524e2b2d"), mana_cost: "{3}{R}", type_line: "Creature — Human Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9491::RULES.keywords, deck_limit: authored::card_9491::RULES.deck_limit }, effect: authored::card_9491::RULES.checked_effect(), triggers: authored::card_9491::RULES.triggers, activated: authored::card_9491::RULES.activated, enters: authored::card_9491::RULES.enters, entry: authored::card_9491::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_9491::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tormenting Voice", oracle_id: Some("f307b5b4-e949-4f69-8dc7-856e33a45a16"), mana_cost: "{1}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9492::RULES.keywords, deck_limit: authored::card_9492::RULES.deck_limit }, effect: authored::card_9492::RULES.checked_effect(), triggers: authored::card_9492::RULES.triggers, activated: authored::card_9492::RULES.activated, enters: authored::card_9492::RULES.enters, entry: authored::card_9492::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_9492::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tuktuk Rubblefort", oracle_id: Some("48dab180-4ffd-4b39-9f5a-6bdc017a1eae"), mana_cost: "{2}{R}", type_line: "Creature — Wall", oracle_keywords: &["Reach", "Defender"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9493::RULES.keywords, deck_limit: authored::card_9493::RULES.deck_limit }, effect: authored::card_9493::RULES.checked_effect(), triggers: authored::card_9493::RULES.triggers, activated: authored::card_9493::RULES.activated, enters: authored::card_9493::RULES.enters, entry: authored::card_9493::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_9493::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Valakut Awakening", oracle_id: Some("ff0ab867-b710-4b1a-baed-95fc3cf68f79"), mana_cost: "{2}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9494::RULES.keywords, deck_limit: authored::card_9494::RULES.deck_limit }, effect: authored::card_9494::RULES.checked_effect(), triggers: authored::card_9494::RULES.triggers, activated: authored::card_9494::RULES.activated, enters: authored::card_9494::RULES.enters, entry: authored::card_9494::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_9494::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Valakut Stoneforge", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9495::RULES.keywords, deck_limit: authored::card_9495::RULES.deck_limit }, effect: authored::card_9495::RULES.checked_effect(), triggers: authored::card_9495::RULES.triggers, activated: authored::card_9495::RULES.activated, enters: authored::card_9495::RULES.enters, entry: authored::card_9495::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9495::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Valakut Exploration", oracle_id: Some("d6861319-ae16-4e6c-af87-a264f667d694"), mana_cost: "{2}{R}", type_line: "Enchantment", oracle_keywords: &["Landfall"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9496::RULES.keywords, deck_limit: authored::card_9496::RULES.deck_limit }, effect: authored::card_9496::RULES.checked_effect(), triggers: authored::card_9496::RULES.triggers, activated: authored::card_9496::RULES.activated, enters: authored::card_9496::RULES.enters, entry: authored::card_9496::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_9496::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wayward Guide-Beast", oracle_id: Some("c752e001-56cc-46dc-acb3-3fca6c0bdd2e"), mana_cost: "{R}", type_line: "Creature — Beast", oracle_keywords: &["Haste", "Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9497::RULES.keywords, deck_limit: authored::card_9497::RULES.deck_limit }, effect: authored::card_9497::RULES.checked_effect(), triggers: authored::card_9497::RULES.triggers, activated: authored::card_9497::RULES.activated, enters: authored::card_9497::RULES.enters, entry: authored::card_9497::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_9497::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Adventure Awaits", oracle_id: Some("70235727-e330-46fa-b057-ddbb55cd1ac3"), mana_cost: "{1}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9498::RULES.keywords, deck_limit: authored::card_9498::RULES.deck_limit }, effect: authored::card_9498::RULES.checked_effect(), triggers: authored::card_9498::RULES.triggers, activated: authored::card_9498::RULES.activated, enters: authored::card_9498::RULES.enters, entry: authored::card_9498::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_9498::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ancient Greenwarden", oracle_id: Some("3bcf090c-e890-4a9f-a8aa-6079e4ec9947"), mana_cost: "{4}{G}{G}", type_line: "Creature — Elemental", oracle_keywords: &["Reach"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9499::RULES.keywords, deck_limit: authored::card_9499::RULES.deck_limit }, effect: authored::card_9499::RULES.checked_effect(), triggers: authored::card_9499::RULES.triggers, activated: authored::card_9499::RULES.activated, enters: authored::card_9499::RULES.enters, entry: authored::card_9499::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 4 }, rules: &authored::card_9499::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ashaya, Soul of the Wild", oracle_id: Some("162572f2-1757-42e9-bd97-e6bd9a762c0e"), mana_cost: "{3}{G}{G}", type_line: "Legendary Creature — Elemental", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_9500::RULES.keywords, deck_limit: authored::card_9500::RULES.deck_limit }, effect: authored::card_9500::RULES.checked_effect(), triggers: authored::card_9500::RULES.triggers, activated: authored::card_9500::RULES.activated, enters: authored::card_9500::RULES.enters, entry: authored::card_9500::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 3 }, rules: &authored::card_9500::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bala Ged Recovery", oracle_id: Some("d2075f58-b0e9-4e85-b7e6-0523a27a1d5b"), mana_cost: "{2}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9501::RULES.keywords, deck_limit: authored::card_9501::RULES.deck_limit }, effect: authored::card_9501::RULES.checked_effect(), triggers: authored::card_9501::RULES.triggers, activated: authored::card_9501::RULES.activated, enters: authored::card_9501::RULES.enters, entry: authored::card_9501::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_9501::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bala Ged Sanctuary", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9502::RULES.keywords, deck_limit: authored::card_9502::RULES.deck_limit }, effect: authored::card_9502::RULES.checked_effect(), triggers: authored::card_9502::RULES.triggers, activated: authored::card_9502::RULES.activated, enters: authored::card_9502::RULES.enters, entry: authored::card_9502::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9502::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Canopy Baloth", oracle_id: Some("4493828f-144f-49cf-9fd2-61de86e632ec"), mana_cost: "{3}{G}", type_line: "Creature — Beast", oracle_keywords: &["Landfall"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9503::RULES.keywords, deck_limit: authored::card_9503::RULES.deck_limit }, effect: authored::card_9503::RULES.checked_effect(), triggers: authored::card_9503::RULES.triggers, activated: authored::card_9503::RULES.activated, enters: authored::card_9503::RULES.enters, entry: authored::card_9503::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_9503::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cragplate Baloth", oracle_id: Some("3f599e15-cbc5-4170-b6b4-efd16aa222ac"), mana_cost: "{5}{G}{G}", type_line: "Creature — Beast", oracle_keywords: &["Hexproof", "Haste", "Kicker"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9504::RULES.keywords, deck_limit: authored::card_9504::RULES.deck_limit }, effect: authored::card_9504::RULES.checked_effect(), triggers: authored::card_9504::RULES.triggers, activated: authored::card_9504::RULES.activated, enters: authored::card_9504::RULES.enters, entry: authored::card_9504::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 5 }, rules: &authored::card_9504::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dauntless Survivor", oracle_id: Some("8371dee1-5f4a-410a-8b7c-e4110cdbe9bd"), mana_cost: "{1}{G}", type_line: "Creature — Human Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9505::RULES.keywords, deck_limit: authored::card_9505::RULES.deck_limit }, effect: authored::card_9505::RULES.checked_effect(), triggers: authored::card_9505::RULES.triggers, activated: authored::card_9505::RULES.activated, enters: authored::card_9505::RULES.enters, entry: authored::card_9505::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_9505::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Inscription of Abundance", oracle_id: Some("a5e28749-18ea-4a2b-b7d9-905cf2913d4e"), mana_cost: "{1}{G}", type_line: "Instant", oracle_keywords: &["Fight", "Kicker"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9506::RULES.keywords, deck_limit: authored::card_9506::RULES.deck_limit }, effect: authored::card_9506::RULES.checked_effect(), triggers: authored::card_9506::RULES.triggers, activated: authored::card_9506::RULES.activated, enters: authored::card_9506::RULES.enters, entry: authored::card_9506::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_9506::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Iridescent Hornbeetle", oracle_id: Some("3270265f-fa9f-4ef0-a1a3-a68fc2349bf1"), mana_cost: "{4}{G}", type_line: "Creature — Insect", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9507::RULES.keywords, deck_limit: authored::card_9507::RULES.deck_limit }, effect: authored::card_9507::RULES.checked_effect(), triggers: authored::card_9507::RULES.triggers, activated: authored::card_9507::RULES.activated, enters: authored::card_9507::RULES.enters, entry: authored::card_9507::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_9507::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Joraga Visionary", oracle_id: Some("7854f475-5470-4f2b-99df-af9026895595"), mana_cost: "{3}{G}", type_line: "Creature — Elf Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9508::RULES.keywords, deck_limit: authored::card_9508::RULES.deck_limit }, effect: authored::card_9508::RULES.checked_effect(), triggers: authored::card_9508::RULES.triggers, activated: authored::card_9508::RULES.activated, enters: authored::card_9508::RULES.enters, entry: authored::card_9508::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_9508::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kazandu Mammoth", oracle_id: Some("2ac1c95c-2a9d-40bc-9cad-9cadfa3f19f7"), mana_cost: "{1}{G}{G}", type_line: "Creature — Elephant", oracle_keywords: &["Landfall"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9509::RULES.keywords, deck_limit: authored::card_9509::RULES.deck_limit }, effect: authored::card_9509::RULES.checked_effect(), triggers: authored::card_9509::RULES.triggers, activated: authored::card_9509::RULES.activated, enters: authored::card_9509::RULES.enters, entry: authored::card_9509::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 1 }, rules: &authored::card_9509::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kazandu Valley", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9510::RULES.keywords, deck_limit: authored::card_9510::RULES.deck_limit }, effect: authored::card_9510::RULES.checked_effect(), triggers: authored::card_9510::RULES.triggers, activated: authored::card_9510::RULES.activated, enters: authored::card_9510::RULES.enters, entry: authored::card_9510::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9510::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kazandu Nectarpot", oracle_id: Some("263b526c-8b81-44ee-a7c4-5c24bf9b42a4"), mana_cost: "{1}{G}", type_line: "Creature — Insect", oracle_keywords: &["Landfall"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9511::RULES.keywords, deck_limit: authored::card_9511::RULES.deck_limit }, effect: authored::card_9511::RULES.checked_effect(), triggers: authored::card_9511::RULES.triggers, activated: authored::card_9511::RULES.activated, enters: authored::card_9511::RULES.enters, entry: authored::card_9511::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_9511::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kazandu Stomper", oracle_id: Some("121f6c96-2911-4ee3-b14e-d3b143eb14c3"), mana_cost: "{5}{G}", type_line: "Creature — Beast", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9512::RULES.keywords, deck_limit: authored::card_9512::RULES.deck_limit }, effect: authored::card_9512::RULES.checked_effect(), triggers: authored::card_9512::RULES.triggers, activated: authored::card_9512::RULES.activated, enters: authored::card_9512::RULES.enters, entry: authored::card_9512::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 5 }, rules: &authored::card_9512::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Khalni Ambush", oracle_id: Some("37a55560-6e32-4f54-b9a8-fd157aea6eb5"), mana_cost: "{2}{G}", type_line: "Instant", oracle_keywords: &["Fight"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9513::RULES.keywords, deck_limit: authored::card_9513::RULES.deck_limit }, effect: authored::card_9513::RULES.checked_effect(), triggers: authored::card_9513::RULES.triggers, activated: authored::card_9513::RULES.activated, enters: authored::card_9513::RULES.enters, entry: authored::card_9513::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_9513::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Khalni Territory", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9514::RULES.keywords, deck_limit: authored::card_9514::RULES.deck_limit }, effect: authored::card_9514::RULES.checked_effect(), triggers: authored::card_9514::RULES.triggers, activated: authored::card_9514::RULES.activated, enters: authored::card_9514::RULES.enters, entry: authored::card_9514::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9514::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lotus Cobra", oracle_id: Some("8ad91f64-ccab-4edc-bd54-b2ee9267d614"), mana_cost: "{1}{G}", type_line: "Creature — Snake", oracle_keywords: &["Landfall"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9515::RULES.keywords, deck_limit: authored::card_9515::RULES.deck_limit }, effect: authored::card_9515::RULES.checked_effect(), triggers: authored::card_9515::RULES.triggers, activated: authored::card_9515::RULES.activated, enters: authored::card_9515::RULES.enters, entry: authored::card_9515::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_9515::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Might of Murasa", oracle_id: Some("902eb71f-62b3-40cb-816b-f6b7e92e91e7"), mana_cost: "{1}{G}", type_line: "Instant", oracle_keywords: &["Kicker"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9516::RULES.keywords, deck_limit: authored::card_9516::RULES.deck_limit }, effect: authored::card_9516::RULES.checked_effect(), triggers: authored::card_9516::RULES.triggers, activated: authored::card_9516::RULES.activated, enters: authored::card_9516::RULES.enters, entry: authored::card_9516::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_9516::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Murasa Brute", oracle_id: Some("5f84a140-577f-4a1e-a900-793664332fd6"), mana_cost: "{2}{G}", type_line: "Creature — Troll Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9517::RULES.keywords, deck_limit: authored::card_9517::RULES.deck_limit }, effect: authored::card_9517::RULES.checked_effect(), triggers: authored::card_9517::RULES.triggers, activated: authored::card_9517::RULES.activated, enters: authored::card_9517::RULES.enters, entry: authored::card_9517::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_9517::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Murasa Sproutling", oracle_id: Some("dfa8c557-f2f5-4763-85c7-e2ec14d9e6b6"), mana_cost: "{2}{G}", type_line: "Creature — Plant Elemental", oracle_keywords: &["Kicker"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9518::RULES.keywords, deck_limit: authored::card_9518::RULES.deck_limit }, effect: authored::card_9518::RULES.checked_effect(), triggers: authored::card_9518::RULES.triggers, activated: authored::card_9518::RULES.activated, enters: authored::card_9518::RULES.enters, entry: authored::card_9518::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_9518::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nissa's Zendikon", oracle_id: Some("1b8c4cbe-b2fc-4d52-9382-1e03c40003be"), mana_cost: "{3}{G}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9519::RULES.keywords, deck_limit: authored::card_9519::RULES.deck_limit }, effect: authored::card_9519::RULES.checked_effect(), triggers: authored::card_9519::RULES.triggers, activated: authored::card_9519::RULES.activated, enters: authored::card_9519::RULES.enters, entry: authored::card_9519::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_9519::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Oran-Rief Ooze", oracle_id: Some("94a7dcef-d1c1-4ffa-869e-b911e84ed66c"), mana_cost: "{2}{G}", type_line: "Creature — Ooze", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9520::RULES.keywords, deck_limit: authored::card_9520::RULES.deck_limit }, effect: authored::card_9520::RULES.checked_effect(), triggers: authored::card_9520::RULES.triggers, activated: authored::card_9520::RULES.activated, enters: authored::card_9520::RULES.enters, entry: authored::card_9520::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_9520::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Reclaim the Wastes", oracle_id: Some("ce6f3c67-8806-416d-9156-6f5bb63d5f4c"), mana_cost: "{G}", type_line: "Sorcery", oracle_keywords: &["Kicker"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9521::RULES.keywords, deck_limit: authored::card_9521::RULES.deck_limit }, effect: authored::card_9521::RULES.checked_effect(), triggers: authored::card_9521::RULES.triggers, activated: authored::card_9521::RULES.activated, enters: authored::card_9521::RULES.enters, entry: authored::card_9521::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_9521::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Roiling Regrowth", oracle_id: Some("65d63518-3261-40b5-87b8-19c152b29ee3"), mana_cost: "{2}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9522::RULES.keywords, deck_limit: authored::card_9522::RULES.deck_limit }, effect: authored::card_9522::RULES.checked_effect(), triggers: authored::card_9522::RULES.triggers, activated: authored::card_9522::RULES.activated, enters: authored::card_9522::RULES.enters, entry: authored::card_9522::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_9522::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Scale the Heights", oracle_id: Some("13d5b664-db13-406e-9956-3d9fe4177d33"), mana_cost: "{2}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9523::RULES.keywords, deck_limit: authored::card_9523::RULES.deck_limit }, effect: authored::card_9523::RULES.checked_effect(), triggers: authored::card_9523::RULES.triggers, activated: authored::card_9523::RULES.activated, enters: authored::card_9523::RULES.enters, entry: authored::card_9523::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_9523::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Scute Swarm", oracle_id: Some("aa854d50-444c-49d9-bfb1-5476b33c1c0b"), mana_cost: "{2}{G}", type_line: "Creature — Insect", oracle_keywords: &["Landfall"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9524::RULES.keywords, deck_limit: authored::card_9524::RULES.deck_limit }, effect: authored::card_9524::RULES.checked_effect(), triggers: authored::card_9524::RULES.triggers, activated: authored::card_9524::RULES.activated, enters: authored::card_9524::RULES.enters, entry: authored::card_9524::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_9524::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Skyclave Pick-Axe", oracle_id: Some("6d2cf8b4-1468-4e00-94ca-65ef0c564b09"), mana_cost: "{G}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip", "Landfall"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9525::RULES.keywords, deck_limit: authored::card_9525::RULES.deck_limit }, effect: authored::card_9525::RULES.checked_effect(), triggers: authored::card_9525::RULES.triggers, activated: authored::card_9525::RULES.activated, enters: authored::card_9525::RULES.enters, entry: authored::card_9525::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_9525::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Springmantle Cleric", oracle_id: Some("83865eee-709a-4a34-94f1-9b818f31323f"), mana_cost: "{4}{G}", type_line: "Creature — Elf Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9526::RULES.keywords, deck_limit: authored::card_9526::RULES.deck_limit }, effect: authored::card_9526::RULES.checked_effect(), triggers: authored::card_9526::RULES.triggers, activated: authored::card_9526::RULES.activated, enters: authored::card_9526::RULES.enters, entry: authored::card_9526::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_9526::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Strength of Solidarity", oracle_id: Some("f903b76f-d405-427a-b115-5066eb311e10"), mana_cost: "{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9527::RULES.keywords, deck_limit: authored::card_9527::RULES.deck_limit }, effect: authored::card_9527::RULES.checked_effect(), triggers: authored::card_9527::RULES.triggers, activated: authored::card_9527::RULES.activated, enters: authored::card_9527::RULES.enters, entry: authored::card_9527::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_9527::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Swarm Shambler", oracle_id: Some("f46c72b8-e2e8-42e6-a2e7-ffa5810a9bf3"), mana_cost: "{G}", type_line: "Creature — Fungus Beast", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9528::RULES.keywords, deck_limit: authored::card_9528::RULES.deck_limit }, effect: authored::card_9528::RULES.checked_effect(), triggers: authored::card_9528::RULES.triggers, activated: authored::card_9528::RULES.activated, enters: authored::card_9528::RULES.enters, entry: authored::card_9528::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_9528::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tajuru Blightblade", oracle_id: Some("debbbdd8-c8e2-4384-bcac-dbdfb18b54fa"), mana_cost: "{G}", type_line: "Creature — Elf Rogue", oracle_keywords: &["Deathtouch"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9529::RULES.keywords, deck_limit: authored::card_9529::RULES.deck_limit }, effect: authored::card_9529::RULES.checked_effect(), triggers: authored::card_9529::RULES.triggers, activated: authored::card_9529::RULES.activated, enters: authored::card_9529::RULES.enters, entry: authored::card_9529::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_9529::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tajuru Paragon", oracle_id: Some("b03a9d03-4853-4856-8cfa-ad4085e0e3e3"), mana_cost: "{1}{G}", type_line: "Creature — Elf", oracle_keywords: &["Kicker"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9530::RULES.keywords, deck_limit: authored::card_9530::RULES.deck_limit }, effect: authored::card_9530::RULES.checked_effect(), triggers: authored::card_9530::RULES.triggers, activated: authored::card_9530::RULES.activated, enters: authored::card_9530::RULES.enters, entry: authored::card_9530::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_9530::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tajuru Snarecaster", oracle_id: Some("2061fe08-0c7c-4d79-a144-996c3012952c"), mana_cost: "{2}{G}", type_line: "Creature — Elf Rogue", oracle_keywords: &["Reach"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9531::RULES.keywords, deck_limit: authored::card_9531::RULES.deck_limit }, effect: authored::card_9531::RULES.checked_effect(), triggers: authored::card_9531::RULES.triggers, activated: authored::card_9531::RULES.activated, enters: authored::card_9531::RULES.enters, entry: authored::card_9531::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_9531::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tangled Florahedron", oracle_id: Some("53542c79-a62a-4d6a-97db-5296e9c68302"), mana_cost: "{1}{G}", type_line: "Creature — Elemental", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9532::RULES.keywords, deck_limit: authored::card_9532::RULES.deck_limit }, effect: authored::card_9532::RULES.checked_effect(), triggers: authored::card_9532::RULES.triggers, activated: authored::card_9532::RULES.activated, enters: authored::card_9532::RULES.enters, entry: authored::card_9532::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_9532::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tangled Vale", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9533::RULES.keywords, deck_limit: authored::card_9533::RULES.deck_limit }, effect: authored::card_9533::RULES.checked_effect(), triggers: authored::card_9533::RULES.triggers, activated: authored::card_9533::RULES.activated, enters: authored::card_9533::RULES.enters, entry: authored::card_9533::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9533::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Taunting Arbormage", oracle_id: Some("58254569-0ba6-4ac1-9403-dc21a1b5c2e8"), mana_cost: "{2}{G}", type_line: "Creature — Elf Wizard", oracle_keywords: &["Kicker"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9534::RULES.keywords, deck_limit: authored::card_9534::RULES.deck_limit }, effect: authored::card_9534::RULES.checked_effect(), triggers: authored::card_9534::RULES.triggers, activated: authored::card_9534::RULES.activated, enters: authored::card_9534::RULES.enters, entry: authored::card_9534::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_9534::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Territorial Scythecat", oracle_id: Some("75d38954-6148-4d95-bf4b-cb82efcbe8df"), mana_cost: "{2}{G}", type_line: "Creature — Cat", oracle_keywords: &["Trample", "Landfall"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9535::RULES.keywords, deck_limit: authored::card_9535::RULES.deck_limit }, effect: authored::card_9535::RULES.checked_effect(), triggers: authored::card_9535::RULES.triggers, activated: authored::card_9535::RULES.activated, enters: authored::card_9535::RULES.enters, entry: authored::card_9535::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_9535::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Turntimber Ascetic", oracle_id: Some("90b16d52-4cf4-4788-a0d7-264d1bcd17f0"), mana_cost: "{4}{G}", type_line: "Creature — Giant Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9536::RULES.keywords, deck_limit: authored::card_9536::RULES.deck_limit }, effect: authored::card_9536::RULES.checked_effect(), triggers: authored::card_9536::RULES.triggers, activated: authored::card_9536::RULES.activated, enters: authored::card_9536::RULES.enters, entry: authored::card_9536::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_9536::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Turntimber Symbiosis", oracle_id: Some("403b59f3-7ade-4bc2-a3e6-de0c3c700f18"), mana_cost: "{4}{G}{G}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9537::RULES.keywords, deck_limit: authored::card_9537::RULES.deck_limit }, effect: authored::card_9537::RULES.checked_effect(), triggers: authored::card_9537::RULES.triggers, activated: authored::card_9537::RULES.activated, enters: authored::card_9537::RULES.enters, entry: authored::card_9537::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 3, 0], generic: 4 }, rules: &authored::card_9537::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Turntimber, Serpentine Wood", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9538::RULES.keywords, deck_limit: authored::card_9538::RULES.deck_limit }, effect: authored::card_9538::RULES.checked_effect(), triggers: authored::card_9538::RULES.triggers, activated: authored::card_9538::RULES.activated, enters: authored::card_9538::RULES.enters, entry: authored::card_9538::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9538::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vastwood Fortification", oracle_id: Some("ce148a0c-6c63-49d5-a156-99efae4e367a"), mana_cost: "{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9539::RULES.keywords, deck_limit: authored::card_9539::RULES.deck_limit }, effect: authored::card_9539::RULES.checked_effect(), triggers: authored::card_9539::RULES.triggers, activated: authored::card_9539::RULES.activated, enters: authored::card_9539::RULES.enters, entry: authored::card_9539::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_9539::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vastwood Thicket", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9540::RULES.keywords, deck_limit: authored::card_9540::RULES.deck_limit }, effect: authored::card_9540::RULES.checked_effect(), triggers: authored::card_9540::RULES.triggers, activated: authored::card_9540::RULES.activated, enters: authored::card_9540::RULES.enters, entry: authored::card_9540::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9540::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vastwood Surge", oracle_id: Some("8ba2a7ad-a09b-4f52-9c76-c70510dc4feb"), mana_cost: "{3}{G}", type_line: "Sorcery", oracle_keywords: &["Kicker"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9541::RULES.keywords, deck_limit: authored::card_9541::RULES.deck_limit }, effect: authored::card_9541::RULES.checked_effect(), triggers: authored::card_9541::RULES.triggers, activated: authored::card_9541::RULES.activated, enters: authored::card_9541::RULES.enters, entry: authored::card_9541::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_9541::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Veteran Adventurer", oracle_id: Some("ea3401a9-76db-4f38-b973-2b7754087b97"), mana_cost: "{5}{G}", type_line: "Creature — Human", oracle_keywords: &["Vigilance"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9542::RULES.keywords, deck_limit: authored::card_9542::RULES.deck_limit }, effect: authored::card_9542::RULES.checked_effect(), triggers: authored::card_9542::RULES.triggers, activated: authored::card_9542::RULES.activated, enters: authored::card_9542::RULES.enters, entry: authored::card_9542::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 5 }, rules: &authored::card_9542::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vine Gecko", oracle_id: Some("a9596b05-e0bb-4e70-82fe-5db60f87bf3d"), mana_cost: "{1}{G}", type_line: "Creature — Elemental Lizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9543::RULES.keywords, deck_limit: authored::card_9543::RULES.deck_limit }, effect: authored::card_9543::RULES.checked_effect(), triggers: authored::card_9543::RULES.triggers, activated: authored::card_9543::RULES.activated, enters: authored::card_9543::RULES.enters, entry: authored::card_9543::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_9543::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Akiri, Fearless Voyager", oracle_id: Some("c03ae426-2536-4c20-a73a-a24e816f76b0"), mana_cost: "{1}{R}{W}", type_line: "Legendary Creature — Kor Warrior", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_9544::RULES.keywords, deck_limit: authored::card_9544::RULES.deck_limit }, effect: authored::card_9544::RULES.checked_effect(), triggers: authored::card_9544::RULES.triggers, activated: authored::card_9544::RULES.activated, enters: authored::card_9544::RULES.enters, entry: authored::card_9544::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_9544::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Brushfire Elemental", oracle_id: Some("b33a7ec6-b22b-41cf-9312-65add1529b51"), mana_cost: "{R}{G}", type_line: "Creature — Elemental", oracle_keywords: &["Haste", "Landfall"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9545::RULES.keywords, deck_limit: authored::card_9545::RULES.deck_limit }, effect: authored::card_9545::RULES.checked_effect(), triggers: authored::card_9545::RULES.triggers, activated: authored::card_9545::RULES.activated, enters: authored::card_9545::RULES.enters, entry: authored::card_9545::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 0 }, rules: &authored::card_9545::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cleric of Life's Bond", oracle_id: Some("d7721c5e-b3c5-45c8-b757-935603dfe44b"), mana_cost: "{W}{B}", type_line: "Creature — Vampire Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9546::RULES.keywords, deck_limit: authored::card_9546::RULES.deck_limit }, effect: authored::card_9546::RULES.checked_effect(), triggers: authored::card_9546::RULES.triggers, activated: authored::card_9546::RULES.activated, enters: authored::card_9546::RULES.enters, entry: authored::card_9546::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_9546::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Grakmaw, Skyclave Ravager", oracle_id: Some("9c93acf3-d3da-4b4b-947f-ec8fc99d0d34"), mana_cost: "{1}{B}{G}", type_line: "Legendary Creature — Hydra Horror", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_9547::RULES.keywords, deck_limit: authored::card_9547::RULES.deck_limit }, effect: authored::card_9547::RULES.checked_effect(), triggers: authored::card_9547::RULES.triggers, activated: authored::card_9547::RULES.activated, enters: authored::card_9547::RULES.enters, entry: authored::card_9547::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 1 }, rules: &authored::card_9547::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kargan Warleader", oracle_id: Some("63324e72-e580-456a-91be-766c9f07b7b3"), mana_cost: "{1}{R}{W}", type_line: "Creature — Human Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9548::RULES.keywords, deck_limit: authored::card_9548::RULES.deck_limit }, effect: authored::card_9548::RULES.checked_effect(), triggers: authored::card_9548::RULES.triggers, activated: authored::card_9548::RULES.activated, enters: authored::card_9548::RULES.enters, entry: authored::card_9548::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_9548::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kaza, Roil Chaser", oracle_id: Some("0b8517c0-0441-4fd9-99ec-2274e57c3cb6"), mana_cost: "{U}{R}", type_line: "Legendary Creature — Human Wizard", oracle_keywords: &["Flying", "Haste"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_9549::RULES.keywords, deck_limit: authored::card_9549::RULES.deck_limit }, effect: authored::card_9549::RULES.checked_effect(), triggers: authored::card_9549::RULES.triggers, activated: authored::card_9549::RULES.activated, enters: authored::card_9549::RULES.enters, entry: authored::card_9549::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_9549::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Linvala, Shield of Sea Gate", oracle_id: Some("afd8ff3e-1d57-4fc5-91dc-1a8400c98787"), mana_cost: "{1}{W}{U}", type_line: "Legendary Creature — Angel Wizard", oracle_keywords: &["Flying"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_9550::RULES.keywords, deck_limit: authored::card_9550::RULES.deck_limit }, effect: authored::card_9550::RULES.checked_effect(), triggers: authored::card_9550::RULES.triggers, activated: authored::card_9550::RULES.activated, enters: authored::card_9550::RULES.enters, entry: authored::card_9550::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_9550::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lullmage's Familiar", oracle_id: Some("2a56fe0b-f8a9-499c-bce1-cec6cb3b66f0"), mana_cost: "{1}{G}{U}", type_line: "Creature — Beast", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9551::RULES.keywords, deck_limit: authored::card_9551::RULES.deck_limit }, effect: authored::card_9551::RULES.checked_effect(), triggers: authored::card_9551::RULES.triggers, activated: authored::card_9551::RULES.activated, enters: authored::card_9551::RULES.enters, entry: authored::card_9551::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_9551::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Moss-Pit Skeleton", oracle_id: Some("edf0e7c0-d9a1-4d29-9cee-5267d3a3978f"), mana_cost: "{B}{G}", type_line: "Creature — Plant Skeleton", oracle_keywords: &["Kicker"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9552::RULES.keywords, deck_limit: authored::card_9552::RULES.deck_limit }, effect: authored::card_9552::RULES.checked_effect(), triggers: authored::card_9552::RULES.triggers, activated: authored::card_9552::RULES.activated, enters: authored::card_9552::RULES.enters, entry: authored::card_9552::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 0 }, rules: &authored::card_9552::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Murasa Rootgrazer", oracle_id: Some("ca7964a1-b4ce-412b-bcae-e0dfbb95389a"), mana_cost: "{G}{W}", type_line: "Creature — Beast", oracle_keywords: &["Vigilance"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9553::RULES.keywords, deck_limit: authored::card_9553::RULES.deck_limit }, effect: authored::card_9553::RULES.checked_effect(), triggers: authored::card_9553::RULES.triggers, activated: authored::card_9553::RULES.activated, enters: authored::card_9553::RULES.enters, entry: authored::card_9553::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_9553::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nahiri, Heir of the Ancients", oracle_id: Some("39bbc4cf-53fe-47dd-8ba3-1a59b1fa7dd1"), mana_cost: "{2}{R}{W}", type_line: "Legendary Planeswalker — Nahiri", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_9554::RULES.keywords, deck_limit: authored::card_9554::RULES.deck_limit }, effect: authored::card_9554::RULES.checked_effect(), triggers: authored::card_9554::RULES.triggers, activated: authored::card_9554::RULES.activated, enters: authored::card_9554::RULES.enters, entry: authored::card_9554::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_9554::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nissa of Shadowed Boughs", oracle_id: Some("15e3e226-0dd1-4c9b-a7ec-af67509cbfc5"), mana_cost: "{2}{B}{G}", type_line: "Legendary Planeswalker — Nissa", oracle_keywords: &["Landfall"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_9555::RULES.keywords, deck_limit: authored::card_9555::RULES.deck_limit }, effect: authored::card_9555::RULES.checked_effect(), triggers: authored::card_9555::RULES.triggers, activated: authored::card_9555::RULES.activated, enters: authored::card_9555::RULES.enters, entry: authored::card_9555::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 2 }, rules: &authored::card_9555::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Omnath, Locus of Creation", oracle_id: Some("cd133d30-51ff-4114-a7d7-029345f0f0d7"), mana_cost: "{R}{G}{W}{U}", type_line: "Legendary Creature — Elemental", oracle_keywords: &["Landfall"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_9556::RULES.keywords, deck_limit: authored::card_9556::RULES.deck_limit }, effect: authored::card_9556::RULES.checked_effect(), triggers: authored::card_9556::RULES.triggers, activated: authored::card_9556::RULES.activated, enters: authored::card_9556::RULES.enters, entry: authored::card_9556::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 0, 1, 1, 0], generic: 0 }, rules: &authored::card_9556::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Orah, Skyclave Hierophant", oracle_id: Some("fe348f31-4530-4c59-9ee2-6839eab973da"), mana_cost: "{2}{W}{B}", type_line: "Legendary Creature — Kor Cleric", oracle_keywords: &["Lifelink"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_9557::RULES.keywords, deck_limit: authored::card_9557::RULES.deck_limit }, effect: authored::card_9557::RULES.checked_effect(), triggers: authored::card_9557::RULES.triggers, activated: authored::card_9557::RULES.activated, enters: authored::card_9557::RULES.enters, entry: authored::card_9557::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_9557::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Phylath, World Sculptor", oracle_id: Some("3d79cbe2-cf1b-4313-ab47-0118fcdbfc6c"), mana_cost: "{4}{R}{G}", type_line: "Legendary Creature — Elemental", oracle_keywords: &["Landfall"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_9558::RULES.keywords, deck_limit: authored::card_9558::RULES.deck_limit }, effect: authored::card_9558::RULES.checked_effect(), triggers: authored::card_9558::RULES.triggers, activated: authored::card_9558::RULES.activated, enters: authored::card_9558::RULES.enters, entry: authored::card_9558::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 4 }, rules: &authored::card_9558::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ravager's Mace", oracle_id: Some("f3e0aaa1-f624-4dc7-a425-7dbf27cba1ce"), mana_cost: "{1}{B}{R}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9559::RULES.keywords, deck_limit: authored::card_9559::RULES.deck_limit }, effect: authored::card_9559::RULES.checked_effect(), triggers: authored::card_9559::RULES.triggers, activated: authored::card_9559::RULES.activated, enters: authored::card_9559::RULES.enters, entry: authored::card_9559::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 1 }, rules: &authored::card_9559::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Soaring Thought-Thief", oracle_id: Some("5ed445c1-8a04-4fab-91ef-4d52db95c3b5"), mana_cost: "{U}{B}", type_line: "Creature — Human Rogue", oracle_keywords: &["Flying", "Flash", "Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9560::RULES.keywords, deck_limit: authored::card_9560::RULES.deck_limit }, effect: authored::card_9560::RULES.checked_effect(), triggers: authored::card_9560::RULES.triggers, activated: authored::card_9560::RULES.activated, enters: authored::card_9560::RULES.enters, entry: authored::card_9560::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_9560::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spoils of Adventure", oracle_id: Some("c4f3a6c6-a123-43ad-9513-d65fbff10d02"), mana_cost: "{4}{W}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9561::RULES.keywords, deck_limit: authored::card_9561::RULES.deck_limit }, effect: authored::card_9561::RULES.checked_effect(), triggers: authored::card_9561::RULES.triggers, activated: authored::card_9561::RULES.activated, enters: authored::card_9561::RULES.enters, entry: authored::card_9561::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_9561::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Umara Mystic", oracle_id: Some("e1c33cfe-1d48-463d-83bb-111374505194"), mana_cost: "{1}{U}{R}", type_line: "Creature — Merfolk Wizard", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9562::RULES.keywords, deck_limit: authored::card_9562::RULES.deck_limit }, effect: authored::card_9562::RULES.checked_effect(), triggers: authored::card_9562::RULES.triggers, activated: authored::card_9562::RULES.activated, enters: authored::card_9562::RULES.enters, entry: authored::card_9562::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_9562::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Verazol, the Split Current", oracle_id: Some("d85e5398-fa97-4bcd-8b93-008f3f435e22"), mana_cost: "{X}{G}{U}", type_line: "Legendary Creature — Serpent", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_9563::RULES.keywords, deck_limit: authored::card_9563::RULES.deck_limit }, effect: authored::card_9563::RULES.checked_effect(), triggers: authored::card_9563::RULES.triggers, activated: authored::card_9563::RULES.activated, enters: authored::card_9563::RULES.enters, entry: authored::card_9563::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_9563::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Yasharn, Implacable Earth", oracle_id: Some("6dc23410-4d8f-4c8a-92b4-a8b3fae1af4e"), mana_cost: "{2}{G}{W}", type_line: "Legendary Creature — Elemental Boar", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_9564::RULES.keywords, deck_limit: authored::card_9564::RULES.deck_limit }, effect: authored::card_9564::RULES.checked_effect(), triggers: authored::card_9564::RULES.triggers, activated: authored::card_9564::RULES.activated, enters: authored::card_9564::RULES.enters, entry: authored::card_9564::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_9564::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Zagras, Thief of Heartbeats", oracle_id: Some("a2375a23-a1f0-4514-87a0-e699f91acd7d"), mana_cost: "{4}{B}{R}", type_line: "Legendary Creature — Vampire Rogue", oracle_keywords: &["Deathtouch", "Flying", "Haste"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_9565::RULES.keywords, deck_limit: authored::card_9565::RULES.deck_limit }, effect: authored::card_9565::RULES.checked_effect(), triggers: authored::card_9565::RULES.triggers, activated: authored::card_9565::RULES.activated, enters: authored::card_9565::RULES.enters, entry: authored::card_9565::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 4 }, rules: &authored::card_9565::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Zareth San, the Trickster", oracle_id: Some("a316b0ce-1f63-4a8e-9a6e-bfbe03ca4e9e"), mana_cost: "{3}{U}{B}", type_line: "Legendary Creature — Merfolk Rogue", oracle_keywords: &["Flash"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_9566::RULES.keywords, deck_limit: authored::card_9566::RULES.deck_limit }, effect: authored::card_9566::RULES.checked_effect(), triggers: authored::card_9566::RULES.triggers, activated: authored::card_9566::RULES.activated, enters: authored::card_9566::RULES.enters, entry: authored::card_9566::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_9566::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cliffhaven Kitesail", oracle_id: Some("68fb8f21-4403-4829-8826-f2418664197e"), mana_cost: "{1}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9567::RULES.keywords, deck_limit: authored::card_9567::RULES.deck_limit }, effect: authored::card_9567::RULES.checked_effect(), triggers: authored::card_9567::RULES.triggers, activated: authored::card_9567::RULES.activated, enters: authored::card_9567::RULES.enters, entry: authored::card_9567::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_9567::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Forsaken Monument", oracle_id: Some("7777fab1-df3f-467f-b9e2-46dd2bd2166e"), mana_cost: "{5}", type_line: "Legendary Artifact", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_9568::RULES.keywords, deck_limit: authored::card_9568::RULES.deck_limit }, effect: authored::card_9568::RULES.checked_effect(), triggers: authored::card_9568::RULES.triggers, activated: authored::card_9568::RULES.activated, enters: authored::card_9568::RULES.enters, entry: authored::card_9568::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_9568::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lithoform Engine", oracle_id: Some("0bf299da-1854-4153-baea-3cee2eb01ee8"), mana_cost: "{4}", type_line: "Legendary Artifact", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_9569::RULES.keywords, deck_limit: authored::card_9569::RULES.deck_limit }, effect: authored::card_9569::RULES.checked_effect(), triggers: authored::card_9569::RULES.triggers, activated: authored::card_9569::RULES.activated, enters: authored::card_9569::RULES.enters, entry: authored::card_9569::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_9569::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Myriad Construct", oracle_id: Some("f54111c8-9c20-4a73-a7c4-24d216e7de07"), mana_cost: "{4}", type_line: "Artifact Creature — Construct", oracle_keywords: &["Kicker"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9570::RULES.keywords, deck_limit: authored::card_9570::RULES.deck_limit }, effect: authored::card_9570::RULES.checked_effect(), triggers: authored::card_9570::RULES.triggers, activated: authored::card_9570::RULES.activated, enters: authored::card_9570::RULES.enters, entry: authored::card_9570::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_9570::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Relic Amulet", oracle_id: Some("b3998d9c-56b1-486c-818c-a6882e999d54"), mana_cost: "{2}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9571::RULES.keywords, deck_limit: authored::card_9571::RULES.deck_limit }, effect: authored::card_9571::RULES.checked_effect(), triggers: authored::card_9571::RULES.triggers, activated: authored::card_9571::RULES.activated, enters: authored::card_9571::RULES.enters, entry: authored::card_9571::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_9571::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Relic Axe", oracle_id: Some("d851312f-8b4e-4d8e-bfee-c470853be930"), mana_cost: "{2}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9572::RULES.keywords, deck_limit: authored::card_9572::RULES.deck_limit }, effect: authored::card_9572::RULES.checked_effect(), triggers: authored::card_9572::RULES.triggers, activated: authored::card_9572::RULES.activated, enters: authored::card_9572::RULES.enters, entry: authored::card_9572::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_9572::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Relic Golem", oracle_id: Some("14d9bb24-df7b-4f41-aeca-aad639b280db"), mana_cost: "{3}", type_line: "Artifact Creature — Golem", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9573::RULES.keywords, deck_limit: authored::card_9573::RULES.deck_limit }, effect: authored::card_9573::RULES.checked_effect(), triggers: authored::card_9573::RULES.triggers, activated: authored::card_9573::RULES.activated, enters: authored::card_9573::RULES.enters, entry: authored::card_9573::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_9573::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Relic Vial", oracle_id: Some("7e86d4a6-e4cd-418a-8bbc-72cdad753e3a"), mana_cost: "{3}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9574::RULES.keywords, deck_limit: authored::card_9574::RULES.deck_limit }, effect: authored::card_9574::RULES.checked_effect(), triggers: authored::card_9574::RULES.triggers, activated: authored::card_9574::RULES.activated, enters: authored::card_9574::RULES.enters, entry: authored::card_9574::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_9574::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sea Gate Colossus", oracle_id: Some("ef7f6766-e878-40c6-aa9a-da7415cc757a"), mana_cost: "{7}", type_line: "Artifact Creature — Golem Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9575::RULES.keywords, deck_limit: authored::card_9575::RULES.deck_limit }, effect: authored::card_9575::RULES.checked_effect(), triggers: authored::card_9575::RULES.triggers, activated: authored::card_9575::RULES.activated, enters: authored::card_9575::RULES.enters, entry: authored::card_9575::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 7 }, rules: &authored::card_9575::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Skyclave Relic", oracle_id: Some("eb44b65d-6b56-4f20-a4fb-c5dd147a54c4"), mana_cost: "{3}", type_line: "Artifact", oracle_keywords: &["Indestructible", "Kicker"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9576::RULES.keywords, deck_limit: authored::card_9576::RULES.deck_limit }, effect: authored::card_9576::RULES.checked_effect(), triggers: authored::card_9576::RULES.triggers, activated: authored::card_9576::RULES.activated, enters: authored::card_9576::RULES.enters, entry: authored::card_9576::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_9576::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Skyclave Sentinel", oracle_id: Some("3b7b166b-4329-4194-a9a7-f1fec7a92cec"), mana_cost: "{3}", type_line: "Artifact Creature — Gargoyle", oracle_keywords: &["Kicker", "Flying", "Defender"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9577::RULES.keywords, deck_limit: authored::card_9577::RULES.deck_limit }, effect: authored::card_9577::RULES.checked_effect(), triggers: authored::card_9577::RULES.triggers, activated: authored::card_9577::RULES.activated, enters: authored::card_9577::RULES.enters, entry: authored::card_9577::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_9577::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spare Supplies", oracle_id: Some("088fb5dc-65eb-42bf-8a32-76fa6b79b79f"), mana_cost: "{2}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9578::RULES.keywords, deck_limit: authored::card_9578::RULES.deck_limit }, effect: authored::card_9578::RULES.checked_effect(), triggers: authored::card_9578::RULES.triggers, activated: authored::card_9578::RULES.activated, enters: authored::card_9578::RULES.enters, entry: authored::card_9578::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_9578::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stonework Packbeast", oracle_id: Some("782c47c5-b108-415c-9b70-a033ac52956f"), mana_cost: "{2}", type_line: "Artifact Creature — Beast", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9579::RULES.keywords, deck_limit: authored::card_9579::RULES.deck_limit }, effect: authored::card_9579::RULES.checked_effect(), triggers: authored::card_9579::RULES.triggers, activated: authored::card_9579::RULES.activated, enters: authored::card_9579::RULES.enters, entry: authored::card_9579::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_9579::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Utility Knife", oracle_id: Some("b546c78c-5180-46c3-8594-b9d5ad9c3988"), mana_cost: "{1}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9580::RULES.keywords, deck_limit: authored::card_9580::RULES.deck_limit }, effect: authored::card_9580::RULES.checked_effect(), triggers: authored::card_9580::RULES.triggers, activated: authored::card_9580::RULES.activated, enters: authored::card_9580::RULES.enters, entry: authored::card_9580::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_9580::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Base Camp", oracle_id: Some("41fbf835-baee-4530-9155-e2c1b9045567"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9581::RULES.keywords, deck_limit: authored::card_9581::RULES.deck_limit }, effect: authored::card_9581::RULES.checked_effect(), triggers: authored::card_9581::RULES.triggers, activated: authored::card_9581::RULES.activated, enters: authored::card_9581::RULES.enters, entry: authored::card_9581::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9581::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Branchloft Pathway", oracle_id: Some("7c304547-a4b1-46c9-baed-16d2bfbe16eb"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9582::RULES.keywords, deck_limit: authored::card_9582::RULES.deck_limit }, effect: authored::card_9582::RULES.checked_effect(), triggers: authored::card_9582::RULES.triggers, activated: authored::card_9582::RULES.activated, enters: authored::card_9582::RULES.enters, entry: authored::card_9582::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9582::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Boulderloft Pathway", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9583::RULES.keywords, deck_limit: authored::card_9583::RULES.deck_limit }, effect: authored::card_9583::RULES.checked_effect(), triggers: authored::card_9583::RULES.triggers, activated: authored::card_9583::RULES.activated, enters: authored::card_9583::RULES.enters, entry: authored::card_9583::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9583::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Brightclimb Pathway", oracle_id: Some("1c633e02-95ef-445e-b4e0-fbfbc5ed9cc9"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9584::RULES.keywords, deck_limit: authored::card_9584::RULES.deck_limit }, effect: authored::card_9584::RULES.checked_effect(), triggers: authored::card_9584::RULES.triggers, activated: authored::card_9584::RULES.activated, enters: authored::card_9584::RULES.enters, entry: authored::card_9584::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9584::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Grimclimb Pathway", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9585::RULES.keywords, deck_limit: authored::card_9585::RULES.deck_limit }, effect: authored::card_9585::RULES.checked_effect(), triggers: authored::card_9585::RULES.triggers, activated: authored::card_9585::RULES.activated, enters: authored::card_9585::RULES.enters, entry: authored::card_9585::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9585::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Clearwater Pathway", oracle_id: Some("144119bc-7fd1-45c5-9e29-f742e7c255ac"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9586::RULES.keywords, deck_limit: authored::card_9586::RULES.deck_limit }, effect: authored::card_9586::RULES.checked_effect(), triggers: authored::card_9586::RULES.triggers, activated: authored::card_9586::RULES.activated, enters: authored::card_9586::RULES.enters, entry: authored::card_9586::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9586::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Murkwater Pathway", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9587::RULES.keywords, deck_limit: authored::card_9587::RULES.deck_limit }, effect: authored::card_9587::RULES.checked_effect(), triggers: authored::card_9587::RULES.triggers, activated: authored::card_9587::RULES.activated, enters: authored::card_9587::RULES.enters, entry: authored::card_9587::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9587::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cragcrown Pathway", oracle_id: Some("727ca426-f4cc-4218-8ae5-8c427af2e816"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9588::RULES.keywords, deck_limit: authored::card_9588::RULES.deck_limit }, effect: authored::card_9588::RULES.checked_effect(), triggers: authored::card_9588::RULES.triggers, activated: authored::card_9588::RULES.activated, enters: authored::card_9588::RULES.enters, entry: authored::card_9588::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9588::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Timbercrown Pathway", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9589::RULES.keywords, deck_limit: authored::card_9589::RULES.deck_limit }, effect: authored::card_9589::RULES.checked_effect(), triggers: authored::card_9589::RULES.triggers, activated: authored::card_9589::RULES.activated, enters: authored::card_9589::RULES.enters, entry: authored::card_9589::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9589::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Needleverge Pathway", oracle_id: Some("a9b8d020-4d72-4934-8942-df29ef19fc1d"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9590::RULES.keywords, deck_limit: authored::card_9590::RULES.deck_limit }, effect: authored::card_9590::RULES.checked_effect(), triggers: authored::card_9590::RULES.triggers, activated: authored::card_9590::RULES.activated, enters: authored::card_9590::RULES.enters, entry: authored::card_9590::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9590::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pillarverge Pathway", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9591::RULES.keywords, deck_limit: authored::card_9591::RULES.deck_limit }, effect: authored::card_9591::RULES.checked_effect(), triggers: authored::card_9591::RULES.triggers, activated: authored::card_9591::RULES.activated, enters: authored::card_9591::RULES.enters, entry: authored::card_9591::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9591::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Riverglide Pathway", oracle_id: Some("4924b3a4-a218-4783-8a4d-82361fdecc78"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9592::RULES.keywords, deck_limit: authored::card_9592::RULES.deck_limit }, effect: authored::card_9592::RULES.checked_effect(), triggers: authored::card_9592::RULES.triggers, activated: authored::card_9592::RULES.activated, enters: authored::card_9592::RULES.enters, entry: authored::card_9592::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9592::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lavaglide Pathway", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9593::RULES.keywords, deck_limit: authored::card_9593::RULES.deck_limit }, effect: authored::card_9593::RULES.checked_effect(), triggers: authored::card_9593::RULES.triggers, activated: authored::card_9593::RULES.activated, enters: authored::card_9593::RULES.enters, entry: authored::card_9593::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9593::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Throne of Makindi", oracle_id: Some("7e8198e9-0f3b-420b-ab09-74f13f4fd548"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_9594::RULES.keywords, deck_limit: authored::card_9594::RULES.deck_limit }, effect: authored::card_9594::RULES.checked_effect(), triggers: authored::card_9594::RULES.triggers, activated: authored::card_9594::RULES.activated, enters: authored::card_9594::RULES.enters, entry: authored::card_9594::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_9594::RULES },
];
}
pub use cards::ENTRIES;
