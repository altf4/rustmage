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
pub(super) mod card_17718 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/token_gremlin.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17719 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/token_ragavan.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17720 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/token_etherium_cell.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17721 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/emblem_tezzeret_the_schemer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17722 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/aethersphere_harvester.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17723 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/barricade_breaker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17724 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/cogwork_assembler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17725 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/consulate_dreadnought.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17726 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/consulate_turret.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17727 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/crackdown_construct.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17728 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/daredevil_dragster.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17729 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/gonti_s_aether_heart.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17730 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/heart_of_kiran.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17731 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/hope_of_ghirapur.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17732 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/inspiring_statuary.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17733 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/lifecrafter_s_bestiary.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17734 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/merchant_s_dockhand.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17735 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/metallic_mimic.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17736 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/pacification_array.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17737 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/paradox_engine.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17738 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/peacewalker_colossus.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17739 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/planar_bridge.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17740 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/reservoir_walker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17741 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/scrap_trawler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17742 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/servo_schematic.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17743 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/spire_of_industry.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17744 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/tezzeret_s_simulacrum.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17745 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/treasure_keeper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17746 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/untethered_express.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17747 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/walking_ballista.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17748 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/aerial_modification.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17749 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/aeronaut_admiral.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17750 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/aether_inspector.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17751 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/aether_swooper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17752 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/aethergeode_miner.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17753 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/aethertide_whale.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17754 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/airdrop_aeronauts.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17755 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/baral_s_expertise.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17756 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/baral_chief_of_compliance.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17757 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/call_for_unity.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17758 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/consulate_crackdown.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17759 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/deadeye_harpooner.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17760 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/deft_dismissal.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17761 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/disallow.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17762 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/efficient_construction.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17763 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/exquisite_archangel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17764 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/felidar_guardian.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17765 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/hinterland_drake.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17766 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/illusionist_s_stratagem.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17767 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/mechanized_production.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17768 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/quicksmith_spy.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17769 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/restoration_specialist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17770 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/salvage_scuttler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17771 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/shielded_aether_thief.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17772 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/shipwreck_moray.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17773 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/skyship_plunderer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17774 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/solemn_recruit.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17775 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/spire_patrol.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17776 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/sram_s_expertise.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17777 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/sram_senior_edificer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17778 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/thopter_arrest.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17779 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/trophy_mage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17780 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/whir_of_invention.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17781 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/wind_kin_raiders.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17782 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/aether_chaser.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17783 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/aether_poisoner.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17784 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/battle_at_the_bridge.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17785 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/chandra_s_revolution.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17786 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/enraged_giant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17787 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/fatal_push.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17788 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/foundry_hornet.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17789 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/freejam_regent.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17790 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/gifted_aetherborn.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17791 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/glint_sleeve_siphoner.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17792 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/gonti_s_machinations.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17793 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/gremlin_infestation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17794 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/herald_of_anguish.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17795 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/indomitable_creativity.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17796 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/invigorated_rampage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17797 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/ironclad_revolutionary.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17798 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/kari_zev_s_expertise.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17799 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/kari_zev_skyship_raider.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17800 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/lightning_runner.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17801 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/midnight_entourage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17802 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/perilous_predicament.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17803 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/pia_s_revolution.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17804 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/quicksmith_rebel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17805 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/ravenous_intruder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17806 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/reckless_racer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17807 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/release_the_gremlins.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17808 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/scrapper_champion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17809 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/secret_salvage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17810 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/siege_modification.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17811 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/sly_requisitioner.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17812 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/vengeful_rebel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17813 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/weldfast_engineer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17814 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/yahenni_s_expertise.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17815 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/yahenni_undying_partisan.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17816 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/aether_herder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17817 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/aetherstream_leopard.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17818 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/aetherwind_basker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17819 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/aid_from_the_cowl.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17820 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/ajani_unyielding.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17821 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/ajani_s_aid.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17822 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/ajani_s_comrade.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17823 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/ajani_valiant_protector.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17824 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/dark_intimations.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17825 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/greenbelt_rampager.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17826 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/greenwheel_liberator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17827 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/hidden_herbalists.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17828 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/hidden_stockpile.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17829 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/highspire_infusion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17830 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/lifecraft_awakening.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17831 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/maulfist_revolutionary.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17832 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/maverick_thopterist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17833 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/monstrous_onslaught.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17834 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/narnam_renegade.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17835 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/oath_of_ajani.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17836 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/outland_boar.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17837 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/peema_aether_seer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17838 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/renegade_rallier.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17839 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/renegade_wheelsmith.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17840 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/ridgescale_tusker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17841 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/rishkar_s_expertise.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17842 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/rishkar_peema_renegade.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17843 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/rogue_refiner.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17844 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/scrounging_bandar.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17845 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/tezzeret_the_schemer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17846 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/tezzeret_s_betrayal.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17847 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/tezzeret_s_touch.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17848 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/tezzeret_master_of_metal.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17849 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/aer/winding_constrictor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
}
#[rustfmt::skip]
pub static ENTRIES: [CatalogueEntry; 132] = [
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/aer-gremlin", oracle_id: None, mana_cost: "", type_line: "Creature — Gremlin", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17718::RULES.keywords, deck_limit: authored::card_17718::RULES.deck_limit }, effect: authored::card_17718::RULES.checked_effect(), triggers: authored::card_17718::RULES.triggers, activated: authored::card_17718::RULES.activated, enters: authored::card_17718::RULES.enters, entry: authored::card_17718::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17718::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/aer-ragavan", oracle_id: None, mana_cost: "", type_line: "Legendary Creature — Monkey", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17719::RULES.keywords, deck_limit: authored::card_17719::RULES.deck_limit }, effect: authored::card_17719::RULES.checked_effect(), triggers: authored::card_17719::RULES.triggers, activated: authored::card_17719::RULES.activated, enters: authored::card_17719::RULES.enters, entry: authored::card_17719::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17719::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/aer-etherium-cell", oracle_id: None, mana_cost: "", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17720::RULES.keywords, deck_limit: authored::card_17720::RULES.deck_limit }, effect: authored::card_17720::RULES.checked_effect(), triggers: authored::card_17720::RULES.triggers, activated: authored::card_17720::RULES.activated, enters: authored::card_17720::RULES.enters, entry: authored::card_17720::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17720::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@emblem/aer-tezzeret-the-schemer", oracle_id: None, mana_cost: "", type_line: "Emblem — Tezzeret", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17721::RULES.keywords, deck_limit: authored::card_17721::RULES.deck_limit }, effect: authored::card_17721::RULES.checked_effect(), triggers: authored::card_17721::RULES.triggers, activated: authored::card_17721::RULES.activated, enters: authored::card_17721::RULES.enters, entry: authored::card_17721::RULES.entry, kind: 0, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17721::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aethersphere Harvester", oracle_id: Some("7b3e74ad-0179-480b-871c-9e3bc30a43ff"), mana_cost: "{3}", type_line: "Artifact — Vehicle", oracle_keywords: &["Flying", "Crew"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17722::RULES.keywords, deck_limit: authored::card_17722::RULES.deck_limit }, effect: authored::card_17722::RULES.checked_effect(), triggers: authored::card_17722::RULES.triggers, activated: authored::card_17722::RULES.activated, enters: authored::card_17722::RULES.enters, entry: authored::card_17722::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17722::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Barricade Breaker", oracle_id: Some("93491d5c-8579-42ed-a700-e5c6f4238dea"), mana_cost: "{7}", type_line: "Artifact Creature — Juggernaut", oracle_keywords: &["Improvise"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17723::RULES.keywords, deck_limit: authored::card_17723::RULES.deck_limit }, effect: authored::card_17723::RULES.checked_effect(), triggers: authored::card_17723::RULES.triggers, activated: authored::card_17723::RULES.activated, enters: authored::card_17723::RULES.enters, entry: authored::card_17723::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 7 }, rules: &authored::card_17723::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cogwork Assembler", oracle_id: Some("01cebebb-050c-4b69-8a13-c569183a3cc3"), mana_cost: "{3}", type_line: "Artifact Creature — Assembly-Worker", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17724::RULES.keywords, deck_limit: authored::card_17724::RULES.deck_limit }, effect: authored::card_17724::RULES.checked_effect(), triggers: authored::card_17724::RULES.triggers, activated: authored::card_17724::RULES.activated, enters: authored::card_17724::RULES.enters, entry: authored::card_17724::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17724::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Consulate Dreadnought", oracle_id: Some("bc822c9a-633f-4830-9cb3-9af6a80622e4"), mana_cost: "{1}", type_line: "Artifact — Vehicle", oracle_keywords: &["Crew"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17725::RULES.keywords, deck_limit: authored::card_17725::RULES.deck_limit }, effect: authored::card_17725::RULES.checked_effect(), triggers: authored::card_17725::RULES.triggers, activated: authored::card_17725::RULES.activated, enters: authored::card_17725::RULES.enters, entry: authored::card_17725::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17725::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Consulate Turret", oracle_id: Some("14d71432-c2e6-4c81-92ef-cf98e1fcf5f8"), mana_cost: "{3}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17726::RULES.keywords, deck_limit: authored::card_17726::RULES.deck_limit }, effect: authored::card_17726::RULES.checked_effect(), triggers: authored::card_17726::RULES.triggers, activated: authored::card_17726::RULES.activated, enters: authored::card_17726::RULES.enters, entry: authored::card_17726::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17726::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Crackdown Construct", oracle_id: Some("bccbd5ae-4e3f-43ee-a51b-d0ec2c645238"), mana_cost: "{4}", type_line: "Artifact Creature — Construct", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17727::RULES.keywords, deck_limit: authored::card_17727::RULES.deck_limit }, effect: authored::card_17727::RULES.checked_effect(), triggers: authored::card_17727::RULES.triggers, activated: authored::card_17727::RULES.activated, enters: authored::card_17727::RULES.enters, entry: authored::card_17727::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_17727::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Daredevil Dragster", oracle_id: Some("6aa96a6e-9a88-4662-aa26-b4c16c0ef650"), mana_cost: "{3}", type_line: "Artifact — Vehicle", oracle_keywords: &["Crew"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17728::RULES.keywords, deck_limit: authored::card_17728::RULES.deck_limit }, effect: authored::card_17728::RULES.checked_effect(), triggers: authored::card_17728::RULES.triggers, activated: authored::card_17728::RULES.activated, enters: authored::card_17728::RULES.enters, entry: authored::card_17728::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17728::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gonti's Aether Heart", oracle_id: Some("69428825-3c40-486d-b051-14e97a598ce6"), mana_cost: "{6}", type_line: "Legendary Artifact", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17729::RULES.keywords, deck_limit: authored::card_17729::RULES.deck_limit }, effect: authored::card_17729::RULES.checked_effect(), triggers: authored::card_17729::RULES.triggers, activated: authored::card_17729::RULES.activated, enters: authored::card_17729::RULES.enters, entry: authored::card_17729::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 6 }, rules: &authored::card_17729::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Heart of Kiran", oracle_id: Some("e2ee410f-2467-4f1f-84a0-8a79faedc0b3"), mana_cost: "{2}", type_line: "Legendary Artifact — Vehicle", oracle_keywords: &["Flying", "Vigilance", "Crew"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17730::RULES.keywords, deck_limit: authored::card_17730::RULES.deck_limit }, effect: authored::card_17730::RULES.checked_effect(), triggers: authored::card_17730::RULES.triggers, activated: authored::card_17730::RULES.activated, enters: authored::card_17730::RULES.enters, entry: authored::card_17730::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17730::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hope of Ghirapur", oracle_id: Some("1a20e805-c80b-4710-917b-706d29ec395e"), mana_cost: "{1}", type_line: "Legendary Artifact Creature — Thopter", oracle_keywords: &["Flying"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17731::RULES.keywords, deck_limit: authored::card_17731::RULES.deck_limit }, effect: authored::card_17731::RULES.checked_effect(), triggers: authored::card_17731::RULES.triggers, activated: authored::card_17731::RULES.activated, enters: authored::card_17731::RULES.enters, entry: authored::card_17731::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17731::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Inspiring Statuary", oracle_id: Some("78b2b68d-6e27-49f3-8373-6e19faf6f679"), mana_cost: "{3}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17732::RULES.keywords, deck_limit: authored::card_17732::RULES.deck_limit }, effect: authored::card_17732::RULES.checked_effect(), triggers: authored::card_17732::RULES.triggers, activated: authored::card_17732::RULES.activated, enters: authored::card_17732::RULES.enters, entry: authored::card_17732::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17732::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lifecrafter's Bestiary", oracle_id: Some("5f2a3797-28aa-4c7a-ba2b-fd243a1747fd"), mana_cost: "{3}", type_line: "Artifact", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17733::RULES.keywords, deck_limit: authored::card_17733::RULES.deck_limit }, effect: authored::card_17733::RULES.checked_effect(), triggers: authored::card_17733::RULES.triggers, activated: authored::card_17733::RULES.activated, enters: authored::card_17733::RULES.enters, entry: authored::card_17733::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17733::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Merchant's Dockhand", oracle_id: Some("7cd95b92-8828-4b84-be58-4ce3e948dc8c"), mana_cost: "{1}", type_line: "Artifact Creature — Construct", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17734::RULES.keywords, deck_limit: authored::card_17734::RULES.deck_limit }, effect: authored::card_17734::RULES.checked_effect(), triggers: authored::card_17734::RULES.triggers, activated: authored::card_17734::RULES.activated, enters: authored::card_17734::RULES.enters, entry: authored::card_17734::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17734::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Metallic Mimic", oracle_id: Some("1f91297a-ec2b-4ea8-9198-aa1daac20ff8"), mana_cost: "{2}", type_line: "Artifact Creature — Shapeshifter", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17735::RULES.keywords, deck_limit: authored::card_17735::RULES.deck_limit }, effect: authored::card_17735::RULES.checked_effect(), triggers: authored::card_17735::RULES.triggers, activated: authored::card_17735::RULES.activated, enters: authored::card_17735::RULES.enters, entry: authored::card_17735::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17735::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pacification Array", oracle_id: Some("b2c14195-2747-490e-99ef-5b71048ff51a"), mana_cost: "{1}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17736::RULES.keywords, deck_limit: authored::card_17736::RULES.deck_limit }, effect: authored::card_17736::RULES.checked_effect(), triggers: authored::card_17736::RULES.triggers, activated: authored::card_17736::RULES.activated, enters: authored::card_17736::RULES.enters, entry: authored::card_17736::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17736::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Paradox Engine", oracle_id: Some("d38937a6-ab1c-4de8-a278-d81a6ce0d921"), mana_cost: "{5}", type_line: "Legendary Artifact", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17737::RULES.keywords, deck_limit: authored::card_17737::RULES.deck_limit }, effect: authored::card_17737::RULES.checked_effect(), triggers: authored::card_17737::RULES.triggers, activated: authored::card_17737::RULES.activated, enters: authored::card_17737::RULES.enters, entry: authored::card_17737::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_17737::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Peacewalker Colossus", oracle_id: Some("f89f7c7d-6eb3-4335-b9df-0ccaa9c50558"), mana_cost: "{3}", type_line: "Artifact — Vehicle", oracle_keywords: &["Crew"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17738::RULES.keywords, deck_limit: authored::card_17738::RULES.deck_limit }, effect: authored::card_17738::RULES.checked_effect(), triggers: authored::card_17738::RULES.triggers, activated: authored::card_17738::RULES.activated, enters: authored::card_17738::RULES.enters, entry: authored::card_17738::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17738::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Planar Bridge", oracle_id: Some("853c6cc0-ed2b-4d65-add1-2449ade8cf68"), mana_cost: "{6}", type_line: "Legendary Artifact", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17739::RULES.keywords, deck_limit: authored::card_17739::RULES.deck_limit }, effect: authored::card_17739::RULES.checked_effect(), triggers: authored::card_17739::RULES.triggers, activated: authored::card_17739::RULES.activated, enters: authored::card_17739::RULES.enters, entry: authored::card_17739::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 6 }, rules: &authored::card_17739::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Reservoir Walker", oracle_id: Some("7177361a-f86f-4a50-b517-229cb1eaac07"), mana_cost: "{5}", type_line: "Artifact Creature — Construct", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17740::RULES.keywords, deck_limit: authored::card_17740::RULES.deck_limit }, effect: authored::card_17740::RULES.checked_effect(), triggers: authored::card_17740::RULES.triggers, activated: authored::card_17740::RULES.activated, enters: authored::card_17740::RULES.enters, entry: authored::card_17740::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_17740::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Scrap Trawler", oracle_id: Some("164f3f85-21fc-40b7-9871-4f303ba98428"), mana_cost: "{3}", type_line: "Artifact Creature — Construct", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17741::RULES.keywords, deck_limit: authored::card_17741::RULES.deck_limit }, effect: authored::card_17741::RULES.checked_effect(), triggers: authored::card_17741::RULES.triggers, activated: authored::card_17741::RULES.activated, enters: authored::card_17741::RULES.enters, entry: authored::card_17741::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17741::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Servo Schematic", oracle_id: Some("6b8c6104-c537-4025-83e2-e89c8668f3ba"), mana_cost: "{2}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17742::RULES.keywords, deck_limit: authored::card_17742::RULES.deck_limit }, effect: authored::card_17742::RULES.checked_effect(), triggers: authored::card_17742::RULES.triggers, activated: authored::card_17742::RULES.activated, enters: authored::card_17742::RULES.enters, entry: authored::card_17742::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17742::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spire of Industry", oracle_id: Some("55a519b4-61cb-448a-875b-4d6dbe00580f"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17743::RULES.keywords, deck_limit: authored::card_17743::RULES.deck_limit }, effect: authored::card_17743::RULES.checked_effect(), triggers: authored::card_17743::RULES.triggers, activated: authored::card_17743::RULES.activated, enters: authored::card_17743::RULES.enters, entry: authored::card_17743::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17743::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tezzeret's Simulacrum", oracle_id: Some("dd886509-7455-4c8f-976f-0f5fafcb97be"), mana_cost: "{3}", type_line: "Artifact Creature — Golem", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17744::RULES.keywords, deck_limit: authored::card_17744::RULES.deck_limit }, effect: authored::card_17744::RULES.checked_effect(), triggers: authored::card_17744::RULES.triggers, activated: authored::card_17744::RULES.activated, enters: authored::card_17744::RULES.enters, entry: authored::card_17744::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17744::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Treasure Keeper", oracle_id: Some("3ef7e4c3-f87b-442d-8680-39673ede07e3"), mana_cost: "{4}", type_line: "Artifact Creature — Construct", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17745::RULES.keywords, deck_limit: authored::card_17745::RULES.deck_limit }, effect: authored::card_17745::RULES.checked_effect(), triggers: authored::card_17745::RULES.triggers, activated: authored::card_17745::RULES.activated, enters: authored::card_17745::RULES.enters, entry: authored::card_17745::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_17745::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Untethered Express", oracle_id: Some("652f049d-770e-4bd7-b65f-fe56e618366a"), mana_cost: "{4}", type_line: "Artifact — Vehicle", oracle_keywords: &["Crew", "Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17746::RULES.keywords, deck_limit: authored::card_17746::RULES.deck_limit }, effect: authored::card_17746::RULES.checked_effect(), triggers: authored::card_17746::RULES.triggers, activated: authored::card_17746::RULES.activated, enters: authored::card_17746::RULES.enters, entry: authored::card_17746::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_17746::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Walking Ballista", oracle_id: Some("4b515bb0-f275-4400-8032-3173b799ab40"), mana_cost: "{X}{X}", type_line: "Artifact Creature — Construct", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17747::RULES.keywords, deck_limit: authored::card_17747::RULES.deck_limit }, effect: authored::card_17747::RULES.checked_effect(), triggers: authored::card_17747::RULES.triggers, activated: authored::card_17747::RULES.activated, enters: authored::card_17747::RULES.enters, entry: authored::card_17747::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17747::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aerial Modification", oracle_id: Some("290cd0b1-55d6-4b30-962d-075a6f75d562"), mana_cost: "{4}{W}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17748::RULES.keywords, deck_limit: authored::card_17748::RULES.deck_limit }, effect: authored::card_17748::RULES.checked_effect(), triggers: authored::card_17748::RULES.triggers, activated: authored::card_17748::RULES.activated, enters: authored::card_17748::RULES.enters, entry: authored::card_17748::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_17748::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aeronaut Admiral", oracle_id: Some("dcde1a62-33a5-4454-a389-9bf7a3521a4c"), mana_cost: "{3}{W}", type_line: "Creature — Human Pilot", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17749::RULES.keywords, deck_limit: authored::card_17749::RULES.deck_limit }, effect: authored::card_17749::RULES.checked_effect(), triggers: authored::card_17749::RULES.triggers, activated: authored::card_17749::RULES.activated, enters: authored::card_17749::RULES.enters, entry: authored::card_17749::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17749::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aether Inspector", oracle_id: Some("9373a176-a5e9-4fdc-906b-bc6aef657e5b"), mana_cost: "{3}{W}", type_line: "Creature — Dwarf Artificer", oracle_keywords: &["Vigilance"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17750::RULES.keywords, deck_limit: authored::card_17750::RULES.deck_limit }, effect: authored::card_17750::RULES.checked_effect(), triggers: authored::card_17750::RULES.triggers, activated: authored::card_17750::RULES.activated, enters: authored::card_17750::RULES.enters, entry: authored::card_17750::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17750::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aether Swooper", oracle_id: Some("f7ed301a-dce7-49d0-a68a-d3a099201f65"), mana_cost: "{1}{U}", type_line: "Creature — Vedalken Artificer", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17751::RULES.keywords, deck_limit: authored::card_17751::RULES.deck_limit }, effect: authored::card_17751::RULES.checked_effect(), triggers: authored::card_17751::RULES.triggers, activated: authored::card_17751::RULES.activated, enters: authored::card_17751::RULES.enters, entry: authored::card_17751::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17751::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aethergeode Miner", oracle_id: Some("92045f6c-9ec2-4bf0-826c-e21ef253011c"), mana_cost: "{1}{W}", type_line: "Creature — Dwarf Scout", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17752::RULES.keywords, deck_limit: authored::card_17752::RULES.deck_limit }, effect: authored::card_17752::RULES.checked_effect(), triggers: authored::card_17752::RULES.triggers, activated: authored::card_17752::RULES.activated, enters: authored::card_17752::RULES.enters, entry: authored::card_17752::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17752::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aethertide Whale", oracle_id: Some("53b2c8f2-db9a-4ab0-a4e8-17385b2fa3bd"), mana_cost: "{4}{U}{U}", type_line: "Creature — Whale", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17753::RULES.keywords, deck_limit: authored::card_17753::RULES.deck_limit }, effect: authored::card_17753::RULES.checked_effect(), triggers: authored::card_17753::RULES.triggers, activated: authored::card_17753::RULES.activated, enters: authored::card_17753::RULES.enters, entry: authored::card_17753::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_17753::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Airdrop Aeronauts", oracle_id: Some("009a399b-c78e-475b-8bc3-7db2afc9d676"), mana_cost: "{3}{W}{W}", type_line: "Creature — Dwarf Scout", oracle_keywords: &["Flying", "Revolt"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17754::RULES.keywords, deck_limit: authored::card_17754::RULES.deck_limit }, effect: authored::card_17754::RULES.checked_effect(), triggers: authored::card_17754::RULES.triggers, activated: authored::card_17754::RULES.activated, enters: authored::card_17754::RULES.enters, entry: authored::card_17754::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17754::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Baral's Expertise", oracle_id: Some("a1cdcb8c-1e12-4d39-aa4a-db678a80df9c"), mana_cost: "{3}{U}{U}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17755::RULES.keywords, deck_limit: authored::card_17755::RULES.deck_limit }, effect: authored::card_17755::RULES.checked_effect(), triggers: authored::card_17755::RULES.triggers, activated: authored::card_17755::RULES.activated, enters: authored::card_17755::RULES.enters, entry: authored::card_17755::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17755::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Baral, Chief of Compliance", oracle_id: Some("baf80db7-2ca8-4bfc-b5b6-25ed51878dd7"), mana_cost: "{1}{U}", type_line: "Legendary Creature — Human Wizard", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17756::RULES.keywords, deck_limit: authored::card_17756::RULES.deck_limit }, effect: authored::card_17756::RULES.checked_effect(), triggers: authored::card_17756::RULES.triggers, activated: authored::card_17756::RULES.activated, enters: authored::card_17756::RULES.enters, entry: authored::card_17756::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17756::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Call for Unity", oracle_id: Some("288d5415-ef44-400f-ab88-7c8a4deaaf4b"), mana_cost: "{3}{W}{W}", type_line: "Enchantment", oracle_keywords: &["Revolt"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17757::RULES.keywords, deck_limit: authored::card_17757::RULES.deck_limit }, effect: authored::card_17757::RULES.checked_effect(), triggers: authored::card_17757::RULES.triggers, activated: authored::card_17757::RULES.activated, enters: authored::card_17757::RULES.enters, entry: authored::card_17757::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17757::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Consulate Crackdown", oracle_id: Some("128f7e5a-17e0-4069-a185-c9f874c7d234"), mana_cost: "{3}{W}{W}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17758::RULES.keywords, deck_limit: authored::card_17758::RULES.deck_limit }, effect: authored::card_17758::RULES.checked_effect(), triggers: authored::card_17758::RULES.triggers, activated: authored::card_17758::RULES.activated, enters: authored::card_17758::RULES.enters, entry: authored::card_17758::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17758::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deadeye Harpooner", oracle_id: Some("959e1f72-4ba2-4c87-95d1-ca0265dc128c"), mana_cost: "{2}{W}", type_line: "Creature — Dwarf Warrior", oracle_keywords: &["Revolt"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17759::RULES.keywords, deck_limit: authored::card_17759::RULES.deck_limit }, effect: authored::card_17759::RULES.checked_effect(), triggers: authored::card_17759::RULES.triggers, activated: authored::card_17759::RULES.activated, enters: authored::card_17759::RULES.enters, entry: authored::card_17759::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17759::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deft Dismissal", oracle_id: Some("7cbe863a-6654-4f54-b4ec-e1040e830174"), mana_cost: "{3}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17760::RULES.keywords, deck_limit: authored::card_17760::RULES.deck_limit }, effect: authored::card_17760::RULES.checked_effect(), triggers: authored::card_17760::RULES.triggers, activated: authored::card_17760::RULES.activated, enters: authored::card_17760::RULES.enters, entry: authored::card_17760::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17760::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Disallow", oracle_id: Some("88b51e15-6630-4e14-a6b8-db0aa12e34ef"), mana_cost: "{1}{U}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17761::RULES.keywords, deck_limit: authored::card_17761::RULES.deck_limit }, effect: authored::card_17761::RULES.checked_effect(), triggers: authored::card_17761::RULES.triggers, activated: authored::card_17761::RULES.activated, enters: authored::card_17761::RULES.enters, entry: authored::card_17761::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17761::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Efficient Construction", oracle_id: Some("5af48f87-7b94-44de-90e3-91f10ced00d3"), mana_cost: "{3}{U}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17762::RULES.keywords, deck_limit: authored::card_17762::RULES.deck_limit }, effect: authored::card_17762::RULES.checked_effect(), triggers: authored::card_17762::RULES.triggers, activated: authored::card_17762::RULES.activated, enters: authored::card_17762::RULES.enters, entry: authored::card_17762::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17762::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Exquisite Archangel", oracle_id: Some("472efb69-47c8-4c93-b60a-f6dba4364b8c"), mana_cost: "{5}{W}{W}", type_line: "Creature — Angel", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17763::RULES.keywords, deck_limit: authored::card_17763::RULES.deck_limit }, effect: authored::card_17763::RULES.checked_effect(), triggers: authored::card_17763::RULES.triggers, activated: authored::card_17763::RULES.activated, enters: authored::card_17763::RULES.enters, entry: authored::card_17763::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_17763::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Felidar Guardian", oracle_id: Some("33869ba6-13e5-4e48-8963-92f7965648fb"), mana_cost: "{3}{W}", type_line: "Creature — Cat Beast", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17764::RULES.keywords, deck_limit: authored::card_17764::RULES.deck_limit }, effect: authored::card_17764::RULES.checked_effect(), triggers: authored::card_17764::RULES.triggers, activated: authored::card_17764::RULES.activated, enters: authored::card_17764::RULES.enters, entry: authored::card_17764::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17764::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hinterland Drake", oracle_id: Some("f457f182-69d0-468d-9bf0-7170363bac26"), mana_cost: "{2}{U}", type_line: "Creature — Drake", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17765::RULES.keywords, deck_limit: authored::card_17765::RULES.deck_limit }, effect: authored::card_17765::RULES.checked_effect(), triggers: authored::card_17765::RULES.triggers, activated: authored::card_17765::RULES.activated, enters: authored::card_17765::RULES.enters, entry: authored::card_17765::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17765::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Illusionist's Stratagem", oracle_id: Some("1225bee2-c829-4a93-9f75-3495277c23bc"), mana_cost: "{3}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17766::RULES.keywords, deck_limit: authored::card_17766::RULES.deck_limit }, effect: authored::card_17766::RULES.checked_effect(), triggers: authored::card_17766::RULES.triggers, activated: authored::card_17766::RULES.activated, enters: authored::card_17766::RULES.enters, entry: authored::card_17766::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17766::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mechanized Production", oracle_id: Some("39d8406a-90c3-460c-b4e8-0f590573db51"), mana_cost: "{2}{U}{U}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17767::RULES.keywords, deck_limit: authored::card_17767::RULES.deck_limit }, effect: authored::card_17767::RULES.checked_effect(), triggers: authored::card_17767::RULES.triggers, activated: authored::card_17767::RULES.activated, enters: authored::card_17767::RULES.enters, entry: authored::card_17767::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17767::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Quicksmith Spy", oracle_id: Some("54250029-1bd7-4caf-a839-9497607ce725"), mana_cost: "{3}{U}", type_line: "Creature — Human Artificer", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17768::RULES.keywords, deck_limit: authored::card_17768::RULES.deck_limit }, effect: authored::card_17768::RULES.checked_effect(), triggers: authored::card_17768::RULES.triggers, activated: authored::card_17768::RULES.activated, enters: authored::card_17768::RULES.enters, entry: authored::card_17768::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17768::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Restoration Specialist", oracle_id: Some("36f71d49-0f64-4b5d-b1ee-bb0af5e9db9a"), mana_cost: "{1}{W}", type_line: "Creature — Dwarf Artificer", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17769::RULES.keywords, deck_limit: authored::card_17769::RULES.deck_limit }, effect: authored::card_17769::RULES.checked_effect(), triggers: authored::card_17769::RULES.triggers, activated: authored::card_17769::RULES.activated, enters: authored::card_17769::RULES.enters, entry: authored::card_17769::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17769::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Salvage Scuttler", oracle_id: Some("01a6f8e6-439b-4de4-9f0a-21a035fd849e"), mana_cost: "{4}{U}", type_line: "Creature — Crab", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17770::RULES.keywords, deck_limit: authored::card_17770::RULES.deck_limit }, effect: authored::card_17770::RULES.checked_effect(), triggers: authored::card_17770::RULES.triggers, activated: authored::card_17770::RULES.activated, enters: authored::card_17770::RULES.enters, entry: authored::card_17770::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_17770::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shielded Aether Thief", oracle_id: Some("514df71a-138f-460f-a03c-bd1af8e146e2"), mana_cost: "{1}{U}", type_line: "Creature — Vedalken Rogue", oracle_keywords: &["Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17771::RULES.keywords, deck_limit: authored::card_17771::RULES.deck_limit }, effect: authored::card_17771::RULES.checked_effect(), triggers: authored::card_17771::RULES.triggers, activated: authored::card_17771::RULES.activated, enters: authored::card_17771::RULES.enters, entry: authored::card_17771::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17771::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shipwreck Moray", oracle_id: Some("6c0b07c4-bb7c-4100-81e5-b0ee95d18625"), mana_cost: "{3}{U}", type_line: "Creature — Fish", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17772::RULES.keywords, deck_limit: authored::card_17772::RULES.deck_limit }, effect: authored::card_17772::RULES.checked_effect(), triggers: authored::card_17772::RULES.triggers, activated: authored::card_17772::RULES.activated, enters: authored::card_17772::RULES.enters, entry: authored::card_17772::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17772::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Skyship Plunderer", oracle_id: Some("c5e47644-c72c-40f9-b65f-57fcea075466"), mana_cost: "{1}{U}", type_line: "Creature — Human Pirate", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17773::RULES.keywords, deck_limit: authored::card_17773::RULES.deck_limit }, effect: authored::card_17773::RULES.checked_effect(), triggers: authored::card_17773::RULES.triggers, activated: authored::card_17773::RULES.activated, enters: authored::card_17773::RULES.enters, entry: authored::card_17773::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17773::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Solemn Recruit", oracle_id: Some("cf747d6e-05ae-484d-9e72-1d0fb71fd4ff"), mana_cost: "{1}{W}{W}", type_line: "Creature — Dwarf Warrior", oracle_keywords: &["Revolt", "Double strike"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17774::RULES.keywords, deck_limit: authored::card_17774::RULES.deck_limit }, effect: authored::card_17774::RULES.checked_effect(), triggers: authored::card_17774::RULES.triggers, activated: authored::card_17774::RULES.activated, enters: authored::card_17774::RULES.enters, entry: authored::card_17774::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17774::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spire Patrol", oracle_id: Some("afacd2b1-1733-4b28-b834-71a31149fa00"), mana_cost: "{2}{W}{U}", type_line: "Creature — Human Soldier", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17775::RULES.keywords, deck_limit: authored::card_17775::RULES.deck_limit }, effect: authored::card_17775::RULES.checked_effect(), triggers: authored::card_17775::RULES.triggers, activated: authored::card_17775::RULES.activated, enters: authored::card_17775::RULES.enters, entry: authored::card_17775::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17775::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sram's Expertise", oracle_id: Some("5cd17347-5558-46f9-b8bb-ae5deeb1f229"), mana_cost: "{2}{W}{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17776::RULES.keywords, deck_limit: authored::card_17776::RULES.deck_limit }, effect: authored::card_17776::RULES.checked_effect(), triggers: authored::card_17776::RULES.triggers, activated: authored::card_17776::RULES.activated, enters: authored::card_17776::RULES.enters, entry: authored::card_17776::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17776::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sram, Senior Edificer", oracle_id: Some("7e00b0cd-d212-4604-ba07-da21f4fe00b0"), mana_cost: "{1}{W}", type_line: "Legendary Creature — Dwarf Advisor", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17777::RULES.keywords, deck_limit: authored::card_17777::RULES.deck_limit }, effect: authored::card_17777::RULES.checked_effect(), triggers: authored::card_17777::RULES.triggers, activated: authored::card_17777::RULES.activated, enters: authored::card_17777::RULES.enters, entry: authored::card_17777::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17777::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thopter Arrest", oracle_id: Some("9b9cc771-3988-41af-a49e-f3bb7a8e397c"), mana_cost: "{2}{W}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17778::RULES.keywords, deck_limit: authored::card_17778::RULES.deck_limit }, effect: authored::card_17778::RULES.checked_effect(), triggers: authored::card_17778::RULES.triggers, activated: authored::card_17778::RULES.activated, enters: authored::card_17778::RULES.enters, entry: authored::card_17778::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17778::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Trophy Mage", oracle_id: Some("08afc0d7-192f-4ab6-b6a0-c4265cf5e225"), mana_cost: "{2}{U}", type_line: "Creature — Human Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17779::RULES.keywords, deck_limit: authored::card_17779::RULES.deck_limit }, effect: authored::card_17779::RULES.checked_effect(), triggers: authored::card_17779::RULES.triggers, activated: authored::card_17779::RULES.activated, enters: authored::card_17779::RULES.enters, entry: authored::card_17779::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17779::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Whir of Invention", oracle_id: Some("152b91c9-cc07-4ca8-944f-9bc2242a2283"), mana_cost: "{X}{U}{U}{U}", type_line: "Instant", oracle_keywords: &["Improvise"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17780::RULES.keywords, deck_limit: authored::card_17780::RULES.deck_limit }, effect: authored::card_17780::RULES.checked_effect(), triggers: authored::card_17780::RULES.triggers, activated: authored::card_17780::RULES.activated, enters: authored::card_17780::RULES.enters, entry: authored::card_17780::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 3, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17780::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wind-Kin Raiders", oracle_id: Some("74dcff4f-c126-4bbb-b6f0-3f3315bc95fe"), mana_cost: "{4}{U}{U}", type_line: "Creature — Human Artificer", oracle_keywords: &["Flying", "Improvise"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17781::RULES.keywords, deck_limit: authored::card_17781::RULES.deck_limit }, effect: authored::card_17781::RULES.checked_effect(), triggers: authored::card_17781::RULES.triggers, activated: authored::card_17781::RULES.activated, enters: authored::card_17781::RULES.enters, entry: authored::card_17781::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_17781::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aether Chaser", oracle_id: Some("8aab0b55-2779-43c7-a3ee-151b8e5c72f3"), mana_cost: "{1}{R}", type_line: "Creature — Human Artificer", oracle_keywords: &["First strike"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17782::RULES.keywords, deck_limit: authored::card_17782::RULES.deck_limit }, effect: authored::card_17782::RULES.checked_effect(), triggers: authored::card_17782::RULES.triggers, activated: authored::card_17782::RULES.activated, enters: authored::card_17782::RULES.enters, entry: authored::card_17782::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_17782::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aether Poisoner", oracle_id: Some("73757d44-7889-416b-94d2-e730e601ace3"), mana_cost: "{1}{B}", type_line: "Creature — Human Artificer", oracle_keywords: &["Deathtouch"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17783::RULES.keywords, deck_limit: authored::card_17783::RULES.deck_limit }, effect: authored::card_17783::RULES.checked_effect(), triggers: authored::card_17783::RULES.triggers, activated: authored::card_17783::RULES.activated, enters: authored::card_17783::RULES.enters, entry: authored::card_17783::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_17783::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Battle at the Bridge", oracle_id: Some("3d63ad3a-4e9f-4968-a576-4be063f4ecbf"), mana_cost: "{X}{B}", type_line: "Sorcery", oracle_keywords: &["Improvise"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17784::RULES.keywords, deck_limit: authored::card_17784::RULES.deck_limit }, effect: authored::card_17784::RULES.checked_effect(), triggers: authored::card_17784::RULES.triggers, activated: authored::card_17784::RULES.activated, enters: authored::card_17784::RULES.enters, entry: authored::card_17784::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_17784::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Chandra's Revolution", oracle_id: Some("f72d2074-2f32-4b56-a172-947bf6104fae"), mana_cost: "{3}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17785::RULES.keywords, deck_limit: authored::card_17785::RULES.deck_limit }, effect: authored::card_17785::RULES.checked_effect(), triggers: authored::card_17785::RULES.triggers, activated: authored::card_17785::RULES.activated, enters: authored::card_17785::RULES.enters, entry: authored::card_17785::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_17785::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Enraged Giant", oracle_id: Some("dbf4e56e-57dd-4f41-95a9-8b9b096274ec"), mana_cost: "{5}{R}", type_line: "Creature — Giant", oracle_keywords: &["Improvise", "Haste", "Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17786::RULES.keywords, deck_limit: authored::card_17786::RULES.deck_limit }, effect: authored::card_17786::RULES.checked_effect(), triggers: authored::card_17786::RULES.triggers, activated: authored::card_17786::RULES.activated, enters: authored::card_17786::RULES.enters, entry: authored::card_17786::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 5 }, rules: &authored::card_17786::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fatal Push", oracle_id: Some("16437a83-be52-44cd-a768-a767c9347eb2"), mana_cost: "{B}", type_line: "Instant", oracle_keywords: &["Revolt"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17787::RULES.keywords, deck_limit: authored::card_17787::RULES.deck_limit }, effect: authored::card_17787::RULES.checked_effect(), triggers: authored::card_17787::RULES.triggers, activated: authored::card_17787::RULES.activated, enters: authored::card_17787::RULES.enters, entry: authored::card_17787::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_17787::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Foundry Hornet", oracle_id: Some("e5342529-dc1a-4ebb-a0fd-843e01147402"), mana_cost: "{3}{B}", type_line: "Creature — Insect", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17788::RULES.keywords, deck_limit: authored::card_17788::RULES.deck_limit }, effect: authored::card_17788::RULES.checked_effect(), triggers: authored::card_17788::RULES.triggers, activated: authored::card_17788::RULES.activated, enters: authored::card_17788::RULES.enters, entry: authored::card_17788::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_17788::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Freejam Regent", oracle_id: Some("87a72c3d-e787-4dd8-b934-4fff4573af6c"), mana_cost: "{4}{R}{R}", type_line: "Creature — Cat Dragon", oracle_keywords: &["Flying", "Improvise"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17789::RULES.keywords, deck_limit: authored::card_17789::RULES.deck_limit }, effect: authored::card_17789::RULES.checked_effect(), triggers: authored::card_17789::RULES.triggers, activated: authored::card_17789::RULES.activated, enters: authored::card_17789::RULES.enters, entry: authored::card_17789::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 4 }, rules: &authored::card_17789::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gifted Aetherborn", oracle_id: Some("0c6a6587-2b3f-40d1-a5f2-06128da0d52e"), mana_cost: "{B}{B}", type_line: "Creature — Aetherborn Vampire", oracle_keywords: &["Lifelink", "Deathtouch"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17790::RULES.keywords, deck_limit: authored::card_17790::RULES.deck_limit }, effect: authored::card_17790::RULES.checked_effect(), triggers: authored::card_17790::RULES.triggers, activated: authored::card_17790::RULES.activated, enters: authored::card_17790::RULES.enters, entry: authored::card_17790::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 0 }, rules: &authored::card_17790::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Glint-Sleeve Siphoner", oracle_id: Some("ea34ec71-2f3b-4119-937d-4629cbf7ac5e"), mana_cost: "{1}{B}", type_line: "Creature — Human Rogue", oracle_keywords: &["Menace"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17791::RULES.keywords, deck_limit: authored::card_17791::RULES.deck_limit }, effect: authored::card_17791::RULES.checked_effect(), triggers: authored::card_17791::RULES.triggers, activated: authored::card_17791::RULES.activated, enters: authored::card_17791::RULES.enters, entry: authored::card_17791::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_17791::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gonti's Machinations", oracle_id: Some("4e6238d8-bd6a-4952-a7dd-9c41a78a2cba"), mana_cost: "{B}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17792::RULES.keywords, deck_limit: authored::card_17792::RULES.deck_limit }, effect: authored::card_17792::RULES.checked_effect(), triggers: authored::card_17792::RULES.triggers, activated: authored::card_17792::RULES.activated, enters: authored::card_17792::RULES.enters, entry: authored::card_17792::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_17792::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gremlin Infestation", oracle_id: Some("94fa21f1-826a-4d51-9ccd-d72e5cf13f3d"), mana_cost: "{3}{R}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17793::RULES.keywords, deck_limit: authored::card_17793::RULES.deck_limit }, effect: authored::card_17793::RULES.checked_effect(), triggers: authored::card_17793::RULES.triggers, activated: authored::card_17793::RULES.activated, enters: authored::card_17793::RULES.enters, entry: authored::card_17793::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_17793::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Herald of Anguish", oracle_id: Some("97b559fe-b09d-4883-9509-c45ace2d8487"), mana_cost: "{5}{B}{B}", type_line: "Creature — Demon", oracle_keywords: &["Flying", "Improvise"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17794::RULES.keywords, deck_limit: authored::card_17794::RULES.deck_limit }, effect: authored::card_17794::RULES.checked_effect(), triggers: authored::card_17794::RULES.triggers, activated: authored::card_17794::RULES.activated, enters: authored::card_17794::RULES.enters, entry: authored::card_17794::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 5 }, rules: &authored::card_17794::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Indomitable Creativity", oracle_id: Some("e2161ae2-e5d2-4a56-85d4-d2214c5b3e2e"), mana_cost: "{X}{R}{R}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17795::RULES.keywords, deck_limit: authored::card_17795::RULES.deck_limit }, effect: authored::card_17795::RULES.checked_effect(), triggers: authored::card_17795::RULES.triggers, activated: authored::card_17795::RULES.activated, enters: authored::card_17795::RULES.enters, entry: authored::card_17795::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 3, 0, 0], generic: 0 }, rules: &authored::card_17795::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invigorated Rampage", oracle_id: Some("d1a665f1-b06f-4775-bcb1-c57a476fa651"), mana_cost: "{1}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17796::RULES.keywords, deck_limit: authored::card_17796::RULES.deck_limit }, effect: authored::card_17796::RULES.checked_effect(), triggers: authored::card_17796::RULES.triggers, activated: authored::card_17796::RULES.activated, enters: authored::card_17796::RULES.enters, entry: authored::card_17796::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_17796::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ironclad Revolutionary", oracle_id: Some("382109c5-fd08-4e82-b898-2a387181b470"), mana_cost: "{4}{B}{B}", type_line: "Creature — Aetherborn Artificer", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17797::RULES.keywords, deck_limit: authored::card_17797::RULES.deck_limit }, effect: authored::card_17797::RULES.checked_effect(), triggers: authored::card_17797::RULES.triggers, activated: authored::card_17797::RULES.activated, enters: authored::card_17797::RULES.enters, entry: authored::card_17797::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 4 }, rules: &authored::card_17797::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kari Zev's Expertise", oracle_id: Some("e0de0121-6185-45c5-9d88-a415b07347e0"), mana_cost: "{1}{R}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17798::RULES.keywords, deck_limit: authored::card_17798::RULES.deck_limit }, effect: authored::card_17798::RULES.checked_effect(), triggers: authored::card_17798::RULES.triggers, activated: authored::card_17798::RULES.activated, enters: authored::card_17798::RULES.enters, entry: authored::card_17798::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 1 }, rules: &authored::card_17798::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kari Zev, Skyship Raider", oracle_id: Some("786baa29-afd4-40f0-95c8-920a972b9175"), mana_cost: "{1}{R}", type_line: "Legendary Creature — Human Pirate", oracle_keywords: &["First strike", "Menace"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17799::RULES.keywords, deck_limit: authored::card_17799::RULES.deck_limit }, effect: authored::card_17799::RULES.checked_effect(), triggers: authored::card_17799::RULES.triggers, activated: authored::card_17799::RULES.activated, enters: authored::card_17799::RULES.enters, entry: authored::card_17799::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_17799::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lightning Runner", oracle_id: Some("2f82b232-21ff-44cc-bc35-0999a1d1c52f"), mana_cost: "{3}{R}{R}", type_line: "Creature — Human Warrior", oracle_keywords: &["Haste", "Double strike"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17800::RULES.keywords, deck_limit: authored::card_17800::RULES.deck_limit }, effect: authored::card_17800::RULES.checked_effect(), triggers: authored::card_17800::RULES.triggers, activated: authored::card_17800::RULES.activated, enters: authored::card_17800::RULES.enters, entry: authored::card_17800::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_17800::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Midnight Entourage", oracle_id: Some("02d6b7f6-1fe0-4a93-8385-69ab160ab732"), mana_cost: "{2}{B}{B}", type_line: "Creature — Aetherborn Rogue", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17801::RULES.keywords, deck_limit: authored::card_17801::RULES.deck_limit }, effect: authored::card_17801::RULES.checked_effect(), triggers: authored::card_17801::RULES.triggers, activated: authored::card_17801::RULES.activated, enters: authored::card_17801::RULES.enters, entry: authored::card_17801::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 2 }, rules: &authored::card_17801::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Perilous Predicament", oracle_id: Some("169728d6-7820-4a6d-a815-70714ad3e887"), mana_cost: "{4}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17802::RULES.keywords, deck_limit: authored::card_17802::RULES.deck_limit }, effect: authored::card_17802::RULES.checked_effect(), triggers: authored::card_17802::RULES.triggers, activated: authored::card_17802::RULES.activated, enters: authored::card_17802::RULES.enters, entry: authored::card_17802::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_17802::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pia's Revolution", oracle_id: Some("edce515d-828e-49ae-8651-6d14f7470a62"), mana_cost: "{2}{R}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17803::RULES.keywords, deck_limit: authored::card_17803::RULES.deck_limit }, effect: authored::card_17803::RULES.checked_effect(), triggers: authored::card_17803::RULES.triggers, activated: authored::card_17803::RULES.activated, enters: authored::card_17803::RULES.enters, entry: authored::card_17803::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_17803::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Quicksmith Rebel", oracle_id: Some("d69594fc-9250-41e7-a170-d4705615312c"), mana_cost: "{3}{R}", type_line: "Creature — Human Artificer", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17804::RULES.keywords, deck_limit: authored::card_17804::RULES.deck_limit }, effect: authored::card_17804::RULES.checked_effect(), triggers: authored::card_17804::RULES.triggers, activated: authored::card_17804::RULES.activated, enters: authored::card_17804::RULES.enters, entry: authored::card_17804::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_17804::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ravenous Intruder", oracle_id: Some("06a94ea3-6cda-42fe-ba3b-40a0e9044f8e"), mana_cost: "{1}{R}", type_line: "Creature — Gremlin", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17805::RULES.keywords, deck_limit: authored::card_17805::RULES.deck_limit }, effect: authored::card_17805::RULES.checked_effect(), triggers: authored::card_17805::RULES.triggers, activated: authored::card_17805::RULES.activated, enters: authored::card_17805::RULES.enters, entry: authored::card_17805::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_17805::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Reckless Racer", oracle_id: Some("d9a09e7f-6bef-4e75-b5c7-cea20a69cf02"), mana_cost: "{2}{R}", type_line: "Creature — Human Pilot", oracle_keywords: &["First strike"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17806::RULES.keywords, deck_limit: authored::card_17806::RULES.deck_limit }, effect: authored::card_17806::RULES.checked_effect(), triggers: authored::card_17806::RULES.triggers, activated: authored::card_17806::RULES.activated, enters: authored::card_17806::RULES.enters, entry: authored::card_17806::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_17806::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Release the Gremlins", oracle_id: Some("3b583358-d0d5-4f53-b06c-c6439156e684"), mana_cost: "{X}{X}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17807::RULES.keywords, deck_limit: authored::card_17807::RULES.deck_limit }, effect: authored::card_17807::RULES.checked_effect(), triggers: authored::card_17807::RULES.triggers, activated: authored::card_17807::RULES.activated, enters: authored::card_17807::RULES.enters, entry: authored::card_17807::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_17807::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Scrapper Champion", oracle_id: Some("4fa99dc1-c2d2-4b21-8511-e3d86626609d"), mana_cost: "{3}{R}", type_line: "Creature — Human Artificer", oracle_keywords: &["Double strike"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17808::RULES.keywords, deck_limit: authored::card_17808::RULES.deck_limit }, effect: authored::card_17808::RULES.checked_effect(), triggers: authored::card_17808::RULES.triggers, activated: authored::card_17808::RULES.activated, enters: authored::card_17808::RULES.enters, entry: authored::card_17808::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_17808::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Secret Salvage", oracle_id: Some("f42fa525-dd17-448a-b0c3-29b90db2e30e"), mana_cost: "{3}{B}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17809::RULES.keywords, deck_limit: authored::card_17809::RULES.deck_limit }, effect: authored::card_17809::RULES.checked_effect(), triggers: authored::card_17809::RULES.triggers, activated: authored::card_17809::RULES.activated, enters: authored::card_17809::RULES.enters, entry: authored::card_17809::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 3 }, rules: &authored::card_17809::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Siege Modification", oracle_id: Some("ac6cf9a7-732d-4ff0-9e88-aae97a2ff169"), mana_cost: "{1}{R}{R}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17810::RULES.keywords, deck_limit: authored::card_17810::RULES.deck_limit }, effect: authored::card_17810::RULES.checked_effect(), triggers: authored::card_17810::RULES.triggers, activated: authored::card_17810::RULES.activated, enters: authored::card_17810::RULES.enters, entry: authored::card_17810::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 1 }, rules: &authored::card_17810::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sly Requisitioner", oracle_id: Some("15ea4698-86b4-47c5-a9a7-60af16063a61"), mana_cost: "{4}{B}", type_line: "Creature — Human Artificer", oracle_keywords: &["Improvise"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17811::RULES.keywords, deck_limit: authored::card_17811::RULES.deck_limit }, effect: authored::card_17811::RULES.checked_effect(), triggers: authored::card_17811::RULES.triggers, activated: authored::card_17811::RULES.activated, enters: authored::card_17811::RULES.enters, entry: authored::card_17811::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_17811::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vengeful Rebel", oracle_id: Some("273bf1a8-42a9-4db5-bd83-06db4cb5e5df"), mana_cost: "{2}{B}", type_line: "Creature — Aetherborn Warrior", oracle_keywords: &["Revolt"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17812::RULES.keywords, deck_limit: authored::card_17812::RULES.deck_limit }, effect: authored::card_17812::RULES.checked_effect(), triggers: authored::card_17812::RULES.triggers, activated: authored::card_17812::RULES.activated, enters: authored::card_17812::RULES.enters, entry: authored::card_17812::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_17812::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Weldfast Engineer", oracle_id: Some("74adb283-9bef-4a6f-9489-bcfcba53e8d7"), mana_cost: "{1}{B}{R}", type_line: "Creature — Human Artificer", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17813::RULES.keywords, deck_limit: authored::card_17813::RULES.deck_limit }, effect: authored::card_17813::RULES.checked_effect(), triggers: authored::card_17813::RULES.triggers, activated: authored::card_17813::RULES.activated, enters: authored::card_17813::RULES.enters, entry: authored::card_17813::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 1 }, rules: &authored::card_17813::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Yahenni's Expertise", oracle_id: Some("692babfa-9b74-415e-a560-abae4ccb006b"), mana_cost: "{2}{B}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17814::RULES.keywords, deck_limit: authored::card_17814::RULES.deck_limit }, effect: authored::card_17814::RULES.checked_effect(), triggers: authored::card_17814::RULES.triggers, activated: authored::card_17814::RULES.activated, enters: authored::card_17814::RULES.enters, entry: authored::card_17814::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 2 }, rules: &authored::card_17814::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Yahenni, Undying Partisan", oracle_id: Some("fdba89eb-1cf5-46e6-9d09-1adb9bc40fcd"), mana_cost: "{2}{B}", type_line: "Legendary Creature — Aetherborn Vampire", oracle_keywords: &["Haste"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17815::RULES.keywords, deck_limit: authored::card_17815::RULES.deck_limit }, effect: authored::card_17815::RULES.checked_effect(), triggers: authored::card_17815::RULES.triggers, activated: authored::card_17815::RULES.activated, enters: authored::card_17815::RULES.enters, entry: authored::card_17815::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_17815::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aether Herder", oracle_id: Some("be89a032-8ade-4048-b95d-76e958dca330"), mana_cost: "{3}{G}", type_line: "Creature — Elf Artificer Druid", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17816::RULES.keywords, deck_limit: authored::card_17816::RULES.deck_limit }, effect: authored::card_17816::RULES.checked_effect(), triggers: authored::card_17816::RULES.triggers, activated: authored::card_17816::RULES.activated, enters: authored::card_17816::RULES.enters, entry: authored::card_17816::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_17816::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aetherstream Leopard", oracle_id: Some("8517e5f4-89c5-4879-9b4f-b35e268798df"), mana_cost: "{2}{G}", type_line: "Creature — Cat", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17817::RULES.keywords, deck_limit: authored::card_17817::RULES.deck_limit }, effect: authored::card_17817::RULES.checked_effect(), triggers: authored::card_17817::RULES.triggers, activated: authored::card_17817::RULES.activated, enters: authored::card_17817::RULES.enters, entry: authored::card_17817::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_17817::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aetherwind Basker", oracle_id: Some("d9ec9a4f-0644-47c5-bc09-1201d5251bde"), mana_cost: "{4}{G}{G}{G}", type_line: "Creature — Lizard", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17818::RULES.keywords, deck_limit: authored::card_17818::RULES.deck_limit }, effect: authored::card_17818::RULES.checked_effect(), triggers: authored::card_17818::RULES.triggers, activated: authored::card_17818::RULES.activated, enters: authored::card_17818::RULES.enters, entry: authored::card_17818::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 3, 0], generic: 4 }, rules: &authored::card_17818::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aid from the Cowl", oracle_id: Some("9597c974-6120-43a7-9ad3-7e4fddc8c9f5"), mana_cost: "{3}{G}{G}", type_line: "Enchantment", oracle_keywords: &["Revolt"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17819::RULES.keywords, deck_limit: authored::card_17819::RULES.deck_limit }, effect: authored::card_17819::RULES.checked_effect(), triggers: authored::card_17819::RULES.triggers, activated: authored::card_17819::RULES.activated, enters: authored::card_17819::RULES.enters, entry: authored::card_17819::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 3 }, rules: &authored::card_17819::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ajani Unyielding", oracle_id: Some("8a70ddc5-bb51-45eb-96f2-8ecaecac0cc2"), mana_cost: "{4}{G}{W}", type_line: "Legendary Planeswalker — Ajani", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17820::RULES.keywords, deck_limit: authored::card_17820::RULES.deck_limit }, effect: authored::card_17820::RULES.checked_effect(), triggers: authored::card_17820::RULES.triggers, activated: authored::card_17820::RULES.activated, enters: authored::card_17820::RULES.enters, entry: authored::card_17820::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [1, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_17820::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ajani's Aid", oracle_id: Some("b3779fbe-7701-433b-afad-bebd6096a3c8"), mana_cost: "{2}{G}{W}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17821::RULES.keywords, deck_limit: authored::card_17821::RULES.deck_limit }, effect: authored::card_17821::RULES.checked_effect(), triggers: authored::card_17821::RULES.triggers, activated: authored::card_17821::RULES.activated, enters: authored::card_17821::RULES.enters, entry: authored::card_17821::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_17821::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ajani's Comrade", oracle_id: Some("15b86440-2040-47ae-ab4e-8445b3e24462"), mana_cost: "{1}{G}", type_line: "Creature — Elf Soldier", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17822::RULES.keywords, deck_limit: authored::card_17822::RULES.deck_limit }, effect: authored::card_17822::RULES.checked_effect(), triggers: authored::card_17822::RULES.triggers, activated: authored::card_17822::RULES.activated, enters: authored::card_17822::RULES.enters, entry: authored::card_17822::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_17822::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ajani, Valiant Protector", oracle_id: Some("542423cb-fbfb-4a2f-9f6d-87b273a95e96"), mana_cost: "{4}{G}{W}", type_line: "Legendary Planeswalker — Ajani", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17823::RULES.keywords, deck_limit: authored::card_17823::RULES.deck_limit }, effect: authored::card_17823::RULES.checked_effect(), triggers: authored::card_17823::RULES.triggers, activated: authored::card_17823::RULES.activated, enters: authored::card_17823::RULES.enters, entry: authored::card_17823::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [1, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_17823::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dark Intimations", oracle_id: Some("228cb63f-0b93-4be5-94e5-4eaae9112eeb"), mana_cost: "{2}{U}{B}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17824::RULES.keywords, deck_limit: authored::card_17824::RULES.deck_limit }, effect: authored::card_17824::RULES.checked_effect(), triggers: authored::card_17824::RULES.triggers, activated: authored::card_17824::RULES.activated, enters: authored::card_17824::RULES.enters, entry: authored::card_17824::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 1, 1, 0, 0], generic: 2 }, rules: &authored::card_17824::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Greenbelt Rampager", oracle_id: Some("c63a17b8-d183-48c7-bb04-edbfffba1e03"), mana_cost: "{G}", type_line: "Creature — Elephant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17825::RULES.keywords, deck_limit: authored::card_17825::RULES.deck_limit }, effect: authored::card_17825::RULES.checked_effect(), triggers: authored::card_17825::RULES.triggers, activated: authored::card_17825::RULES.activated, enters: authored::card_17825::RULES.enters, entry: authored::card_17825::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_17825::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Greenwheel Liberator", oracle_id: Some("121a8717-4c5b-45a8-875a-2b802c1fe6f8"), mana_cost: "{1}{G}", type_line: "Creature — Elf Warrior", oracle_keywords: &["Revolt"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17826::RULES.keywords, deck_limit: authored::card_17826::RULES.deck_limit }, effect: authored::card_17826::RULES.checked_effect(), triggers: authored::card_17826::RULES.triggers, activated: authored::card_17826::RULES.activated, enters: authored::card_17826::RULES.enters, entry: authored::card_17826::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_17826::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hidden Herbalists", oracle_id: Some("3289539e-51eb-4915-bd77-3ac362136f2a"), mana_cost: "{1}{G}", type_line: "Creature — Human Druid", oracle_keywords: &["Revolt"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17827::RULES.keywords, deck_limit: authored::card_17827::RULES.deck_limit }, effect: authored::card_17827::RULES.checked_effect(), triggers: authored::card_17827::RULES.triggers, activated: authored::card_17827::RULES.activated, enters: authored::card_17827::RULES.enters, entry: authored::card_17827::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_17827::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hidden Stockpile", oracle_id: Some("f5ded323-75c8-471e-a516-238b9d6b06d3"), mana_cost: "{W}{B}", type_line: "Enchantment", oracle_keywords: &["Revolt", "Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17828::RULES.keywords, deck_limit: authored::card_17828::RULES.deck_limit }, effect: authored::card_17828::RULES.checked_effect(), triggers: authored::card_17828::RULES.triggers, activated: authored::card_17828::RULES.activated, enters: authored::card_17828::RULES.enters, entry: authored::card_17828::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_17828::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Highspire Infusion", oracle_id: Some("c86ed70b-ab09-402e-8aaf-6332b4749453"), mana_cost: "{1}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17829::RULES.keywords, deck_limit: authored::card_17829::RULES.deck_limit }, effect: authored::card_17829::RULES.checked_effect(), triggers: authored::card_17829::RULES.triggers, activated: authored::card_17829::RULES.activated, enters: authored::card_17829::RULES.enters, entry: authored::card_17829::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_17829::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lifecraft Awakening", oracle_id: Some("8919c8dd-d3b3-406f-a387-44cc1b6d92f3"), mana_cost: "{X}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17830::RULES.keywords, deck_limit: authored::card_17830::RULES.deck_limit }, effect: authored::card_17830::RULES.checked_effect(), triggers: authored::card_17830::RULES.triggers, activated: authored::card_17830::RULES.activated, enters: authored::card_17830::RULES.enters, entry: authored::card_17830::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_17830::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Maulfist Revolutionary", oracle_id: Some("65d41af0-978e-4071-9f64-0e3b5826763a"), mana_cost: "{1}{G}{G}", type_line: "Creature — Human Warrior", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17831::RULES.keywords, deck_limit: authored::card_17831::RULES.deck_limit }, effect: authored::card_17831::RULES.checked_effect(), triggers: authored::card_17831::RULES.triggers, activated: authored::card_17831::RULES.activated, enters: authored::card_17831::RULES.enters, entry: authored::card_17831::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 1 }, rules: &authored::card_17831::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Maverick Thopterist", oracle_id: Some("71ba6f1b-2fa6-4d4c-8778-f0765b1a5d8e"), mana_cost: "{3}{U}{R}", type_line: "Creature — Human Artificer", oracle_keywords: &["Improvise"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17832::RULES.keywords, deck_limit: authored::card_17832::RULES.deck_limit }, effect: authored::card_17832::RULES.checked_effect(), triggers: authored::card_17832::RULES.triggers, activated: authored::card_17832::RULES.activated, enters: authored::card_17832::RULES.enters, entry: authored::card_17832::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_17832::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Monstrous Onslaught", oracle_id: Some("52be3da7-1e55-44c4-88bc-fb578a635ec0"), mana_cost: "{3}{G}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17833::RULES.keywords, deck_limit: authored::card_17833::RULES.deck_limit }, effect: authored::card_17833::RULES.checked_effect(), triggers: authored::card_17833::RULES.triggers, activated: authored::card_17833::RULES.activated, enters: authored::card_17833::RULES.enters, entry: authored::card_17833::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 3 }, rules: &authored::card_17833::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Narnam Renegade", oracle_id: Some("a4f99939-4b70-41ee-ad38-2dda56dbc9ce"), mana_cost: "{G}", type_line: "Creature — Elf Warrior", oracle_keywords: &["Revolt", "Deathtouch"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17834::RULES.keywords, deck_limit: authored::card_17834::RULES.deck_limit }, effect: authored::card_17834::RULES.checked_effect(), triggers: authored::card_17834::RULES.triggers, activated: authored::card_17834::RULES.activated, enters: authored::card_17834::RULES.enters, entry: authored::card_17834::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_17834::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Oath of Ajani", oracle_id: Some("1ec39c8f-eb1e-4881-a749-0c188788b612"), mana_cost: "{G}{W}", type_line: "Legendary Enchantment", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17835::RULES.keywords, deck_limit: authored::card_17835::RULES.deck_limit }, effect: authored::card_17835::RULES.checked_effect(), triggers: authored::card_17835::RULES.triggers, activated: authored::card_17835::RULES.activated, enters: authored::card_17835::RULES.enters, entry: authored::card_17835::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_17835::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Outland Boar", oracle_id: Some("fdb109f6-d185-4d1e-92b9-768e77562f55"), mana_cost: "{2}{R}{G}", type_line: "Creature — Boar", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17836::RULES.keywords, deck_limit: authored::card_17836::RULES.deck_limit }, effect: authored::card_17836::RULES.checked_effect(), triggers: authored::card_17836::RULES.triggers, activated: authored::card_17836::RULES.activated, enters: authored::card_17836::RULES.enters, entry: authored::card_17836::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 2 }, rules: &authored::card_17836::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Peema Aether-Seer", oracle_id: Some("4a00f56e-e558-4239-bc75-fb0af7639042"), mana_cost: "{3}{G}", type_line: "Creature — Elf Druid", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17837::RULES.keywords, deck_limit: authored::card_17837::RULES.deck_limit }, effect: authored::card_17837::RULES.checked_effect(), triggers: authored::card_17837::RULES.triggers, activated: authored::card_17837::RULES.activated, enters: authored::card_17837::RULES.enters, entry: authored::card_17837::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_17837::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Renegade Rallier", oracle_id: Some("6fa07b6c-f01a-4416-b0fc-986b0fc4e412"), mana_cost: "{1}{G}{W}", type_line: "Creature — Human Warrior", oracle_keywords: &["Revolt"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17838::RULES.keywords, deck_limit: authored::card_17838::RULES.deck_limit }, effect: authored::card_17838::RULES.checked_effect(), triggers: authored::card_17838::RULES.triggers, activated: authored::card_17838::RULES.activated, enters: authored::card_17838::RULES.enters, entry: authored::card_17838::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_17838::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Renegade Wheelsmith", oracle_id: Some("d3caee32-25b7-4ef7-9f9a-e31d08720086"), mana_cost: "{1}{R}{W}", type_line: "Creature — Dwarf Pilot", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17839::RULES.keywords, deck_limit: authored::card_17839::RULES.deck_limit }, effect: authored::card_17839::RULES.checked_effect(), triggers: authored::card_17839::RULES.triggers, activated: authored::card_17839::RULES.activated, enters: authored::card_17839::RULES.enters, entry: authored::card_17839::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_17839::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ridgescale Tusker", oracle_id: Some("4eef2f24-6a5c-4bc7-b316-dd818dc2741a"), mana_cost: "{3}{G}{G}", type_line: "Creature — Pangolin Beast", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17840::RULES.keywords, deck_limit: authored::card_17840::RULES.deck_limit }, effect: authored::card_17840::RULES.checked_effect(), triggers: authored::card_17840::RULES.triggers, activated: authored::card_17840::RULES.activated, enters: authored::card_17840::RULES.enters, entry: authored::card_17840::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 3 }, rules: &authored::card_17840::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rishkar's Expertise", oracle_id: Some("97407cd0-2bd2-4074-94d3-4ec3d243fa78"), mana_cost: "{4}{G}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17841::RULES.keywords, deck_limit: authored::card_17841::RULES.deck_limit }, effect: authored::card_17841::RULES.checked_effect(), triggers: authored::card_17841::RULES.triggers, activated: authored::card_17841::RULES.activated, enters: authored::card_17841::RULES.enters, entry: authored::card_17841::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 4 }, rules: &authored::card_17841::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rishkar, Peema Renegade", oracle_id: Some("761021ce-4559-464e-aa03-85c2fe78e267"), mana_cost: "{2}{G}", type_line: "Legendary Creature — Elf Druid", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17842::RULES.keywords, deck_limit: authored::card_17842::RULES.deck_limit }, effect: authored::card_17842::RULES.checked_effect(), triggers: authored::card_17842::RULES.triggers, activated: authored::card_17842::RULES.activated, enters: authored::card_17842::RULES.enters, entry: authored::card_17842::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_17842::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rogue Refiner", oracle_id: Some("b2f09e41-0a91-4fb6-8804-874b3a5166b0"), mana_cost: "{1}{G}{U}", type_line: "Creature — Human Rogue", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17843::RULES.keywords, deck_limit: authored::card_17843::RULES.deck_limit }, effect: authored::card_17843::RULES.checked_effect(), triggers: authored::card_17843::RULES.triggers, activated: authored::card_17843::RULES.activated, enters: authored::card_17843::RULES.enters, entry: authored::card_17843::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_17843::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Scrounging Bandar", oracle_id: Some("8e1eff5a-77e8-4ea2-96b8-547504f83b45"), mana_cost: "{1}{G}", type_line: "Creature — Cat Monkey", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17844::RULES.keywords, deck_limit: authored::card_17844::RULES.deck_limit }, effect: authored::card_17844::RULES.checked_effect(), triggers: authored::card_17844::RULES.triggers, activated: authored::card_17844::RULES.activated, enters: authored::card_17844::RULES.enters, entry: authored::card_17844::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_17844::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tezzeret the Schemer", oracle_id: Some("49d64ecb-3a4f-4013-9a34-8b1539a91e96"), mana_cost: "{2}{U}{B}", type_line: "Legendary Planeswalker — Tezzeret", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17845::RULES.keywords, deck_limit: authored::card_17845::RULES.deck_limit }, effect: authored::card_17845::RULES.checked_effect(), triggers: authored::card_17845::RULES.triggers, activated: authored::card_17845::RULES.activated, enters: authored::card_17845::RULES.enters, entry: authored::card_17845::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_17845::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tezzeret's Betrayal", oracle_id: Some("a660e7a0-0750-475d-a4bd-de5b37d53e97"), mana_cost: "{3}{U}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17846::RULES.keywords, deck_limit: authored::card_17846::RULES.deck_limit }, effect: authored::card_17846::RULES.checked_effect(), triggers: authored::card_17846::RULES.triggers, activated: authored::card_17846::RULES.activated, enters: authored::card_17846::RULES.enters, entry: authored::card_17846::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_17846::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tezzeret's Touch", oracle_id: Some("c6f2c767-3c8e-4113-b271-ea7c19583e6c"), mana_cost: "{1}{U}{B}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17847::RULES.keywords, deck_limit: authored::card_17847::RULES.deck_limit }, effect: authored::card_17847::RULES.checked_effect(), triggers: authored::card_17847::RULES.triggers, activated: authored::card_17847::RULES.activated, enters: authored::card_17847::RULES.enters, entry: authored::card_17847::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_17847::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tezzeret, Master of Metal", oracle_id: Some("3fba19a9-44c6-4771-9587-9d2c4009e996"), mana_cost: "{4}{U}{B}", type_line: "Legendary Planeswalker — Tezzeret", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17848::RULES.keywords, deck_limit: authored::card_17848::RULES.deck_limit }, effect: authored::card_17848::RULES.checked_effect(), triggers: authored::card_17848::RULES.triggers, activated: authored::card_17848::RULES.activated, enters: authored::card_17848::RULES.enters, entry: authored::card_17848::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_17848::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Winding Constrictor", oracle_id: Some("c9404d7d-a026-4082-9fcb-1ab571a136b5"), mana_cost: "{B}{G}", type_line: "Creature — Snake", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17849::RULES.keywords, deck_limit: authored::card_17849::RULES.deck_limit }, effect: authored::card_17849::RULES.checked_effect(), triggers: authored::card_17849::RULES.triggers, activated: authored::card_17849::RULES.activated, enters: authored::card_17849::RULES.enters, entry: authored::card_17849::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 0 }, rules: &authored::card_17849::RULES },
];
}
pub use cards::ENTRIES;
