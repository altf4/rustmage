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
pub(super) mod card_0020 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/aang_s_iceberg.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0021 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/aang_s_journey.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0022 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/aang_swift_savior_aang_and_la_ocean_s_fury.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_0023 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/aang_at_the_crossroads_aang_destined_savior.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_0024 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/aang_the_last_airbender.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0026 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/abandon_attachments.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0027 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/abandoned_air_temple.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0047 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/accumulate_wisdom.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0098 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/agna_qel_a.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0103 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/air_nomad_legacy.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0105 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/airbender_ascension.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0106 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/airbender_s_reversal.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0107 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/airbending_lesson.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0109 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/airship_engine_room.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0135 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/allies_at_last.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0186 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/appa_loyal_sky_bison.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0187 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/appa_steadfast_guardian.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0275 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/avatar_aang_aang_master_of_elements.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_0276 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/avatar_destiny.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0277 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/avatar_enthusiasts.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0279 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/avatar_s_wrath.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0296 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/azula_always_lies.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0297 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/azula_cunning_usurper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0298 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/azula_on_the_hunt.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0300 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/ba_sing_se.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0303 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/badgermole.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0304 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/badgermole_cub.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0336 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/barrels_of_blasting_jelly.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0372 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/beetle_headed_merchants.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0375 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/beifong_s_bounty_hunters.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0384 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/bender_s_waterskin.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0385 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/benevolent_river_spirit.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0427 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/bitter_work.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0474 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/boar_q_pine.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0482 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/boiling_rock_prison.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0483 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/boiling_rock_rioter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0502 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/boomerang_basics.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0582 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/bumi_bash.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0583 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/bumi_king_of_three_trials.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0584 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/bumi_unleashed.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0605 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/buzzard_wasp_colony.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0623 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/callous_inspector.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0637 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/canyon_crawler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0678 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/cat_gator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0679 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/cat_owl.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0806 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/combustion_man.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0807 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/combustion_technique.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0819 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/compassionate_healer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0855 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/corrupt_court_official.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0880 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/crashing_wave.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0887 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/crescent_island_temple.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0900 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/cruel_administrator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0926 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/cunning_maneuver.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0931 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/curious_farm_animals.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0942 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/cycle_of_renewal.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0946 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/dai_li_agents.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0947 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/dai_li_indoctrination.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0986 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/day_of_black_sun.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0999 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/deadly_precision.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1054 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/deserter_s_disciple.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1060 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/destined_confrontation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1076 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/diligent_zookeeper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1162 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/dragonfly_swarm.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1232 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/earth_king_s_lieutenant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1233 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/earth_kingdom_general.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1234 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/earth_kingdom_jailer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1235 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/earth_kingdom_protectors.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1236 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/earth_kingdom_soldier.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1237 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/earth_rumble.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1238 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/earth_rumble_wrestlers.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1239 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/earth_village_ruffians.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1241 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/earthbender_ascension.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1242 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/earthbending_lesson.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1243 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/earthen_ally.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1283 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/elemental_teachings.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1304 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/ember_island_production.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1338 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/energybending.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1344 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/enter_the_avatar_state.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1352 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/epic_downfall.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1441 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/fancy_footwork.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1448 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/fatal_fissure.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1450 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/fated_firepower.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1516 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/fire_lord_azula.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1517 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/fire_lord_zuko.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1519 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/fire_nation_attacks.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1520 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/fire_nation_cadets.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1521 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/fire_nation_engineer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1522 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/fire_nation_palace.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1523 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/fire_nation_raider.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1524 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/fire_nation_warship.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1525 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/fire_navy_trebuchet.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1526 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/fire_sages.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1528 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/firebender_ascension.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1529 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/firebending_lesson.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1530 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/firebending_student.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1536 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/first_time_flyer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1556 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/flexible_waterbender.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1565 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/flopsie_bumi_s_buddy.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1575 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/foggy_bottom_swamp.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1576 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/foggy_swamp_hunters.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1577 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/foggy_swamp_spirit_keeper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1578 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/foggy_swamp_vinebender.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1579 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/foggy_swamp_visions.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1591 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/forecasting_fortune_teller.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1697 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/gather_the_white_lotus.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1725 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/geyser_leaper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1739 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/giant_koi.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1777 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/glider_kids.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1778 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/glider_staff.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1842 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/gran_gran.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1861 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/great_divide_guide.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1912 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/guru_pathik.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1926 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/hakoda_selfless_commander.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1933 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/hama_the_bloodbender.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1957 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/haru_hidden_talent.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1982 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/heartless_act.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1991 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/hei_bai_spirit_of_balance.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2012 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/hermitic_herbalist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2055 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/hog_monkey.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2064 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/honest_work.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2085 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/how_to_start_a_riot.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2132 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/iguana_parrot.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2210 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/invasion_reinforcements.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2211 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/invasion_submersible.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2212 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/invasion_tactics.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2221 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/iroh_s_demonstration.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2222 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/iroh_grand_lotus.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2223 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/iroh_tea_master.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2240 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/it_ll_quench_ya.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2259 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/jasmine_dragon_tea_shop.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2267 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/jeong_jeong_s_deserters.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2268 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/jeong_jeong_the_deserter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2275 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/jet_s_brainwashing.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2276 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/jet_freedom_fighter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2288 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/joo_dee_one_of_many.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2298 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/june_bounty_hunter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2323 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/katara_bending_prodigy.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2324 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/katara_water_tribe_s_hope.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2325 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/katara_the_fearless.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2390 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/knowledge_seeker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2391 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/koh_the_face_stealer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2429 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/kyoshi_battle_fan.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2430 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/kyoshi_island_plaza.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2431 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/kyoshi_village.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2432 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/kyoshi_warriors.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2466 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/leaves_from_the_vine.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2530 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/lo_and_li_twin_tutors.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2541 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/long_feng_grand_secretariat.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2562 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/lost_days.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2630 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/mai_jaded_edge.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2631 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/mai_scornful_striker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2679 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/master_pakku.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2680 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/master_piandao.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2704 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/meditation_pools.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2722 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/merchant_of_many_hats.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2728 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/messenger_hawk.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2732 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/meteor_sword.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2800 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/misty_palms_oasis.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2826 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/momo_friendly_flier.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2827 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/momo_playful_pet.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2831 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/mongoose_lizard.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2963 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/north_pole_gates.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2964 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/north_pole_patrol.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2967 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/northern_air_temple.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2987 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/obsessive_pursuit.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2990 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/octopus_form.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3012 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/omashu_city.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3038 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/origin_of_metalbending.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3051 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/ostrich_horse.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3053 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/otter_penguin.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3083 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/ozai_s_cruelty.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3084 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/ozai_the_phoenix_king.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3110 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/path_to_redemption.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3149 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/phoenix_fleet_airship.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3164 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/pillar_launch.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3171 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/pirate_peddlers.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3181 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/planetarium_of_wan_shi_tong.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3183 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/platypus_bear.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3225 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/pretending_poxbearers.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3226 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/price_of_freedom.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3250 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/professor_zei_anthropologist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3325 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/rabaroo_troop.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3367 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/ran_and_shaw.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3390 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/raucous_audience.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3394 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/raven_eagle.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3405 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/razor_rings.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3412 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/realm_of_koh.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3418 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/rebellious_captives.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3434 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/redirect_lightning.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3567 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/rockalanche.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3573 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/rocky_rebuke.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3595 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/rough_rhino_cavalry.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3602 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/rowdy_snowballers.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3614 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/ruinous_waterbending.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3615 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/rumble_arena.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3641 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/saber_tooth_moose_lion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3674 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/sandbender_scavengers.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3675 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/sandbenders_storm.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3761 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/secret_tunnel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3762 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/secret_of_bloodbending.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3773 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/seismic_sense.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3795 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/serpent_of_the_pass.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3796 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/serpent_s_pass.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3814 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/shared_roots.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3952 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/sokka_s_haiku.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3953 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/sokka_bold_boomeranger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3954 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/sokka_lateral_strategist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3955 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/sokka_tenacious_tactician.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3957 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/sold_out.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3961 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/solstice_revelations.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3984 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/south_pole_voyager.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3986 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/southern_air_temple.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3989 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/sozin_s_comet.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3991 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/sparring_dummy.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4056 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/spirit_water_revival.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4206 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/suki_courageous_rescuer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4207 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/suki_kyoshi_warrior.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4230 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/sun_warriors.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4232 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/sun_blessed_peak.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4285 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/swampsnare_trap.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4350 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/team_avatar.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4386 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/teo_spirited_glider.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4424 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/the_boulder_ready_to_rumble.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4425 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/the_cave_of_two_lovers.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4438 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/the_earth_king.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4448 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/the_fire_nation_drill.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4459 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/the_last_agni_kai.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4463 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/the_legend_of_kuruk_avatar_kuruk.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_4464 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/the_legend_of_kyoshi_avatar_kyoshi.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_4465 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/the_legend_of_roku_avatar_roku.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_4466 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/the_legend_of_yangchen_avatar_yangchen.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_4467 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/the_lion_turtle.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4474 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/the_mechanist_aerial_artisan.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4490 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/the_rise_of_sozin_fire_lord_sozin.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_4502 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/the_spirit_oasis.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4511 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/the_unagi_of_kyoshi_island.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4514 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/the_walls_of_ba_sing_se.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4598 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/tiger_dillo.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4599 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/tiger_seal.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4621 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/tolls_of_war.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4633 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/toph_hardheaded_teacher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4634 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/toph_the_blind_bandit.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4635 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/toph_the_first_metalbender.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4673 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/treetop_freedom_fighters.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4692 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/true_ancestry.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4694 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/trusty_boomerang.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4700 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/tundra_tank.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4711 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/turtle_duck.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4716 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/twin_blades.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4732 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/ty_lee_artful_acrobat.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4733 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/ty_lee_chi_blocker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4758 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/uncle_iroh.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4786 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/united_front.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4789 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/unlucky_cabbage_merchant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4867 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/vengeful_villagers.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4899 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/vindictive_warden.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4959 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/walltop_sentries.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4961 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/wan_shi_tong_librarian.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4965 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/wandering_musicians.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4970 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/war_balloon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4987 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/wartime_protestors.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4994 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/water_tribe_captain.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4995 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/water_tribe_rallier.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4997 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/waterbender_ascension.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4998 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/waterbending_lesson.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4999 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/waterbending_scroll.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5003 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/watery_grasp.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5043 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/white_lotus_hideout.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5044 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/white_lotus_reinforcements.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5045 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/white_lotus_tile.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5105 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/wolfbat.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5139 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/yip_yip.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5145 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/yue_the_moon_spirit.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5149 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/yuyan_archers.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5160 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/zhao_ruthless_admiral.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5161 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/zhao_the_moon_slayer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5175 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/zuko_s_conviction.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5176 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/zuko_s_exile.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5177 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/zuko_conflicted.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5178 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/zuko_exiled_prince.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5482 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/aang_and_la_ocean_s_fury.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5698 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/aang_destined_savior.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5699 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/aang_master_of_elements.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5700 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/avatar_kuruk.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5701 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/avatar_kyoshi.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5702 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/avatar_roku.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5703 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/avatar_yangchen.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5704 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/fire_lord_sozin.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5705 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/token_spirit.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5706 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/token_soldier_firebending.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5707 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/token_dragon_firebending.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5708 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/token_bear.rs"));
const _: () = assert!(matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5709 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/token_monk_prowess.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5710 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/tla/token_ballistic_boulder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
}
#[rustfmt::skip]
pub static ENTRIES: [CatalogueEntry; 294] = [
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aang's Iceberg", oracle_id: Some("646f9ad8-9d18-4b42-954a-e21a62e9f0e8"), mana_cost: "{2}{W}", type_line: "Enchantment", oracle_keywords: &["Flash", "Waterbend", "Scry"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0020::RULES.keywords, deck_limit: authored::card_0020::RULES.deck_limit }, effect: authored::card_0020::RULES.checked_effect(), triggers: authored::card_0020::RULES.triggers, activated: authored::card_0020::RULES.activated, enters: authored::card_0020::RULES.enters, entry: authored::card_0020::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_0020::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aang's Journey", oracle_id: Some("ddf461b9-a205-4dc7-a9c3-c047b1ff709f"), mana_cost: "{2}", type_line: "Sorcery — Lesson", oracle_keywords: &["Kicker"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0021::RULES.keywords, deck_limit: authored::card_0021::RULES.deck_limit }, effect: authored::card_0021::RULES.checked_effect(), triggers: authored::card_0021::RULES.triggers, activated: authored::card_0021::RULES.activated, enters: authored::card_0021::RULES.enters, entry: authored::card_0021::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_0021::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aang, Swift Savior", oracle_id: Some("cbf09050-39d0-463b-96db-9e22011ae0d8"), mana_cost: "{1}{W}{U}", type_line: "Legendary Creature — Human Avatar Ally", oracle_keywords: &["Flash", "Flying", "Airbend", "Waterbend"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_0022::RULES.keywords, deck_limit: authored::card_0022::RULES.deck_limit }, effect: authored::card_0022::RULES.checked_effect(), triggers: authored::card_0022::RULES.triggers, activated: authored::card_0022::RULES.activated, enters: authored::card_0022::RULES.enters, entry: authored::card_0022::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_0022::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aang, at the Crossroads", oracle_id: Some("96e5d4a1-e59f-4140-823f-a17e15ee5d8d"), mana_cost: "{2}{G}{W}{U}", type_line: "Legendary Creature — Human Avatar Ally", oracle_keywords: &["Flying", "Transform"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_0023::RULES.keywords, deck_limit: authored::card_0023::RULES.deck_limit }, effect: authored::card_0023::RULES.checked_effect(), triggers: authored::card_0023::RULES.triggers, activated: authored::card_0023::RULES.activated, enters: authored::card_0023::RULES.enters, entry: authored::card_0023::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_0023::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aang, the Last Airbender", oracle_id: Some("70564c3a-858f-498e-8b92-acb3ca54ae7e"), mana_cost: "{3}{W}", type_line: "Legendary Creature — Human Avatar Ally", oracle_keywords: &["Flying", "Airbend"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_0024::RULES.keywords, deck_limit: authored::card_0024::RULES.deck_limit }, effect: authored::card_0024::RULES.checked_effect(), triggers: authored::card_0024::RULES.triggers, activated: authored::card_0024::RULES.activated, enters: authored::card_0024::RULES.enters, entry: authored::card_0024::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_0024::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Abandon Attachments", oracle_id: Some("82333385-631f-4abf-b159-bb367f1c6fd9"), mana_cost: "{1}{U/R}", type_line: "Instant — Lesson", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0026::RULES.keywords, deck_limit: authored::card_0026::RULES.deck_limit }, effect: authored::card_0026::RULES.checked_effect(), triggers: authored::card_0026::RULES.triggers, activated: authored::card_0026::RULES.activated, enters: authored::card_0026::RULES.enters, entry: authored::card_0026::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_0026::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Abandoned Air Temple", oracle_id: Some("9575d7ce-f26d-4b90-87a3-6329e9799572"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0027::RULES.keywords, deck_limit: authored::card_0027::RULES.deck_limit }, effect: authored::card_0027::RULES.checked_effect(), triggers: authored::card_0027::RULES.triggers, activated: authored::card_0027::RULES.activated, enters: authored::card_0027::RULES.enters, entry: authored::card_0027::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_0027::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Accumulate Wisdom", oracle_id: Some("a63eb744-71c4-447d-9372-c3a734f022c5"), mana_cost: "{1}{U}", type_line: "Instant — Lesson", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0047::RULES.keywords, deck_limit: authored::card_0047::RULES.deck_limit }, effect: authored::card_0047::RULES.checked_effect(), triggers: authored::card_0047::RULES.triggers, activated: authored::card_0047::RULES.activated, enters: authored::card_0047::RULES.enters, entry: authored::card_0047::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_0047::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Agna Qel'a", oracle_id: Some("22d0a848-2126-48f0-9050-38daaf93b1d0"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0098::RULES.keywords, deck_limit: authored::card_0098::RULES.deck_limit }, effect: authored::card_0098::RULES.checked_effect(), triggers: authored::card_0098::RULES.triggers, activated: authored::card_0098::RULES.activated, enters: authored::card_0098::RULES.enters, entry: authored::card_0098::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_0098::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Air Nomad Legacy", oracle_id: Some("9e830359-ab92-4bfd-82b3-d9c67ac80cf7"), mana_cost: "{W}{U}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0103::RULES.keywords, deck_limit: authored::card_0103::RULES.deck_limit }, effect: authored::card_0103::RULES.checked_effect(), triggers: authored::card_0103::RULES.triggers, activated: authored::card_0103::RULES.activated, enters: authored::card_0103::RULES.enters, entry: authored::card_0103::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_0103::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Airbender Ascension", oracle_id: Some("c4d2fdf9-637d-4e97-ae33-45f2d27bf8cd"), mana_cost: "{1}{W}", type_line: "Enchantment", oracle_keywords: &["Airbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0105::RULES.keywords, deck_limit: authored::card_0105::RULES.deck_limit }, effect: authored::card_0105::RULES.checked_effect(), triggers: authored::card_0105::RULES.triggers, activated: authored::card_0105::RULES.activated, enters: authored::card_0105::RULES.enters, entry: authored::card_0105::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_0105::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Airbender's Reversal", oracle_id: Some("64e3791b-de99-4eed-af49-cbec218c28aa"), mana_cost: "{1}{W}", type_line: "Instant — Lesson", oracle_keywords: &["Airbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0106::RULES.keywords, deck_limit: authored::card_0106::RULES.deck_limit }, effect: authored::card_0106::RULES.checked_effect(), triggers: authored::card_0106::RULES.triggers, activated: authored::card_0106::RULES.activated, enters: authored::card_0106::RULES.enters, entry: authored::card_0106::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_0106::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Airbending Lesson", oracle_id: Some("e101b744-9175-4aa5-bf80-d6944359e538"), mana_cost: "{2}{W}", type_line: "Instant — Lesson", oracle_keywords: &["Airbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0107::RULES.keywords, deck_limit: authored::card_0107::RULES.deck_limit }, effect: authored::card_0107::RULES.checked_effect(), triggers: authored::card_0107::RULES.triggers, activated: authored::card_0107::RULES.activated, enters: authored::card_0107::RULES.enters, entry: authored::card_0107::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_0107::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Airship Engine Room", oracle_id: Some("01ed9139-293d-4477-a145-3c6fe59266c7"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0109::RULES.keywords, deck_limit: authored::card_0109::RULES.deck_limit }, effect: authored::card_0109::RULES.checked_effect(), triggers: authored::card_0109::RULES.triggers, activated: authored::card_0109::RULES.activated, enters: authored::card_0109::RULES.enters, entry: authored::card_0109::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_0109::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Allies at Last", oracle_id: Some("c15e5e93-2eff-407d-ae75-437e36ef85ba"), mana_cost: "{2}{G}", type_line: "Instant", oracle_keywords: &["Affinity"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0135::RULES.keywords, deck_limit: authored::card_0135::RULES.deck_limit }, effect: authored::card_0135::RULES.checked_effect(), triggers: authored::card_0135::RULES.triggers, activated: authored::card_0135::RULES.activated, enters: authored::card_0135::RULES.enters, entry: authored::card_0135::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_0135::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Appa, Loyal Sky Bison", oracle_id: Some("c6e28cf0-81c7-4f52-a29b-988cc6fd31ee"), mana_cost: "{4}{W}{W}", type_line: "Legendary Creature — Bison Ally", oracle_keywords: &["Flying", "Airbend"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_0186::RULES.keywords, deck_limit: authored::card_0186::RULES.deck_limit }, effect: authored::card_0186::RULES.checked_effect(), triggers: authored::card_0186::RULES.triggers, activated: authored::card_0186::RULES.activated, enters: authored::card_0186::RULES.enters, entry: authored::card_0186::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_0186::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Appa, Steadfast Guardian", oracle_id: Some("03c141ca-11e4-4927-a6bd-980ee1203c73"), mana_cost: "{2}{W}{W}", type_line: "Legendary Creature — Bison Ally", oracle_keywords: &["Flying", "Airbend", "Flash"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_0187::RULES.keywords, deck_limit: authored::card_0187::RULES.deck_limit }, effect: authored::card_0187::RULES.checked_effect(), triggers: authored::card_0187::RULES.triggers, activated: authored::card_0187::RULES.activated, enters: authored::card_0187::RULES.enters, entry: authored::card_0187::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_0187::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Avatar Aang", oracle_id: Some("b4872bac-5822-4c35-9b73-38c4e3ffa477"), mana_cost: "{R}{G}{W}{U}", type_line: "Legendary Creature — Human Avatar Ally", oracle_keywords: &["Flying", "Firebending", "Transform"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_0275::RULES.keywords, deck_limit: authored::card_0275::RULES.deck_limit }, effect: authored::card_0275::RULES.checked_effect(), triggers: authored::card_0275::RULES.triggers, activated: authored::card_0275::RULES.activated, enters: authored::card_0275::RULES.enters, entry: authored::card_0275::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 0, 1, 1, 0], generic: 0 }, rules: &authored::card_0275::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Avatar Destiny", oracle_id: Some("ecb81888-589b-4486-a444-e0c26384854e"), mana_cost: "{2}{G}{G}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant", "Mill"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0276::RULES.keywords, deck_limit: authored::card_0276::RULES.deck_limit }, effect: authored::card_0276::RULES.checked_effect(), triggers: authored::card_0276::RULES.triggers, activated: authored::card_0276::RULES.activated, enters: authored::card_0276::RULES.enters, entry: authored::card_0276::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 2 }, rules: &authored::card_0276::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Avatar Enthusiasts", oracle_id: Some("7b0d9d79-2e86-4079-8db3-500483c8807e"), mana_cost: "{2}{W}", type_line: "Creature — Human Peasant Ally", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0277::RULES.keywords, deck_limit: authored::card_0277::RULES.deck_limit }, effect: authored::card_0277::RULES.checked_effect(), triggers: authored::card_0277::RULES.triggers, activated: authored::card_0277::RULES.activated, enters: authored::card_0277::RULES.enters, entry: authored::card_0277::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_0277::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Avatar's Wrath", oracle_id: Some("e3431dae-969c-4896-9f9e-a80e7bec4bdf"), mana_cost: "{2}{W}{W}", type_line: "Sorcery", oracle_keywords: &["Airbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0279::RULES.keywords, deck_limit: authored::card_0279::RULES.deck_limit }, effect: authored::card_0279::RULES.checked_effect(), triggers: authored::card_0279::RULES.triggers, activated: authored::card_0279::RULES.activated, enters: authored::card_0279::RULES.enters, entry: authored::card_0279::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_0279::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Azula Always Lies", oracle_id: Some("f56c6c35-d09b-4bee-a685-98e9afed13d1"), mana_cost: "{1}{B}", type_line: "Instant — Lesson", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0296::RULES.keywords, deck_limit: authored::card_0296::RULES.deck_limit }, effect: authored::card_0296::RULES.checked_effect(), triggers: authored::card_0296::RULES.triggers, activated: authored::card_0296::RULES.activated, enters: authored::card_0296::RULES.enters, entry: authored::card_0296::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_0296::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Azula, Cunning Usurper", oracle_id: Some("7c9e351d-2e6c-4050-9c3d-b15bb9255a4d"), mana_cost: "{2}{U}{B}{B}", type_line: "Legendary Creature — Human Noble Rogue", oracle_keywords: &["Firebending"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_0297::RULES.keywords, deck_limit: authored::card_0297::RULES.deck_limit }, effect: authored::card_0297::RULES.checked_effect(), triggers: authored::card_0297::RULES.triggers, activated: authored::card_0297::RULES.activated, enters: authored::card_0297::RULES.enters, entry: authored::card_0297::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 2, 0, 0, 0], generic: 2 }, rules: &authored::card_0297::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Azula, On the Hunt", oracle_id: Some("89f96032-5cba-404d-82b0-38d2be963e4b"), mana_cost: "{3}{B}", type_line: "Legendary Creature — Human Noble", oracle_keywords: &["Firebending"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_0298::RULES.keywords, deck_limit: authored::card_0298::RULES.deck_limit }, effect: authored::card_0298::RULES.checked_effect(), triggers: authored::card_0298::RULES.triggers, activated: authored::card_0298::RULES.activated, enters: authored::card_0298::RULES.enters, entry: authored::card_0298::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_0298::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ba Sing Se", oracle_id: Some("de1ae205-ca5b-4d26-8194-ca85f1406e53"), mana_cost: "", type_line: "Land", oracle_keywords: &["Earthbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0300::RULES.keywords, deck_limit: authored::card_0300::RULES.deck_limit }, effect: authored::card_0300::RULES.checked_effect(), triggers: authored::card_0300::RULES.triggers, activated: authored::card_0300::RULES.activated, enters: authored::card_0300::RULES.enters, entry: authored::card_0300::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_0300::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Badgermole", oracle_id: Some("2084a7f6-226b-4fb4-a30e-703f674d33b4"), mana_cost: "{4}{G}", type_line: "Creature — Badger Mole", oracle_keywords: &["Earthbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0303::RULES.keywords, deck_limit: authored::card_0303::RULES.deck_limit }, effect: authored::card_0303::RULES.checked_effect(), triggers: authored::card_0303::RULES.triggers, activated: authored::card_0303::RULES.activated, enters: authored::card_0303::RULES.enters, entry: authored::card_0303::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_0303::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Badgermole Cub", oracle_id: Some("2b0afb89-0944-4861-b9c3-e909e2ac215e"), mana_cost: "{1}{G}", type_line: "Creature — Badger Mole", oracle_keywords: &["Earthbend"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_0304::RULES.keywords, deck_limit: authored::card_0304::RULES.deck_limit }, effect: authored::card_0304::RULES.checked_effect(), triggers: authored::card_0304::RULES.triggers, activated: authored::card_0304::RULES.activated, enters: authored::card_0304::RULES.enters, entry: authored::card_0304::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_0304::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Barrels of Blasting Jelly", oracle_id: Some("c6cd520c-106b-4ee5-bc02-6c5fbdbc78dd"), mana_cost: "{1}", type_line: "Artifact", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0336::RULES.keywords, deck_limit: authored::card_0336::RULES.deck_limit }, effect: authored::card_0336::RULES.checked_effect(), triggers: authored::card_0336::RULES.triggers, activated: authored::card_0336::RULES.activated, enters: authored::card_0336::RULES.enters, entry: authored::card_0336::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_0336::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Beetle-Headed Merchants", oracle_id: Some("0e6609b4-f359-4bf1-a06e-f4317a0e7b3c"), mana_cost: "{4}{B}", type_line: "Creature — Human Citizen", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0372::RULES.keywords, deck_limit: authored::card_0372::RULES.deck_limit }, effect: authored::card_0372::RULES.checked_effect(), triggers: authored::card_0372::RULES.triggers, activated: authored::card_0372::RULES.activated, enters: authored::card_0372::RULES.enters, entry: authored::card_0372::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_0372::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Beifong's Bounty Hunters", oracle_id: Some("8561b088-56b3-4732-82e9-8da1e3affd55"), mana_cost: "{2}{B}{G}", type_line: "Creature — Human Mercenary", oracle_keywords: &["Earthbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0375::RULES.keywords, deck_limit: authored::card_0375::RULES.deck_limit }, effect: authored::card_0375::RULES.checked_effect(), triggers: authored::card_0375::RULES.triggers, activated: authored::card_0375::RULES.activated, enters: authored::card_0375::RULES.enters, entry: authored::card_0375::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 2 }, rules: &authored::card_0375::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bender's Waterskin", oracle_id: Some("3bc46467-323f-4cbf-9d0a-f3d2ae3c3a34"), mana_cost: "{3}", type_line: "Artifact", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0384::RULES.keywords, deck_limit: authored::card_0384::RULES.deck_limit }, effect: authored::card_0384::RULES.checked_effect(), triggers: authored::card_0384::RULES.triggers, activated: authored::card_0384::RULES.activated, enters: authored::card_0384::RULES.enters, entry: authored::card_0384::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_0384::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Benevolent River Spirit", oracle_id: Some("12d91743-1ccb-4f2b-b2a9-1c2b34f7c8eb"), mana_cost: "{U}{U}", type_line: "Creature — Spirit", oracle_keywords: &["Scry", "Flying", "Ward", "Waterbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0385::RULES.keywords, deck_limit: authored::card_0385::RULES.deck_limit }, effect: authored::card_0385::RULES.checked_effect(), triggers: authored::card_0385::RULES.triggers, activated: authored::card_0385::RULES.activated, enters: authored::card_0385::RULES.enters, entry: authored::card_0385::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_0385::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bitter Work", oracle_id: Some("e9a24ed8-e844-4c50-b386-bc28da9989b1"), mana_cost: "{1}{R}{G}", type_line: "Enchantment", oracle_keywords: &["Exhaust", "Earthbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0427::RULES.keywords, deck_limit: authored::card_0427::RULES.deck_limit }, effect: authored::card_0427::RULES.checked_effect(), triggers: authored::card_0427::RULES.triggers, activated: authored::card_0427::RULES.activated, enters: authored::card_0427::RULES.enters, entry: authored::card_0427::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 1 }, rules: &authored::card_0427::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Boar-q-pine", oracle_id: Some("551e4356-5b1f-475c-a64b-9c50ea9b0368"), mana_cost: "{2}{R}", type_line: "Creature — Boar Porcupine", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0474::RULES.keywords, deck_limit: authored::card_0474::RULES.deck_limit }, effect: authored::card_0474::RULES.checked_effect(), triggers: authored::card_0474::RULES.triggers, activated: authored::card_0474::RULES.activated, enters: authored::card_0474::RULES.enters, entry: authored::card_0474::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_0474::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Boiling Rock Prison", oracle_id: Some("6caabc45-4644-4941-a2f3-f04ee7b50a89"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0482::RULES.keywords, deck_limit: authored::card_0482::RULES.deck_limit }, effect: authored::card_0482::RULES.checked_effect(), triggers: authored::card_0482::RULES.triggers, activated: authored::card_0482::RULES.activated, enters: authored::card_0482::RULES.enters, entry: authored::card_0482::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_0482::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Boiling Rock Rioter", oracle_id: Some("5193172c-9024-409e-bd9e-0387971d65fe"), mana_cost: "{2}{B}", type_line: "Creature — Human Rogue Ally", oracle_keywords: &["Firebending"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0483::RULES.keywords, deck_limit: authored::card_0483::RULES.deck_limit }, effect: authored::card_0483::RULES.checked_effect(), triggers: authored::card_0483::RULES.triggers, activated: authored::card_0483::RULES.activated, enters: authored::card_0483::RULES.enters, entry: authored::card_0483::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_0483::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Boomerang Basics", oracle_id: Some("acd881eb-f3b4-4174-9fc2-e3c7c213886b"), mana_cost: "{U}", type_line: "Sorcery — Lesson", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0502::RULES.keywords, deck_limit: authored::card_0502::RULES.deck_limit }, effect: authored::card_0502::RULES.checked_effect(), triggers: authored::card_0502::RULES.triggers, activated: authored::card_0502::RULES.activated, enters: authored::card_0502::RULES.enters, entry: authored::card_0502::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_0502::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bumi Bash", oracle_id: Some("629f247c-1e64-4c32-8892-0716ed469d1c"), mana_cost: "{3}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0582::RULES.keywords, deck_limit: authored::card_0582::RULES.deck_limit }, effect: authored::card_0582::RULES.checked_effect(), triggers: authored::card_0582::RULES.triggers, activated: authored::card_0582::RULES.activated, enters: authored::card_0582::RULES.enters, entry: authored::card_0582::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_0582::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bumi, King of Three Trials", oracle_id: Some("f7493bcf-5c17-4562-a759-37082ec49ff8"), mana_cost: "{5}{G}", type_line: "Legendary Creature — Human Noble Ally", oracle_keywords: &["Earthbend", "Scry"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_0583::RULES.keywords, deck_limit: authored::card_0583::RULES.deck_limit }, effect: authored::card_0583::RULES.checked_effect(), triggers: authored::card_0583::RULES.triggers, activated: authored::card_0583::RULES.activated, enters: authored::card_0583::RULES.enters, entry: authored::card_0583::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 5 }, rules: &authored::card_0583::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bumi, Unleashed", oracle_id: Some("1fef13d8-5da2-46a6-91ed-7a31bd46e538"), mana_cost: "{3}{R}{G}", type_line: "Legendary Creature — Human Noble Ally", oracle_keywords: &["Trample", "Earthbend"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_0584::RULES.keywords, deck_limit: authored::card_0584::RULES.deck_limit }, effect: authored::card_0584::RULES.checked_effect(), triggers: authored::card_0584::RULES.triggers, activated: authored::card_0584::RULES.activated, enters: authored::card_0584::RULES.enters, entry: authored::card_0584::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 3 }, rules: &authored::card_0584::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Buzzard-Wasp Colony", oracle_id: Some("29fd050c-dd1d-4e1b-b3cc-f7d8d18e4dcb"), mana_cost: "{3}{B}", type_line: "Creature — Bird Insect", oracle_keywords: &["Flying"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0605::RULES.keywords, deck_limit: authored::card_0605::RULES.deck_limit }, effect: authored::card_0605::RULES.checked_effect(), triggers: authored::card_0605::RULES.triggers, activated: authored::card_0605::RULES.activated, enters: authored::card_0605::RULES.enters, entry: authored::card_0605::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_0605::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Callous Inspector", oracle_id: Some("5d950fd4-8956-4b1a-ab0f-ab31bcffce4e"), mana_cost: "{B}", type_line: "Creature — Human Soldier", oracle_keywords: &["Menace"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0623::RULES.keywords, deck_limit: authored::card_0623::RULES.deck_limit }, effect: authored::card_0623::RULES.checked_effect(), triggers: authored::card_0623::RULES.triggers, activated: authored::card_0623::RULES.activated, enters: authored::card_0623::RULES.enters, entry: authored::card_0623::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_0623::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Canyon Crawler", oracle_id: Some("bac94fc9-808b-4dc9-b405-408dd2aa6194"), mana_cost: "{4}{B}{B}", type_line: "Creature — Spider Beast", oracle_keywords: &["Landcycling", "Food", "Typecycling", "Cycling", "Swampcycling", "Deathtouch"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0637::RULES.keywords, deck_limit: authored::card_0637::RULES.deck_limit }, effect: authored::card_0637::RULES.checked_effect(), triggers: authored::card_0637::RULES.triggers, activated: authored::card_0637::RULES.activated, enters: authored::card_0637::RULES.enters, entry: authored::card_0637::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 4 }, rules: &authored::card_0637::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cat-Gator", oracle_id: Some("349e6b9e-40a8-49bc-9cd3-4a22f5363fa5"), mana_cost: "{6}{B}", type_line: "Creature — Fish Crocodile", oracle_keywords: &["Lifelink"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0678::RULES.keywords, deck_limit: authored::card_0678::RULES.deck_limit }, effect: authored::card_0678::RULES.checked_effect(), triggers: authored::card_0678::RULES.triggers, activated: authored::card_0678::RULES.activated, enters: authored::card_0678::RULES.enters, entry: authored::card_0678::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 6 }, rules: &authored::card_0678::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cat-Owl", oracle_id: Some("ba6840a6-b6fd-4b91-ac1a-a61b7b15849a"), mana_cost: "{3}{W/U}", type_line: "Creature — Cat Bird", oracle_keywords: &["Flying"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0679::RULES.keywords, deck_limit: authored::card_0679::RULES.deck_limit }, effect: authored::card_0679::RULES.checked_effect(), triggers: authored::card_0679::RULES.triggers, activated: authored::card_0679::RULES.activated, enters: authored::card_0679::RULES.enters, entry: authored::card_0679::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_0679::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Combustion Man", oracle_id: Some("533b107c-fd66-45ef-b74e-e6bd9b75ea8f"), mana_cost: "{3}{R}{R}", type_line: "Legendary Creature — Human Assassin", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_0806::RULES.keywords, deck_limit: authored::card_0806::RULES.deck_limit }, effect: authored::card_0806::RULES.checked_effect(), triggers: authored::card_0806::RULES.triggers, activated: authored::card_0806::RULES.activated, enters: authored::card_0806::RULES.enters, entry: authored::card_0806::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_0806::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Combustion Technique", oracle_id: Some("522a04ff-cbfe-47b0-bd29-ef6fc27a6905"), mana_cost: "{1}{R}", type_line: "Instant — Lesson", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0807::RULES.keywords, deck_limit: authored::card_0807::RULES.deck_limit }, effect: authored::card_0807::RULES.checked_effect(), triggers: authored::card_0807::RULES.triggers, activated: authored::card_0807::RULES.activated, enters: authored::card_0807::RULES.enters, entry: authored::card_0807::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_0807::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Compassionate Healer", oracle_id: Some("6ef464bd-2ed0-4f99-af4a-ebf276f55384"), mana_cost: "{1}{W}", type_line: "Creature — Human Cleric Ally", oracle_keywords: &["Scry"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0819::RULES.keywords, deck_limit: authored::card_0819::RULES.deck_limit }, effect: authored::card_0819::RULES.checked_effect(), triggers: authored::card_0819::RULES.triggers, activated: authored::card_0819::RULES.activated, enters: authored::card_0819::RULES.enters, entry: authored::card_0819::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_0819::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Corrupt Court Official", oracle_id: Some("ec84201d-757f-4a7a-b3a2-85ccd5ee81ae"), mana_cost: "{1}{B}", type_line: "Creature — Human Advisor", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0855::RULES.keywords, deck_limit: authored::card_0855::RULES.deck_limit }, effect: authored::card_0855::RULES.checked_effect(), triggers: authored::card_0855::RULES.triggers, activated: authored::card_0855::RULES.activated, enters: authored::card_0855::RULES.enters, entry: authored::card_0855::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_0855::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Crashing Wave", oracle_id: Some("c8d3936f-4c08-4ffe-83c9-7ed26fb8f9cd"), mana_cost: "{U}{U}", type_line: "Sorcery", oracle_keywords: &["Waterbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0880::RULES.keywords, deck_limit: authored::card_0880::RULES.deck_limit }, effect: authored::card_0880::RULES.checked_effect(), triggers: authored::card_0880::RULES.triggers, activated: authored::card_0880::RULES.activated, enters: authored::card_0880::RULES.enters, entry: authored::card_0880::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_0880::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Crescent Island Temple", oracle_id: Some("2886f95e-c4e8-4770-b7de-40985f336cfb"), mana_cost: "{3}{R}", type_line: "Legendary Enchantment — Shrine", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_0887::RULES.keywords, deck_limit: authored::card_0887::RULES.deck_limit }, effect: authored::card_0887::RULES.checked_effect(), triggers: authored::card_0887::RULES.triggers, activated: authored::card_0887::RULES.activated, enters: authored::card_0887::RULES.enters, entry: authored::card_0887::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_0887::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cruel Administrator", oracle_id: Some("24a691f3-88dc-47a5-b5cd-e02bb8026470"), mana_cost: "{3}{B}{R}", type_line: "Creature — Human Soldier", oracle_keywords: &["Raid"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0900::RULES.keywords, deck_limit: authored::card_0900::RULES.deck_limit }, effect: authored::card_0900::RULES.checked_effect(), triggers: authored::card_0900::RULES.triggers, activated: authored::card_0900::RULES.activated, enters: authored::card_0900::RULES.enters, entry: authored::card_0900::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 3 }, rules: &authored::card_0900::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cunning Maneuver", oracle_id: Some("96335212-ec57-4beb-bab1-11c8eaa62119"), mana_cost: "{1}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0926::RULES.keywords, deck_limit: authored::card_0926::RULES.deck_limit }, effect: authored::card_0926::RULES.checked_effect(), triggers: authored::card_0926::RULES.triggers, activated: authored::card_0926::RULES.activated, enters: authored::card_0926::RULES.enters, entry: authored::card_0926::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_0926::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Curious Farm Animals", oracle_id: Some("e451b5aa-5832-42b3-8d72-f67e126a529f"), mana_cost: "{W}", type_line: "Creature — Boar Elk Bird Ox", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0931::RULES.keywords, deck_limit: authored::card_0931::RULES.deck_limit }, effect: authored::card_0931::RULES.checked_effect(), triggers: authored::card_0931::RULES.triggers, activated: authored::card_0931::RULES.activated, enters: authored::card_0931::RULES.enters, entry: authored::card_0931::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_0931::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cycle of Renewal", oracle_id: Some("77eda626-5cef-496d-b291-cfa1ee6fc1fb"), mana_cost: "{2}{G}", type_line: "Instant — Lesson", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0942::RULES.keywords, deck_limit: authored::card_0942::RULES.deck_limit }, effect: authored::card_0942::RULES.checked_effect(), triggers: authored::card_0942::RULES.triggers, activated: authored::card_0942::RULES.activated, enters: authored::card_0942::RULES.enters, entry: authored::card_0942::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_0942::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dai Li Agents", oracle_id: Some("8c05e716-b6eb-4f95-866b-7e43a898ebe2"), mana_cost: "{3}{B}{G}", type_line: "Creature — Human Soldier", oracle_keywords: &["Earthbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0946::RULES.keywords, deck_limit: authored::card_0946::RULES.deck_limit }, effect: authored::card_0946::RULES.checked_effect(), triggers: authored::card_0946::RULES.triggers, activated: authored::card_0946::RULES.activated, enters: authored::card_0946::RULES.enters, entry: authored::card_0946::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 3 }, rules: &authored::card_0946::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dai Li Indoctrination", oracle_id: Some("5591efbc-1b2c-489a-b4f3-935c9b6bd71a"), mana_cost: "{1}{B}", type_line: "Sorcery — Lesson", oracle_keywords: &["Earthbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0947::RULES.keywords, deck_limit: authored::card_0947::RULES.deck_limit }, effect: authored::card_0947::RULES.checked_effect(), triggers: authored::card_0947::RULES.triggers, activated: authored::card_0947::RULES.activated, enters: authored::card_0947::RULES.enters, entry: authored::card_0947::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_0947::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Day of Black Sun", oracle_id: Some("dc857129-533c-41d1-8e8b-1c0443030d69"), mana_cost: "{X}{B}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0986::RULES.keywords, deck_limit: authored::card_0986::RULES.deck_limit }, effect: authored::card_0986::RULES.checked_effect(), triggers: authored::card_0986::RULES.triggers, activated: authored::card_0986::RULES.activated, enters: authored::card_0986::RULES.enters, entry: authored::card_0986::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 0 }, rules: &authored::card_0986::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deadly Precision", oracle_id: Some("d23ca3d2-0731-4df4-a3c6-69ddf0c58601"), mana_cost: "{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0999::RULES.keywords, deck_limit: authored::card_0999::RULES.deck_limit }, effect: authored::card_0999::RULES.checked_effect(), triggers: authored::card_0999::RULES.triggers, activated: authored::card_0999::RULES.activated, enters: authored::card_0999::RULES.enters, entry: authored::card_0999::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_0999::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deserter's Disciple", oracle_id: Some("73ca3132-d849-4cf9-beba-75ba09789332"), mana_cost: "{1}{R}", type_line: "Creature — Human Rebel Ally", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1054::RULES.keywords, deck_limit: authored::card_1054::RULES.deck_limit }, effect: authored::card_1054::RULES.checked_effect(), triggers: authored::card_1054::RULES.triggers, activated: authored::card_1054::RULES.activated, enters: authored::card_1054::RULES.enters, entry: authored::card_1054::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_1054::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Destined Confrontation", oracle_id: Some("9703140f-36ee-4427-a390-c1dbdb9e4ee9"), mana_cost: "{2}{W}{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1060::RULES.keywords, deck_limit: authored::card_1060::RULES.deck_limit }, effect: authored::card_1060::RULES.checked_effect(), triggers: authored::card_1060::RULES.triggers, activated: authored::card_1060::RULES.activated, enters: authored::card_1060::RULES.enters, entry: authored::card_1060::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_1060::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Diligent Zookeeper", oracle_id: Some("6a84a8a4-c8b0-45ce-af6f-605fcffc395b"), mana_cost: "{3}{G}", type_line: "Creature — Human Citizen Ally", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1076::RULES.keywords, deck_limit: authored::card_1076::RULES.deck_limit }, effect: authored::card_1076::RULES.checked_effect(), triggers: authored::card_1076::RULES.triggers, activated: authored::card_1076::RULES.activated, enters: authored::card_1076::RULES.enters, entry: authored::card_1076::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_1076::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dragonfly Swarm", oracle_id: Some("83abf1d0-04e4-49e5-bf63-59f77829ffd1"), mana_cost: "{1}{U}{R}", type_line: "Creature — Dragon Insect", oracle_keywords: &["Flying", "Ward"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1162::RULES.keywords, deck_limit: authored::card_1162::RULES.deck_limit }, effect: authored::card_1162::RULES.checked_effect(), triggers: authored::card_1162::RULES.triggers, activated: authored::card_1162::RULES.activated, enters: authored::card_1162::RULES.enters, entry: authored::card_1162::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_1162::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Earth King's Lieutenant", oracle_id: Some("9da9248d-1201-447f-b6c2-2b64af4f71c4"), mana_cost: "{G}{W}", type_line: "Creature — Human Soldier Ally", oracle_keywords: &["Trample"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1232::RULES.keywords, deck_limit: authored::card_1232::RULES.deck_limit }, effect: authored::card_1232::RULES.checked_effect(), triggers: authored::card_1232::RULES.triggers, activated: authored::card_1232::RULES.activated, enters: authored::card_1232::RULES.enters, entry: authored::card_1232::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_1232::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Earth Kingdom General", oracle_id: Some("e43c31ee-1bac-4f96-8b74-334b3238ab73"), mana_cost: "{3}{G}", type_line: "Creature — Human Soldier Ally", oracle_keywords: &["Earthbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1233::RULES.keywords, deck_limit: authored::card_1233::RULES.deck_limit }, effect: authored::card_1233::RULES.checked_effect(), triggers: authored::card_1233::RULES.triggers, activated: authored::card_1233::RULES.activated, enters: authored::card_1233::RULES.enters, entry: authored::card_1233::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_1233::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Earth Kingdom Jailer", oracle_id: Some("1b799c30-4a43-403d-b822-0555bd513913"), mana_cost: "{2}{W}", type_line: "Creature — Human Soldier Ally", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1234::RULES.keywords, deck_limit: authored::card_1234::RULES.deck_limit }, effect: authored::card_1234::RULES.checked_effect(), triggers: authored::card_1234::RULES.triggers, activated: authored::card_1234::RULES.activated, enters: authored::card_1234::RULES.enters, entry: authored::card_1234::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_1234::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Earth Kingdom Protectors", oracle_id: Some("3bfb3913-808d-444b-97c3-a90af3bc585b"), mana_cost: "{W}", type_line: "Creature — Human Soldier Ally", oracle_keywords: &["Vigilance"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1235::RULES.keywords, deck_limit: authored::card_1235::RULES.deck_limit }, effect: authored::card_1235::RULES.checked_effect(), triggers: authored::card_1235::RULES.triggers, activated: authored::card_1235::RULES.activated, enters: authored::card_1235::RULES.enters, entry: authored::card_1235::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_1235::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Earth Kingdom Soldier", oracle_id: Some("4289f2d4-3db2-4dd1-9c18-af3f78309844"), mana_cost: "{4}{G/W}", type_line: "Creature — Human Soldier", oracle_keywords: &["Vigilance"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1236::RULES.keywords, deck_limit: authored::card_1236::RULES.deck_limit }, effect: authored::card_1236::RULES.checked_effect(), triggers: authored::card_1236::RULES.triggers, activated: authored::card_1236::RULES.activated, enters: authored::card_1236::RULES.enters, entry: authored::card_1236::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_1236::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Earth Rumble", oracle_id: Some("f04a7763-5fba-42e5-a45a-b3dc2daba902"), mana_cost: "{3}{G}", type_line: "Sorcery", oracle_keywords: &["Fight", "Earthbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1237::RULES.keywords, deck_limit: authored::card_1237::RULES.deck_limit }, effect: authored::card_1237::RULES.checked_effect(), triggers: authored::card_1237::RULES.triggers, activated: authored::card_1237::RULES.activated, enters: authored::card_1237::RULES.enters, entry: authored::card_1237::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_1237::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Earth Rumble Wrestlers", oracle_id: Some("1de17747-27e8-40bb-b6f7-6d5402d4705c"), mana_cost: "{3}{R/G}", type_line: "Creature — Human Warrior Performer", oracle_keywords: &["Reach"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1238::RULES.keywords, deck_limit: authored::card_1238::RULES.deck_limit }, effect: authored::card_1238::RULES.checked_effect(), triggers: authored::card_1238::RULES.triggers, activated: authored::card_1238::RULES.activated, enters: authored::card_1238::RULES.enters, entry: authored::card_1238::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_1238::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Earth Village Ruffians", oracle_id: Some("0380e99c-18f9-4472-8223-bb208e5f0963"), mana_cost: "{2}{B/G}", type_line: "Creature — Human Soldier Rogue", oracle_keywords: &["Earthbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1239::RULES.keywords, deck_limit: authored::card_1239::RULES.deck_limit }, effect: authored::card_1239::RULES.checked_effect(), triggers: authored::card_1239::RULES.triggers, activated: authored::card_1239::RULES.activated, enters: authored::card_1239::RULES.enters, entry: authored::card_1239::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_1239::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Earthbender Ascension", oracle_id: Some("f8966fd5-2926-4ba0-b7d6-cfea40cd4e05"), mana_cost: "{2}{G}", type_line: "Enchantment", oracle_keywords: &["Earthbend", "Landfall"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1241::RULES.keywords, deck_limit: authored::card_1241::RULES.deck_limit }, effect: authored::card_1241::RULES.checked_effect(), triggers: authored::card_1241::RULES.triggers, activated: authored::card_1241::RULES.activated, enters: authored::card_1241::RULES.enters, entry: authored::card_1241::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_1241::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Earthbending Lesson", oracle_id: Some("5e113f0f-4469-4276-82e1-0a804f3de444"), mana_cost: "{3}{G}", type_line: "Sorcery — Lesson", oracle_keywords: &["Earthbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1242::RULES.keywords, deck_limit: authored::card_1242::RULES.deck_limit }, effect: authored::card_1242::RULES.checked_effect(), triggers: authored::card_1242::RULES.triggers, activated: authored::card_1242::RULES.activated, enters: authored::card_1242::RULES.enters, entry: authored::card_1242::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_1242::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Earthen Ally", oracle_id: Some("913bca28-faf9-42e6-a8c0-469cd9bc0208"), mana_cost: "{G}", type_line: "Creature — Human Soldier Ally", oracle_keywords: &["Earthbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1243::RULES.keywords, deck_limit: authored::card_1243::RULES.deck_limit }, effect: authored::card_1243::RULES.checked_effect(), triggers: authored::card_1243::RULES.triggers, activated: authored::card_1243::RULES.activated, enters: authored::card_1243::RULES.enters, entry: authored::card_1243::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_1243::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Elemental Teachings", oracle_id: Some("7255705c-b788-4bb1-824a-9262f4a0864e"), mana_cost: "{4}{G}", type_line: "Instant — Lesson", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1283::RULES.keywords, deck_limit: authored::card_1283::RULES.deck_limit }, effect: authored::card_1283::RULES.checked_effect(), triggers: authored::card_1283::RULES.triggers, activated: authored::card_1283::RULES.activated, enters: authored::card_1283::RULES.enters, entry: authored::card_1283::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_1283::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ember Island Production", oracle_id: Some("0b786547-67ed-49fa-9981-35c4c2175f62"), mana_cost: "{3}{U}{U}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1304::RULES.keywords, deck_limit: authored::card_1304::RULES.deck_limit }, effect: authored::card_1304::RULES.checked_effect(), triggers: authored::card_1304::RULES.triggers, activated: authored::card_1304::RULES.activated, enters: authored::card_1304::RULES.enters, entry: authored::card_1304::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_1304::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Energybending", oracle_id: Some("c4c1e49d-5f14-486c-acf2-1952512b12b2"), mana_cost: "{2}", type_line: "Instant — Lesson", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1338::RULES.keywords, deck_limit: authored::card_1338::RULES.deck_limit }, effect: authored::card_1338::RULES.checked_effect(), triggers: authored::card_1338::RULES.triggers, activated: authored::card_1338::RULES.activated, enters: authored::card_1338::RULES.enters, entry: authored::card_1338::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_1338::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Enter the Avatar State", oracle_id: Some("4e552be1-0702-4e18-822f-98611f8a8e70"), mana_cost: "{W}", type_line: "Instant — Lesson", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1344::RULES.keywords, deck_limit: authored::card_1344::RULES.deck_limit }, effect: authored::card_1344::RULES.checked_effect(), triggers: authored::card_1344::RULES.triggers, activated: authored::card_1344::RULES.activated, enters: authored::card_1344::RULES.enters, entry: authored::card_1344::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_1344::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Epic Downfall", oracle_id: Some("ed5d6aba-0b8d-48b3-a84c-618f45fb67b1"), mana_cost: "{1}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1352::RULES.keywords, deck_limit: authored::card_1352::RULES.deck_limit }, effect: authored::card_1352::RULES.checked_effect(), triggers: authored::card_1352::RULES.triggers, activated: authored::card_1352::RULES.activated, enters: authored::card_1352::RULES.enters, entry: authored::card_1352::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_1352::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fancy Footwork", oracle_id: Some("c5648a32-98b0-4625-aae1-ae56e0ef0197"), mana_cost: "{2}{W}", type_line: "Instant — Lesson", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1441::RULES.keywords, deck_limit: authored::card_1441::RULES.deck_limit }, effect: authored::card_1441::RULES.checked_effect(), triggers: authored::card_1441::RULES.triggers, activated: authored::card_1441::RULES.activated, enters: authored::card_1441::RULES.enters, entry: authored::card_1441::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_1441::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fatal Fissure", oracle_id: Some("202e45d6-8c7a-46db-85fb-634aa77b4097"), mana_cost: "{1}{B}", type_line: "Instant", oracle_keywords: &["Earthbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1448::RULES.keywords, deck_limit: authored::card_1448::RULES.deck_limit }, effect: authored::card_1448::RULES.checked_effect(), triggers: authored::card_1448::RULES.triggers, activated: authored::card_1448::RULES.activated, enters: authored::card_1448::RULES.enters, entry: authored::card_1448::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_1448::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fated Firepower", oracle_id: Some("13daa21c-278d-45bd-9a6e-a77d6a558453"), mana_cost: "{X}{R}{R}{R}", type_line: "Enchantment", oracle_keywords: &["Flash"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1450::RULES.keywords, deck_limit: authored::card_1450::RULES.deck_limit }, effect: authored::card_1450::RULES.checked_effect(), triggers: authored::card_1450::RULES.triggers, activated: authored::card_1450::RULES.activated, enters: authored::card_1450::RULES.enters, entry: authored::card_1450::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 3, 0, 0], generic: 0 }, rules: &authored::card_1450::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fire Lord Azula", oracle_id: Some("2631130e-63e2-43a3-914a-648e76722203"), mana_cost: "{1}{U}{B}{R}", type_line: "Legendary Creature — Human Noble", oracle_keywords: &["Firebending"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_1516::RULES.keywords, deck_limit: authored::card_1516::RULES.deck_limit }, effect: authored::card_1516::RULES.checked_effect(), triggers: authored::card_1516::RULES.triggers, activated: authored::card_1516::RULES.activated, enters: authored::card_1516::RULES.enters, entry: authored::card_1516::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 1, 1, 0, 0], generic: 1 }, rules: &authored::card_1516::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fire Lord Zuko", oracle_id: Some("a129423d-c886-4120-96f7-c2517ea7eb83"), mana_cost: "{R}{W}{B}", type_line: "Legendary Creature — Human Noble Ally", oracle_keywords: &["Firebending"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_1517::RULES.keywords, deck_limit: authored::card_1517::RULES.deck_limit }, effect: authored::card_1517::RULES.checked_effect(), triggers: authored::card_1517::RULES.triggers, activated: authored::card_1517::RULES.activated, enters: authored::card_1517::RULES.enters, entry: authored::card_1517::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 1, 1, 0, 0], generic: 0 }, rules: &authored::card_1517::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fire Nation Attacks", oracle_id: Some("399fba23-fc13-440b-ab67-192eede6ecab"), mana_cost: "{4}{R}", type_line: "Instant", oracle_keywords: &["Flashback"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1519::RULES.keywords, deck_limit: authored::card_1519::RULES.deck_limit }, effect: authored::card_1519::RULES.checked_effect(), triggers: authored::card_1519::RULES.triggers, activated: authored::card_1519::RULES.activated, enters: authored::card_1519::RULES.enters, entry: authored::card_1519::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 4 }, rules: &authored::card_1519::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fire Nation Cadets", oracle_id: Some("5ebfa3f5-f80a-4845-bba7-75c4ddb88682"), mana_cost: "{R}", type_line: "Creature — Human Soldier", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1520::RULES.keywords, deck_limit: authored::card_1520::RULES.deck_limit }, effect: authored::card_1520::RULES.checked_effect(), triggers: authored::card_1520::RULES.triggers, activated: authored::card_1520::RULES.activated, enters: authored::card_1520::RULES.enters, entry: authored::card_1520::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_1520::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fire Nation Engineer", oracle_id: Some("9a983666-376b-48a8-9f82-8d041d32ae93"), mana_cost: "{2}{B}", type_line: "Creature — Human Artificer", oracle_keywords: &["Raid"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1521::RULES.keywords, deck_limit: authored::card_1521::RULES.deck_limit }, effect: authored::card_1521::RULES.checked_effect(), triggers: authored::card_1521::RULES.triggers, activated: authored::card_1521::RULES.activated, enters: authored::card_1521::RULES.enters, entry: authored::card_1521::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_1521::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fire Nation Palace", oracle_id: Some("f2000fb8-39c6-4ad6-a020-5245faaa1eba"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1522::RULES.keywords, deck_limit: authored::card_1522::RULES.deck_limit }, effect: authored::card_1522::RULES.checked_effect(), triggers: authored::card_1522::RULES.triggers, activated: authored::card_1522::RULES.activated, enters: authored::card_1522::RULES.enters, entry: authored::card_1522::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_1522::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fire Nation Raider", oracle_id: Some("b37e9bc5-6a2c-4f08-b856-3f8d0d16defb"), mana_cost: "{3}{R}", type_line: "Creature — Human Soldier", oracle_keywords: &["Raid"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1523::RULES.keywords, deck_limit: authored::card_1523::RULES.deck_limit }, effect: authored::card_1523::RULES.checked_effect(), triggers: authored::card_1523::RULES.triggers, activated: authored::card_1523::RULES.activated, enters: authored::card_1523::RULES.enters, entry: authored::card_1523::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_1523::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fire Nation Warship", oracle_id: Some("987aab63-a889-400f-a3bd-feaef978b407"), mana_cost: "{3}", type_line: "Artifact — Vehicle", oracle_keywords: &["Reach", "Crew"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1524::RULES.keywords, deck_limit: authored::card_1524::RULES.deck_limit }, effect: authored::card_1524::RULES.checked_effect(), triggers: authored::card_1524::RULES.triggers, activated: authored::card_1524::RULES.activated, enters: authored::card_1524::RULES.enters, entry: authored::card_1524::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_1524::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fire Navy Trebuchet", oracle_id: Some("1f018a8c-6ceb-4d03-94a7-8713467c9cf5"), mana_cost: "{2}{B}", type_line: "Artifact Creature — Wall", oracle_keywords: &["Reach", "Defender"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1525::RULES.keywords, deck_limit: authored::card_1525::RULES.deck_limit }, effect: authored::card_1525::RULES.checked_effect(), triggers: authored::card_1525::RULES.triggers, activated: authored::card_1525::RULES.activated, enters: authored::card_1525::RULES.enters, entry: authored::card_1525::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_1525::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fire Sages", oracle_id: Some("08d1940a-ddc6-4b6d-b6c9-9d2aa470b906"), mana_cost: "{1}{R}", type_line: "Creature — Human Cleric", oracle_keywords: &["Firebending"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1526::RULES.keywords, deck_limit: authored::card_1526::RULES.deck_limit }, effect: authored::card_1526::RULES.checked_effect(), triggers: authored::card_1526::RULES.triggers, activated: authored::card_1526::RULES.activated, enters: authored::card_1526::RULES.enters, entry: authored::card_1526::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_1526::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Firebender Ascension", oracle_id: Some("96cc63af-69d1-4493-b241-0cb244a9e48a"), mana_cost: "{1}{R}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1528::RULES.keywords, deck_limit: authored::card_1528::RULES.deck_limit }, effect: authored::card_1528::RULES.checked_effect(), triggers: authored::card_1528::RULES.triggers, activated: authored::card_1528::RULES.activated, enters: authored::card_1528::RULES.enters, entry: authored::card_1528::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_1528::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Firebending Lesson", oracle_id: Some("a9282f91-638e-414b-8b3d-9a99e30aec96"), mana_cost: "{R}", type_line: "Instant — Lesson", oracle_keywords: &["Kicker"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1529::RULES.keywords, deck_limit: authored::card_1529::RULES.deck_limit }, effect: authored::card_1529::RULES.checked_effect(), triggers: authored::card_1529::RULES.triggers, activated: authored::card_1529::RULES.activated, enters: authored::card_1529::RULES.enters, entry: authored::card_1529::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_1529::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Firebending Student", oracle_id: Some("1ad3be51-f68b-46d6-b58e-400b50e384f1"), mana_cost: "{1}{R}", type_line: "Creature — Human Monk", oracle_keywords: &["Prowess", "Firebending"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1530::RULES.keywords, deck_limit: authored::card_1530::RULES.deck_limit }, effect: authored::card_1530::RULES.checked_effect(), triggers: authored::card_1530::RULES.triggers, activated: authored::card_1530::RULES.activated, enters: authored::card_1530::RULES.enters, entry: authored::card_1530::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_1530::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "First-Time Flyer", oracle_id: Some("cbbea4e2-4b36-4965-89b6-00d2a564f146"), mana_cost: "{1}{U}", type_line: "Creature — Human Pilot Ally", oracle_keywords: &["Flying"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1536::RULES.keywords, deck_limit: authored::card_1536::RULES.deck_limit }, effect: authored::card_1536::RULES.checked_effect(), triggers: authored::card_1536::RULES.triggers, activated: authored::card_1536::RULES.activated, enters: authored::card_1536::RULES.enters, entry: authored::card_1536::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_1536::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Flexible Waterbender", oracle_id: Some("8cf88fa8-2f47-4125-a59d-9c2b2d4765a7"), mana_cost: "{3}{U}", type_line: "Creature — Human Warrior Ally", oracle_keywords: &["Vigilance", "Waterbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1556::RULES.keywords, deck_limit: authored::card_1556::RULES.deck_limit }, effect: authored::card_1556::RULES.checked_effect(), triggers: authored::card_1556::RULES.triggers, activated: authored::card_1556::RULES.activated, enters: authored::card_1556::RULES.enters, entry: authored::card_1556::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_1556::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Flopsie, Bumi's Buddy", oracle_id: Some("a8966245-501c-47e4-8ce0-849dcb532eb2"), mana_cost: "{4}{G}{G}", type_line: "Legendary Creature — Ape Goat", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_1565::RULES.keywords, deck_limit: authored::card_1565::RULES.deck_limit }, effect: authored::card_1565::RULES.checked_effect(), triggers: authored::card_1565::RULES.triggers, activated: authored::card_1565::RULES.activated, enters: authored::card_1565::RULES.enters, entry: authored::card_1565::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 4 }, rules: &authored::card_1565::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Foggy Bottom Swamp", oracle_id: Some("b56bb8cb-457e-4b85-9bf9-5e891e79f1dd"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1575::RULES.keywords, deck_limit: authored::card_1575::RULES.deck_limit }, effect: authored::card_1575::RULES.checked_effect(), triggers: authored::card_1575::RULES.triggers, activated: authored::card_1575::RULES.activated, enters: authored::card_1575::RULES.enters, entry: authored::card_1575::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_1575::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Foggy Swamp Hunters", oracle_id: Some("1941cf7a-ad53-4bce-beea-104951619a30"), mana_cost: "{3}{B}", type_line: "Creature — Human Ranger Ally", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1576::RULES.keywords, deck_limit: authored::card_1576::RULES.deck_limit }, effect: authored::card_1576::RULES.checked_effect(), triggers: authored::card_1576::RULES.triggers, activated: authored::card_1576::RULES.activated, enters: authored::card_1576::RULES.enters, entry: authored::card_1576::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_1576::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Foggy Swamp Spirit Keeper", oracle_id: Some("faecfb8d-2f63-4b98-a842-b11448f0d538"), mana_cost: "{1}{U}{B}", type_line: "Creature — Human Druid Ally", oracle_keywords: &["Lifelink"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1577::RULES.keywords, deck_limit: authored::card_1577::RULES.deck_limit }, effect: authored::card_1577::RULES.checked_effect(), triggers: authored::card_1577::RULES.triggers, activated: authored::card_1577::RULES.activated, enters: authored::card_1577::RULES.enters, entry: authored::card_1577::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_1577::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Foggy Swamp Vinebender", oracle_id: Some("82fefb82-a436-488d-8ecd-594686117e34"), mana_cost: "{3}{G}", type_line: "Creature — Human Plant Ally", oracle_keywords: &["Waterbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1578::RULES.keywords, deck_limit: authored::card_1578::RULES.deck_limit }, effect: authored::card_1578::RULES.checked_effect(), triggers: authored::card_1578::RULES.triggers, activated: authored::card_1578::RULES.activated, enters: authored::card_1578::RULES.enters, entry: authored::card_1578::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_1578::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Foggy Swamp Visions", oracle_id: Some("16af0a22-833e-47c6-ac27-002702194595"), mana_cost: "{1}{B}{B}", type_line: "Sorcery", oracle_keywords: &["Waterbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1579::RULES.keywords, deck_limit: authored::card_1579::RULES.deck_limit }, effect: authored::card_1579::RULES.checked_effect(), triggers: authored::card_1579::RULES.triggers, activated: authored::card_1579::RULES.activated, enters: authored::card_1579::RULES.enters, entry: authored::card_1579::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 1 }, rules: &authored::card_1579::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Forecasting Fortune Teller", oracle_id: Some("a5a05edd-2a30-414b-b766-f0651d5783f5"), mana_cost: "{1}{U}", type_line: "Creature — Human Advisor Ally", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1591::RULES.keywords, deck_limit: authored::card_1591::RULES.deck_limit }, effect: authored::card_1591::RULES.checked_effect(), triggers: authored::card_1591::RULES.triggers, activated: authored::card_1591::RULES.activated, enters: authored::card_1591::RULES.enters, entry: authored::card_1591::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_1591::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gather the White Lotus", oracle_id: Some("db69c3c9-d809-4361-8055-8c2dd4c6dd67"), mana_cost: "{4}{W}", type_line: "Sorcery", oracle_keywords: &["Scry"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1697::RULES.keywords, deck_limit: authored::card_1697::RULES.deck_limit }, effect: authored::card_1697::RULES.checked_effect(), triggers: authored::card_1697::RULES.triggers, activated: authored::card_1697::RULES.activated, enters: authored::card_1697::RULES.enters, entry: authored::card_1697::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_1697::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Geyser Leaper", oracle_id: Some("dfdcb451-a597-46fe-893c-49e6dbda5f71"), mana_cost: "{4}{U}", type_line: "Creature — Human Warrior Ally", oracle_keywords: &["Flying", "Waterbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1725::RULES.keywords, deck_limit: authored::card_1725::RULES.deck_limit }, effect: authored::card_1725::RULES.checked_effect(), triggers: authored::card_1725::RULES.triggers, activated: authored::card_1725::RULES.activated, enters: authored::card_1725::RULES.enters, entry: authored::card_1725::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_1725::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Giant Koi", oracle_id: Some("c93bb65a-a74a-499b-a538-65272079aab8"), mana_cost: "{4}{U}{U}", type_line: "Creature — Fish", oracle_keywords: &["Islandcycling", "Landcycling", "Typecycling", "Waterbend", "Cycling"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1739::RULES.keywords, deck_limit: authored::card_1739::RULES.deck_limit }, effect: authored::card_1739::RULES.checked_effect(), triggers: authored::card_1739::RULES.triggers, activated: authored::card_1739::RULES.activated, enters: authored::card_1739::RULES.enters, entry: authored::card_1739::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_1739::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Glider Kids", oracle_id: Some("ff5ce28b-25be-4136-a7b2-8f25c08a6455"), mana_cost: "{2}{W}", type_line: "Creature — Human Pilot Ally", oracle_keywords: &["Scry", "Flying"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1777::RULES.keywords, deck_limit: authored::card_1777::RULES.deck_limit }, effect: authored::card_1777::RULES.checked_effect(), triggers: authored::card_1777::RULES.triggers, activated: authored::card_1777::RULES.activated, enters: authored::card_1777::RULES.enters, entry: authored::card_1777::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_1777::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Glider Staff", oracle_id: Some("823006a8-098c-457a-8546-77ae2457c459"), mana_cost: "{2}{W}", type_line: "Artifact — Equipment", oracle_keywords: &["Airbend", "Equip"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1778::RULES.keywords, deck_limit: authored::card_1778::RULES.deck_limit }, effect: authored::card_1778::RULES.checked_effect(), triggers: authored::card_1778::RULES.triggers, activated: authored::card_1778::RULES.activated, enters: authored::card_1778::RULES.enters, entry: authored::card_1778::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_1778::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gran-Gran", oracle_id: Some("0259a9ed-0558-4183-b737-871ed5573c32"), mana_cost: "{U}", type_line: "Legendary Creature — Human Peasant Ally", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_1842::RULES.keywords, deck_limit: authored::card_1842::RULES.deck_limit }, effect: authored::card_1842::RULES.checked_effect(), triggers: authored::card_1842::RULES.triggers, activated: authored::card_1842::RULES.activated, enters: authored::card_1842::RULES.enters, entry: authored::card_1842::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_1842::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Great Divide Guide", oracle_id: Some("79e69a91-d580-47fb-be76-1e32c50d2fa0"), mana_cost: "{1}{G}", type_line: "Creature — Human Scout Ally", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1861::RULES.keywords, deck_limit: authored::card_1861::RULES.deck_limit }, effect: authored::card_1861::RULES.checked_effect(), triggers: authored::card_1861::RULES.triggers, activated: authored::card_1861::RULES.activated, enters: authored::card_1861::RULES.enters, entry: authored::card_1861::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_1861::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Guru Pathik", oracle_id: Some("4dcd7b78-ce5a-43eb-a16d-3b9ea411795d"), mana_cost: "{2}{G/U}{G/U}", type_line: "Legendary Creature — Human Monk Ally", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_1912::RULES.keywords, deck_limit: authored::card_1912::RULES.deck_limit }, effect: authored::card_1912::RULES.checked_effect(), triggers: authored::card_1912::RULES.triggers, activated: authored::card_1912::RULES.activated, enters: authored::card_1912::RULES.enters, entry: authored::card_1912::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 2 }, rules: &authored::card_1912::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hakoda, Selfless Commander", oracle_id: Some("de3a469a-e38b-456b-994d-abec1b010e42"), mana_cost: "{3}{W}", type_line: "Legendary Creature — Human Warrior Ally", oracle_keywords: &["Vigilance"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_1926::RULES.keywords, deck_limit: authored::card_1926::RULES.deck_limit }, effect: authored::card_1926::RULES.checked_effect(), triggers: authored::card_1926::RULES.triggers, activated: authored::card_1926::RULES.activated, enters: authored::card_1926::RULES.enters, entry: authored::card_1926::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_1926::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hama, the Bloodbender", oracle_id: Some("ef80e174-78e8-412d-a6fe-89c7af746669"), mana_cost: "{2}{U/B}{U/B}{U/B}", type_line: "Legendary Creature — Human Warlock", oracle_keywords: &["Mill", "Waterbend"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_1933::RULES.keywords, deck_limit: authored::card_1933::RULES.deck_limit }, effect: authored::card_1933::RULES.checked_effect(), triggers: authored::card_1933::RULES.triggers, activated: authored::card_1933::RULES.activated, enters: authored::card_1933::RULES.enters, entry: authored::card_1933::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 3, 0, 0, 0], generic: 2 }, rules: &authored::card_1933::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Haru, Hidden Talent", oracle_id: Some("7488ce54-37c6-475c-b327-59f52f2b1424"), mana_cost: "{1}{G}", type_line: "Legendary Creature — Human Peasant Ally", oracle_keywords: &["Earthbend"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_1957::RULES.keywords, deck_limit: authored::card_1957::RULES.deck_limit }, effect: authored::card_1957::RULES.checked_effect(), triggers: authored::card_1957::RULES.triggers, activated: authored::card_1957::RULES.activated, enters: authored::card_1957::RULES.enters, entry: authored::card_1957::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_1957::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Heartless Act", oracle_id: Some("3641d572-8335-4804-88ad-edf4dc67a8e4"), mana_cost: "{1}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1982::RULES.keywords, deck_limit: authored::card_1982::RULES.deck_limit }, effect: authored::card_1982::RULES.checked_effect(), triggers: authored::card_1982::RULES.triggers, activated: authored::card_1982::RULES.activated, enters: authored::card_1982::RULES.enters, entry: authored::card_1982::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_1982::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hei Bai, Spirit of Balance", oracle_id: Some("8f709660-bb26-409f-9650-e5228ac8db7e"), mana_cost: "{2}{W/B}{W/B}", type_line: "Legendary Creature — Bear Spirit", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_1991::RULES.keywords, deck_limit: authored::card_1991::RULES.deck_limit }, effect: authored::card_1991::RULES.checked_effect(), triggers: authored::card_1991::RULES.triggers, activated: authored::card_1991::RULES.activated, enters: authored::card_1991::RULES.enters, entry: authored::card_1991::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 2 }, rules: &authored::card_1991::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hermitic Herbalist", oracle_id: Some("9928773d-3f35-4b0e-965d-4233e04398fb"), mana_cost: "{G}{U}", type_line: "Creature — Human Druid Ally", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2012::RULES.keywords, deck_limit: authored::card_2012::RULES.deck_limit }, effect: authored::card_2012::RULES.checked_effect(), triggers: authored::card_2012::RULES.triggers, activated: authored::card_2012::RULES.activated, enters: authored::card_2012::RULES.enters, entry: authored::card_2012::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_2012::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hog-Monkey", oracle_id: Some("e11591ee-7074-488e-8d2f-f8c89e385a55"), mana_cost: "{2}{B}", type_line: "Creature — Boar Monkey", oracle_keywords: &["Exhaust"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2055::RULES.keywords, deck_limit: authored::card_2055::RULES.deck_limit }, effect: authored::card_2055::RULES.checked_effect(), triggers: authored::card_2055::RULES.triggers, activated: authored::card_2055::RULES.activated, enters: authored::card_2055::RULES.enters, entry: authored::card_2055::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_2055::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Honest Work", oracle_id: Some("12956c07-e679-471b-8dcb-2a2d15b0be55"), mana_cost: "{U}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2064::RULES.keywords, deck_limit: authored::card_2064::RULES.deck_limit }, effect: authored::card_2064::RULES.checked_effect(), triggers: authored::card_2064::RULES.triggers, activated: authored::card_2064::RULES.activated, enters: authored::card_2064::RULES.enters, entry: authored::card_2064::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_2064::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "How to Start a Riot", oracle_id: Some("268d0056-0d3e-438a-ab17-625a6f5ec68a"), mana_cost: "{2}{R}", type_line: "Instant — Lesson", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2085::RULES.keywords, deck_limit: authored::card_2085::RULES.deck_limit }, effect: authored::card_2085::RULES.checked_effect(), triggers: authored::card_2085::RULES.triggers, activated: authored::card_2085::RULES.activated, enters: authored::card_2085::RULES.enters, entry: authored::card_2085::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_2085::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Iguana Parrot", oracle_id: Some("edd3a3ea-6bde-408c-8b16-85ed3cc312b2"), mana_cost: "{2}{U}", type_line: "Creature — Lizard Bird Pirate", oracle_keywords: &["Flying", "Prowess", "Vigilance"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2132::RULES.keywords, deck_limit: authored::card_2132::RULES.deck_limit }, effect: authored::card_2132::RULES.checked_effect(), triggers: authored::card_2132::RULES.triggers, activated: authored::card_2132::RULES.activated, enters: authored::card_2132::RULES.enters, entry: authored::card_2132::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_2132::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion Reinforcements", oracle_id: Some("185316ff-6fb7-4b5c-8a60-3238674562a6"), mana_cost: "{1}{W}", type_line: "Creature — Human Warrior Ally", oracle_keywords: &["Flash"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2210::RULES.keywords, deck_limit: authored::card_2210::RULES.deck_limit }, effect: authored::card_2210::RULES.checked_effect(), triggers: authored::card_2210::RULES.triggers, activated: authored::card_2210::RULES.activated, enters: authored::card_2210::RULES.enters, entry: authored::card_2210::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_2210::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion Submersible", oracle_id: Some("97369152-3b85-4cf1-aeb9-b3a8f1c37611"), mana_cost: "{2}{U}", type_line: "Artifact — Vehicle", oracle_keywords: &["Exhaust", "Waterbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2211::RULES.keywords, deck_limit: authored::card_2211::RULES.deck_limit }, effect: authored::card_2211::RULES.checked_effect(), triggers: authored::card_2211::RULES.triggers, activated: authored::card_2211::RULES.activated, enters: authored::card_2211::RULES.enters, entry: authored::card_2211::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_2211::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasion Tactics", oracle_id: Some("eef63cb4-96de-4c9d-84aa-62a3b52a3c7f"), mana_cost: "{4}{G}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2212::RULES.keywords, deck_limit: authored::card_2212::RULES.deck_limit }, effect: authored::card_2212::RULES.checked_effect(), triggers: authored::card_2212::RULES.triggers, activated: authored::card_2212::RULES.activated, enters: authored::card_2212::RULES.enters, entry: authored::card_2212::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_2212::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Iroh's Demonstration", oracle_id: Some("8dd2e73a-d1b4-4d26-857f-9eb8e384c8ff"), mana_cost: "{1}{R}", type_line: "Sorcery — Lesson", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2221::RULES.keywords, deck_limit: authored::card_2221::RULES.deck_limit }, effect: authored::card_2221::RULES.checked_effect(), triggers: authored::card_2221::RULES.triggers, activated: authored::card_2221::RULES.activated, enters: authored::card_2221::RULES.enters, entry: authored::card_2221::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_2221::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Iroh, Grand Lotus", oracle_id: Some("ee8e6ef3-eb96-48bd-8619-8a9112b3d4f0"), mana_cost: "{3}{G}{U}{R}", type_line: "Legendary Creature — Human Noble Ally", oracle_keywords: &["Firebending"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2222::RULES.keywords, deck_limit: authored::card_2222::RULES.deck_limit }, effect: authored::card_2222::RULES.checked_effect(), triggers: authored::card_2222::RULES.triggers, activated: authored::card_2222::RULES.activated, enters: authored::card_2222::RULES.enters, entry: authored::card_2222::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 1, 1, 0], generic: 3 }, rules: &authored::card_2222::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Iroh, Tea Master", oracle_id: Some("87adda41-113b-4126-8978-25a258b31bdd"), mana_cost: "{1}{R}{W}", type_line: "Legendary Creature — Human Citizen Ally", oracle_keywords: &["Food"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2223::RULES.keywords, deck_limit: authored::card_2223::RULES.deck_limit }, effect: authored::card_2223::RULES.checked_effect(), triggers: authored::card_2223::RULES.triggers, activated: authored::card_2223::RULES.activated, enters: authored::card_2223::RULES.enters, entry: authored::card_2223::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_2223::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "It'll Quench Ya!", oracle_id: Some("cb184995-700f-4900-994a-4ce7fd12f942"), mana_cost: "{1}{U}", type_line: "Instant — Lesson", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2240::RULES.keywords, deck_limit: authored::card_2240::RULES.deck_limit }, effect: authored::card_2240::RULES.checked_effect(), triggers: authored::card_2240::RULES.triggers, activated: authored::card_2240::RULES.activated, enters: authored::card_2240::RULES.enters, entry: authored::card_2240::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_2240::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Jasmine Dragon Tea Shop", oracle_id: Some("d9a24444-289f-473f-9985-8df275257555"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2259::RULES.keywords, deck_limit: authored::card_2259::RULES.deck_limit }, effect: authored::card_2259::RULES.checked_effect(), triggers: authored::card_2259::RULES.triggers, activated: authored::card_2259::RULES.activated, enters: authored::card_2259::RULES.enters, entry: authored::card_2259::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_2259::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Jeong Jeong's Deserters", oracle_id: Some("6a06d281-3ca2-498f-91d0-e13e7b0869f9"), mana_cost: "{1}{W}", type_line: "Creature — Human Rebel Ally", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2267::RULES.keywords, deck_limit: authored::card_2267::RULES.deck_limit }, effect: authored::card_2267::RULES.checked_effect(), triggers: authored::card_2267::RULES.triggers, activated: authored::card_2267::RULES.activated, enters: authored::card_2267::RULES.enters, entry: authored::card_2267::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_2267::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Jeong Jeong, the Deserter", oracle_id: Some("2158c73d-421b-4c94-af06-dd89cb8d3126"), mana_cost: "{2}{R}", type_line: "Legendary Creature — Human Rebel Ally", oracle_keywords: &["Exhaust", "Firebending"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2268::RULES.keywords, deck_limit: authored::card_2268::RULES.deck_limit }, effect: authored::card_2268::RULES.checked_effect(), triggers: authored::card_2268::RULES.triggers, activated: authored::card_2268::RULES.activated, enters: authored::card_2268::RULES.enters, entry: authored::card_2268::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_2268::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Jet's Brainwashing", oracle_id: Some("5cca85e0-43e8-4b97-a43b-1b8f23f541d1"), mana_cost: "{R}", type_line: "Sorcery", oracle_keywords: &["Kicker"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2275::RULES.keywords, deck_limit: authored::card_2275::RULES.deck_limit }, effect: authored::card_2275::RULES.checked_effect(), triggers: authored::card_2275::RULES.triggers, activated: authored::card_2275::RULES.activated, enters: authored::card_2275::RULES.enters, entry: authored::card_2275::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_2275::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Jet, Freedom Fighter", oracle_id: Some("77cd2246-6906-4dce-8580-4c9d2e68c477"), mana_cost: "{2}{R/W}{R/W}{R/W}", type_line: "Legendary Creature — Human Rebel Ally", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2276::RULES.keywords, deck_limit: authored::card_2276::RULES.deck_limit }, effect: authored::card_2276::RULES.checked_effect(), triggers: authored::card_2276::RULES.triggers, activated: authored::card_2276::RULES.activated, enters: authored::card_2276::RULES.enters, entry: authored::card_2276::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 3, 0, 0], generic: 2 }, rules: &authored::card_2276::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Joo Dee, One of Many", oracle_id: Some("4601ed7b-716e-4c89-b733-1eeabe8bf5a2"), mana_cost: "{1}{B}", type_line: "Creature — Human Advisor", oracle_keywords: &["Surveil"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2288::RULES.keywords, deck_limit: authored::card_2288::RULES.deck_limit }, effect: authored::card_2288::RULES.checked_effect(), triggers: authored::card_2288::RULES.triggers, activated: authored::card_2288::RULES.activated, enters: authored::card_2288::RULES.enters, entry: authored::card_2288::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_2288::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "June, Bounty Hunter", oracle_id: Some("1779869a-5e54-4ab5-86b8-d4d20e2e1ba4"), mana_cost: "{1}{B}", type_line: "Legendary Creature — Human Mercenary", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2298::RULES.keywords, deck_limit: authored::card_2298::RULES.deck_limit }, effect: authored::card_2298::RULES.checked_effect(), triggers: authored::card_2298::RULES.triggers, activated: authored::card_2298::RULES.activated, enters: authored::card_2298::RULES.enters, entry: authored::card_2298::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_2298::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Katara, Bending Prodigy", oracle_id: Some("55adde23-c818-40fe-9bba-123de93568a5"), mana_cost: "{2}{U}", type_line: "Legendary Creature — Human Warrior Ally", oracle_keywords: &["Waterbend"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2323::RULES.keywords, deck_limit: authored::card_2323::RULES.deck_limit }, effect: authored::card_2323::RULES.checked_effect(), triggers: authored::card_2323::RULES.triggers, activated: authored::card_2323::RULES.activated, enters: authored::card_2323::RULES.enters, entry: authored::card_2323::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_2323::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Katara, Water Tribe's Hope", oracle_id: Some("234fb291-0b62-4092-9071-81311c71bd53"), mana_cost: "{2}{W}{U}{U}", type_line: "Legendary Creature — Human Warrior Ally", oracle_keywords: &["Vigilance", "Waterbend"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2324::RULES.keywords, deck_limit: authored::card_2324::RULES.deck_limit }, effect: authored::card_2324::RULES.checked_effect(), triggers: authored::card_2324::RULES.triggers, activated: authored::card_2324::RULES.activated, enters: authored::card_2324::RULES.enters, entry: authored::card_2324::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 2, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_2324::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Katara, the Fearless", oracle_id: Some("0972d46e-423b-454e-87c7-a2d40fb6fb6d"), mana_cost: "{G}{W}{U}", type_line: "Legendary Creature — Human Warrior Ally", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2325::RULES.keywords, deck_limit: authored::card_2325::RULES.deck_limit }, effect: authored::card_2325::RULES.checked_effect(), triggers: authored::card_2325::RULES.triggers, activated: authored::card_2325::RULES.activated, enters: authored::card_2325::RULES.enters, entry: authored::card_2325::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_2325::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Knowledge Seeker", oracle_id: Some("bdc2d980-ca14-4040-a9a1-786d724dc65c"), mana_cost: "{1}{U}", type_line: "Creature — Fox Spirit", oracle_keywords: &["Vigilance"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2390::RULES.keywords, deck_limit: authored::card_2390::RULES.deck_limit }, effect: authored::card_2390::RULES.checked_effect(), triggers: authored::card_2390::RULES.triggers, activated: authored::card_2390::RULES.activated, enters: authored::card_2390::RULES.enters, entry: authored::card_2390::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_2390::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Koh, the Face Stealer", oracle_id: Some("2bbb33e3-7d03-457c-92bb-b0c943615fa1"), mana_cost: "{4}{B}{B}", type_line: "Legendary Creature — Shapeshifter Spirit", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2391::RULES.keywords, deck_limit: authored::card_2391::RULES.deck_limit }, effect: authored::card_2391::RULES.checked_effect(), triggers: authored::card_2391::RULES.triggers, activated: authored::card_2391::RULES.activated, enters: authored::card_2391::RULES.enters, entry: authored::card_2391::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 4 }, rules: &authored::card_2391::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kyoshi Battle Fan", oracle_id: Some("849e54f9-7662-4186-859c-e4f52afbccac"), mana_cost: "{2}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2429::RULES.keywords, deck_limit: authored::card_2429::RULES.deck_limit }, effect: authored::card_2429::RULES.checked_effect(), triggers: authored::card_2429::RULES.triggers, activated: authored::card_2429::RULES.activated, enters: authored::card_2429::RULES.enters, entry: authored::card_2429::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_2429::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kyoshi Island Plaza", oracle_id: Some("c0cdc333-6c5a-401c-9810-220d2027f2fe"), mana_cost: "{3}{G}", type_line: "Legendary Enchantment — Shrine", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2430::RULES.keywords, deck_limit: authored::card_2430::RULES.deck_limit }, effect: authored::card_2430::RULES.checked_effect(), triggers: authored::card_2430::RULES.triggers, activated: authored::card_2430::RULES.activated, enters: authored::card_2430::RULES.enters, entry: authored::card_2430::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_2430::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kyoshi Village", oracle_id: Some("da81b78b-89fd-4fc1-9395-b5b01b96be70"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2431::RULES.keywords, deck_limit: authored::card_2431::RULES.deck_limit }, effect: authored::card_2431::RULES.checked_effect(), triggers: authored::card_2431::RULES.triggers, activated: authored::card_2431::RULES.activated, enters: authored::card_2431::RULES.enters, entry: authored::card_2431::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_2431::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kyoshi Warriors", oracle_id: Some("b29abb09-75ea-431c-ab60-f2940d002e83"), mana_cost: "{3}{W}", type_line: "Creature — Human Warrior Ally", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2432::RULES.keywords, deck_limit: authored::card_2432::RULES.deck_limit }, effect: authored::card_2432::RULES.checked_effect(), triggers: authored::card_2432::RULES.triggers, activated: authored::card_2432::RULES.activated, enters: authored::card_2432::RULES.enters, entry: authored::card_2432::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_2432::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Leaves from the Vine", oracle_id: Some("7c4abd72-29b0-4c82-9e67-b481cf7e8775"), mana_cost: "{1}{G}", type_line: "Enchantment — Saga", oracle_keywords: &["Food", "Mill"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2466::RULES.keywords, deck_limit: authored::card_2466::RULES.deck_limit }, effect: authored::card_2466::RULES.checked_effect(), triggers: authored::card_2466::RULES.triggers, activated: authored::card_2466::RULES.activated, enters: authored::card_2466::RULES.enters, entry: authored::card_2466::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_2466::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lo and Li, Twin Tutors", oracle_id: Some("ad643992-eb9f-4a4a-9b74-a5aee2337f30"), mana_cost: "{4}{B}", type_line: "Legendary Creature — Human Advisor", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2530::RULES.keywords, deck_limit: authored::card_2530::RULES.deck_limit }, effect: authored::card_2530::RULES.checked_effect(), triggers: authored::card_2530::RULES.triggers, activated: authored::card_2530::RULES.activated, enters: authored::card_2530::RULES.enters, entry: authored::card_2530::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_2530::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Long Feng, Grand Secretariat", oracle_id: Some("9bf9fe83-b0df-4ef8-ac54-c0d223d4e410"), mana_cost: "{1}{B/G}{B/G}", type_line: "Legendary Creature — Human Advisor", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2541::RULES.keywords, deck_limit: authored::card_2541::RULES.deck_limit }, effect: authored::card_2541::RULES.checked_effect(), triggers: authored::card_2541::RULES.triggers, activated: authored::card_2541::RULES.activated, enters: authored::card_2541::RULES.enters, entry: authored::card_2541::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 1 }, rules: &authored::card_2541::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lost Days", oracle_id: Some("3bc47eae-cf6f-4b5e-96e1-94a4f307f474"), mana_cost: "{4}{U}", type_line: "Instant — Lesson", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2562::RULES.keywords, deck_limit: authored::card_2562::RULES.deck_limit }, effect: authored::card_2562::RULES.checked_effect(), triggers: authored::card_2562::RULES.triggers, activated: authored::card_2562::RULES.activated, enters: authored::card_2562::RULES.enters, entry: authored::card_2562::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_2562::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mai, Jaded Edge", oracle_id: Some("b5029f21-e0d6-4f22-9afd-79452de26490"), mana_cost: "{1}{R}", type_line: "Legendary Creature — Human Noble", oracle_keywords: &["Prowess", "Exhaust"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2630::RULES.keywords, deck_limit: authored::card_2630::RULES.deck_limit }, effect: authored::card_2630::RULES.checked_effect(), triggers: authored::card_2630::RULES.triggers, activated: authored::card_2630::RULES.activated, enters: authored::card_2630::RULES.enters, entry: authored::card_2630::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_2630::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mai, Scornful Striker", oracle_id: Some("953a2bd3-5bca-41fc-8785-66b2d7fa381a"), mana_cost: "{1}{B}", type_line: "Legendary Creature — Human Noble Ally", oracle_keywords: &["First strike"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2631::RULES.keywords, deck_limit: authored::card_2631::RULES.deck_limit }, effect: authored::card_2631::RULES.checked_effect(), triggers: authored::card_2631::RULES.triggers, activated: authored::card_2631::RULES.activated, enters: authored::card_2631::RULES.enters, entry: authored::card_2631::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_2631::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Master Pakku", oracle_id: Some("b1727c07-c829-4d64-a1c5-8b53c743888a"), mana_cost: "{1}{U}", type_line: "Legendary Creature — Human Advisor Ally", oracle_keywords: &["Prowess", "Mill"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2679::RULES.keywords, deck_limit: authored::card_2679::RULES.deck_limit }, effect: authored::card_2679::RULES.checked_effect(), triggers: authored::card_2679::RULES.triggers, activated: authored::card_2679::RULES.activated, enters: authored::card_2679::RULES.enters, entry: authored::card_2679::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_2679::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Master Piandao", oracle_id: Some("e294d9d2-df91-4410-85d3-8ffb13fb2285"), mana_cost: "{4}{W}", type_line: "Legendary Creature — Human Warrior Ally", oracle_keywords: &["First strike"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2680::RULES.keywords, deck_limit: authored::card_2680::RULES.deck_limit }, effect: authored::card_2680::RULES.checked_effect(), triggers: authored::card_2680::RULES.triggers, activated: authored::card_2680::RULES.activated, enters: authored::card_2680::RULES.enters, entry: authored::card_2680::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_2680::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Meditation Pools", oracle_id: Some("66208129-20fb-4cb4-8f00-8d4574c9c653"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2704::RULES.keywords, deck_limit: authored::card_2704::RULES.deck_limit }, effect: authored::card_2704::RULES.checked_effect(), triggers: authored::card_2704::RULES.triggers, activated: authored::card_2704::RULES.activated, enters: authored::card_2704::RULES.enters, entry: authored::card_2704::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_2704::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Merchant of Many Hats", oracle_id: Some("23820b45-2f3a-4b6e-99ea-d84caccb7e37"), mana_cost: "{1}{B}", type_line: "Creature — Human Peasant Ally", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2722::RULES.keywords, deck_limit: authored::card_2722::RULES.deck_limit }, effect: authored::card_2722::RULES.checked_effect(), triggers: authored::card_2722::RULES.triggers, activated: authored::card_2722::RULES.activated, enters: authored::card_2722::RULES.enters, entry: authored::card_2722::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_2722::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Messenger Hawk", oracle_id: Some("4029e884-8154-42b3-ae29-3cb98374a294"), mana_cost: "{2}{U/B}", type_line: "Creature — Bird Scout", oracle_keywords: &["Flying"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2728::RULES.keywords, deck_limit: authored::card_2728::RULES.deck_limit }, effect: authored::card_2728::RULES.checked_effect(), triggers: authored::card_2728::RULES.triggers, activated: authored::card_2728::RULES.activated, enters: authored::card_2728::RULES.enters, entry: authored::card_2728::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_2728::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Meteor Sword", oracle_id: Some("181965fb-e685-4b1f-9bd6-3a33bed933b2"), mana_cost: "{7}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2732::RULES.keywords, deck_limit: authored::card_2732::RULES.deck_limit }, effect: authored::card_2732::RULES.checked_effect(), triggers: authored::card_2732::RULES.triggers, activated: authored::card_2732::RULES.activated, enters: authored::card_2732::RULES.enters, entry: authored::card_2732::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 7 }, rules: &authored::card_2732::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Misty Palms Oasis", oracle_id: Some("dfd2c57a-4557-4df1-8f6f-da2cbd317f12"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2800::RULES.keywords, deck_limit: authored::card_2800::RULES.deck_limit }, effect: authored::card_2800::RULES.checked_effect(), triggers: authored::card_2800::RULES.triggers, activated: authored::card_2800::RULES.activated, enters: authored::card_2800::RULES.enters, entry: authored::card_2800::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_2800::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Momo, Friendly Flier", oracle_id: Some("a3c56e71-0de6-447a-a9b4-0971f56c2362"), mana_cost: "{W}", type_line: "Legendary Creature — Lemur Bat Ally", oracle_keywords: &["Flying"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2826::RULES.keywords, deck_limit: authored::card_2826::RULES.deck_limit }, effect: authored::card_2826::RULES.checked_effect(), triggers: authored::card_2826::RULES.triggers, activated: authored::card_2826::RULES.activated, enters: authored::card_2826::RULES.enters, entry: authored::card_2826::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_2826::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Momo, Playful Pet", oracle_id: Some("85ee8ab6-8db5-45d7-85ae-64838771146a"), mana_cost: "{W}", type_line: "Legendary Creature — Lemur Bat Ally", oracle_keywords: &["Scry", "Flying", "Vigilance", "Food"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2827::RULES.keywords, deck_limit: authored::card_2827::RULES.deck_limit }, effect: authored::card_2827::RULES.checked_effect(), triggers: authored::card_2827::RULES.triggers, activated: authored::card_2827::RULES.activated, enters: authored::card_2827::RULES.enters, entry: authored::card_2827::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_2827::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mongoose Lizard", oracle_id: Some("a9bae56c-9666-42e8-94ec-03b0a964b142"), mana_cost: "{4}{R}{R}", type_line: "Creature — Mongoose Lizard", oracle_keywords: &["Mountaincycling", "Landcycling", "Menace", "Typecycling", "Cycling"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2831::RULES.keywords, deck_limit: authored::card_2831::RULES.deck_limit }, effect: authored::card_2831::RULES.checked_effect(), triggers: authored::card_2831::RULES.triggers, activated: authored::card_2831::RULES.activated, enters: authored::card_2831::RULES.enters, entry: authored::card_2831::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 4 }, rules: &authored::card_2831::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "North Pole Gates", oracle_id: Some("3fcd1432-66d0-40e1-85ef-b57a6fa94b7c"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2963::RULES.keywords, deck_limit: authored::card_2963::RULES.deck_limit }, effect: authored::card_2963::RULES.checked_effect(), triggers: authored::card_2963::RULES.triggers, activated: authored::card_2963::RULES.activated, enters: authored::card_2963::RULES.enters, entry: authored::card_2963::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_2963::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "North Pole Patrol", oracle_id: Some("a1230e78-0bfa-489e-a1b9-3c227bceb6fb"), mana_cost: "{2}{U}", type_line: "Creature — Human Soldier Ally", oracle_keywords: &["Waterbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2964::RULES.keywords, deck_limit: authored::card_2964::RULES.deck_limit }, effect: authored::card_2964::RULES.checked_effect(), triggers: authored::card_2964::RULES.triggers, activated: authored::card_2964::RULES.activated, enters: authored::card_2964::RULES.enters, entry: authored::card_2964::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_2964::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Northern Air Temple", oracle_id: Some("28a2ad5b-d637-4634-8d4b-889e1fc88319"), mana_cost: "{B}", type_line: "Legendary Enchantment — Shrine", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2967::RULES.keywords, deck_limit: authored::card_2967::RULES.deck_limit }, effect: authored::card_2967::RULES.checked_effect(), triggers: authored::card_2967::RULES.triggers, activated: authored::card_2967::RULES.activated, enters: authored::card_2967::RULES.enters, entry: authored::card_2967::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_2967::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Obsessive Pursuit", oracle_id: Some("7e7abb44-47b0-4d80-b8a1-36f0c1032aa3"), mana_cost: "{1}{B}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2987::RULES.keywords, deck_limit: authored::card_2987::RULES.deck_limit }, effect: authored::card_2987::RULES.checked_effect(), triggers: authored::card_2987::RULES.triggers, activated: authored::card_2987::RULES.activated, enters: authored::card_2987::RULES.enters, entry: authored::card_2987::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_2987::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Octopus Form", oracle_id: Some("6fec368d-374d-4318-861b-ff478ba51a3c"), mana_cost: "{U}", type_line: "Instant — Lesson", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2990::RULES.keywords, deck_limit: authored::card_2990::RULES.deck_limit }, effect: authored::card_2990::RULES.checked_effect(), triggers: authored::card_2990::RULES.triggers, activated: authored::card_2990::RULES.activated, enters: authored::card_2990::RULES.enters, entry: authored::card_2990::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_2990::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Omashu City", oracle_id: Some("6f9a4bb2-5959-4a5c-83af-c2729e6673df"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3012::RULES.keywords, deck_limit: authored::card_3012::RULES.deck_limit }, effect: authored::card_3012::RULES.checked_effect(), triggers: authored::card_3012::RULES.triggers, activated: authored::card_3012::RULES.activated, enters: authored::card_3012::RULES.enters, entry: authored::card_3012::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_3012::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Origin of Metalbending", oracle_id: Some("177113f8-1188-4e5e-8ad7-34a7bb8ca7f1"), mana_cost: "{1}{G}", type_line: "Instant — Lesson", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3038::RULES.keywords, deck_limit: authored::card_3038::RULES.deck_limit }, effect: authored::card_3038::RULES.checked_effect(), triggers: authored::card_3038::RULES.triggers, activated: authored::card_3038::RULES.activated, enters: authored::card_3038::RULES.enters, entry: authored::card_3038::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_3038::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ostrich-Horse", oracle_id: Some("2b6cb199-1564-4214-b24f-624dc962c907"), mana_cost: "{2}{G}", type_line: "Creature — Bird Horse", oracle_keywords: &["Mill"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3051::RULES.keywords, deck_limit: authored::card_3051::RULES.deck_limit }, effect: authored::card_3051::RULES.checked_effect(), triggers: authored::card_3051::RULES.triggers, activated: authored::card_3051::RULES.activated, enters: authored::card_3051::RULES.enters, entry: authored::card_3051::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_3051::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Otter-Penguin", oracle_id: Some("e2171c48-a816-41b2-aa55-e0ba2503fd6a"), mana_cost: "{1}{U}", type_line: "Creature — Otter Bird", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3053::RULES.keywords, deck_limit: authored::card_3053::RULES.deck_limit }, effect: authored::card_3053::RULES.checked_effect(), triggers: authored::card_3053::RULES.triggers, activated: authored::card_3053::RULES.activated, enters: authored::card_3053::RULES.enters, entry: authored::card_3053::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_3053::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ozai's Cruelty", oracle_id: Some("aba5c046-2f8c-4749-b347-9a7d8cb1c865"), mana_cost: "{2}{B}", type_line: "Sorcery — Lesson", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3083::RULES.keywords, deck_limit: authored::card_3083::RULES.deck_limit }, effect: authored::card_3083::RULES.checked_effect(), triggers: authored::card_3083::RULES.triggers, activated: authored::card_3083::RULES.activated, enters: authored::card_3083::RULES.enters, entry: authored::card_3083::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_3083::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ozai, the Phoenix King", oracle_id: Some("7472af8e-2e93-43b2-bc32-a3741f6d7502"), mana_cost: "{2}{B}{B}{R}{R}", type_line: "Legendary Creature — Human Noble", oracle_keywords: &["Haste", "Trample", "Firebending"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_3084::RULES.keywords, deck_limit: authored::card_3084::RULES.deck_limit }, effect: authored::card_3084::RULES.checked_effect(), triggers: authored::card_3084::RULES.triggers, activated: authored::card_3084::RULES.activated, enters: authored::card_3084::RULES.enters, entry: authored::card_3084::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 2, 0, 0], generic: 2 }, rules: &authored::card_3084::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Path to Redemption", oracle_id: Some("ac94860b-70b8-4624-9758-4bb024a56f60"), mana_cost: "{1}{W}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3110::RULES.keywords, deck_limit: authored::card_3110::RULES.deck_limit }, effect: authored::card_3110::RULES.checked_effect(), triggers: authored::card_3110::RULES.triggers, activated: authored::card_3110::RULES.activated, enters: authored::card_3110::RULES.enters, entry: authored::card_3110::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_3110::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Phoenix Fleet Airship", oracle_id: Some("6ffe71c0-acb5-4ba9-8c2f-719330e1ea69"), mana_cost: "{2}{B}{B}", type_line: "Artifact — Vehicle", oracle_keywords: &["Flying", "Crew"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3149::RULES.keywords, deck_limit: authored::card_3149::RULES.deck_limit }, effect: authored::card_3149::RULES.checked_effect(), triggers: authored::card_3149::RULES.triggers, activated: authored::card_3149::RULES.activated, enters: authored::card_3149::RULES.enters, entry: authored::card_3149::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 2 }, rules: &authored::card_3149::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pillar Launch", oracle_id: Some("a39c758d-82be-4d8c-bb3e-8ee8a6c6788b"), mana_cost: "{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3164::RULES.keywords, deck_limit: authored::card_3164::RULES.deck_limit }, effect: authored::card_3164::RULES.checked_effect(), triggers: authored::card_3164::RULES.triggers, activated: authored::card_3164::RULES.activated, enters: authored::card_3164::RULES.enters, entry: authored::card_3164::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_3164::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pirate Peddlers", oracle_id: Some("4771a871-576e-4a14-92f0-b5b41c63d615"), mana_cost: "{2}{B}", type_line: "Creature — Human Pirate", oracle_keywords: &["Deathtouch"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3171::RULES.keywords, deck_limit: authored::card_3171::RULES.deck_limit }, effect: authored::card_3171::RULES.checked_effect(), triggers: authored::card_3171::RULES.triggers, activated: authored::card_3171::RULES.activated, enters: authored::card_3171::RULES.enters, entry: authored::card_3171::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_3171::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Planetarium of Wan Shi Tong", oracle_id: Some("f89d093d-c815-4df7-a348-2005aa227586"), mana_cost: "{6}", type_line: "Legendary Artifact", oracle_keywords: &["Scry"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_3181::RULES.keywords, deck_limit: authored::card_3181::RULES.deck_limit }, effect: authored::card_3181::RULES.checked_effect(), triggers: authored::card_3181::RULES.triggers, activated: authored::card_3181::RULES.activated, enters: authored::card_3181::RULES.enters, entry: authored::card_3181::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 6 }, rules: &authored::card_3181::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Platypus-Bear", oracle_id: Some("933e4e8a-01ea-4f58-8f5e-4f6c43f4e105"), mana_cost: "{1}{G/U}", type_line: "Creature — Platypus Bear", oracle_keywords: &["Mill", "Defender"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3183::RULES.keywords, deck_limit: authored::card_3183::RULES.deck_limit }, effect: authored::card_3183::RULES.checked_effect(), triggers: authored::card_3183::RULES.triggers, activated: authored::card_3183::RULES.activated, enters: authored::card_3183::RULES.enters, entry: authored::card_3183::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_3183::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pretending Poxbearers", oracle_id: Some("fefef024-3a05-4221-bb74-419ee08716e5"), mana_cost: "{1}{W/B}", type_line: "Creature — Human Citizen Ally", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3225::RULES.keywords, deck_limit: authored::card_3225::RULES.deck_limit }, effect: authored::card_3225::RULES.checked_effect(), triggers: authored::card_3225::RULES.triggers, activated: authored::card_3225::RULES.activated, enters: authored::card_3225::RULES.enters, entry: authored::card_3225::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_3225::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Price of Freedom", oracle_id: Some("5e6faa98-cf55-430d-87ce-8085f68aa20a"), mana_cost: "{1}{R}", type_line: "Sorcery — Lesson", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3226::RULES.keywords, deck_limit: authored::card_3226::RULES.deck_limit }, effect: authored::card_3226::RULES.checked_effect(), triggers: authored::card_3226::RULES.triggers, activated: authored::card_3226::RULES.activated, enters: authored::card_3226::RULES.enters, entry: authored::card_3226::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_3226::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Professor Zei, Anthropologist", oracle_id: Some("59a10335-72df-44a5-a514-5bac392cd282"), mana_cost: "{U/R}{U/R}", type_line: "Legendary Creature — Human Advisor Ally", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_3250::RULES.keywords, deck_limit: authored::card_3250::RULES.deck_limit }, effect: authored::card_3250::RULES.checked_effect(), triggers: authored::card_3250::RULES.triggers, activated: authored::card_3250::RULES.activated, enters: authored::card_3250::RULES.enters, entry: authored::card_3250::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 0 }, rules: &authored::card_3250::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rabaroo Troop", oracle_id: Some("48252207-d345-455c-b655-c2027664e6a6"), mana_cost: "{3}{W}{W}", type_line: "Creature — Rabbit Kangaroo", oracle_keywords: &["Plainscycling", "Landcycling", "Typecycling", "Cycling", "Landfall"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3325::RULES.keywords, deck_limit: authored::card_3325::RULES.deck_limit }, effect: authored::card_3325::RULES.checked_effect(), triggers: authored::card_3325::RULES.triggers, activated: authored::card_3325::RULES.activated, enters: authored::card_3325::RULES.enters, entry: authored::card_3325::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_3325::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ran and Shaw", oracle_id: Some("a728685f-8670-4db2-ae02-3cf74eb3c402"), mana_cost: "{3}{R}{R}", type_line: "Legendary Creature — Dragon", oracle_keywords: &["Flying", "Firebending"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_3367::RULES.keywords, deck_limit: authored::card_3367::RULES.deck_limit }, effect: authored::card_3367::RULES.checked_effect(), triggers: authored::card_3367::RULES.triggers, activated: authored::card_3367::RULES.activated, enters: authored::card_3367::RULES.enters, entry: authored::card_3367::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_3367::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Raucous Audience", oracle_id: Some("5be6f245-31cf-4294-ace0-ca6ce3463fed"), mana_cost: "{1}{G}", type_line: "Creature — Human Citizen", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3390::RULES.keywords, deck_limit: authored::card_3390::RULES.deck_limit }, effect: authored::card_3390::RULES.checked_effect(), triggers: authored::card_3390::RULES.triggers, activated: authored::card_3390::RULES.activated, enters: authored::card_3390::RULES.enters, entry: authored::card_3390::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_3390::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Raven Eagle", oracle_id: Some("f75ac0a3-8795-48b4-91fd-4717900ef5b7"), mana_cost: "{2}{B}", type_line: "Creature — Bird Assassin", oracle_keywords: &["Flying"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3394::RULES.keywords, deck_limit: authored::card_3394::RULES.deck_limit }, effect: authored::card_3394::RULES.checked_effect(), triggers: authored::card_3394::RULES.triggers, activated: authored::card_3394::RULES.activated, enters: authored::card_3394::RULES.enters, entry: authored::card_3394::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_3394::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Razor Rings", oracle_id: Some("eb5afbd7-4d21-4449-9204-eeb4ebf6a72a"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3405::RULES.keywords, deck_limit: authored::card_3405::RULES.deck_limit }, effect: authored::card_3405::RULES.checked_effect(), triggers: authored::card_3405::RULES.triggers, activated: authored::card_3405::RULES.activated, enters: authored::card_3405::RULES.enters, entry: authored::card_3405::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_3405::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Realm of Koh", oracle_id: Some("bb9ce416-eef1-49e8-89a0-2b6837505070"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3412::RULES.keywords, deck_limit: authored::card_3412::RULES.deck_limit }, effect: authored::card_3412::RULES.checked_effect(), triggers: authored::card_3412::RULES.triggers, activated: authored::card_3412::RULES.activated, enters: authored::card_3412::RULES.enters, entry: authored::card_3412::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_3412::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rebellious Captives", oracle_id: Some("70401db7-edbc-402f-98ef-be74bd316273"), mana_cost: "{1}{G}", type_line: "Creature — Human Peasant Ally", oracle_keywords: &["Exhaust", "Earthbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3418::RULES.keywords, deck_limit: authored::card_3418::RULES.deck_limit }, effect: authored::card_3418::RULES.checked_effect(), triggers: authored::card_3418::RULES.triggers, activated: authored::card_3418::RULES.activated, enters: authored::card_3418::RULES.enters, entry: authored::card_3418::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_3418::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Redirect Lightning", oracle_id: Some("c62b5c22-e058-436f-9575-a01cb2112829"), mana_cost: "{R}", type_line: "Instant — Lesson", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3434::RULES.keywords, deck_limit: authored::card_3434::RULES.deck_limit }, effect: authored::card_3434::RULES.checked_effect(), triggers: authored::card_3434::RULES.triggers, activated: authored::card_3434::RULES.activated, enters: authored::card_3434::RULES.enters, entry: authored::card_3434::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_3434::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rockalanche", oracle_id: Some("d1ecfad3-e79a-447b-a932-68ef728eaf1f"), mana_cost: "{2}{G}", type_line: "Sorcery — Lesson", oracle_keywords: &["Earthbend", "Flashback"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3567::RULES.keywords, deck_limit: authored::card_3567::RULES.deck_limit }, effect: authored::card_3567::RULES.checked_effect(), triggers: authored::card_3567::RULES.triggers, activated: authored::card_3567::RULES.activated, enters: authored::card_3567::RULES.enters, entry: authored::card_3567::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_3567::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rocky Rebuke", oracle_id: Some("fd85db70-8616-42df-9dac-bad7923f88d7"), mana_cost: "{1}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3573::RULES.keywords, deck_limit: authored::card_3573::RULES.deck_limit }, effect: authored::card_3573::RULES.checked_effect(), triggers: authored::card_3573::RULES.triggers, activated: authored::card_3573::RULES.activated, enters: authored::card_3573::RULES.enters, entry: authored::card_3573::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_3573::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rough Rhino Cavalry", oracle_id: Some("3ac94b28-4b0a-4121-99b9-9cd7dff7948c"), mana_cost: "{4}{R}", type_line: "Creature — Human Mercenary", oracle_keywords: &["Exhaust", "Firebending"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3595::RULES.keywords, deck_limit: authored::card_3595::RULES.deck_limit }, effect: authored::card_3595::RULES.checked_effect(), triggers: authored::card_3595::RULES.triggers, activated: authored::card_3595::RULES.activated, enters: authored::card_3595::RULES.enters, entry: authored::card_3595::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 4 }, rules: &authored::card_3595::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rowdy Snowballers", oracle_id: Some("74224cce-c2ce-4456-8a97-3abbbb199385"), mana_cost: "{2}{U}", type_line: "Creature — Human Peasant Ally", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3602::RULES.keywords, deck_limit: authored::card_3602::RULES.deck_limit }, effect: authored::card_3602::RULES.checked_effect(), triggers: authored::card_3602::RULES.triggers, activated: authored::card_3602::RULES.activated, enters: authored::card_3602::RULES.enters, entry: authored::card_3602::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_3602::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ruinous Waterbending", oracle_id: Some("7d3a0216-871b-4c1b-adb1-de99b832f577"), mana_cost: "{1}{B}{B}", type_line: "Sorcery — Lesson", oracle_keywords: &["Waterbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3614::RULES.keywords, deck_limit: authored::card_3614::RULES.deck_limit }, effect: authored::card_3614::RULES.checked_effect(), triggers: authored::card_3614::RULES.triggers, activated: authored::card_3614::RULES.activated, enters: authored::card_3614::RULES.enters, entry: authored::card_3614::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 1 }, rules: &authored::card_3614::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rumble Arena", oracle_id: Some("83f2470e-2114-4cd9-ab1a-21b76e9cdf63"), mana_cost: "", type_line: "Land", oracle_keywords: &["Vigilance", "Scry"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3615::RULES.keywords, deck_limit: authored::card_3615::RULES.deck_limit }, effect: authored::card_3615::RULES.checked_effect(), triggers: authored::card_3615::RULES.triggers, activated: authored::card_3615::RULES.activated, enters: authored::card_3615::RULES.enters, entry: authored::card_3615::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_3615::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Saber-Tooth Moose-Lion", oracle_id: Some("7af493e3-15a1-42d6-a66c-82aacabe816f"), mana_cost: "{4}{G}{G}", type_line: "Creature — Elk Cat", oracle_keywords: &["Reach", "Landcycling", "Forestcycling", "Typecycling", "Cycling"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3641::RULES.keywords, deck_limit: authored::card_3641::RULES.deck_limit }, effect: authored::card_3641::RULES.checked_effect(), triggers: authored::card_3641::RULES.triggers, activated: authored::card_3641::RULES.activated, enters: authored::card_3641::RULES.enters, entry: authored::card_3641::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 4 }, rules: &authored::card_3641::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sandbender Scavengers", oracle_id: Some("0feacc7c-b93e-4322-bc8b-b3c19006128e"), mana_cost: "{W}{B}", type_line: "Creature — Human Rogue", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3674::RULES.keywords, deck_limit: authored::card_3674::RULES.deck_limit }, effect: authored::card_3674::RULES.checked_effect(), triggers: authored::card_3674::RULES.triggers, activated: authored::card_3674::RULES.activated, enters: authored::card_3674::RULES.enters, entry: authored::card_3674::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_3674::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sandbenders' Storm", oracle_id: Some("dfc8b8de-be1d-4f7f-bb21-4761a0e7db4e"), mana_cost: "{3}{W}", type_line: "Instant", oracle_keywords: &["Earthbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3675::RULES.keywords, deck_limit: authored::card_3675::RULES.deck_limit }, effect: authored::card_3675::RULES.checked_effect(), triggers: authored::card_3675::RULES.triggers, activated: authored::card_3675::RULES.activated, enters: authored::card_3675::RULES.enters, entry: authored::card_3675::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_3675::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Secret Tunnel", oracle_id: Some("632e2979-d88a-482e-9bb8-57b683c5310f"), mana_cost: "", type_line: "Land — Cave", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3761::RULES.keywords, deck_limit: authored::card_3761::RULES.deck_limit }, effect: authored::card_3761::RULES.checked_effect(), triggers: authored::card_3761::RULES.triggers, activated: authored::card_3761::RULES.activated, enters: authored::card_3761::RULES.enters, entry: authored::card_3761::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_3761::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Secret of Bloodbending", oracle_id: Some("743fa824-18cb-4225-ba7b-5b0bbc3c8d41"), mana_cost: "{U}{U}{U}{U}", type_line: "Sorcery — Lesson", oracle_keywords: &["Waterbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3762::RULES.keywords, deck_limit: authored::card_3762::RULES.deck_limit }, effect: authored::card_3762::RULES.checked_effect(), triggers: authored::card_3762::RULES.triggers, activated: authored::card_3762::RULES.activated, enters: authored::card_3762::RULES.enters, entry: authored::card_3762::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 4, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_3762::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Seismic Sense", oracle_id: Some("9d586c74-b1dd-4fcb-a24a-c703d250fa63"), mana_cost: "{G}", type_line: "Sorcery — Lesson", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3773::RULES.keywords, deck_limit: authored::card_3773::RULES.deck_limit }, effect: authored::card_3773::RULES.checked_effect(), triggers: authored::card_3773::RULES.triggers, activated: authored::card_3773::RULES.activated, enters: authored::card_3773::RULES.enters, entry: authored::card_3773::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_3773::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Serpent of the Pass", oracle_id: Some("98e36c6e-a868-4679-a5b5-6f02097f560b"), mana_cost: "{5}{U}{U}", type_line: "Creature — Serpent", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3795::RULES.keywords, deck_limit: authored::card_3795::RULES.deck_limit }, effect: authored::card_3795::RULES.checked_effect(), triggers: authored::card_3795::RULES.triggers, activated: authored::card_3795::RULES.activated, enters: authored::card_3795::RULES.enters, entry: authored::card_3795::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_3795::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Serpent's Pass", oracle_id: Some("f715f701-a735-42ab-b31a-8e1bd04ac5ff"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3796::RULES.keywords, deck_limit: authored::card_3796::RULES.deck_limit }, effect: authored::card_3796::RULES.checked_effect(), triggers: authored::card_3796::RULES.triggers, activated: authored::card_3796::RULES.activated, enters: authored::card_3796::RULES.enters, entry: authored::card_3796::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_3796::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shared Roots", oracle_id: Some("9e0fd3bf-f47a-4f06-8ff1-73f6bf5d1e03"), mana_cost: "{1}{G}", type_line: "Sorcery — Lesson", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3814::RULES.keywords, deck_limit: authored::card_3814::RULES.deck_limit }, effect: authored::card_3814::RULES.checked_effect(), triggers: authored::card_3814::RULES.triggers, activated: authored::card_3814::RULES.activated, enters: authored::card_3814::RULES.enters, entry: authored::card_3814::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_3814::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sokka's Haiku", oracle_id: Some("87a97c72-143d-48a8-a1c5-3c44aa8e5a86"), mana_cost: "{3}{U}{U}", type_line: "Instant — Lesson", oracle_keywords: &["Mill"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3952::RULES.keywords, deck_limit: authored::card_3952::RULES.deck_limit }, effect: authored::card_3952::RULES.checked_effect(), triggers: authored::card_3952::RULES.triggers, activated: authored::card_3952::RULES.activated, enters: authored::card_3952::RULES.enters, entry: authored::card_3952::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_3952::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sokka, Bold Boomeranger", oracle_id: Some("bdbec6d5-0f10-4114-b709-4402a44debdf"), mana_cost: "{U}{R}", type_line: "Legendary Creature — Human Warrior Ally", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_3953::RULES.keywords, deck_limit: authored::card_3953::RULES.deck_limit }, effect: authored::card_3953::RULES.checked_effect(), triggers: authored::card_3953::RULES.triggers, activated: authored::card_3953::RULES.activated, enters: authored::card_3953::RULES.enters, entry: authored::card_3953::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_3953::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sokka, Lateral Strategist", oracle_id: Some("427f8ef9-12b3-4fa0-b303-28153566b6dc"), mana_cost: "{1}{W/U}{W/U}", type_line: "Legendary Creature — Human Warrior Ally", oracle_keywords: &["Vigilance"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_3954::RULES.keywords, deck_limit: authored::card_3954::RULES.deck_limit }, effect: authored::card_3954::RULES.checked_effect(), triggers: authored::card_3954::RULES.triggers, activated: authored::card_3954::RULES.activated, enters: authored::card_3954::RULES.enters, entry: authored::card_3954::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_3954::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sokka, Tenacious Tactician", oracle_id: Some("6b68acc2-b9d5-495b-8054-c04bae1349f1"), mana_cost: "{1}{U}{R}{W}", type_line: "Legendary Creature — Human Warrior Ally", oracle_keywords: &["Prowess", "Menace"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_3955::RULES.keywords, deck_limit: authored::card_3955::RULES.deck_limit }, effect: authored::card_3955::RULES.checked_effect(), triggers: authored::card_3955::RULES.triggers, activated: authored::card_3955::RULES.activated, enters: authored::card_3955::RULES.enters, entry: authored::card_3955::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_3955::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sold Out", oracle_id: Some("6a69d4b1-72dd-4599-a16d-32299de5b0b9"), mana_cost: "{3}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3957::RULES.keywords, deck_limit: authored::card_3957::RULES.deck_limit }, effect: authored::card_3957::RULES.checked_effect(), triggers: authored::card_3957::RULES.triggers, activated: authored::card_3957::RULES.activated, enters: authored::card_3957::RULES.enters, entry: authored::card_3957::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_3957::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Solstice Revelations", oracle_id: Some("310c1280-dee8-426f-8440-6132a634a1e0"), mana_cost: "{2}{R}", type_line: "Instant — Lesson", oracle_keywords: &["Flashback"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3961::RULES.keywords, deck_limit: authored::card_3961::RULES.deck_limit }, effect: authored::card_3961::RULES.checked_effect(), triggers: authored::card_3961::RULES.triggers, activated: authored::card_3961::RULES.activated, enters: authored::card_3961::RULES.enters, entry: authored::card_3961::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_3961::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "South Pole Voyager", oracle_id: Some("c5173332-68ad-456e-ad85-dd7475464d94"), mana_cost: "{1}{W}", type_line: "Creature — Human Scout Ally", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3984::RULES.keywords, deck_limit: authored::card_3984::RULES.deck_limit }, effect: authored::card_3984::RULES.checked_effect(), triggers: authored::card_3984::RULES.triggers, activated: authored::card_3984::RULES.activated, enters: authored::card_3984::RULES.enters, entry: authored::card_3984::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_3984::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Southern Air Temple", oracle_id: Some("987c1144-69f6-4441-b0a4-d23f931df81f"), mana_cost: "{3}{W}", type_line: "Legendary Enchantment — Shrine", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_3986::RULES.keywords, deck_limit: authored::card_3986::RULES.deck_limit }, effect: authored::card_3986::RULES.checked_effect(), triggers: authored::card_3986::RULES.triggers, activated: authored::card_3986::RULES.activated, enters: authored::card_3986::RULES.enters, entry: authored::card_3986::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_3986::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sozin's Comet", oracle_id: Some("bc0da02c-2b85-4ddc-9ce0-63934dd14164"), mana_cost: "{3}{R}{R}", type_line: "Sorcery", oracle_keywords: &["Foretell"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3989::RULES.keywords, deck_limit: authored::card_3989::RULES.deck_limit }, effect: authored::card_3989::RULES.checked_effect(), triggers: authored::card_3989::RULES.triggers, activated: authored::card_3989::RULES.activated, enters: authored::card_3989::RULES.enters, entry: authored::card_3989::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_3989::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sparring Dummy", oracle_id: Some("036b7b89-e49a-4560-9de9-1d4d71f3f666"), mana_cost: "{1}{G}", type_line: "Artifact Creature — Scarecrow", oracle_keywords: &["Mill", "Defender"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3991::RULES.keywords, deck_limit: authored::card_3991::RULES.deck_limit }, effect: authored::card_3991::RULES.checked_effect(), triggers: authored::card_3991::RULES.triggers, activated: authored::card_3991::RULES.activated, enters: authored::card_3991::RULES.enters, entry: authored::card_3991::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_3991::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spirit Water Revival", oracle_id: Some("68979160-b5ce-4787-8a1e-1f40e614c3b0"), mana_cost: "{1}{U}{U}", type_line: "Sorcery", oracle_keywords: &["Waterbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4056::RULES.keywords, deck_limit: authored::card_4056::RULES.deck_limit }, effect: authored::card_4056::RULES.checked_effect(), triggers: authored::card_4056::RULES.triggers, activated: authored::card_4056::RULES.activated, enters: authored::card_4056::RULES.enters, entry: authored::card_4056::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_4056::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Suki, Courageous Rescuer", oracle_id: Some("70ea1a9d-ec52-4c11-8c4d-0d957e5491ad"), mana_cost: "{1}{W}{W}", type_line: "Legendary Creature — Human Warrior Ally", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4206::RULES.keywords, deck_limit: authored::card_4206::RULES.deck_limit }, effect: authored::card_4206::RULES.checked_effect(), triggers: authored::card_4206::RULES.triggers, activated: authored::card_4206::RULES.activated, enters: authored::card_4206::RULES.enters, entry: authored::card_4206::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_4206::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Suki, Kyoshi Warrior", oracle_id: Some("9223488e-5206-4d43-90ef-387189dcee16"), mana_cost: "{2}{G/W}{G/W}", type_line: "Legendary Creature — Human Warrior Ally", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4207::RULES.keywords, deck_limit: authored::card_4207::RULES.deck_limit }, effect: authored::card_4207::RULES.checked_effect(), triggers: authored::card_4207::RULES.triggers, activated: authored::card_4207::RULES.activated, enters: authored::card_4207::RULES.enters, entry: authored::card_4207::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 2 }, rules: &authored::card_4207::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sun Warriors", oracle_id: Some("513a2fca-fea4-434e-9b25-b0c0d7f322b2"), mana_cost: "{2}{R}{W}", type_line: "Creature — Human Warrior Ally", oracle_keywords: &["Firebending"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4230::RULES.keywords, deck_limit: authored::card_4230::RULES.deck_limit }, effect: authored::card_4230::RULES.checked_effect(), triggers: authored::card_4230::RULES.triggers, activated: authored::card_4230::RULES.activated, enters: authored::card_4230::RULES.enters, entry: authored::card_4230::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_4230::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sun-Blessed Peak", oracle_id: Some("d188a397-c7d9-4f16-bc21-d9e1b5ffc951"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4232::RULES.keywords, deck_limit: authored::card_4232::RULES.deck_limit }, effect: authored::card_4232::RULES.checked_effect(), triggers: authored::card_4232::RULES.triggers, activated: authored::card_4232::RULES.activated, enters: authored::card_4232::RULES.enters, entry: authored::card_4232::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_4232::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Swampsnare Trap", oracle_id: Some("fc532d1d-6cf5-4b59-afb3-325d0bc0db77"), mana_cost: "{2}{B}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4285::RULES.keywords, deck_limit: authored::card_4285::RULES.deck_limit }, effect: authored::card_4285::RULES.checked_effect(), triggers: authored::card_4285::RULES.triggers, activated: authored::card_4285::RULES.activated, enters: authored::card_4285::RULES.enters, entry: authored::card_4285::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_4285::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Team Avatar", oracle_id: Some("f95f7b0c-2dd6-46e1-ae02-f51d275e7120"), mana_cost: "{2}{W}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4350::RULES.keywords, deck_limit: authored::card_4350::RULES.deck_limit }, effect: authored::card_4350::RULES.checked_effect(), triggers: authored::card_4350::RULES.triggers, activated: authored::card_4350::RULES.activated, enters: authored::card_4350::RULES.enters, entry: authored::card_4350::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_4350::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Teo, Spirited Glider", oracle_id: Some("ea74940f-01de-4804-92ed-b273fddf6d62"), mana_cost: "{3}{U}", type_line: "Legendary Creature — Human Pilot Ally", oracle_keywords: &["Flying"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4386::RULES.keywords, deck_limit: authored::card_4386::RULES.deck_limit }, effect: authored::card_4386::RULES.checked_effect(), triggers: authored::card_4386::RULES.triggers, activated: authored::card_4386::RULES.activated, enters: authored::card_4386::RULES.enters, entry: authored::card_4386::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_4386::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Boulder, Ready to Rumble", oracle_id: Some("d33ee141-a880-4368-a274-a6ae2f2c624b"), mana_cost: "{3}{G}", type_line: "Legendary Creature — Human Warrior Performer", oracle_keywords: &["Earthbend"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4424::RULES.keywords, deck_limit: authored::card_4424::RULES.deck_limit }, effect: authored::card_4424::RULES.checked_effect(), triggers: authored::card_4424::RULES.triggers, activated: authored::card_4424::RULES.activated, enters: authored::card_4424::RULES.enters, entry: authored::card_4424::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_4424::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Cave of Two Lovers", oracle_id: Some("c2df54f1-a2db-4de3-bc96-5c07f4594752"), mana_cost: "{3}{R}", type_line: "Enchantment — Saga", oracle_keywords: &["Earthbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4425::RULES.keywords, deck_limit: authored::card_4425::RULES.deck_limit }, effect: authored::card_4425::RULES.checked_effect(), triggers: authored::card_4425::RULES.triggers, activated: authored::card_4425::RULES.activated, enters: authored::card_4425::RULES.enters, entry: authored::card_4425::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_4425::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Earth King", oracle_id: Some("d5770b0f-4493-42e9-a2d7-0e74a28da4ba"), mana_cost: "{3}{G}", type_line: "Legendary Creature — Human Noble Ally", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4438::RULES.keywords, deck_limit: authored::card_4438::RULES.deck_limit }, effect: authored::card_4438::RULES.checked_effect(), triggers: authored::card_4438::RULES.triggers, activated: authored::card_4438::RULES.activated, enters: authored::card_4438::RULES.enters, entry: authored::card_4438::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_4438::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Fire Nation Drill", oracle_id: Some("3d4b9d71-4275-4c18-a4dc-9aad234eb92c"), mana_cost: "{2}{B}{B}", type_line: "Legendary Artifact — Vehicle", oracle_keywords: &["Crew", "Trample"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4448::RULES.keywords, deck_limit: authored::card_4448::RULES.deck_limit }, effect: authored::card_4448::RULES.checked_effect(), triggers: authored::card_4448::RULES.triggers, activated: authored::card_4448::RULES.activated, enters: authored::card_4448::RULES.enters, entry: authored::card_4448::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 2 }, rules: &authored::card_4448::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Last Agni Kai", oracle_id: Some("fd1998c0-c18e-4310-82de-b6320be5fe10"), mana_cost: "{1}{R}", type_line: "Instant", oracle_keywords: &["Fight"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4459::RULES.keywords, deck_limit: authored::card_4459::RULES.deck_limit }, effect: authored::card_4459::RULES.checked_effect(), triggers: authored::card_4459::RULES.triggers, activated: authored::card_4459::RULES.activated, enters: authored::card_4459::RULES.enters, entry: authored::card_4459::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_4459::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Legend of Kuruk", oracle_id: Some("201b8936-18f4-4881-a1d4-c308cf3832bf"), mana_cost: "{2}{U}{U}", type_line: "Enchantment — Saga", oracle_keywords: &["Scry", "Transform"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4463::RULES.keywords, deck_limit: authored::card_4463::RULES.deck_limit }, effect: authored::card_4463::RULES.checked_effect(), triggers: authored::card_4463::RULES.triggers, activated: authored::card_4463::RULES.activated, enters: authored::card_4463::RULES.enters, entry: authored::card_4463::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_4463::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Legend of Kyoshi", oracle_id: Some("e41e8754-028c-4399-b530-de9e134d04b0"), mana_cost: "{4}{G}{G}", type_line: "Enchantment — Saga", oracle_keywords: &["Earthbend", "Transform"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4464::RULES.keywords, deck_limit: authored::card_4464::RULES.deck_limit }, effect: authored::card_4464::RULES.checked_effect(), triggers: authored::card_4464::RULES.triggers, activated: authored::card_4464::RULES.activated, enters: authored::card_4464::RULES.enters, entry: authored::card_4464::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 4 }, rules: &authored::card_4464::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Legend of Roku", oracle_id: Some("2f26f270-26d9-46d3-957f-19f52d51eb03"), mana_cost: "{2}{R}{R}", type_line: "Enchantment — Saga", oracle_keywords: &["Transform"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4465::RULES.keywords, deck_limit: authored::card_4465::RULES.deck_limit }, effect: authored::card_4465::RULES.checked_effect(), triggers: authored::card_4465::RULES.triggers, activated: authored::card_4465::RULES.activated, enters: authored::card_4465::RULES.enters, entry: authored::card_4465::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 2 }, rules: &authored::card_4465::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Legend of Yangchen", oracle_id: Some("521a63cf-5e83-4649-9800-c62b2fc474d6"), mana_cost: "{3}{W}{W}", type_line: "Enchantment — Saga", oracle_keywords: &["Transform"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4466::RULES.keywords, deck_limit: authored::card_4466::RULES.deck_limit }, effect: authored::card_4466::RULES.checked_effect(), triggers: authored::card_4466::RULES.triggers, activated: authored::card_4466::RULES.activated, enters: authored::card_4466::RULES.enters, entry: authored::card_4466::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_4466::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Lion-Turtle", oracle_id: Some("fff728a1-56f5-4e97-91e2-19aba5772909"), mana_cost: "{1}{G}{U}", type_line: "Legendary Creature — Elder Cat Turtle", oracle_keywords: &["Reach", "Vigilance"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4467::RULES.keywords, deck_limit: authored::card_4467::RULES.deck_limit }, effect: authored::card_4467::RULES.checked_effect(), triggers: authored::card_4467::RULES.triggers, activated: authored::card_4467::RULES.activated, enters: authored::card_4467::RULES.enters, entry: authored::card_4467::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_4467::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Mechanist, Aerial Artisan", oracle_id: Some("bad27b43-7716-4ce1-82ba-2a6d437363e7"), mana_cost: "{2}{U}", type_line: "Legendary Creature — Human Artificer Ally", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4474::RULES.keywords, deck_limit: authored::card_4474::RULES.deck_limit }, effect: authored::card_4474::RULES.checked_effect(), triggers: authored::card_4474::RULES.triggers, activated: authored::card_4474::RULES.activated, enters: authored::card_4474::RULES.enters, entry: authored::card_4474::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_4474::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Rise of Sozin", oracle_id: Some("9b0b217d-cc9d-4187-89cb-f13160ed2983"), mana_cost: "{4}{B}{B}", type_line: "Enchantment — Saga", oracle_keywords: &["Transform"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4490::RULES.keywords, deck_limit: authored::card_4490::RULES.deck_limit }, effect: authored::card_4490::RULES.checked_effect(), triggers: authored::card_4490::RULES.triggers, activated: authored::card_4490::RULES.activated, enters: authored::card_4490::RULES.enters, entry: authored::card_4490::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 4 }, rules: &authored::card_4490::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Spirit Oasis", oracle_id: Some("b677a73c-f179-46bf-83ee-c2b05f9fca67"), mana_cost: "{2}{U}", type_line: "Legendary Enchantment — Shrine", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4502::RULES.keywords, deck_limit: authored::card_4502::RULES.deck_limit }, effect: authored::card_4502::RULES.checked_effect(), triggers: authored::card_4502::RULES.triggers, activated: authored::card_4502::RULES.activated, enters: authored::card_4502::RULES.enters, entry: authored::card_4502::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_4502::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Unagi of Kyoshi Island", oracle_id: Some("be922360-ee9f-4cfb-bf10-d481c5de5cb1"), mana_cost: "{3}{U}{U}", type_line: "Legendary Creature — Serpent", oracle_keywords: &["Ward", "Flash", "Waterbend"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4511::RULES.keywords, deck_limit: authored::card_4511::RULES.deck_limit }, effect: authored::card_4511::RULES.checked_effect(), triggers: authored::card_4511::RULES.triggers, activated: authored::card_4511::RULES.activated, enters: authored::card_4511::RULES.enters, entry: authored::card_4511::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_4511::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Walls of Ba Sing Se", oracle_id: Some("af7d7da5-aff5-48e1-901a-f81257a85f71"), mana_cost: "{8}", type_line: "Legendary Artifact Creature — Wall", oracle_keywords: &["Defender"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4514::RULES.keywords, deck_limit: authored::card_4514::RULES.deck_limit }, effect: authored::card_4514::RULES.checked_effect(), triggers: authored::card_4514::RULES.triggers, activated: authored::card_4514::RULES.activated, enters: authored::card_4514::RULES.enters, entry: authored::card_4514::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 8 }, rules: &authored::card_4514::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tiger-Dillo", oracle_id: Some("b6e82d4f-4fbf-495c-bebd-982d2a855ad0"), mana_cost: "{1}{R}", type_line: "Creature — Cat Armadillo", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4598::RULES.keywords, deck_limit: authored::card_4598::RULES.deck_limit }, effect: authored::card_4598::RULES.checked_effect(), triggers: authored::card_4598::RULES.triggers, activated: authored::card_4598::RULES.activated, enters: authored::card_4598::RULES.enters, entry: authored::card_4598::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_4598::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tiger-Seal", oracle_id: Some("68f84643-c0f9-4d31-ba2e-38b65ab45d04"), mana_cost: "{U}", type_line: "Creature — Cat Seal", oracle_keywords: &["Vigilance"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4599::RULES.keywords, deck_limit: authored::card_4599::RULES.deck_limit }, effect: authored::card_4599::RULES.checked_effect(), triggers: authored::card_4599::RULES.triggers, activated: authored::card_4599::RULES.activated, enters: authored::card_4599::RULES.enters, entry: authored::card_4599::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_4599::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tolls of War", oracle_id: Some("5d1d9914-3ef2-45c5-b1cb-cb85d2f7394c"), mana_cost: "{W}{B}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4621::RULES.keywords, deck_limit: authored::card_4621::RULES.deck_limit }, effect: authored::card_4621::RULES.checked_effect(), triggers: authored::card_4621::RULES.triggers, activated: authored::card_4621::RULES.activated, enters: authored::card_4621::RULES.enters, entry: authored::card_4621::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_4621::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Toph, Hardheaded Teacher", oracle_id: Some("8c1c0117-6fc0-43c5-a4c8-6472de6503d9"), mana_cost: "{2}{R}{G}", type_line: "Legendary Creature — Human Warrior Ally", oracle_keywords: &["Earthbend"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4633::RULES.keywords, deck_limit: authored::card_4633::RULES.deck_limit }, effect: authored::card_4633::RULES.checked_effect(), triggers: authored::card_4633::RULES.triggers, activated: authored::card_4633::RULES.activated, enters: authored::card_4633::RULES.enters, entry: authored::card_4633::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 2 }, rules: &authored::card_4633::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Toph, the Blind Bandit", oracle_id: Some("2ce20f43-9357-448f-bb40-7315feb08433"), mana_cost: "{2}{G}", type_line: "Legendary Creature — Human Warrior Ally", oracle_keywords: &["Earthbend"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4634::RULES.keywords, deck_limit: authored::card_4634::RULES.deck_limit }, effect: authored::card_4634::RULES.checked_effect(), triggers: authored::card_4634::RULES.triggers, activated: authored::card_4634::RULES.activated, enters: authored::card_4634::RULES.enters, entry: authored::card_4634::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_4634::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Toph, the First Metalbender", oracle_id: Some("fbfef028-b10c-4ade-9503-d9af5b0c211b"), mana_cost: "{1}{R}{G}{W}", type_line: "Legendary Creature — Human Warrior Ally", oracle_keywords: &["Earthbend"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4635::RULES.keywords, deck_limit: authored::card_4635::RULES.deck_limit }, effect: authored::card_4635::RULES.checked_effect(), triggers: authored::card_4635::RULES.triggers, activated: authored::card_4635::RULES.activated, enters: authored::card_4635::RULES.enters, entry: authored::card_4635::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 1, 0], generic: 1 }, rules: &authored::card_4635::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Treetop Freedom Fighters", oracle_id: Some("922176b8-7174-4248-92fb-b196ceb802c7"), mana_cost: "{2}{R}", type_line: "Creature — Human Rebel Ally", oracle_keywords: &["Haste"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4673::RULES.keywords, deck_limit: authored::card_4673::RULES.deck_limit }, effect: authored::card_4673::RULES.checked_effect(), triggers: authored::card_4673::RULES.triggers, activated: authored::card_4673::RULES.activated, enters: authored::card_4673::RULES.enters, entry: authored::card_4673::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_4673::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "True Ancestry", oracle_id: Some("26c2dd96-07e7-4294-9431-96d5aeff3761"), mana_cost: "{1}{G}", type_line: "Sorcery — Lesson", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4692::RULES.keywords, deck_limit: authored::card_4692::RULES.deck_limit }, effect: authored::card_4692::RULES.checked_effect(), triggers: authored::card_4692::RULES.triggers, activated: authored::card_4692::RULES.activated, enters: authored::card_4692::RULES.enters, entry: authored::card_4692::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_4692::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Trusty Boomerang", oracle_id: Some("3c032e74-69c6-48ca-95d4-51aa3d894c14"), mana_cost: "{1}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4694::RULES.keywords, deck_limit: authored::card_4694::RULES.deck_limit }, effect: authored::card_4694::RULES.checked_effect(), triggers: authored::card_4694::RULES.triggers, activated: authored::card_4694::RULES.activated, enters: authored::card_4694::RULES.enters, entry: authored::card_4694::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_4694::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tundra Tank", oracle_id: Some("2ded4b02-7aa4-46a1-b10f-8480eb942cd4"), mana_cost: "{2}{B}", type_line: "Artifact — Vehicle", oracle_keywords: &["Crew", "Firebending"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4700::RULES.keywords, deck_limit: authored::card_4700::RULES.deck_limit }, effect: authored::card_4700::RULES.checked_effect(), triggers: authored::card_4700::RULES.triggers, activated: authored::card_4700::RULES.activated, enters: authored::card_4700::RULES.enters, entry: authored::card_4700::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_4700::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Turtle-Duck", oracle_id: Some("e93782e3-1b93-459a-a7de-06c3b6591e6f"), mana_cost: "{G}", type_line: "Creature — Turtle Bird", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4711::RULES.keywords, deck_limit: authored::card_4711::RULES.deck_limit }, effect: authored::card_4711::RULES.checked_effect(), triggers: authored::card_4711::RULES.triggers, activated: authored::card_4711::RULES.activated, enters: authored::card_4711::RULES.enters, entry: authored::card_4711::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_4711::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Twin Blades", oracle_id: Some("88b076a4-46ff-4a41-95a5-2821f4d8944d"), mana_cost: "{2}{R}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip", "Flash"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4716::RULES.keywords, deck_limit: authored::card_4716::RULES.deck_limit }, effect: authored::card_4716::RULES.checked_effect(), triggers: authored::card_4716::RULES.triggers, activated: authored::card_4716::RULES.activated, enters: authored::card_4716::RULES.enters, entry: authored::card_4716::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_4716::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ty Lee, Artful Acrobat", oracle_id: Some("3726b9a0-67cb-4f45-ab50-62db50f93568"), mana_cost: "{2}{R}", type_line: "Legendary Creature — Human Performer", oracle_keywords: &["Prowess"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4732::RULES.keywords, deck_limit: authored::card_4732::RULES.deck_limit }, effect: authored::card_4732::RULES.checked_effect(), triggers: authored::card_4732::RULES.triggers, activated: authored::card_4732::RULES.activated, enters: authored::card_4732::RULES.enters, entry: authored::card_4732::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_4732::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ty Lee, Chi Blocker", oracle_id: Some("081ad4e3-cda3-41cc-890f-412611dc9ea0"), mana_cost: "{2}{U}", type_line: "Legendary Creature — Human Performer Ally", oracle_keywords: &["Prowess", "Flash"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4733::RULES.keywords, deck_limit: authored::card_4733::RULES.deck_limit }, effect: authored::card_4733::RULES.checked_effect(), triggers: authored::card_4733::RULES.triggers, activated: authored::card_4733::RULES.activated, enters: authored::card_4733::RULES.enters, entry: authored::card_4733::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_4733::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Uncle Iroh", oracle_id: Some("8a98ddac-7341-4118-b188-51d8d03afd1d"), mana_cost: "{1}{R/G}{R/G}", type_line: "Legendary Creature — Human Noble Ally", oracle_keywords: &["Firebending"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4758::RULES.keywords, deck_limit: authored::card_4758::RULES.deck_limit }, effect: authored::card_4758::RULES.checked_effect(), triggers: authored::card_4758::RULES.triggers, activated: authored::card_4758::RULES.activated, enters: authored::card_4758::RULES.enters, entry: authored::card_4758::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 1 }, rules: &authored::card_4758::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "United Front", oracle_id: Some("c23f260b-b7d3-4c25-a08a-dabdb99e1791"), mana_cost: "{X}{W}{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4786::RULES.keywords, deck_limit: authored::card_4786::RULES.deck_limit }, effect: authored::card_4786::RULES.checked_effect(), triggers: authored::card_4786::RULES.triggers, activated: authored::card_4786::RULES.activated, enters: authored::card_4786::RULES.enters, entry: authored::card_4786::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_4786::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Unlucky Cabbage Merchant", oracle_id: Some("d8f7d4c8-bc50-4bcf-b930-797dcb3c2a21"), mana_cost: "{1}{G}", type_line: "Creature — Human Citizen", oracle_keywords: &["Food"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4789::RULES.keywords, deck_limit: authored::card_4789::RULES.deck_limit }, effect: authored::card_4789::RULES.checked_effect(), triggers: authored::card_4789::RULES.triggers, activated: authored::card_4789::RULES.activated, enters: authored::card_4789::RULES.enters, entry: authored::card_4789::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_4789::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vengeful Villagers", oracle_id: Some("ad6442c2-7aa2-4c24-8133-f679a3499bde"), mana_cost: "{3}{W}", type_line: "Creature — Human Citizen", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4867::RULES.keywords, deck_limit: authored::card_4867::RULES.deck_limit }, effect: authored::card_4867::RULES.checked_effect(), triggers: authored::card_4867::RULES.triggers, activated: authored::card_4867::RULES.activated, enters: authored::card_4867::RULES.enters, entry: authored::card_4867::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_4867::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vindictive Warden", oracle_id: Some("43b339ec-4d7d-41ac-a5ab-96c6a6de00e2"), mana_cost: "{2}{B/R}", type_line: "Creature — Human Soldier", oracle_keywords: &["Firebending", "Menace"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4899::RULES.keywords, deck_limit: authored::card_4899::RULES.deck_limit }, effect: authored::card_4899::RULES.checked_effect(), triggers: authored::card_4899::RULES.triggers, activated: authored::card_4899::RULES.activated, enters: authored::card_4899::RULES.enters, entry: authored::card_4899::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_4899::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Walltop Sentries", oracle_id: Some("fb3a0910-a582-41ef-b5b9-3cda1f1cd5ce"), mana_cost: "{2}{G}", type_line: "Creature — Human Soldier Ally", oracle_keywords: &["Reach", "Deathtouch"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4959::RULES.keywords, deck_limit: authored::card_4959::RULES.deck_limit }, effect: authored::card_4959::RULES.checked_effect(), triggers: authored::card_4959::RULES.triggers, activated: authored::card_4959::RULES.activated, enters: authored::card_4959::RULES.enters, entry: authored::card_4959::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_4959::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wan Shi Tong, Librarian", oracle_id: Some("2bace3ea-7d28-4a1c-857a-d3c3a1c11b59"), mana_cost: "{X}{U}{U}", type_line: "Legendary Creature — Bird Spirit", oracle_keywords: &["Flying", "Vigilance", "Flash"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4961::RULES.keywords, deck_limit: authored::card_4961::RULES.deck_limit }, effect: authored::card_4961::RULES.checked_effect(), triggers: authored::card_4961::RULES.triggers, activated: authored::card_4961::RULES.activated, enters: authored::card_4961::RULES.enters, entry: authored::card_4961::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_4961::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wandering Musicians", oracle_id: Some("7166bf81-05c2-457d-a0bb-a175175b8e79"), mana_cost: "{3}{R/W}", type_line: "Creature — Human Bard Ally", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4965::RULES.keywords, deck_limit: authored::card_4965::RULES.deck_limit }, effect: authored::card_4965::RULES.checked_effect(), triggers: authored::card_4965::RULES.triggers, activated: authored::card_4965::RULES.activated, enters: authored::card_4965::RULES.enters, entry: authored::card_4965::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_4965::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "War Balloon", oracle_id: Some("021b495d-236f-4274-988d-2dfd7103c9ef"), mana_cost: "{2}{R}", type_line: "Artifact — Vehicle", oracle_keywords: &["Flying", "Crew"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4970::RULES.keywords, deck_limit: authored::card_4970::RULES.deck_limit }, effect: authored::card_4970::RULES.checked_effect(), triggers: authored::card_4970::RULES.triggers, activated: authored::card_4970::RULES.activated, enters: authored::card_4970::RULES.enters, entry: authored::card_4970::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_4970::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wartime Protestors", oracle_id: Some("6557813b-4ee7-4881-a37c-10c8ea097360"), mana_cost: "{3}{R}", type_line: "Creature — Human Rebel Ally", oracle_keywords: &["Haste"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4987::RULES.keywords, deck_limit: authored::card_4987::RULES.deck_limit }, effect: authored::card_4987::RULES.checked_effect(), triggers: authored::card_4987::RULES.triggers, activated: authored::card_4987::RULES.activated, enters: authored::card_4987::RULES.enters, entry: authored::card_4987::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_4987::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Water Tribe Captain", oracle_id: Some("0c6c4921-c6cb-4b4b-ac9d-10ccc89a5d1d"), mana_cost: "{2}{W}", type_line: "Creature — Human Soldier Ally", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4994::RULES.keywords, deck_limit: authored::card_4994::RULES.deck_limit }, effect: authored::card_4994::RULES.checked_effect(), triggers: authored::card_4994::RULES.triggers, activated: authored::card_4994::RULES.activated, enters: authored::card_4994::RULES.enters, entry: authored::card_4994::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_4994::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Water Tribe Rallier", oracle_id: Some("64acb083-a0a3-46ec-9c93-b2ac36878703"), mana_cost: "{1}{W}", type_line: "Creature — Human Soldier Ally", oracle_keywords: &["Waterbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4995::RULES.keywords, deck_limit: authored::card_4995::RULES.deck_limit }, effect: authored::card_4995::RULES.checked_effect(), triggers: authored::card_4995::RULES.triggers, activated: authored::card_4995::RULES.activated, enters: authored::card_4995::RULES.enters, entry: authored::card_4995::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_4995::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Waterbender Ascension", oracle_id: Some("aeddfdc2-149b-4703-ba57-8d844b25ef08"), mana_cost: "{1}{U}", type_line: "Enchantment", oracle_keywords: &["Waterbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4997::RULES.keywords, deck_limit: authored::card_4997::RULES.deck_limit }, effect: authored::card_4997::RULES.checked_effect(), triggers: authored::card_4997::RULES.triggers, activated: authored::card_4997::RULES.activated, enters: authored::card_4997::RULES.enters, entry: authored::card_4997::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_4997::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Waterbending Lesson", oracle_id: Some("3d28886c-46bf-4d2e-a257-cb9016cc3573"), mana_cost: "{3}{U}", type_line: "Sorcery — Lesson", oracle_keywords: &["Waterbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4998::RULES.keywords, deck_limit: authored::card_4998::RULES.deck_limit }, effect: authored::card_4998::RULES.checked_effect(), triggers: authored::card_4998::RULES.triggers, activated: authored::card_4998::RULES.activated, enters: authored::card_4998::RULES.enters, entry: authored::card_4998::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_4998::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Waterbending Scroll", oracle_id: Some("882d032b-db36-401a-8075-a9fabc90c53d"), mana_cost: "{1}{U}", type_line: "Artifact", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4999::RULES.keywords, deck_limit: authored::card_4999::RULES.deck_limit }, effect: authored::card_4999::RULES.checked_effect(), triggers: authored::card_4999::RULES.triggers, activated: authored::card_4999::RULES.activated, enters: authored::card_4999::RULES.enters, entry: authored::card_4999::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_4999::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Watery Grasp", oracle_id: Some("520b2799-66bd-40bf-9bc0-9cd3aed321f5"), mana_cost: "{U}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant", "Waterbend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_5003::RULES.keywords, deck_limit: authored::card_5003::RULES.deck_limit }, effect: authored::card_5003::RULES.checked_effect(), triggers: authored::card_5003::RULES.triggers, activated: authored::card_5003::RULES.activated, enters: authored::card_5003::RULES.enters, entry: authored::card_5003::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5003::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "White Lotus Hideout", oracle_id: Some("2cdbfda3-98fc-4108-b551-c7049168924e"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_5043::RULES.keywords, deck_limit: authored::card_5043::RULES.deck_limit }, effect: authored::card_5043::RULES.checked_effect(), triggers: authored::card_5043::RULES.triggers, activated: authored::card_5043::RULES.activated, enters: authored::card_5043::RULES.enters, entry: authored::card_5043::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5043::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "White Lotus Reinforcements", oracle_id: Some("c55a4b25-ccc4-49de-9f98-a829c547a64d"), mana_cost: "{1}{G}{W}", type_line: "Creature — Human Soldier Ally", oracle_keywords: &["Vigilance"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_5044::RULES.keywords, deck_limit: authored::card_5044::RULES.deck_limit }, effect: authored::card_5044::RULES.checked_effect(), triggers: authored::card_5044::RULES.triggers, activated: authored::card_5044::RULES.activated, enters: authored::card_5044::RULES.enters, entry: authored::card_5044::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_5044::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "White Lotus Tile", oracle_id: Some("f8a5e009-45b7-4e62-a494-1579f5fc0ba6"), mana_cost: "{4}", type_line: "Artifact", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_5045::RULES.keywords, deck_limit: authored::card_5045::RULES.deck_limit }, effect: authored::card_5045::RULES.checked_effect(), triggers: authored::card_5045::RULES.triggers, activated: authored::card_5045::RULES.activated, enters: authored::card_5045::RULES.enters, entry: authored::card_5045::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_5045::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wolfbat", oracle_id: Some("adc47a25-daab-49c7-93a5-5bbf2bc20cf9"), mana_cost: "{2}{B}", type_line: "Creature — Wolf Bat", oracle_keywords: &["Flying"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_5105::RULES.keywords, deck_limit: authored::card_5105::RULES.deck_limit }, effect: authored::card_5105::RULES.checked_effect(), triggers: authored::card_5105::RULES.triggers, activated: authored::card_5105::RULES.activated, enters: authored::card_5105::RULES.enters, entry: authored::card_5105::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_5105::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Yip Yip!", oracle_id: Some("5453550f-9136-4568-baf8-c3d20e33fbb6"), mana_cost: "{W}", type_line: "Instant — Lesson", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_5139::RULES.keywords, deck_limit: authored::card_5139::RULES.deck_limit }, effect: authored::card_5139::RULES.checked_effect(), triggers: authored::card_5139::RULES.triggers, activated: authored::card_5139::RULES.activated, enters: authored::card_5139::RULES.enters, entry: authored::card_5139::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5139::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Yue, the Moon Spirit", oracle_id: Some("961f1883-2f97-4249-90f9-416279d7a9dd"), mana_cost: "{3}{U}", type_line: "Legendary Creature — Spirit Ally", oracle_keywords: &["Flying", "Vigilance", "Waterbend"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_5145::RULES.keywords, deck_limit: authored::card_5145::RULES.deck_limit }, effect: authored::card_5145::RULES.checked_effect(), triggers: authored::card_5145::RULES.triggers, activated: authored::card_5145::RULES.activated, enters: authored::card_5145::RULES.enters, entry: authored::card_5145::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_5145::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Yuyan Archers", oracle_id: Some("63e5180f-16d0-4524-94bf-ecbf3c417814"), mana_cost: "{1}{R}", type_line: "Creature — Human Archer", oracle_keywords: &["Reach"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_5149::RULES.keywords, deck_limit: authored::card_5149::RULES.deck_limit }, effect: authored::card_5149::RULES.checked_effect(), triggers: authored::card_5149::RULES.triggers, activated: authored::card_5149::RULES.activated, enters: authored::card_5149::RULES.enters, entry: authored::card_5149::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_5149::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Zhao, Ruthless Admiral", oracle_id: Some("d6b0198a-c1f2-4142-b5e2-8205adf14d0a"), mana_cost: "{2}{B/R}{B/R}", type_line: "Legendary Creature — Human Soldier", oracle_keywords: &["Firebending"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_5160::RULES.keywords, deck_limit: authored::card_5160::RULES.deck_limit }, effect: authored::card_5160::RULES.checked_effect(), triggers: authored::card_5160::RULES.triggers, activated: authored::card_5160::RULES.activated, enters: authored::card_5160::RULES.enters, entry: authored::card_5160::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 2 }, rules: &authored::card_5160::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Zhao, the Moon Slayer", oracle_id: Some("94c64d41-d756-42b6-b0e7-0a351d64a68c"), mana_cost: "{1}{R}", type_line: "Legendary Creature — Human Soldier", oracle_keywords: &["Menace"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_5161::RULES.keywords, deck_limit: authored::card_5161::RULES.deck_limit }, effect: authored::card_5161::RULES.checked_effect(), triggers: authored::card_5161::RULES.triggers, activated: authored::card_5161::RULES.activated, enters: authored::card_5161::RULES.enters, entry: authored::card_5161::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_5161::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Zuko's Conviction", oracle_id: Some("f034e8a3-82f7-4c70-93ea-0bf2688f66e1"), mana_cost: "{B}", type_line: "Instant", oracle_keywords: &["Kicker"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_5175::RULES.keywords, deck_limit: authored::card_5175::RULES.deck_limit }, effect: authored::card_5175::RULES.checked_effect(), triggers: authored::card_5175::RULES.triggers, activated: authored::card_5175::RULES.activated, enters: authored::card_5175::RULES.enters, entry: authored::card_5175::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_5175::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Zuko's Exile", oracle_id: Some("5cf18398-9552-415e-a61f-2c149e35ec3d"), mana_cost: "{5}", type_line: "Instant — Lesson", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_5176::RULES.keywords, deck_limit: authored::card_5176::RULES.deck_limit }, effect: authored::card_5176::RULES.checked_effect(), triggers: authored::card_5176::RULES.triggers, activated: authored::card_5176::RULES.activated, enters: authored::card_5176::RULES.enters, entry: authored::card_5176::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_5176::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Zuko, Conflicted", oracle_id: Some("b5fd82b9-77de-4358-9ce7-915cc809a889"), mana_cost: "{B}{R}", type_line: "Legendary Creature — Human Rogue", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_5177::RULES.keywords, deck_limit: authored::card_5177::RULES.deck_limit }, effect: authored::card_5177::RULES.checked_effect(), triggers: authored::card_5177::RULES.triggers, activated: authored::card_5177::RULES.activated, enters: authored::card_5177::RULES.enters, entry: authored::card_5177::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 0 }, rules: &authored::card_5177::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Zuko, Exiled Prince", oracle_id: Some("3231ce2e-d4f8-44fc-872d-aeafa59aed4b"), mana_cost: "{3}{R}", type_line: "Legendary Creature — Human Noble", oracle_keywords: &["Firebending"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_5178::RULES.keywords, deck_limit: authored::card_5178::RULES.deck_limit }, effect: authored::card_5178::RULES.checked_effect(), triggers: authored::card_5178::RULES.triggers, activated: authored::card_5178::RULES.activated, enters: authored::card_5178::RULES.enters, entry: authored::card_5178::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_5178::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aang and La, Ocean's Fury", oracle_id: None, mana_cost: "", type_line: "Legendary Creature — Avatar Spirit Ally", oracle_keywords: &["Reach", "Trample"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_5482::RULES.keywords, deck_limit: authored::card_5482::RULES.deck_limit }, effect: authored::card_5482::RULES.checked_effect(), triggers: authored::card_5482::RULES.triggers, activated: authored::card_5482::RULES.activated, enters: authored::card_5482::RULES.enters, entry: authored::card_5482::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5482::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aang, Destined Savior", oracle_id: None, mana_cost: "", type_line: "Legendary Creature — Avatar Ally", oracle_keywords: &["Flying", "Earthbend"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_5698::RULES.keywords, deck_limit: authored::card_5698::RULES.deck_limit }, effect: authored::card_5698::RULES.checked_effect(), triggers: authored::card_5698::RULES.triggers, activated: authored::card_5698::RULES.activated, enters: authored::card_5698::RULES.enters, entry: authored::card_5698::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5698::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aang, Master of Elements", oracle_id: None, mana_cost: "", type_line: "Legendary Creature — Avatar Ally", oracle_keywords: &["Flying", "Transform"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_5699::RULES.keywords, deck_limit: authored::card_5699::RULES.deck_limit }, effect: authored::card_5699::RULES.checked_effect(), triggers: authored::card_5699::RULES.triggers, activated: authored::card_5699::RULES.activated, enters: authored::card_5699::RULES.enters, entry: authored::card_5699::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5699::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Avatar Kuruk", oracle_id: None, mana_cost: "", type_line: "Legendary Creature — Avatar", oracle_keywords: &["Exhaust", "Waterbend"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_5700::RULES.keywords, deck_limit: authored::card_5700::RULES.deck_limit }, effect: authored::card_5700::RULES.checked_effect(), triggers: authored::card_5700::RULES.triggers, activated: authored::card_5700::RULES.activated, enters: authored::card_5700::RULES.enters, entry: authored::card_5700::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5700::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Avatar Kyoshi", oracle_id: None, mana_cost: "", type_line: "Legendary Creature — Avatar", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_5701::RULES.keywords, deck_limit: authored::card_5701::RULES.deck_limit }, effect: authored::card_5701::RULES.checked_effect(), triggers: authored::card_5701::RULES.triggers, activated: authored::card_5701::RULES.activated, enters: authored::card_5701::RULES.enters, entry: authored::card_5701::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5701::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Avatar Roku", oracle_id: None, mana_cost: "", type_line: "Legendary Creature — Avatar", oracle_keywords: &["Firebending"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_5702::RULES.keywords, deck_limit: authored::card_5702::RULES.deck_limit }, effect: authored::card_5702::RULES.checked_effect(), triggers: authored::card_5702::RULES.triggers, activated: authored::card_5702::RULES.activated, enters: authored::card_5702::RULES.enters, entry: authored::card_5702::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5702::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Avatar Yangchen", oracle_id: None, mana_cost: "", type_line: "Legendary Creature — Avatar", oracle_keywords: &["Flying", "Airbend"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_5703::RULES.keywords, deck_limit: authored::card_5703::RULES.deck_limit }, effect: authored::card_5703::RULES.checked_effect(), triggers: authored::card_5703::RULES.triggers, activated: authored::card_5703::RULES.activated, enters: authored::card_5703::RULES.enters, entry: authored::card_5703::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5703::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fire Lord Sozin", oracle_id: None, mana_cost: "", type_line: "Legendary Creature — Human Noble", oracle_keywords: &["Menace", "Firebending"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_5704::RULES.keywords, deck_limit: authored::card_5704::RULES.deck_limit }, effect: authored::card_5704::RULES.checked_effect(), triggers: authored::card_5704::RULES.triggers, activated: authored::card_5704::RULES.activated, enters: authored::card_5704::RULES.enters, entry: authored::card_5704::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5704::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/tla-spirit", oracle_id: None, mana_cost: "", type_line: "Creature — Spirit", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5705::RULES.keywords, deck_limit: authored::card_5705::RULES.deck_limit }, effect: authored::card_5705::RULES.checked_effect(), triggers: authored::card_5705::RULES.triggers, activated: authored::card_5705::RULES.activated, enters: authored::card_5705::RULES.enters, entry: authored::card_5705::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5705::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/tla-soldier-firebending", oracle_id: None, mana_cost: "", type_line: "Creature — Soldier", oracle_keywords: &["Firebending"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5706::RULES.keywords, deck_limit: authored::card_5706::RULES.deck_limit }, effect: authored::card_5706::RULES.checked_effect(), triggers: authored::card_5706::RULES.triggers, activated: authored::card_5706::RULES.activated, enters: authored::card_5706::RULES.enters, entry: authored::card_5706::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5706::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/tla-dragon-firebending", oracle_id: None, mana_cost: "", type_line: "Creature — Dragon", oracle_keywords: &["Flying", "Firebending"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5707::RULES.keywords, deck_limit: authored::card_5707::RULES.deck_limit }, effect: authored::card_5707::RULES.checked_effect(), triggers: authored::card_5707::RULES.triggers, activated: authored::card_5707::RULES.activated, enters: authored::card_5707::RULES.enters, entry: authored::card_5707::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5707::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/tla-bear", oracle_id: None, mana_cost: "", type_line: "Creature — Bear", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5708::RULES.keywords, deck_limit: authored::card_5708::RULES.deck_limit }, effect: authored::card_5708::RULES.checked_effect(), triggers: authored::card_5708::RULES.triggers, activated: authored::card_5708::RULES.activated, enters: authored::card_5708::RULES.enters, entry: authored::card_5708::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5708::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/tla-monk-prowess", oracle_id: None, mana_cost: "", type_line: "Creature — Monk", oracle_keywords: &["Prowess"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5709::RULES.keywords, deck_limit: authored::card_5709::RULES.deck_limit }, effect: authored::card_5709::RULES.checked_effect(), triggers: authored::card_5709::RULES.triggers, activated: authored::card_5709::RULES.activated, enters: authored::card_5709::RULES.enters, entry: authored::card_5709::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5709::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/tla-ballistic-boulder", oracle_id: None, mana_cost: "", type_line: "Artifact Creature — Construct", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5710::RULES.keywords, deck_limit: authored::card_5710::RULES.deck_limit }, effect: authored::card_5710::RULES.checked_effect(), triggers: authored::card_5710::RULES.triggers, activated: authored::card_5710::RULES.activated, enters: authored::card_5710::RULES.enters, entry: authored::card_5710::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5710::RULES },
];
}
pub use cards::ENTRIES;
