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
pub(super) mod card_18019 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/token_human_wizard.rs"));
const _: () = assert!(matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18020 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/token_sampled_zombie.rs"));
const _: () = assert!(matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18021 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/emblem_liliana_the_last_hope.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18022 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/emblem_tamiyo_field_researcher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18023 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/abundant_maw.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18024 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/cryptolith_fragment_aurora_of_emrakul.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18025 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/aurora_of_emrakul.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18026 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/decimator_of_the_provinces.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18027 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/distended_mindbender.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18028 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/drownyard_behemoth.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18029 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/elder_deep_fiend.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18030 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/emrakul_the_promised_end.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18031 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/eternal_scourge.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18032 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/geier_reach_sanitarium.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18033 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/geist_fueled_scarecrow.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18034 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/hanweir_battlements.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18035 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/it_of_the_horrid_swarm.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18036 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/lashweed_lurker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18037 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/lupine_prototype.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18038 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/mockery_of_nature.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18039 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/nephalia_academy.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18040 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/slayer_s_cleaver.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18041 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/soul_separator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18042 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/stitcher_s_graft.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18043 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/thirsting_axe.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18044 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/vexing_scuttler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18045 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/wretched_gryff.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18046 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/blessed_alliance.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18047 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/borrowed_grace.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18048 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/bruna_the_fading_light.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18049 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/chilling_grasp.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18050 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/coax_from_the_blind_eternities.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18051 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/collective_effort.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18052 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/courageous_outrider.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18053 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/curious_homunculus_voracious_reader.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18054 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/voracious_reader.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18055 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/deploy_the_gatewatch.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18056 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/docent_of_perfection_final_iteration.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18057 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/final_iteration.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18058 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/extricator_of_sin_extricator_of_flesh.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18059 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/extricator_of_flesh.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18060 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/faith_unbroken.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18061 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/fortune_s_favor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18062 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/geist_of_the_archives.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18063 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/geist_of_the_lonely_vigil.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18064 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/gisela_the_broken_blade.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18065 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/give_no_ground.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18066 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/grizzled_angler_grisly_anglerfish.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18067 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/grisly_anglerfish.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18068 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/identity_thief.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18069 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/lone_rider_it_that_rides_as_one.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18070 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/it_that_rides_as_one.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18071 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/long_road_home.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18072 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/lunar_force.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18073 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/mausoleum_wanderer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18074 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/mind_s_dilation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18075 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/nebelgast_herald.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18076 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/niblis_of_frost.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18077 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/peace_of_mind.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18078 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/providence.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18079 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/repel_the_abominable.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18080 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/sanctifier_of_souls.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18081 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/scour_the_laboratory.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18082 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/selfless_spirit.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18083 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/sigarda_s_aid.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18084 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/spell_queller.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18085 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/subjugator_angel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18086 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/summary_dismissal.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18087 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/thalia_s_lancers.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18088 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/thalia_heretic_cathar.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18089 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/wharf_infiltrator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18090 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/abandon_reason.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18091 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/assembled_alphas.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18092 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/bedlam_reveler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18093 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/blood_mist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18094 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/bloodhall_priest.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18095 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/borrowed_hostility.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18096 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/borrowed_malevolence.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18097 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/certain_death.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18098 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/collective_brutality.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18099 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/collective_defiance.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18100 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/cryptbreaker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18101 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/dark_salvation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18102 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/deranged_whelp.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18103 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/dusk_feaster.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18104 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/furyblade_vampire.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18105 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/galvanic_bombardment.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18106 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/graf_harvest.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18107 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/hanweir_garrison.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18108 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/haunted_dead.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18109 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/impetuous_devils.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18110 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/incendiary_flow.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18111 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/insatiable_gorgers.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18112 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/liliana_the_last_hope.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18113 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/markov_crusader.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18114 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/mirrorwing_dragon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18115 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/nahiri_s_wrath.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18116 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/noosegraf_mob.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18117 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/oath_of_liliana.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18118 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/prying_questions.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18119 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/ruthless_disposal.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18120 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/savage_alliance.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18121 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/shreds_of_sanity.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18122 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/smoldering_werewolf_erupting_dreadwolf.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18123 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/erupting_dreadwolf.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18124 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/spreading_flames.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18125 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/stromkirk_condemned.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18126 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/stromkirk_occultist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18127 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/tree_of_perdition.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18128 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/vampire_cutthroat.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18129 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/voldaren_pariah_abolisher_of_bloodlines.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18130 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/abolisher_of_bloodlines.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18131 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/weaver_of_lightning.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18132 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/whispers_of_emrakul.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18133 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/campaign_of_vengeance.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18134 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/crop_sigil.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18135 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/eldritch_evolution.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18136 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/emrakul_s_evangel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18137 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/emrakul_s_influence.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18138 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/foul_emissary.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18139 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/gisa_and_geralf.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18140 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/gnarlwood_dryad.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18141 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/grim_flayer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18142 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/hamlet_captain.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18143 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/heron_s_grace_champion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18144 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/ishkanah_grafwidow.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18145 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/kessig_prowler_sinuous_predator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18146 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/sinuous_predator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18147 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/mercurial_geists.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18148 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/mournwillow.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18149 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/noose_constrictor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18150 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/permeating_mass.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18151 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/ride_down.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18152 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/shrill_howler_howling_chorus.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18153 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/howling_chorus.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18154 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/somberwald_stag.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18155 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/spirit_of_the_hunt.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18156 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/tamiyo_field_researcher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18157 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/tangleclaw_werewolf_fibrous_entangler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18158 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/fibrous_entangler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18159 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/ulrich_of_the_krallenhorde_ulrich_uncontested_alpha.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18160 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/ulrich_uncontested_alpha.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18161 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/ulvenwald_observer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18162 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/brisela_voice_of_nightmares.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18163 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/emn/hanweir_the_writhing_township.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
}
#[rustfmt::skip]
pub static ENTRIES: [CatalogueEntry; 145] = [
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/emn-human-wizard", oracle_id: None, mana_cost: "", type_line: "Creature — Human Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18019::RULES.keywords, deck_limit: authored::card_18019::RULES.deck_limit }, effect: authored::card_18019::RULES.checked_effect(), triggers: authored::card_18019::RULES.triggers, activated: authored::card_18019::RULES.activated, enters: authored::card_18019::RULES.enters, entry: authored::card_18019::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18019::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/emn-sampled-zombie", oracle_id: None, mana_cost: "", type_line: "Creature — Zombie", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18020::RULES.keywords, deck_limit: authored::card_18020::RULES.deck_limit }, effect: authored::card_18020::RULES.checked_effect(), triggers: authored::card_18020::RULES.triggers, activated: authored::card_18020::RULES.activated, enters: authored::card_18020::RULES.enters, entry: authored::card_18020::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18020::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@emblem/emn-liliana-the-last-hope", oracle_id: None, mana_cost: "", type_line: "Emblem — Liliana", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18021::RULES.keywords, deck_limit: authored::card_18021::RULES.deck_limit }, effect: authored::card_18021::RULES.checked_effect(), triggers: authored::card_18021::RULES.triggers, activated: authored::card_18021::RULES.activated, enters: authored::card_18021::RULES.enters, entry: authored::card_18021::RULES.entry, kind: 0, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18021::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@emblem/emn-tamiyo-field-researcher", oracle_id: None, mana_cost: "", type_line: "Emblem — Tamiyo", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18022::RULES.keywords, deck_limit: authored::card_18022::RULES.deck_limit }, effect: authored::card_18022::RULES.checked_effect(), triggers: authored::card_18022::RULES.triggers, activated: authored::card_18022::RULES.activated, enters: authored::card_18022::RULES.enters, entry: authored::card_18022::RULES.entry, kind: 0, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18022::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Abundant Maw", oracle_id: Some("3676b745-001d-46e6-880f-2fe26476a38d"), mana_cost: "{8}", type_line: "Creature — Eldrazi Leech", oracle_keywords: &["Emerge"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18023::RULES.keywords, deck_limit: authored::card_18023::RULES.deck_limit }, effect: authored::card_18023::RULES.checked_effect(), triggers: authored::card_18023::RULES.triggers, activated: authored::card_18023::RULES.activated, enters: authored::card_18023::RULES.enters, entry: authored::card_18023::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 8 }, rules: &authored::card_18023::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cryptolith Fragment", oracle_id: Some("60c8a1d4-8d0a-4906-bcaf-d3a09d57c452"), mana_cost: "{3}", type_line: "Artifact", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18024::RULES.keywords, deck_limit: authored::card_18024::RULES.deck_limit }, effect: authored::card_18024::RULES.checked_effect(), triggers: authored::card_18024::RULES.triggers, activated: authored::card_18024::RULES.activated, enters: authored::card_18024::RULES.enters, entry: authored::card_18024::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18024::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aurora of Emrakul", oracle_id: None, mana_cost: "", type_line: "Creature — Eldrazi Reflection", oracle_keywords: &["Deathtouch", "Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18025::RULES.keywords, deck_limit: authored::card_18025::RULES.deck_limit }, effect: authored::card_18025::RULES.checked_effect(), triggers: authored::card_18025::RULES.triggers, activated: authored::card_18025::RULES.activated, enters: authored::card_18025::RULES.enters, entry: authored::card_18025::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18025::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Decimator of the Provinces", oracle_id: Some("7f522ded-09fd-457e-9efe-0a6324925e4c"), mana_cost: "{10}", type_line: "Creature — Eldrazi Boar", oracle_keywords: &["Emerge", "Haste", "Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18026::RULES.keywords, deck_limit: authored::card_18026::RULES.deck_limit }, effect: authored::card_18026::RULES.checked_effect(), triggers: authored::card_18026::RULES.triggers, activated: authored::card_18026::RULES.activated, enters: authored::card_18026::RULES.enters, entry: authored::card_18026::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 10 }, rules: &authored::card_18026::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Distended Mindbender", oracle_id: Some("36d32194-d547-4e2d-894f-f4bf13cf7da6"), mana_cost: "{8}", type_line: "Creature — Eldrazi Insect", oracle_keywords: &["Emerge"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18027::RULES.keywords, deck_limit: authored::card_18027::RULES.deck_limit }, effect: authored::card_18027::RULES.checked_effect(), triggers: authored::card_18027::RULES.triggers, activated: authored::card_18027::RULES.activated, enters: authored::card_18027::RULES.enters, entry: authored::card_18027::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 8 }, rules: &authored::card_18027::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Drownyard Behemoth", oracle_id: Some("bfe1a52a-f2f8-4c62-8502-037f2d1395b2"), mana_cost: "{9}", type_line: "Creature — Eldrazi Crab", oracle_keywords: &["Emerge", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18028::RULES.keywords, deck_limit: authored::card_18028::RULES.deck_limit }, effect: authored::card_18028::RULES.checked_effect(), triggers: authored::card_18028::RULES.triggers, activated: authored::card_18028::RULES.activated, enters: authored::card_18028::RULES.enters, entry: authored::card_18028::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 9 }, rules: &authored::card_18028::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Elder Deep-Fiend", oracle_id: Some("4eafe717-4ba4-4901-8c67-11757230eb54"), mana_cost: "{8}", type_line: "Creature — Eldrazi Octopus", oracle_keywords: &["Emerge", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18029::RULES.keywords, deck_limit: authored::card_18029::RULES.deck_limit }, effect: authored::card_18029::RULES.checked_effect(), triggers: authored::card_18029::RULES.triggers, activated: authored::card_18029::RULES.activated, enters: authored::card_18029::RULES.enters, entry: authored::card_18029::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 8 }, rules: &authored::card_18029::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Emrakul, the Promised End", oracle_id: Some("4e7a8817-1a66-45c3-ade9-eac79b40b89f"), mana_cost: "{13}", type_line: "Legendary Creature — Eldrazi", oracle_keywords: &["Flying", "Protection", "Trample"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18030::RULES.keywords, deck_limit: authored::card_18030::RULES.deck_limit }, effect: authored::card_18030::RULES.checked_effect(), triggers: authored::card_18030::RULES.triggers, activated: authored::card_18030::RULES.activated, enters: authored::card_18030::RULES.enters, entry: authored::card_18030::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 13 }, rules: &authored::card_18030::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Eternal Scourge", oracle_id: Some("c8b0436e-16d2-4d48-a894-454d69a3743b"), mana_cost: "{3}", type_line: "Creature — Eldrazi Horror", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18031::RULES.keywords, deck_limit: authored::card_18031::RULES.deck_limit }, effect: authored::card_18031::RULES.checked_effect(), triggers: authored::card_18031::RULES.triggers, activated: authored::card_18031::RULES.activated, enters: authored::card_18031::RULES.enters, entry: authored::card_18031::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18031::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Geier Reach Sanitarium", oracle_id: Some("7b9fafe7-d26a-4ed5-b4c4-ce13763770b5"), mana_cost: "", type_line: "Legendary Land", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18032::RULES.keywords, deck_limit: authored::card_18032::RULES.deck_limit }, effect: authored::card_18032::RULES.checked_effect(), triggers: authored::card_18032::RULES.triggers, activated: authored::card_18032::RULES.activated, enters: authored::card_18032::RULES.enters, entry: authored::card_18032::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18032::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Geist-Fueled Scarecrow", oracle_id: Some("b925c4ed-8767-46b8-a423-a5f094557d94"), mana_cost: "{4}", type_line: "Artifact Creature — Scarecrow", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18033::RULES.keywords, deck_limit: authored::card_18033::RULES.deck_limit }, effect: authored::card_18033::RULES.checked_effect(), triggers: authored::card_18033::RULES.triggers, activated: authored::card_18033::RULES.activated, enters: authored::card_18033::RULES.enters, entry: authored::card_18033::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_18033::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hanweir Battlements", oracle_id: Some("0e735ba6-7fd1-4d12-b20c-21525dc1e2b5"), mana_cost: "", type_line: "Land", oracle_keywords: &["Meld"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18034::RULES.keywords, deck_limit: authored::card_18034::RULES.deck_limit }, effect: authored::card_18034::RULES.checked_effect(), triggers: authored::card_18034::RULES.triggers, activated: authored::card_18034::RULES.activated, enters: authored::card_18034::RULES.enters, entry: authored::card_18034::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18034::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "It of the Horrid Swarm", oracle_id: Some("f4ad190a-6c82-4923-af54-b4cce8d6465f"), mana_cost: "{8}", type_line: "Creature — Eldrazi Insect", oracle_keywords: &["Emerge"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18035::RULES.keywords, deck_limit: authored::card_18035::RULES.deck_limit }, effect: authored::card_18035::RULES.checked_effect(), triggers: authored::card_18035::RULES.triggers, activated: authored::card_18035::RULES.activated, enters: authored::card_18035::RULES.enters, entry: authored::card_18035::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 8 }, rules: &authored::card_18035::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lashweed Lurker", oracle_id: Some("a7dd75bf-ecda-406c-baa2-8c051f138809"), mana_cost: "{8}", type_line: "Creature — Eldrazi Horror", oracle_keywords: &["Emerge"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18036::RULES.keywords, deck_limit: authored::card_18036::RULES.deck_limit }, effect: authored::card_18036::RULES.checked_effect(), triggers: authored::card_18036::RULES.triggers, activated: authored::card_18036::RULES.activated, enters: authored::card_18036::RULES.enters, entry: authored::card_18036::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 8 }, rules: &authored::card_18036::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lupine Prototype", oracle_id: Some("303f91ae-1acb-4250-a4a5-71207c228dcc"), mana_cost: "{2}", type_line: "Artifact Creature — Wolf Construct", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18037::RULES.keywords, deck_limit: authored::card_18037::RULES.deck_limit }, effect: authored::card_18037::RULES.checked_effect(), triggers: authored::card_18037::RULES.triggers, activated: authored::card_18037::RULES.activated, enters: authored::card_18037::RULES.enters, entry: authored::card_18037::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18037::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mockery of Nature", oracle_id: Some("5da5240e-5d87-494f-aec9-64b7a3f0d935"), mana_cost: "{9}", type_line: "Creature — Eldrazi Beast", oracle_keywords: &["Emerge"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18038::RULES.keywords, deck_limit: authored::card_18038::RULES.deck_limit }, effect: authored::card_18038::RULES.checked_effect(), triggers: authored::card_18038::RULES.triggers, activated: authored::card_18038::RULES.activated, enters: authored::card_18038::RULES.enters, entry: authored::card_18038::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 9 }, rules: &authored::card_18038::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nephalia Academy", oracle_id: Some("3b7e7a11-bf59-413d-8796-640d17c2c1c6"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18039::RULES.keywords, deck_limit: authored::card_18039::RULES.deck_limit }, effect: authored::card_18039::RULES.checked_effect(), triggers: authored::card_18039::RULES.triggers, activated: authored::card_18039::RULES.activated, enters: authored::card_18039::RULES.enters, entry: authored::card_18039::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18039::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Slayer's Cleaver", oracle_id: Some("e51cbdce-017e-4b14-b3a7-2db50ddd8037"), mana_cost: "{3}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18040::RULES.keywords, deck_limit: authored::card_18040::RULES.deck_limit }, effect: authored::card_18040::RULES.checked_effect(), triggers: authored::card_18040::RULES.triggers, activated: authored::card_18040::RULES.activated, enters: authored::card_18040::RULES.enters, entry: authored::card_18040::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18040::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Soul Separator", oracle_id: Some("f1da52a4-08a0-4427-a461-a1dc6627b98e"), mana_cost: "{3}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18041::RULES.keywords, deck_limit: authored::card_18041::RULES.deck_limit }, effect: authored::card_18041::RULES.checked_effect(), triggers: authored::card_18041::RULES.triggers, activated: authored::card_18041::RULES.activated, enters: authored::card_18041::RULES.enters, entry: authored::card_18041::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18041::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stitcher's Graft", oracle_id: Some("2b73a5ec-c52e-4074-a7cb-78d6eb2adef0"), mana_cost: "{1}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18042::RULES.keywords, deck_limit: authored::card_18042::RULES.deck_limit }, effect: authored::card_18042::RULES.checked_effect(), triggers: authored::card_18042::RULES.triggers, activated: authored::card_18042::RULES.activated, enters: authored::card_18042::RULES.enters, entry: authored::card_18042::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18042::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thirsting Axe", oracle_id: Some("e024870c-af13-4ef3-be27-cdd84dab7d7d"), mana_cost: "{3}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18043::RULES.keywords, deck_limit: authored::card_18043::RULES.deck_limit }, effect: authored::card_18043::RULES.checked_effect(), triggers: authored::card_18043::RULES.triggers, activated: authored::card_18043::RULES.activated, enters: authored::card_18043::RULES.enters, entry: authored::card_18043::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18043::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vexing Scuttler", oracle_id: Some("2a5605a8-606e-4866-9473-7a2240ac6b8c"), mana_cost: "{8}", type_line: "Creature — Eldrazi Crab", oracle_keywords: &["Emerge"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18044::RULES.keywords, deck_limit: authored::card_18044::RULES.deck_limit }, effect: authored::card_18044::RULES.checked_effect(), triggers: authored::card_18044::RULES.triggers, activated: authored::card_18044::RULES.activated, enters: authored::card_18044::RULES.enters, entry: authored::card_18044::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 8 }, rules: &authored::card_18044::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wretched Gryff", oracle_id: Some("83d0c4bc-aab9-4c14-a7dc-a344fcce4fea"), mana_cost: "{7}", type_line: "Creature — Eldrazi Hippogriff", oracle_keywords: &["Flying", "Emerge"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18045::RULES.keywords, deck_limit: authored::card_18045::RULES.deck_limit }, effect: authored::card_18045::RULES.checked_effect(), triggers: authored::card_18045::RULES.triggers, activated: authored::card_18045::RULES.activated, enters: authored::card_18045::RULES.enters, entry: authored::card_18045::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 7 }, rules: &authored::card_18045::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Blessed Alliance", oracle_id: Some("48b67778-6616-4563-8456-62f302649768"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &["Escalate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18046::RULES.keywords, deck_limit: authored::card_18046::RULES.deck_limit }, effect: authored::card_18046::RULES.checked_effect(), triggers: authored::card_18046::RULES.triggers, activated: authored::card_18046::RULES.activated, enters: authored::card_18046::RULES.enters, entry: authored::card_18046::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18046::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Borrowed Grace", oracle_id: Some("e858d26f-db45-4c56-b40a-bbaeedbf5549"), mana_cost: "{2}{W}", type_line: "Instant", oracle_keywords: &["Escalate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18047::RULES.keywords, deck_limit: authored::card_18047::RULES.deck_limit }, effect: authored::card_18047::RULES.checked_effect(), triggers: authored::card_18047::RULES.triggers, activated: authored::card_18047::RULES.activated, enters: authored::card_18047::RULES.enters, entry: authored::card_18047::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18047::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bruna, the Fading Light", oracle_id: Some("bce7e45d-b2c5-43aa-91a6-3a3c24f30850"), mana_cost: "{5}{W}{W}", type_line: "Legendary Creature — Angel Horror", oracle_keywords: &["Flying", "Vigilance"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18048::RULES.keywords, deck_limit: authored::card_18048::RULES.deck_limit }, effect: authored::card_18048::RULES.checked_effect(), triggers: authored::card_18048::RULES.triggers, activated: authored::card_18048::RULES.activated, enters: authored::card_18048::RULES.enters, entry: authored::card_18048::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_18048::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Chilling Grasp", oracle_id: Some("45c517d4-944c-43f6-8ead-a47965377575"), mana_cost: "{2}{U}", type_line: "Instant", oracle_keywords: &["Madness"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18049::RULES.keywords, deck_limit: authored::card_18049::RULES.deck_limit }, effect: authored::card_18049::RULES.checked_effect(), triggers: authored::card_18049::RULES.triggers, activated: authored::card_18049::RULES.activated, enters: authored::card_18049::RULES.enters, entry: authored::card_18049::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18049::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Coax from the Blind Eternities", oracle_id: Some("63488c95-c249-40d8-a579-3ca311ed57ca"), mana_cost: "{2}{U}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18050::RULES.keywords, deck_limit: authored::card_18050::RULES.deck_limit }, effect: authored::card_18050::RULES.checked_effect(), triggers: authored::card_18050::RULES.triggers, activated: authored::card_18050::RULES.activated, enters: authored::card_18050::RULES.enters, entry: authored::card_18050::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18050::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Collective Effort", oracle_id: Some("a97e760a-99c8-47ea-a875-451aca913ee7"), mana_cost: "{1}{W}{W}", type_line: "Sorcery", oracle_keywords: &["Escalate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18051::RULES.keywords, deck_limit: authored::card_18051::RULES.deck_limit }, effect: authored::card_18051::RULES.checked_effect(), triggers: authored::card_18051::RULES.triggers, activated: authored::card_18051::RULES.activated, enters: authored::card_18051::RULES.enters, entry: authored::card_18051::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18051::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Courageous Outrider", oracle_id: Some("00915480-ffa8-4930-a158-b1c1f75b7876"), mana_cost: "{3}{W}", type_line: "Creature — Human Scout", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18052::RULES.keywords, deck_limit: authored::card_18052::RULES.deck_limit }, effect: authored::card_18052::RULES.checked_effect(), triggers: authored::card_18052::RULES.triggers, activated: authored::card_18052::RULES.activated, enters: authored::card_18052::RULES.enters, entry: authored::card_18052::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18052::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Curious Homunculus", oracle_id: Some("c38db10f-c0b7-4391-b49a-77079a4d087c"), mana_cost: "{1}{U}", type_line: "Creature — Homunculus", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18053::RULES.keywords, deck_limit: authored::card_18053::RULES.deck_limit }, effect: authored::card_18053::RULES.checked_effect(), triggers: authored::card_18053::RULES.triggers, activated: authored::card_18053::RULES.activated, enters: authored::card_18053::RULES.enters, entry: authored::card_18053::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18053::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Voracious Reader", oracle_id: None, mana_cost: "", type_line: "Creature — Eldrazi Homunculus", oracle_keywords: &["Prowess"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18054::RULES.keywords, deck_limit: authored::card_18054::RULES.deck_limit }, effect: authored::card_18054::RULES.checked_effect(), triggers: authored::card_18054::RULES.triggers, activated: authored::card_18054::RULES.activated, enters: authored::card_18054::RULES.enters, entry: authored::card_18054::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18054::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deploy the Gatewatch", oracle_id: Some("e17ea7eb-362e-4c61-97cd-537f3921bced"), mana_cost: "{4}{W}{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18055::RULES.keywords, deck_limit: authored::card_18055::RULES.deck_limit }, effect: authored::card_18055::RULES.checked_effect(), triggers: authored::card_18055::RULES.triggers, activated: authored::card_18055::RULES.activated, enters: authored::card_18055::RULES.enters, entry: authored::card_18055::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_18055::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Docent of Perfection", oracle_id: Some("85e797de-da27-4cd5-8fa4-4aef948988b2"), mana_cost: "{3}{U}{U}", type_line: "Creature — Insect Horror", oracle_keywords: &["Flying", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18056::RULES.keywords, deck_limit: authored::card_18056::RULES.deck_limit }, effect: authored::card_18056::RULES.checked_effect(), triggers: authored::card_18056::RULES.triggers, activated: authored::card_18056::RULES.activated, enters: authored::card_18056::RULES.enters, entry: authored::card_18056::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18056::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Final Iteration", oracle_id: None, mana_cost: "", type_line: "Creature — Eldrazi Insect", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18057::RULES.keywords, deck_limit: authored::card_18057::RULES.deck_limit }, effect: authored::card_18057::RULES.checked_effect(), triggers: authored::card_18057::RULES.triggers, activated: authored::card_18057::RULES.activated, enters: authored::card_18057::RULES.enters, entry: authored::card_18057::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18057::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Extricator of Sin", oracle_id: Some("08b3328c-1d96-4a05-ae8b-f1b654084faa"), mana_cost: "{2}{W}", type_line: "Creature — Human Cleric", oracle_keywords: &["Delirium", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18058::RULES.keywords, deck_limit: authored::card_18058::RULES.deck_limit }, effect: authored::card_18058::RULES.checked_effect(), triggers: authored::card_18058::RULES.triggers, activated: authored::card_18058::RULES.activated, enters: authored::card_18058::RULES.enters, entry: authored::card_18058::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18058::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Extricator of Flesh", oracle_id: None, mana_cost: "", type_line: "Creature — Eldrazi Horror", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18059::RULES.keywords, deck_limit: authored::card_18059::RULES.deck_limit }, effect: authored::card_18059::RULES.checked_effect(), triggers: authored::card_18059::RULES.triggers, activated: authored::card_18059::RULES.activated, enters: authored::card_18059::RULES.enters, entry: authored::card_18059::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18059::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Faith Unbroken", oracle_id: Some("a57fe358-baf3-4eb5-9417-8945b41f84de"), mana_cost: "{3}{W}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18060::RULES.keywords, deck_limit: authored::card_18060::RULES.deck_limit }, effect: authored::card_18060::RULES.checked_effect(), triggers: authored::card_18060::RULES.triggers, activated: authored::card_18060::RULES.activated, enters: authored::card_18060::RULES.enters, entry: authored::card_18060::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18060::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fortune's Favor", oracle_id: Some("9baff93e-4ef9-404d-884b-f651a11f3742"), mana_cost: "{3}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18061::RULES.keywords, deck_limit: authored::card_18061::RULES.deck_limit }, effect: authored::card_18061::RULES.checked_effect(), triggers: authored::card_18061::RULES.triggers, activated: authored::card_18061::RULES.activated, enters: authored::card_18061::RULES.enters, entry: authored::card_18061::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18061::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Geist of the Archives", oracle_id: Some("345964ea-12b6-44be-b1a6-50178768b8f4"), mana_cost: "{2}{U}", type_line: "Creature — Spirit", oracle_keywords: &["Defender", "Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18062::RULES.keywords, deck_limit: authored::card_18062::RULES.deck_limit }, effect: authored::card_18062::RULES.checked_effect(), triggers: authored::card_18062::RULES.triggers, activated: authored::card_18062::RULES.activated, enters: authored::card_18062::RULES.enters, entry: authored::card_18062::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18062::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Geist of the Lonely Vigil", oracle_id: Some("3e80481e-06ed-425a-8991-0557e49aba6a"), mana_cost: "{1}{W}", type_line: "Creature — Spirit Cleric", oracle_keywords: &["Flying", "Delirium", "Defender"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18063::RULES.keywords, deck_limit: authored::card_18063::RULES.deck_limit }, effect: authored::card_18063::RULES.checked_effect(), triggers: authored::card_18063::RULES.triggers, activated: authored::card_18063::RULES.activated, enters: authored::card_18063::RULES.enters, entry: authored::card_18063::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18063::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gisela, the Broken Blade", oracle_id: Some("f3e23d5e-bd88-4e7c-a3fb-db2a8cb05b22"), mana_cost: "{2}{W}{W}", type_line: "Legendary Creature — Angel Horror", oracle_keywords: &["Flying", "Lifelink", "First strike", "Meld"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18064::RULES.keywords, deck_limit: authored::card_18064::RULES.deck_limit }, effect: authored::card_18064::RULES.checked_effect(), triggers: authored::card_18064::RULES.triggers, activated: authored::card_18064::RULES.activated, enters: authored::card_18064::RULES.enters, entry: authored::card_18064::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18064::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Give No Ground", oracle_id: Some("bae18a46-00e0-4b3e-8fdb-44cc61f30f8e"), mana_cost: "{3}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18065::RULES.keywords, deck_limit: authored::card_18065::RULES.deck_limit }, effect: authored::card_18065::RULES.checked_effect(), triggers: authored::card_18065::RULES.triggers, activated: authored::card_18065::RULES.activated, enters: authored::card_18065::RULES.enters, entry: authored::card_18065::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18065::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Grizzled Angler", oracle_id: Some("d37effd3-d194-4609-9994-6d70038a68f9"), mana_cost: "{2}{U}", type_line: "Creature — Human", oracle_keywords: &["Transform", "Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18066::RULES.keywords, deck_limit: authored::card_18066::RULES.deck_limit }, effect: authored::card_18066::RULES.checked_effect(), triggers: authored::card_18066::RULES.triggers, activated: authored::card_18066::RULES.activated, enters: authored::card_18066::RULES.enters, entry: authored::card_18066::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18066::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Grisly Anglerfish", oracle_id: None, mana_cost: "", type_line: "Creature — Eldrazi Fish", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18067::RULES.keywords, deck_limit: authored::card_18067::RULES.deck_limit }, effect: authored::card_18067::RULES.checked_effect(), triggers: authored::card_18067::RULES.triggers, activated: authored::card_18067::RULES.activated, enters: authored::card_18067::RULES.enters, entry: authored::card_18067::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18067::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Identity Thief", oracle_id: Some("a200daec-983c-4ea6-ae98-1c963b50fbb1"), mana_cost: "{2}{U}{U}", type_line: "Creature — Shapeshifter", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18068::RULES.keywords, deck_limit: authored::card_18068::RULES.deck_limit }, effect: authored::card_18068::RULES.checked_effect(), triggers: authored::card_18068::RULES.triggers, activated: authored::card_18068::RULES.activated, enters: authored::card_18068::RULES.enters, entry: authored::card_18068::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18068::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lone Rider", oracle_id: Some("849741a3-9e64-41a9-a4f4-d146a7d42389"), mana_cost: "{1}{W}", type_line: "Creature — Human Knight", oracle_keywords: &["Lifelink", "Transform", "First strike"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18069::RULES.keywords, deck_limit: authored::card_18069::RULES.deck_limit }, effect: authored::card_18069::RULES.checked_effect(), triggers: authored::card_18069::RULES.triggers, activated: authored::card_18069::RULES.activated, enters: authored::card_18069::RULES.enters, entry: authored::card_18069::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18069::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "It That Rides as One", oracle_id: None, mana_cost: "", type_line: "Creature — Eldrazi Horror", oracle_keywords: &["Lifelink", "First strike", "Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18070::RULES.keywords, deck_limit: authored::card_18070::RULES.deck_limit }, effect: authored::card_18070::RULES.checked_effect(), triggers: authored::card_18070::RULES.triggers, activated: authored::card_18070::RULES.activated, enters: authored::card_18070::RULES.enters, entry: authored::card_18070::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18070::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Long Road Home", oracle_id: Some("a8f53018-c496-41f3-bc3f-3c4703b9e4e1"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18071::RULES.keywords, deck_limit: authored::card_18071::RULES.deck_limit }, effect: authored::card_18071::RULES.checked_effect(), triggers: authored::card_18071::RULES.triggers, activated: authored::card_18071::RULES.activated, enters: authored::card_18071::RULES.enters, entry: authored::card_18071::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18071::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lunar Force", oracle_id: Some("31b18e10-c74d-4384-a0e2-def0b3ec4799"), mana_cost: "{2}{U}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18072::RULES.keywords, deck_limit: authored::card_18072::RULES.deck_limit }, effect: authored::card_18072::RULES.checked_effect(), triggers: authored::card_18072::RULES.triggers, activated: authored::card_18072::RULES.activated, enters: authored::card_18072::RULES.enters, entry: authored::card_18072::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18072::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mausoleum Wanderer", oracle_id: Some("1803850e-9499-4bf7-a4d9-6bf655cbe87d"), mana_cost: "{U}", type_line: "Creature — Spirit", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18073::RULES.keywords, deck_limit: authored::card_18073::RULES.deck_limit }, effect: authored::card_18073::RULES.checked_effect(), triggers: authored::card_18073::RULES.triggers, activated: authored::card_18073::RULES.activated, enters: authored::card_18073::RULES.enters, entry: authored::card_18073::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18073::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mind's Dilation", oracle_id: Some("d4b5e09b-9ca2-4b51-a4f8-080741810df8"), mana_cost: "{5}{U}{U}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18074::RULES.keywords, deck_limit: authored::card_18074::RULES.deck_limit }, effect: authored::card_18074::RULES.checked_effect(), triggers: authored::card_18074::RULES.triggers, activated: authored::card_18074::RULES.activated, enters: authored::card_18074::RULES.enters, entry: authored::card_18074::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_18074::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nebelgast Herald", oracle_id: Some("cf336e4c-a0d3-43aa-ad23-b98effb2b751"), mana_cost: "{2}{U}", type_line: "Creature — Spirit", oracle_keywords: &["Flying", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18075::RULES.keywords, deck_limit: authored::card_18075::RULES.deck_limit }, effect: authored::card_18075::RULES.checked_effect(), triggers: authored::card_18075::RULES.triggers, activated: authored::card_18075::RULES.activated, enters: authored::card_18075::RULES.enters, entry: authored::card_18075::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18075::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Niblis of Frost", oracle_id: Some("ed2f3339-5c3e-473f-b08e-58288c4ad9c2"), mana_cost: "{2}{U}{U}", type_line: "Creature — Spirit", oracle_keywords: &["Flying", "Prowess"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18076::RULES.keywords, deck_limit: authored::card_18076::RULES.deck_limit }, effect: authored::card_18076::RULES.checked_effect(), triggers: authored::card_18076::RULES.triggers, activated: authored::card_18076::RULES.activated, enters: authored::card_18076::RULES.enters, entry: authored::card_18076::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18076::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Peace of Mind", oracle_id: Some("4f8c5fd7-f280-4b0c-bb84-6ff9b258c50f"), mana_cost: "{1}{W}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18077::RULES.keywords, deck_limit: authored::card_18077::RULES.deck_limit }, effect: authored::card_18077::RULES.checked_effect(), triggers: authored::card_18077::RULES.triggers, activated: authored::card_18077::RULES.activated, enters: authored::card_18077::RULES.enters, entry: authored::card_18077::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18077::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Providence", oracle_id: Some("43b164d5-2bff-4a03-a4fa-16ffad7e3164"), mana_cost: "{5}{W}{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18078::RULES.keywords, deck_limit: authored::card_18078::RULES.deck_limit }, effect: authored::card_18078::RULES.checked_effect(), triggers: authored::card_18078::RULES.triggers, activated: authored::card_18078::RULES.activated, enters: authored::card_18078::RULES.enters, entry: authored::card_18078::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_18078::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Repel the Abominable", oracle_id: Some("ed198c68-c219-469f-b133-737b060cfbfc"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18079::RULES.keywords, deck_limit: authored::card_18079::RULES.deck_limit }, effect: authored::card_18079::RULES.checked_effect(), triggers: authored::card_18079::RULES.triggers, activated: authored::card_18079::RULES.activated, enters: authored::card_18079::RULES.enters, entry: authored::card_18079::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18079::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sanctifier of Souls", oracle_id: Some("806fc324-a17a-4e65-a9b6-d739c471c7f8"), mana_cost: "{3}{W}", type_line: "Creature — Human Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18080::RULES.keywords, deck_limit: authored::card_18080::RULES.deck_limit }, effect: authored::card_18080::RULES.checked_effect(), triggers: authored::card_18080::RULES.triggers, activated: authored::card_18080::RULES.activated, enters: authored::card_18080::RULES.enters, entry: authored::card_18080::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18080::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Scour the Laboratory", oracle_id: Some("983c5c59-806c-4430-adec-c91a099c8d41"), mana_cost: "{4}{U}{U}", type_line: "Instant", oracle_keywords: &["Delirium"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18081::RULES.keywords, deck_limit: authored::card_18081::RULES.deck_limit }, effect: authored::card_18081::RULES.checked_effect(), triggers: authored::card_18081::RULES.triggers, activated: authored::card_18081::RULES.activated, enters: authored::card_18081::RULES.enters, entry: authored::card_18081::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_18081::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Selfless Spirit", oracle_id: Some("71d785a9-ddc8-472e-a778-a551b444a4bd"), mana_cost: "{1}{W}", type_line: "Creature — Spirit Cleric", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18082::RULES.keywords, deck_limit: authored::card_18082::RULES.deck_limit }, effect: authored::card_18082::RULES.checked_effect(), triggers: authored::card_18082::RULES.triggers, activated: authored::card_18082::RULES.activated, enters: authored::card_18082::RULES.enters, entry: authored::card_18082::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18082::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sigarda's Aid", oracle_id: Some("4f5f2792-0cc4-4caa-b798-2ee9597f2524"), mana_cost: "{W}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18083::RULES.keywords, deck_limit: authored::card_18083::RULES.deck_limit }, effect: authored::card_18083::RULES.checked_effect(), triggers: authored::card_18083::RULES.triggers, activated: authored::card_18083::RULES.activated, enters: authored::card_18083::RULES.enters, entry: authored::card_18083::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18083::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spell Queller", oracle_id: Some("135135f2-1643-40db-91f2-bb7b956d212c"), mana_cost: "{1}{W}{U}", type_line: "Creature — Spirit", oracle_keywords: &["Flying", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18084::RULES.keywords, deck_limit: authored::card_18084::RULES.deck_limit }, effect: authored::card_18084::RULES.checked_effect(), triggers: authored::card_18084::RULES.triggers, activated: authored::card_18084::RULES.activated, enters: authored::card_18084::RULES.enters, entry: authored::card_18084::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18084::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Subjugator Angel", oracle_id: Some("88b1e06c-5899-4e83-8204-e2c32c0c6aff"), mana_cost: "{4}{W}{W}", type_line: "Creature — Angel", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18085::RULES.keywords, deck_limit: authored::card_18085::RULES.deck_limit }, effect: authored::card_18085::RULES.checked_effect(), triggers: authored::card_18085::RULES.triggers, activated: authored::card_18085::RULES.activated, enters: authored::card_18085::RULES.enters, entry: authored::card_18085::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_18085::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Summary Dismissal", oracle_id: Some("f69d65e0-4d8a-4e27-b4dd-dd8c50acb8eb"), mana_cost: "{2}{U}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18086::RULES.keywords, deck_limit: authored::card_18086::RULES.deck_limit }, effect: authored::card_18086::RULES.checked_effect(), triggers: authored::card_18086::RULES.triggers, activated: authored::card_18086::RULES.activated, enters: authored::card_18086::RULES.enters, entry: authored::card_18086::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18086::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thalia's Lancers", oracle_id: Some("58b349ec-9987-4832-a8f3-8e92027ea75b"), mana_cost: "{3}{W}{W}", type_line: "Creature — Human Knight", oracle_keywords: &["First strike"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18087::RULES.keywords, deck_limit: authored::card_18087::RULES.deck_limit }, effect: authored::card_18087::RULES.checked_effect(), triggers: authored::card_18087::RULES.triggers, activated: authored::card_18087::RULES.activated, enters: authored::card_18087::RULES.enters, entry: authored::card_18087::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18087::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thalia, Heretic Cathar", oracle_id: Some("13be47e4-9da2-4f9e-baf0-db96f7777ccb"), mana_cost: "{2}{W}", type_line: "Legendary Creature — Human Soldier", oracle_keywords: &["First strike"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18088::RULES.keywords, deck_limit: authored::card_18088::RULES.deck_limit }, effect: authored::card_18088::RULES.checked_effect(), triggers: authored::card_18088::RULES.triggers, activated: authored::card_18088::RULES.activated, enters: authored::card_18088::RULES.enters, entry: authored::card_18088::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18088::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wharf Infiltrator", oracle_id: Some("ac88975c-fb2c-441a-bdd4-e7de6ba865e7"), mana_cost: "{1}{U}", type_line: "Creature — Human Horror", oracle_keywords: &["Skulk"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18089::RULES.keywords, deck_limit: authored::card_18089::RULES.deck_limit }, effect: authored::card_18089::RULES.checked_effect(), triggers: authored::card_18089::RULES.triggers, activated: authored::card_18089::RULES.activated, enters: authored::card_18089::RULES.enters, entry: authored::card_18089::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18089::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Abandon Reason", oracle_id: Some("fa43793d-a215-4a64-a09c-ed9799f745a4"), mana_cost: "{2}{R}", type_line: "Instant", oracle_keywords: &["Madness"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18090::RULES.keywords, deck_limit: authored::card_18090::RULES.deck_limit }, effect: authored::card_18090::RULES.checked_effect(), triggers: authored::card_18090::RULES.triggers, activated: authored::card_18090::RULES.activated, enters: authored::card_18090::RULES.enters, entry: authored::card_18090::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_18090::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Assembled Alphas", oracle_id: Some("151a681d-a350-4d1d-86cd-b80d58602810"), mana_cost: "{5}{R}", type_line: "Creature — Wolf", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18091::RULES.keywords, deck_limit: authored::card_18091::RULES.deck_limit }, effect: authored::card_18091::RULES.checked_effect(), triggers: authored::card_18091::RULES.triggers, activated: authored::card_18091::RULES.activated, enters: authored::card_18091::RULES.enters, entry: authored::card_18091::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 5 }, rules: &authored::card_18091::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bedlam Reveler", oracle_id: Some("01a7e0ce-c98f-4cf2-aba3-360aa0a9b9a7"), mana_cost: "{6}{R}{R}", type_line: "Creature — Devil Horror", oracle_keywords: &["Prowess"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18092::RULES.keywords, deck_limit: authored::card_18092::RULES.deck_limit }, effect: authored::card_18092::RULES.checked_effect(), triggers: authored::card_18092::RULES.triggers, activated: authored::card_18092::RULES.activated, enters: authored::card_18092::RULES.enters, entry: authored::card_18092::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 6 }, rules: &authored::card_18092::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Blood Mist", oracle_id: Some("22188333-69b6-4685-b96b-b8a102ad5531"), mana_cost: "{3}{R}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18093::RULES.keywords, deck_limit: authored::card_18093::RULES.deck_limit }, effect: authored::card_18093::RULES.checked_effect(), triggers: authored::card_18093::RULES.triggers, activated: authored::card_18093::RULES.activated, enters: authored::card_18093::RULES.enters, entry: authored::card_18093::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_18093::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bloodhall Priest", oracle_id: Some("2eed5eb1-ab67-4f23-885d-922131364aba"), mana_cost: "{2}{B}{R}", type_line: "Creature — Vampire Cleric", oracle_keywords: &["Madness"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18094::RULES.keywords, deck_limit: authored::card_18094::RULES.deck_limit }, effect: authored::card_18094::RULES.checked_effect(), triggers: authored::card_18094::RULES.triggers, activated: authored::card_18094::RULES.activated, enters: authored::card_18094::RULES.enters, entry: authored::card_18094::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 2 }, rules: &authored::card_18094::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Borrowed Hostility", oracle_id: Some("b45fc33b-0658-4fe1-89da-54a07a12ebd4"), mana_cost: "{R}", type_line: "Instant", oracle_keywords: &["Escalate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18095::RULES.keywords, deck_limit: authored::card_18095::RULES.deck_limit }, effect: authored::card_18095::RULES.checked_effect(), triggers: authored::card_18095::RULES.triggers, activated: authored::card_18095::RULES.activated, enters: authored::card_18095::RULES.enters, entry: authored::card_18095::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_18095::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Borrowed Malevolence", oracle_id: Some("ee6e0279-9606-4877-a3a0-5d9dd557ff15"), mana_cost: "{B}", type_line: "Instant", oracle_keywords: &["Escalate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18096::RULES.keywords, deck_limit: authored::card_18096::RULES.deck_limit }, effect: authored::card_18096::RULES.checked_effect(), triggers: authored::card_18096::RULES.triggers, activated: authored::card_18096::RULES.activated, enters: authored::card_18096::RULES.enters, entry: authored::card_18096::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_18096::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Certain Death", oracle_id: Some("1d4b8a31-6500-4e3d-bcaf-f6f184d7743e"), mana_cost: "{5}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18097::RULES.keywords, deck_limit: authored::card_18097::RULES.deck_limit }, effect: authored::card_18097::RULES.checked_effect(), triggers: authored::card_18097::RULES.triggers, activated: authored::card_18097::RULES.activated, enters: authored::card_18097::RULES.enters, entry: authored::card_18097::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 5 }, rules: &authored::card_18097::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Collective Brutality", oracle_id: Some("22a78443-db21-4656-b38a-e3e3186fd94b"), mana_cost: "{1}{B}", type_line: "Sorcery", oracle_keywords: &["Escalate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18098::RULES.keywords, deck_limit: authored::card_18098::RULES.deck_limit }, effect: authored::card_18098::RULES.checked_effect(), triggers: authored::card_18098::RULES.triggers, activated: authored::card_18098::RULES.activated, enters: authored::card_18098::RULES.enters, entry: authored::card_18098::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_18098::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Collective Defiance", oracle_id: Some("43ddc3e8-936b-4be0-9e64-484bbbd69016"), mana_cost: "{1}{R}{R}", type_line: "Sorcery", oracle_keywords: &["Escalate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18099::RULES.keywords, deck_limit: authored::card_18099::RULES.deck_limit }, effect: authored::card_18099::RULES.checked_effect(), triggers: authored::card_18099::RULES.triggers, activated: authored::card_18099::RULES.activated, enters: authored::card_18099::RULES.enters, entry: authored::card_18099::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 1 }, rules: &authored::card_18099::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cryptbreaker", oracle_id: Some("16f75a65-d067-4f79-81b9-833c373cf4d2"), mana_cost: "{B}", type_line: "Creature — Zombie", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18100::RULES.keywords, deck_limit: authored::card_18100::RULES.deck_limit }, effect: authored::card_18100::RULES.checked_effect(), triggers: authored::card_18100::RULES.triggers, activated: authored::card_18100::RULES.activated, enters: authored::card_18100::RULES.enters, entry: authored::card_18100::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_18100::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dark Salvation", oracle_id: Some("f5c2b700-da52-4436-b234-e32ba7759e17"), mana_cost: "{X}{X}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18101::RULES.keywords, deck_limit: authored::card_18101::RULES.deck_limit }, effect: authored::card_18101::RULES.checked_effect(), triggers: authored::card_18101::RULES.triggers, activated: authored::card_18101::RULES.activated, enters: authored::card_18101::RULES.enters, entry: authored::card_18101::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_18101::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deranged Whelp", oracle_id: Some("6f246109-8c8b-4909-9888-561bc46ad776"), mana_cost: "{1}{R}", type_line: "Creature — Wolf", oracle_keywords: &["Menace"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18102::RULES.keywords, deck_limit: authored::card_18102::RULES.deck_limit }, effect: authored::card_18102::RULES.checked_effect(), triggers: authored::card_18102::RULES.triggers, activated: authored::card_18102::RULES.activated, enters: authored::card_18102::RULES.enters, entry: authored::card_18102::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_18102::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dusk Feaster", oracle_id: Some("3d56d82b-03a6-41cf-9833-c4efd8be6ea7"), mana_cost: "{5}{B}{B}", type_line: "Creature — Vampire", oracle_keywords: &["Flying", "Delirium"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18103::RULES.keywords, deck_limit: authored::card_18103::RULES.deck_limit }, effect: authored::card_18103::RULES.checked_effect(), triggers: authored::card_18103::RULES.triggers, activated: authored::card_18103::RULES.activated, enters: authored::card_18103::RULES.enters, entry: authored::card_18103::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 5 }, rules: &authored::card_18103::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Furyblade Vampire", oracle_id: Some("f8dbfc60-33e9-4068-a0dd-0d0ed5b9b42c"), mana_cost: "{1}{R}", type_line: "Creature — Vampire Berserker", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18104::RULES.keywords, deck_limit: authored::card_18104::RULES.deck_limit }, effect: authored::card_18104::RULES.checked_effect(), triggers: authored::card_18104::RULES.triggers, activated: authored::card_18104::RULES.activated, enters: authored::card_18104::RULES.enters, entry: authored::card_18104::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_18104::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Galvanic Bombardment", oracle_id: Some("13d8347f-adb9-41b5-a7b0-a6153bcf2d6c"), mana_cost: "{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18105::RULES.keywords, deck_limit: authored::card_18105::RULES.deck_limit }, effect: authored::card_18105::RULES.checked_effect(), triggers: authored::card_18105::RULES.triggers, activated: authored::card_18105::RULES.activated, enters: authored::card_18105::RULES.enters, entry: authored::card_18105::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_18105::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Graf Harvest", oracle_id: Some("d3ba6922-c2f7-45ab-87a3-d4bbd770d1ba"), mana_cost: "{B}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18106::RULES.keywords, deck_limit: authored::card_18106::RULES.deck_limit }, effect: authored::card_18106::RULES.checked_effect(), triggers: authored::card_18106::RULES.triggers, activated: authored::card_18106::RULES.activated, enters: authored::card_18106::RULES.enters, entry: authored::card_18106::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_18106::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hanweir Garrison", oracle_id: Some("7cb29569-48e1-4782-9906-fad155ebfafe"), mana_cost: "{2}{R}", type_line: "Creature — Human Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18107::RULES.keywords, deck_limit: authored::card_18107::RULES.deck_limit }, effect: authored::card_18107::RULES.checked_effect(), triggers: authored::card_18107::RULES.triggers, activated: authored::card_18107::RULES.activated, enters: authored::card_18107::RULES.enters, entry: authored::card_18107::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_18107::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Haunted Dead", oracle_id: Some("03259490-a789-4f96-8c5b-b410425bdd02"), mana_cost: "{3}{B}", type_line: "Creature — Zombie", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18108::RULES.keywords, deck_limit: authored::card_18108::RULES.deck_limit }, effect: authored::card_18108::RULES.checked_effect(), triggers: authored::card_18108::RULES.triggers, activated: authored::card_18108::RULES.activated, enters: authored::card_18108::RULES.enters, entry: authored::card_18108::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_18108::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Impetuous Devils", oracle_id: Some("01add64a-205d-4c0e-a393-89e7a1a0ea44"), mana_cost: "{2}{R}{R}", type_line: "Creature — Devil", oracle_keywords: &["Haste", "Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18109::RULES.keywords, deck_limit: authored::card_18109::RULES.deck_limit }, effect: authored::card_18109::RULES.checked_effect(), triggers: authored::card_18109::RULES.triggers, activated: authored::card_18109::RULES.activated, enters: authored::card_18109::RULES.enters, entry: authored::card_18109::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 2 }, rules: &authored::card_18109::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Incendiary Flow", oracle_id: Some("91b2ffe8-155d-4b9f-82dd-868cc895856b"), mana_cost: "{1}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18110::RULES.keywords, deck_limit: authored::card_18110::RULES.deck_limit }, effect: authored::card_18110::RULES.checked_effect(), triggers: authored::card_18110::RULES.triggers, activated: authored::card_18110::RULES.activated, enters: authored::card_18110::RULES.enters, entry: authored::card_18110::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_18110::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Insatiable Gorgers", oracle_id: Some("e4534f33-8784-40a5-af1a-0f9975741aa2"), mana_cost: "{2}{R}{R}", type_line: "Creature — Vampire Berserker", oracle_keywords: &["Madness"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18111::RULES.keywords, deck_limit: authored::card_18111::RULES.deck_limit }, effect: authored::card_18111::RULES.checked_effect(), triggers: authored::card_18111::RULES.triggers, activated: authored::card_18111::RULES.activated, enters: authored::card_18111::RULES.enters, entry: authored::card_18111::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 2 }, rules: &authored::card_18111::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Liliana, the Last Hope", oracle_id: Some("64a9a6b4-26b5-4d23-be86-85c54e9c4727"), mana_cost: "{1}{B}{B}", type_line: "Legendary Planeswalker — Liliana", oracle_keywords: &["Mill"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18112::RULES.keywords, deck_limit: authored::card_18112::RULES.deck_limit }, effect: authored::card_18112::RULES.checked_effect(), triggers: authored::card_18112::RULES.triggers, activated: authored::card_18112::RULES.activated, enters: authored::card_18112::RULES.enters, entry: authored::card_18112::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 1 }, rules: &authored::card_18112::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Markov Crusader", oracle_id: Some("0a8511b9-ed7d-4e33-9c2f-96b9a4c535e2"), mana_cost: "{4}{B}", type_line: "Creature — Vampire Knight", oracle_keywords: &["Lifelink"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18113::RULES.keywords, deck_limit: authored::card_18113::RULES.deck_limit }, effect: authored::card_18113::RULES.checked_effect(), triggers: authored::card_18113::RULES.triggers, activated: authored::card_18113::RULES.activated, enters: authored::card_18113::RULES.enters, entry: authored::card_18113::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_18113::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mirrorwing Dragon", oracle_id: Some("9ea14a03-c6a2-49ec-953d-4249a2c27e1d"), mana_cost: "{3}{R}{R}", type_line: "Creature — Dragon", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18114::RULES.keywords, deck_limit: authored::card_18114::RULES.deck_limit }, effect: authored::card_18114::RULES.checked_effect(), triggers: authored::card_18114::RULES.triggers, activated: authored::card_18114::RULES.activated, enters: authored::card_18114::RULES.enters, entry: authored::card_18114::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_18114::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nahiri's Wrath", oracle_id: Some("420091b5-b966-4233-877d-e9143481e97e"), mana_cost: "{2}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18115::RULES.keywords, deck_limit: authored::card_18115::RULES.deck_limit }, effect: authored::card_18115::RULES.checked_effect(), triggers: authored::card_18115::RULES.triggers, activated: authored::card_18115::RULES.activated, enters: authored::card_18115::RULES.enters, entry: authored::card_18115::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_18115::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Noosegraf Mob", oracle_id: Some("f27fb53f-a983-410a-821b-e48cd8c01f2e"), mana_cost: "{4}{B}{B}", type_line: "Creature — Zombie", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18116::RULES.keywords, deck_limit: authored::card_18116::RULES.deck_limit }, effect: authored::card_18116::RULES.checked_effect(), triggers: authored::card_18116::RULES.triggers, activated: authored::card_18116::RULES.activated, enters: authored::card_18116::RULES.enters, entry: authored::card_18116::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 4 }, rules: &authored::card_18116::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Oath of Liliana", oracle_id: Some("0bd7fd12-a0b7-4b4e-8a33-cace6e6bd6d1"), mana_cost: "{2}{B}", type_line: "Legendary Enchantment", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18117::RULES.keywords, deck_limit: authored::card_18117::RULES.deck_limit }, effect: authored::card_18117::RULES.checked_effect(), triggers: authored::card_18117::RULES.triggers, activated: authored::card_18117::RULES.activated, enters: authored::card_18117::RULES.enters, entry: authored::card_18117::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_18117::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Prying Questions", oracle_id: Some("f33ef275-632e-46c8-a735-042dee340a12"), mana_cost: "{2}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18118::RULES.keywords, deck_limit: authored::card_18118::RULES.deck_limit }, effect: authored::card_18118::RULES.checked_effect(), triggers: authored::card_18118::RULES.triggers, activated: authored::card_18118::RULES.activated, enters: authored::card_18118::RULES.enters, entry: authored::card_18118::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_18118::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ruthless Disposal", oracle_id: Some("dcd12cb6-6920-4bff-af73-104ad32f7d59"), mana_cost: "{4}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18119::RULES.keywords, deck_limit: authored::card_18119::RULES.deck_limit }, effect: authored::card_18119::RULES.checked_effect(), triggers: authored::card_18119::RULES.triggers, activated: authored::card_18119::RULES.activated, enters: authored::card_18119::RULES.enters, entry: authored::card_18119::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_18119::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Savage Alliance", oracle_id: Some("57da1d3f-7469-4efa-9b82-b2d915177d89"), mana_cost: "{2}{R}", type_line: "Instant", oracle_keywords: &["Escalate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18120::RULES.keywords, deck_limit: authored::card_18120::RULES.deck_limit }, effect: authored::card_18120::RULES.checked_effect(), triggers: authored::card_18120::RULES.triggers, activated: authored::card_18120::RULES.activated, enters: authored::card_18120::RULES.enters, entry: authored::card_18120::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_18120::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shreds of Sanity", oracle_id: Some("6eaa343d-0097-4f05-80ab-deb016d4e15e"), mana_cost: "{2}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18121::RULES.keywords, deck_limit: authored::card_18121::RULES.deck_limit }, effect: authored::card_18121::RULES.checked_effect(), triggers: authored::card_18121::RULES.triggers, activated: authored::card_18121::RULES.activated, enters: authored::card_18121::RULES.enters, entry: authored::card_18121::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_18121::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Smoldering Werewolf", oracle_id: Some("372a01f7-6e58-4424-9405-0ee4acbb9346"), mana_cost: "{2}{R}{R}", type_line: "Creature — Werewolf Horror", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18122::RULES.keywords, deck_limit: authored::card_18122::RULES.deck_limit }, effect: authored::card_18122::RULES.checked_effect(), triggers: authored::card_18122::RULES.triggers, activated: authored::card_18122::RULES.activated, enters: authored::card_18122::RULES.enters, entry: authored::card_18122::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 2 }, rules: &authored::card_18122::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Erupting Dreadwolf", oracle_id: None, mana_cost: "", type_line: "Creature — Eldrazi Werewolf", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18123::RULES.keywords, deck_limit: authored::card_18123::RULES.deck_limit }, effect: authored::card_18123::RULES.checked_effect(), triggers: authored::card_18123::RULES.triggers, activated: authored::card_18123::RULES.activated, enters: authored::card_18123::RULES.enters, entry: authored::card_18123::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18123::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spreading Flames", oracle_id: Some("95bedd11-ed01-4cb1-bcdb-c5f9fdba8c79"), mana_cost: "{6}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18124::RULES.keywords, deck_limit: authored::card_18124::RULES.deck_limit }, effect: authored::card_18124::RULES.checked_effect(), triggers: authored::card_18124::RULES.triggers, activated: authored::card_18124::RULES.activated, enters: authored::card_18124::RULES.enters, entry: authored::card_18124::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 6 }, rules: &authored::card_18124::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stromkirk Condemned", oracle_id: Some("67b87332-44e1-4948-9269-5fc8f6107d0e"), mana_cost: "{B}{B}", type_line: "Creature — Vampire Horror", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18125::RULES.keywords, deck_limit: authored::card_18125::RULES.deck_limit }, effect: authored::card_18125::RULES.checked_effect(), triggers: authored::card_18125::RULES.triggers, activated: authored::card_18125::RULES.activated, enters: authored::card_18125::RULES.enters, entry: authored::card_18125::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 0 }, rules: &authored::card_18125::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stromkirk Occultist", oracle_id: Some("3bdd140b-1406-4d07-8f35-78f2ba92de64"), mana_cost: "{2}{R}", type_line: "Creature — Vampire Horror", oracle_keywords: &["Madness", "Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18126::RULES.keywords, deck_limit: authored::card_18126::RULES.deck_limit }, effect: authored::card_18126::RULES.checked_effect(), triggers: authored::card_18126::RULES.triggers, activated: authored::card_18126::RULES.activated, enters: authored::card_18126::RULES.enters, entry: authored::card_18126::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_18126::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tree of Perdition", oracle_id: Some("0cdece2a-0bdf-4e6d-9ddc-4a8d58b2ec29"), mana_cost: "{3}{B}", type_line: "Creature — Plant", oracle_keywords: &["Defender"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18127::RULES.keywords, deck_limit: authored::card_18127::RULES.deck_limit }, effect: authored::card_18127::RULES.checked_effect(), triggers: authored::card_18127::RULES.triggers, activated: authored::card_18127::RULES.activated, enters: authored::card_18127::RULES.enters, entry: authored::card_18127::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_18127::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vampire Cutthroat", oracle_id: Some("2e163679-7303-4e05-9d20-86b76dfa1407"), mana_cost: "{B}", type_line: "Creature — Vampire Rogue", oracle_keywords: &["Lifelink", "Skulk"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18128::RULES.keywords, deck_limit: authored::card_18128::RULES.deck_limit }, effect: authored::card_18128::RULES.checked_effect(), triggers: authored::card_18128::RULES.triggers, activated: authored::card_18128::RULES.activated, enters: authored::card_18128::RULES.enters, entry: authored::card_18128::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_18128::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Voldaren Pariah", oracle_id: Some("4399c284-e3fe-46b1-aa1f-15a2846858f5"), mana_cost: "{3}{B}{B}", type_line: "Creature — Vampire Horror", oracle_keywords: &["Flying", "Transform", "Madness"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18129::RULES.keywords, deck_limit: authored::card_18129::RULES.deck_limit }, effect: authored::card_18129::RULES.checked_effect(), triggers: authored::card_18129::RULES.triggers, activated: authored::card_18129::RULES.activated, enters: authored::card_18129::RULES.enters, entry: authored::card_18129::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 3 }, rules: &authored::card_18129::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Abolisher of Bloodlines", oracle_id: None, mana_cost: "", type_line: "Creature — Eldrazi Vampire", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18130::RULES.keywords, deck_limit: authored::card_18130::RULES.deck_limit }, effect: authored::card_18130::RULES.checked_effect(), triggers: authored::card_18130::RULES.triggers, activated: authored::card_18130::RULES.activated, enters: authored::card_18130::RULES.enters, entry: authored::card_18130::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18130::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Weaver of Lightning", oracle_id: Some("28274c39-19e2-4b4c-bd53-d31d6063c2ba"), mana_cost: "{2}{R}", type_line: "Creature — Human Shaman", oracle_keywords: &["Reach"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18131::RULES.keywords, deck_limit: authored::card_18131::RULES.deck_limit }, effect: authored::card_18131::RULES.checked_effect(), triggers: authored::card_18131::RULES.triggers, activated: authored::card_18131::RULES.activated, enters: authored::card_18131::RULES.enters, entry: authored::card_18131::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_18131::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Whispers of Emrakul", oracle_id: Some("cf8bc2e3-2f22-45d3-9810-bc039202f41c"), mana_cost: "{1}{B}", type_line: "Sorcery", oracle_keywords: &["Delirium"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18132::RULES.keywords, deck_limit: authored::card_18132::RULES.deck_limit }, effect: authored::card_18132::RULES.checked_effect(), triggers: authored::card_18132::RULES.triggers, activated: authored::card_18132::RULES.activated, enters: authored::card_18132::RULES.enters, entry: authored::card_18132::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_18132::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Campaign of Vengeance", oracle_id: Some("627e9668-5e1c-4ab6-83f4-612a42d0afce"), mana_cost: "{3}{W}{B}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18133::RULES.keywords, deck_limit: authored::card_18133::RULES.deck_limit }, effect: authored::card_18133::RULES.checked_effect(), triggers: authored::card_18133::RULES.triggers, activated: authored::card_18133::RULES.activated, enters: authored::card_18133::RULES.enters, entry: authored::card_18133::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_18133::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Crop Sigil", oracle_id: Some("76ee013d-5293-4432-b425-649a2e82bd74"), mana_cost: "{G}", type_line: "Enchantment", oracle_keywords: &["Delirium", "Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18134::RULES.keywords, deck_limit: authored::card_18134::RULES.deck_limit }, effect: authored::card_18134::RULES.checked_effect(), triggers: authored::card_18134::RULES.triggers, activated: authored::card_18134::RULES.activated, enters: authored::card_18134::RULES.enters, entry: authored::card_18134::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_18134::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Eldritch Evolution", oracle_id: Some("0f77c0c9-4dc4-489a-b547-e93287c4d1a5"), mana_cost: "{1}{G}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18135::RULES.keywords, deck_limit: authored::card_18135::RULES.deck_limit }, effect: authored::card_18135::RULES.checked_effect(), triggers: authored::card_18135::RULES.triggers, activated: authored::card_18135::RULES.activated, enters: authored::card_18135::RULES.enters, entry: authored::card_18135::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 1 }, rules: &authored::card_18135::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Emrakul's Evangel", oracle_id: Some("99eb572b-85b1-4d78-aea8-4400a5b7e508"), mana_cost: "{2}{G}", type_line: "Creature — Human Horror", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18136::RULES.keywords, deck_limit: authored::card_18136::RULES.deck_limit }, effect: authored::card_18136::RULES.checked_effect(), triggers: authored::card_18136::RULES.triggers, activated: authored::card_18136::RULES.activated, enters: authored::card_18136::RULES.enters, entry: authored::card_18136::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_18136::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Emrakul's Influence", oracle_id: Some("92eb07ca-ec57-48c3-98ce-9e878bd968c1"), mana_cost: "{2}{G}{G}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18137::RULES.keywords, deck_limit: authored::card_18137::RULES.deck_limit }, effect: authored::card_18137::RULES.checked_effect(), triggers: authored::card_18137::RULES.triggers, activated: authored::card_18137::RULES.activated, enters: authored::card_18137::RULES.enters, entry: authored::card_18137::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 2 }, rules: &authored::card_18137::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Foul Emissary", oracle_id: Some("034c2b40-6bcc-4bb5-be94-4602496ddcc6"), mana_cost: "{2}{G}", type_line: "Creature — Human Horror", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18138::RULES.keywords, deck_limit: authored::card_18138::RULES.deck_limit }, effect: authored::card_18138::RULES.checked_effect(), triggers: authored::card_18138::RULES.triggers, activated: authored::card_18138::RULES.activated, enters: authored::card_18138::RULES.enters, entry: authored::card_18138::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_18138::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gisa and Geralf", oracle_id: Some("20e94d0f-6887-45f8-a137-877011d786c6"), mana_cost: "{2}{U}{B}", type_line: "Legendary Creature — Human Wizard", oracle_keywords: &["Mill"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18139::RULES.keywords, deck_limit: authored::card_18139::RULES.deck_limit }, effect: authored::card_18139::RULES.checked_effect(), triggers: authored::card_18139::RULES.triggers, activated: authored::card_18139::RULES.activated, enters: authored::card_18139::RULES.enters, entry: authored::card_18139::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_18139::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gnarlwood Dryad", oracle_id: Some("e823639f-1308-47f6-9b51-8fd9a682489a"), mana_cost: "{G}", type_line: "Creature — Dryad Horror", oracle_keywords: &["Deathtouch", "Delirium"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18140::RULES.keywords, deck_limit: authored::card_18140::RULES.deck_limit }, effect: authored::card_18140::RULES.checked_effect(), triggers: authored::card_18140::RULES.triggers, activated: authored::card_18140::RULES.activated, enters: authored::card_18140::RULES.enters, entry: authored::card_18140::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_18140::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Grim Flayer", oracle_id: Some("21254bdb-7b1f-4ac6-8fdd-f0ac2c35f47d"), mana_cost: "{B}{G}", type_line: "Creature — Human Warrior", oracle_keywords: &["Delirium", "Surveil", "Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18141::RULES.keywords, deck_limit: authored::card_18141::RULES.deck_limit }, effect: authored::card_18141::RULES.checked_effect(), triggers: authored::card_18141::RULES.triggers, activated: authored::card_18141::RULES.activated, enters: authored::card_18141::RULES.enters, entry: authored::card_18141::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 0 }, rules: &authored::card_18141::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hamlet Captain", oracle_id: Some("1a60dc0f-e387-4d28-8ff0-c3f1883d0c5d"), mana_cost: "{1}{G}", type_line: "Creature — Human Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18142::RULES.keywords, deck_limit: authored::card_18142::RULES.deck_limit }, effect: authored::card_18142::RULES.checked_effect(), triggers: authored::card_18142::RULES.triggers, activated: authored::card_18142::RULES.activated, enters: authored::card_18142::RULES.enters, entry: authored::card_18142::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_18142::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Heron's Grace Champion", oracle_id: Some("86b5a853-9035-4490-9d0f-7c719bedfd58"), mana_cost: "{2}{G}{W}", type_line: "Creature — Human Knight", oracle_keywords: &["Lifelink", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18143::RULES.keywords, deck_limit: authored::card_18143::RULES.deck_limit }, effect: authored::card_18143::RULES.checked_effect(), triggers: authored::card_18143::RULES.triggers, activated: authored::card_18143::RULES.activated, enters: authored::card_18143::RULES.enters, entry: authored::card_18143::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_18143::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ishkanah, Grafwidow", oracle_id: Some("6f4861f4-1b3b-4dbc-b55b-196075d0a693"), mana_cost: "{4}{G}", type_line: "Legendary Creature — Spider", oracle_keywords: &["Delirium", "Reach"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18144::RULES.keywords, deck_limit: authored::card_18144::RULES.deck_limit }, effect: authored::card_18144::RULES.checked_effect(), triggers: authored::card_18144::RULES.triggers, activated: authored::card_18144::RULES.activated, enters: authored::card_18144::RULES.enters, entry: authored::card_18144::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_18144::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kessig Prowler", oracle_id: Some("d2aff0ea-5474-4329-ae6a-80ee4908ee8d"), mana_cost: "{G}", type_line: "Creature — Werewolf Horror", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18145::RULES.keywords, deck_limit: authored::card_18145::RULES.deck_limit }, effect: authored::card_18145::RULES.checked_effect(), triggers: authored::card_18145::RULES.triggers, activated: authored::card_18145::RULES.activated, enters: authored::card_18145::RULES.enters, entry: authored::card_18145::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_18145::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sinuous Predator", oracle_id: None, mana_cost: "", type_line: "Creature — Eldrazi Werewolf", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18146::RULES.keywords, deck_limit: authored::card_18146::RULES.deck_limit }, effect: authored::card_18146::RULES.checked_effect(), triggers: authored::card_18146::RULES.triggers, activated: authored::card_18146::RULES.activated, enters: authored::card_18146::RULES.enters, entry: authored::card_18146::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18146::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mercurial Geists", oracle_id: Some("1f6bff6c-a2f0-4ed7-8169-acb4d31a7187"), mana_cost: "{2}{U}{R}", type_line: "Creature — Spirit", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18147::RULES.keywords, deck_limit: authored::card_18147::RULES.deck_limit }, effect: authored::card_18147::RULES.checked_effect(), triggers: authored::card_18147::RULES.triggers, activated: authored::card_18147::RULES.activated, enters: authored::card_18147::RULES.enters, entry: authored::card_18147::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_18147::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mournwillow", oracle_id: Some("742f6478-7c9e-43a4-81c1-09383fe65dad"), mana_cost: "{1}{B}{G}", type_line: "Creature — Plant Skeleton", oracle_keywords: &["Delirium", "Haste"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18148::RULES.keywords, deck_limit: authored::card_18148::RULES.deck_limit }, effect: authored::card_18148::RULES.checked_effect(), triggers: authored::card_18148::RULES.triggers, activated: authored::card_18148::RULES.activated, enters: authored::card_18148::RULES.enters, entry: authored::card_18148::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 1 }, rules: &authored::card_18148::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Noose Constrictor", oracle_id: Some("fb1d521f-cb64-4b87-b3f4-a74e91a60349"), mana_cost: "{1}{G}", type_line: "Creature — Snake", oracle_keywords: &["Reach"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18149::RULES.keywords, deck_limit: authored::card_18149::RULES.deck_limit }, effect: authored::card_18149::RULES.checked_effect(), triggers: authored::card_18149::RULES.triggers, activated: authored::card_18149::RULES.activated, enters: authored::card_18149::RULES.enters, entry: authored::card_18149::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_18149::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Permeating Mass", oracle_id: Some("5e719329-612e-4ad5-ac95-6eb5328738ab"), mana_cost: "{G}", type_line: "Creature — Spirit", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18150::RULES.keywords, deck_limit: authored::card_18150::RULES.deck_limit }, effect: authored::card_18150::RULES.checked_effect(), triggers: authored::card_18150::RULES.triggers, activated: authored::card_18150::RULES.activated, enters: authored::card_18150::RULES.enters, entry: authored::card_18150::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_18150::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ride Down", oracle_id: Some("9d136448-7331-4a61-b2ad-cfeb23dfa464"), mana_cost: "{R}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18151::RULES.keywords, deck_limit: authored::card_18151::RULES.deck_limit }, effect: authored::card_18151::RULES.checked_effect(), triggers: authored::card_18151::RULES.triggers, activated: authored::card_18151::RULES.activated, enters: authored::card_18151::RULES.enters, entry: authored::card_18151::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_18151::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shrill Howler", oracle_id: Some("30c3f88f-11d3-4b5f-8936-bab1c65bd693"), mana_cost: "{2}{G}", type_line: "Creature — Werewolf Horror", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18152::RULES.keywords, deck_limit: authored::card_18152::RULES.deck_limit }, effect: authored::card_18152::RULES.checked_effect(), triggers: authored::card_18152::RULES.triggers, activated: authored::card_18152::RULES.activated, enters: authored::card_18152::RULES.enters, entry: authored::card_18152::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_18152::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Howling Chorus", oracle_id: None, mana_cost: "", type_line: "Creature — Eldrazi Werewolf", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18153::RULES.keywords, deck_limit: authored::card_18153::RULES.deck_limit }, effect: authored::card_18153::RULES.checked_effect(), triggers: authored::card_18153::RULES.triggers, activated: authored::card_18153::RULES.activated, enters: authored::card_18153::RULES.enters, entry: authored::card_18153::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18153::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Somberwald Stag", oracle_id: Some("b1b67851-23d3-4799-ab29-15bce7bb2c39"), mana_cost: "{3}{G}{G}", type_line: "Creature — Elk", oracle_keywords: &["Fight"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18154::RULES.keywords, deck_limit: authored::card_18154::RULES.deck_limit }, effect: authored::card_18154::RULES.checked_effect(), triggers: authored::card_18154::RULES.triggers, activated: authored::card_18154::RULES.activated, enters: authored::card_18154::RULES.enters, entry: authored::card_18154::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 3 }, rules: &authored::card_18154::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spirit of the Hunt", oracle_id: Some("3a81a3a6-4940-4d69-94c1-d431023b275c"), mana_cost: "{1}{G}{G}", type_line: "Creature — Wolf Spirit", oracle_keywords: &["Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18155::RULES.keywords, deck_limit: authored::card_18155::RULES.deck_limit }, effect: authored::card_18155::RULES.checked_effect(), triggers: authored::card_18155::RULES.triggers, activated: authored::card_18155::RULES.activated, enters: authored::card_18155::RULES.enters, entry: authored::card_18155::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 1 }, rules: &authored::card_18155::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tamiyo, Field Researcher", oracle_id: Some("9cf99129-f51a-4418-a8cc-8ca2992b17fa"), mana_cost: "{1}{G}{W}{U}", type_line: "Legendary Planeswalker — Tamiyo", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18156::RULES.keywords, deck_limit: authored::card_18156::RULES.deck_limit }, effect: authored::card_18156::RULES.checked_effect(), triggers: authored::card_18156::RULES.triggers, activated: authored::card_18156::RULES.activated, enters: authored::card_18156::RULES.enters, entry: authored::card_18156::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [1, 1, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_18156::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tangleclaw Werewolf", oracle_id: Some("280d5601-802c-4607-9655-75cc83248210"), mana_cost: "{2}{G}{G}", type_line: "Creature — Werewolf Horror", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18157::RULES.keywords, deck_limit: authored::card_18157::RULES.deck_limit }, effect: authored::card_18157::RULES.checked_effect(), triggers: authored::card_18157::RULES.triggers, activated: authored::card_18157::RULES.activated, enters: authored::card_18157::RULES.enters, entry: authored::card_18157::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 2 }, rules: &authored::card_18157::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fibrous Entangler", oracle_id: None, mana_cost: "", type_line: "Creature — Eldrazi Werewolf", oracle_keywords: &["Vigilance"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18158::RULES.keywords, deck_limit: authored::card_18158::RULES.deck_limit }, effect: authored::card_18158::RULES.checked_effect(), triggers: authored::card_18158::RULES.triggers, activated: authored::card_18158::RULES.activated, enters: authored::card_18158::RULES.enters, entry: authored::card_18158::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18158::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ulrich of the Krallenhorde", oracle_id: Some("0d397c05-a680-4274-972f-6a5f778b5133"), mana_cost: "{3}{R}{G}", type_line: "Legendary Creature — Human Werewolf", oracle_keywords: &["Transform"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18159::RULES.keywords, deck_limit: authored::card_18159::RULES.deck_limit }, effect: authored::card_18159::RULES.checked_effect(), triggers: authored::card_18159::RULES.triggers, activated: authored::card_18159::RULES.activated, enters: authored::card_18159::RULES.enters, entry: authored::card_18159::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 3 }, rules: &authored::card_18159::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ulrich, Uncontested Alpha", oracle_id: None, mana_cost: "", type_line: "Legendary Creature — Werewolf", oracle_keywords: &["Transform", "Fight"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18160::RULES.keywords, deck_limit: authored::card_18160::RULES.deck_limit }, effect: authored::card_18160::RULES.checked_effect(), triggers: authored::card_18160::RULES.triggers, activated: authored::card_18160::RULES.activated, enters: authored::card_18160::RULES.enters, entry: authored::card_18160::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18160::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ulvenwald Observer", oracle_id: Some("dff3cfff-69f9-4afd-af28-b75504d30ffa"), mana_cost: "{4}{G}{G}", type_line: "Creature — Treefolk", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18161::RULES.keywords, deck_limit: authored::card_18161::RULES.deck_limit }, effect: authored::card_18161::RULES.checked_effect(), triggers: authored::card_18161::RULES.triggers, activated: authored::card_18161::RULES.activated, enters: authored::card_18161::RULES.enters, entry: authored::card_18161::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 4 }, rules: &authored::card_18161::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Brisela, Voice of Nightmares", oracle_id: Some("b23587e0-9fb7-492e-8bb4-f218e8e4ce6c"), mana_cost: "", type_line: "Legendary Creature — Eldrazi Angel", oracle_keywords: &["Flying", "Lifelink", "Vigilance", "First strike"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18162::RULES.keywords, deck_limit: authored::card_18162::RULES.deck_limit }, effect: authored::card_18162::RULES.checked_effect(), triggers: authored::card_18162::RULES.triggers, activated: authored::card_18162::RULES.activated, enters: authored::card_18162::RULES.enters, entry: authored::card_18162::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18162::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hanweir, the Writhing Township", oracle_id: Some("f4905c40-003e-4992-b8d7-3f07ba09c686"), mana_cost: "", type_line: "Legendary Creature — Eldrazi Ooze", oracle_keywords: &["Haste", "Trample"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18163::RULES.keywords, deck_limit: authored::card_18163::RULES.deck_limit }, effect: authored::card_18163::RULES.checked_effect(), triggers: authored::card_18163::RULES.triggers, activated: authored::card_18163::RULES.activated, enters: authored::card_18163::RULES.enters, entry: authored::card_18163::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18163::RULES },
];
}
pub use cards::ENTRIES;
