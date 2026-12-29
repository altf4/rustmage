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
pub(super) mod card_1291 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/elspeth_s_smite.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6082 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_ravnica_guildpact_paragon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6083 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/aerial_boost.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6084 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/alabaster_host_intercessor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6085 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/alabaster_host_sanctifier.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6086 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/angelic_intervention.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6087 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/archangel_elspeth.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6088 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/attentive_skywarden.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6089 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/bola_slinger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6090 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/boon_bringer_valkyrie.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6091 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/cut_short.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6092 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/dusk_legion_duelist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6093 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/elesh_norn_the_argent_etchings.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6094 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/enduring_bondwarden.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6095 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/golden_scale_aeronaut.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6096 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/guardian_of_ghirapur.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6097 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/heliod_the_radiant_dawn_heliod_the_warped_eclipse.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6098 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/infected_defector.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6099 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/inspired_charge.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6100 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_belenon_belenon_war_anthem.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6101 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_dominaria_serra_faithkeeper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6102 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_gobakhan_lightshield_array.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6103 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_theros_ephara_ever_sheltering.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6104 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/kithkin_billyrider.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6105 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/knight_of_the_new_coalition.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6106 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/knight_errant_of_eos.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6107 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/kor_halberd.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6108 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/monastery_mentor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6109 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/norn_s_inquisitor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6110 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/phyrexian_awakening.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6111 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/phyrexian_censor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6112 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/progenitor_exarch.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6113 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/realmbreaker_s_grasp.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6114 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/scrollshift.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6115 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/seal_from_existence.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6116 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/seraph_of_new_capenna_seraph_of_new_phyrexia.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6117 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/sigiled_sentinel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6118 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/sun_blessed_guardian_furnace_blessed_conqueror.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6119 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/sunder_the_gateway.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6120 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/sunfall.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6121 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/surge_of_salvation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6122 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/swordsworn_cavalier.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6123 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/tarkir_duneshaper_burnished_dunestomper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6124 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/tiller_of_flesh.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6125 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/zhalfirin_lancer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6126 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/artistic_refusal.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6127 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/assimilate_essence.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6128 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/astral_wingspan.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6129 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/captive_weird_compleated_conjurer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6130 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/change_the_equation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6131 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/chrome_host_seedshark.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6132 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/complete_the_circuit.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6133 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/corruption_of_towashi.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6134 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/disturbing_conversion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6135 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/ephara_s_dispersal.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6136 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/expedition_lookout.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6137 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/eyes_of_gitaxias.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6138 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/faerie_mastermind.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6139 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/furtive_analyst.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6140 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/halo_charged_skaab.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6141 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_arcavios_invocation_of_the_founders.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6142 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_kamigawa_rooftop_saboteurs.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6143 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_segovia_caetus_sea_tyrant_of_segovia.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6144 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_vryn_overloaded_mage_ring.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6145 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/jin_gitaxias_the_great_synthesis.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6146 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/meeting_of_minds.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6147 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/moment_of_truth.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6148 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/oculus_whelp.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6149 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/omen_hawker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6150 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/oracle_of_tragedy.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6151 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/order_of_the_mirror_order_of_the_alabaster_host.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6152 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/preening_champion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6153 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/protocol_knight.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6154 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/rona_herald_of_invasion_rona_tolarian_obliterator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6155 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/saiba_cryptomancer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6156 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/see_double.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6157 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/skyclave_aerialist_skyclave_invader.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6158 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/stasis_field.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6159 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/thunderhead_squadron.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6160 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/tidal_terror.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6161 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/transcendent_message.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6162 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/wicked_slumber.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6163 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/xerex_strobe_knight.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6164 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/zephyr_singer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6165 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/zhalfirin_shapecraft.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6166 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/aetherblade_agent_gitaxian_mindstinger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6167 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/archpriest_of_shadows.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6168 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/ayara_widow_of_the_realm_ayara_furnace_queen.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6169 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/bladed_battle_fan.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6170 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/blightreaper_thallid_blightsower_thallid.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6171 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/bloated_processor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6172 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/breach_the_multiverse.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6173 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/collective_nightmare.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6174 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/compleated_huntmaster.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6175 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/consuming_aetherborn.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6176 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/deadly_derision.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6177 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/dreg_recycler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6178 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/etched_familiar.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6179 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/etched_host_doombringer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6180 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/failed_conversion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6181 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/final_flourish.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6182 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/flitting_guerrilla.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6183 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/gift_of_compleation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6184 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/glistening_deluge.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6185 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/gloomfang_mauler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6186 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/grafted_butcher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6187 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/hoarding_broodlord.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6188 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/ichor_drinker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6189 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/ichor_shade.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6190 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_eldraine_prickle_faeries.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6191 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_fiora_marchesa_resolute_monarch.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6192 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_innistrad_deluge_of_the_dead.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6193 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_ulgrotha_grandmother_ravi_sengir.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6194 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/merciless_repurposing.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6195 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/mirrodin_avenged.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6196 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/nezumi_freewheeler_hideous_fleshwheeler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6197 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/nezumi_informant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6198 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/phyrexian_gargantua.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6199 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/pile_on.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6200 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/render_inert.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6201 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/scorn_blade_berserker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6202 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/sheoldred_the_true_scriptures.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6203 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/tenured_oilcaster.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6204 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/traumatic_revelation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6205 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/unseal_the_necropolis.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6206 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/vanquish_the_weak.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6207 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/akki_scrapchomper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6208 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/beamtown_beatstick.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6209 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/bloodfeather_phoenix.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6210 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/burning_sun_s_fury.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6211 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/chandra_hope_s_beacon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6212 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/city_on_fire.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6213 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/coming_in_hot.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6214 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/etali_primal_conqueror_etali_primal_sickness.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6215 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/fearless_skald.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6216 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/furnace_gremlin.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6217 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/furnace_host_charger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6218 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/furnace_reins.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6219 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/hangar_scrounger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6220 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/harried_artisan_phyrexian_skyflayer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6221 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/into_the_fire.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6222 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_kaldheim_pyre_of_the_world_tree.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6223 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_karsus_refraction_elemental.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6224 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_mercadia_kyren_flamewright.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6225 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_regatha_disciples_of_the_inferno.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6226 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_tarkir_defiant_thundermaw.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6227 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/karsus_depthguard.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6228 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/khenra_spellspear_gitaxian_spellstalker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6229 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/lithomantic_barrage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6230 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/marauding_dreadship.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6231 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/mirran_banesplitter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6232 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/nahiri_s_warcrafting.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6233 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/onakke_javelineer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6234 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/pyretic_prankster_glistening_goremonger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6235 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/ral_s_reinforcements.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6236 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/ramosian_greatsword.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6237 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/rampaging_raptor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6238 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/redcap_heelslasher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6239 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/scrappy_bruiser.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6240 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/searing_barb.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6241 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/shatter_the_source.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6242 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/shivan_branch_burner.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6243 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/stoke_the_flames.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6244 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/thrashing_frontliner.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6245 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/trailblazing_historian.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6246 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/urabrask_the_great_work.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6247 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/volcanic_spite.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6248 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/voldaren_thrillseeker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6249 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/war_trained_slasher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6250 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/wrenn_s_resolve.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6251 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/ancient_imperiosaur.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6252 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/arachnoid_adaptation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6253 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/atraxa_s_fall.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6254 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/blighted_burgeoning.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6255 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/bonded_herdbeast_plated_kilnbeast.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6256 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/chomping_kavu.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6257 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/converter_beast.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6258 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/copper_host_crusher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6259 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/cosmic_hunger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6260 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/crystal_carapace.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6261 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/deeproot_wayfinder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6262 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/doomskar_warrior.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6263 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/fertilid_s_favor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6264 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/glistening_dawn.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6265 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/gnottvold_hermit_chrome_host_hulk.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6266 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/herbology_instructor_malady_invoker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6267 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_ikoria_zilortha_apex_of_ikoria.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6268 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_ixalan_belligerent_regisaur.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6269 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_muraganda_primordial_plasm.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6270 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_shandalar_leyline_surge.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6271 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_zendikar_awakened_skyclave.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6272 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/iridescent_blademaster.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6273 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/kami_of_whispered_hopes.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6274 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/overgrown_pest.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6275 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/ozolith_the_shattered_spire.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6276 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/placid_rottentail.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6277 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/polukranos_reborn_polukranos_engine_of_ruin.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6278 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/portent_tracker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6279 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/ravenous_sailback.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6280 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/sandstalker_moloch.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6281 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/seed_of_hope.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6282 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/serpent_blade_assailant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6283 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/storm_the_seedcore.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6284 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/streetwise_negotiator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6285 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/tandem_takedown.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6286 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/tangled_skyline.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6287 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/timberland_ancient.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6288 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/tribute_to_the_world_tree.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6289 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/vengeant_earth.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6290 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/vorinclex_the_grand_evolution.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6291 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/war_historian.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6292 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/wildwood_escort.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6293 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/wrenn_and_realmbreaker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6294 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/baral_and_kari_zev.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6295 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/borborygmos_and_fblthp.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6296 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/botanical_brawler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6297 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/djeru_and_hazoret.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6298 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/drana_and_linvala.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6299 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/elvish_vatkeeper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6300 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/errant_and_giada.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6301 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/ghalta_and_mavren.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6302 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/glissa_herald_of_predation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6303 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/halo_forager.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6304 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/hidetsugu_and_kairi.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6305 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/inga_and_esika.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6306 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_alara_awaken_the_maelstrom.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6307 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_amonkhet_lazotep_convert.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6308 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_azgol_ashen_reaper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6309 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_ergamon_truga_cliffcharger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6310 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_kaladesh_aetherwing_golden_scale_flagship.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6311 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_kylem_valor_s_reach_tag_team.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6312 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_lorwyn_winnowing_forces.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6313 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_moag_bloomwielder_dryads.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6314 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_new_capenna_holy_frazzle_cannon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6315 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_new_phyrexia_teferi_akosa_of_zhalfir.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6316 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_pyrulea_gargantuan_slabhorn.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6317 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_tolvada_the_broken_sky.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6318 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invasion_of_xerex_vertex_paladin.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_6319 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/joyful_stormsculptor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6320 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/kogla_and_yidaro.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6321 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/kroxa_and_kunoros.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6322 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/marshal_of_zhalfir.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6323 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/mirror_shield_hoplite.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6324 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/mutagen_connoisseur.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6325 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/omnath_locus_of_all.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6326 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/quintorius_loremaster.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6327 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/rampaging_geoderm.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6328 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/rankle_and_torbran.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6329 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/sculpted_perfection.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6330 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/stormclaw_rager.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6331 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/thalia_and_the_gitrog_monster.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6332 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/yargle_and_multani.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6333 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/zimone_and_dina.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6334 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/zurgo_and_ojutai.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6335 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/flywheel_racer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6336 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/halo_hopper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6337 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/kitesail.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6338 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/phyrexian_archivist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6339 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/realmbreaker_the_invasion_tree.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6340 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/skittering_surveyor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6341 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/sword_of_once_and_future.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6342 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/urn_of_godfire.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6343 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/essence_of_orthodoxy.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6344 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/phyrexian_pegasus.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6345 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/seedpod_caretaker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6346 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/interdisciplinary_mascot.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6347 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/referee_squad.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6348 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/zephyr_winder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6349 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/injector_crocodile.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6350 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/seer_of_stolen_sight.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6351 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/terror_of_towashi.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6352 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/axgard_artisan.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6353 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/cragsmasher_yeti.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6354 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/orthion_hero_of_lavabrink.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6355 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/fairgrounds_trumpeter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6356 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/ruins_recluse.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6357 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/surrak_and_goreclaw.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6358 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/guildpact_paragon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6359 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/the_argent_etchings.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6360 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/heliod_the_warped_eclipse.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6361 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/belenon_war_anthem.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6362 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/serra_faithkeeper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6363 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/lightshield_array.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6364 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/ephara_ever_sheltering.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6365 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/seraph_of_new_phyrexia.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6366 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/furnace_blessed_conqueror.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6367 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/burnished_dunestomper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6368 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/compleated_conjurer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6369 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/invocation_of_the_founders.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6370 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/rooftop_saboteurs.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6371 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/caetus_sea_tyrant_of_segovia.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6372 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/overloaded_mage_ring.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6373 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/the_great_synthesis.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6374 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/order_of_the_alabaster_host.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6375 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/rona_tolarian_obliterator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6376 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/skyclave_invader.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6377 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/gitaxian_mindstinger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6378 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/ayara_furnace_queen.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6379 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/blightsower_thallid.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6380 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/prickle_faeries.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6381 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/marchesa_resolute_monarch.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6382 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/deluge_of_the_dead.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6383 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/grandmother_ravi_sengir.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6384 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/hideous_fleshwheeler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6385 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/the_true_scriptures.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6386 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/etali_primal_sickness.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6387 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/phyrexian_skyflayer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6388 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/pyre_of_the_world_tree.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6389 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/refraction_elemental.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6390 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/kyren_flamewright.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6391 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/disciples_of_the_inferno.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6392 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/defiant_thundermaw.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6393 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/gitaxian_spellstalker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6394 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/glistening_goremonger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6395 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/the_great_work.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6396 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/plated_kilnbeast.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6397 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/chrome_host_hulk.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6398 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/malady_invoker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6399 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/zilortha_apex_of_ikoria.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6400 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/belligerent_regisaur.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6401 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/primordial_plasm.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6402 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/leyline_surge.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6403 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/awakened_skyclave.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6404 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/polukranos_engine_of_ruin.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6405 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/the_grand_evolution.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6406 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/awaken_the_maelstrom.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6407 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/lazotep_convert.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6408 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/ashen_reaper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6409 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/truga_cliffcharger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6410 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/aetherwing_golden_scale_flagship.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6411 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/valor_s_reach_tag_team.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6412 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/winnowing_forces.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6413 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/bloomwielder_dryads.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6414 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/holy_frazzle_cannon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6415 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/teferi_akosa_of_zhalfir.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6416 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/gargantuan_slabhorn.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6417 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/the_broken_sky.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6418 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mom/vertex_paladin.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
}
#[rustfmt::skip]
pub static ENTRIES: [CatalogueEntry; 338] = [
CatalogueEntry { definition: Definition { info: CardInfo { name: "Elspeth's Smite", oracle_id: Some("3f404fe4-4335-4dcc-ba90-78246c4b880b"), mana_cost: "{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1291::RULES.keywords, deck_limit: authored::card_1291::RULES.deck_limit }, effect: authored::card_1291::RULES.checked_effect(), triggers: authored::card_1291::RULES.triggers, activated: authored::card_1291::RULES.activated, enters: authored::card_1291::RULES.enters, entry: authored::card_1291::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_1291::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Ravnica", oracle_id: Some("78da7a38-0f08-4371-bda3-38f079f7724d"), mana_cost: "{5}", type_line: "Battle — Siege", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6082::RULES.keywords, deck_limit: authored::card_6082::RULES.deck_limit }, effect: authored::card_6082::RULES.checked_effect(), triggers: authored::card_6082::RULES.triggers, activated: authored::card_6082::RULES.activated, enters: authored::card_6082::RULES.enters, entry: authored::card_6082::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_6082::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aerial Boost", oracle_id: Some("d7fa5c42-7cd5-42e7-a42e-724c1a3df96a"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &["Convoke"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6083::RULES.keywords, deck_limit: authored::card_6083::RULES.deck_limit }, effect: authored::card_6083::RULES.checked_effect(), triggers: authored::card_6083::RULES.triggers, activated: authored::card_6083::RULES.activated, enters: authored::card_6083::RULES.enters, entry: authored::card_6083::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6083::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Alabaster Host Intercessor", oracle_id: Some("d1d719e9-9c02-40cf-8849-91a5c120a516"), mana_cost: "{5}{W}", type_line: "Creature — Phyrexian Samurai", oracle_keywords: &["Plainscycling", "Landcycling", "Typecycling", "Cycling"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6084::RULES.keywords, deck_limit: authored::card_6084::RULES.deck_limit }, effect: authored::card_6084::RULES.checked_effect(), triggers: authored::card_6084::RULES.triggers, activated: authored::card_6084::RULES.activated, enters: authored::card_6084::RULES.enters, entry: authored::card_6084::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_6084::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Alabaster Host Sanctifier", oracle_id: Some("ad172d4e-febf-4844-9544-861d03e27ab5"), mana_cost: "{1}{W}", type_line: "Creature — Phyrexian Cleric", oracle_keywords: &["Lifelink"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6085::RULES.keywords, deck_limit: authored::card_6085::RULES.deck_limit }, effect: authored::card_6085::RULES.checked_effect(), triggers: authored::card_6085::RULES.triggers, activated: authored::card_6085::RULES.activated, enters: authored::card_6085::RULES.enters, entry: authored::card_6085::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6085::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Angelic Intervention", oracle_id: Some("3d036f68-5f3a-4182-88f0-cdd685817dd0"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6086::RULES.keywords, deck_limit: authored::card_6086::RULES.deck_limit }, effect: authored::card_6086::RULES.checked_effect(), triggers: authored::card_6086::RULES.triggers, activated: authored::card_6086::RULES.activated, enters: authored::card_6086::RULES.enters, entry: authored::card_6086::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6086::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Archangel Elspeth", oracle_id: Some("0b2481d6-97a0-4f92-b7e5-3451863fd7fb"), mana_cost: "{2}{W}{W}", type_line: "Legendary Planeswalker — Elspeth", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6087::RULES.keywords, deck_limit: authored::card_6087::RULES.deck_limit }, effect: authored::card_6087::RULES.checked_effect(), triggers: authored::card_6087::RULES.triggers, activated: authored::card_6087::RULES.activated, enters: authored::card_6087::RULES.enters, entry: authored::card_6087::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6087::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Attentive Skywarden", oracle_id: Some("896213bb-28a0-45a4-abbd-35af51f1d9aa"), mana_cost: "{2}{W}", type_line: "Creature — Phyrexian Kor", oracle_keywords: &["Flying", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6088::RULES.keywords, deck_limit: authored::card_6088::RULES.deck_limit }, effect: authored::card_6088::RULES.checked_effect(), triggers: authored::card_6088::RULES.triggers, activated: authored::card_6088::RULES.activated, enters: authored::card_6088::RULES.enters, entry: authored::card_6088::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6088::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bola Slinger", oracle_id: Some("6ff995f9-080d-4316-8fbe-39bf195db91b"), mana_cost: "{3}{W}", type_line: "Creature — Cat Soldier", oracle_keywords: &["Backup"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6089::RULES.keywords, deck_limit: authored::card_6089::RULES.deck_limit }, effect: authored::card_6089::RULES.checked_effect(), triggers: authored::card_6089::RULES.triggers, activated: authored::card_6089::RULES.activated, enters: authored::card_6089::RULES.enters, entry: authored::card_6089::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6089::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Boon-Bringer Valkyrie", oracle_id: Some("8652d88f-edca-4235-b942-6e7467608de8"), mana_cost: "{3}{W}{W}", type_line: "Creature — Angel Warrior", oracle_keywords: &["Flying", "Lifelink", "Backup", "First strike"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6090::RULES.keywords, deck_limit: authored::card_6090::RULES.deck_limit }, effect: authored::card_6090::RULES.checked_effect(), triggers: authored::card_6090::RULES.triggers, activated: authored::card_6090::RULES.activated, enters: authored::card_6090::RULES.enters, entry: authored::card_6090::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6090::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cut Short", oracle_id: Some("428d131c-b0fa-4e96-9c02-e2e6714357b9"), mana_cost: "{2}{W}", type_line: "Instant", oracle_keywords: &["Convoke"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6091::RULES.keywords, deck_limit: authored::card_6091::RULES.deck_limit }, effect: authored::card_6091::RULES.checked_effect(), triggers: authored::card_6091::RULES.triggers, activated: authored::card_6091::RULES.activated, enters: authored::card_6091::RULES.enters, entry: authored::card_6091::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6091::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dusk Legion Duelist", oracle_id: Some("30367a59-a812-41d4-a451-80d9071dd4a4"), mana_cost: "{1}{W}", type_line: "Creature — Vampire Soldier", oracle_keywords: &["Vigilance"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6092::RULES.keywords, deck_limit: authored::card_6092::RULES.deck_limit }, effect: authored::card_6092::RULES.checked_effect(), triggers: authored::card_6092::RULES.triggers, activated: authored::card_6092::RULES.activated, enters: authored::card_6092::RULES.enters, entry: authored::card_6092::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6092::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Elesh Norn", oracle_id: Some("650ed75c-20b0-45b8-a4d4-813e0369aaf1"), mana_cost: "{2}{W}{W}", type_line: "Legendary Creature — Phyrexian Praetor", oracle_keywords: &["Vigilance", "Transform"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6093::RULES.keywords, deck_limit: authored::card_6093::RULES.deck_limit }, effect: authored::card_6093::RULES.checked_effect(), triggers: authored::card_6093::RULES.triggers, activated: authored::card_6093::RULES.activated, enters: authored::card_6093::RULES.enters, entry: authored::card_6093::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6093::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Enduring Bondwarden", oracle_id: Some("c17d4818-5825-4bff-8fc5-5fd740cc0c70"), mana_cost: "{W}", type_line: "Creature — Human Scout", oracle_keywords: &["Backup"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6094::RULES.keywords, deck_limit: authored::card_6094::RULES.deck_limit }, effect: authored::card_6094::RULES.checked_effect(), triggers: authored::card_6094::RULES.triggers, activated: authored::card_6094::RULES.activated, enters: authored::card_6094::RULES.enters, entry: authored::card_6094::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6094::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Golden-Scale Aeronaut", oracle_id: Some("d388080d-5ad4-4e27-b361-340f410423a7"), mana_cost: "{4}{W}", type_line: "Creature — Dwarf Pilot", oracle_keywords: &["Flying", "Backup"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6095::RULES.keywords, deck_limit: authored::card_6095::RULES.deck_limit }, effect: authored::card_6095::RULES.checked_effect(), triggers: authored::card_6095::RULES.triggers, activated: authored::card_6095::RULES.activated, enters: authored::card_6095::RULES.enters, entry: authored::card_6095::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_6095::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Guardian of Ghirapur", oracle_id: Some("2553ab57-ceb6-4654-a59d-bc61735da908"), mana_cost: "{2}{W}", type_line: "Creature — Angel", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6096::RULES.keywords, deck_limit: authored::card_6096::RULES.deck_limit }, effect: authored::card_6096::RULES.checked_effect(), triggers: authored::card_6096::RULES.triggers, activated: authored::card_6096::RULES.activated, enters: authored::card_6096::RULES.enters, entry: authored::card_6096::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6096::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Heliod, the Radiant Dawn", oracle_id: Some("c27c6ba9-8d72-4101-b3a5-1e8d81755568"), mana_cost: "{2}{W}{W}", type_line: "Legendary Enchantment Creature — God", oracle_keywords: &["Transform"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6097::RULES.keywords, deck_limit: authored::card_6097::RULES.deck_limit }, effect: authored::card_6097::RULES.checked_effect(), triggers: authored::card_6097::RULES.triggers, activated: authored::card_6097::RULES.activated, enters: authored::card_6097::RULES.enters, entry: authored::card_6097::RULES.entry, kind: 33, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6097::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Infected Defector", oracle_id: Some("cff8dd65-e531-4496-aa49-e8d4350b9620"), mana_cost: "{4}{W}", type_line: "Creature — Phyrexian Knight", oracle_keywords: &["Incubate", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6098::RULES.keywords, deck_limit: authored::card_6098::RULES.deck_limit }, effect: authored::card_6098::RULES.checked_effect(), triggers: authored::card_6098::RULES.triggers, activated: authored::card_6098::RULES.activated, enters: authored::card_6098::RULES.enters, entry: authored::card_6098::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_6098::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Inspired Charge", oracle_id: Some("d465a3d6-5830-456c-8e7a-908b464db846"), mana_cost: "{2}{W}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6099::RULES.keywords, deck_limit: authored::card_6099::RULES.deck_limit }, effect: authored::card_6099::RULES.checked_effect(), triggers: authored::card_6099::RULES.triggers, activated: authored::card_6099::RULES.activated, enters: authored::card_6099::RULES.enters, entry: authored::card_6099::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6099::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Belenon", oracle_id: Some("e462e78d-2d26-4a2d-8d8f-5f31abe5c924"), mana_cost: "{2}{W}", type_line: "Battle — Siege", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6100::RULES.keywords, deck_limit: authored::card_6100::RULES.deck_limit }, effect: authored::card_6100::RULES.checked_effect(), triggers: authored::card_6100::RULES.triggers, activated: authored::card_6100::RULES.activated, enters: authored::card_6100::RULES.enters, entry: authored::card_6100::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6100::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Dominaria", oracle_id: Some("dcbd8b15-e5fd-4f0d-ba2d-06f018b64fb3"), mana_cost: "{2}{W}", type_line: "Battle — Siege", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6101::RULES.keywords, deck_limit: authored::card_6101::RULES.deck_limit }, effect: authored::card_6101::RULES.checked_effect(), triggers: authored::card_6101::RULES.triggers, activated: authored::card_6101::RULES.activated, enters: authored::card_6101::RULES.enters, entry: authored::card_6101::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6101::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Gobakhan", oracle_id: Some("86c32a56-3272-4738-b0b3-a8aa49a17ce4"), mana_cost: "{1}{W}", type_line: "Battle — Siege", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6102::RULES.keywords, deck_limit: authored::card_6102::RULES.deck_limit }, effect: authored::card_6102::RULES.checked_effect(), triggers: authored::card_6102::RULES.triggers, activated: authored::card_6102::RULES.activated, enters: authored::card_6102::RULES.enters, entry: authored::card_6102::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6102::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Theros", oracle_id: Some("ba5f7f37-352a-4b9c-b648-0ba5c8d842fc"), mana_cost: "{2}{W}", type_line: "Battle — Siege", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6103::RULES.keywords, deck_limit: authored::card_6103::RULES.deck_limit }, effect: authored::card_6103::RULES.checked_effect(), triggers: authored::card_6103::RULES.triggers, activated: authored::card_6103::RULES.activated, enters: authored::card_6103::RULES.enters, entry: authored::card_6103::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6103::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kithkin Billyrider", oracle_id: Some("142d2063-d692-42a6-b828-42d998914589"), mana_cost: "{2}{W}", type_line: "Creature — Kithkin Knight", oracle_keywords: &["Double strike"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6104::RULES.keywords, deck_limit: authored::card_6104::RULES.deck_limit }, effect: authored::card_6104::RULES.checked_effect(), triggers: authored::card_6104::RULES.triggers, activated: authored::card_6104::RULES.activated, enters: authored::card_6104::RULES.enters, entry: authored::card_6104::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6104::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Knight of the New Coalition", oracle_id: Some("30ab812f-a055-4c68-ad81-9dd23e38827f"), mana_cost: "{3}{W}", type_line: "Creature — Human Knight", oracle_keywords: &["Vigilance"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6105::RULES.keywords, deck_limit: authored::card_6105::RULES.deck_limit }, effect: authored::card_6105::RULES.checked_effect(), triggers: authored::card_6105::RULES.triggers, activated: authored::card_6105::RULES.activated, enters: authored::card_6105::RULES.enters, entry: authored::card_6105::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6105::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Knight-Errant of Eos", oracle_id: Some("4bd20d79-0861-494a-a8f2-f6ddb5088004"), mana_cost: "{4}{W}", type_line: "Creature — Human Knight", oracle_keywords: &["Convoke"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6106::RULES.keywords, deck_limit: authored::card_6106::RULES.deck_limit }, effect: authored::card_6106::RULES.checked_effect(), triggers: authored::card_6106::RULES.triggers, activated: authored::card_6106::RULES.activated, enters: authored::card_6106::RULES.enters, entry: authored::card_6106::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_6106::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kor Halberd", oracle_id: Some("450e84c7-afbe-4b30-a3e9-1dff968a5200"), mana_cost: "{W}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6107::RULES.keywords, deck_limit: authored::card_6107::RULES.deck_limit }, effect: authored::card_6107::RULES.checked_effect(), triggers: authored::card_6107::RULES.triggers, activated: authored::card_6107::RULES.activated, enters: authored::card_6107::RULES.enters, entry: authored::card_6107::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6107::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Monastery Mentor", oracle_id: Some("3979067a-9c68-443d-a85f-d9f07be880b9"), mana_cost: "{2}{W}", type_line: "Creature — Human Monk", oracle_keywords: &["Prowess"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6108::RULES.keywords, deck_limit: authored::card_6108::RULES.deck_limit }, effect: authored::card_6108::RULES.checked_effect(), triggers: authored::card_6108::RULES.triggers, activated: authored::card_6108::RULES.activated, enters: authored::card_6108::RULES.enters, entry: authored::card_6108::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6108::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Norn's Inquisitor", oracle_id: Some("89a59a6d-e9d4-405c-8518-4da86dae30d1"), mana_cost: "{1}{W}", type_line: "Creature — Phyrexian Knight", oracle_keywords: &["Incubate", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6109::RULES.keywords, deck_limit: authored::card_6109::RULES.deck_limit }, effect: authored::card_6109::RULES.checked_effect(), triggers: authored::card_6109::RULES.triggers, activated: authored::card_6109::RULES.activated, enters: authored::card_6109::RULES.enters, entry: authored::card_6109::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6109::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Phyrexian Awakening", oracle_id: Some("0566ab5d-c804-4ac0-add2-87fc352b4c7e"), mana_cost: "{2}{W}", type_line: "Enchantment", oracle_keywords: &["Incubate", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6110::RULES.keywords, deck_limit: authored::card_6110::RULES.deck_limit }, effect: authored::card_6110::RULES.checked_effect(), triggers: authored::card_6110::RULES.triggers, activated: authored::card_6110::RULES.activated, enters: authored::card_6110::RULES.enters, entry: authored::card_6110::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6110::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Phyrexian Censor", oracle_id: Some("4c77de57-29fd-45ba-b2c7-eef231c6b7c7"), mana_cost: "{2}{W}", type_line: "Creature — Phyrexian Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6111::RULES.keywords, deck_limit: authored::card_6111::RULES.deck_limit }, effect: authored::card_6111::RULES.checked_effect(), triggers: authored::card_6111::RULES.triggers, activated: authored::card_6111::RULES.activated, enters: authored::card_6111::RULES.enters, entry: authored::card_6111::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6111::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Progenitor Exarch", oracle_id: Some("4052f710-6ba7-406f-8fb7-653a684a80e0"), mana_cost: "{X}{X}{W}", type_line: "Creature — Phyrexian Cat Cleric", oracle_keywords: &["Incubate", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6112::RULES.keywords, deck_limit: authored::card_6112::RULES.deck_limit }, effect: authored::card_6112::RULES.checked_effect(), triggers: authored::card_6112::RULES.triggers, activated: authored::card_6112::RULES.activated, enters: authored::card_6112::RULES.enters, entry: authored::card_6112::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6112::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Realmbreaker's Grasp", oracle_id: Some("f2baa0b9-ab0b-4ae9-b5f0-d5b3fcd9cf37"), mana_cost: "{1}{W}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6113::RULES.keywords, deck_limit: authored::card_6113::RULES.deck_limit }, effect: authored::card_6113::RULES.checked_effect(), triggers: authored::card_6113::RULES.triggers, activated: authored::card_6113::RULES.activated, enters: authored::card_6113::RULES.enters, entry: authored::card_6113::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6113::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Scrollshift", oracle_id: Some("9f762b9f-7525-4ff8-bc1d-fbab66fd4013"), mana_cost: "{2}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6114::RULES.keywords, deck_limit: authored::card_6114::RULES.deck_limit }, effect: authored::card_6114::RULES.checked_effect(), triggers: authored::card_6114::RULES.triggers, activated: authored::card_6114::RULES.activated, enters: authored::card_6114::RULES.enters, entry: authored::card_6114::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6114::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Seal from Existence", oracle_id: Some("72c4c682-df97-4408-997b-e849f54aba39"), mana_cost: "{1}{W}{W}", type_line: "Enchantment", oracle_keywords: &["Ward"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6115::RULES.keywords, deck_limit: authored::card_6115::RULES.deck_limit }, effect: authored::card_6115::RULES.checked_effect(), triggers: authored::card_6115::RULES.triggers, activated: authored::card_6115::RULES.activated, enters: authored::card_6115::RULES.enters, entry: authored::card_6115::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6115::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Seraph of New Capenna", oracle_id: Some("08574d1b-4b76-42dd-884b-29c5a61cfdda"), mana_cost: "{2}{W}", type_line: "Creature — Angel Soldier", oracle_keywords: &["Flying", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6116::RULES.keywords, deck_limit: authored::card_6116::RULES.deck_limit }, effect: authored::card_6116::RULES.checked_effect(), triggers: authored::card_6116::RULES.triggers, activated: authored::card_6116::RULES.activated, enters: authored::card_6116::RULES.enters, entry: authored::card_6116::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6116::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sigiled Sentinel", oracle_id: Some("79c90a68-1c31-4e16-be53-1304132da80f"), mana_cost: "{2}{W}", type_line: "Creature — Human Knight", oracle_keywords: &["Vigilance", "Backup"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6117::RULES.keywords, deck_limit: authored::card_6117::RULES.deck_limit }, effect: authored::card_6117::RULES.checked_effect(), triggers: authored::card_6117::RULES.triggers, activated: authored::card_6117::RULES.activated, enters: authored::card_6117::RULES.enters, entry: authored::card_6117::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6117::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sun-Blessed Guardian", oracle_id: Some("0b34581e-66df-4e2f-91fb-dddba632d203"), mana_cost: "{1}{W}", type_line: "Creature — Human Cleric", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6118::RULES.keywords, deck_limit: authored::card_6118::RULES.deck_limit }, effect: authored::card_6118::RULES.checked_effect(), triggers: authored::card_6118::RULES.triggers, activated: authored::card_6118::RULES.activated, enters: authored::card_6118::RULES.enters, entry: authored::card_6118::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6118::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sunder the Gateway", oracle_id: Some("88d49309-e7d7-486d-8696-cd66bec2fe33"), mana_cost: "{1}{W}", type_line: "Sorcery", oracle_keywords: &["Incubate", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6119::RULES.keywords, deck_limit: authored::card_6119::RULES.deck_limit }, effect: authored::card_6119::RULES.checked_effect(), triggers: authored::card_6119::RULES.triggers, activated: authored::card_6119::RULES.activated, enters: authored::card_6119::RULES.enters, entry: authored::card_6119::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6119::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sunfall", oracle_id: Some("fb3f5097-0da0-458c-8508-60823567e2da"), mana_cost: "{3}{W}{W}", type_line: "Sorcery", oracle_keywords: &["Incubate", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6120::RULES.keywords, deck_limit: authored::card_6120::RULES.deck_limit }, effect: authored::card_6120::RULES.checked_effect(), triggers: authored::card_6120::RULES.triggers, activated: authored::card_6120::RULES.activated, enters: authored::card_6120::RULES.enters, entry: authored::card_6120::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6120::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Surge of Salvation", oracle_id: Some("b9a62c6b-5848-44b1-932b-8d5de2560976"), mana_cost: "{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6121::RULES.keywords, deck_limit: authored::card_6121::RULES.deck_limit }, effect: authored::card_6121::RULES.checked_effect(), triggers: authored::card_6121::RULES.triggers, activated: authored::card_6121::RULES.activated, enters: authored::card_6121::RULES.enters, entry: authored::card_6121::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6121::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Swordsworn Cavalier", oracle_id: Some("18aa69d5-9611-49fe-8aa4-7b91d5980dbc"), mana_cost: "{1}{W}", type_line: "Creature — Human Knight", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6122::RULES.keywords, deck_limit: authored::card_6122::RULES.deck_limit }, effect: authored::card_6122::RULES.checked_effect(), triggers: authored::card_6122::RULES.triggers, activated: authored::card_6122::RULES.activated, enters: authored::card_6122::RULES.enters, entry: authored::card_6122::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6122::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tarkir Duneshaper", oracle_id: Some("c554ae68-0201-4958-aa63-8159911acb50"), mana_cost: "{W}", type_line: "Creature — Dog Warrior", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6123::RULES.keywords, deck_limit: authored::card_6123::RULES.deck_limit }, effect: authored::card_6123::RULES.checked_effect(), triggers: authored::card_6123::RULES.triggers, activated: authored::card_6123::RULES.activated, enters: authored::card_6123::RULES.enters, entry: authored::card_6123::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6123::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tiller of Flesh", oracle_id: Some("b6d2f392-5637-49ec-b6cb-603edd89e788"), mana_cost: "{3}{W}", type_line: "Creature — Phyrexian Knight", oracle_keywords: &["Incubate", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6124::RULES.keywords, deck_limit: authored::card_6124::RULES.deck_limit }, effect: authored::card_6124::RULES.checked_effect(), triggers: authored::card_6124::RULES.triggers, activated: authored::card_6124::RULES.activated, enters: authored::card_6124::RULES.enters, entry: authored::card_6124::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6124::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Zhalfirin Lancer", oracle_id: Some("5adcd0cb-9305-4e77-a117-31e9dca5c96d"), mana_cost: "{2}{W}", type_line: "Creature — Human Knight", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6125::RULES.keywords, deck_limit: authored::card_6125::RULES.deck_limit }, effect: authored::card_6125::RULES.checked_effect(), triggers: authored::card_6125::RULES.triggers, activated: authored::card_6125::RULES.activated, enters: authored::card_6125::RULES.enters, entry: authored::card_6125::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6125::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Artistic Refusal", oracle_id: Some("ff192482-3808-4291-a31e-3dfaeb49cda2"), mana_cost: "{4}{U}{U}", type_line: "Instant", oracle_keywords: &["Convoke"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6126::RULES.keywords, deck_limit: authored::card_6126::RULES.deck_limit }, effect: authored::card_6126::RULES.checked_effect(), triggers: authored::card_6126::RULES.triggers, activated: authored::card_6126::RULES.activated, enters: authored::card_6126::RULES.enters, entry: authored::card_6126::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_6126::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Assimilate Essence", oracle_id: Some("a24d3d60-2bd7-40cb-8002-b092943f61fe"), mana_cost: "{1}{U}", type_line: "Instant", oracle_keywords: &["Incubate", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6127::RULES.keywords, deck_limit: authored::card_6127::RULES.deck_limit }, effect: authored::card_6127::RULES.checked_effect(), triggers: authored::card_6127::RULES.triggers, activated: authored::card_6127::RULES.activated, enters: authored::card_6127::RULES.enters, entry: authored::card_6127::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6127::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Astral Wingspan", oracle_id: Some("a054b6ed-f6ca-4436-a433-89771ffdd2d6"), mana_cost: "{4}{U}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant", "Convoke"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6128::RULES.keywords, deck_limit: authored::card_6128::RULES.deck_limit }, effect: authored::card_6128::RULES.checked_effect(), triggers: authored::card_6128::RULES.triggers, activated: authored::card_6128::RULES.activated, enters: authored::card_6128::RULES.enters, entry: authored::card_6128::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_6128::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Captive Weird", oracle_id: Some("ac5487ba-6d6e-47ee-ae29-776e186789cc"), mana_cost: "{U}", type_line: "Creature — Weird", oracle_keywords: &["Transform", "Defender"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6129::RULES.keywords, deck_limit: authored::card_6129::RULES.deck_limit }, effect: authored::card_6129::RULES.checked_effect(), triggers: authored::card_6129::RULES.triggers, activated: authored::card_6129::RULES.activated, enters: authored::card_6129::RULES.enters, entry: authored::card_6129::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6129::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Change the Equation", oracle_id: Some("aba7e9e2-8df8-454e-a332-9abae1d95b6f"), mana_cost: "{1}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6130::RULES.keywords, deck_limit: authored::card_6130::RULES.deck_limit }, effect: authored::card_6130::RULES.checked_effect(), triggers: authored::card_6130::RULES.triggers, activated: authored::card_6130::RULES.activated, enters: authored::card_6130::RULES.enters, entry: authored::card_6130::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6130::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Chrome Host Seedshark", oracle_id: Some("837c5d0e-0a33-4f9d-ae25-68a687bdf640"), mana_cost: "{2}{U}", type_line: "Creature — Phyrexian Shark", oracle_keywords: &["Flying", "Incubate", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6131::RULES.keywords, deck_limit: authored::card_6131::RULES.deck_limit }, effect: authored::card_6131::RULES.checked_effect(), triggers: authored::card_6131::RULES.triggers, activated: authored::card_6131::RULES.activated, enters: authored::card_6131::RULES.enters, entry: authored::card_6131::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6131::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Complete the Circuit", oracle_id: Some("402506fa-6bd5-4814-8353-90c148dd576c"), mana_cost: "{5}{U}", type_line: "Instant", oracle_keywords: &["Convoke"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6132::RULES.keywords, deck_limit: authored::card_6132::RULES.deck_limit }, effect: authored::card_6132::RULES.checked_effect(), triggers: authored::card_6132::RULES.triggers, activated: authored::card_6132::RULES.activated, enters: authored::card_6132::RULES.enters, entry: authored::card_6132::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_6132::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Corruption of Towashi", oracle_id: Some("242c39b4-5ef0-469a-a852-738f79d93bd6"), mana_cost: "{4}{U}", type_line: "Enchantment", oracle_keywords: &["Incubate", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6133::RULES.keywords, deck_limit: authored::card_6133::RULES.deck_limit }, effect: authored::card_6133::RULES.checked_effect(), triggers: authored::card_6133::RULES.triggers, activated: authored::card_6133::RULES.activated, enters: authored::card_6133::RULES.enters, entry: authored::card_6133::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_6133::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Disturbing Conversion", oracle_id: Some("adde6737-516c-4d6f-9363-388ad37d4114"), mana_cost: "{1}{U}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant", "Flash", "Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6134::RULES.keywords, deck_limit: authored::card_6134::RULES.deck_limit }, effect: authored::card_6134::RULES.checked_effect(), triggers: authored::card_6134::RULES.triggers, activated: authored::card_6134::RULES.activated, enters: authored::card_6134::RULES.enters, entry: authored::card_6134::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6134::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ephara's Dispersal", oracle_id: Some("1e0bb57a-f5c7-45e9-b5b9-5bb3ec930108"), mana_cost: "{2}{U}", type_line: "Instant", oracle_keywords: &["Surveil"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6135::RULES.keywords, deck_limit: authored::card_6135::RULES.deck_limit }, effect: authored::card_6135::RULES.checked_effect(), triggers: authored::card_6135::RULES.triggers, activated: authored::card_6135::RULES.activated, enters: authored::card_6135::RULES.enters, entry: authored::card_6135::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6135::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Expedition Lookout", oracle_id: Some("f8ad2f88-72ae-4e47-beb5-25a6dacc709b"), mana_cost: "{1}{U}", type_line: "Creature — Merfolk Rogue", oracle_keywords: &["Defender"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6136::RULES.keywords, deck_limit: authored::card_6136::RULES.deck_limit }, effect: authored::card_6136::RULES.checked_effect(), triggers: authored::card_6136::RULES.triggers, activated: authored::card_6136::RULES.activated, enters: authored::card_6136::RULES.enters, entry: authored::card_6136::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6136::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Eyes of Gitaxias", oracle_id: Some("7ef6ca6e-a8b8-4ea6-b13d-a08eb847c12d"), mana_cost: "{2}{U}", type_line: "Sorcery", oracle_keywords: &["Incubate", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6137::RULES.keywords, deck_limit: authored::card_6137::RULES.deck_limit }, effect: authored::card_6137::RULES.checked_effect(), triggers: authored::card_6137::RULES.triggers, activated: authored::card_6137::RULES.activated, enters: authored::card_6137::RULES.enters, entry: authored::card_6137::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6137::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Faerie Mastermind", oracle_id: Some("a984db23-40ea-428d-829f-e944267280f8"), mana_cost: "{1}{U}", type_line: "Creature — Faerie Rogue", oracle_keywords: &["Flying", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6138::RULES.keywords, deck_limit: authored::card_6138::RULES.deck_limit }, effect: authored::card_6138::RULES.checked_effect(), triggers: authored::card_6138::RULES.triggers, activated: authored::card_6138::RULES.activated, enters: authored::card_6138::RULES.enters, entry: authored::card_6138::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6138::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Furtive Analyst", oracle_id: Some("e5c6bbee-5e6c-4a59-bc5d-285c5f5cf228"), mana_cost: "{2}{U}", type_line: "Creature — Human Wizard", oracle_keywords: &["Vigilance"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6139::RULES.keywords, deck_limit: authored::card_6139::RULES.deck_limit }, effect: authored::card_6139::RULES.checked_effect(), triggers: authored::card_6139::RULES.triggers, activated: authored::card_6139::RULES.activated, enters: authored::card_6139::RULES.enters, entry: authored::card_6139::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6139::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Halo-Charged Skaab", oracle_id: Some("d7dcd1a3-3163-4e26-94e8-f4072e477e6a"), mana_cost: "{4}{U}", type_line: "Creature — Zombie", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6140::RULES.keywords, deck_limit: authored::card_6140::RULES.deck_limit }, effect: authored::card_6140::RULES.checked_effect(), triggers: authored::card_6140::RULES.triggers, activated: authored::card_6140::RULES.activated, enters: authored::card_6140::RULES.enters, entry: authored::card_6140::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_6140::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Arcavios", oracle_id: Some("9794e31f-e73d-4aa0-a421-dc496080c987"), mana_cost: "{3}{U}{U}", type_line: "Battle — Siege", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6141::RULES.keywords, deck_limit: authored::card_6141::RULES.deck_limit }, effect: authored::card_6141::RULES.checked_effect(), triggers: authored::card_6141::RULES.triggers, activated: authored::card_6141::RULES.activated, enters: authored::card_6141::RULES.enters, entry: authored::card_6141::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6141::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Kamigawa", oracle_id: Some("462fa2a4-651b-4fc1-b73b-1bd4508c8f75"), mana_cost: "{3}{U}", type_line: "Battle — Siege", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6142::RULES.keywords, deck_limit: authored::card_6142::RULES.deck_limit }, effect: authored::card_6142::RULES.checked_effect(), triggers: authored::card_6142::RULES.triggers, activated: authored::card_6142::RULES.activated, enters: authored::card_6142::RULES.enters, entry: authored::card_6142::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6142::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Segovia", oracle_id: Some("7b3c0d89-55ed-43d7-a00a-7b060857ec4e"), mana_cost: "{2}{U}", type_line: "Battle — Siege", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6143::RULES.keywords, deck_limit: authored::card_6143::RULES.deck_limit }, effect: authored::card_6143::RULES.checked_effect(), triggers: authored::card_6143::RULES.triggers, activated: authored::card_6143::RULES.activated, enters: authored::card_6143::RULES.enters, entry: authored::card_6143::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6143::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Vryn", oracle_id: Some("73c7fdb3-4742-4d08-8658-daa4435c49b1"), mana_cost: "{3}{U}", type_line: "Battle — Siege", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6144::RULES.keywords, deck_limit: authored::card_6144::RULES.deck_limit }, effect: authored::card_6144::RULES.checked_effect(), triggers: authored::card_6144::RULES.triggers, activated: authored::card_6144::RULES.activated, enters: authored::card_6144::RULES.enters, entry: authored::card_6144::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6144::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Jin-Gitaxias", oracle_id: Some("b70c3adb-64ba-49ea-bcf6-6406a58cb453"), mana_cost: "{3}{U}{U}", type_line: "Legendary Creature — Phyrexian Praetor", oracle_keywords: &["Transform", "Ward"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6145::RULES.keywords, deck_limit: authored::card_6145::RULES.deck_limit }, effect: authored::card_6145::RULES.checked_effect(), triggers: authored::card_6145::RULES.triggers, activated: authored::card_6145::RULES.activated, enters: authored::card_6145::RULES.enters, entry: authored::card_6145::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6145::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Meeting of Minds", oracle_id: Some("3b91dc3e-46ef-4a68-829f-ef7d79598cf7"), mana_cost: "{3}{U}", type_line: "Instant", oracle_keywords: &["Convoke"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6146::RULES.keywords, deck_limit: authored::card_6146::RULES.deck_limit }, effect: authored::card_6146::RULES.checked_effect(), triggers: authored::card_6146::RULES.triggers, activated: authored::card_6146::RULES.activated, enters: authored::card_6146::RULES.enters, entry: authored::card_6146::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6146::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Moment of Truth", oracle_id: Some("ef61fb5c-2ea6-4f82-92c5-c4713dee45fa"), mana_cost: "{1}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6147::RULES.keywords, deck_limit: authored::card_6147::RULES.deck_limit }, effect: authored::card_6147::RULES.checked_effect(), triggers: authored::card_6147::RULES.triggers, activated: authored::card_6147::RULES.activated, enters: authored::card_6147::RULES.enters, entry: authored::card_6147::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6147::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Oculus Whelp", oracle_id: Some("89ff1b0a-0cf3-455e-a381-1d93ef86a41b"), mana_cost: "{3}{U}", type_line: "Creature — Phyrexian Dragon", oracle_keywords: &["Flying", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6148::RULES.keywords, deck_limit: authored::card_6148::RULES.deck_limit }, effect: authored::card_6148::RULES.checked_effect(), triggers: authored::card_6148::RULES.triggers, activated: authored::card_6148::RULES.activated, enters: authored::card_6148::RULES.enters, entry: authored::card_6148::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6148::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Omen Hawker", oracle_id: Some("215fd0b4-5817-4335-a0ed-1694e44bde41"), mana_cost: "{U}", type_line: "Creature — Octopus Advisor", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6149::RULES.keywords, deck_limit: authored::card_6149::RULES.deck_limit }, effect: authored::card_6149::RULES.checked_effect(), triggers: authored::card_6149::RULES.triggers, activated: authored::card_6149::RULES.activated, enters: authored::card_6149::RULES.enters, entry: authored::card_6149::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6149::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Oracle of Tragedy", oracle_id: Some("f88e1616-a7c7-4122-b626-bfa799cccaa4"), mana_cost: "{1}{U}", type_line: "Creature — Human Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6150::RULES.keywords, deck_limit: authored::card_6150::RULES.deck_limit }, effect: authored::card_6150::RULES.checked_effect(), triggers: authored::card_6150::RULES.triggers, activated: authored::card_6150::RULES.activated, enters: authored::card_6150::RULES.enters, entry: authored::card_6150::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6150::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Order of the Mirror", oracle_id: Some("d849be9d-0447-4f0b-a382-3f4ceb98f9a5"), mana_cost: "{1}{U}", type_line: "Creature — Human Knight", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6151::RULES.keywords, deck_limit: authored::card_6151::RULES.deck_limit }, effect: authored::card_6151::RULES.checked_effect(), triggers: authored::card_6151::RULES.triggers, activated: authored::card_6151::RULES.activated, enters: authored::card_6151::RULES.enters, entry: authored::card_6151::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6151::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Preening Champion", oracle_id: Some("e1c458ca-10f6-4da8-a93d-3adfb86fe97d"), mana_cost: "{2}{U}", type_line: "Creature — Bird Knight", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6152::RULES.keywords, deck_limit: authored::card_6152::RULES.deck_limit }, effect: authored::card_6152::RULES.checked_effect(), triggers: authored::card_6152::RULES.triggers, activated: authored::card_6152::RULES.activated, enters: authored::card_6152::RULES.enters, entry: authored::card_6152::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6152::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Protocol Knight", oracle_id: Some("ac935fad-2fa7-4afc-9db4-3cd30ec4aabd"), mana_cost: "{3}{U}", type_line: "Creature — Human Knight", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6153::RULES.keywords, deck_limit: authored::card_6153::RULES.deck_limit }, effect: authored::card_6153::RULES.checked_effect(), triggers: authored::card_6153::RULES.triggers, activated: authored::card_6153::RULES.activated, enters: authored::card_6153::RULES.enters, entry: authored::card_6153::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6153::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rona, Herald of Invasion", oracle_id: Some("cf5bd3a4-3899-4c25-ad1f-f1778c1d9c60"), mana_cost: "{1}{U}", type_line: "Legendary Creature — Human Wizard", oracle_keywords: &["Transform"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6154::RULES.keywords, deck_limit: authored::card_6154::RULES.deck_limit }, effect: authored::card_6154::RULES.checked_effect(), triggers: authored::card_6154::RULES.triggers, activated: authored::card_6154::RULES.activated, enters: authored::card_6154::RULES.enters, entry: authored::card_6154::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6154::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Saiba Cryptomancer", oracle_id: Some("15f89b06-5025-4c9f-bf51-e25bc5c2dd6b"), mana_cost: "{1}{U}", type_line: "Creature — Moonfolk Ninja", oracle_keywords: &["Backup", "Hexproof", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6155::RULES.keywords, deck_limit: authored::card_6155::RULES.deck_limit }, effect: authored::card_6155::RULES.checked_effect(), triggers: authored::card_6155::RULES.triggers, activated: authored::card_6155::RULES.activated, enters: authored::card_6155::RULES.enters, entry: authored::card_6155::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6155::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "See Double", oracle_id: Some("144d0817-348c-4171-aa7e-3468b23cf97d"), mana_cost: "{2}{U}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6156::RULES.keywords, deck_limit: authored::card_6156::RULES.deck_limit }, effect: authored::card_6156::RULES.checked_effect(), triggers: authored::card_6156::RULES.triggers, activated: authored::card_6156::RULES.activated, enters: authored::card_6156::RULES.enters, entry: authored::card_6156::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6156::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Skyclave Aerialist", oracle_id: Some("29e96c47-94ad-4740-ba86-66dc2cf9ae2f"), mana_cost: "{1}{U}", type_line: "Creature — Merfolk Scout", oracle_keywords: &["Flying", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6157::RULES.keywords, deck_limit: authored::card_6157::RULES.deck_limit }, effect: authored::card_6157::RULES.checked_effect(), triggers: authored::card_6157::RULES.triggers, activated: authored::card_6157::RULES.activated, enters: authored::card_6157::RULES.enters, entry: authored::card_6157::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6157::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stasis Field", oracle_id: Some("83633ea1-a8d5-4351-9047-625d6905386d"), mana_cost: "{1}{U}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6158::RULES.keywords, deck_limit: authored::card_6158::RULES.deck_limit }, effect: authored::card_6158::RULES.checked_effect(), triggers: authored::card_6158::RULES.triggers, activated: authored::card_6158::RULES.activated, enters: authored::card_6158::RULES.enters, entry: authored::card_6158::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6158::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thunderhead Squadron", oracle_id: Some("d74d6f6a-aff0-4a36-9a99-8b2281f5e29d"), mana_cost: "{5}{U}", type_line: "Creature — Human Knight", oracle_keywords: &["Flying", "Convoke"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6159::RULES.keywords, deck_limit: authored::card_6159::RULES.deck_limit }, effect: authored::card_6159::RULES.checked_effect(), triggers: authored::card_6159::RULES.triggers, activated: authored::card_6159::RULES.activated, enters: authored::card_6159::RULES.enters, entry: authored::card_6159::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_6159::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tidal Terror", oracle_id: Some("e7866ce6-d507-4221-bb19-d3e6fd7b57d8"), mana_cost: "{4}{U}{U}", type_line: "Creature — Octopus", oracle_keywords: &["Islandcycling", "Landcycling", "Typecycling", "Cycling"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6160::RULES.keywords, deck_limit: authored::card_6160::RULES.deck_limit }, effect: authored::card_6160::RULES.checked_effect(), triggers: authored::card_6160::RULES.triggers, activated: authored::card_6160::RULES.activated, enters: authored::card_6160::RULES.enters, entry: authored::card_6160::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_6160::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Transcendent Message", oracle_id: Some("1f7f7765-aeb9-4e47-a6b9-ce823bb29e33"), mana_cost: "{X}{U}{U}{U}{U}", type_line: "Instant", oracle_keywords: &["Convoke"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6161::RULES.keywords, deck_limit: authored::card_6161::RULES.deck_limit }, effect: authored::card_6161::RULES.checked_effect(), triggers: authored::card_6161::RULES.triggers, activated: authored::card_6161::RULES.activated, enters: authored::card_6161::RULES.enters, entry: authored::card_6161::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 4, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6161::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wicked Slumber", oracle_id: Some("5b27b794-580c-472d-b63e-99b271eb115d"), mana_cost: "{3}{U}", type_line: "Instant", oracle_keywords: &["Convoke"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6162::RULES.keywords, deck_limit: authored::card_6162::RULES.deck_limit }, effect: authored::card_6162::RULES.checked_effect(), triggers: authored::card_6162::RULES.triggers, activated: authored::card_6162::RULES.activated, enters: authored::card_6162::RULES.enters, entry: authored::card_6162::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6162::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Xerex Strobe-Knight", oracle_id: Some("2e150f97-5688-4559-94b8-86c33fda28a0"), mana_cost: "{2}{U}", type_line: "Creature — Human Knight", oracle_keywords: &["Flying", "Vigilance"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6163::RULES.keywords, deck_limit: authored::card_6163::RULES.deck_limit }, effect: authored::card_6163::RULES.checked_effect(), triggers: authored::card_6163::RULES.triggers, activated: authored::card_6163::RULES.activated, enters: authored::card_6163::RULES.enters, entry: authored::card_6163::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6163::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Zephyr Singer", oracle_id: Some("1800ae74-0b54-4547-ab8f-ea61418d73e8"), mana_cost: "{2}{U}{U}", type_line: "Creature — Siren Pirate", oracle_keywords: &["Flying", "Vigilance", "Convoke"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6164::RULES.keywords, deck_limit: authored::card_6164::RULES.deck_limit }, effect: authored::card_6164::RULES.checked_effect(), triggers: authored::card_6164::RULES.triggers, activated: authored::card_6164::RULES.activated, enters: authored::card_6164::RULES.enters, entry: authored::card_6164::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6164::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Zhalfirin Shapecraft", oracle_id: Some("cf459f47-e565-4bbb-89e4-ed54da8adae1"), mana_cost: "{1}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6165::RULES.keywords, deck_limit: authored::card_6165::RULES.deck_limit }, effect: authored::card_6165::RULES.checked_effect(), triggers: authored::card_6165::RULES.triggers, activated: authored::card_6165::RULES.activated, enters: authored::card_6165::RULES.enters, entry: authored::card_6165::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6165::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aetherblade Agent", oracle_id: Some("80ecb069-36e2-490d-9f6c-ef553c00e997"), mana_cost: "{1}{B}", type_line: "Creature — Human Rogue", oracle_keywords: &["Transform", "Deathtouch"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6166::RULES.keywords, deck_limit: authored::card_6166::RULES.deck_limit }, effect: authored::card_6166::RULES.checked_effect(), triggers: authored::card_6166::RULES.triggers, activated: authored::card_6166::RULES.activated, enters: authored::card_6166::RULES.enters, entry: authored::card_6166::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_6166::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Archpriest of Shadows", oracle_id: Some("7b03910a-2ca7-40cb-9c71-1c2cc856a287"), mana_cost: "{3}{B}{B}", type_line: "Creature — Human Warlock", oracle_keywords: &["Backup", "Deathtouch"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6167::RULES.keywords, deck_limit: authored::card_6167::RULES.deck_limit }, effect: authored::card_6167::RULES.checked_effect(), triggers: authored::card_6167::RULES.triggers, activated: authored::card_6167::RULES.activated, enters: authored::card_6167::RULES.enters, entry: authored::card_6167::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 3 }, rules: &authored::card_6167::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ayara, Widow of the Realm", oracle_id: Some("f9ef90b9-a2b4-4a5b-92fb-2268ea7d709f"), mana_cost: "{1}{B}{B}", type_line: "Legendary Creature — Elf Noble", oracle_keywords: &["Transform"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6168::RULES.keywords, deck_limit: authored::card_6168::RULES.deck_limit }, effect: authored::card_6168::RULES.checked_effect(), triggers: authored::card_6168::RULES.triggers, activated: authored::card_6168::RULES.activated, enters: authored::card_6168::RULES.enters, entry: authored::card_6168::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 1 }, rules: &authored::card_6168::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bladed Battle-Fan", oracle_id: Some("c4614b6c-5e77-465f-996f-504121ea8eff"), mana_cost: "{1}{B}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6169::RULES.keywords, deck_limit: authored::card_6169::RULES.deck_limit }, effect: authored::card_6169::RULES.checked_effect(), triggers: authored::card_6169::RULES.triggers, activated: authored::card_6169::RULES.activated, enters: authored::card_6169::RULES.enters, entry: authored::card_6169::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_6169::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Blightreaper Thallid", oracle_id: Some("ea405cb4-a21b-4a26-98f3-251e65ea2aef"), mana_cost: "{1}{B}", type_line: "Creature — Fungus", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6170::RULES.keywords, deck_limit: authored::card_6170::RULES.deck_limit }, effect: authored::card_6170::RULES.checked_effect(), triggers: authored::card_6170::RULES.triggers, activated: authored::card_6170::RULES.activated, enters: authored::card_6170::RULES.enters, entry: authored::card_6170::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_6170::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bloated Processor", oracle_id: Some("d1a26310-8c14-424b-8a7f-36793769c2a7"), mana_cost: "{2}{B}", type_line: "Creature — Phyrexian", oracle_keywords: &["Incubate", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6171::RULES.keywords, deck_limit: authored::card_6171::RULES.deck_limit }, effect: authored::card_6171::RULES.checked_effect(), triggers: authored::card_6171::RULES.triggers, activated: authored::card_6171::RULES.activated, enters: authored::card_6171::RULES.enters, entry: authored::card_6171::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_6171::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Breach the Multiverse", oracle_id: Some("ebbd5b9c-07ff-4b42-81c2-ba09539f3a42"), mana_cost: "{5}{B}{B}", type_line: "Sorcery", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6172::RULES.keywords, deck_limit: authored::card_6172::RULES.deck_limit }, effect: authored::card_6172::RULES.checked_effect(), triggers: authored::card_6172::RULES.triggers, activated: authored::card_6172::RULES.activated, enters: authored::card_6172::RULES.enters, entry: authored::card_6172::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 5 }, rules: &authored::card_6172::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Collective Nightmare", oracle_id: Some("fa7b7db2-c830-405c-a5e6-e5431d573ed3"), mana_cost: "{2}{B}", type_line: "Instant", oracle_keywords: &["Convoke"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6173::RULES.keywords, deck_limit: authored::card_6173::RULES.deck_limit }, effect: authored::card_6173::RULES.checked_effect(), triggers: authored::card_6173::RULES.triggers, activated: authored::card_6173::RULES.activated, enters: authored::card_6173::RULES.enters, entry: authored::card_6173::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_6173::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Compleated Huntmaster", oracle_id: Some("65b8bb9b-91f9-44e2-aa6e-e82e3760a4d9"), mana_cost: "{2}{B}", type_line: "Creature — Phyrexian Elf Warrior", oracle_keywords: &["Incubate", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6174::RULES.keywords, deck_limit: authored::card_6174::RULES.deck_limit }, effect: authored::card_6174::RULES.checked_effect(), triggers: authored::card_6174::RULES.triggers, activated: authored::card_6174::RULES.activated, enters: authored::card_6174::RULES.enters, entry: authored::card_6174::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_6174::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Consuming Aetherborn", oracle_id: Some("4d472308-5bc7-4a3c-81b5-0a757f00d9e2"), mana_cost: "{3}{B}", type_line: "Creature — Aetherborn Vampire", oracle_keywords: &["Lifelink", "Backup"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6175::RULES.keywords, deck_limit: authored::card_6175::RULES.deck_limit }, effect: authored::card_6175::RULES.checked_effect(), triggers: authored::card_6175::RULES.triggers, activated: authored::card_6175::RULES.activated, enters: authored::card_6175::RULES.enters, entry: authored::card_6175::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_6175::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deadly Derision", oracle_id: Some("4b74d2d9-d75b-496e-bbb4-2b95b3d3ba55"), mana_cost: "{2}{B}{B}", type_line: "Instant", oracle_keywords: &["Treasure"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6176::RULES.keywords, deck_limit: authored::card_6176::RULES.deck_limit }, effect: authored::card_6176::RULES.checked_effect(), triggers: authored::card_6176::RULES.triggers, activated: authored::card_6176::RULES.activated, enters: authored::card_6176::RULES.enters, entry: authored::card_6176::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 2 }, rules: &authored::card_6176::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dreg Recycler", oracle_id: Some("556c4dad-002e-41a8-8ba3-8b4eda70232f"), mana_cost: "{1}{B}", type_line: "Creature — Phyrexian Beast", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6177::RULES.keywords, deck_limit: authored::card_6177::RULES.deck_limit }, effect: authored::card_6177::RULES.checked_effect(), triggers: authored::card_6177::RULES.triggers, activated: authored::card_6177::RULES.activated, enters: authored::card_6177::RULES.enters, entry: authored::card_6177::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_6177::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Etched Familiar", oracle_id: Some("e2bc064e-4739-4eb1-ba44-1fd92b2829d7"), mana_cost: "{2}{B}", type_line: "Artifact Creature — Phyrexian Fox", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6178::RULES.keywords, deck_limit: authored::card_6178::RULES.deck_limit }, effect: authored::card_6178::RULES.checked_effect(), triggers: authored::card_6178::RULES.triggers, activated: authored::card_6178::RULES.activated, enters: authored::card_6178::RULES.enters, entry: authored::card_6178::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_6178::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Etched Host Doombringer", oracle_id: Some("85c799e9-74d5-459e-b168-b95ed78cd4e9"), mana_cost: "{4}{B}", type_line: "Creature — Phyrexian Demon", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6179::RULES.keywords, deck_limit: authored::card_6179::RULES.deck_limit }, effect: authored::card_6179::RULES.checked_effect(), triggers: authored::card_6179::RULES.triggers, activated: authored::card_6179::RULES.activated, enters: authored::card_6179::RULES.enters, entry: authored::card_6179::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_6179::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Failed Conversion", oracle_id: Some("e0930791-72b0-4d8b-b242-7b4094fed14e"), mana_cost: "{4}{B}", type_line: "Enchantment — Aura", oracle_keywords: &["Surveil", "Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6180::RULES.keywords, deck_limit: authored::card_6180::RULES.deck_limit }, effect: authored::card_6180::RULES.checked_effect(), triggers: authored::card_6180::RULES.triggers, activated: authored::card_6180::RULES.activated, enters: authored::card_6180::RULES.enters, entry: authored::card_6180::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_6180::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Final Flourish", oracle_id: Some("63a85361-56bc-4209-aea8-b49319bc7b92"), mana_cost: "{1}{B}", type_line: "Instant", oracle_keywords: &["Kicker"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6181::RULES.keywords, deck_limit: authored::card_6181::RULES.deck_limit }, effect: authored::card_6181::RULES.checked_effect(), triggers: authored::card_6181::RULES.triggers, activated: authored::card_6181::RULES.activated, enters: authored::card_6181::RULES.enters, entry: authored::card_6181::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_6181::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Flitting Guerrilla", oracle_id: Some("24dbddad-998b-4755-b356-4c8aca3592b1"), mana_cost: "{2}{B}", type_line: "Creature — Faerie Rogue", oracle_keywords: &["Flying", "Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6182::RULES.keywords, deck_limit: authored::card_6182::RULES.deck_limit }, effect: authored::card_6182::RULES.checked_effect(), triggers: authored::card_6182::RULES.triggers, activated: authored::card_6182::RULES.activated, enters: authored::card_6182::RULES.enters, entry: authored::card_6182::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_6182::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gift of Compleation", oracle_id: Some("c00a13cc-3c2b-473f-801c-3cfcca642ac0"), mana_cost: "{1}{B}", type_line: "Enchantment", oracle_keywords: &["Surveil", "Incubate", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6183::RULES.keywords, deck_limit: authored::card_6183::RULES.deck_limit }, effect: authored::card_6183::RULES.checked_effect(), triggers: authored::card_6183::RULES.triggers, activated: authored::card_6183::RULES.activated, enters: authored::card_6183::RULES.enters, entry: authored::card_6183::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_6183::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Glistening Deluge", oracle_id: Some("706833f7-af50-45bf-8f1d-d3a5a31cf2c8"), mana_cost: "{1}{B}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6184::RULES.keywords, deck_limit: authored::card_6184::RULES.deck_limit }, effect: authored::card_6184::RULES.checked_effect(), triggers: authored::card_6184::RULES.triggers, activated: authored::card_6184::RULES.activated, enters: authored::card_6184::RULES.enters, entry: authored::card_6184::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 1 }, rules: &authored::card_6184::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gloomfang Mauler", oracle_id: Some("5437f560-7f61-4326-be8e-15d74bf4e6ec"), mana_cost: "{5}{B}{B}", type_line: "Creature — Nightmare", oracle_keywords: &["Backup", "Landcycling", "Menace", "Typecycling", "Cycling", "Swampcycling"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6185::RULES.keywords, deck_limit: authored::card_6185::RULES.deck_limit }, effect: authored::card_6185::RULES.checked_effect(), triggers: authored::card_6185::RULES.triggers, activated: authored::card_6185::RULES.activated, enters: authored::card_6185::RULES.enters, entry: authored::card_6185::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 5 }, rules: &authored::card_6185::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Grafted Butcher", oracle_id: Some("6c4a0e3d-c63c-4acf-8386-b51f1ec37463"), mana_cost: "{1}{B}", type_line: "Creature — Phyrexian Samurai", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6186::RULES.keywords, deck_limit: authored::card_6186::RULES.deck_limit }, effect: authored::card_6186::RULES.checked_effect(), triggers: authored::card_6186::RULES.triggers, activated: authored::card_6186::RULES.activated, enters: authored::card_6186::RULES.enters, entry: authored::card_6186::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_6186::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hoarding Broodlord", oracle_id: Some("18e856b5-aab7-4802-8cec-1d44dd95d9f7"), mana_cost: "{5}{B}{B}{B}", type_line: "Creature — Dragon", oracle_keywords: &["Flying", "Convoke"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6187::RULES.keywords, deck_limit: authored::card_6187::RULES.deck_limit }, effect: authored::card_6187::RULES.checked_effect(), triggers: authored::card_6187::RULES.triggers, activated: authored::card_6187::RULES.activated, enters: authored::card_6187::RULES.enters, entry: authored::card_6187::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 3, 0, 0, 0], generic: 5 }, rules: &authored::card_6187::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ichor Drinker", oracle_id: Some("470a8ee9-1870-44d8-8ade-64ec8084b9f7"), mana_cost: "{B}", type_line: "Creature — Phyrexian Vampire", oracle_keywords: &["Lifelink", "Incubate", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6188::RULES.keywords, deck_limit: authored::card_6188::RULES.deck_limit }, effect: authored::card_6188::RULES.checked_effect(), triggers: authored::card_6188::RULES.triggers, activated: authored::card_6188::RULES.activated, enters: authored::card_6188::RULES.enters, entry: authored::card_6188::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_6188::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ichor Shade", oracle_id: Some("083ea8b0-ff2a-406e-90f1-668f33443747"), mana_cost: "{2}{B}", type_line: "Creature — Phyrexian Shade", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6189::RULES.keywords, deck_limit: authored::card_6189::RULES.deck_limit }, effect: authored::card_6189::RULES.checked_effect(), triggers: authored::card_6189::RULES.triggers, activated: authored::card_6189::RULES.activated, enters: authored::card_6189::RULES.enters, entry: authored::card_6189::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_6189::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Eldraine", oracle_id: Some("329fcb1e-7066-46c5-ba27-20ed2b18c1ba"), mana_cost: "{3}{B}", type_line: "Battle — Siege", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6190::RULES.keywords, deck_limit: authored::card_6190::RULES.deck_limit }, effect: authored::card_6190::RULES.checked_effect(), triggers: authored::card_6190::RULES.triggers, activated: authored::card_6190::RULES.activated, enters: authored::card_6190::RULES.enters, entry: authored::card_6190::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_6190::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Fiora", oracle_id: Some("7209f2b6-8851-42ab-bac6-5cf06e211e46"), mana_cost: "{4}{B}{B}", type_line: "Battle — Siege", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6191::RULES.keywords, deck_limit: authored::card_6191::RULES.deck_limit }, effect: authored::card_6191::RULES.checked_effect(), triggers: authored::card_6191::RULES.triggers, activated: authored::card_6191::RULES.activated, enters: authored::card_6191::RULES.enters, entry: authored::card_6191::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 4 }, rules: &authored::card_6191::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Innistrad", oracle_id: Some("a3c1af66-63c8-41ec-a401-a3da1131dc67"), mana_cost: "{2}{B}{B}", type_line: "Battle — Siege", oracle_keywords: &["Transform", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6192::RULES.keywords, deck_limit: authored::card_6192::RULES.deck_limit }, effect: authored::card_6192::RULES.checked_effect(), triggers: authored::card_6192::RULES.triggers, activated: authored::card_6192::RULES.activated, enters: authored::card_6192::RULES.enters, entry: authored::card_6192::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 2 }, rules: &authored::card_6192::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Ulgrotha", oracle_id: Some("f1acb469-9d02-44e6-8c09-8b4157551b2c"), mana_cost: "{4}{B}", type_line: "Battle — Siege", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6193::RULES.keywords, deck_limit: authored::card_6193::RULES.deck_limit }, effect: authored::card_6193::RULES.checked_effect(), triggers: authored::card_6193::RULES.triggers, activated: authored::card_6193::RULES.activated, enters: authored::card_6193::RULES.enters, entry: authored::card_6193::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_6193::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Merciless Repurposing", oracle_id: Some("2e1b5ae6-a29d-4f37-a380-eebee6cdcbd2"), mana_cost: "{4}{B}{B}", type_line: "Instant", oracle_keywords: &["Incubate", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6194::RULES.keywords, deck_limit: authored::card_6194::RULES.deck_limit }, effect: authored::card_6194::RULES.checked_effect(), triggers: authored::card_6194::RULES.triggers, activated: authored::card_6194::RULES.activated, enters: authored::card_6194::RULES.enters, entry: authored::card_6194::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 4 }, rules: &authored::card_6194::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mirrodin Avenged", oracle_id: Some("ec83f398-31af-484d-b6d2-8c7add142260"), mana_cost: "{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6195::RULES.keywords, deck_limit: authored::card_6195::RULES.deck_limit }, effect: authored::card_6195::RULES.checked_effect(), triggers: authored::card_6195::RULES.triggers, activated: authored::card_6195::RULES.activated, enters: authored::card_6195::RULES.enters, entry: authored::card_6195::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_6195::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nezumi Freewheeler", oracle_id: Some("e6fd0c7c-b164-4cf1-8910-0f8e680b2213"), mana_cost: "{3}{B}", type_line: "Creature — Rat Samurai", oracle_keywords: &["Transform", "Menace", "Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6196::RULES.keywords, deck_limit: authored::card_6196::RULES.deck_limit }, effect: authored::card_6196::RULES.checked_effect(), triggers: authored::card_6196::RULES.triggers, activated: authored::card_6196::RULES.activated, enters: authored::card_6196::RULES.enters, entry: authored::card_6196::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_6196::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nezumi Informant", oracle_id: Some("a70ffefb-840c-48c3-a59d-e12306086bb6"), mana_cost: "{1}{B}", type_line: "Creature — Rat Rogue", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6197::RULES.keywords, deck_limit: authored::card_6197::RULES.deck_limit }, effect: authored::card_6197::RULES.checked_effect(), triggers: authored::card_6197::RULES.triggers, activated: authored::card_6197::RULES.activated, enters: authored::card_6197::RULES.enters, entry: authored::card_6197::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_6197::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Phyrexian Gargantua", oracle_id: Some("a3925dfd-62b0-44ef-8545-7bee92cad5a2"), mana_cost: "{4}{B}{B}", type_line: "Creature — Phyrexian Horror", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6198::RULES.keywords, deck_limit: authored::card_6198::RULES.deck_limit }, effect: authored::card_6198::RULES.checked_effect(), triggers: authored::card_6198::RULES.triggers, activated: authored::card_6198::RULES.activated, enters: authored::card_6198::RULES.enters, entry: authored::card_6198::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 4 }, rules: &authored::card_6198::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pile On", oracle_id: Some("361b0d7f-1e43-45c5-92c2-92baacaf326f"), mana_cost: "{3}{B}", type_line: "Instant", oracle_keywords: &["Surveil", "Convoke"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6199::RULES.keywords, deck_limit: authored::card_6199::RULES.deck_limit }, effect: authored::card_6199::RULES.checked_effect(), triggers: authored::card_6199::RULES.triggers, activated: authored::card_6199::RULES.activated, enters: authored::card_6199::RULES.enters, entry: authored::card_6199::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_6199::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Render Inert", oracle_id: Some("e9ece3c6-81c2-441a-acce-c109aaa9026b"), mana_cost: "{2}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6200::RULES.keywords, deck_limit: authored::card_6200::RULES.deck_limit }, effect: authored::card_6200::RULES.checked_effect(), triggers: authored::card_6200::RULES.triggers, activated: authored::card_6200::RULES.activated, enters: authored::card_6200::RULES.enters, entry: authored::card_6200::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_6200::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Scorn-Blade Berserker", oracle_id: Some("93107139-b743-4d62-b0ac-9997202e0562"), mana_cost: "{B}", type_line: "Creature — Human Berserker", oracle_keywords: &["Backup"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6201::RULES.keywords, deck_limit: authored::card_6201::RULES.deck_limit }, effect: authored::card_6201::RULES.checked_effect(), triggers: authored::card_6201::RULES.triggers, activated: authored::card_6201::RULES.activated, enters: authored::card_6201::RULES.enters, entry: authored::card_6201::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_6201::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sheoldred", oracle_id: Some("97652492-7906-4d79-983c-fa1dc1239eba"), mana_cost: "{3}{B}{B}", type_line: "Legendary Creature — Phyrexian Praetor", oracle_keywords: &["Transform", "Menace"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6202::RULES.keywords, deck_limit: authored::card_6202::RULES.deck_limit }, effect: authored::card_6202::RULES.checked_effect(), triggers: authored::card_6202::RULES.triggers, activated: authored::card_6202::RULES.activated, enters: authored::card_6202::RULES.enters, entry: authored::card_6202::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 3 }, rules: &authored::card_6202::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tenured Oilcaster", oracle_id: Some("7fb837d7-e2c9-40f8-8a7d-156b3aa86830"), mana_cost: "{3}{B}", type_line: "Creature — Phyrexian Wizard", oracle_keywords: &["Menace", "Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6203::RULES.keywords, deck_limit: authored::card_6203::RULES.deck_limit }, effect: authored::card_6203::RULES.checked_effect(), triggers: authored::card_6203::RULES.triggers, activated: authored::card_6203::RULES.activated, enters: authored::card_6203::RULES.enters, entry: authored::card_6203::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_6203::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Traumatic Revelation", oracle_id: Some("e47253d1-9b12-4989-80c0-604906c88b5e"), mana_cost: "{1}{B}", type_line: "Sorcery", oracle_keywords: &["Incubate", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6204::RULES.keywords, deck_limit: authored::card_6204::RULES.deck_limit }, effect: authored::card_6204::RULES.checked_effect(), triggers: authored::card_6204::RULES.triggers, activated: authored::card_6204::RULES.activated, enters: authored::card_6204::RULES.enters, entry: authored::card_6204::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_6204::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Unseal the Necropolis", oracle_id: Some("b3ea71d2-6298-452a-9c54-7c880b7e9cc0"), mana_cost: "{2}{B}", type_line: "Instant", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6205::RULES.keywords, deck_limit: authored::card_6205::RULES.deck_limit }, effect: authored::card_6205::RULES.checked_effect(), triggers: authored::card_6205::RULES.triggers, activated: authored::card_6205::RULES.activated, enters: authored::card_6205::RULES.enters, entry: authored::card_6205::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_6205::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vanquish the Weak", oracle_id: Some("4a3cc4f6-037f-461d-a3b7-9f9e24c4b8cf"), mana_cost: "{2}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6206::RULES.keywords, deck_limit: authored::card_6206::RULES.deck_limit }, effect: authored::card_6206::RULES.checked_effect(), triggers: authored::card_6206::RULES.triggers, activated: authored::card_6206::RULES.activated, enters: authored::card_6206::RULES.enters, entry: authored::card_6206::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_6206::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Akki Scrapchomper", oracle_id: Some("baea7cc5-15ec-4229-ad8b-d4b34c2e21e8"), mana_cost: "{R}", type_line: "Creature — Phyrexian Goblin", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6207::RULES.keywords, deck_limit: authored::card_6207::RULES.deck_limit }, effect: authored::card_6207::RULES.checked_effect(), triggers: authored::card_6207::RULES.triggers, activated: authored::card_6207::RULES.activated, enters: authored::card_6207::RULES.enters, entry: authored::card_6207::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_6207::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Beamtown Beatstick", oracle_id: Some("035e33ab-adfe-4831-bdbc-52f4ddc7ffe8"), mana_cost: "{R}", type_line: "Artifact — Equipment", oracle_keywords: &["Treasure", "Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6208::RULES.keywords, deck_limit: authored::card_6208::RULES.deck_limit }, effect: authored::card_6208::RULES.checked_effect(), triggers: authored::card_6208::RULES.triggers, activated: authored::card_6208::RULES.activated, enters: authored::card_6208::RULES.enters, entry: authored::card_6208::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_6208::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bloodfeather Phoenix", oracle_id: Some("f4490b09-dc55-47ed-a573-4ae0b95725b1"), mana_cost: "{1}{R}", type_line: "Creature — Phoenix", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6209::RULES.keywords, deck_limit: authored::card_6209::RULES.deck_limit }, effect: authored::card_6209::RULES.checked_effect(), triggers: authored::card_6209::RULES.triggers, activated: authored::card_6209::RULES.activated, enters: authored::card_6209::RULES.enters, entry: authored::card_6209::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_6209::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Burning Sun's Fury", oracle_id: Some("9c0073d7-a12a-45ba-8ac3-9e2230e2fb06"), mana_cost: "{1}{R}", type_line: "Instant", oracle_keywords: &["Convoke"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6210::RULES.keywords, deck_limit: authored::card_6210::RULES.deck_limit }, effect: authored::card_6210::RULES.checked_effect(), triggers: authored::card_6210::RULES.triggers, activated: authored::card_6210::RULES.activated, enters: authored::card_6210::RULES.enters, entry: authored::card_6210::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_6210::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Chandra, Hope's Beacon", oracle_id: Some("53231b31-fb3c-4b30-bfe9-0ee8e754247b"), mana_cost: "{4}{R}{R}", type_line: "Legendary Planeswalker — Chandra", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6211::RULES.keywords, deck_limit: authored::card_6211::RULES.deck_limit }, effect: authored::card_6211::RULES.checked_effect(), triggers: authored::card_6211::RULES.triggers, activated: authored::card_6211::RULES.activated, enters: authored::card_6211::RULES.enters, entry: authored::card_6211::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 4 }, rules: &authored::card_6211::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "City on Fire", oracle_id: Some("41eec4e8-92d3-4f98-9346-3a3e3cc602ce"), mana_cost: "{5}{R}{R}{R}", type_line: "Enchantment", oracle_keywords: &["Triple", "Convoke"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6212::RULES.keywords, deck_limit: authored::card_6212::RULES.deck_limit }, effect: authored::card_6212::RULES.checked_effect(), triggers: authored::card_6212::RULES.triggers, activated: authored::card_6212::RULES.activated, enters: authored::card_6212::RULES.enters, entry: authored::card_6212::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 3, 0, 0], generic: 5 }, rules: &authored::card_6212::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Coming In Hot", oracle_id: Some("9666729d-3a06-43f9-a957-d5cc4d25b974"), mana_cost: "{R}", type_line: "Instant", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6213::RULES.keywords, deck_limit: authored::card_6213::RULES.deck_limit }, effect: authored::card_6213::RULES.checked_effect(), triggers: authored::card_6213::RULES.triggers, activated: authored::card_6213::RULES.activated, enters: authored::card_6213::RULES.enters, entry: authored::card_6213::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_6213::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Etali, Primal Conqueror", oracle_id: Some("7514e401-7aa1-405d-9f7a-312b4e630cc2"), mana_cost: "{5}{R}{R}", type_line: "Legendary Creature — Elder Dinosaur", oracle_keywords: &["Transform", "Trample"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6214::RULES.keywords, deck_limit: authored::card_6214::RULES.deck_limit }, effect: authored::card_6214::RULES.checked_effect(), triggers: authored::card_6214::RULES.triggers, activated: authored::card_6214::RULES.activated, enters: authored::card_6214::RULES.enters, entry: authored::card_6214::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 5 }, rules: &authored::card_6214::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fearless Skald", oracle_id: Some("f055a941-8b83-464e-a57f-8f188dc69aaa"), mana_cost: "{4}{R}", type_line: "Creature — Dwarf Berserker", oracle_keywords: &["Backup", "Double strike"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6215::RULES.keywords, deck_limit: authored::card_6215::RULES.deck_limit }, effect: authored::card_6215::RULES.checked_effect(), triggers: authored::card_6215::RULES.triggers, activated: authored::card_6215::RULES.activated, enters: authored::card_6215::RULES.enters, entry: authored::card_6215::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 4 }, rules: &authored::card_6215::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Furnace Gremlin", oracle_id: Some("bcbef58b-0c16-40f2-9b5c-14dfcc00f5e5"), mana_cost: "{1}{R}", type_line: "Creature — Phyrexian Gremlin", oracle_keywords: &["Incubate", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6216::RULES.keywords, deck_limit: authored::card_6216::RULES.deck_limit }, effect: authored::card_6216::RULES.checked_effect(), triggers: authored::card_6216::RULES.triggers, activated: authored::card_6216::RULES.activated, enters: authored::card_6216::RULES.enters, entry: authored::card_6216::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_6216::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Furnace Host Charger", oracle_id: Some("fea60c45-cc36-4dd1-8475-23a9361e370d"), mana_cost: "{5}{R}", type_line: "Creature — Phyrexian Giant", oracle_keywords: &["Mountaincycling", "Landcycling", "Haste", "Typecycling", "Cycling"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6217::RULES.keywords, deck_limit: authored::card_6217::RULES.deck_limit }, effect: authored::card_6217::RULES.checked_effect(), triggers: authored::card_6217::RULES.triggers, activated: authored::card_6217::RULES.activated, enters: authored::card_6217::RULES.enters, entry: authored::card_6217::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 5 }, rules: &authored::card_6217::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Furnace Reins", oracle_id: Some("b623e61a-cdb9-46b0-a443-547be05db877"), mana_cost: "{2}{R}", type_line: "Sorcery", oracle_keywords: &["Treasure"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6218::RULES.keywords, deck_limit: authored::card_6218::RULES.deck_limit }, effect: authored::card_6218::RULES.checked_effect(), triggers: authored::card_6218::RULES.triggers, activated: authored::card_6218::RULES.activated, enters: authored::card_6218::RULES.enters, entry: authored::card_6218::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_6218::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hangar Scrounger", oracle_id: Some("d1b74fb9-8ef3-40be-bc79-45ffb4c597eb"), mana_cost: "{2}{R}", type_line: "Creature — Dwarf Pilot", oracle_keywords: &["Backup"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6219::RULES.keywords, deck_limit: authored::card_6219::RULES.deck_limit }, effect: authored::card_6219::RULES.checked_effect(), triggers: authored::card_6219::RULES.triggers, activated: authored::card_6219::RULES.activated, enters: authored::card_6219::RULES.enters, entry: authored::card_6219::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_6219::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Harried Artisan", oracle_id: Some("c4e51cba-e5f7-4f44-9ae9-9223a2efd004"), mana_cost: "{2}{R}", type_line: "Creature — Human Artificer", oracle_keywords: &["Transform", "Haste"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6220::RULES.keywords, deck_limit: authored::card_6220::RULES.deck_limit }, effect: authored::card_6220::RULES.checked_effect(), triggers: authored::card_6220::RULES.triggers, activated: authored::card_6220::RULES.activated, enters: authored::card_6220::RULES.enters, entry: authored::card_6220::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_6220::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Into the Fire", oracle_id: Some("e7f735ce-e53b-40c0-b449-1f28fdfb2484"), mana_cost: "{2}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6221::RULES.keywords, deck_limit: authored::card_6221::RULES.deck_limit }, effect: authored::card_6221::RULES.checked_effect(), triggers: authored::card_6221::RULES.triggers, activated: authored::card_6221::RULES.activated, enters: authored::card_6221::RULES.enters, entry: authored::card_6221::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_6221::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Kaldheim", oracle_id: Some("66914a34-59b3-48a0-9305-ebd956d34f02"), mana_cost: "{3}{R}", type_line: "Battle — Siege", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6222::RULES.keywords, deck_limit: authored::card_6222::RULES.deck_limit }, effect: authored::card_6222::RULES.checked_effect(), triggers: authored::card_6222::RULES.triggers, activated: authored::card_6222::RULES.activated, enters: authored::card_6222::RULES.enters, entry: authored::card_6222::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_6222::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Karsus", oracle_id: Some("2d125ef5-074c-44eb-a1d0-c308d48bfbc2"), mana_cost: "{2}{R}{R}", type_line: "Battle — Siege", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6223::RULES.keywords, deck_limit: authored::card_6223::RULES.deck_limit }, effect: authored::card_6223::RULES.checked_effect(), triggers: authored::card_6223::RULES.triggers, activated: authored::card_6223::RULES.activated, enters: authored::card_6223::RULES.enters, entry: authored::card_6223::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 2 }, rules: &authored::card_6223::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Mercadia", oracle_id: Some("dd5a9ea5-0f27-4492-97d1-1a9970094c19"), mana_cost: "{1}{R}", type_line: "Battle — Siege", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6224::RULES.keywords, deck_limit: authored::card_6224::RULES.deck_limit }, effect: authored::card_6224::RULES.checked_effect(), triggers: authored::card_6224::RULES.triggers, activated: authored::card_6224::RULES.activated, enters: authored::card_6224::RULES.enters, entry: authored::card_6224::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_6224::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Regatha", oracle_id: Some("4f0bcfe5-7e52-4249-a26a-482619716f18"), mana_cost: "{2}{R}", type_line: "Battle — Siege", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6225::RULES.keywords, deck_limit: authored::card_6225::RULES.deck_limit }, effect: authored::card_6225::RULES.checked_effect(), triggers: authored::card_6225::RULES.triggers, activated: authored::card_6225::RULES.activated, enters: authored::card_6225::RULES.enters, entry: authored::card_6225::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_6225::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Tarkir", oracle_id: Some("5c7f02ad-1daf-4d1a-bef0-0b2064f9b67e"), mana_cost: "{1}{R}", type_line: "Battle — Siege", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6226::RULES.keywords, deck_limit: authored::card_6226::RULES.deck_limit }, effect: authored::card_6226::RULES.checked_effect(), triggers: authored::card_6226::RULES.triggers, activated: authored::card_6226::RULES.activated, enters: authored::card_6226::RULES.enters, entry: authored::card_6226::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_6226::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Karsus Depthguard", oracle_id: Some("dc8c6803-dd87-4f00-8a92-9613dbe90549"), mana_cost: "{2}{R}", type_line: "Creature — Lizard Warrior", oracle_keywords: &["Defender"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6227::RULES.keywords, deck_limit: authored::card_6227::RULES.deck_limit }, effect: authored::card_6227::RULES.checked_effect(), triggers: authored::card_6227::RULES.triggers, activated: authored::card_6227::RULES.activated, enters: authored::card_6227::RULES.enters, entry: authored::card_6227::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_6227::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Khenra Spellspear", oracle_id: Some("f08d8fc5-c7fb-4913-92fc-06a0d4311d71"), mana_cost: "{1}{R}", type_line: "Creature — Jackal Warrior", oracle_keywords: &["Prowess", "Transform", "Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6228::RULES.keywords, deck_limit: authored::card_6228::RULES.deck_limit }, effect: authored::card_6228::RULES.checked_effect(), triggers: authored::card_6228::RULES.triggers, activated: authored::card_6228::RULES.activated, enters: authored::card_6228::RULES.enters, entry: authored::card_6228::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_6228::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lithomantic Barrage", oracle_id: Some("5e414dc2-d0ff-43e5-9aa2-cd9d96de6d89"), mana_cost: "{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6229::RULES.keywords, deck_limit: authored::card_6229::RULES.deck_limit }, effect: authored::card_6229::RULES.checked_effect(), triggers: authored::card_6229::RULES.triggers, activated: authored::card_6229::RULES.activated, enters: authored::card_6229::RULES.enters, entry: authored::card_6229::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_6229::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Marauding Dreadship", oracle_id: Some("12172602-89db-4c8b-b752-4f8380896589"), mana_cost: "{2}{R}", type_line: "Artifact — Vehicle", oracle_keywords: &["Incubate", "Transform", "Haste", "Crew"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6230::RULES.keywords, deck_limit: authored::card_6230::RULES.deck_limit }, effect: authored::card_6230::RULES.checked_effect(), triggers: authored::card_6230::RULES.triggers, activated: authored::card_6230::RULES.activated, enters: authored::card_6230::RULES.enters, entry: authored::card_6230::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_6230::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mirran Banesplitter", oracle_id: Some("aeaf3ce8-6bdf-4a90-8b81-cdbce0f3bb12"), mana_cost: "{R}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6231::RULES.keywords, deck_limit: authored::card_6231::RULES.deck_limit }, effect: authored::card_6231::RULES.checked_effect(), triggers: authored::card_6231::RULES.triggers, activated: authored::card_6231::RULES.activated, enters: authored::card_6231::RULES.enters, entry: authored::card_6231::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_6231::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nahiri's Warcrafting", oracle_id: Some("48838239-bec4-4a57-9858-425f0a937dc9"), mana_cost: "{1}{R}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6232::RULES.keywords, deck_limit: authored::card_6232::RULES.deck_limit }, effect: authored::card_6232::RULES.checked_effect(), triggers: authored::card_6232::RULES.triggers, activated: authored::card_6232::RULES.activated, enters: authored::card_6232::RULES.enters, entry: authored::card_6232::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 1 }, rules: &authored::card_6232::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Onakke Javelineer", oracle_id: Some("e834b281-279f-4df3-9c0e-764502b809c5"), mana_cost: "{4}{R}", type_line: "Creature — Ogre Spirit", oracle_keywords: &["Reach"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6233::RULES.keywords, deck_limit: authored::card_6233::RULES.deck_limit }, effect: authored::card_6233::RULES.checked_effect(), triggers: authored::card_6233::RULES.triggers, activated: authored::card_6233::RULES.activated, enters: authored::card_6233::RULES.enters, entry: authored::card_6233::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 4 }, rules: &authored::card_6233::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pyretic Prankster", oracle_id: Some("f810e185-4498-483b-ab37-0c583dae0eaf"), mana_cost: "{1}{R}", type_line: "Creature — Devil", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6234::RULES.keywords, deck_limit: authored::card_6234::RULES.deck_limit }, effect: authored::card_6234::RULES.checked_effect(), triggers: authored::card_6234::RULES.triggers, activated: authored::card_6234::RULES.activated, enters: authored::card_6234::RULES.enters, entry: authored::card_6234::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_6234::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ral's Reinforcements", oracle_id: Some("e7fa2fc2-8542-4069-b75f-5520dd30f74d"), mana_cost: "{1}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6235::RULES.keywords, deck_limit: authored::card_6235::RULES.deck_limit }, effect: authored::card_6235::RULES.checked_effect(), triggers: authored::card_6235::RULES.triggers, activated: authored::card_6235::RULES.activated, enters: authored::card_6235::RULES.enters, entry: authored::card_6235::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_6235::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ramosian Greatsword", oracle_id: Some("8c53a177-c8c8-4b9f-a221-f205da67daa5"), mana_cost: "{4}{R}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip", "Convoke"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6236::RULES.keywords, deck_limit: authored::card_6236::RULES.deck_limit }, effect: authored::card_6236::RULES.checked_effect(), triggers: authored::card_6236::RULES.triggers, activated: authored::card_6236::RULES.activated, enters: authored::card_6236::RULES.enters, entry: authored::card_6236::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 4 }, rules: &authored::card_6236::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rampaging Raptor", oracle_id: Some("450a07f5-709c-48a6-aaa8-ddbd7da4fd2e"), mana_cost: "{2}{R}{R}", type_line: "Creature — Dinosaur", oracle_keywords: &["Haste", "Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6237::RULES.keywords, deck_limit: authored::card_6237::RULES.deck_limit }, effect: authored::card_6237::RULES.checked_effect(), triggers: authored::card_6237::RULES.triggers, activated: authored::card_6237::RULES.activated, enters: authored::card_6237::RULES.enters, entry: authored::card_6237::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 2 }, rules: &authored::card_6237::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Redcap Heelslasher", oracle_id: Some("d2134b68-d73f-4090-aaec-b2ee5c9f9f04"), mana_cost: "{3}{R}", type_line: "Creature — Goblin Rogue", oracle_keywords: &["Backup", "First strike"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6238::RULES.keywords, deck_limit: authored::card_6238::RULES.deck_limit }, effect: authored::card_6238::RULES.checked_effect(), triggers: authored::card_6238::RULES.triggers, activated: authored::card_6238::RULES.activated, enters: authored::card_6238::RULES.enters, entry: authored::card_6238::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_6238::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Scrappy Bruiser", oracle_id: Some("2976f47b-9626-4934-bcee-7ee7f57944c3"), mana_cost: "{3}{R}", type_line: "Creature — Raccoon Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6239::RULES.keywords, deck_limit: authored::card_6239::RULES.deck_limit }, effect: authored::card_6239::RULES.checked_effect(), triggers: authored::card_6239::RULES.triggers, activated: authored::card_6239::RULES.activated, enters: authored::card_6239::RULES.enters, entry: authored::card_6239::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_6239::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Searing Barb", oracle_id: Some("9a1622a5-c982-407b-a158-7b8ad9238aac"), mana_cost: "{2}{R}", type_line: "Sorcery", oracle_keywords: &["Incubate", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6240::RULES.keywords, deck_limit: authored::card_6240::RULES.deck_limit }, effect: authored::card_6240::RULES.checked_effect(), triggers: authored::card_6240::RULES.triggers, activated: authored::card_6240::RULES.activated, enters: authored::card_6240::RULES.enters, entry: authored::card_6240::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_6240::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shatter the Source", oracle_id: Some("d8b3bcf2-1be1-46ed-9531-ca4ce98e3b3c"), mana_cost: "{5}{R}", type_line: "Instant", oracle_keywords: &["Convoke"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6241::RULES.keywords, deck_limit: authored::card_6241::RULES.deck_limit }, effect: authored::card_6241::RULES.checked_effect(), triggers: authored::card_6241::RULES.triggers, activated: authored::card_6241::RULES.activated, enters: authored::card_6241::RULES.enters, entry: authored::card_6241::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 5 }, rules: &authored::card_6241::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shivan Branch-Burner", oracle_id: Some("bf7f5e9d-de3d-4a29-af25-f0b56336cecb"), mana_cost: "{5}{R}{R}", type_line: "Creature — Dragon", oracle_keywords: &["Flying", "Haste", "Convoke"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6242::RULES.keywords, deck_limit: authored::card_6242::RULES.deck_limit }, effect: authored::card_6242::RULES.checked_effect(), triggers: authored::card_6242::RULES.triggers, activated: authored::card_6242::RULES.activated, enters: authored::card_6242::RULES.enters, entry: authored::card_6242::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 5 }, rules: &authored::card_6242::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stoke the Flames", oracle_id: Some("2249001c-08d5-4c0a-86f8-d97519a39f37"), mana_cost: "{2}{R}{R}", type_line: "Instant", oracle_keywords: &["Convoke"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6243::RULES.keywords, deck_limit: authored::card_6243::RULES.deck_limit }, effect: authored::card_6243::RULES.checked_effect(), triggers: authored::card_6243::RULES.triggers, activated: authored::card_6243::RULES.activated, enters: authored::card_6243::RULES.enters, entry: authored::card_6243::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 2 }, rules: &authored::card_6243::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thrashing Frontliner", oracle_id: Some("e75f1834-10b8-4362-adbe-847ad9909dee"), mana_cost: "{1}{R}", type_line: "Creature — Phyrexian Lizard", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6244::RULES.keywords, deck_limit: authored::card_6244::RULES.deck_limit }, effect: authored::card_6244::RULES.checked_effect(), triggers: authored::card_6244::RULES.triggers, activated: authored::card_6244::RULES.activated, enters: authored::card_6244::RULES.enters, entry: authored::card_6244::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_6244::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Trailblazing Historian", oracle_id: Some("399770b9-eab7-4512-aa1d-65c5bd81094f"), mana_cost: "{1}{R}", type_line: "Creature — Human Shaman", oracle_keywords: &["Haste"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6245::RULES.keywords, deck_limit: authored::card_6245::RULES.deck_limit }, effect: authored::card_6245::RULES.checked_effect(), triggers: authored::card_6245::RULES.triggers, activated: authored::card_6245::RULES.activated, enters: authored::card_6245::RULES.enters, entry: authored::card_6245::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_6245::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Urabrask", oracle_id: Some("4b1da9aa-a30c-44b8-a10e-f9dc3fe70b6f"), mana_cost: "{2}{R}{R}", type_line: "Legendary Creature — Phyrexian Praetor", oracle_keywords: &["Transform", "First strike"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6246::RULES.keywords, deck_limit: authored::card_6246::RULES.deck_limit }, effect: authored::card_6246::RULES.checked_effect(), triggers: authored::card_6246::RULES.triggers, activated: authored::card_6246::RULES.activated, enters: authored::card_6246::RULES.enters, entry: authored::card_6246::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 2 }, rules: &authored::card_6246::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Volcanic Spite", oracle_id: Some("10426070-2e6f-47a5-bc8d-16dcfb058b26"), mana_cost: "{1}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6247::RULES.keywords, deck_limit: authored::card_6247::RULES.deck_limit }, effect: authored::card_6247::RULES.checked_effect(), triggers: authored::card_6247::RULES.triggers, activated: authored::card_6247::RULES.activated, enters: authored::card_6247::RULES.enters, entry: authored::card_6247::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_6247::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Voldaren Thrillseeker", oracle_id: Some("b3cc2ed9-1da3-4ad2-a9a7-de7665d800ff"), mana_cost: "{2}{R}", type_line: "Creature — Vampire Warrior", oracle_keywords: &["Backup"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6248::RULES.keywords, deck_limit: authored::card_6248::RULES.deck_limit }, effect: authored::card_6248::RULES.checked_effect(), triggers: authored::card_6248::RULES.triggers, activated: authored::card_6248::RULES.activated, enters: authored::card_6248::RULES.enters, entry: authored::card_6248::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_6248::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "War-Trained Slasher", oracle_id: Some("bc89face-92b1-47d3-8cdb-360b7334d3b8"), mana_cost: "{3}{R}", type_line: "Creature — Wolverine Dinosaur", oracle_keywords: &["Menace", "Double"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6249::RULES.keywords, deck_limit: authored::card_6249::RULES.deck_limit }, effect: authored::card_6249::RULES.checked_effect(), triggers: authored::card_6249::RULES.triggers, activated: authored::card_6249::RULES.activated, enters: authored::card_6249::RULES.enters, entry: authored::card_6249::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_6249::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wrenn's Resolve", oracle_id: Some("a7d8c99c-cd44-4bad-82e6-7c7cff9bd89f"), mana_cost: "{1}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6250::RULES.keywords, deck_limit: authored::card_6250::RULES.deck_limit }, effect: authored::card_6250::RULES.checked_effect(), triggers: authored::card_6250::RULES.triggers, activated: authored::card_6250::RULES.activated, enters: authored::card_6250::RULES.enters, entry: authored::card_6250::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_6250::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ancient Imperiosaur", oracle_id: Some("3fe95820-cd7f-4f28-82bf-eb4350ea4179"), mana_cost: "{5}{G}{G}", type_line: "Creature — Dinosaur", oracle_keywords: &["Trample", "Ward", "Convoke"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6251::RULES.keywords, deck_limit: authored::card_6251::RULES.deck_limit }, effect: authored::card_6251::RULES.checked_effect(), triggers: authored::card_6251::RULES.triggers, activated: authored::card_6251::RULES.activated, enters: authored::card_6251::RULES.enters, entry: authored::card_6251::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 5 }, rules: &authored::card_6251::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Arachnoid Adaptation", oracle_id: Some("042cc9d9-ad13-401f-b2f5-c2f1558d7e44"), mana_cost: "{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6252::RULES.keywords, deck_limit: authored::card_6252::RULES.deck_limit }, effect: authored::card_6252::RULES.checked_effect(), triggers: authored::card_6252::RULES.triggers, activated: authored::card_6252::RULES.activated, enters: authored::card_6252::RULES.enters, entry: authored::card_6252::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_6252::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Atraxa's Fall", oracle_id: Some("22677153-bd87-4ff8-af92-ced4da2aac6c"), mana_cost: "{1}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6253::RULES.keywords, deck_limit: authored::card_6253::RULES.deck_limit }, effect: authored::card_6253::RULES.checked_effect(), triggers: authored::card_6253::RULES.triggers, activated: authored::card_6253::RULES.activated, enters: authored::card_6253::RULES.enters, entry: authored::card_6253::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_6253::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Blighted Burgeoning", oracle_id: Some("5e10fd35-9768-48e4-8cdb-95224ad33b9b"), mana_cost: "{2}{G}", type_line: "Enchantment — Aura", oracle_keywords: &["Incubate", "Transform", "Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6254::RULES.keywords, deck_limit: authored::card_6254::RULES.deck_limit }, effect: authored::card_6254::RULES.checked_effect(), triggers: authored::card_6254::RULES.triggers, activated: authored::card_6254::RULES.activated, enters: authored::card_6254::RULES.enters, entry: authored::card_6254::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_6254::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bonded Herdbeast", oracle_id: Some("b06067e7-330e-47de-be59-c2874eedba1d"), mana_cost: "{4}{G}", type_line: "Creature — Beast", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6255::RULES.keywords, deck_limit: authored::card_6255::RULES.deck_limit }, effect: authored::card_6255::RULES.checked_effect(), triggers: authored::card_6255::RULES.triggers, activated: authored::card_6255::RULES.activated, enters: authored::card_6255::RULES.enters, entry: authored::card_6255::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_6255::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Chomping Kavu", oracle_id: Some("20a362c3-d278-437f-881c-e7d9fe78fc2d"), mana_cost: "{3}{G}", type_line: "Creature — Kavu", oracle_keywords: &["Backup"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6256::RULES.keywords, deck_limit: authored::card_6256::RULES.deck_limit }, effect: authored::card_6256::RULES.checked_effect(), triggers: authored::card_6256::RULES.triggers, activated: authored::card_6256::RULES.activated, enters: authored::card_6256::RULES.enters, entry: authored::card_6256::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_6256::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Converter Beast", oracle_id: Some("7fbb9547-a805-4768-8574-e283e64600a4"), mana_cost: "{3}{G}", type_line: "Creature — Phyrexian Beast", oracle_keywords: &["Incubate", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6257::RULES.keywords, deck_limit: authored::card_6257::RULES.deck_limit }, effect: authored::card_6257::RULES.checked_effect(), triggers: authored::card_6257::RULES.triggers, activated: authored::card_6257::RULES.activated, enters: authored::card_6257::RULES.enters, entry: authored::card_6257::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_6257::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Copper Host Crusher", oracle_id: Some("6971eac1-afd0-46c3-a37f-4a26d50ef656"), mana_cost: "{6}{G}{G}", type_line: "Creature — Phyrexian Bear Rhino", oracle_keywords: &["Hexproof", "Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6258::RULES.keywords, deck_limit: authored::card_6258::RULES.deck_limit }, effect: authored::card_6258::RULES.checked_effect(), triggers: authored::card_6258::RULES.triggers, activated: authored::card_6258::RULES.activated, enters: authored::card_6258::RULES.enters, entry: authored::card_6258::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 6 }, rules: &authored::card_6258::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cosmic Hunger", oracle_id: Some("fe84ce0b-cd25-41ee-82c1-8ab03df5791b"), mana_cost: "{1}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6259::RULES.keywords, deck_limit: authored::card_6259::RULES.deck_limit }, effect: authored::card_6259::RULES.checked_effect(), triggers: authored::card_6259::RULES.triggers, activated: authored::card_6259::RULES.activated, enters: authored::card_6259::RULES.enters, entry: authored::card_6259::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_6259::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Crystal Carapace", oracle_id: Some("06a6130f-f27b-4db0-915d-decd9a7d3c15"), mana_cost: "{3}{G}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant", "Cycling"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6260::RULES.keywords, deck_limit: authored::card_6260::RULES.deck_limit }, effect: authored::card_6260::RULES.checked_effect(), triggers: authored::card_6260::RULES.triggers, activated: authored::card_6260::RULES.activated, enters: authored::card_6260::RULES.enters, entry: authored::card_6260::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_6260::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deeproot Wayfinder", oracle_id: Some("3ec767f2-40ba-46c9-b7cd-5821986dda0c"), mana_cost: "{1}{G}", type_line: "Creature — Merfolk Scout", oracle_keywords: &["Surveil"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6261::RULES.keywords, deck_limit: authored::card_6261::RULES.deck_limit }, effect: authored::card_6261::RULES.checked_effect(), triggers: authored::card_6261::RULES.triggers, activated: authored::card_6261::RULES.activated, enters: authored::card_6261::RULES.enters, entry: authored::card_6261::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_6261::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Doomskar Warrior", oracle_id: Some("7ac00312-8963-4fee-8561-1a54e533adbb"), mana_cost: "{2}{G}{G}", type_line: "Creature — Human Warrior", oracle_keywords: &["Backup", "Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6262::RULES.keywords, deck_limit: authored::card_6262::RULES.deck_limit }, effect: authored::card_6262::RULES.checked_effect(), triggers: authored::card_6262::RULES.triggers, activated: authored::card_6262::RULES.activated, enters: authored::card_6262::RULES.enters, entry: authored::card_6262::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 2 }, rules: &authored::card_6262::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fertilid's Favor", oracle_id: Some("e2da8c3e-6ffc-41dd-a68a-62e64f7e9c60"), mana_cost: "{3}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6263::RULES.keywords, deck_limit: authored::card_6263::RULES.deck_limit }, effect: authored::card_6263::RULES.checked_effect(), triggers: authored::card_6263::RULES.triggers, activated: authored::card_6263::RULES.activated, enters: authored::card_6263::RULES.enters, entry: authored::card_6263::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_6263::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Glistening Dawn", oracle_id: Some("13ee85c3-a16a-41ac-bbaa-c7549c700a03"), mana_cost: "{2}{G}{G}", type_line: "Sorcery", oracle_keywords: &["Incubate", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6264::RULES.keywords, deck_limit: authored::card_6264::RULES.deck_limit }, effect: authored::card_6264::RULES.checked_effect(), triggers: authored::card_6264::RULES.triggers, activated: authored::card_6264::RULES.activated, enters: authored::card_6264::RULES.enters, entry: authored::card_6264::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 2 }, rules: &authored::card_6264::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gnottvold Hermit", oracle_id: Some("3bafc004-1c90-4939-9dcb-72667c170e39"), mana_cost: "{3}{G}", type_line: "Creature — Troll", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6265::RULES.keywords, deck_limit: authored::card_6265::RULES.deck_limit }, effect: authored::card_6265::RULES.checked_effect(), triggers: authored::card_6265::RULES.triggers, activated: authored::card_6265::RULES.activated, enters: authored::card_6265::RULES.enters, entry: authored::card_6265::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_6265::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Herbology Instructor", oracle_id: Some("bf0ff4b9-3543-4cfa-bfcd-f9504d27f00f"), mana_cost: "{1}{G}", type_line: "Creature — Treefolk Druid", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6266::RULES.keywords, deck_limit: authored::card_6266::RULES.deck_limit }, effect: authored::card_6266::RULES.checked_effect(), triggers: authored::card_6266::RULES.triggers, activated: authored::card_6266::RULES.activated, enters: authored::card_6266::RULES.enters, entry: authored::card_6266::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_6266::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Ikoria", oracle_id: Some("21d90735-5e04-4a8c-a546-ff26d4d5998d"), mana_cost: "{X}{G}{G}", type_line: "Battle — Siege", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6267::RULES.keywords, deck_limit: authored::card_6267::RULES.deck_limit }, effect: authored::card_6267::RULES.checked_effect(), triggers: authored::card_6267::RULES.triggers, activated: authored::card_6267::RULES.activated, enters: authored::card_6267::RULES.enters, entry: authored::card_6267::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 0 }, rules: &authored::card_6267::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Ixalan", oracle_id: Some("1e5a5a7d-2c34-4e56-96e9-ebcf7745a03c"), mana_cost: "{1}{G}", type_line: "Battle — Siege", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6268::RULES.keywords, deck_limit: authored::card_6268::RULES.deck_limit }, effect: authored::card_6268::RULES.checked_effect(), triggers: authored::card_6268::RULES.triggers, activated: authored::card_6268::RULES.activated, enters: authored::card_6268::RULES.enters, entry: authored::card_6268::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_6268::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Muraganda", oracle_id: Some("2e0d12dc-55fa-4363-b28f-612e7cfa12c6"), mana_cost: "{4}{G}", type_line: "Battle — Siege", oracle_keywords: &["Transform", "Fight"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6269::RULES.keywords, deck_limit: authored::card_6269::RULES.deck_limit }, effect: authored::card_6269::RULES.checked_effect(), triggers: authored::card_6269::RULES.triggers, activated: authored::card_6269::RULES.activated, enters: authored::card_6269::RULES.enters, entry: authored::card_6269::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_6269::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Shandalar", oracle_id: Some("b5fe62f0-d914-4789-afd3-3831dcdbed7b"), mana_cost: "{3}{G}{G}", type_line: "Battle — Siege", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6270::RULES.keywords, deck_limit: authored::card_6270::RULES.deck_limit }, effect: authored::card_6270::RULES.checked_effect(), triggers: authored::card_6270::RULES.triggers, activated: authored::card_6270::RULES.activated, enters: authored::card_6270::RULES.enters, entry: authored::card_6270::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 3 }, rules: &authored::card_6270::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Zendikar", oracle_id: Some("4b1874af-4ea5-4e22-a4d4-e718d75fe95e"), mana_cost: "{3}{G}", type_line: "Battle — Siege", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6271::RULES.keywords, deck_limit: authored::card_6271::RULES.deck_limit }, effect: authored::card_6271::RULES.checked_effect(), triggers: authored::card_6271::RULES.triggers, activated: authored::card_6271::RULES.activated, enters: authored::card_6271::RULES.enters, entry: authored::card_6271::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_6271::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Iridescent Blademaster", oracle_id: Some("5e1fd76b-46c8-41b5-87b3-e078f7a47535"), mana_cost: "{1}{G}", type_line: "Creature — Elf Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6272::RULES.keywords, deck_limit: authored::card_6272::RULES.deck_limit }, effect: authored::card_6272::RULES.checked_effect(), triggers: authored::card_6272::RULES.triggers, activated: authored::card_6272::RULES.activated, enters: authored::card_6272::RULES.enters, entry: authored::card_6272::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_6272::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kami of Whispered Hopes", oracle_id: Some("f122624f-f30d-444e-a62a-939829241045"), mana_cost: "{2}{G}", type_line: "Creature — Spirit", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6273::RULES.keywords, deck_limit: authored::card_6273::RULES.deck_limit }, effect: authored::card_6273::RULES.checked_effect(), triggers: authored::card_6273::RULES.triggers, activated: authored::card_6273::RULES.activated, enters: authored::card_6273::RULES.enters, entry: authored::card_6273::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_6273::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Overgrown Pest", oracle_id: Some("ce84891f-07e1-4c72-a7b8-93b6afd1293e"), mana_cost: "{2}{G}", type_line: "Creature — Pest", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6274::RULES.keywords, deck_limit: authored::card_6274::RULES.deck_limit }, effect: authored::card_6274::RULES.checked_effect(), triggers: authored::card_6274::RULES.triggers, activated: authored::card_6274::RULES.activated, enters: authored::card_6274::RULES.enters, entry: authored::card_6274::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_6274::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ozolith, the Shattered Spire", oracle_id: Some("41fed659-237c-4d8e-ad31-d17fa0d3f764"), mana_cost: "{1}{G}", type_line: "Legendary Artifact", oracle_keywords: &["Cycling"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6275::RULES.keywords, deck_limit: authored::card_6275::RULES.deck_limit }, effect: authored::card_6275::RULES.checked_effect(), triggers: authored::card_6275::RULES.triggers, activated: authored::card_6275::RULES.activated, enters: authored::card_6275::RULES.enters, entry: authored::card_6275::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_6275::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Placid Rottentail", oracle_id: Some("502f8beb-0132-492f-bbfb-acf1ea532967"), mana_cost: "{G}", type_line: "Creature — Fungus Rabbit", oracle_keywords: &["Vigilance"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6276::RULES.keywords, deck_limit: authored::card_6276::RULES.deck_limit }, effect: authored::card_6276::RULES.checked_effect(), triggers: authored::card_6276::RULES.triggers, activated: authored::card_6276::RULES.activated, enters: authored::card_6276::RULES.enters, entry: authored::card_6276::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_6276::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Polukranos Reborn", oracle_id: Some("7a9fa906-b43e-4d98-b134-5936d3085851"), mana_cost: "{G}{G}{G}", type_line: "Legendary Creature — Hydra", oracle_keywords: &["Reach", "Transform"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6277::RULES.keywords, deck_limit: authored::card_6277::RULES.deck_limit }, effect: authored::card_6277::RULES.checked_effect(), triggers: authored::card_6277::RULES.triggers, activated: authored::card_6277::RULES.activated, enters: authored::card_6277::RULES.enters, entry: authored::card_6277::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 3, 0], generic: 0 }, rules: &authored::card_6277::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Portent Tracker", oracle_id: Some("ca49d6ad-97b1-4fd4-b1cf-fecd9cafee6d"), mana_cost: "{1}{G}", type_line: "Creature — Satyr Scout", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6278::RULES.keywords, deck_limit: authored::card_6278::RULES.deck_limit }, effect: authored::card_6278::RULES.checked_effect(), triggers: authored::card_6278::RULES.triggers, activated: authored::card_6278::RULES.activated, enters: authored::card_6278::RULES.enters, entry: authored::card_6278::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_6278::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ravenous Sailback", oracle_id: Some("17e74c4b-435c-469e-a9a4-32bf0cb7634c"), mana_cost: "{4}{G}", type_line: "Creature — Dinosaur", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6279::RULES.keywords, deck_limit: authored::card_6279::RULES.deck_limit }, effect: authored::card_6279::RULES.checked_effect(), triggers: authored::card_6279::RULES.triggers, activated: authored::card_6279::RULES.activated, enters: authored::card_6279::RULES.enters, entry: authored::card_6279::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_6279::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sandstalker Moloch", oracle_id: Some("f2a6dc8d-3c98-44ae-aff0-b838d7aee0b7"), mana_cost: "{1}{G}{G}", type_line: "Creature — Lizard", oracle_keywords: &["Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6280::RULES.keywords, deck_limit: authored::card_6280::RULES.deck_limit }, effect: authored::card_6280::RULES.checked_effect(), triggers: authored::card_6280::RULES.triggers, activated: authored::card_6280::RULES.activated, enters: authored::card_6280::RULES.enters, entry: authored::card_6280::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 1 }, rules: &authored::card_6280::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Seed of Hope", oracle_id: Some("863d6607-912b-4186-9874-87d5473ec481"), mana_cost: "{G}", type_line: "Instant", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6281::RULES.keywords, deck_limit: authored::card_6281::RULES.deck_limit }, effect: authored::card_6281::RULES.checked_effect(), triggers: authored::card_6281::RULES.triggers, activated: authored::card_6281::RULES.activated, enters: authored::card_6281::RULES.enters, entry: authored::card_6281::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_6281::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Serpent-Blade Assailant", oracle_id: Some("66a131ae-dbb2-4e7b-b6ce-7695f47c8f87"), mana_cost: "{2}{G}", type_line: "Creature — Elf Warrior", oracle_keywords: &["Backup", "Deathtouch"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6282::RULES.keywords, deck_limit: authored::card_6282::RULES.deck_limit }, effect: authored::card_6282::RULES.checked_effect(), triggers: authored::card_6282::RULES.triggers, activated: authored::card_6282::RULES.activated, enters: authored::card_6282::RULES.enters, entry: authored::card_6282::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_6282::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Storm the Seedcore", oracle_id: Some("ae7643ea-ef1c-43a3-9605-4e8585239ea3"), mana_cost: "{2}{G}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6283::RULES.keywords, deck_limit: authored::card_6283::RULES.deck_limit }, effect: authored::card_6283::RULES.checked_effect(), triggers: authored::card_6283::RULES.triggers, activated: authored::card_6283::RULES.activated, enters: authored::card_6283::RULES.enters, entry: authored::card_6283::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 2 }, rules: &authored::card_6283::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Streetwise Negotiator", oracle_id: Some("74b631c5-9420-496e-8845-3b050d3d5340"), mana_cost: "{1}{G}", type_line: "Creature — Cat Citizen", oracle_keywords: &["Backup"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6284::RULES.keywords, deck_limit: authored::card_6284::RULES.deck_limit }, effect: authored::card_6284::RULES.checked_effect(), triggers: authored::card_6284::RULES.triggers, activated: authored::card_6284::RULES.activated, enters: authored::card_6284::RULES.enters, entry: authored::card_6284::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_6284::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tandem Takedown", oracle_id: Some("e8b0edb8-6a69-4760-9bcd-969c6c898a16"), mana_cost: "{1}{G}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6285::RULES.keywords, deck_limit: authored::card_6285::RULES.deck_limit }, effect: authored::card_6285::RULES.checked_effect(), triggers: authored::card_6285::RULES.triggers, activated: authored::card_6285::RULES.activated, enters: authored::card_6285::RULES.enters, entry: authored::card_6285::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 1 }, rules: &authored::card_6285::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tangled Skyline", oracle_id: Some("2965bae9-0d2b-42e1-b735-01ea57a72409"), mana_cost: "{4}{G}", type_line: "Enchantment", oracle_keywords: &["Incubate", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6286::RULES.keywords, deck_limit: authored::card_6286::RULES.deck_limit }, effect: authored::card_6286::RULES.checked_effect(), triggers: authored::card_6286::RULES.triggers, activated: authored::card_6286::RULES.activated, enters: authored::card_6286::RULES.enters, entry: authored::card_6286::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_6286::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Timberland Ancient", oracle_id: Some("e71eca6f-388c-4750-b70e-3ee1832931f0"), mana_cost: "{4}{G}{G}", type_line: "Creature — Treefolk", oracle_keywords: &["Reach", "Landcycling", "Trample", "Forestcycling", "Typecycling", "Cycling"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6287::RULES.keywords, deck_limit: authored::card_6287::RULES.deck_limit }, effect: authored::card_6287::RULES.checked_effect(), triggers: authored::card_6287::RULES.triggers, activated: authored::card_6287::RULES.activated, enters: authored::card_6287::RULES.enters, entry: authored::card_6287::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 4 }, rules: &authored::card_6287::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tribute to the World Tree", oracle_id: Some("72deedab-7c17-4505-aeca-4bc8596d80a5"), mana_cost: "{G}{G}{G}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6288::RULES.keywords, deck_limit: authored::card_6288::RULES.deck_limit }, effect: authored::card_6288::RULES.checked_effect(), triggers: authored::card_6288::RULES.triggers, activated: authored::card_6288::RULES.activated, enters: authored::card_6288::RULES.enters, entry: authored::card_6288::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 3, 0], generic: 0 }, rules: &authored::card_6288::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vengeant Earth", oracle_id: Some("237b8528-a199-45f4-8efc-96d67119f738"), mana_cost: "{1}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6289::RULES.keywords, deck_limit: authored::card_6289::RULES.deck_limit }, effect: authored::card_6289::RULES.checked_effect(), triggers: authored::card_6289::RULES.triggers, activated: authored::card_6289::RULES.activated, enters: authored::card_6289::RULES.enters, entry: authored::card_6289::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_6289::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vorinclex", oracle_id: Some("166e5680-b8cf-47da-bcae-3591367c5fb4"), mana_cost: "{3}{G}{G}", type_line: "Legendary Creature — Phyrexian Praetor", oracle_keywords: &["Reach", "Transform", "Trample"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6290::RULES.keywords, deck_limit: authored::card_6290::RULES.deck_limit }, effect: authored::card_6290::RULES.checked_effect(), triggers: authored::card_6290::RULES.triggers, activated: authored::card_6290::RULES.activated, enters: authored::card_6290::RULES.enters, entry: authored::card_6290::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 3 }, rules: &authored::card_6290::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "War Historian", oracle_id: Some("2676d0c3-0a24-4e93-ae80-8f3fe03da483"), mana_cost: "{2}{G}", type_line: "Creature — Human Monk", oracle_keywords: &["Reach"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6291::RULES.keywords, deck_limit: authored::card_6291::RULES.deck_limit }, effect: authored::card_6291::RULES.checked_effect(), triggers: authored::card_6291::RULES.triggers, activated: authored::card_6291::RULES.activated, enters: authored::card_6291::RULES.enters, entry: authored::card_6291::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_6291::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wildwood Escort", oracle_id: Some("ce807ee3-a27c-4f3b-92a4-37faaca42aa1"), mana_cost: "{4}{G}", type_line: "Creature — Elf Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6292::RULES.keywords, deck_limit: authored::card_6292::RULES.deck_limit }, effect: authored::card_6292::RULES.checked_effect(), triggers: authored::card_6292::RULES.triggers, activated: authored::card_6292::RULES.activated, enters: authored::card_6292::RULES.enters, entry: authored::card_6292::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_6292::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wrenn and Realmbreaker", oracle_id: Some("4566fb92-448e-4b3f-9045-9d74323c35d1"), mana_cost: "{1}{G}{G}", type_line: "Legendary Planeswalker — Wrenn", oracle_keywords: &["Mill"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6293::RULES.keywords, deck_limit: authored::card_6293::RULES.deck_limit }, effect: authored::card_6293::RULES.checked_effect(), triggers: authored::card_6293::RULES.triggers, activated: authored::card_6293::RULES.activated, enters: authored::card_6293::RULES.enters, entry: authored::card_6293::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 1 }, rules: &authored::card_6293::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Baral and Kari Zev", oracle_id: Some("386a6fa7-db5b-4e82-bd25-fd86d910ed0c"), mana_cost: "{1}{U}{R}", type_line: "Legendary Creature — Human", oracle_keywords: &["First strike", "Menace"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6294::RULES.keywords, deck_limit: authored::card_6294::RULES.deck_limit }, effect: authored::card_6294::RULES.checked_effect(), triggers: authored::card_6294::RULES.triggers, activated: authored::card_6294::RULES.activated, enters: authored::card_6294::RULES.enters, entry: authored::card_6294::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_6294::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Borborygmos and Fblthp", oracle_id: Some("22d9eef5-0f86-4d1a-bde0-65b990d4be75"), mana_cost: "{2}{G}{U}{R}", type_line: "Legendary Creature — Cyclops Homunculus", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6295::RULES.keywords, deck_limit: authored::card_6295::RULES.deck_limit }, effect: authored::card_6295::RULES.checked_effect(), triggers: authored::card_6295::RULES.triggers, activated: authored::card_6295::RULES.activated, enters: authored::card_6295::RULES.enters, entry: authored::card_6295::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 1, 1, 0], generic: 2 }, rules: &authored::card_6295::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Botanical Brawler", oracle_id: Some("d8d5d0a4-9a56-404c-b459-a37dc5ae6bc1"), mana_cost: "{G}{W}", type_line: "Creature — Elemental Warrior", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6296::RULES.keywords, deck_limit: authored::card_6296::RULES.deck_limit }, effect: authored::card_6296::RULES.checked_effect(), triggers: authored::card_6296::RULES.triggers, activated: authored::card_6296::RULES.activated, enters: authored::card_6296::RULES.enters, entry: authored::card_6296::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_6296::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Djeru and Hazoret", oracle_id: Some("2c0061ab-4123-4b0c-8286-3207e8f9497d"), mana_cost: "{2}{R}{R}{W}", type_line: "Legendary Creature — Human God", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6297::RULES.keywords, deck_limit: authored::card_6297::RULES.deck_limit }, effect: authored::card_6297::RULES.checked_effect(), triggers: authored::card_6297::RULES.triggers, activated: authored::card_6297::RULES.activated, enters: authored::card_6297::RULES.enters, entry: authored::card_6297::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 2, 0, 0], generic: 2 }, rules: &authored::card_6297::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Drana and Linvala", oracle_id: Some("7abc2a1b-b758-480b-9415-f8f5369ab52f"), mana_cost: "{1}{W}{W}{B}", type_line: "Legendary Creature — Vampire Angel", oracle_keywords: &["Flying", "Vigilance"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6298::RULES.keywords, deck_limit: authored::card_6298::RULES.deck_limit }, effect: authored::card_6298::RULES.checked_effect(), triggers: authored::card_6298::RULES.triggers, activated: authored::card_6298::RULES.activated, enters: authored::card_6298::RULES.enters, entry: authored::card_6298::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_6298::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Elvish Vatkeeper", oracle_id: Some("b881d61c-d7cf-49af-bed7-3bc657ea1208"), mana_cost: "{1}{B}{G}", type_line: "Creature — Phyrexian Elf", oracle_keywords: &["Incubate", "Transform", "Double"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6299::RULES.keywords, deck_limit: authored::card_6299::RULES.deck_limit }, effect: authored::card_6299::RULES.checked_effect(), triggers: authored::card_6299::RULES.triggers, activated: authored::card_6299::RULES.activated, enters: authored::card_6299::RULES.enters, entry: authored::card_6299::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 1 }, rules: &authored::card_6299::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Errant and Giada", oracle_id: Some("24697554-02fa-48ba-b51d-6bba3f85c293"), mana_cost: "{1}{W}{U}", type_line: "Legendary Creature — Human Angel", oracle_keywords: &["Flying", "Flash"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6300::RULES.keywords, deck_limit: authored::card_6300::RULES.deck_limit }, effect: authored::card_6300::RULES.checked_effect(), triggers: authored::card_6300::RULES.triggers, activated: authored::card_6300::RULES.activated, enters: authored::card_6300::RULES.enters, entry: authored::card_6300::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6300::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ghalta and Mavren", oracle_id: Some("756042c5-e444-45d7-8dc6-ae7c83c98438"), mana_cost: "{3}{G}{G}{W}{W}", type_line: "Legendary Creature — Dinosaur Vampire", oracle_keywords: &["Trample"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6301::RULES.keywords, deck_limit: authored::card_6301::RULES.deck_limit }, effect: authored::card_6301::RULES.checked_effect(), triggers: authored::card_6301::RULES.triggers, activated: authored::card_6301::RULES.activated, enters: authored::card_6301::RULES.enters, entry: authored::card_6301::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 2, 0], generic: 3 }, rules: &authored::card_6301::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Glissa, Herald of Predation", oracle_id: Some("9b10e0f7-9414-4769-85d7-c1cd1c74a9a6"), mana_cost: "{3}{B}{G}", type_line: "Legendary Creature — Phyrexian Zombie Elf", oracle_keywords: &["Incubate", "Transform"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6302::RULES.keywords, deck_limit: authored::card_6302::RULES.deck_limit }, effect: authored::card_6302::RULES.checked_effect(), triggers: authored::card_6302::RULES.triggers, activated: authored::card_6302::RULES.activated, enters: authored::card_6302::RULES.enters, entry: authored::card_6302::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 3 }, rules: &authored::card_6302::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Halo Forager", oracle_id: Some("210d1077-6e60-4f06-a8a4-10b842979ac5"), mana_cost: "{1}{U}{B}", type_line: "Creature — Faerie Rogue", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6303::RULES.keywords, deck_limit: authored::card_6303::RULES.deck_limit }, effect: authored::card_6303::RULES.checked_effect(), triggers: authored::card_6303::RULES.triggers, activated: authored::card_6303::RULES.activated, enters: authored::card_6303::RULES.enters, entry: authored::card_6303::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_6303::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hidetsugu and Kairi", oracle_id: Some("18591d9e-c9f5-4ae8-aee1-8580bc8fa600"), mana_cost: "{2}{U}{U}{B}", type_line: "Legendary Creature — Ogre Demon Dragon", oracle_keywords: &["Flying"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6304::RULES.keywords, deck_limit: authored::card_6304::RULES.deck_limit }, effect: authored::card_6304::RULES.checked_effect(), triggers: authored::card_6304::RULES.triggers, activated: authored::card_6304::RULES.activated, enters: authored::card_6304::RULES.enters, entry: authored::card_6304::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_6304::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Inga and Esika", oracle_id: Some("3431ee42-c34a-4972-9488-41b83ba5f943"), mana_cost: "{2}{G}{U}", type_line: "Legendary Creature — Human God", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6305::RULES.keywords, deck_limit: authored::card_6305::RULES.deck_limit }, effect: authored::card_6305::RULES.checked_effect(), triggers: authored::card_6305::RULES.triggers, activated: authored::card_6305::RULES.activated, enters: authored::card_6305::RULES.enters, entry: authored::card_6305::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_6305::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Alara", oracle_id: Some("8faa4330-07bb-4b65-810a-bbce29d3cd42"), mana_cost: "{W}{U}{B}{R}{G}", type_line: "Battle — Siege", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6306::RULES.keywords, deck_limit: authored::card_6306::RULES.deck_limit }, effect: authored::card_6306::RULES.checked_effect(), triggers: authored::card_6306::RULES.triggers, activated: authored::card_6306::RULES.activated, enters: authored::card_6306::RULES.enters, entry: authored::card_6306::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [1, 1, 1, 1, 1, 0], generic: 0 }, rules: &authored::card_6306::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Amonkhet", oracle_id: Some("fd9b8889-a78a-4cda-9a6b-39f5536c3a0b"), mana_cost: "{1}{U}{B}", type_line: "Battle — Siege", oracle_keywords: &["Transform", "Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6307::RULES.keywords, deck_limit: authored::card_6307::RULES.deck_limit }, effect: authored::card_6307::RULES.checked_effect(), triggers: authored::card_6307::RULES.triggers, activated: authored::card_6307::RULES.activated, enters: authored::card_6307::RULES.enters, entry: authored::card_6307::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_6307::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Azgol", oracle_id: Some("1abcdddd-0022-4dfe-8c15-eb1fa86de614"), mana_cost: "{B}{R}", type_line: "Battle — Siege", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6308::RULES.keywords, deck_limit: authored::card_6308::RULES.deck_limit }, effect: authored::card_6308::RULES.checked_effect(), triggers: authored::card_6308::RULES.triggers, activated: authored::card_6308::RULES.activated, enters: authored::card_6308::RULES.enters, entry: authored::card_6308::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 0 }, rules: &authored::card_6308::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Ergamon", oracle_id: Some("fe84933e-d98f-4cbc-b272-387a80894e31"), mana_cost: "{R}{G}", type_line: "Battle — Siege", oracle_keywords: &["Transform", "Treasure"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6309::RULES.keywords, deck_limit: authored::card_6309::RULES.deck_limit }, effect: authored::card_6309::RULES.checked_effect(), triggers: authored::card_6309::RULES.triggers, activated: authored::card_6309::RULES.activated, enters: authored::card_6309::RULES.enters, entry: authored::card_6309::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 0 }, rules: &authored::card_6309::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Kaladesh", oracle_id: Some("bc6f4f73-e10c-44ae-926d-9e5f6ddc14be"), mana_cost: "{U}{R}", type_line: "Battle — Siege", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6310::RULES.keywords, deck_limit: authored::card_6310::RULES.deck_limit }, effect: authored::card_6310::RULES.checked_effect(), triggers: authored::card_6310::RULES.triggers, activated: authored::card_6310::RULES.activated, enters: authored::card_6310::RULES.enters, entry: authored::card_6310::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_6310::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Kylem", oracle_id: Some("fee0aa18-5103-4814-94e3-87ad3eaf5a6f"), mana_cost: "{2}{R}{W}", type_line: "Battle — Siege", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6311::RULES.keywords, deck_limit: authored::card_6311::RULES.deck_limit }, effect: authored::card_6311::RULES.checked_effect(), triggers: authored::card_6311::RULES.triggers, activated: authored::card_6311::RULES.activated, enters: authored::card_6311::RULES.enters, entry: authored::card_6311::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_6311::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Lorwyn", oracle_id: Some("c877a430-75bc-45ac-b11d-2365d11ed341"), mana_cost: "{4}{B}{G}", type_line: "Battle — Siege", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6312::RULES.keywords, deck_limit: authored::card_6312::RULES.deck_limit }, effect: authored::card_6312::RULES.checked_effect(), triggers: authored::card_6312::RULES.triggers, activated: authored::card_6312::RULES.activated, enters: authored::card_6312::RULES.enters, entry: authored::card_6312::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 4 }, rules: &authored::card_6312::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Moag", oracle_id: Some("a9855326-8958-4b03-b81b-1f9e4d1335b1"), mana_cost: "{2}{G}{W}", type_line: "Battle — Siege", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6313::RULES.keywords, deck_limit: authored::card_6313::RULES.deck_limit }, effect: authored::card_6313::RULES.checked_effect(), triggers: authored::card_6313::RULES.triggers, activated: authored::card_6313::RULES.activated, enters: authored::card_6313::RULES.enters, entry: authored::card_6313::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [1, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_6313::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of New Capenna", oracle_id: Some("530dc119-e266-4525-abe9-7fab599e9de2"), mana_cost: "{W}{B}", type_line: "Battle — Siege", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6314::RULES.keywords, deck_limit: authored::card_6314::RULES.deck_limit }, effect: authored::card_6314::RULES.checked_effect(), triggers: authored::card_6314::RULES.triggers, activated: authored::card_6314::RULES.activated, enters: authored::card_6314::RULES.enters, entry: authored::card_6314::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_6314::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of New Phyrexia", oracle_id: Some("480ea052-87d7-4fea-ac97-b6121b78f863"), mana_cost: "{X}{W}{U}", type_line: "Battle — Siege", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6315::RULES.keywords, deck_limit: authored::card_6315::RULES.deck_limit }, effect: authored::card_6315::RULES.checked_effect(), triggers: authored::card_6315::RULES.triggers, activated: authored::card_6315::RULES.activated, enters: authored::card_6315::RULES.enters, entry: authored::card_6315::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6315::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Pyrulea", oracle_id: Some("323437f5-cc6c-4579-b591-499476dffb3c"), mana_cost: "{G}{U}", type_line: "Battle — Siege", oracle_keywords: &["Transform", "Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6316::RULES.keywords, deck_limit: authored::card_6316::RULES.deck_limit }, effect: authored::card_6316::RULES.checked_effect(), triggers: authored::card_6316::RULES.triggers, activated: authored::card_6316::RULES.activated, enters: authored::card_6316::RULES.enters, entry: authored::card_6316::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_6316::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Tolvada", oracle_id: Some("7f8dad7f-a573-469f-9095-4ba3886b4f0b"), mana_cost: "{3}{W}{B}", type_line: "Battle — Siege", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6317::RULES.keywords, deck_limit: authored::card_6317::RULES.deck_limit }, effect: authored::card_6317::RULES.checked_effect(), triggers: authored::card_6317::RULES.triggers, activated: authored::card_6317::RULES.activated, enters: authored::card_6317::RULES.enters, entry: authored::card_6317::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_6317::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion of Xerex", oracle_id: Some("8b5add91-2e82-4430-bfc5-f4a6366dbbdb"), mana_cost: "{2}{W}{U}", type_line: "Battle — Siege", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6318::RULES.keywords, deck_limit: authored::card_6318::RULES.deck_limit }, effect: authored::card_6318::RULES.checked_effect(), triggers: authored::card_6318::RULES.triggers, activated: authored::card_6318::RULES.activated, enters: authored::card_6318::RULES.enters, entry: authored::card_6318::RULES.entry, kind: 256, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6318::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Joyful Stormsculptor", oracle_id: Some("39867856-c1f3-442a-abe9-53f8f73777d0"), mana_cost: "{3}{U}{R}", type_line: "Creature — Human Shaman", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6319::RULES.keywords, deck_limit: authored::card_6319::RULES.deck_limit }, effect: authored::card_6319::RULES.checked_effect(), triggers: authored::card_6319::RULES.triggers, activated: authored::card_6319::RULES.activated, enters: authored::card_6319::RULES.enters, entry: authored::card_6319::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_6319::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kogla and Yidaro", oracle_id: Some("fe8c2b7e-f80d-4acb-a976-edcf436a78a9"), mana_cost: "{2}{R}{R}{G}{G}", type_line: "Legendary Creature — Ape Dinosaur Turtle", oracle_keywords: &["Fight"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6320::RULES.keywords, deck_limit: authored::card_6320::RULES.deck_limit }, effect: authored::card_6320::RULES.checked_effect(), triggers: authored::card_6320::RULES.triggers, activated: authored::card_6320::RULES.activated, enters: authored::card_6320::RULES.enters, entry: authored::card_6320::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 2, 0], generic: 2 }, rules: &authored::card_6320::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kroxa and Kunoros", oracle_id: Some("56679f06-982b-4f33-9e48-ecc64c802393"), mana_cost: "{3}{R}{W}{B}", type_line: "Legendary Creature — Elder Giant Dog", oracle_keywords: &["Lifelink", "Vigilance", "Menace"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6321::RULES.keywords, deck_limit: authored::card_6321::RULES.deck_limit }, effect: authored::card_6321::RULES.checked_effect(), triggers: authored::card_6321::RULES.triggers, activated: authored::card_6321::RULES.activated, enters: authored::card_6321::RULES.enters, entry: authored::card_6321::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 1, 1, 0, 0], generic: 3 }, rules: &authored::card_6321::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Marshal of Zhalfir", oracle_id: Some("9ad01fb2-2ba7-447a-a5ef-e57d46421635"), mana_cost: "{W}{U}", type_line: "Creature — Human Knight", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6322::RULES.keywords, deck_limit: authored::card_6322::RULES.deck_limit }, effect: authored::card_6322::RULES.checked_effect(), triggers: authored::card_6322::RULES.triggers, activated: authored::card_6322::RULES.activated, enters: authored::card_6322::RULES.enters, entry: authored::card_6322::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6322::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mirror-Shield Hoplite", oracle_id: Some("23f01235-b5a5-4b2e-a90b-b49fc0c7b18d"), mana_cost: "{R}{W}", type_line: "Creature — Human Soldier", oracle_keywords: &["Vigilance"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6323::RULES.keywords, deck_limit: authored::card_6323::RULES.deck_limit }, effect: authored::card_6323::RULES.checked_effect(), triggers: authored::card_6323::RULES.triggers, activated: authored::card_6323::RULES.activated, enters: authored::card_6323::RULES.enters, entry: authored::card_6323::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_6323::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mutagen Connoisseur", oracle_id: Some("07b4f5b5-47ef-43a5-af71-51693d775d4b"), mana_cost: "{1}{G}{U}", type_line: "Creature — Vedalken Mutant", oracle_keywords: &["Flying", "Vigilance", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6324::RULES.keywords, deck_limit: authored::card_6324::RULES.deck_limit }, effect: authored::card_6324::RULES.checked_effect(), triggers: authored::card_6324::RULES.triggers, activated: authored::card_6324::RULES.activated, enters: authored::card_6324::RULES.enters, entry: authored::card_6324::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_6324::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Omnath, Locus of All", oracle_id: Some("26445dc7-8363-4205-aee8-1cafeb4ba4c0"), mana_cost: "{W}{U}{B/P}{R}{G}", type_line: "Legendary Creature — Phyrexian Elemental", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6325::RULES.keywords, deck_limit: authored::card_6325::RULES.deck_limit }, effect: authored::card_6325::RULES.checked_effect(), triggers: authored::card_6325::RULES.triggers, activated: authored::card_6325::RULES.activated, enters: authored::card_6325::RULES.enters, entry: authored::card_6325::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 1, 1, 1, 0], generic: 0 }, rules: &authored::card_6325::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Quintorius, Loremaster", oracle_id: Some("c3d38129-b955-4fb5-8486-095f918935b9"), mana_cost: "{3}{R}{W}", type_line: "Legendary Creature — Elephant Cleric", oracle_keywords: &["Vigilance"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6326::RULES.keywords, deck_limit: authored::card_6326::RULES.deck_limit }, effect: authored::card_6326::RULES.checked_effect(), triggers: authored::card_6326::RULES.triggers, activated: authored::card_6326::RULES.activated, enters: authored::card_6326::RULES.enters, entry: authored::card_6326::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_6326::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rampaging Geoderm", oracle_id: Some("e536e0d2-7117-4ca8-bdb4-e7dd380113c6"), mana_cost: "{2}{R}{G}", type_line: "Creature — Dinosaur Beast", oracle_keywords: &["Haste", "Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6327::RULES.keywords, deck_limit: authored::card_6327::RULES.deck_limit }, effect: authored::card_6327::RULES.checked_effect(), triggers: authored::card_6327::RULES.triggers, activated: authored::card_6327::RULES.activated, enters: authored::card_6327::RULES.enters, entry: authored::card_6327::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 2 }, rules: &authored::card_6327::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rankle and Torbran", oracle_id: Some("80d918b2-3a28-49ad-a485-496658bd7ac3"), mana_cost: "{1}{B}{B}{R}{R}", type_line: "Legendary Creature — Faerie Dwarf", oracle_keywords: &["Flying", "First strike", "Treasure", "Haste"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6328::RULES.keywords, deck_limit: authored::card_6328::RULES.deck_limit }, effect: authored::card_6328::RULES.checked_effect(), triggers: authored::card_6328::RULES.triggers, activated: authored::card_6328::RULES.activated, enters: authored::card_6328::RULES.enters, entry: authored::card_6328::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 2, 0, 0], generic: 1 }, rules: &authored::card_6328::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sculpted Perfection", oracle_id: Some("90fa1303-ad1c-46da-a4d6-4b29ea49b7ca"), mana_cost: "{2}{W}{B}", type_line: "Enchantment", oracle_keywords: &["Incubate", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6329::RULES.keywords, deck_limit: authored::card_6329::RULES.deck_limit }, effect: authored::card_6329::RULES.checked_effect(), triggers: authored::card_6329::RULES.triggers, activated: authored::card_6329::RULES.activated, enters: authored::card_6329::RULES.enters, entry: authored::card_6329::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_6329::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stormclaw Rager", oracle_id: Some("d1a77708-7ddf-4645-bf1e-1d8147a57f23"), mana_cost: "{1}{B}{R}", type_line: "Creature — Ogre Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6330::RULES.keywords, deck_limit: authored::card_6330::RULES.deck_limit }, effect: authored::card_6330::RULES.checked_effect(), triggers: authored::card_6330::RULES.triggers, activated: authored::card_6330::RULES.activated, enters: authored::card_6330::RULES.enters, entry: authored::card_6330::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 1 }, rules: &authored::card_6330::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thalia and The Gitrog Monster", oracle_id: Some("422a76e1-97a2-4a90-b07d-f487a2d8c236"), mana_cost: "{1}{W}{B}{G}", type_line: "Legendary Creature — Human Frog Horror", oracle_keywords: &["First strike", "Deathtouch"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6331::RULES.keywords, deck_limit: authored::card_6331::RULES.deck_limit }, effect: authored::card_6331::RULES.checked_effect(), triggers: authored::card_6331::RULES.triggers, activated: authored::card_6331::RULES.activated, enters: authored::card_6331::RULES.enters, entry: authored::card_6331::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 1, 0, 1, 0], generic: 1 }, rules: &authored::card_6331::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Yargle and Multani", oracle_id: Some("980e1721-3717-4425-95a4-938dbf2ac661"), mana_cost: "{3}{B}{B}{G}", type_line: "Legendary Creature — Frog Spirit Elemental", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6332::RULES.keywords, deck_limit: authored::card_6332::RULES.deck_limit }, effect: authored::card_6332::RULES.checked_effect(), triggers: authored::card_6332::RULES.triggers, activated: authored::card_6332::RULES.activated, enters: authored::card_6332::RULES.enters, entry: authored::card_6332::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 1, 0], generic: 3 }, rules: &authored::card_6332::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Zimone and Dina", oracle_id: Some("5bc66b18-22ac-4138-b527-fa711116e298"), mana_cost: "{B}{G}{U}", type_line: "Legendary Creature — Human Dryad", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6333::RULES.keywords, deck_limit: authored::card_6333::RULES.deck_limit }, effect: authored::card_6333::RULES.checked_effect(), triggers: authored::card_6333::RULES.triggers, activated: authored::card_6333::RULES.activated, enters: authored::card_6333::RULES.enters, entry: authored::card_6333::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 1, 0, 1, 0], generic: 0 }, rules: &authored::card_6333::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Zurgo and Ojutai", oracle_id: Some("941c9acd-2773-456a-88d5-0537735f93c6"), mana_cost: "{2}{U}{R}{W}", type_line: "Legendary Creature — Orc Dragon", oracle_keywords: &["Flying", "Haste"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6334::RULES.keywords, deck_limit: authored::card_6334::RULES.deck_limit }, effect: authored::card_6334::RULES.checked_effect(), triggers: authored::card_6334::RULES.triggers, activated: authored::card_6334::RULES.activated, enters: authored::card_6334::RULES.enters, entry: authored::card_6334::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_6334::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Flywheel Racer", oracle_id: Some("0399b932-2a59-471c-828e-2b16614e0dae"), mana_cost: "{2}", type_line: "Artifact — Vehicle", oracle_keywords: &["Vigilance", "Crew"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6335::RULES.keywords, deck_limit: authored::card_6335::RULES.deck_limit }, effect: authored::card_6335::RULES.checked_effect(), triggers: authored::card_6335::RULES.triggers, activated: authored::card_6335::RULES.activated, enters: authored::card_6335::RULES.enters, entry: authored::card_6335::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6335::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Halo Hopper", oracle_id: Some("f48d30ee-bba6-4449-8c50-caf0d7f06528"), mana_cost: "{3}", type_line: "Artifact Creature — Frog", oracle_keywords: &["Convoke"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6336::RULES.keywords, deck_limit: authored::card_6336::RULES.deck_limit }, effect: authored::card_6336::RULES.checked_effect(), triggers: authored::card_6336::RULES.triggers, activated: authored::card_6336::RULES.activated, enters: authored::card_6336::RULES.enters, entry: authored::card_6336::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6336::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kitesail", oracle_id: Some("b079f9db-974d-4525-a894-57b754ba9dcc"), mana_cost: "{2}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6337::RULES.keywords, deck_limit: authored::card_6337::RULES.deck_limit }, effect: authored::card_6337::RULES.checked_effect(), triggers: authored::card_6337::RULES.triggers, activated: authored::card_6337::RULES.activated, enters: authored::card_6337::RULES.enters, entry: authored::card_6337::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6337::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Phyrexian Archivist", oracle_id: Some("cdef800d-033e-4095-964d-9b6066f9fd36"), mana_cost: "{6}", type_line: "Artifact Creature — Phyrexian Construct", oracle_keywords: &["Reach"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6338::RULES.keywords, deck_limit: authored::card_6338::RULES.deck_limit }, effect: authored::card_6338::RULES.checked_effect(), triggers: authored::card_6338::RULES.triggers, activated: authored::card_6338::RULES.activated, enters: authored::card_6338::RULES.enters, entry: authored::card_6338::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 6 }, rules: &authored::card_6338::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Realmbreaker, the Invasion Tree", oracle_id: Some("77398866-eebb-4091-b566-7726f8194a59"), mana_cost: "{3}", type_line: "Legendary Artifact", oracle_keywords: &["Mill"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6339::RULES.keywords, deck_limit: authored::card_6339::RULES.deck_limit }, effect: authored::card_6339::RULES.checked_effect(), triggers: authored::card_6339::RULES.triggers, activated: authored::card_6339::RULES.activated, enters: authored::card_6339::RULES.enters, entry: authored::card_6339::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6339::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Skittering Surveyor", oracle_id: Some("85364398-923c-4ee9-8519-576fce1c26f7"), mana_cost: "{3}", type_line: "Artifact Creature — Construct", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6340::RULES.keywords, deck_limit: authored::card_6340::RULES.deck_limit }, effect: authored::card_6340::RULES.checked_effect(), triggers: authored::card_6340::RULES.triggers, activated: authored::card_6340::RULES.activated, enters: authored::card_6340::RULES.enters, entry: authored::card_6340::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6340::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sword of Once and Future", oracle_id: Some("1e0cf860-6be6-4b4b-9a67-0c19b6018ae1"), mana_cost: "{3}", type_line: "Artifact — Equipment", oracle_keywords: &["Surveil", "Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6341::RULES.keywords, deck_limit: authored::card_6341::RULES.deck_limit }, effect: authored::card_6341::RULES.checked_effect(), triggers: authored::card_6341::RULES.triggers, activated: authored::card_6341::RULES.activated, enters: authored::card_6341::RULES.enters, entry: authored::card_6341::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6341::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Urn of Godfire", oracle_id: Some("420290d9-7bb9-4e5a-82ec-c777152ccc72"), mana_cost: "{1}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6342::RULES.keywords, deck_limit: authored::card_6342::RULES.deck_limit }, effect: authored::card_6342::RULES.checked_effect(), triggers: authored::card_6342::RULES.triggers, activated: authored::card_6342::RULES.activated, enters: authored::card_6342::RULES.enters, entry: authored::card_6342::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6342::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Essence of Orthodoxy", oracle_id: Some("51329e73-aebe-4f42-a4db-e092b1984a4b"), mana_cost: "{3}{W}{W}", type_line: "Creature — Phyrexian", oracle_keywords: &["Flying", "Incubate", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6343::RULES.keywords, deck_limit: authored::card_6343::RULES.deck_limit }, effect: authored::card_6343::RULES.checked_effect(), triggers: authored::card_6343::RULES.triggers, activated: authored::card_6343::RULES.activated, enters: authored::card_6343::RULES.enters, entry: authored::card_6343::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6343::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Phyrexian Pegasus", oracle_id: Some("30236ff8-f6d5-462d-9a2f-846b2d8a1ca6"), mana_cost: "{2}{W}", type_line: "Creature — Phyrexian Pegasus", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6344::RULES.keywords, deck_limit: authored::card_6344::RULES.deck_limit }, effect: authored::card_6344::RULES.checked_effect(), triggers: authored::card_6344::RULES.triggers, activated: authored::card_6344::RULES.activated, enters: authored::card_6344::RULES.enters, entry: authored::card_6344::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6344::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Seedpod Caretaker", oracle_id: Some("257fbe05-b2cb-493c-a116-49f9000b2384"), mana_cost: "{2}{W}", type_line: "Creature — Phyrexian Cleric", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6345::RULES.keywords, deck_limit: authored::card_6345::RULES.deck_limit }, effect: authored::card_6345::RULES.checked_effect(), triggers: authored::card_6345::RULES.triggers, activated: authored::card_6345::RULES.activated, enters: authored::card_6345::RULES.enters, entry: authored::card_6345::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6345::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Interdisciplinary Mascot", oracle_id: Some("74d9331b-832b-420b-9249-f2a58253a361"), mana_cost: "{6}{U}{U}", type_line: "Creature — Elemental Fractal", oracle_keywords: &["Ward", "Convoke"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6346::RULES.keywords, deck_limit: authored::card_6346::RULES.deck_limit }, effect: authored::card_6346::RULES.checked_effect(), triggers: authored::card_6346::RULES.triggers, activated: authored::card_6346::RULES.activated, enters: authored::card_6346::RULES.enters, entry: authored::card_6346::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 6 }, rules: &authored::card_6346::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Referee Squad", oracle_id: Some("e14532e9-ecc2-4028-b99e-3629533962bc"), mana_cost: "{2}{U}", type_line: "Creature — Homunculus", oracle_keywords: &["Vigilance", "Convoke"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6347::RULES.keywords, deck_limit: authored::card_6347::RULES.deck_limit }, effect: authored::card_6347::RULES.checked_effect(), triggers: authored::card_6347::RULES.triggers, activated: authored::card_6347::RULES.activated, enters: authored::card_6347::RULES.enters, entry: authored::card_6347::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6347::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Zephyr Winder", oracle_id: Some("13c4437e-48a9-4c51-9b76-9e83e3ec362f"), mana_cost: "{1}{U}", type_line: "Creature — Elemental", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6348::RULES.keywords, deck_limit: authored::card_6348::RULES.deck_limit }, effect: authored::card_6348::RULES.checked_effect(), triggers: authored::card_6348::RULES.triggers, activated: authored::card_6348::RULES.activated, enters: authored::card_6348::RULES.enters, entry: authored::card_6348::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6348::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Injector Crocodile", oracle_id: Some("619c7d51-51d1-4467-a58b-4f275ff9df0f"), mana_cost: "{4}{B}{B}", type_line: "Creature — Phyrexian Crocodile", oracle_keywords: &["Incubate", "Transform", "Landcycling", "Typecycling", "Cycling", "Swampcycling"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6349::RULES.keywords, deck_limit: authored::card_6349::RULES.deck_limit }, effect: authored::card_6349::RULES.checked_effect(), triggers: authored::card_6349::RULES.triggers, activated: authored::card_6349::RULES.activated, enters: authored::card_6349::RULES.enters, entry: authored::card_6349::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 4 }, rules: &authored::card_6349::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Seer of Stolen Sight", oracle_id: Some("b2bdccf1-857b-48f8-a9aa-8ef999ef0632"), mana_cost: "{2}{B}", type_line: "Creature — Phyrexian Warlock", oracle_keywords: &["Surveil", "Menace"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6350::RULES.keywords, deck_limit: authored::card_6350::RULES.deck_limit }, effect: authored::card_6350::RULES.checked_effect(), triggers: authored::card_6350::RULES.triggers, activated: authored::card_6350::RULES.activated, enters: authored::card_6350::RULES.enters, entry: authored::card_6350::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_6350::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Terror of Towashi", oracle_id: Some("c4b6dd8f-cdef-413a-a820-ec47e168b3bd"), mana_cost: "{2}{B}{B}", type_line: "Creature — Phyrexian Ogre", oracle_keywords: &["Deathtouch"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6351::RULES.keywords, deck_limit: authored::card_6351::RULES.deck_limit }, effect: authored::card_6351::RULES.checked_effect(), triggers: authored::card_6351::RULES.triggers, activated: authored::card_6351::RULES.activated, enters: authored::card_6351::RULES.enters, entry: authored::card_6351::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 2 }, rules: &authored::card_6351::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Axgard Artisan", oracle_id: Some("ce8ec966-ecff-425e-944c-36dc8d4aef23"), mana_cost: "{1}{R}", type_line: "Creature — Dwarf Artificer", oracle_keywords: &["Treasure"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6352::RULES.keywords, deck_limit: authored::card_6352::RULES.deck_limit }, effect: authored::card_6352::RULES.checked_effect(), triggers: authored::card_6352::RULES.triggers, activated: authored::card_6352::RULES.activated, enters: authored::card_6352::RULES.enters, entry: authored::card_6352::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_6352::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cragsmasher Yeti", oracle_id: Some("57120486-0316-4591-abca-438ab8283d3f"), mana_cost: "{4}{R}{R}", type_line: "Creature — Yeti", oracle_keywords: &["Mountaincycling", "Backup", "Landcycling", "Trample", "Typecycling", "Cycling"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6353::RULES.keywords, deck_limit: authored::card_6353::RULES.deck_limit }, effect: authored::card_6353::RULES.checked_effect(), triggers: authored::card_6353::RULES.triggers, activated: authored::card_6353::RULES.activated, enters: authored::card_6353::RULES.enters, entry: authored::card_6353::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 4 }, rules: &authored::card_6353::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Orthion, Hero of Lavabrink", oracle_id: Some("31895957-5fa8-46dc-a76e-37bbdc6072ad"), mana_cost: "{3}{R}", type_line: "Legendary Creature — Human Soldier", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6354::RULES.keywords, deck_limit: authored::card_6354::RULES.deck_limit }, effect: authored::card_6354::RULES.checked_effect(), triggers: authored::card_6354::RULES.triggers, activated: authored::card_6354::RULES.activated, enters: authored::card_6354::RULES.enters, entry: authored::card_6354::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_6354::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fairgrounds Trumpeter", oracle_id: Some("3dfc6a52-d58c-4455-96fe-ec193743d67a"), mana_cost: "{2}{G}", type_line: "Creature — Elephant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6355::RULES.keywords, deck_limit: authored::card_6355::RULES.deck_limit }, effect: authored::card_6355::RULES.checked_effect(), triggers: authored::card_6355::RULES.triggers, activated: authored::card_6355::RULES.activated, enters: authored::card_6355::RULES.enters, entry: authored::card_6355::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_6355::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ruins Recluse", oracle_id: Some("d99efecd-1419-434b-9de6-5fbb04f57dda"), mana_cost: "{1}{G}", type_line: "Creature — Spider", oracle_keywords: &["Reach", "Deathtouch"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6356::RULES.keywords, deck_limit: authored::card_6356::RULES.deck_limit }, effect: authored::card_6356::RULES.checked_effect(), triggers: authored::card_6356::RULES.triggers, activated: authored::card_6356::RULES.activated, enters: authored::card_6356::RULES.enters, entry: authored::card_6356::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_6356::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Surrak and Goreclaw", oracle_id: Some("95be5f72-1f81-4ec6-9bd9-f0b07bfc874b"), mana_cost: "{4}{G}{G}", type_line: "Legendary Creature — Human Bear", oracle_keywords: &["Trample"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6357::RULES.keywords, deck_limit: authored::card_6357::RULES.deck_limit }, effect: authored::card_6357::RULES.checked_effect(), triggers: authored::card_6357::RULES.triggers, activated: authored::card_6357::RULES.activated, enters: authored::card_6357::RULES.enters, entry: authored::card_6357::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 4 }, rules: &authored::card_6357::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Guildpact Paragon", oracle_id: None, mana_cost: "", type_line: "Artifact Creature — Construct", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6358::RULES.keywords, deck_limit: authored::card_6358::RULES.deck_limit }, effect: authored::card_6358::RULES.checked_effect(), triggers: authored::card_6358::RULES.triggers, activated: authored::card_6358::RULES.activated, enters: authored::card_6358::RULES.enters, entry: authored::card_6358::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6358::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Argent Etchings", oracle_id: None, mana_cost: "", type_line: "Enchantment — Saga", oracle_keywords: &["Incubate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6359::RULES.keywords, deck_limit: authored::card_6359::RULES.deck_limit }, effect: authored::card_6359::RULES.checked_effect(), triggers: authored::card_6359::RULES.triggers, activated: authored::card_6359::RULES.activated, enters: authored::card_6359::RULES.enters, entry: authored::card_6359::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6359::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Heliod, the Warped Eclipse", oracle_id: None, mana_cost: "", type_line: "Legendary Enchantment Creature — Phyrexian God", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6360::RULES.keywords, deck_limit: authored::card_6360::RULES.deck_limit }, effect: authored::card_6360::RULES.checked_effect(), triggers: authored::card_6360::RULES.triggers, activated: authored::card_6360::RULES.activated, enters: authored::card_6360::RULES.enters, entry: authored::card_6360::RULES.entry, kind: 33, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6360::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Belenon War Anthem", oracle_id: None, mana_cost: "", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6361::RULES.keywords, deck_limit: authored::card_6361::RULES.deck_limit }, effect: authored::card_6361::RULES.checked_effect(), triggers: authored::card_6361::RULES.triggers, activated: authored::card_6361::RULES.activated, enters: authored::card_6361::RULES.enters, entry: authored::card_6361::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6361::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Serra Faithkeeper", oracle_id: None, mana_cost: "", type_line: "Creature — Angel", oracle_keywords: &["Flying", "Vigilance"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6362::RULES.keywords, deck_limit: authored::card_6362::RULES.deck_limit }, effect: authored::card_6362::RULES.checked_effect(), triggers: authored::card_6362::RULES.triggers, activated: authored::card_6362::RULES.activated, enters: authored::card_6362::RULES.enters, entry: authored::card_6362::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6362::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lightshield Array", oracle_id: None, mana_cost: "", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6363::RULES.keywords, deck_limit: authored::card_6363::RULES.deck_limit }, effect: authored::card_6363::RULES.checked_effect(), triggers: authored::card_6363::RULES.triggers, activated: authored::card_6363::RULES.activated, enters: authored::card_6363::RULES.enters, entry: authored::card_6363::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6363::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ephara, Ever-Sheltering", oracle_id: None, mana_cost: "", type_line: "Legendary Enchantment Creature — God", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6364::RULES.keywords, deck_limit: authored::card_6364::RULES.deck_limit }, effect: authored::card_6364::RULES.checked_effect(), triggers: authored::card_6364::RULES.triggers, activated: authored::card_6364::RULES.activated, enters: authored::card_6364::RULES.enters, entry: authored::card_6364::RULES.entry, kind: 33, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6364::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Seraph of New Phyrexia", oracle_id: None, mana_cost: "", type_line: "Creature — Phyrexian Angel", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6365::RULES.keywords, deck_limit: authored::card_6365::RULES.deck_limit }, effect: authored::card_6365::RULES.checked_effect(), triggers: authored::card_6365::RULES.triggers, activated: authored::card_6365::RULES.activated, enters: authored::card_6365::RULES.enters, entry: authored::card_6365::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6365::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Furnace-Blessed Conqueror", oracle_id: None, mana_cost: "", type_line: "Creature — Phyrexian Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6366::RULES.keywords, deck_limit: authored::card_6366::RULES.deck_limit }, effect: authored::card_6366::RULES.checked_effect(), triggers: authored::card_6366::RULES.triggers, activated: authored::card_6366::RULES.activated, enters: authored::card_6366::RULES.enters, entry: authored::card_6366::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6366::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Burnished Dunestomper", oracle_id: None, mana_cost: "", type_line: "Creature — Phyrexian Dog Warrior", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6367::RULES.keywords, deck_limit: authored::card_6367::RULES.deck_limit }, effect: authored::card_6367::RULES.checked_effect(), triggers: authored::card_6367::RULES.triggers, activated: authored::card_6367::RULES.activated, enters: authored::card_6367::RULES.enters, entry: authored::card_6367::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6367::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Compleated Conjurer", oracle_id: None, mana_cost: "", type_line: "Creature — Phyrexian Weird", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6368::RULES.keywords, deck_limit: authored::card_6368::RULES.deck_limit }, effect: authored::card_6368::RULES.checked_effect(), triggers: authored::card_6368::RULES.triggers, activated: authored::card_6368::RULES.activated, enters: authored::card_6368::RULES.enters, entry: authored::card_6368::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6368::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invocation of the Founders", oracle_id: None, mana_cost: "", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6369::RULES.keywords, deck_limit: authored::card_6369::RULES.deck_limit }, effect: authored::card_6369::RULES.checked_effect(), triggers: authored::card_6369::RULES.triggers, activated: authored::card_6369::RULES.activated, enters: authored::card_6369::RULES.enters, entry: authored::card_6369::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6369::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rooftop Saboteurs", oracle_id: None, mana_cost: "", type_line: "Creature — Moonfolk Ninja", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6370::RULES.keywords, deck_limit: authored::card_6370::RULES.deck_limit }, effect: authored::card_6370::RULES.checked_effect(), triggers: authored::card_6370::RULES.triggers, activated: authored::card_6370::RULES.activated, enters: authored::card_6370::RULES.enters, entry: authored::card_6370::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6370::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Caetus, Sea Tyrant of Segovia", oracle_id: None, mana_cost: "", type_line: "Legendary Creature — Serpent", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6371::RULES.keywords, deck_limit: authored::card_6371::RULES.deck_limit }, effect: authored::card_6371::RULES.checked_effect(), triggers: authored::card_6371::RULES.triggers, activated: authored::card_6371::RULES.activated, enters: authored::card_6371::RULES.enters, entry: authored::card_6371::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6371::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Overloaded Mage-Ring", oracle_id: None, mana_cost: "", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6372::RULES.keywords, deck_limit: authored::card_6372::RULES.deck_limit }, effect: authored::card_6372::RULES.checked_effect(), triggers: authored::card_6372::RULES.triggers, activated: authored::card_6372::RULES.activated, enters: authored::card_6372::RULES.enters, entry: authored::card_6372::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6372::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Great Synthesis", oracle_id: None, mana_cost: "", type_line: "Enchantment — Saga", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6373::RULES.keywords, deck_limit: authored::card_6373::RULES.deck_limit }, effect: authored::card_6373::RULES.checked_effect(), triggers: authored::card_6373::RULES.triggers, activated: authored::card_6373::RULES.activated, enters: authored::card_6373::RULES.enters, entry: authored::card_6373::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6373::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Order of the Alabaster Host", oracle_id: None, mana_cost: "", type_line: "Creature — Phyrexian Knight", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6374::RULES.keywords, deck_limit: authored::card_6374::RULES.deck_limit }, effect: authored::card_6374::RULES.checked_effect(), triggers: authored::card_6374::RULES.triggers, activated: authored::card_6374::RULES.activated, enters: authored::card_6374::RULES.enters, entry: authored::card_6374::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6374::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rona, Tolarian Obliterator", oracle_id: None, mana_cost: "", type_line: "Legendary Creature — Phyrexian Wizard", oracle_keywords: &["Trample"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6375::RULES.keywords, deck_limit: authored::card_6375::RULES.deck_limit }, effect: authored::card_6375::RULES.checked_effect(), triggers: authored::card_6375::RULES.triggers, activated: authored::card_6375::RULES.activated, enters: authored::card_6375::RULES.enters, entry: authored::card_6375::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6375::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Skyclave Invader", oracle_id: None, mana_cost: "", type_line: "Creature — Phyrexian Merfolk Scout", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6376::RULES.keywords, deck_limit: authored::card_6376::RULES.deck_limit }, effect: authored::card_6376::RULES.checked_effect(), triggers: authored::card_6376::RULES.triggers, activated: authored::card_6376::RULES.activated, enters: authored::card_6376::RULES.enters, entry: authored::card_6376::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6376::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gitaxian Mindstinger", oracle_id: None, mana_cost: "", type_line: "Creature — Phyrexian Rogue", oracle_keywords: &["Deathtouch"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6377::RULES.keywords, deck_limit: authored::card_6377::RULES.deck_limit }, effect: authored::card_6377::RULES.checked_effect(), triggers: authored::card_6377::RULES.triggers, activated: authored::card_6377::RULES.activated, enters: authored::card_6377::RULES.enters, entry: authored::card_6377::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6377::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ayara, Furnace Queen", oracle_id: None, mana_cost: "", type_line: "Legendary Creature — Phyrexian Elf Noble", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6378::RULES.keywords, deck_limit: authored::card_6378::RULES.deck_limit }, effect: authored::card_6378::RULES.checked_effect(), triggers: authored::card_6378::RULES.triggers, activated: authored::card_6378::RULES.activated, enters: authored::card_6378::RULES.enters, entry: authored::card_6378::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6378::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Blightsower Thallid", oracle_id: None, mana_cost: "", type_line: "Creature — Phyrexian Fungus", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6379::RULES.keywords, deck_limit: authored::card_6379::RULES.deck_limit }, effect: authored::card_6379::RULES.checked_effect(), triggers: authored::card_6379::RULES.triggers, activated: authored::card_6379::RULES.activated, enters: authored::card_6379::RULES.enters, entry: authored::card_6379::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6379::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Prickle Faeries", oracle_id: None, mana_cost: "", type_line: "Creature — Faerie", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6380::RULES.keywords, deck_limit: authored::card_6380::RULES.deck_limit }, effect: authored::card_6380::RULES.checked_effect(), triggers: authored::card_6380::RULES.triggers, activated: authored::card_6380::RULES.activated, enters: authored::card_6380::RULES.enters, entry: authored::card_6380::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6380::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Marchesa, Resolute Monarch", oracle_id: None, mana_cost: "", type_line: "Legendary Creature — Human Noble", oracle_keywords: &["Menace", "Deathtouch"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6381::RULES.keywords, deck_limit: authored::card_6381::RULES.deck_limit }, effect: authored::card_6381::RULES.checked_effect(), triggers: authored::card_6381::RULES.triggers, activated: authored::card_6381::RULES.activated, enters: authored::card_6381::RULES.enters, entry: authored::card_6381::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6381::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deluge of the Dead", oracle_id: None, mana_cost: "", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6382::RULES.keywords, deck_limit: authored::card_6382::RULES.deck_limit }, effect: authored::card_6382::RULES.checked_effect(), triggers: authored::card_6382::RULES.triggers, activated: authored::card_6382::RULES.activated, enters: authored::card_6382::RULES.enters, entry: authored::card_6382::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6382::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Grandmother Ravi Sengir", oracle_id: None, mana_cost: "", type_line: "Legendary Creature — Human Wizard", oracle_keywords: &["Flying"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6383::RULES.keywords, deck_limit: authored::card_6383::RULES.deck_limit }, effect: authored::card_6383::RULES.checked_effect(), triggers: authored::card_6383::RULES.triggers, activated: authored::card_6383::RULES.activated, enters: authored::card_6383::RULES.enters, entry: authored::card_6383::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6383::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hideous Fleshwheeler", oracle_id: None, mana_cost: "", type_line: "Creature — Phyrexian Rat", oracle_keywords: &["Menace"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6384::RULES.keywords, deck_limit: authored::card_6384::RULES.deck_limit }, effect: authored::card_6384::RULES.checked_effect(), triggers: authored::card_6384::RULES.triggers, activated: authored::card_6384::RULES.activated, enters: authored::card_6384::RULES.enters, entry: authored::card_6384::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6384::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The True Scriptures", oracle_id: None, mana_cost: "", type_line: "Enchantment — Saga", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6385::RULES.keywords, deck_limit: authored::card_6385::RULES.deck_limit }, effect: authored::card_6385::RULES.checked_effect(), triggers: authored::card_6385::RULES.triggers, activated: authored::card_6385::RULES.activated, enters: authored::card_6385::RULES.enters, entry: authored::card_6385::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6385::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Etali, Primal Sickness", oracle_id: None, mana_cost: "", type_line: "Legendary Creature — Phyrexian Elder Dinosaur", oracle_keywords: &["Indestructible", "Trample"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6386::RULES.keywords, deck_limit: authored::card_6386::RULES.deck_limit }, effect: authored::card_6386::RULES.checked_effect(), triggers: authored::card_6386::RULES.triggers, activated: authored::card_6386::RULES.activated, enters: authored::card_6386::RULES.enters, entry: authored::card_6386::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6386::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Phyrexian Skyflayer", oracle_id: None, mana_cost: "", type_line: "Creature — Phyrexian Artificer", oracle_keywords: &["Flying", "Haste"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6387::RULES.keywords, deck_limit: authored::card_6387::RULES.deck_limit }, effect: authored::card_6387::RULES.checked_effect(), triggers: authored::card_6387::RULES.triggers, activated: authored::card_6387::RULES.activated, enters: authored::card_6387::RULES.enters, entry: authored::card_6387::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6387::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pyre of the World Tree", oracle_id: None, mana_cost: "", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6388::RULES.keywords, deck_limit: authored::card_6388::RULES.deck_limit }, effect: authored::card_6388::RULES.checked_effect(), triggers: authored::card_6388::RULES.triggers, activated: authored::card_6388::RULES.activated, enters: authored::card_6388::RULES.enters, entry: authored::card_6388::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6388::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Refraction Elemental", oracle_id: None, mana_cost: "", type_line: "Creature — Elemental", oracle_keywords: &["Ward"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6389::RULES.keywords, deck_limit: authored::card_6389::RULES.deck_limit }, effect: authored::card_6389::RULES.checked_effect(), triggers: authored::card_6389::RULES.triggers, activated: authored::card_6389::RULES.activated, enters: authored::card_6389::RULES.enters, entry: authored::card_6389::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6389::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kyren Flamewright", oracle_id: None, mana_cost: "", type_line: "Creature — Goblin Spellshaper", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6390::RULES.keywords, deck_limit: authored::card_6390::RULES.deck_limit }, effect: authored::card_6390::RULES.checked_effect(), triggers: authored::card_6390::RULES.triggers, activated: authored::card_6390::RULES.activated, enters: authored::card_6390::RULES.enters, entry: authored::card_6390::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6390::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Disciples of the Inferno", oracle_id: None, mana_cost: "", type_line: "Creature — Human Monk", oracle_keywords: &["Prowess"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6391::RULES.keywords, deck_limit: authored::card_6391::RULES.deck_limit }, effect: authored::card_6391::RULES.checked_effect(), triggers: authored::card_6391::RULES.triggers, activated: authored::card_6391::RULES.activated, enters: authored::card_6391::RULES.enters, entry: authored::card_6391::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6391::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Defiant Thundermaw", oracle_id: None, mana_cost: "", type_line: "Creature — Dragon", oracle_keywords: &["Flying", "Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6392::RULES.keywords, deck_limit: authored::card_6392::RULES.deck_limit }, effect: authored::card_6392::RULES.checked_effect(), triggers: authored::card_6392::RULES.triggers, activated: authored::card_6392::RULES.activated, enters: authored::card_6392::RULES.enters, entry: authored::card_6392::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6392::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gitaxian Spellstalker", oracle_id: None, mana_cost: "", type_line: "Creature — Phyrexian Jackal", oracle_keywords: &["Prowess", "Trample", "Ward"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6393::RULES.keywords, deck_limit: authored::card_6393::RULES.deck_limit }, effect: authored::card_6393::RULES.checked_effect(), triggers: authored::card_6393::RULES.triggers, activated: authored::card_6393::RULES.activated, enters: authored::card_6393::RULES.enters, entry: authored::card_6393::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6393::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Glistening Goremonger", oracle_id: None, mana_cost: "", type_line: "Creature — Phyrexian Devil", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6394::RULES.keywords, deck_limit: authored::card_6394::RULES.deck_limit }, effect: authored::card_6394::RULES.checked_effect(), triggers: authored::card_6394::RULES.triggers, activated: authored::card_6394::RULES.activated, enters: authored::card_6394::RULES.enters, entry: authored::card_6394::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6394::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Great Work", oracle_id: None, mana_cost: "", type_line: "Enchantment — Saga", oracle_keywords: &["Treasure"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6395::RULES.keywords, deck_limit: authored::card_6395::RULES.deck_limit }, effect: authored::card_6395::RULES.checked_effect(), triggers: authored::card_6395::RULES.triggers, activated: authored::card_6395::RULES.activated, enters: authored::card_6395::RULES.enters, entry: authored::card_6395::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6395::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Plated Kilnbeast", oracle_id: None, mana_cost: "", type_line: "Creature — Phyrexian Beast", oracle_keywords: &["Menace"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6396::RULES.keywords, deck_limit: authored::card_6396::RULES.deck_limit }, effect: authored::card_6396::RULES.checked_effect(), triggers: authored::card_6396::RULES.triggers, activated: authored::card_6396::RULES.activated, enters: authored::card_6396::RULES.enters, entry: authored::card_6396::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6396::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Chrome Host Hulk", oracle_id: None, mana_cost: "", type_line: "Creature — Phyrexian Troll", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6397::RULES.keywords, deck_limit: authored::card_6397::RULES.deck_limit }, effect: authored::card_6397::RULES.checked_effect(), triggers: authored::card_6397::RULES.triggers, activated: authored::card_6397::RULES.activated, enters: authored::card_6397::RULES.enters, entry: authored::card_6397::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6397::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Malady Invoker", oracle_id: None, mana_cost: "", type_line: "Creature — Phyrexian Treefolk", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6398::RULES.keywords, deck_limit: authored::card_6398::RULES.deck_limit }, effect: authored::card_6398::RULES.checked_effect(), triggers: authored::card_6398::RULES.triggers, activated: authored::card_6398::RULES.activated, enters: authored::card_6398::RULES.enters, entry: authored::card_6398::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6398::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Zilortha, Apex of Ikoria", oracle_id: None, mana_cost: "", type_line: "Legendary Creature — Dinosaur", oracle_keywords: &["Reach"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6399::RULES.keywords, deck_limit: authored::card_6399::RULES.deck_limit }, effect: authored::card_6399::RULES.checked_effect(), triggers: authored::card_6399::RULES.triggers, activated: authored::card_6399::RULES.activated, enters: authored::card_6399::RULES.enters, entry: authored::card_6399::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6399::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Belligerent Regisaur", oracle_id: None, mana_cost: "", type_line: "Creature — Dinosaur", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6400::RULES.keywords, deck_limit: authored::card_6400::RULES.deck_limit }, effect: authored::card_6400::RULES.checked_effect(), triggers: authored::card_6400::RULES.triggers, activated: authored::card_6400::RULES.activated, enters: authored::card_6400::RULES.enters, entry: authored::card_6400::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6400::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Primordial Plasm", oracle_id: None, mana_cost: "", type_line: "Creature — Ooze", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6401::RULES.keywords, deck_limit: authored::card_6401::RULES.deck_limit }, effect: authored::card_6401::RULES.checked_effect(), triggers: authored::card_6401::RULES.triggers, activated: authored::card_6401::RULES.activated, enters: authored::card_6401::RULES.enters, entry: authored::card_6401::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6401::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Leyline Surge", oracle_id: None, mana_cost: "", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6402::RULES.keywords, deck_limit: authored::card_6402::RULES.deck_limit }, effect: authored::card_6402::RULES.checked_effect(), triggers: authored::card_6402::RULES.triggers, activated: authored::card_6402::RULES.activated, enters: authored::card_6402::RULES.enters, entry: authored::card_6402::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6402::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Awakened Skyclave", oracle_id: None, mana_cost: "", type_line: "Creature — Elemental", oracle_keywords: &["Vigilance", "Haste"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6403::RULES.keywords, deck_limit: authored::card_6403::RULES.deck_limit }, effect: authored::card_6403::RULES.checked_effect(), triggers: authored::card_6403::RULES.triggers, activated: authored::card_6403::RULES.activated, enters: authored::card_6403::RULES.enters, entry: authored::card_6403::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6403::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Polukranos, Engine of Ruin", oracle_id: None, mana_cost: "", type_line: "Legendary Creature — Phyrexian Hydra", oracle_keywords: &["Lifelink", "Reach"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6404::RULES.keywords, deck_limit: authored::card_6404::RULES.deck_limit }, effect: authored::card_6404::RULES.checked_effect(), triggers: authored::card_6404::RULES.triggers, activated: authored::card_6404::RULES.activated, enters: authored::card_6404::RULES.enters, entry: authored::card_6404::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6404::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Grand Evolution", oracle_id: None, mana_cost: "", type_line: "Enchantment — Saga", oracle_keywords: &["Fight", "Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6405::RULES.keywords, deck_limit: authored::card_6405::RULES.deck_limit }, effect: authored::card_6405::RULES.checked_effect(), triggers: authored::card_6405::RULES.triggers, activated: authored::card_6405::RULES.activated, enters: authored::card_6405::RULES.enters, entry: authored::card_6405::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6405::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Awaken the Maelstrom", oracle_id: None, mana_cost: "", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6406::RULES.keywords, deck_limit: authored::card_6406::RULES.deck_limit }, effect: authored::card_6406::RULES.checked_effect(), triggers: authored::card_6406::RULES.triggers, activated: authored::card_6406::RULES.activated, enters: authored::card_6406::RULES.enters, entry: authored::card_6406::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6406::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lazotep Convert", oracle_id: None, mana_cost: "", type_line: "Creature — Zombie", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6407::RULES.keywords, deck_limit: authored::card_6407::RULES.deck_limit }, effect: authored::card_6407::RULES.checked_effect(), triggers: authored::card_6407::RULES.triggers, activated: authored::card_6407::RULES.activated, enters: authored::card_6407::RULES.enters, entry: authored::card_6407::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6407::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ashen Reaper", oracle_id: None, mana_cost: "", type_line: "Creature — Zombie Elemental", oracle_keywords: &["Menace"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6408::RULES.keywords, deck_limit: authored::card_6408::RULES.deck_limit }, effect: authored::card_6408::RULES.checked_effect(), triggers: authored::card_6408::RULES.triggers, activated: authored::card_6408::RULES.activated, enters: authored::card_6408::RULES.enters, entry: authored::card_6408::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6408::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Truga Cliffcharger", oracle_id: None, mana_cost: "", type_line: "Creature — Rhino", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6409::RULES.keywords, deck_limit: authored::card_6409::RULES.deck_limit }, effect: authored::card_6409::RULES.checked_effect(), triggers: authored::card_6409::RULES.triggers, activated: authored::card_6409::RULES.activated, enters: authored::card_6409::RULES.enters, entry: authored::card_6409::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6409::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aetherwing, Golden-Scale Flagship", oracle_id: None, mana_cost: "", type_line: "Legendary Artifact — Vehicle", oracle_keywords: &["Flying", "Crew"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6410::RULES.keywords, deck_limit: authored::card_6410::RULES.deck_limit }, effect: authored::card_6410::RULES.checked_effect(), triggers: authored::card_6410::RULES.triggers, activated: authored::card_6410::RULES.activated, enters: authored::card_6410::RULES.enters, entry: authored::card_6410::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6410::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Valor's Reach Tag Team", oracle_id: None, mana_cost: "", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6411::RULES.keywords, deck_limit: authored::card_6411::RULES.deck_limit }, effect: authored::card_6411::RULES.checked_effect(), triggers: authored::card_6411::RULES.triggers, activated: authored::card_6411::RULES.activated, enters: authored::card_6411::RULES.enters, entry: authored::card_6411::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6411::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Winnowing Forces", oracle_id: None, mana_cost: "", type_line: "Creature — Elf Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6412::RULES.keywords, deck_limit: authored::card_6412::RULES.deck_limit }, effect: authored::card_6412::RULES.checked_effect(), triggers: authored::card_6412::RULES.triggers, activated: authored::card_6412::RULES.activated, enters: authored::card_6412::RULES.enters, entry: authored::card_6412::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6412::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bloomwielder Dryads", oracle_id: None, mana_cost: "", type_line: "Creature — Dryad", oracle_keywords: &["Ward"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6413::RULES.keywords, deck_limit: authored::card_6413::RULES.deck_limit }, effect: authored::card_6413::RULES.checked_effect(), triggers: authored::card_6413::RULES.triggers, activated: authored::card_6413::RULES.activated, enters: authored::card_6413::RULES.enters, entry: authored::card_6413::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6413::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Holy Frazzle-Cannon", oracle_id: None, mana_cost: "", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6414::RULES.keywords, deck_limit: authored::card_6414::RULES.deck_limit }, effect: authored::card_6414::RULES.checked_effect(), triggers: authored::card_6414::RULES.triggers, activated: authored::card_6414::RULES.activated, enters: authored::card_6414::RULES.enters, entry: authored::card_6414::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6414::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Teferi Akosa of Zhalfir", oracle_id: None, mana_cost: "", type_line: "Legendary Planeswalker — Teferi", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6415::RULES.keywords, deck_limit: authored::card_6415::RULES.deck_limit }, effect: authored::card_6415::RULES.checked_effect(), triggers: authored::card_6415::RULES.triggers, activated: authored::card_6415::RULES.activated, enters: authored::card_6415::RULES.enters, entry: authored::card_6415::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6415::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gargantuan Slabhorn", oracle_id: None, mana_cost: "", type_line: "Creature — Beast", oracle_keywords: &["Trample", "Ward"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6416::RULES.keywords, deck_limit: authored::card_6416::RULES.deck_limit }, effect: authored::card_6416::RULES.checked_effect(), triggers: authored::card_6416::RULES.triggers, activated: authored::card_6416::RULES.activated, enters: authored::card_6416::RULES.enters, entry: authored::card_6416::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6416::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Broken Sky", oracle_id: None, mana_cost: "", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6417::RULES.keywords, deck_limit: authored::card_6417::RULES.deck_limit }, effect: authored::card_6417::RULES.checked_effect(), triggers: authored::card_6417::RULES.triggers, activated: authored::card_6417::RULES.activated, enters: authored::card_6417::RULES.enters, entry: authored::card_6417::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6417::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vertex Paladin", oracle_id: None, mana_cost: "", type_line: "Creature — Angel Knight", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6418::RULES.keywords, deck_limit: authored::card_6418::RULES.deck_limit }, effect: authored::card_6418::RULES.checked_effect(), triggers: authored::card_6418::RULES.triggers, activated: authored::card_6418::RULES.activated, enters: authored::card_6418::RULES.enters, entry: authored::card_6418::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6418::RULES },
];
}
pub use cards::ENTRIES;
