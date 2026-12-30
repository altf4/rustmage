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
pub(super) mod card_0031 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/abigale_eloquent_first_year.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0059 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/adept_watershaper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0117 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/ajani_outland_chaperone.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0188 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/appeal_to_eirdu.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0195 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/aquitect_s_defenses.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0242 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/ashling_s_command.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0243 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/ashling_rekindled_ashling_rimebound.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_0248 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/assert_perfection.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0264 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/auntie_s_sentence.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0269 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/aurora_awakener.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0323 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/barbed_bloodletter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0329 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/bark_of_doran.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0412 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/bile_vial_boggart.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0428 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/bitterbloom_bearer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0448 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/blight_rot.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0449 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/blighted_blackthorn.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0452 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/blood_crypt.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0458 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/bloodline_bidding.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0463 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/bloom_tender.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0470 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/blossombind.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0471 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/blossoming_defense.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0476 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/boggart_cursecrafter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0477 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/boggart_mischief.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0478 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/boggart_prankster.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0479 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/bogslither_s_embrace.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0485 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/boldwyr_aggressor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0496 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/boneclub_berserker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0514 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/boulder_dash.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0523 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/brambleback_brute.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0535 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/bre_of_clan_stoutarm.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0551 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/brigid_s_command.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0552 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/brigid_clachan_s_heart_brigid_doun_s_mind.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_0557 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/bristlebane_battler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0558 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/bristlebane_outrider.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0586 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/burdened_stoneback.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0592 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/burning_curiosity.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0681 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/catharsis.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0696 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/celestial_reunion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0707 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/champion_of_the_clachan.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0708 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/champion_of_the_path.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0709 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/champion_of_the_weird.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0710 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/champions_of_the_perfect.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0711 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/champions_of_the_shoal.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0718 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/changeling_wayfinder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0720 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/chaos_spewer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0739 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/chitinous_graspling.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0744 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/chomping_changeling.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0749 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/chronicle_of_victory.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0752 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/cinder_strike.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0757 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/clachan_festival.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0795 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/collective_inferno.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0884 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/creakwood_safewright.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0888 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/crib_swap.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0894 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/crossroads_watcher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0930 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/curious_colossus.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0971 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/darkness_descends.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0978 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/dawn_s_light_archer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0980 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/dawn_blessed_pennant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0981 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/dawnhand_dissident.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0982 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/dawnhand_eulogist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1012 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/deceit.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1021 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/deepchannel_duelist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1025 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/deepway_navigator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1098 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/disruptor_of_currents.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1136 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/doran_besieged_by_time.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1138 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/dose_of_dawnglow.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1179 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/dream_harvest.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1180 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/dream_seizer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1202 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/dundoolin_weaver.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1253 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/eclipsed_boggart.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1254 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/eclipsed_elf.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1255 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/eclipsed_flamekin.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1256 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/eclipsed_kithkin.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1257 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/eclipsed_merrow.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1258 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/eclipsed_realms.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1273 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/eirdu_carrier_of_dawn_isilu_carrier_of_twilight.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_1275 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/elder_auntie.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1322 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/emptiness.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1328 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/encumbered_reejerey.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1330 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/end_blaze_epiphany.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1343 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/enraged_flamecaster.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1386 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/evershrike_s_gift.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1408 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/explosive_prodigy.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1481 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/feed_the_flames.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1483 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/feisty_spikeling.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1507 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/figure_of_fable.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1514 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/firdoch_core.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1541 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/flame_chain_mauler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1542 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/flamebraider.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1545 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/flamekin_gildweaver.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1547 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/flaring_cinder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1560 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/flitterwing_nuisance.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1561 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/flock_impostor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1590 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/foraging_wickermaw.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1599 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/formidable_speaker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1667 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/gallant_fowlknight.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1679 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/gangly_stompling.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1699 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/gathering_stone.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1742 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/giantfall.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1753 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/gilt_leaf_s_embrace.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1765 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/glamer_gifter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1766 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/glamermite.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1774 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/glen_elendra_guardian.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1775 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/glen_elendra_s_answer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1784 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/glister_bairn.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1786 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/gloom_ripper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1794 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/gnarlbark_elm.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1800 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/goatnap.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1822 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/goldmeadow_nomad.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1826 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/goliath_daydreamer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1854 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/gravelgill_scoundrel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1855 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/graveshifter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1863 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/great_forest_druid.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1883 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/gristle_glutton.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1892 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/grub_s_command.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1893 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/grub_storied_matriarch_grub_notorious_auntie.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_1914 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/gutsplitter_gang.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1931 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/hallowed_fountain.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1950 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/harmonized_crescendo.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1992 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/heirloom_auntie.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2024 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/hexing_squelcher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2038 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/high_perfect_morcant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2083 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/hovel_hurler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2137 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/illusion_spinners.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2148 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/impolite_entrance.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2234 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/iron_shield_elf.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2334 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/keep_out.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2355 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/kinbinding.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2356 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/kindle_the_inner_flame.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2364 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/kinsbaile_aspirant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2365 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/kinscaer_sentry.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2369 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/kirol_attentive_first_year.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2376 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/kithkeeper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2421 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/kulrath_mystic.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2422 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/kulrath_zealot.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2451 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/lasting_tarfire.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2457 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/lavaleaper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2511 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/liminal_hold.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2529 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/lluwen_imperfect_naturalist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2533 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/loch_mare.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2537 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/lofty_dreams.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2579 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/luminollusk.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2594 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/lys_alana_dignitary.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2595 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/lys_alana_informant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2653 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/maralen_fae_ascendant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2693 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/meanders_guide.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2705 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/meek_attack.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2726 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/merrow_skyswimmer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2749 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/midnight_tilling.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2785 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/mirrorform.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2786 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/mirrormind_crown.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2789 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/mischievous_sneakling.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2795 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/mistmeadow_council.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2841 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/moon_vigil_adherents.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2842 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/moonglove_extractor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2843 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/moonlit_lamenter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2846 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/moonshadow.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2851 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/morcant_s_eyes.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2852 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/morcant_s_loyalist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2854 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/morningtide_s_light.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2855 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/mornsong_aria.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2871 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/mudbutton_cursetosser.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2886 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/mutable_explorer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2904 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/nameless_inversion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2939 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/nightmare_sower.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2957 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/noggle_robber.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2958 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/noggle_the_mind.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3000 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/oko_lorwyn_liege_oko_shadowmoor_scion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_3017 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/omni_changeling.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3067 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/overgrown_tomb.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3126 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/perfect_intimidation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3134 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/personify.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3139 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/pestered_wellguard.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3176 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/pitiless_fists.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3229 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/prideful_feastling.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3239 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/prismabasher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3242 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/prismatic_undercurrents.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3263 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/protective_response.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3273 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/puca_s_eye.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3279 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/pummeler_for_hire.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3297 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/pyrrhic_strike.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3346 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/raiding_schemes.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3414 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/reaping_willow.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3422 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/reckless_ransacking.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3454 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/reluctant_dounguard.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3472 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/requiting_hex.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3499 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/retched_wretch.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3516 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/rhys_the_evermore.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3526 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/rime_chill.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3527 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/rimefire_torque.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3529 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/rimekin_recluse.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3552 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/riverguard_s_reflexes.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3583 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/rooftop_percher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3617 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/run_away_together.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3645 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/safewright_cavalry.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3670 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/sanar_innovative_first_year.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3688 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/sapling_nursery.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3711 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/scarblade_scout.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3712 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/scarblade_s_malice.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3744 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/scuzzback_scrounger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3747 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/sear.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3783 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/selfless_safewright.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3805 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/shadow_urchin.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3831 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/shimmercreep.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3832 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/shimmerwilds_growth.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3833 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/shinestriker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3844 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/shore_lurker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3872 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/silvergill_mentor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3873 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/silvergill_peddler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3888 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/sizzling_changeling.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3932 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/slumbering_walker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3973 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/soul_immolation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3977 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/soulbright_seeker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3982 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/sourbread_auntie.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4006 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/spell_snare.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4046 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/spinerock_tyrant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4052 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/spiral_into_solitude.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4074 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/springleaf_drum.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4075 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/spry_and_mighty.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4079 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/squawkroaster.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4088 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/stalactite_dagger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4124 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/steam_vents.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4140 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/sting_slinger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4156 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/stoic_grove_guide.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4183 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/stratosoarer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4212 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/summit_sentinel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4233 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/sun_dappled_celebrant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4237 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/sunderflock.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4270 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/surly_farrier.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4289 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/swat_away.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4298 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/sygg_s_command.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4299 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/sygg_wanderwine_wisdom_sygg_wanderbrine_shield.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_4328 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/tam_mindful_first_year.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4336 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/tanufel_rimespeaker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4343 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/taster_of_wares.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4361 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/temple_garden.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4372 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/temporal_cleansing.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4379 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/tend_the_sprigs.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4532 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/thirst_for_identity.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4550 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/thoughtweft_charge.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4551 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/thoughtweft_imbuer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4552 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/thoughtweft_lieutenant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4603 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/timid_shieldbearer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4678 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/tributary_vaulter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4696 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/trystan_s_command.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4697 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/trystan_callous_cultivator_trystan_penitent_culler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_4714 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/tweeze.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4715 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/twilight_diviner.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4720 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/twinflame_travelers.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4755 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/unbury.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4777 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/unexpected_assistance.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4781 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/unforgiving_aim.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4809 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/unwelcome_sprite.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4882 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/vibrance.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4900 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/vinebred_brawler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4910 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/virulent_emissary.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4936 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/voracious_tome_skimmer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4963 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/wanderbrine_preacher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4964 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/wanderbrine_trapper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4967 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/wanderwine_distracter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4968 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/wanderwine_farewell.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4983 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/warren_torchmaster.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4988 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/wary_farmer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5061 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/wild_unraveling.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5068 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/wildvine_pummeler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5081 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/winnowing.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5094 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/wistfulness.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5473 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/oko_shadowmoor_scion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5495 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/brigid_doun_s_mind.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5496 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/ashling_rimebound.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5497 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/trystan_penitent_culler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5498 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/isilu_carrier_of_twilight.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5499 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/sygg_wanderbrine_shield.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5500 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/grub_notorious_auntie.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5501 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ecl/lluwen_worm_token.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
}
#[rustfmt::skip]
pub static ENTRIES: [CatalogueEntry; 275] = [
CatalogueEntry { definition: Definition { info: CardInfo { name: "Abigale, Eloquent First-Year", oracle_id: Some("48a773d0-c433-4463-b50f-b6d4604a042c"), mana_cost: "{W/B}{W/B}", type_line: "Legendary Creature — Bird Bard", oracle_keywords: &["Flying", "Lifelink", "First strike"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_0031::RULES.keywords, deck_limit: authored::card_0031::RULES.deck_limit }, effect: authored::card_0031::RULES.checked_effect(), triggers: authored::card_0031::RULES.triggers, activated: authored::card_0031::RULES.activated, enters: authored::card_0031::RULES.enters, entry: authored::card_0031::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 0 }, rules: &authored::card_0031::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Adept Watershaper", oracle_id: Some("602cce3e-7033-47d6-aec1-d755f234f270"), mana_cost: "{2}{W}", type_line: "Creature — Merfolk Cleric", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0059::RULES.keywords, deck_limit: authored::card_0059::RULES.deck_limit }, effect: authored::card_0059::RULES.checked_effect(), triggers: authored::card_0059::RULES.triggers, activated: authored::card_0059::RULES.activated, enters: authored::card_0059::RULES.enters, entry: authored::card_0059::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_0059::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ajani, Outland Chaperone", oracle_id: Some("3ba809ce-3556-415c-9fcc-291cb10a43cd"), mana_cost: "{1}{W}{W}", type_line: "Legendary Planeswalker — Ajani", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_0117::RULES.keywords, deck_limit: authored::card_0117::RULES.deck_limit }, effect: authored::card_0117::RULES.checked_effect(), triggers: authored::card_0117::RULES.triggers, activated: authored::card_0117::RULES.activated, enters: authored::card_0117::RULES.enters, entry: authored::card_0117::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_0117::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Appeal to Eirdu", oracle_id: Some("cea09261-41a2-43e5-bf43-c4097e6615c6"), mana_cost: "{3}{W}", type_line: "Instant", oracle_keywords: &["Convoke"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0188::RULES.keywords, deck_limit: authored::card_0188::RULES.deck_limit }, effect: authored::card_0188::RULES.checked_effect(), triggers: authored::card_0188::RULES.triggers, activated: authored::card_0188::RULES.activated, enters: authored::card_0188::RULES.enters, entry: authored::card_0188::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_0188::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aquitect's Defenses", oracle_id: Some("b9dee727-8ad8-42e0-93c6-5ef91d3f7309"), mana_cost: "{1}{U}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant", "Flash"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0195::RULES.keywords, deck_limit: authored::card_0195::RULES.deck_limit }, effect: authored::card_0195::RULES.checked_effect(), triggers: authored::card_0195::RULES.triggers, activated: authored::card_0195::RULES.activated, enters: authored::card_0195::RULES.enters, entry: authored::card_0195::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_0195::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ashling's Command", oracle_id: Some("9651d197-a408-4665-a292-58d5471f4ffc"), mana_cost: "{3}{U}{R}", type_line: "Kindred Instant — Elemental", oracle_keywords: &["Treasure"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0242::RULES.keywords, deck_limit: authored::card_0242::RULES.deck_limit }, effect: authored::card_0242::RULES.checked_effect(), triggers: authored::card_0242::RULES.triggers, activated: authored::card_0242::RULES.activated, enters: authored::card_0242::RULES.enters, entry: authored::card_0242::RULES.entry, kind: 136, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_0242::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ashling, Rekindled", oracle_id: Some("31fc5d8b-94bc-4688-8a84-f15800e717a8"), mana_cost: "{1}{R}", type_line: "Legendary Creature — Elemental Sorcerer", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_0243::RULES.keywords, deck_limit: authored::card_0243::RULES.deck_limit }, effect: authored::card_0243::RULES.checked_effect(), triggers: authored::card_0243::RULES.triggers, activated: authored::card_0243::RULES.activated, enters: authored::card_0243::RULES.enters, entry: authored::card_0243::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_0243::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Assert Perfection", oracle_id: Some("ecf574a5-6410-466d-a726-732134f904b2"), mana_cost: "{1}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0248::RULES.keywords, deck_limit: authored::card_0248::RULES.deck_limit }, effect: authored::card_0248::RULES.checked_effect(), triggers: authored::card_0248::RULES.triggers, activated: authored::card_0248::RULES.activated, enters: authored::card_0248::RULES.enters, entry: authored::card_0248::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_0248::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Auntie's Sentence", oracle_id: Some("406e6db7-6e31-44b9-a793-57ee10688f71"), mana_cost: "{1}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0264::RULES.keywords, deck_limit: authored::card_0264::RULES.deck_limit }, effect: authored::card_0264::RULES.checked_effect(), triggers: authored::card_0264::RULES.triggers, activated: authored::card_0264::RULES.activated, enters: authored::card_0264::RULES.enters, entry: authored::card_0264::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_0264::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aurora Awakener", oracle_id: Some("cf9d13e2-bdcc-4c66-95ad-654ef795dbd3"), mana_cost: "{6}{G}", type_line: "Creature — Giant Druid", oracle_keywords: &["Trample", "Vivid"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0269::RULES.keywords, deck_limit: authored::card_0269::RULES.deck_limit }, effect: authored::card_0269::RULES.checked_effect(), triggers: authored::card_0269::RULES.triggers, activated: authored::card_0269::RULES.activated, enters: authored::card_0269::RULES.enters, entry: authored::card_0269::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 6 }, rules: &authored::card_0269::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Barbed Bloodletter", oracle_id: Some("15febce7-8320-4591-9535-ef11c8adecc2"), mana_cost: "{1}{B}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip", "Flash"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0323::RULES.keywords, deck_limit: authored::card_0323::RULES.deck_limit }, effect: authored::card_0323::RULES.checked_effect(), triggers: authored::card_0323::RULES.triggers, activated: authored::card_0323::RULES.activated, enters: authored::card_0323::RULES.enters, entry: authored::card_0323::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_0323::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bark of Doran", oracle_id: Some("db3ba239-2239-4e9d-ad70-cff32ed24578"), mana_cost: "{1}{W}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0329::RULES.keywords, deck_limit: authored::card_0329::RULES.deck_limit }, effect: authored::card_0329::RULES.checked_effect(), triggers: authored::card_0329::RULES.triggers, activated: authored::card_0329::RULES.activated, enters: authored::card_0329::RULES.enters, entry: authored::card_0329::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_0329::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bile-Vial Boggart", oracle_id: Some("5a651557-ce08-46ba-aecd-0e4fbfdef3c0"), mana_cost: "{B}", type_line: "Creature — Goblin Assassin", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0412::RULES.keywords, deck_limit: authored::card_0412::RULES.deck_limit }, effect: authored::card_0412::RULES.checked_effect(), triggers: authored::card_0412::RULES.triggers, activated: authored::card_0412::RULES.activated, enters: authored::card_0412::RULES.enters, entry: authored::card_0412::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_0412::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bitterbloom Bearer", oracle_id: Some("5effb651-f9e0-4c14-8192-bd0e132b8d5d"), mana_cost: "{B}{B}", type_line: "Creature — Faerie Rogue", oracle_keywords: &["Flying", "Flash"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0428::RULES.keywords, deck_limit: authored::card_0428::RULES.deck_limit }, effect: authored::card_0428::RULES.checked_effect(), triggers: authored::card_0428::RULES.triggers, activated: authored::card_0428::RULES.activated, enters: authored::card_0428::RULES.enters, entry: authored::card_0428::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 0 }, rules: &authored::card_0428::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Blight Rot", oracle_id: Some("cf5b1cf9-dcd3-44d1-b8b2-338651ebb2a1"), mana_cost: "{2}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0448::RULES.keywords, deck_limit: authored::card_0448::RULES.deck_limit }, effect: authored::card_0448::RULES.checked_effect(), triggers: authored::card_0448::RULES.triggers, activated: authored::card_0448::RULES.activated, enters: authored::card_0448::RULES.enters, entry: authored::card_0448::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_0448::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Blighted Blackthorn", oracle_id: Some("a294968e-9a7f-4d66-bde0-e775ae5f8197"), mana_cost: "{4}{B}", type_line: "Creature — Treefolk Warlock", oracle_keywords: &["Blight"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0449::RULES.keywords, deck_limit: authored::card_0449::RULES.deck_limit }, effect: authored::card_0449::RULES.checked_effect(), triggers: authored::card_0449::RULES.triggers, activated: authored::card_0449::RULES.activated, enters: authored::card_0449::RULES.enters, entry: authored::card_0449::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_0449::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Blood Crypt", oracle_id: Some("43985bbc-a0f6-4812-984e-392bc8562633"), mana_cost: "", type_line: "Land — Swamp Mountain", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0452::RULES.keywords, deck_limit: authored::card_0452::RULES.deck_limit }, effect: authored::card_0452::RULES.checked_effect(), triggers: authored::card_0452::RULES.triggers, activated: authored::card_0452::RULES.activated, enters: authored::card_0452::RULES.enters, entry: authored::card_0452::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_0452::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bloodline Bidding", oracle_id: Some("bdb9e933-f679-4930-b669-0d123db09d16"), mana_cost: "{6}{B}{B}", type_line: "Sorcery", oracle_keywords: &["Convoke"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0458::RULES.keywords, deck_limit: authored::card_0458::RULES.deck_limit }, effect: authored::card_0458::RULES.checked_effect(), triggers: authored::card_0458::RULES.triggers, activated: authored::card_0458::RULES.activated, enters: authored::card_0458::RULES.enters, entry: authored::card_0458::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 6 }, rules: &authored::card_0458::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bloom Tender", oracle_id: Some("0c23fefe-9891-4dd8-9bb1-eebdb3274e31"), mana_cost: "{1}{G}", type_line: "Creature — Elf Druid", oracle_keywords: &["Vivid"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0463::RULES.keywords, deck_limit: authored::card_0463::RULES.deck_limit }, effect: authored::card_0463::RULES.checked_effect(), triggers: authored::card_0463::RULES.triggers, activated: authored::card_0463::RULES.activated, enters: authored::card_0463::RULES.enters, entry: authored::card_0463::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_0463::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Blossombind", oracle_id: Some("0ecb35b3-5bd1-4467-a4a3-ce468023ced2"), mana_cost: "{1}{U}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0470::RULES.keywords, deck_limit: authored::card_0470::RULES.deck_limit }, effect: authored::card_0470::RULES.checked_effect(), triggers: authored::card_0470::RULES.triggers, activated: authored::card_0470::RULES.activated, enters: authored::card_0470::RULES.enters, entry: authored::card_0470::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_0470::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Blossoming Defense", oracle_id: Some("5a851367-1c4a-4cc9-a9c3-3d2775986b4c"), mana_cost: "{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0471::RULES.keywords, deck_limit: authored::card_0471::RULES.deck_limit }, effect: authored::card_0471::RULES.checked_effect(), triggers: authored::card_0471::RULES.triggers, activated: authored::card_0471::RULES.activated, enters: authored::card_0471::RULES.enters, entry: authored::card_0471::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_0471::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Boggart Cursecrafter", oracle_id: Some("5d58aefe-a3df-4e0a-b679-b967cd5fd2c6"), mana_cost: "{B}{R}", type_line: "Creature — Goblin Warlock", oracle_keywords: &["Deathtouch"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0476::RULES.keywords, deck_limit: authored::card_0476::RULES.deck_limit }, effect: authored::card_0476::RULES.checked_effect(), triggers: authored::card_0476::RULES.triggers, activated: authored::card_0476::RULES.activated, enters: authored::card_0476::RULES.enters, entry: authored::card_0476::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 0 }, rules: &authored::card_0476::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Boggart Mischief", oracle_id: Some("ac65ed8c-abe8-4044-9ce5-70b1370d0e19"), mana_cost: "{2}{B}", type_line: "Kindred Enchantment — Goblin", oracle_keywords: &["Blight"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0477::RULES.keywords, deck_limit: authored::card_0477::RULES.deck_limit }, effect: authored::card_0477::RULES.checked_effect(), triggers: authored::card_0477::RULES.triggers, activated: authored::card_0477::RULES.activated, enters: authored::card_0477::RULES.enters, entry: authored::card_0477::RULES.entry, kind: 160, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_0477::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Boggart Prankster", oracle_id: Some("1bcac664-835a-4474-8ca4-263801bde08e"), mana_cost: "{1}{B}", type_line: "Creature — Goblin Warrior", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0478::RULES.keywords, deck_limit: authored::card_0478::RULES.deck_limit }, effect: authored::card_0478::RULES.checked_effect(), triggers: authored::card_0478::RULES.triggers, activated: authored::card_0478::RULES.activated, enters: authored::card_0478::RULES.enters, entry: authored::card_0478::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_0478::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bogslither's Embrace", oracle_id: Some("21695c70-f746-4d77-b6d3-e2713a5c929e"), mana_cost: "{1}{B}", type_line: "Sorcery", oracle_keywords: &["Blight"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0479::RULES.keywords, deck_limit: authored::card_0479::RULES.deck_limit }, effect: authored::card_0479::RULES.checked_effect(), triggers: authored::card_0479::RULES.triggers, activated: authored::card_0479::RULES.activated, enters: authored::card_0479::RULES.enters, entry: authored::card_0479::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_0479::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Boldwyr Aggressor", oracle_id: Some("ab32c671-7686-435b-a987-14a08f6790eb"), mana_cost: "{3}{R}{R}", type_line: "Creature — Giant Warrior", oracle_keywords: &["Double strike"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0485::RULES.keywords, deck_limit: authored::card_0485::RULES.deck_limit }, effect: authored::card_0485::RULES.checked_effect(), triggers: authored::card_0485::RULES.triggers, activated: authored::card_0485::RULES.activated, enters: authored::card_0485::RULES.enters, entry: authored::card_0485::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_0485::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Boneclub Berserker", oracle_id: Some("a08f69f9-de48-46d6-8b75-31886159cf45"), mana_cost: "{3}{R}", type_line: "Creature — Goblin Berserker", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0496::RULES.keywords, deck_limit: authored::card_0496::RULES.deck_limit }, effect: authored::card_0496::RULES.checked_effect(), triggers: authored::card_0496::RULES.triggers, activated: authored::card_0496::RULES.activated, enters: authored::card_0496::RULES.enters, entry: authored::card_0496::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_0496::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Boulder Dash", oracle_id: Some("30a9ad0e-1b23-41ce-bacc-3b27f78ef628"), mana_cost: "{1}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0514::RULES.keywords, deck_limit: authored::card_0514::RULES.deck_limit }, effect: authored::card_0514::RULES.checked_effect(), triggers: authored::card_0514::RULES.triggers, activated: authored::card_0514::RULES.activated, enters: authored::card_0514::RULES.enters, entry: authored::card_0514::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_0514::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Brambleback Brute", oracle_id: Some("eb25920a-3162-4838-b092-09cbd43332fd"), mana_cost: "{2}{R}", type_line: "Creature — Giant Warrior", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0523::RULES.keywords, deck_limit: authored::card_0523::RULES.deck_limit }, effect: authored::card_0523::RULES.checked_effect(), triggers: authored::card_0523::RULES.triggers, activated: authored::card_0523::RULES.activated, enters: authored::card_0523::RULES.enters, entry: authored::card_0523::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_0523::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bre of Clan Stoutarm", oracle_id: Some("59384481-3ca0-49dd-b94f-d3680b336f1e"), mana_cost: "{2}{R}{W}", type_line: "Legendary Creature — Giant Warrior", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_0535::RULES.keywords, deck_limit: authored::card_0535::RULES.deck_limit }, effect: authored::card_0535::RULES.checked_effect(), triggers: authored::card_0535::RULES.triggers, activated: authored::card_0535::RULES.activated, enters: authored::card_0535::RULES.enters, entry: authored::card_0535::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_0535::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Brigid's Command", oracle_id: Some("6487fc1b-5c83-4d09-94d3-175725bcb922"), mana_cost: "{1}{G}{W}", type_line: "Kindred Sorcery — Kithkin", oracle_keywords: &["Fight"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0551::RULES.keywords, deck_limit: authored::card_0551::RULES.deck_limit }, effect: authored::card_0551::RULES.checked_effect(), triggers: authored::card_0551::RULES.triggers, activated: authored::card_0551::RULES.activated, enters: authored::card_0551::RULES.enters, entry: authored::card_0551::RULES.entry, kind: 132, basic: false, mana_color: None, colored: [1, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_0551::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Brigid, Clachan's Heart", oracle_id: Some("60fc89a1-cc6f-4a32-84c3-09abf7a4a1df"), mana_cost: "{2}{W}", type_line: "Legendary Creature — Kithkin Warrior", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_0552::RULES.keywords, deck_limit: authored::card_0552::RULES.deck_limit }, effect: authored::card_0552::RULES.checked_effect(), triggers: authored::card_0552::RULES.triggers, activated: authored::card_0552::RULES.activated, enters: authored::card_0552::RULES.enters, entry: authored::card_0552::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_0552::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bristlebane Battler", oracle_id: Some("592689f2-f17c-40d6-b880-431f4b6a6b0c"), mana_cost: "{1}{G}", type_line: "Creature — Kithkin Soldier", oracle_keywords: &["Trample", "Ward"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0557::RULES.keywords, deck_limit: authored::card_0557::RULES.deck_limit }, effect: authored::card_0557::RULES.checked_effect(), triggers: authored::card_0557::RULES.triggers, activated: authored::card_0557::RULES.activated, enters: authored::card_0557::RULES.enters, entry: authored::card_0557::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_0557::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bristlebane Outrider", oracle_id: Some("48f7217e-ae11-44bd-ac42-7c8d9dd5dc36"), mana_cost: "{3}{G}", type_line: "Creature — Kithkin Knight", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0558::RULES.keywords, deck_limit: authored::card_0558::RULES.deck_limit }, effect: authored::card_0558::RULES.checked_effect(), triggers: authored::card_0558::RULES.triggers, activated: authored::card_0558::RULES.activated, enters: authored::card_0558::RULES.enters, entry: authored::card_0558::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_0558::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Burdened Stoneback", oracle_id: Some("8a5e17a0-6f3c-49ed-b328-ed90a46ed6c5"), mana_cost: "{1}{W}", type_line: "Creature — Giant Warrior", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0586::RULES.keywords, deck_limit: authored::card_0586::RULES.deck_limit }, effect: authored::card_0586::RULES.checked_effect(), triggers: authored::card_0586::RULES.triggers, activated: authored::card_0586::RULES.activated, enters: authored::card_0586::RULES.enters, entry: authored::card_0586::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_0586::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Burning Curiosity", oracle_id: Some("7f420633-901d-47f9-ae0f-0f5b0ea8359c"), mana_cost: "{2}{R}", type_line: "Sorcery", oracle_keywords: &["Blight"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0592::RULES.keywords, deck_limit: authored::card_0592::RULES.deck_limit }, effect: authored::card_0592::RULES.checked_effect(), triggers: authored::card_0592::RULES.triggers, activated: authored::card_0592::RULES.activated, enters: authored::card_0592::RULES.enters, entry: authored::card_0592::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_0592::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Catharsis", oracle_id: Some("9e3303aa-2484-4832-86ac-f5ae290d02f1"), mana_cost: "{4}{R/W}{R/W}", type_line: "Creature — Elemental Incarnation", oracle_keywords: &["Evoke"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0681::RULES.keywords, deck_limit: authored::card_0681::RULES.deck_limit }, effect: authored::card_0681::RULES.checked_effect(), triggers: authored::card_0681::RULES.triggers, activated: authored::card_0681::RULES.activated, enters: authored::card_0681::RULES.enters, entry: authored::card_0681::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 4 }, rules: &authored::card_0681::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Celestial Reunion", oracle_id: Some("ba0a815c-1dfe-47c1-890f-496c670124f3"), mana_cost: "{X}{G}", type_line: "Sorcery", oracle_keywords: &["Behold"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0696::RULES.keywords, deck_limit: authored::card_0696::RULES.deck_limit }, effect: authored::card_0696::RULES.checked_effect(), triggers: authored::card_0696::RULES.triggers, activated: authored::card_0696::RULES.activated, enters: authored::card_0696::RULES.enters, entry: authored::card_0696::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_0696::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Champion of the Clachan", oracle_id: Some("4a220e0c-e463-4264-9a96-658cf842b82e"), mana_cost: "{3}{W}", type_line: "Creature — Kithkin Knight", oracle_keywords: &["Behold", "Flash"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0707::RULES.keywords, deck_limit: authored::card_0707::RULES.deck_limit }, effect: authored::card_0707::RULES.checked_effect(), triggers: authored::card_0707::RULES.triggers, activated: authored::card_0707::RULES.activated, enters: authored::card_0707::RULES.enters, entry: authored::card_0707::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_0707::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Champion of the Path", oracle_id: Some("b326ccd5-8ad2-441c-9d73-82ee6390dd36"), mana_cost: "{3}{R}", type_line: "Creature — Elemental Sorcerer", oracle_keywords: &["Behold"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0708::RULES.keywords, deck_limit: authored::card_0708::RULES.deck_limit }, effect: authored::card_0708::RULES.checked_effect(), triggers: authored::card_0708::RULES.triggers, activated: authored::card_0708::RULES.activated, enters: authored::card_0708::RULES.enters, entry: authored::card_0708::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_0708::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Champion of the Weird", oracle_id: Some("1726f9cd-6f18-4509-b95b-bca82ba795a4"), mana_cost: "{3}{B}", type_line: "Creature — Goblin Berserker", oracle_keywords: &["Blight", "Behold"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0709::RULES.keywords, deck_limit: authored::card_0709::RULES.deck_limit }, effect: authored::card_0709::RULES.checked_effect(), triggers: authored::card_0709::RULES.triggers, activated: authored::card_0709::RULES.activated, enters: authored::card_0709::RULES.enters, entry: authored::card_0709::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_0709::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Champions of the Perfect", oracle_id: Some("9cb7f23f-322d-4a87-b6c6-15b9d446aef3"), mana_cost: "{3}{G}", type_line: "Creature — Elf Warrior", oracle_keywords: &["Behold"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0710::RULES.keywords, deck_limit: authored::card_0710::RULES.deck_limit }, effect: authored::card_0710::RULES.checked_effect(), triggers: authored::card_0710::RULES.triggers, activated: authored::card_0710::RULES.activated, enters: authored::card_0710::RULES.enters, entry: authored::card_0710::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_0710::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Champions of the Shoal", oracle_id: Some("fc76ec95-f001-44df-89b2-b0f1b10c8e11"), mana_cost: "{3}{U}", type_line: "Creature — Merfolk Soldier", oracle_keywords: &["Behold"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0711::RULES.keywords, deck_limit: authored::card_0711::RULES.deck_limit }, effect: authored::card_0711::RULES.checked_effect(), triggers: authored::card_0711::RULES.triggers, activated: authored::card_0711::RULES.activated, enters: authored::card_0711::RULES.enters, entry: authored::card_0711::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_0711::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Changeling Wayfinder", oracle_id: Some("93409d98-93c8-4742-a635-2a4408e66c32"), mana_cost: "{3}", type_line: "Creature — Shapeshifter", oracle_keywords: &["Changeling"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0718::RULES.keywords, deck_limit: authored::card_0718::RULES.deck_limit }, effect: authored::card_0718::RULES.checked_effect(), triggers: authored::card_0718::RULES.triggers, activated: authored::card_0718::RULES.activated, enters: authored::card_0718::RULES.enters, entry: authored::card_0718::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_0718::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Chaos Spewer", oracle_id: Some("77217a66-4ba8-443f-b915-178cfcc233e1"), mana_cost: "{2}{B/R}", type_line: "Creature — Goblin Warlock", oracle_keywords: &["Blight"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0720::RULES.keywords, deck_limit: authored::card_0720::RULES.deck_limit }, effect: authored::card_0720::RULES.checked_effect(), triggers: authored::card_0720::RULES.triggers, activated: authored::card_0720::RULES.activated, enters: authored::card_0720::RULES.enters, entry: authored::card_0720::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_0720::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Chitinous Graspling", oracle_id: Some("930035c6-cde7-40ac-98ef-0840812037db"), mana_cost: "{3}{G/U}", type_line: "Creature — Shapeshifter", oracle_keywords: &["Reach", "Changeling"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0739::RULES.keywords, deck_limit: authored::card_0739::RULES.deck_limit }, effect: authored::card_0739::RULES.checked_effect(), triggers: authored::card_0739::RULES.triggers, activated: authored::card_0739::RULES.activated, enters: authored::card_0739::RULES.enters, entry: authored::card_0739::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_0739::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Chomping Changeling", oracle_id: Some("d740dbd9-8e90-4121-8d53-c6ddf5178d58"), mana_cost: "{2}{G}", type_line: "Creature — Shapeshifter", oracle_keywords: &["Changeling"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0744::RULES.keywords, deck_limit: authored::card_0744::RULES.deck_limit }, effect: authored::card_0744::RULES.checked_effect(), triggers: authored::card_0744::RULES.triggers, activated: authored::card_0744::RULES.activated, enters: authored::card_0744::RULES.enters, entry: authored::card_0744::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_0744::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Chronicle of Victory", oracle_id: Some("e949b362-4988-4482-ac51-c1049af9040c"), mana_cost: "{6}", type_line: "Legendary Artifact", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_0749::RULES.keywords, deck_limit: authored::card_0749::RULES.deck_limit }, effect: authored::card_0749::RULES.checked_effect(), triggers: authored::card_0749::RULES.triggers, activated: authored::card_0749::RULES.activated, enters: authored::card_0749::RULES.enters, entry: authored::card_0749::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 6 }, rules: &authored::card_0749::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cinder Strike", oracle_id: Some("54421e69-d79e-4c2e-8ce6-96994d168835"), mana_cost: "{R}", type_line: "Sorcery", oracle_keywords: &["Blight"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0752::RULES.keywords, deck_limit: authored::card_0752::RULES.deck_limit }, effect: authored::card_0752::RULES.checked_effect(), triggers: authored::card_0752::RULES.triggers, activated: authored::card_0752::RULES.activated, enters: authored::card_0752::RULES.enters, entry: authored::card_0752::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_0752::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Clachan Festival", oracle_id: Some("5396045d-744b-435e-8324-a1bfbb03449d"), mana_cost: "{2}{W}", type_line: "Kindred Enchantment — Kithkin", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0757::RULES.keywords, deck_limit: authored::card_0757::RULES.deck_limit }, effect: authored::card_0757::RULES.checked_effect(), triggers: authored::card_0757::RULES.triggers, activated: authored::card_0757::RULES.activated, enters: authored::card_0757::RULES.enters, entry: authored::card_0757::RULES.entry, kind: 160, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_0757::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Collective Inferno", oracle_id: Some("649e4969-71d4-434f-85b0-205ec2c6b24f"), mana_cost: "{3}{R}{R}", type_line: "Enchantment", oracle_keywords: &["Double", "Convoke"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0795::RULES.keywords, deck_limit: authored::card_0795::RULES.deck_limit }, effect: authored::card_0795::RULES.checked_effect(), triggers: authored::card_0795::RULES.triggers, activated: authored::card_0795::RULES.activated, enters: authored::card_0795::RULES.enters, entry: authored::card_0795::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_0795::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Creakwood Safewright", oracle_id: Some("f9b7bbea-ea20-400b-a5b7-4d6993d8777b"), mana_cost: "{1}{B}", type_line: "Creature — Elf Warrior", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0884::RULES.keywords, deck_limit: authored::card_0884::RULES.deck_limit }, effect: authored::card_0884::RULES.checked_effect(), triggers: authored::card_0884::RULES.triggers, activated: authored::card_0884::RULES.activated, enters: authored::card_0884::RULES.enters, entry: authored::card_0884::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_0884::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Crib Swap", oracle_id: Some("2987c385-011a-4032-a516-a46d1e9dc9e8"), mana_cost: "{2}{W}", type_line: "Kindred Instant — Shapeshifter", oracle_keywords: &["Changeling"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0888::RULES.keywords, deck_limit: authored::card_0888::RULES.deck_limit }, effect: authored::card_0888::RULES.checked_effect(), triggers: authored::card_0888::RULES.triggers, activated: authored::card_0888::RULES.activated, enters: authored::card_0888::RULES.enters, entry: authored::card_0888::RULES.entry, kind: 136, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_0888::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Crossroads Watcher", oracle_id: Some("ab5f8b8c-e3f7-4265-bbc6-814bbfd4693a"), mana_cost: "{2}{G}", type_line: "Creature — Kithkin Ranger", oracle_keywords: &["Trample"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0894::RULES.keywords, deck_limit: authored::card_0894::RULES.deck_limit }, effect: authored::card_0894::RULES.checked_effect(), triggers: authored::card_0894::RULES.triggers, activated: authored::card_0894::RULES.activated, enters: authored::card_0894::RULES.enters, entry: authored::card_0894::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_0894::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Curious Colossus", oracle_id: Some("c8de2e1b-f2fa-4b6a-a3c5-9811c7f5f051"), mana_cost: "{5}{W}{W}", type_line: "Creature — Giant Warrior", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0930::RULES.keywords, deck_limit: authored::card_0930::RULES.deck_limit }, effect: authored::card_0930::RULES.checked_effect(), triggers: authored::card_0930::RULES.triggers, activated: authored::card_0930::RULES.activated, enters: authored::card_0930::RULES.enters, entry: authored::card_0930::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_0930::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Darkness Descends", oracle_id: Some("a3435757-d049-4aaf-a2cb-897dd4940997"), mana_cost: "{2}{B}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0971::RULES.keywords, deck_limit: authored::card_0971::RULES.deck_limit }, effect: authored::card_0971::RULES.checked_effect(), triggers: authored::card_0971::RULES.triggers, activated: authored::card_0971::RULES.activated, enters: authored::card_0971::RULES.enters, entry: authored::card_0971::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 2 }, rules: &authored::card_0971::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dawn's Light Archer", oracle_id: Some("1f2d1de6-42e0-4f45-b43d-ce4980146469"), mana_cost: "{2}{G}", type_line: "Creature — Elf Archer", oracle_keywords: &["Reach", "Flash"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0978::RULES.keywords, deck_limit: authored::card_0978::RULES.deck_limit }, effect: authored::card_0978::RULES.checked_effect(), triggers: authored::card_0978::RULES.triggers, activated: authored::card_0978::RULES.activated, enters: authored::card_0978::RULES.enters, entry: authored::card_0978::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_0978::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dawn-Blessed Pennant", oracle_id: Some("311eef28-21e9-44fa-96df-d281f0a9ba34"), mana_cost: "{1}", type_line: "Artifact", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0980::RULES.keywords, deck_limit: authored::card_0980::RULES.deck_limit }, effect: authored::card_0980::RULES.checked_effect(), triggers: authored::card_0980::RULES.triggers, activated: authored::card_0980::RULES.activated, enters: authored::card_0980::RULES.enters, entry: authored::card_0980::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_0980::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dawnhand Dissident", oracle_id: Some("2cabf7a4-17af-45c7-b314-a84f5dc0d070"), mana_cost: "{B}", type_line: "Creature — Elf Warlock", oracle_keywords: &["Blight", "Surveil"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0981::RULES.keywords, deck_limit: authored::card_0981::RULES.deck_limit }, effect: authored::card_0981::RULES.checked_effect(), triggers: authored::card_0981::RULES.triggers, activated: authored::card_0981::RULES.activated, enters: authored::card_0981::RULES.enters, entry: authored::card_0981::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_0981::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dawnhand Eulogist", oracle_id: Some("57bbd80b-290f-461e-8dc6-26ba4d673fa9"), mana_cost: "{3}{B}", type_line: "Creature — Elf Warlock", oracle_keywords: &["Menace", "Mill"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0982::RULES.keywords, deck_limit: authored::card_0982::RULES.deck_limit }, effect: authored::card_0982::RULES.checked_effect(), triggers: authored::card_0982::RULES.triggers, activated: authored::card_0982::RULES.activated, enters: authored::card_0982::RULES.enters, entry: authored::card_0982::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_0982::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deceit", oracle_id: Some("d7dddeac-c6ed-4111-ba40-e2830c08d480"), mana_cost: "{4}{U/B}{U/B}", type_line: "Creature — Elemental Incarnation", oracle_keywords: &["Evoke"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1012::RULES.keywords, deck_limit: authored::card_1012::RULES.deck_limit }, effect: authored::card_1012::RULES.checked_effect(), triggers: authored::card_1012::RULES.triggers, activated: authored::card_1012::RULES.activated, enters: authored::card_1012::RULES.enters, entry: authored::card_1012::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 4 }, rules: &authored::card_1012::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deepchannel Duelist", oracle_id: Some("c892d28c-4a78-4a7f-b8d5-c3663b819c5e"), mana_cost: "{W}{U}", type_line: "Creature — Merfolk Soldier", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1021::RULES.keywords, deck_limit: authored::card_1021::RULES.deck_limit }, effect: authored::card_1021::RULES.checked_effect(), triggers: authored::card_1021::RULES.triggers, activated: authored::card_1021::RULES.activated, enters: authored::card_1021::RULES.enters, entry: authored::card_1021::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_1021::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deepway Navigator", oracle_id: Some("812df594-75af-494f-be09-5f9633aca46a"), mana_cost: "{W}{U}", type_line: "Creature — Merfolk Wizard", oracle_keywords: &["Flash"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1025::RULES.keywords, deck_limit: authored::card_1025::RULES.deck_limit }, effect: authored::card_1025::RULES.checked_effect(), triggers: authored::card_1025::RULES.triggers, activated: authored::card_1025::RULES.activated, enters: authored::card_1025::RULES.enters, entry: authored::card_1025::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_1025::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Disruptor of Currents", oracle_id: Some("e76ae81f-729c-4def-ae83-6870a696cbe8"), mana_cost: "{3}{U}{U}", type_line: "Creature — Merfolk Wizard", oracle_keywords: &["Flash", "Convoke"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1098::RULES.keywords, deck_limit: authored::card_1098::RULES.deck_limit }, effect: authored::card_1098::RULES.checked_effect(), triggers: authored::card_1098::RULES.triggers, activated: authored::card_1098::RULES.activated, enters: authored::card_1098::RULES.enters, entry: authored::card_1098::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_1098::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Doran, Besieged by Time", oracle_id: Some("dd35a377-0865-4b25-bd0f-aaead29a9f0e"), mana_cost: "{1}{W}{B}{G}", type_line: "Legendary Creature — Treefolk Druid", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_1136::RULES.keywords, deck_limit: authored::card_1136::RULES.deck_limit }, effect: authored::card_1136::RULES.checked_effect(), triggers: authored::card_1136::RULES.triggers, activated: authored::card_1136::RULES.activated, enters: authored::card_1136::RULES.enters, entry: authored::card_1136::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 1, 0, 1, 0], generic: 1 }, rules: &authored::card_1136::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dose of Dawnglow", oracle_id: Some("f852bc33-e2f8-43be-9e6e-7badd1f894ef"), mana_cost: "{4}{B}", type_line: "Instant", oracle_keywords: &["Blight"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1138::RULES.keywords, deck_limit: authored::card_1138::RULES.deck_limit }, effect: authored::card_1138::RULES.checked_effect(), triggers: authored::card_1138::RULES.triggers, activated: authored::card_1138::RULES.activated, enters: authored::card_1138::RULES.enters, entry: authored::card_1138::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_1138::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dream Harvest", oracle_id: Some("70b9497f-0dd6-4b66-9675-57c7041fe3c0"), mana_cost: "{5}{U/B}{U/B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1179::RULES.keywords, deck_limit: authored::card_1179::RULES.deck_limit }, effect: authored::card_1179::RULES.checked_effect(), triggers: authored::card_1179::RULES.triggers, activated: authored::card_1179::RULES.activated, enters: authored::card_1179::RULES.enters, entry: authored::card_1179::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 5 }, rules: &authored::card_1179::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dream Seizer", oracle_id: Some("c7e4bc5d-e1d9-4fbc-8d53-0cec73086828"), mana_cost: "{3}{B}", type_line: "Creature — Faerie Rogue", oracle_keywords: &["Blight", "Flying"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1180::RULES.keywords, deck_limit: authored::card_1180::RULES.deck_limit }, effect: authored::card_1180::RULES.checked_effect(), triggers: authored::card_1180::RULES.triggers, activated: authored::card_1180::RULES.activated, enters: authored::card_1180::RULES.enters, entry: authored::card_1180::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_1180::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dundoolin Weaver", oracle_id: Some("28564d10-bfc5-4beb-b0e2-b9aa5c03f740"), mana_cost: "{1}{G}", type_line: "Creature — Kithkin Druid", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1202::RULES.keywords, deck_limit: authored::card_1202::RULES.deck_limit }, effect: authored::card_1202::RULES.checked_effect(), triggers: authored::card_1202::RULES.triggers, activated: authored::card_1202::RULES.activated, enters: authored::card_1202::RULES.enters, entry: authored::card_1202::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_1202::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Eclipsed Boggart", oracle_id: Some("9cc3b91b-ad70-4b01-b718-fda3819f84d0"), mana_cost: "{B/R}{B/R}{B/R}", type_line: "Creature — Goblin Scout", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1253::RULES.keywords, deck_limit: authored::card_1253::RULES.deck_limit }, effect: authored::card_1253::RULES.checked_effect(), triggers: authored::card_1253::RULES.triggers, activated: authored::card_1253::RULES.activated, enters: authored::card_1253::RULES.enters, entry: authored::card_1253::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 3, 0, 0], generic: 0 }, rules: &authored::card_1253::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Eclipsed Elf", oracle_id: Some("7c89ef4d-b375-4644-ac8b-034effdbe98c"), mana_cost: "{B/G}{B/G}{B/G}", type_line: "Creature — Elf Scout", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1254::RULES.keywords, deck_limit: authored::card_1254::RULES.deck_limit }, effect: authored::card_1254::RULES.checked_effect(), triggers: authored::card_1254::RULES.triggers, activated: authored::card_1254::RULES.activated, enters: authored::card_1254::RULES.enters, entry: authored::card_1254::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 3, 0], generic: 0 }, rules: &authored::card_1254::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Eclipsed Flamekin", oracle_id: Some("48c641df-d511-4e35-b623-9d1fdb5240da"), mana_cost: "{1}{U/R}{U/R}", type_line: "Creature — Elemental Scout", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1255::RULES.keywords, deck_limit: authored::card_1255::RULES.deck_limit }, effect: authored::card_1255::RULES.checked_effect(), triggers: authored::card_1255::RULES.triggers, activated: authored::card_1255::RULES.activated, enters: authored::card_1255::RULES.enters, entry: authored::card_1255::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 1 }, rules: &authored::card_1255::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Eclipsed Kithkin", oracle_id: Some("e6227840-6e3e-48c7-b4a4-42cfd8f14b68"), mana_cost: "{G/W}{G/W}", type_line: "Creature — Kithkin Scout", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1256::RULES.keywords, deck_limit: authored::card_1256::RULES.deck_limit }, effect: authored::card_1256::RULES.checked_effect(), triggers: authored::card_1256::RULES.triggers, activated: authored::card_1256::RULES.activated, enters: authored::card_1256::RULES.enters, entry: authored::card_1256::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 0 }, rules: &authored::card_1256::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Eclipsed Merrow", oracle_id: Some("a3a00b62-f07e-44ef-8d97-22a3e7a06f72"), mana_cost: "{W/U}{W/U}{W/U}", type_line: "Creature — Merfolk Scout", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1257::RULES.keywords, deck_limit: authored::card_1257::RULES.deck_limit }, effect: authored::card_1257::RULES.checked_effect(), triggers: authored::card_1257::RULES.triggers, activated: authored::card_1257::RULES.activated, enters: authored::card_1257::RULES.enters, entry: authored::card_1257::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 3, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_1257::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Eclipsed Realms", oracle_id: Some("5715ed43-395c-4877-99a7-8e28e7bf9dce"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1258::RULES.keywords, deck_limit: authored::card_1258::RULES.deck_limit }, effect: authored::card_1258::RULES.checked_effect(), triggers: authored::card_1258::RULES.triggers, activated: authored::card_1258::RULES.activated, enters: authored::card_1258::RULES.enters, entry: authored::card_1258::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_1258::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Eirdu, Carrier of Dawn", oracle_id: Some("36af3c2c-49d7-46ea-ab02-c254b332448e"), mana_cost: "{3}{W}{W}", type_line: "Legendary Creature — Elemental God", oracle_keywords: &["Flying", "Lifelink"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_1273::RULES.keywords, deck_limit: authored::card_1273::RULES.deck_limit }, effect: authored::card_1273::RULES.checked_effect(), triggers: authored::card_1273::RULES.triggers, activated: authored::card_1273::RULES.activated, enters: authored::card_1273::RULES.enters, entry: authored::card_1273::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_1273::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Elder Auntie", oracle_id: Some("079f0d7f-57a5-4101-a9e3-c5a57148b3fb"), mana_cost: "{2}{R}", type_line: "Creature — Goblin Warlock", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1275::RULES.keywords, deck_limit: authored::card_1275::RULES.deck_limit }, effect: authored::card_1275::RULES.checked_effect(), triggers: authored::card_1275::RULES.triggers, activated: authored::card_1275::RULES.activated, enters: authored::card_1275::RULES.enters, entry: authored::card_1275::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_1275::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Emptiness", oracle_id: Some("dc5dd7f7-375e-4d51-85cb-1abf16ca3854"), mana_cost: "{4}{W/B}{W/B}", type_line: "Creature — Elemental Incarnation", oracle_keywords: &["Evoke"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1322::RULES.keywords, deck_limit: authored::card_1322::RULES.deck_limit }, effect: authored::card_1322::RULES.checked_effect(), triggers: authored::card_1322::RULES.triggers, activated: authored::card_1322::RULES.activated, enters: authored::card_1322::RULES.enters, entry: authored::card_1322::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 4 }, rules: &authored::card_1322::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Encumbered Reejerey", oracle_id: Some("7668f7bc-9a43-4024-87c3-995aa0a65aaa"), mana_cost: "{1}{W}", type_line: "Creature — Merfolk Soldier", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1328::RULES.keywords, deck_limit: authored::card_1328::RULES.deck_limit }, effect: authored::card_1328::RULES.checked_effect(), triggers: authored::card_1328::RULES.triggers, activated: authored::card_1328::RULES.activated, enters: authored::card_1328::RULES.enters, entry: authored::card_1328::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_1328::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "End-Blaze Epiphany", oracle_id: Some("00cfbea0-e862-468b-90d5-7478eb9847c0"), mana_cost: "{X}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1330::RULES.keywords, deck_limit: authored::card_1330::RULES.deck_limit }, effect: authored::card_1330::RULES.checked_effect(), triggers: authored::card_1330::RULES.triggers, activated: authored::card_1330::RULES.activated, enters: authored::card_1330::RULES.enters, entry: authored::card_1330::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_1330::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Enraged Flamecaster", oracle_id: Some("e35d7886-8c03-471c-b598-118d7eceddb4"), mana_cost: "{2}{R}", type_line: "Creature — Elemental Sorcerer", oracle_keywords: &["Reach"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1343::RULES.keywords, deck_limit: authored::card_1343::RULES.deck_limit }, effect: authored::card_1343::RULES.checked_effect(), triggers: authored::card_1343::RULES.triggers, activated: authored::card_1343::RULES.activated, enters: authored::card_1343::RULES.enters, entry: authored::card_1343::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_1343::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Evershrike's Gift", oracle_id: Some("b5bc4adf-9105-4901-989c-63612314af5c"), mana_cost: "{W}", type_line: "Enchantment — Aura", oracle_keywords: &["Blight", "Enchant"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1386::RULES.keywords, deck_limit: authored::card_1386::RULES.deck_limit }, effect: authored::card_1386::RULES.checked_effect(), triggers: authored::card_1386::RULES.triggers, activated: authored::card_1386::RULES.activated, enters: authored::card_1386::RULES.enters, entry: authored::card_1386::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_1386::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Explosive Prodigy", oracle_id: Some("22d059fc-4e47-44b5-9e21-4a56f1dff6a7"), mana_cost: "{1}{R}", type_line: "Creature — Elemental Sorcerer", oracle_keywords: &["Vivid"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1408::RULES.keywords, deck_limit: authored::card_1408::RULES.deck_limit }, effect: authored::card_1408::RULES.checked_effect(), triggers: authored::card_1408::RULES.triggers, activated: authored::card_1408::RULES.activated, enters: authored::card_1408::RULES.enters, entry: authored::card_1408::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_1408::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Feed the Flames", oracle_id: Some("f474d244-d9be-4580-bf62-f97660e9c1a3"), mana_cost: "{3}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1481::RULES.keywords, deck_limit: authored::card_1481::RULES.deck_limit }, effect: authored::card_1481::RULES.checked_effect(), triggers: authored::card_1481::RULES.triggers, activated: authored::card_1481::RULES.activated, enters: authored::card_1481::RULES.enters, entry: authored::card_1481::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_1481::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Feisty Spikeling", oracle_id: Some("fcf796fa-43ae-43d1-a124-776338bc3542"), mana_cost: "{1}{R/W}", type_line: "Creature — Shapeshifter", oracle_keywords: &["Changeling"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1483::RULES.keywords, deck_limit: authored::card_1483::RULES.deck_limit }, effect: authored::card_1483::RULES.checked_effect(), triggers: authored::card_1483::RULES.triggers, activated: authored::card_1483::RULES.activated, enters: authored::card_1483::RULES.enters, entry: authored::card_1483::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_1483::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Figure of Fable", oracle_id: Some("5d4ea910-3b16-4f98-89be-c1b2cfff4bf0"), mana_cost: "{G/W}", type_line: "Creature — Kithkin", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1507::RULES.keywords, deck_limit: authored::card_1507::RULES.deck_limit }, effect: authored::card_1507::RULES.checked_effect(), triggers: authored::card_1507::RULES.triggers, activated: authored::card_1507::RULES.activated, enters: authored::card_1507::RULES.enters, entry: authored::card_1507::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_1507::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Firdoch Core", oracle_id: Some("126c75c0-414b-4e55-8747-2b5566ce716f"), mana_cost: "{3}", type_line: "Kindred Artifact — Shapeshifter", oracle_keywords: &["Changeling"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1514::RULES.keywords, deck_limit: authored::card_1514::RULES.deck_limit }, effect: authored::card_1514::RULES.checked_effect(), triggers: authored::card_1514::RULES.triggers, activated: authored::card_1514::RULES.activated, enters: authored::card_1514::RULES.enters, entry: authored::card_1514::RULES.entry, kind: 144, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_1514::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Flame-Chain Mauler", oracle_id: Some("d6eef6a7-0cf4-4ee8-90e0-727a283c3be9"), mana_cost: "{1}{R}", type_line: "Creature — Elemental Warrior", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1541::RULES.keywords, deck_limit: authored::card_1541::RULES.deck_limit }, effect: authored::card_1541::RULES.checked_effect(), triggers: authored::card_1541::RULES.triggers, activated: authored::card_1541::RULES.activated, enters: authored::card_1541::RULES.enters, entry: authored::card_1541::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_1541::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Flamebraider", oracle_id: Some("c552bd73-ce75-40fd-9d80-9e90b6f45274"), mana_cost: "{1}{R}", type_line: "Creature — Elemental Bard", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1542::RULES.keywords, deck_limit: authored::card_1542::RULES.deck_limit }, effect: authored::card_1542::RULES.checked_effect(), triggers: authored::card_1542::RULES.triggers, activated: authored::card_1542::RULES.activated, enters: authored::card_1542::RULES.enters, entry: authored::card_1542::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_1542::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Flamekin Gildweaver", oracle_id: Some("bc8427fb-e5ee-4b44-9a4f-6d9f01b4b896"), mana_cost: "{3}{R}", type_line: "Creature — Elemental Sorcerer", oracle_keywords: &["Treasure", "Trample"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1545::RULES.keywords, deck_limit: authored::card_1545::RULES.deck_limit }, effect: authored::card_1545::RULES.checked_effect(), triggers: authored::card_1545::RULES.triggers, activated: authored::card_1545::RULES.activated, enters: authored::card_1545::RULES.enters, entry: authored::card_1545::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_1545::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Flaring Cinder", oracle_id: Some("f70d65bf-5f1c-4aee-9bd1-f5ee6974b058"), mana_cost: "{1}{U/R}{U/R}", type_line: "Creature — Elemental Sorcerer", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1547::RULES.keywords, deck_limit: authored::card_1547::RULES.deck_limit }, effect: authored::card_1547::RULES.checked_effect(), triggers: authored::card_1547::RULES.triggers, activated: authored::card_1547::RULES.activated, enters: authored::card_1547::RULES.enters, entry: authored::card_1547::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 1 }, rules: &authored::card_1547::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Flitterwing Nuisance", oracle_id: Some("9148f2cb-5594-463c-a21b-a67706ec46d1"), mana_cost: "{U}", type_line: "Creature — Faerie Rogue", oracle_keywords: &["Flying"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1560::RULES.keywords, deck_limit: authored::card_1560::RULES.deck_limit }, effect: authored::card_1560::RULES.checked_effect(), triggers: authored::card_1560::RULES.triggers, activated: authored::card_1560::RULES.activated, enters: authored::card_1560::RULES.enters, entry: authored::card_1560::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_1560::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Flock Impostor", oracle_id: Some("6522070b-7002-44fd-8deb-832fe67ef9a9"), mana_cost: "{2}{W}", type_line: "Creature — Shapeshifter", oracle_keywords: &["Changeling", "Flying", "Flash"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1561::RULES.keywords, deck_limit: authored::card_1561::RULES.deck_limit }, effect: authored::card_1561::RULES.checked_effect(), triggers: authored::card_1561::RULES.triggers, activated: authored::card_1561::RULES.activated, enters: authored::card_1561::RULES.enters, entry: authored::card_1561::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_1561::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Foraging Wickermaw", oracle_id: Some("11ceb2db-021e-422d-976e-7bfe3b67a8aa"), mana_cost: "{2}", type_line: "Artifact Creature — Scarecrow", oracle_keywords: &["Surveil"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1590::RULES.keywords, deck_limit: authored::card_1590::RULES.deck_limit }, effect: authored::card_1590::RULES.checked_effect(), triggers: authored::card_1590::RULES.triggers, activated: authored::card_1590::RULES.activated, enters: authored::card_1590::RULES.enters, entry: authored::card_1590::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_1590::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Formidable Speaker", oracle_id: Some("5bd06f9e-9a42-455d-ad26-24bc04e51c7c"), mana_cost: "{2}{G}", type_line: "Creature — Elf Druid", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1599::RULES.keywords, deck_limit: authored::card_1599::RULES.deck_limit }, effect: authored::card_1599::RULES.checked_effect(), triggers: authored::card_1599::RULES.triggers, activated: authored::card_1599::RULES.activated, enters: authored::card_1599::RULES.enters, entry: authored::card_1599::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_1599::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gallant Fowlknight", oracle_id: Some("4e0ba9d5-4bd6-49a0-ae00-70818738d0ba"), mana_cost: "{3}{W}", type_line: "Creature — Kithkin Knight", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1667::RULES.keywords, deck_limit: authored::card_1667::RULES.deck_limit }, effect: authored::card_1667::RULES.checked_effect(), triggers: authored::card_1667::RULES.triggers, activated: authored::card_1667::RULES.activated, enters: authored::card_1667::RULES.enters, entry: authored::card_1667::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_1667::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gangly Stompling", oracle_id: Some("60206d4e-4301-4d7a-a68e-46a2ad9fc407"), mana_cost: "{2}{R/G}", type_line: "Creature — Shapeshifter", oracle_keywords: &["Trample", "Changeling"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1679::RULES.keywords, deck_limit: authored::card_1679::RULES.deck_limit }, effect: authored::card_1679::RULES.checked_effect(), triggers: authored::card_1679::RULES.triggers, activated: authored::card_1679::RULES.activated, enters: authored::card_1679::RULES.enters, entry: authored::card_1679::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_1679::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gathering Stone", oracle_id: Some("9f6d6e90-7462-46e5-bf2f-725b4badc394"), mana_cost: "{4}", type_line: "Artifact", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1699::RULES.keywords, deck_limit: authored::card_1699::RULES.deck_limit }, effect: authored::card_1699::RULES.checked_effect(), triggers: authored::card_1699::RULES.triggers, activated: authored::card_1699::RULES.activated, enters: authored::card_1699::RULES.enters, entry: authored::card_1699::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_1699::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Giantfall", oracle_id: Some("77e5e7e3-b97b-4953-9df4-1aee509fbf2a"), mana_cost: "{1}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1742::RULES.keywords, deck_limit: authored::card_1742::RULES.deck_limit }, effect: authored::card_1742::RULES.checked_effect(), triggers: authored::card_1742::RULES.triggers, activated: authored::card_1742::RULES.activated, enters: authored::card_1742::RULES.enters, entry: authored::card_1742::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_1742::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gilt-Leaf's Embrace", oracle_id: Some("5eb8bb1d-7567-4c24-913b-463b5fe463c4"), mana_cost: "{2}{G}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant", "Flash"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1753::RULES.keywords, deck_limit: authored::card_1753::RULES.deck_limit }, effect: authored::card_1753::RULES.checked_effect(), triggers: authored::card_1753::RULES.triggers, activated: authored::card_1753::RULES.activated, enters: authored::card_1753::RULES.enters, entry: authored::card_1753::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_1753::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Glamer Gifter", oracle_id: Some("e67a820b-6249-478e-91db-9827e44aa60a"), mana_cost: "{1}{U}", type_line: "Creature — Faerie Wizard", oracle_keywords: &["Flying", "Flash"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1765::RULES.keywords, deck_limit: authored::card_1765::RULES.deck_limit }, effect: authored::card_1765::RULES.checked_effect(), triggers: authored::card_1765::RULES.triggers, activated: authored::card_1765::RULES.activated, enters: authored::card_1765::RULES.enters, entry: authored::card_1765::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_1765::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Glamermite", oracle_id: Some("a7b0d897-38c0-4f90-81e8-3c5b8d31a607"), mana_cost: "{2}{U}", type_line: "Creature — Faerie Rogue", oracle_keywords: &["Flying", "Flash"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1766::RULES.keywords, deck_limit: authored::card_1766::RULES.deck_limit }, effect: authored::card_1766::RULES.checked_effect(), triggers: authored::card_1766::RULES.triggers, activated: authored::card_1766::RULES.activated, enters: authored::card_1766::RULES.enters, entry: authored::card_1766::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_1766::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Glen Elendra Guardian", oracle_id: Some("97febf6b-302c-4c41-8838-eef7c7353bdc"), mana_cost: "{2}{U}", type_line: "Creature — Faerie Wizard", oracle_keywords: &["Flying", "Flash"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1774::RULES.keywords, deck_limit: authored::card_1774::RULES.deck_limit }, effect: authored::card_1774::RULES.checked_effect(), triggers: authored::card_1774::RULES.triggers, activated: authored::card_1774::RULES.activated, enters: authored::card_1774::RULES.enters, entry: authored::card_1774::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_1774::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Glen Elendra's Answer", oracle_id: Some("11ed8209-2184-4416-a8f0-72de00599574"), mana_cost: "{2}{U}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1775::RULES.keywords, deck_limit: authored::card_1775::RULES.deck_limit }, effect: authored::card_1775::RULES.checked_effect(), triggers: authored::card_1775::RULES.triggers, activated: authored::card_1775::RULES.activated, enters: authored::card_1775::RULES.enters, entry: authored::card_1775::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_1775::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Glister Bairn", oracle_id: Some("6a7229a8-1634-4278-ab50-0ec2b51edac1"), mana_cost: "{2}{G/U}{G/U}{G/U}", type_line: "Creature — Ouphe", oracle_keywords: &["Vivid"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1784::RULES.keywords, deck_limit: authored::card_1784::RULES.deck_limit }, effect: authored::card_1784::RULES.checked_effect(), triggers: authored::card_1784::RULES.triggers, activated: authored::card_1784::RULES.activated, enters: authored::card_1784::RULES.enters, entry: authored::card_1784::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 3, 0], generic: 2 }, rules: &authored::card_1784::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gloom Ripper", oracle_id: Some("78e1beca-840d-47b2-8759-cc31454fdf5a"), mana_cost: "{3}{B}{B}", type_line: "Creature — Elf Assassin", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1786::RULES.keywords, deck_limit: authored::card_1786::RULES.deck_limit }, effect: authored::card_1786::RULES.checked_effect(), triggers: authored::card_1786::RULES.triggers, activated: authored::card_1786::RULES.activated, enters: authored::card_1786::RULES.enters, entry: authored::card_1786::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 3 }, rules: &authored::card_1786::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gnarlbark Elm", oracle_id: Some("a848ea46-347d-49c7-85c8-023cf836d0b3"), mana_cost: "{2}{B}", type_line: "Creature — Treefolk Warlock", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1794::RULES.keywords, deck_limit: authored::card_1794::RULES.deck_limit }, effect: authored::card_1794::RULES.checked_effect(), triggers: authored::card_1794::RULES.triggers, activated: authored::card_1794::RULES.activated, enters: authored::card_1794::RULES.enters, entry: authored::card_1794::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_1794::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Goatnap", oracle_id: Some("060e7187-0c7d-4022-9a1f-36a6f75314ca"), mana_cost: "{2}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1800::RULES.keywords, deck_limit: authored::card_1800::RULES.deck_limit }, effect: authored::card_1800::RULES.checked_effect(), triggers: authored::card_1800::RULES.triggers, activated: authored::card_1800::RULES.activated, enters: authored::card_1800::RULES.enters, entry: authored::card_1800::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_1800::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Goldmeadow Nomad", oracle_id: Some("79dfe2eb-82b9-4dae-95c8-58fdf9006bc7"), mana_cost: "{W}", type_line: "Creature — Kithkin Scout", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1822::RULES.keywords, deck_limit: authored::card_1822::RULES.deck_limit }, effect: authored::card_1822::RULES.checked_effect(), triggers: authored::card_1822::RULES.triggers, activated: authored::card_1822::RULES.activated, enters: authored::card_1822::RULES.enters, entry: authored::card_1822::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_1822::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Goliath Daydreamer", oracle_id: Some("9207facd-fbf9-4faa-ac44-6c0bcac81551"), mana_cost: "{2}{R}{R}", type_line: "Creature — Giant Wizard", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1826::RULES.keywords, deck_limit: authored::card_1826::RULES.deck_limit }, effect: authored::card_1826::RULES.checked_effect(), triggers: authored::card_1826::RULES.triggers, activated: authored::card_1826::RULES.activated, enters: authored::card_1826::RULES.enters, entry: authored::card_1826::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 2 }, rules: &authored::card_1826::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gravelgill Scoundrel", oracle_id: Some("6d7f7e6e-5076-4af7-afe3-3e500835c4aa"), mana_cost: "{1}{U}", type_line: "Creature — Merfolk Rogue", oracle_keywords: &["Vigilance"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1854::RULES.keywords, deck_limit: authored::card_1854::RULES.deck_limit }, effect: authored::card_1854::RULES.checked_effect(), triggers: authored::card_1854::RULES.triggers, activated: authored::card_1854::RULES.activated, enters: authored::card_1854::RULES.enters, entry: authored::card_1854::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_1854::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Graveshifter", oracle_id: Some("1eebc02a-9a64-49b0-8322-c5ce671457ce"), mana_cost: "{3}{B}", type_line: "Creature — Shapeshifter", oracle_keywords: &["Changeling"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1855::RULES.keywords, deck_limit: authored::card_1855::RULES.deck_limit }, effect: authored::card_1855::RULES.checked_effect(), triggers: authored::card_1855::RULES.triggers, activated: authored::card_1855::RULES.activated, enters: authored::card_1855::RULES.enters, entry: authored::card_1855::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_1855::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Great Forest Druid", oracle_id: Some("5cb6ebf7-6a75-4464-9e39-e171fcb52de3"), mana_cost: "{1}{G}", type_line: "Creature — Treefolk Druid", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1863::RULES.keywords, deck_limit: authored::card_1863::RULES.deck_limit }, effect: authored::card_1863::RULES.checked_effect(), triggers: authored::card_1863::RULES.triggers, activated: authored::card_1863::RULES.activated, enters: authored::card_1863::RULES.enters, entry: authored::card_1863::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_1863::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gristle Glutton", oracle_id: Some("b7163800-41fc-410a-9650-50ae90842170"), mana_cost: "{1}{R}", type_line: "Creature — Goblin Scout", oracle_keywords: &["Blight"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1883::RULES.keywords, deck_limit: authored::card_1883::RULES.deck_limit }, effect: authored::card_1883::RULES.checked_effect(), triggers: authored::card_1883::RULES.triggers, activated: authored::card_1883::RULES.activated, enters: authored::card_1883::RULES.enters, entry: authored::card_1883::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_1883::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Grub's Command", oracle_id: Some("8173e160-9a22-43f7-90d1-9ada043bc1b7"), mana_cost: "{3}{B}{R}", type_line: "Kindred Sorcery — Goblin", oracle_keywords: &["Mill"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1892::RULES.keywords, deck_limit: authored::card_1892::RULES.deck_limit }, effect: authored::card_1892::RULES.checked_effect(), triggers: authored::card_1892::RULES.triggers, activated: authored::card_1892::RULES.activated, enters: authored::card_1892::RULES.enters, entry: authored::card_1892::RULES.entry, kind: 132, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 3 }, rules: &authored::card_1892::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Grub, Storied Matriarch", oracle_id: Some("180286e4-67fa-44d5-9e90-4a4e99c016a7"), mana_cost: "{2}{B}", type_line: "Legendary Creature — Goblin Warlock", oracle_keywords: &["Blight", "Transform", "Menace"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_1893::RULES.keywords, deck_limit: authored::card_1893::RULES.deck_limit }, effect: authored::card_1893::RULES.checked_effect(), triggers: authored::card_1893::RULES.triggers, activated: authored::card_1893::RULES.activated, enters: authored::card_1893::RULES.enters, entry: authored::card_1893::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_1893::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gutsplitter Gang", oracle_id: Some("322c1c8f-ef8a-4a9f-b9ce-927720bad1d6"), mana_cost: "{3}{B}", type_line: "Creature — Goblin Berserker", oracle_keywords: &["Blight"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1914::RULES.keywords, deck_limit: authored::card_1914::RULES.deck_limit }, effect: authored::card_1914::RULES.checked_effect(), triggers: authored::card_1914::RULES.triggers, activated: authored::card_1914::RULES.activated, enters: authored::card_1914::RULES.enters, entry: authored::card_1914::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_1914::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hallowed Fountain", oracle_id: Some("f1750962-a87c-49f6-b731-02ae971ac6ea"), mana_cost: "", type_line: "Land — Plains Island", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1931::RULES.keywords, deck_limit: authored::card_1931::RULES.deck_limit }, effect: authored::card_1931::RULES.checked_effect(), triggers: authored::card_1931::RULES.triggers, activated: authored::card_1931::RULES.activated, enters: authored::card_1931::RULES.enters, entry: authored::card_1931::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_1931::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Harmonized Crescendo", oracle_id: Some("b93cd38a-1d0c-40e6-aaf1-621a2c88bf46"), mana_cost: "{4}{U}{U}", type_line: "Instant", oracle_keywords: &["Convoke"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1950::RULES.keywords, deck_limit: authored::card_1950::RULES.deck_limit }, effect: authored::card_1950::RULES.checked_effect(), triggers: authored::card_1950::RULES.triggers, activated: authored::card_1950::RULES.activated, enters: authored::card_1950::RULES.enters, entry: authored::card_1950::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_1950::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Heirloom Auntie", oracle_id: Some("cc9523da-f48e-49ab-9989-a4031dafb426"), mana_cost: "{2}{B}", type_line: "Creature — Goblin Warlock", oracle_keywords: &["Surveil"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1992::RULES.keywords, deck_limit: authored::card_1992::RULES.deck_limit }, effect: authored::card_1992::RULES.checked_effect(), triggers: authored::card_1992::RULES.triggers, activated: authored::card_1992::RULES.activated, enters: authored::card_1992::RULES.enters, entry: authored::card_1992::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_1992::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hexing Squelcher", oracle_id: Some("96c2d71e-0fc9-42aa-bc6b-6d0ae3f66f8b"), mana_cost: "{1}{R}", type_line: "Creature — Goblin Sorcerer", oracle_keywords: &["Ward"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2024::RULES.keywords, deck_limit: authored::card_2024::RULES.deck_limit }, effect: authored::card_2024::RULES.checked_effect(), triggers: authored::card_2024::RULES.triggers, activated: authored::card_2024::RULES.activated, enters: authored::card_2024::RULES.enters, entry: authored::card_2024::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_2024::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "High Perfect Morcant", oracle_id: Some("dd27c5fa-4355-4e5c-8219-b74cfe209da0"), mana_cost: "{2}{B}{G}", type_line: "Legendary Creature — Elf Noble", oracle_keywords: &["Blight", "Proliferate"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2038::RULES.keywords, deck_limit: authored::card_2038::RULES.deck_limit }, effect: authored::card_2038::RULES.checked_effect(), triggers: authored::card_2038::RULES.triggers, activated: authored::card_2038::RULES.activated, enters: authored::card_2038::RULES.enters, entry: authored::card_2038::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 2 }, rules: &authored::card_2038::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hovel Hurler", oracle_id: Some("fb9cd9d0-8eea-4aa8-bb9c-bb0aac847421"), mana_cost: "{3}{R/W}{R/W}", type_line: "Creature — Giant Warrior", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2083::RULES.keywords, deck_limit: authored::card_2083::RULES.deck_limit }, effect: authored::card_2083::RULES.checked_effect(), triggers: authored::card_2083::RULES.triggers, activated: authored::card_2083::RULES.activated, enters: authored::card_2083::RULES.enters, entry: authored::card_2083::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_2083::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Illusion Spinners", oracle_id: Some("b608288e-1755-4738-b828-9df6998bae8d"), mana_cost: "{4}{U}", type_line: "Creature — Faerie Wizard", oracle_keywords: &["Flying"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2137::RULES.keywords, deck_limit: authored::card_2137::RULES.deck_limit }, effect: authored::card_2137::RULES.checked_effect(), triggers: authored::card_2137::RULES.triggers, activated: authored::card_2137::RULES.activated, enters: authored::card_2137::RULES.enters, entry: authored::card_2137::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_2137::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Impolite Entrance", oracle_id: Some("b77764fe-bc79-410a-995a-ac392f5b46b8"), mana_cost: "{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2148::RULES.keywords, deck_limit: authored::card_2148::RULES.deck_limit }, effect: authored::card_2148::RULES.checked_effect(), triggers: authored::card_2148::RULES.triggers, activated: authored::card_2148::RULES.activated, enters: authored::card_2148::RULES.enters, entry: authored::card_2148::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_2148::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Iron-Shield Elf", oracle_id: Some("1c77b4da-b580-4ce9-b127-76de674f5694"), mana_cost: "{1}{B}", type_line: "Creature — Elf Warrior", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2234::RULES.keywords, deck_limit: authored::card_2234::RULES.deck_limit }, effect: authored::card_2234::RULES.checked_effect(), triggers: authored::card_2234::RULES.triggers, activated: authored::card_2234::RULES.activated, enters: authored::card_2234::RULES.enters, entry: authored::card_2234::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_2234::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Keep Out", oracle_id: Some("61cb927a-4cf8-49d6-ab4b-9e882bc08774"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2334::RULES.keywords, deck_limit: authored::card_2334::RULES.deck_limit }, effect: authored::card_2334::RULES.checked_effect(), triggers: authored::card_2334::RULES.triggers, activated: authored::card_2334::RULES.activated, enters: authored::card_2334::RULES.enters, entry: authored::card_2334::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_2334::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kinbinding", oracle_id: Some("da35de40-6fde-4018-bda8-b0ae91ed872a"), mana_cost: "{3}{W}{W}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2355::RULES.keywords, deck_limit: authored::card_2355::RULES.deck_limit }, effect: authored::card_2355::RULES.checked_effect(), triggers: authored::card_2355::RULES.triggers, activated: authored::card_2355::RULES.activated, enters: authored::card_2355::RULES.enters, entry: authored::card_2355::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_2355::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kindle the Inner Flame", oracle_id: Some("c7ca6371-73bb-4717-a148-0804b8f4c1e6"), mana_cost: "{3}{R}", type_line: "Kindred Sorcery — Elemental", oracle_keywords: &["Behold", "Flashback"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2356::RULES.keywords, deck_limit: authored::card_2356::RULES.deck_limit }, effect: authored::card_2356::RULES.checked_effect(), triggers: authored::card_2356::RULES.triggers, activated: authored::card_2356::RULES.activated, enters: authored::card_2356::RULES.enters, entry: authored::card_2356::RULES.entry, kind: 132, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_2356::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kinsbaile Aspirant", oracle_id: Some("845d80ee-1cd5-437a-90a5-40dcc657d3aa"), mana_cost: "{W}", type_line: "Creature — Kithkin Citizen", oracle_keywords: &["Behold"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2364::RULES.keywords, deck_limit: authored::card_2364::RULES.deck_limit }, effect: authored::card_2364::RULES.checked_effect(), triggers: authored::card_2364::RULES.triggers, activated: authored::card_2364::RULES.activated, enters: authored::card_2364::RULES.enters, entry: authored::card_2364::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_2364::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kinscaer Sentry", oracle_id: Some("fdf0fba8-f335-419c-b96b-e99037727c43"), mana_cost: "{1}{W}", type_line: "Creature — Kithkin Soldier", oracle_keywords: &["Lifelink", "First strike"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2365::RULES.keywords, deck_limit: authored::card_2365::RULES.deck_limit }, effect: authored::card_2365::RULES.checked_effect(), triggers: authored::card_2365::RULES.triggers, activated: authored::card_2365::RULES.activated, enters: authored::card_2365::RULES.enters, entry: authored::card_2365::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_2365::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kirol, Attentive First-Year", oracle_id: Some("3a272fa9-5f28-43a4-95de-10cb511f1b43"), mana_cost: "{1}{R/W}{R/W}", type_line: "Legendary Creature — Vampire Cleric", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2369::RULES.keywords, deck_limit: authored::card_2369::RULES.deck_limit }, effect: authored::card_2369::RULES.checked_effect(), triggers: authored::card_2369::RULES.triggers, activated: authored::card_2369::RULES.activated, enters: authored::card_2369::RULES.enters, entry: authored::card_2369::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 1 }, rules: &authored::card_2369::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kithkeeper", oracle_id: Some("5c5766f9-befd-4426-9527-d50af0699ca1"), mana_cost: "{6}{W}", type_line: "Creature — Elemental", oracle_keywords: &["Vivid"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2376::RULES.keywords, deck_limit: authored::card_2376::RULES.deck_limit }, effect: authored::card_2376::RULES.checked_effect(), triggers: authored::card_2376::RULES.triggers, activated: authored::card_2376::RULES.activated, enters: authored::card_2376::RULES.enters, entry: authored::card_2376::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 6 }, rules: &authored::card_2376::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kulrath Mystic", oracle_id: Some("ed428638-181b-47cb-92f4-379db020e634"), mana_cost: "{2}{U}", type_line: "Creature — Elemental Wizard", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2421::RULES.keywords, deck_limit: authored::card_2421::RULES.deck_limit }, effect: authored::card_2421::RULES.checked_effect(), triggers: authored::card_2421::RULES.triggers, activated: authored::card_2421::RULES.activated, enters: authored::card_2421::RULES.enters, entry: authored::card_2421::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_2421::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kulrath Zealot", oracle_id: Some("d18ca75c-3572-4851-9580-27bafe10edd6"), mana_cost: "{5}{R}", type_line: "Creature — Elemental Warrior", oracle_keywords: &["Landcycling", "Basic landcycling", "Typecycling", "Cycling"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2422::RULES.keywords, deck_limit: authored::card_2422::RULES.deck_limit }, effect: authored::card_2422::RULES.checked_effect(), triggers: authored::card_2422::RULES.triggers, activated: authored::card_2422::RULES.activated, enters: authored::card_2422::RULES.enters, entry: authored::card_2422::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 5 }, rules: &authored::card_2422::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lasting Tarfire", oracle_id: Some("ff5502d2-37f5-4ad5-bee2-3a03ec973268"), mana_cost: "{1}{R}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2451::RULES.keywords, deck_limit: authored::card_2451::RULES.deck_limit }, effect: authored::card_2451::RULES.checked_effect(), triggers: authored::card_2451::RULES.triggers, activated: authored::card_2451::RULES.activated, enters: authored::card_2451::RULES.enters, entry: authored::card_2451::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_2451::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lavaleaper", oracle_id: Some("a107fb84-6874-4964-a729-4425dad98330"), mana_cost: "{3}{R}", type_line: "Creature — Elemental", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2457::RULES.keywords, deck_limit: authored::card_2457::RULES.deck_limit }, effect: authored::card_2457::RULES.checked_effect(), triggers: authored::card_2457::RULES.triggers, activated: authored::card_2457::RULES.activated, enters: authored::card_2457::RULES.enters, entry: authored::card_2457::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_2457::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Liminal Hold", oracle_id: Some("101407b4-e7e8-4aff-84a2-a97947358b88"), mana_cost: "{3}{W}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2511::RULES.keywords, deck_limit: authored::card_2511::RULES.deck_limit }, effect: authored::card_2511::RULES.checked_effect(), triggers: authored::card_2511::RULES.triggers, activated: authored::card_2511::RULES.activated, enters: authored::card_2511::RULES.enters, entry: authored::card_2511::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_2511::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lluwen, Imperfect Naturalist", oracle_id: Some("81ff5764-72ce-4b9a-a14f-07413700d935"), mana_cost: "{B/G}{B/G}", type_line: "Legendary Creature — Elf Druid", oracle_keywords: &["Mill"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2529::RULES.keywords, deck_limit: authored::card_2529::RULES.deck_limit }, effect: authored::card_2529::RULES.checked_effect(), triggers: authored::card_2529::RULES.triggers, activated: authored::card_2529::RULES.activated, enters: authored::card_2529::RULES.enters, entry: authored::card_2529::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 0 }, rules: &authored::card_2529::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Loch Mare", oracle_id: Some("631eb3e9-a3e0-4341-ad2d-e79142ce537d"), mana_cost: "{1}{U}", type_line: "Creature — Horse Serpent", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2533::RULES.keywords, deck_limit: authored::card_2533::RULES.deck_limit }, effect: authored::card_2533::RULES.checked_effect(), triggers: authored::card_2533::RULES.triggers, activated: authored::card_2533::RULES.activated, enters: authored::card_2533::RULES.enters, entry: authored::card_2533::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_2533::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lofty Dreams", oracle_id: Some("f75568a0-33ed-45a0-a885-48a19a5bb58b"), mana_cost: "{3}{U}{U}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant", "Convoke"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2537::RULES.keywords, deck_limit: authored::card_2537::RULES.deck_limit }, effect: authored::card_2537::RULES.checked_effect(), triggers: authored::card_2537::RULES.triggers, activated: authored::card_2537::RULES.activated, enters: authored::card_2537::RULES.enters, entry: authored::card_2537::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_2537::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Luminollusk", oracle_id: Some("c8bf2dce-7bcd-45cb-bf15-f53e24333a01"), mana_cost: "{3}{G}", type_line: "Creature — Elemental", oracle_keywords: &["Vivid", "Deathtouch"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2579::RULES.keywords, deck_limit: authored::card_2579::RULES.deck_limit }, effect: authored::card_2579::RULES.checked_effect(), triggers: authored::card_2579::RULES.triggers, activated: authored::card_2579::RULES.activated, enters: authored::card_2579::RULES.enters, entry: authored::card_2579::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_2579::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lys Alana Dignitary", oracle_id: Some("ce7582a2-e014-41fb-8753-00d29cffc81a"), mana_cost: "{1}{G}", type_line: "Creature — Elf Advisor", oracle_keywords: &["Behold"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2594::RULES.keywords, deck_limit: authored::card_2594::RULES.deck_limit }, effect: authored::card_2594::RULES.checked_effect(), triggers: authored::card_2594::RULES.triggers, activated: authored::card_2594::RULES.activated, enters: authored::card_2594::RULES.enters, entry: authored::card_2594::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_2594::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lys Alana Informant", oracle_id: Some("b5058b5c-0359-42ec-ba9e-ae1371bb9c22"), mana_cost: "{1}{G}", type_line: "Creature — Elf Scout", oracle_keywords: &["Surveil"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2595::RULES.keywords, deck_limit: authored::card_2595::RULES.deck_limit }, effect: authored::card_2595::RULES.checked_effect(), triggers: authored::card_2595::RULES.triggers, activated: authored::card_2595::RULES.activated, enters: authored::card_2595::RULES.enters, entry: authored::card_2595::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_2595::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Maralen, Fae Ascendant", oracle_id: Some("114e1d2c-cefc-4e2a-922e-3b2ceed1871d"), mana_cost: "{2}{B}{G}{U}", type_line: "Legendary Creature — Elf Faerie Noble", oracle_keywords: &["Flying"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2653::RULES.keywords, deck_limit: authored::card_2653::RULES.deck_limit }, effect: authored::card_2653::RULES.checked_effect(), triggers: authored::card_2653::RULES.triggers, activated: authored::card_2653::RULES.activated, enters: authored::card_2653::RULES.enters, entry: authored::card_2653::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 1, 0, 1, 0], generic: 2 }, rules: &authored::card_2653::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Meanders Guide", oracle_id: Some("8229954b-e1ef-4503-8443-2356e2a87663"), mana_cost: "{2}{W}", type_line: "Creature — Merfolk Scout", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2693::RULES.keywords, deck_limit: authored::card_2693::RULES.deck_limit }, effect: authored::card_2693::RULES.checked_effect(), triggers: authored::card_2693::RULES.triggers, activated: authored::card_2693::RULES.activated, enters: authored::card_2693::RULES.enters, entry: authored::card_2693::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_2693::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Meek Attack", oracle_id: Some("b9fff42d-31cf-4edf-8353-4a3b996bb77b"), mana_cost: "{2}{R}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2705::RULES.keywords, deck_limit: authored::card_2705::RULES.deck_limit }, effect: authored::card_2705::RULES.checked_effect(), triggers: authored::card_2705::RULES.triggers, activated: authored::card_2705::RULES.activated, enters: authored::card_2705::RULES.enters, entry: authored::card_2705::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_2705::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Merrow Skyswimmer", oracle_id: Some("d709f396-021f-49eb-adb5-374aa790eaae"), mana_cost: "{3}{W/U}{W/U}", type_line: "Creature — Merfolk Soldier", oracle_keywords: &["Flying", "Vigilance", "Convoke"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2726::RULES.keywords, deck_limit: authored::card_2726::RULES.deck_limit }, effect: authored::card_2726::RULES.checked_effect(), triggers: authored::card_2726::RULES.triggers, activated: authored::card_2726::RULES.activated, enters: authored::card_2726::RULES.enters, entry: authored::card_2726::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_2726::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Midnight Tilling", oracle_id: Some("79bc2c6d-b03d-4ceb-b468-293378ec73ae"), mana_cost: "{1}{G}", type_line: "Instant", oracle_keywords: &["Mill"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2749::RULES.keywords, deck_limit: authored::card_2749::RULES.deck_limit }, effect: authored::card_2749::RULES.checked_effect(), triggers: authored::card_2749::RULES.triggers, activated: authored::card_2749::RULES.activated, enters: authored::card_2749::RULES.enters, entry: authored::card_2749::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_2749::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mirrorform", oracle_id: Some("81cb888c-c4d3-45a2-a03e-bfd91a2af2be"), mana_cost: "{4}{U}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2785::RULES.keywords, deck_limit: authored::card_2785::RULES.deck_limit }, effect: authored::card_2785::RULES.checked_effect(), triggers: authored::card_2785::RULES.triggers, activated: authored::card_2785::RULES.activated, enters: authored::card_2785::RULES.enters, entry: authored::card_2785::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_2785::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mirrormind Crown", oracle_id: Some("353db389-b829-4e66-85d5-6018bc87c3e0"), mana_cost: "{4}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2786::RULES.keywords, deck_limit: authored::card_2786::RULES.deck_limit }, effect: authored::card_2786::RULES.checked_effect(), triggers: authored::card_2786::RULES.triggers, activated: authored::card_2786::RULES.activated, enters: authored::card_2786::RULES.enters, entry: authored::card_2786::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_2786::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mischievous Sneakling", oracle_id: Some("fe7a4361-561a-4bab-921e-d01bab19dad3"), mana_cost: "{1}{U/B}", type_line: "Creature — Shapeshifter", oracle_keywords: &["Flash", "Changeling"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2789::RULES.keywords, deck_limit: authored::card_2789::RULES.deck_limit }, effect: authored::card_2789::RULES.checked_effect(), triggers: authored::card_2789::RULES.triggers, activated: authored::card_2789::RULES.activated, enters: authored::card_2789::RULES.enters, entry: authored::card_2789::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_2789::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mistmeadow Council", oracle_id: Some("9acfec0d-05a0-4b28-a883-e6863f1cb773"), mana_cost: "{4}{G}", type_line: "Creature — Kithkin Advisor", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2795::RULES.keywords, deck_limit: authored::card_2795::RULES.deck_limit }, effect: authored::card_2795::RULES.checked_effect(), triggers: authored::card_2795::RULES.triggers, activated: authored::card_2795::RULES.activated, enters: authored::card_2795::RULES.enters, entry: authored::card_2795::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_2795::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Moon-Vigil Adherents", oracle_id: Some("d0fa43f6-d8f6-4674-b538-6d546b7dcf40"), mana_cost: "{2}{G}{G}", type_line: "Creature — Elf Druid", oracle_keywords: &["Trample"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2841::RULES.keywords, deck_limit: authored::card_2841::RULES.deck_limit }, effect: authored::card_2841::RULES.checked_effect(), triggers: authored::card_2841::RULES.triggers, activated: authored::card_2841::RULES.activated, enters: authored::card_2841::RULES.enters, entry: authored::card_2841::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 2 }, rules: &authored::card_2841::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Moonglove Extractor", oracle_id: Some("980affa7-6308-4acd-af64-f804e574a89b"), mana_cost: "{2}{B}", type_line: "Creature — Elf Warlock", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2842::RULES.keywords, deck_limit: authored::card_2842::RULES.deck_limit }, effect: authored::card_2842::RULES.checked_effect(), triggers: authored::card_2842::RULES.triggers, activated: authored::card_2842::RULES.activated, enters: authored::card_2842::RULES.enters, entry: authored::card_2842::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_2842::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Moonlit Lamenter", oracle_id: Some("ce009bd4-5ffb-46a4-a9dd-b9c060926467"), mana_cost: "{2}{W}", type_line: "Creature — Treefolk Cleric", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2843::RULES.keywords, deck_limit: authored::card_2843::RULES.deck_limit }, effect: authored::card_2843::RULES.checked_effect(), triggers: authored::card_2843::RULES.triggers, activated: authored::card_2843::RULES.activated, enters: authored::card_2843::RULES.enters, entry: authored::card_2843::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_2843::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Moonshadow", oracle_id: Some("a3635b3f-839c-4fe5-83a5-7c70e8630184"), mana_cost: "{B}", type_line: "Creature — Elemental", oracle_keywords: &["Menace"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2846::RULES.keywords, deck_limit: authored::card_2846::RULES.deck_limit }, effect: authored::card_2846::RULES.checked_effect(), triggers: authored::card_2846::RULES.triggers, activated: authored::card_2846::RULES.activated, enters: authored::card_2846::RULES.enters, entry: authored::card_2846::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_2846::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Morcant's Eyes", oracle_id: Some("c55a27cc-8e25-4714-b1da-86e5c1c6661a"), mana_cost: "{1}{G}", type_line: "Kindred Enchantment — Elf", oracle_keywords: &["Surveil"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2851::RULES.keywords, deck_limit: authored::card_2851::RULES.deck_limit }, effect: authored::card_2851::RULES.checked_effect(), triggers: authored::card_2851::RULES.triggers, activated: authored::card_2851::RULES.activated, enters: authored::card_2851::RULES.enters, entry: authored::card_2851::RULES.entry, kind: 160, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_2851::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Morcant's Loyalist", oracle_id: Some("b2c30683-cc7f-4341-add1-b08cb9b93eeb"), mana_cost: "{1}{B}{G}", type_line: "Creature — Elf Warrior", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2852::RULES.keywords, deck_limit: authored::card_2852::RULES.deck_limit }, effect: authored::card_2852::RULES.checked_effect(), triggers: authored::card_2852::RULES.triggers, activated: authored::card_2852::RULES.activated, enters: authored::card_2852::RULES.enters, entry: authored::card_2852::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 1 }, rules: &authored::card_2852::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Morningtide's Light", oracle_id: Some("a25bcf65-4417-45e9-a4b1-94e0ea78af63"), mana_cost: "{3}{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2854::RULES.keywords, deck_limit: authored::card_2854::RULES.deck_limit }, effect: authored::card_2854::RULES.checked_effect(), triggers: authored::card_2854::RULES.triggers, activated: authored::card_2854::RULES.activated, enters: authored::card_2854::RULES.enters, entry: authored::card_2854::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_2854::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mornsong Aria", oracle_id: Some("8ca2f668-2a4d-4a1e-abcc-093ccbc29295"), mana_cost: "{1}{B}{B}", type_line: "Legendary Enchantment", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2855::RULES.keywords, deck_limit: authored::card_2855::RULES.deck_limit }, effect: authored::card_2855::RULES.checked_effect(), triggers: authored::card_2855::RULES.triggers, activated: authored::card_2855::RULES.activated, enters: authored::card_2855::RULES.enters, entry: authored::card_2855::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 1 }, rules: &authored::card_2855::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mudbutton Cursetosser", oracle_id: Some("b63e5518-61f3-4cde-a799-5f3ee6aba70b"), mana_cost: "{B}", type_line: "Creature — Goblin Warlock", oracle_keywords: &["Behold"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2871::RULES.keywords, deck_limit: authored::card_2871::RULES.deck_limit }, effect: authored::card_2871::RULES.checked_effect(), triggers: authored::card_2871::RULES.triggers, activated: authored::card_2871::RULES.activated, enters: authored::card_2871::RULES.enters, entry: authored::card_2871::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_2871::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mutable Explorer", oracle_id: Some("34b93a66-de1e-4133-a479-e0d90ba94a3a"), mana_cost: "{2}{G}", type_line: "Creature — Shapeshifter", oracle_keywords: &["Changeling"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2886::RULES.keywords, deck_limit: authored::card_2886::RULES.deck_limit }, effect: authored::card_2886::RULES.checked_effect(), triggers: authored::card_2886::RULES.triggers, activated: authored::card_2886::RULES.activated, enters: authored::card_2886::RULES.enters, entry: authored::card_2886::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_2886::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nameless Inversion", oracle_id: Some("d6911456-42cb-4b23-a560-dc98784530f5"), mana_cost: "{1}{B}", type_line: "Kindred Instant — Shapeshifter", oracle_keywords: &["Changeling"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2904::RULES.keywords, deck_limit: authored::card_2904::RULES.deck_limit }, effect: authored::card_2904::RULES.checked_effect(), triggers: authored::card_2904::RULES.triggers, activated: authored::card_2904::RULES.activated, enters: authored::card_2904::RULES.enters, entry: authored::card_2904::RULES.entry, kind: 136, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_2904::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nightmare Sower", oracle_id: Some("4121b7d9-5fbe-40e2-a2a6-d7633f423b5f"), mana_cost: "{3}{B}", type_line: "Creature — Faerie Assassin", oracle_keywords: &["Flying", "Lifelink"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2939::RULES.keywords, deck_limit: authored::card_2939::RULES.deck_limit }, effect: authored::card_2939::RULES.checked_effect(), triggers: authored::card_2939::RULES.triggers, activated: authored::card_2939::RULES.activated, enters: authored::card_2939::RULES.enters, entry: authored::card_2939::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_2939::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Noggle Robber", oracle_id: Some("a2f33166-6cfc-4dc5-8edc-088bf40f06b5"), mana_cost: "{1}{R/G}{R/G}", type_line: "Creature — Noggle Rogue", oracle_keywords: &["Treasure"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2957::RULES.keywords, deck_limit: authored::card_2957::RULES.deck_limit }, effect: authored::card_2957::RULES.checked_effect(), triggers: authored::card_2957::RULES.triggers, activated: authored::card_2957::RULES.activated, enters: authored::card_2957::RULES.enters, entry: authored::card_2957::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 1 }, rules: &authored::card_2957::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Noggle the Mind", oracle_id: Some("b49efbe8-e15b-4dc7-82de-970cbce92b79"), mana_cost: "{1}{U}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant", "Flash"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2958::RULES.keywords, deck_limit: authored::card_2958::RULES.deck_limit }, effect: authored::card_2958::RULES.checked_effect(), triggers: authored::card_2958::RULES.triggers, activated: authored::card_2958::RULES.activated, enters: authored::card_2958::RULES.enters, entry: authored::card_2958::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_2958::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Oko, Lorwyn Liege", oracle_id: Some("a0c956dc-d7de-4f11-b76f-7537fbee1731"), mana_cost: "{2}{U}", type_line: "Legendary Planeswalker — Oko", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_3000::RULES.keywords, deck_limit: authored::card_3000::RULES.deck_limit }, effect: authored::card_3000::RULES.checked_effect(), triggers: authored::card_3000::RULES.triggers, activated: authored::card_3000::RULES.activated, enters: authored::card_3000::RULES.enters, entry: authored::card_3000::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_3000::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Omni-Changeling", oracle_id: Some("66d4370e-19b9-4680-9b1e-a192537bc002"), mana_cost: "{3}{U}{U}", type_line: "Creature — Shapeshifter", oracle_keywords: &["Convoke", "Changeling"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3017::RULES.keywords, deck_limit: authored::card_3017::RULES.deck_limit }, effect: authored::card_3017::RULES.checked_effect(), triggers: authored::card_3017::RULES.triggers, activated: authored::card_3017::RULES.activated, enters: authored::card_3017::RULES.enters, entry: authored::card_3017::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_3017::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Overgrown Tomb", oracle_id: Some("975ec9a3-6f20-4177-8211-82526e092538"), mana_cost: "", type_line: "Land — Swamp Forest", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3067::RULES.keywords, deck_limit: authored::card_3067::RULES.deck_limit }, effect: authored::card_3067::RULES.checked_effect(), triggers: authored::card_3067::RULES.triggers, activated: authored::card_3067::RULES.activated, enters: authored::card_3067::RULES.enters, entry: authored::card_3067::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_3067::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Perfect Intimidation", oracle_id: Some("da099c34-74b2-4db8-8583-09bf2c56606f"), mana_cost: "{3}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3126::RULES.keywords, deck_limit: authored::card_3126::RULES.deck_limit }, effect: authored::card_3126::RULES.checked_effect(), triggers: authored::card_3126::RULES.triggers, activated: authored::card_3126::RULES.activated, enters: authored::card_3126::RULES.enters, entry: authored::card_3126::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_3126::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Personify", oracle_id: Some("e1708ad9-35d4-4243-92ca-ddf9d129aa32"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3134::RULES.keywords, deck_limit: authored::card_3134::RULES.deck_limit }, effect: authored::card_3134::RULES.checked_effect(), triggers: authored::card_3134::RULES.triggers, activated: authored::card_3134::RULES.activated, enters: authored::card_3134::RULES.enters, entry: authored::card_3134::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_3134::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pestered Wellguard", oracle_id: Some("b0dbfd40-ecc5-493b-976b-bc3f62137fcf"), mana_cost: "{3}{U}", type_line: "Creature — Merfolk Soldier", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3139::RULES.keywords, deck_limit: authored::card_3139::RULES.deck_limit }, effect: authored::card_3139::RULES.checked_effect(), triggers: authored::card_3139::RULES.triggers, activated: authored::card_3139::RULES.activated, enters: authored::card_3139::RULES.enters, entry: authored::card_3139::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_3139::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pitiless Fists", oracle_id: Some("0d46a97a-b1d6-4bf3-b3ba-a5cdfd4c8bf5"), mana_cost: "{3}{G}", type_line: "Enchantment — Aura", oracle_keywords: &["Fight", "Enchant"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3176::RULES.keywords, deck_limit: authored::card_3176::RULES.deck_limit }, effect: authored::card_3176::RULES.checked_effect(), triggers: authored::card_3176::RULES.triggers, activated: authored::card_3176::RULES.activated, enters: authored::card_3176::RULES.enters, entry: authored::card_3176::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_3176::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Prideful Feastling", oracle_id: Some("faf2f368-a7e7-4427-bc03-929f294b1e03"), mana_cost: "{2}{W/B}", type_line: "Creature — Shapeshifter", oracle_keywords: &["Lifelink", "Changeling"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3229::RULES.keywords, deck_limit: authored::card_3229::RULES.deck_limit }, effect: authored::card_3229::RULES.checked_effect(), triggers: authored::card_3229::RULES.triggers, activated: authored::card_3229::RULES.activated, enters: authored::card_3229::RULES.enters, entry: authored::card_3229::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_3229::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Prismabasher", oracle_id: Some("f75be4f2-d1a7-40c7-a0e4-ba8b03556ac6"), mana_cost: "{4}{G}{G}", type_line: "Creature — Elemental", oracle_keywords: &["Trample", "Vivid"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3239::RULES.keywords, deck_limit: authored::card_3239::RULES.deck_limit }, effect: authored::card_3239::RULES.checked_effect(), triggers: authored::card_3239::RULES.triggers, activated: authored::card_3239::RULES.activated, enters: authored::card_3239::RULES.enters, entry: authored::card_3239::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 4 }, rules: &authored::card_3239::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Prismatic Undercurrents", oracle_id: Some("27a3aa64-1de7-4b0c-af23-52886e7d258a"), mana_cost: "{3}{G}", type_line: "Enchantment", oracle_keywords: &["Vivid"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3242::RULES.keywords, deck_limit: authored::card_3242::RULES.deck_limit }, effect: authored::card_3242::RULES.checked_effect(), triggers: authored::card_3242::RULES.triggers, activated: authored::card_3242::RULES.activated, enters: authored::card_3242::RULES.enters, entry: authored::card_3242::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_3242::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Protective Response", oracle_id: Some("c840b89b-81be-4644-8bb5-35d14b1bc620"), mana_cost: "{2}{W}", type_line: "Instant", oracle_keywords: &["Convoke"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3263::RULES.keywords, deck_limit: authored::card_3263::RULES.deck_limit }, effect: authored::card_3263::RULES.checked_effect(), triggers: authored::card_3263::RULES.triggers, activated: authored::card_3263::RULES.activated, enters: authored::card_3263::RULES.enters, entry: authored::card_3263::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_3263::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Puca's Eye", oracle_id: Some("499b4cf9-2aaa-45a0-8362-77b727b7f7cc"), mana_cost: "{2}", type_line: "Artifact", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3273::RULES.keywords, deck_limit: authored::card_3273::RULES.deck_limit }, effect: authored::card_3273::RULES.checked_effect(), triggers: authored::card_3273::RULES.triggers, activated: authored::card_3273::RULES.activated, enters: authored::card_3273::RULES.enters, entry: authored::card_3273::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_3273::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pummeler for Hire", oracle_id: Some("ffa23c3a-76a8-414f-aa3b-fc09aabd78c5"), mana_cost: "{4}{G}", type_line: "Creature — Giant Mercenary", oracle_keywords: &["Reach", "Vigilance", "Ward"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3279::RULES.keywords, deck_limit: authored::card_3279::RULES.deck_limit }, effect: authored::card_3279::RULES.checked_effect(), triggers: authored::card_3279::RULES.triggers, activated: authored::card_3279::RULES.activated, enters: authored::card_3279::RULES.enters, entry: authored::card_3279::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_3279::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pyrrhic Strike", oracle_id: Some("5ea1d89c-8650-4373-9835-e369587020ef"), mana_cost: "{2}{W}", type_line: "Instant", oracle_keywords: &["Blight"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3297::RULES.keywords, deck_limit: authored::card_3297::RULES.deck_limit }, effect: authored::card_3297::RULES.checked_effect(), triggers: authored::card_3297::RULES.triggers, activated: authored::card_3297::RULES.activated, enters: authored::card_3297::RULES.enters, entry: authored::card_3297::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_3297::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Raiding Schemes", oracle_id: Some("854cac11-9a22-4dea-8c1b-c49a4858a754"), mana_cost: "{3}{R}{G}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3346::RULES.keywords, deck_limit: authored::card_3346::RULES.deck_limit }, effect: authored::card_3346::RULES.checked_effect(), triggers: authored::card_3346::RULES.triggers, activated: authored::card_3346::RULES.activated, enters: authored::card_3346::RULES.enters, entry: authored::card_3346::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 3 }, rules: &authored::card_3346::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Reaping Willow", oracle_id: Some("ce60402c-34cd-44fe-ae1d-4a5404298f5b"), mana_cost: "{1}{W/B}{W/B}{W/B}", type_line: "Creature — Treefolk Cleric", oracle_keywords: &["Lifelink"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3414::RULES.keywords, deck_limit: authored::card_3414::RULES.deck_limit }, effect: authored::card_3414::RULES.checked_effect(), triggers: authored::card_3414::RULES.triggers, activated: authored::card_3414::RULES.activated, enters: authored::card_3414::RULES.enters, entry: authored::card_3414::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 3, 0, 0, 0], generic: 1 }, rules: &authored::card_3414::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Reckless Ransacking", oracle_id: Some("ebcd198e-7fbd-46e0-a6d9-ff499e541978"), mana_cost: "{1}{R}", type_line: "Instant", oracle_keywords: &["Treasure"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3422::RULES.keywords, deck_limit: authored::card_3422::RULES.deck_limit }, effect: authored::card_3422::RULES.checked_effect(), triggers: authored::card_3422::RULES.triggers, activated: authored::card_3422::RULES.activated, enters: authored::card_3422::RULES.enters, entry: authored::card_3422::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_3422::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Reluctant Dounguard", oracle_id: Some("162dcfa0-36e4-41cd-8322-08e810ff04d4"), mana_cost: "{2}{W}", type_line: "Creature — Kithkin Soldier", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3454::RULES.keywords, deck_limit: authored::card_3454::RULES.deck_limit }, effect: authored::card_3454::RULES.checked_effect(), triggers: authored::card_3454::RULES.triggers, activated: authored::card_3454::RULES.activated, enters: authored::card_3454::RULES.enters, entry: authored::card_3454::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_3454::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Requiting Hex", oracle_id: Some("eda16b31-33db-4ad2-901a-80fbe6273733"), mana_cost: "{B}", type_line: "Instant", oracle_keywords: &["Blight"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3472::RULES.keywords, deck_limit: authored::card_3472::RULES.deck_limit }, effect: authored::card_3472::RULES.checked_effect(), triggers: authored::card_3472::RULES.triggers, activated: authored::card_3472::RULES.activated, enters: authored::card_3472::RULES.enters, entry: authored::card_3472::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_3472::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Retched Wretch", oracle_id: Some("0d3b6e27-2f8b-42e0-9490-7b134e84bb6b"), mana_cost: "{2}{B}", type_line: "Creature — Goblin", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3499::RULES.keywords, deck_limit: authored::card_3499::RULES.deck_limit }, effect: authored::card_3499::RULES.checked_effect(), triggers: authored::card_3499::RULES.triggers, activated: authored::card_3499::RULES.activated, enters: authored::card_3499::RULES.enters, entry: authored::card_3499::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_3499::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rhys, the Evermore", oracle_id: Some("9f013b5d-fff0-4c50-8621-158b6dc34834"), mana_cost: "{1}{W}", type_line: "Legendary Creature — Elf Warrior", oracle_keywords: &["Flash"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_3516::RULES.keywords, deck_limit: authored::card_3516::RULES.deck_limit }, effect: authored::card_3516::RULES.checked_effect(), triggers: authored::card_3516::RULES.triggers, activated: authored::card_3516::RULES.activated, enters: authored::card_3516::RULES.enters, entry: authored::card_3516::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_3516::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rime Chill", oracle_id: Some("bad84deb-3f2c-46fd-9dcb-4e3ba9732769"), mana_cost: "{6}{U}", type_line: "Instant", oracle_keywords: &["Vivid"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3526::RULES.keywords, deck_limit: authored::card_3526::RULES.deck_limit }, effect: authored::card_3526::RULES.checked_effect(), triggers: authored::card_3526::RULES.triggers, activated: authored::card_3526::RULES.activated, enters: authored::card_3526::RULES.enters, entry: authored::card_3526::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 6 }, rules: &authored::card_3526::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rimefire Torque", oracle_id: Some("c33e99c6-189e-4dcf-8b6a-64937dbad361"), mana_cost: "{1}{U}", type_line: "Artifact", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3527::RULES.keywords, deck_limit: authored::card_3527::RULES.deck_limit }, effect: authored::card_3527::RULES.checked_effect(), triggers: authored::card_3527::RULES.triggers, activated: authored::card_3527::RULES.activated, enters: authored::card_3527::RULES.enters, entry: authored::card_3527::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_3527::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rimekin Recluse", oracle_id: Some("ad99e430-e13f-4819-a2ee-bf3332ef517d"), mana_cost: "{2}{U}", type_line: "Creature — Elemental Wizard", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3529::RULES.keywords, deck_limit: authored::card_3529::RULES.deck_limit }, effect: authored::card_3529::RULES.checked_effect(), triggers: authored::card_3529::RULES.triggers, activated: authored::card_3529::RULES.activated, enters: authored::card_3529::RULES.enters, entry: authored::card_3529::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_3529::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Riverguard's Reflexes", oracle_id: Some("0bdebad7-a05e-439a-b5a9-241a2d09f943"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3552::RULES.keywords, deck_limit: authored::card_3552::RULES.deck_limit }, effect: authored::card_3552::RULES.checked_effect(), triggers: authored::card_3552::RULES.triggers, activated: authored::card_3552::RULES.activated, enters: authored::card_3552::RULES.enters, entry: authored::card_3552::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_3552::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rooftop Percher", oracle_id: Some("3dc73517-0767-46ae-bc8d-ee378237a509"), mana_cost: "{5}", type_line: "Creature — Shapeshifter", oracle_keywords: &["Changeling", "Flying"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3583::RULES.keywords, deck_limit: authored::card_3583::RULES.deck_limit }, effect: authored::card_3583::RULES.checked_effect(), triggers: authored::card_3583::RULES.triggers, activated: authored::card_3583::RULES.activated, enters: authored::card_3583::RULES.enters, entry: authored::card_3583::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_3583::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Run Away Together", oracle_id: Some("290faa28-450e-4797-9a8f-642d8af3f82a"), mana_cost: "{1}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3617::RULES.keywords, deck_limit: authored::card_3617::RULES.deck_limit }, effect: authored::card_3617::RULES.checked_effect(), triggers: authored::card_3617::RULES.triggers, activated: authored::card_3617::RULES.activated, enters: authored::card_3617::RULES.enters, entry: authored::card_3617::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_3617::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Safewright Cavalry", oracle_id: Some("6e04a375-303e-43ba-bca1-4e959711a7f6"), mana_cost: "{3}{G}", type_line: "Creature — Elf Warrior", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3645::RULES.keywords, deck_limit: authored::card_3645::RULES.deck_limit }, effect: authored::card_3645::RULES.checked_effect(), triggers: authored::card_3645::RULES.triggers, activated: authored::card_3645::RULES.activated, enters: authored::card_3645::RULES.enters, entry: authored::card_3645::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_3645::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sanar, Innovative First-Year", oracle_id: Some("2676ba6d-e7a7-48cf-9c86-6e2a11f03096"), mana_cost: "{2}{U/R}{U/R}", type_line: "Legendary Creature — Goblin Sorcerer", oracle_keywords: &["Vivid"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_3670::RULES.keywords, deck_limit: authored::card_3670::RULES.deck_limit }, effect: authored::card_3670::RULES.checked_effect(), triggers: authored::card_3670::RULES.triggers, activated: authored::card_3670::RULES.activated, enters: authored::card_3670::RULES.enters, entry: authored::card_3670::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 2 }, rules: &authored::card_3670::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sapling Nursery", oracle_id: Some("8bcbae66-1854-480e-a449-33e5389610ab"), mana_cost: "{6}{G}{G}", type_line: "Enchantment", oracle_keywords: &["Affinity", "Landfall"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3688::RULES.keywords, deck_limit: authored::card_3688::RULES.deck_limit }, effect: authored::card_3688::RULES.checked_effect(), triggers: authored::card_3688::RULES.triggers, activated: authored::card_3688::RULES.activated, enters: authored::card_3688::RULES.enters, entry: authored::card_3688::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 6 }, rules: &authored::card_3688::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Scarblade Scout", oracle_id: Some("f6758e8f-5462-48a7-96d3-60d07b1563fc"), mana_cost: "{1}{B}", type_line: "Creature — Elf Scout", oracle_keywords: &["Lifelink", "Mill"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3711::RULES.keywords, deck_limit: authored::card_3711::RULES.deck_limit }, effect: authored::card_3711::RULES.checked_effect(), triggers: authored::card_3711::RULES.triggers, activated: authored::card_3711::RULES.activated, enters: authored::card_3711::RULES.enters, entry: authored::card_3711::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_3711::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Scarblade's Malice", oracle_id: Some("66d57851-2844-4b9d-be78-e90fc620b750"), mana_cost: "{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3712::RULES.keywords, deck_limit: authored::card_3712::RULES.deck_limit }, effect: authored::card_3712::RULES.checked_effect(), triggers: authored::card_3712::RULES.triggers, activated: authored::card_3712::RULES.activated, enters: authored::card_3712::RULES.enters, entry: authored::card_3712::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_3712::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Scuzzback Scrounger", oracle_id: Some("af38d683-77a3-4599-ad2a-1c293ae01d45"), mana_cost: "{1}{R}", type_line: "Creature — Goblin Warrior", oracle_keywords: &["Blight", "Treasure"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3744::RULES.keywords, deck_limit: authored::card_3744::RULES.deck_limit }, effect: authored::card_3744::RULES.checked_effect(), triggers: authored::card_3744::RULES.triggers, activated: authored::card_3744::RULES.activated, enters: authored::card_3744::RULES.enters, entry: authored::card_3744::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_3744::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sear", oracle_id: Some("23b11fdc-61b5-4f5e-ad80-f81b729fc91d"), mana_cost: "{1}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3747::RULES.keywords, deck_limit: authored::card_3747::RULES.deck_limit }, effect: authored::card_3747::RULES.checked_effect(), triggers: authored::card_3747::RULES.triggers, activated: authored::card_3747::RULES.activated, enters: authored::card_3747::RULES.enters, entry: authored::card_3747::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_3747::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Selfless Safewright", oracle_id: Some("ce19b337-9266-471d-bec3-49eb7f0e62ac"), mana_cost: "{3}{G}{G}", type_line: "Creature — Elf Warrior", oracle_keywords: &["Flash", "Convoke"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3783::RULES.keywords, deck_limit: authored::card_3783::RULES.deck_limit }, effect: authored::card_3783::RULES.checked_effect(), triggers: authored::card_3783::RULES.triggers, activated: authored::card_3783::RULES.activated, enters: authored::card_3783::RULES.enters, entry: authored::card_3783::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 3 }, rules: &authored::card_3783::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shadow Urchin", oracle_id: Some("86bd332f-ba61-49a4-ad31-de4d7e3638c6"), mana_cost: "{2}{B/R}", type_line: "Creature — Ouphe", oracle_keywords: &["Blight"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3805::RULES.keywords, deck_limit: authored::card_3805::RULES.deck_limit }, effect: authored::card_3805::RULES.checked_effect(), triggers: authored::card_3805::RULES.triggers, activated: authored::card_3805::RULES.activated, enters: authored::card_3805::RULES.enters, entry: authored::card_3805::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_3805::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shimmercreep", oracle_id: Some("52244c23-7680-4bed-8ef8-8d10e289d3f7"), mana_cost: "{4}{B}", type_line: "Creature — Elemental", oracle_keywords: &["Menace", "Vivid"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3831::RULES.keywords, deck_limit: authored::card_3831::RULES.deck_limit }, effect: authored::card_3831::RULES.checked_effect(), triggers: authored::card_3831::RULES.triggers, activated: authored::card_3831::RULES.activated, enters: authored::card_3831::RULES.enters, entry: authored::card_3831::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_3831::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shimmerwilds Growth", oracle_id: Some("c63402b2-1f8c-4004-82d8-48ea26bfe3fc"), mana_cost: "{1}{G}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3832::RULES.keywords, deck_limit: authored::card_3832::RULES.deck_limit }, effect: authored::card_3832::RULES.checked_effect(), triggers: authored::card_3832::RULES.triggers, activated: authored::card_3832::RULES.activated, enters: authored::card_3832::RULES.enters, entry: authored::card_3832::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_3832::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shinestriker", oracle_id: Some("1b94ee87-a2f4-47f1-9fc7-4a167cad1b3b"), mana_cost: "{4}{U}{U}", type_line: "Creature — Elemental", oracle_keywords: &["Flying", "Vivid"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3833::RULES.keywords, deck_limit: authored::card_3833::RULES.deck_limit }, effect: authored::card_3833::RULES.checked_effect(), triggers: authored::card_3833::RULES.triggers, activated: authored::card_3833::RULES.activated, enters: authored::card_3833::RULES.enters, entry: authored::card_3833::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_3833::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shore Lurker", oracle_id: Some("4288ba56-ddd0-4bd9-ba61-daf03e9f2d7f"), mana_cost: "{3}{W}", type_line: "Creature — Merfolk Scout", oracle_keywords: &["Flying", "Surveil"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3844::RULES.keywords, deck_limit: authored::card_3844::RULES.deck_limit }, effect: authored::card_3844::RULES.checked_effect(), triggers: authored::card_3844::RULES.triggers, activated: authored::card_3844::RULES.activated, enters: authored::card_3844::RULES.enters, entry: authored::card_3844::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_3844::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Silvergill Mentor", oracle_id: Some("dcf07f38-422f-46c3-aee9-50540b9c9115"), mana_cost: "{1}{U}", type_line: "Creature — Merfolk Wizard", oracle_keywords: &["Behold"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3872::RULES.keywords, deck_limit: authored::card_3872::RULES.deck_limit }, effect: authored::card_3872::RULES.checked_effect(), triggers: authored::card_3872::RULES.triggers, activated: authored::card_3872::RULES.activated, enters: authored::card_3872::RULES.enters, entry: authored::card_3872::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_3872::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Silvergill Peddler", oracle_id: Some("08688903-d9cc-4d57-ba91-14a8523551b9"), mana_cost: "{2}{U}", type_line: "Creature — Merfolk Citizen", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3873::RULES.keywords, deck_limit: authored::card_3873::RULES.deck_limit }, effect: authored::card_3873::RULES.checked_effect(), triggers: authored::card_3873::RULES.triggers, activated: authored::card_3873::RULES.activated, enters: authored::card_3873::RULES.enters, entry: authored::card_3873::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_3873::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sizzling Changeling", oracle_id: Some("60ad7aaa-8ce6-4449-8e8d-4ccf925010db"), mana_cost: "{2}{R}", type_line: "Creature — Shapeshifter", oracle_keywords: &["Changeling"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3888::RULES.keywords, deck_limit: authored::card_3888::RULES.deck_limit }, effect: authored::card_3888::RULES.checked_effect(), triggers: authored::card_3888::RULES.triggers, activated: authored::card_3888::RULES.activated, enters: authored::card_3888::RULES.enters, entry: authored::card_3888::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_3888::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Slumbering Walker", oracle_id: Some("6d972501-4174-4bf0-a26b-2edef31b3a0c"), mana_cost: "{3}{W}{W}", type_line: "Creature — Giant Warrior", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3932::RULES.keywords, deck_limit: authored::card_3932::RULES.deck_limit }, effect: authored::card_3932::RULES.checked_effect(), triggers: authored::card_3932::RULES.triggers, activated: authored::card_3932::RULES.activated, enters: authored::card_3932::RULES.enters, entry: authored::card_3932::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_3932::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Soul Immolation", oracle_id: Some("338747e8-bed8-4e60-8b19-5c2b80799477"), mana_cost: "{3}{R}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3973::RULES.keywords, deck_limit: authored::card_3973::RULES.deck_limit }, effect: authored::card_3973::RULES.checked_effect(), triggers: authored::card_3973::RULES.triggers, activated: authored::card_3973::RULES.activated, enters: authored::card_3973::RULES.enters, entry: authored::card_3973::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_3973::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Soulbright Seeker", oracle_id: Some("762679dd-4345-43c3-929b-15959443aeb0"), mana_cost: "{R}", type_line: "Creature — Elemental Sorcerer", oracle_keywords: &["Behold"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3977::RULES.keywords, deck_limit: authored::card_3977::RULES.deck_limit }, effect: authored::card_3977::RULES.checked_effect(), triggers: authored::card_3977::RULES.triggers, activated: authored::card_3977::RULES.activated, enters: authored::card_3977::RULES.enters, entry: authored::card_3977::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_3977::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sourbread Auntie", oracle_id: Some("6b087ae1-1412-4dd9-9b96-3b45be52d386"), mana_cost: "{2}{R}{R}", type_line: "Creature — Goblin Warrior", oracle_keywords: &["Blight"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3982::RULES.keywords, deck_limit: authored::card_3982::RULES.deck_limit }, effect: authored::card_3982::RULES.checked_effect(), triggers: authored::card_3982::RULES.triggers, activated: authored::card_3982::RULES.activated, enters: authored::card_3982::RULES.enters, entry: authored::card_3982::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 2 }, rules: &authored::card_3982::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spell Snare", oracle_id: Some("38877c68-b69b-4ee1-8e8f-5137a184a8f7"), mana_cost: "{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4006::RULES.keywords, deck_limit: authored::card_4006::RULES.deck_limit }, effect: authored::card_4006::RULES.checked_effect(), triggers: authored::card_4006::RULES.triggers, activated: authored::card_4006::RULES.activated, enters: authored::card_4006::RULES.enters, entry: authored::card_4006::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_4006::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spinerock Tyrant", oracle_id: Some("e35d4c62-5211-4785-b683-a83719195d87"), mana_cost: "{3}{R}{R}", type_line: "Creature — Dragon", oracle_keywords: &["Flying", "Wither"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4046::RULES.keywords, deck_limit: authored::card_4046::RULES.deck_limit }, effect: authored::card_4046::RULES.checked_effect(), triggers: authored::card_4046::RULES.triggers, activated: authored::card_4046::RULES.activated, enters: authored::card_4046::RULES.enters, entry: authored::card_4046::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_4046::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spiral into Solitude", oracle_id: Some("d8599f06-f030-4575-8497-307a4d7ec182"), mana_cost: "{1}{W}", type_line: "Enchantment — Aura", oracle_keywords: &["Blight", "Enchant"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4052::RULES.keywords, deck_limit: authored::card_4052::RULES.deck_limit }, effect: authored::card_4052::RULES.checked_effect(), triggers: authored::card_4052::RULES.triggers, activated: authored::card_4052::RULES.activated, enters: authored::card_4052::RULES.enters, entry: authored::card_4052::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_4052::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Springleaf Drum", oracle_id: Some("bdeb440d-a714-40e8-9038-f651e6ae45fb"), mana_cost: "{1}", type_line: "Artifact", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4074::RULES.keywords, deck_limit: authored::card_4074::RULES.deck_limit }, effect: authored::card_4074::RULES.checked_effect(), triggers: authored::card_4074::RULES.triggers, activated: authored::card_4074::RULES.activated, enters: authored::card_4074::RULES.enters, entry: authored::card_4074::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_4074::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spry and Mighty", oracle_id: Some("04cc9177-1ffc-4ac8-a64d-7995b4f33d23"), mana_cost: "{4}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4075::RULES.keywords, deck_limit: authored::card_4075::RULES.deck_limit }, effect: authored::card_4075::RULES.checked_effect(), triggers: authored::card_4075::RULES.triggers, activated: authored::card_4075::RULES.activated, enters: authored::card_4075::RULES.enters, entry: authored::card_4075::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_4075::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Squawkroaster", oracle_id: Some("6b79404b-2fae-41fb-994c-d4cd895e8f09"), mana_cost: "{3}{R}", type_line: "Creature — Elemental", oracle_keywords: &["Double strike", "Vivid"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4079::RULES.keywords, deck_limit: authored::card_4079::RULES.deck_limit }, effect: authored::card_4079::RULES.checked_effect(), triggers: authored::card_4079::RULES.triggers, activated: authored::card_4079::RULES.activated, enters: authored::card_4079::RULES.enters, entry: authored::card_4079::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_4079::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stalactite Dagger", oracle_id: Some("064c3269-c012-4fc7-84c3-5f147a82a03c"), mana_cost: "{2}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4088::RULES.keywords, deck_limit: authored::card_4088::RULES.deck_limit }, effect: authored::card_4088::RULES.checked_effect(), triggers: authored::card_4088::RULES.triggers, activated: authored::card_4088::RULES.activated, enters: authored::card_4088::RULES.enters, entry: authored::card_4088::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_4088::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Steam Vents", oracle_id: Some("17039058-822d-409f-938c-b727a366ba63"), mana_cost: "", type_line: "Land — Island Mountain", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4124::RULES.keywords, deck_limit: authored::card_4124::RULES.deck_limit }, effect: authored::card_4124::RULES.checked_effect(), triggers: authored::card_4124::RULES.triggers, activated: authored::card_4124::RULES.activated, enters: authored::card_4124::RULES.enters, entry: authored::card_4124::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_4124::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sting-Slinger", oracle_id: Some("945a4a4d-fdfd-4c39-9975-5b22d17a4e70"), mana_cost: "{2}{R}", type_line: "Creature — Goblin Warrior", oracle_keywords: &["Blight"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4140::RULES.keywords, deck_limit: authored::card_4140::RULES.deck_limit }, effect: authored::card_4140::RULES.checked_effect(), triggers: authored::card_4140::RULES.triggers, activated: authored::card_4140::RULES.activated, enters: authored::card_4140::RULES.enters, entry: authored::card_4140::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_4140::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stoic Grove-Guide", oracle_id: Some("96c4b51c-8a10-428c-a948-e1ba9c652bfd"), mana_cost: "{4}{B/G}", type_line: "Creature — Elf Druid", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4156::RULES.keywords, deck_limit: authored::card_4156::RULES.deck_limit }, effect: authored::card_4156::RULES.checked_effect(), triggers: authored::card_4156::RULES.triggers, activated: authored::card_4156::RULES.activated, enters: authored::card_4156::RULES.enters, entry: authored::card_4156::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_4156::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stratosoarer", oracle_id: Some("36ab41b7-bcfb-4618-bbfb-70d608dba15a"), mana_cost: "{4}{U}", type_line: "Creature — Elemental", oracle_keywords: &["Flying", "Landcycling", "Basic landcycling", "Typecycling", "Cycling"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4183::RULES.keywords, deck_limit: authored::card_4183::RULES.deck_limit }, effect: authored::card_4183::RULES.checked_effect(), triggers: authored::card_4183::RULES.triggers, activated: authored::card_4183::RULES.activated, enters: authored::card_4183::RULES.enters, entry: authored::card_4183::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_4183::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Summit Sentinel", oracle_id: Some("e7b88da3-7dd1-45f8-b555-98ad838b2917"), mana_cost: "{1}{U}", type_line: "Creature — Elemental Soldier", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4212::RULES.keywords, deck_limit: authored::card_4212::RULES.deck_limit }, effect: authored::card_4212::RULES.checked_effect(), triggers: authored::card_4212::RULES.triggers, activated: authored::card_4212::RULES.activated, enters: authored::card_4212::RULES.enters, entry: authored::card_4212::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_4212::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sun-Dappled Celebrant", oracle_id: Some("27c87371-697e-4ca6-a7f4-d99215d908bc"), mana_cost: "{4}{W}{W}", type_line: "Creature — Treefolk Cleric", oracle_keywords: &["Vigilance", "Convoke"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4233::RULES.keywords, deck_limit: authored::card_4233::RULES.deck_limit }, effect: authored::card_4233::RULES.checked_effect(), triggers: authored::card_4233::RULES.triggers, activated: authored::card_4233::RULES.activated, enters: authored::card_4233::RULES.enters, entry: authored::card_4233::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_4233::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sunderflock", oracle_id: Some("c01b221f-3993-43ab-8cde-b42fb344e2a7"), mana_cost: "{7}{U}{U}", type_line: "Creature — Elemental", oracle_keywords: &["Flying"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4237::RULES.keywords, deck_limit: authored::card_4237::RULES.deck_limit }, effect: authored::card_4237::RULES.checked_effect(), triggers: authored::card_4237::RULES.triggers, activated: authored::card_4237::RULES.activated, enters: authored::card_4237::RULES.enters, entry: authored::card_4237::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 7 }, rules: &authored::card_4237::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Surly Farrier", oracle_id: Some("ef67c170-68aa-4ada-8cee-261a4dbb1b5d"), mana_cost: "{1}{G}", type_line: "Creature — Kithkin Citizen", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4270::RULES.keywords, deck_limit: authored::card_4270::RULES.deck_limit }, effect: authored::card_4270::RULES.checked_effect(), triggers: authored::card_4270::RULES.triggers, activated: authored::card_4270::RULES.activated, enters: authored::card_4270::RULES.enters, entry: authored::card_4270::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_4270::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Swat Away", oracle_id: Some("79090b00-d920-4134-a838-fb434cf3ee4d"), mana_cost: "{2}{U}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4289::RULES.keywords, deck_limit: authored::card_4289::RULES.deck_limit }, effect: authored::card_4289::RULES.checked_effect(), triggers: authored::card_4289::RULES.triggers, activated: authored::card_4289::RULES.activated, enters: authored::card_4289::RULES.enters, entry: authored::card_4289::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_4289::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sygg's Command", oracle_id: Some("7fe5baab-b182-4cd9-bea5-912ce9b1464a"), mana_cost: "{1}{W}{U}", type_line: "Kindred Sorcery — Merfolk", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4298::RULES.keywords, deck_limit: authored::card_4298::RULES.deck_limit }, effect: authored::card_4298::RULES.checked_effect(), triggers: authored::card_4298::RULES.triggers, activated: authored::card_4298::RULES.activated, enters: authored::card_4298::RULES.enters, entry: authored::card_4298::RULES.entry, kind: 132, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_4298::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sygg, Wanderwine Wisdom", oracle_id: Some("9cc91ac5-6f2b-4fc0-b810-cdc92eebe6de"), mana_cost: "{1}{U}", type_line: "Legendary Creature — Merfolk Wizard", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4299::RULES.keywords, deck_limit: authored::card_4299::RULES.deck_limit }, effect: authored::card_4299::RULES.checked_effect(), triggers: authored::card_4299::RULES.triggers, activated: authored::card_4299::RULES.activated, enters: authored::card_4299::RULES.enters, entry: authored::card_4299::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_4299::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tam, Mindful First-Year", oracle_id: Some("096a878e-cff0-430a-90b5-031ecb9bfe1b"), mana_cost: "{1}{G/U}", type_line: "Legendary Creature — Gorgon Wizard", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4328::RULES.keywords, deck_limit: authored::card_4328::RULES.deck_limit }, effect: authored::card_4328::RULES.checked_effect(), triggers: authored::card_4328::RULES.triggers, activated: authored::card_4328::RULES.activated, enters: authored::card_4328::RULES.enters, entry: authored::card_4328::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_4328::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tanufel Rimespeaker", oracle_id: Some("bf8de96b-0a75-4459-a123-dcf95e1b89f2"), mana_cost: "{3}{U}", type_line: "Creature — Elemental Wizard", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4336::RULES.keywords, deck_limit: authored::card_4336::RULES.deck_limit }, effect: authored::card_4336::RULES.checked_effect(), triggers: authored::card_4336::RULES.triggers, activated: authored::card_4336::RULES.activated, enters: authored::card_4336::RULES.enters, entry: authored::card_4336::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_4336::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Taster of Wares", oracle_id: Some("020aae46-cdba-4c37-9c54-283727c09994"), mana_cost: "{2}{B}", type_line: "Creature — Goblin Warlock", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4343::RULES.keywords, deck_limit: authored::card_4343::RULES.deck_limit }, effect: authored::card_4343::RULES.checked_effect(), triggers: authored::card_4343::RULES.triggers, activated: authored::card_4343::RULES.activated, enters: authored::card_4343::RULES.enters, entry: authored::card_4343::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_4343::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Temple Garden", oracle_id: Some("f413a83d-a40d-434c-b20a-4c707c0527fa"), mana_cost: "", type_line: "Land — Forest Plains", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4361::RULES.keywords, deck_limit: authored::card_4361::RULES.deck_limit }, effect: authored::card_4361::RULES.checked_effect(), triggers: authored::card_4361::RULES.triggers, activated: authored::card_4361::RULES.activated, enters: authored::card_4361::RULES.enters, entry: authored::card_4361::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_4361::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Temporal Cleansing", oracle_id: Some("5f67698a-28db-43cd-aaf1-52371b0b47eb"), mana_cost: "{3}{U}", type_line: "Sorcery", oracle_keywords: &["Convoke"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4372::RULES.keywords, deck_limit: authored::card_4372::RULES.deck_limit }, effect: authored::card_4372::RULES.checked_effect(), triggers: authored::card_4372::RULES.triggers, activated: authored::card_4372::RULES.activated, enters: authored::card_4372::RULES.enters, entry: authored::card_4372::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_4372::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tend the Sprigs", oracle_id: Some("91363d71-eef0-48e8-9a68-8f363ff2790e"), mana_cost: "{2}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4379::RULES.keywords, deck_limit: authored::card_4379::RULES.deck_limit }, effect: authored::card_4379::RULES.checked_effect(), triggers: authored::card_4379::RULES.triggers, activated: authored::card_4379::RULES.activated, enters: authored::card_4379::RULES.enters, entry: authored::card_4379::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_4379::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thirst for Identity", oracle_id: Some("045ece1e-23aa-4122-8726-86b2af4345ba"), mana_cost: "{2}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4532::RULES.keywords, deck_limit: authored::card_4532::RULES.deck_limit }, effect: authored::card_4532::RULES.checked_effect(), triggers: authored::card_4532::RULES.triggers, activated: authored::card_4532::RULES.activated, enters: authored::card_4532::RULES.enters, entry: authored::card_4532::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_4532::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thoughtweft Charge", oracle_id: Some("a8cdcaa0-8e25-4c17-b5ce-16f72b535123"), mana_cost: "{1}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4550::RULES.keywords, deck_limit: authored::card_4550::RULES.deck_limit }, effect: authored::card_4550::RULES.checked_effect(), triggers: authored::card_4550::RULES.triggers, activated: authored::card_4550::RULES.activated, enters: authored::card_4550::RULES.enters, entry: authored::card_4550::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_4550::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thoughtweft Imbuer", oracle_id: Some("9dee8c0b-71e0-4a94-b411-78b29b599847"), mana_cost: "{3}{W}", type_line: "Creature — Kithkin Advisor", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4551::RULES.keywords, deck_limit: authored::card_4551::RULES.deck_limit }, effect: authored::card_4551::RULES.checked_effect(), triggers: authored::card_4551::RULES.triggers, activated: authored::card_4551::RULES.activated, enters: authored::card_4551::RULES.enters, entry: authored::card_4551::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_4551::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thoughtweft Lieutenant", oracle_id: Some("50dd9e17-6dae-4ff6-8a38-50088c71283f"), mana_cost: "{G}{W}", type_line: "Creature — Kithkin Soldier", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4552::RULES.keywords, deck_limit: authored::card_4552::RULES.deck_limit }, effect: authored::card_4552::RULES.checked_effect(), triggers: authored::card_4552::RULES.triggers, activated: authored::card_4552::RULES.activated, enters: authored::card_4552::RULES.enters, entry: authored::card_4552::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_4552::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Timid Shieldbearer", oracle_id: Some("8bef3511-ceeb-4d57-972a-ab363ecacd5b"), mana_cost: "{1}{W}", type_line: "Creature — Kithkin Soldier", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4603::RULES.keywords, deck_limit: authored::card_4603::RULES.deck_limit }, effect: authored::card_4603::RULES.checked_effect(), triggers: authored::card_4603::RULES.triggers, activated: authored::card_4603::RULES.activated, enters: authored::card_4603::RULES.enters, entry: authored::card_4603::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_4603::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tributary Vaulter", oracle_id: Some("991f4eec-cf3e-4554-ba88-c44bb0d255f0"), mana_cost: "{2}{W}", type_line: "Creature — Merfolk Warrior", oracle_keywords: &["Flying"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4678::RULES.keywords, deck_limit: authored::card_4678::RULES.deck_limit }, effect: authored::card_4678::RULES.checked_effect(), triggers: authored::card_4678::RULES.triggers, activated: authored::card_4678::RULES.activated, enters: authored::card_4678::RULES.enters, entry: authored::card_4678::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_4678::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Trystan's Command", oracle_id: Some("ecc4e230-a546-4cb4-987c-87300060bbe2"), mana_cost: "{4}{B}{G}", type_line: "Kindred Sorcery — Elf", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4696::RULES.keywords, deck_limit: authored::card_4696::RULES.deck_limit }, effect: authored::card_4696::RULES.checked_effect(), triggers: authored::card_4696::RULES.triggers, activated: authored::card_4696::RULES.activated, enters: authored::card_4696::RULES.enters, entry: authored::card_4696::RULES.entry, kind: 132, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 4 }, rules: &authored::card_4696::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Trystan, Callous Cultivator", oracle_id: Some("961d1128-a022-480c-918e-16ba0abf844b"), mana_cost: "{2}{G}", type_line: "Legendary Creature — Elf Druid", oracle_keywords: &["Deathtouch"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4697::RULES.keywords, deck_limit: authored::card_4697::RULES.deck_limit }, effect: authored::card_4697::RULES.checked_effect(), triggers: authored::card_4697::RULES.triggers, activated: authored::card_4697::RULES.activated, enters: authored::card_4697::RULES.enters, entry: authored::card_4697::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_4697::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tweeze", oracle_id: Some("9a294cbd-df18-4ee0-acaa-e31390a7f508"), mana_cost: "{2}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4714::RULES.keywords, deck_limit: authored::card_4714::RULES.deck_limit }, effect: authored::card_4714::RULES.checked_effect(), triggers: authored::card_4714::RULES.triggers, activated: authored::card_4714::RULES.activated, enters: authored::card_4714::RULES.enters, entry: authored::card_4714::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_4714::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Twilight Diviner", oracle_id: Some("05d7222b-cc08-4f1f-8e35-6058599572ba"), mana_cost: "{2}{B}", type_line: "Creature — Elf Cleric", oracle_keywords: &["Surveil"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4715::RULES.keywords, deck_limit: authored::card_4715::RULES.deck_limit }, effect: authored::card_4715::RULES.checked_effect(), triggers: authored::card_4715::RULES.triggers, activated: authored::card_4715::RULES.activated, enters: authored::card_4715::RULES.enters, entry: authored::card_4715::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_4715::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Twinflame Travelers", oracle_id: Some("341cf69a-246c-4eb5-910c-18c13a4c3dce"), mana_cost: "{2}{U}{R}", type_line: "Creature — Elemental Sorcerer", oracle_keywords: &["Flying"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4720::RULES.keywords, deck_limit: authored::card_4720::RULES.deck_limit }, effect: authored::card_4720::RULES.checked_effect(), triggers: authored::card_4720::RULES.triggers, activated: authored::card_4720::RULES.activated, enters: authored::card_4720::RULES.enters, entry: authored::card_4720::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_4720::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Unbury", oracle_id: Some("e2928d3c-b64a-443e-a1c1-fd204bb098ba"), mana_cost: "{1}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4755::RULES.keywords, deck_limit: authored::card_4755::RULES.deck_limit }, effect: authored::card_4755::RULES.checked_effect(), triggers: authored::card_4755::RULES.triggers, activated: authored::card_4755::RULES.activated, enters: authored::card_4755::RULES.enters, entry: authored::card_4755::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_4755::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Unexpected Assistance", oracle_id: Some("c452e748-8a2a-4f68-8869-e294925a8b0b"), mana_cost: "{3}{U}{U}", type_line: "Instant", oracle_keywords: &["Convoke"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4777::RULES.keywords, deck_limit: authored::card_4777::RULES.deck_limit }, effect: authored::card_4777::RULES.checked_effect(), triggers: authored::card_4777::RULES.triggers, activated: authored::card_4777::RULES.activated, enters: authored::card_4777::RULES.enters, entry: authored::card_4777::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_4777::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Unforgiving Aim", oracle_id: Some("be7e220e-272e-45ca-8265-8d78da2cd2a7"), mana_cost: "{2}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4781::RULES.keywords, deck_limit: authored::card_4781::RULES.deck_limit }, effect: authored::card_4781::RULES.checked_effect(), triggers: authored::card_4781::RULES.triggers, activated: authored::card_4781::RULES.activated, enters: authored::card_4781::RULES.enters, entry: authored::card_4781::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_4781::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Unwelcome Sprite", oracle_id: Some("d0a38e8c-c42c-4c99-8a44-d390ff2511ff"), mana_cost: "{1}{U}", type_line: "Creature — Faerie Rogue", oracle_keywords: &["Flying", "Surveil"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4809::RULES.keywords, deck_limit: authored::card_4809::RULES.deck_limit }, effect: authored::card_4809::RULES.checked_effect(), triggers: authored::card_4809::RULES.triggers, activated: authored::card_4809::RULES.activated, enters: authored::card_4809::RULES.enters, entry: authored::card_4809::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_4809::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vibrance", oracle_id: Some("52867cdd-8bf2-4cae-bb8d-0f16a18a455b"), mana_cost: "{3}{R/G}{R/G}", type_line: "Creature — Elemental Incarnation", oracle_keywords: &["Evoke"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4882::RULES.keywords, deck_limit: authored::card_4882::RULES.deck_limit }, effect: authored::card_4882::RULES.checked_effect(), triggers: authored::card_4882::RULES.triggers, activated: authored::card_4882::RULES.activated, enters: authored::card_4882::RULES.enters, entry: authored::card_4882::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 3 }, rules: &authored::card_4882::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vinebred Brawler", oracle_id: Some("5fffd840-1e6e-4f5d-b847-802f9a25eb5c"), mana_cost: "{2}{G}", type_line: "Creature — Elf Berserker", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4900::RULES.keywords, deck_limit: authored::card_4900::RULES.deck_limit }, effect: authored::card_4900::RULES.checked_effect(), triggers: authored::card_4900::RULES.triggers, activated: authored::card_4900::RULES.activated, enters: authored::card_4900::RULES.enters, entry: authored::card_4900::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_4900::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Virulent Emissary", oracle_id: Some("3d4bec90-7bbc-4385-a2b8-303c7a8d0a0f"), mana_cost: "{G}", type_line: "Creature — Elf Assassin", oracle_keywords: &["Deathtouch"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4910::RULES.keywords, deck_limit: authored::card_4910::RULES.deck_limit }, effect: authored::card_4910::RULES.checked_effect(), triggers: authored::card_4910::RULES.triggers, activated: authored::card_4910::RULES.activated, enters: authored::card_4910::RULES.enters, entry: authored::card_4910::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_4910::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Voracious Tome-Skimmer", oracle_id: Some("25b0876e-c995-486e-8536-6e68b76b9c86"), mana_cost: "{U/B}{U/B}{U/B}", type_line: "Creature — Faerie Rogue", oracle_keywords: &["Flying"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4936::RULES.keywords, deck_limit: authored::card_4936::RULES.deck_limit }, effect: authored::card_4936::RULES.checked_effect(), triggers: authored::card_4936::RULES.triggers, activated: authored::card_4936::RULES.activated, enters: authored::card_4936::RULES.enters, entry: authored::card_4936::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 3, 0, 0, 0], generic: 0 }, rules: &authored::card_4936::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wanderbrine Preacher", oracle_id: Some("4b4dcdb1-0017-494f-8d83-6706b188e575"), mana_cost: "{1}{W}", type_line: "Creature — Merfolk Cleric", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4963::RULES.keywords, deck_limit: authored::card_4963::RULES.deck_limit }, effect: authored::card_4963::RULES.checked_effect(), triggers: authored::card_4963::RULES.triggers, activated: authored::card_4963::RULES.activated, enters: authored::card_4963::RULES.enters, entry: authored::card_4963::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_4963::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wanderbrine Trapper", oracle_id: Some("915d70ac-46ce-41d0-a137-f17e7aaea87d"), mana_cost: "{W}", type_line: "Creature — Merfolk Scout", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4964::RULES.keywords, deck_limit: authored::card_4964::RULES.deck_limit }, effect: authored::card_4964::RULES.checked_effect(), triggers: authored::card_4964::RULES.triggers, activated: authored::card_4964::RULES.activated, enters: authored::card_4964::RULES.enters, entry: authored::card_4964::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_4964::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wanderwine Distracter", oracle_id: Some("6c0f6673-bc24-4c84-b4e7-736283ffd60e"), mana_cost: "{3}{U}", type_line: "Creature — Merfolk Wizard", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4967::RULES.keywords, deck_limit: authored::card_4967::RULES.deck_limit }, effect: authored::card_4967::RULES.checked_effect(), triggers: authored::card_4967::RULES.triggers, activated: authored::card_4967::RULES.activated, enters: authored::card_4967::RULES.enters, entry: authored::card_4967::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_4967::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wanderwine Farewell", oracle_id: Some("7e1da4a1-5922-4a2e-8bbc-25fbcbf20935"), mana_cost: "{5}{U}{U}", type_line: "Kindred Sorcery — Merfolk", oracle_keywords: &["Convoke"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4968::RULES.keywords, deck_limit: authored::card_4968::RULES.deck_limit }, effect: authored::card_4968::RULES.checked_effect(), triggers: authored::card_4968::RULES.triggers, activated: authored::card_4968::RULES.activated, enters: authored::card_4968::RULES.enters, entry: authored::card_4968::RULES.entry, kind: 132, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_4968::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Warren Torchmaster", oracle_id: Some("20c3c8ab-e996-462e-a1f6-87421fc3ee55"), mana_cost: "{1}{R}", type_line: "Creature — Goblin Warrior", oracle_keywords: &["Blight"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4983::RULES.keywords, deck_limit: authored::card_4983::RULES.deck_limit }, effect: authored::card_4983::RULES.checked_effect(), triggers: authored::card_4983::RULES.triggers, activated: authored::card_4983::RULES.activated, enters: authored::card_4983::RULES.enters, entry: authored::card_4983::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_4983::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wary Farmer", oracle_id: Some("63eed1f5-442f-433d-989c-397b88543162"), mana_cost: "{1}{G/W}{G/W}", type_line: "Creature — Kithkin Citizen", oracle_keywords: &["Surveil"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4988::RULES.keywords, deck_limit: authored::card_4988::RULES.deck_limit }, effect: authored::card_4988::RULES.checked_effect(), triggers: authored::card_4988::RULES.triggers, activated: authored::card_4988::RULES.activated, enters: authored::card_4988::RULES.enters, entry: authored::card_4988::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 1 }, rules: &authored::card_4988::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wild Unraveling", oracle_id: Some("dd1a4219-437b-494f-ae0e-1d3181ffcd63"), mana_cost: "{U}{U}", type_line: "Instant", oracle_keywords: &["Blight"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_5061::RULES.keywords, deck_limit: authored::card_5061::RULES.deck_limit }, effect: authored::card_5061::RULES.checked_effect(), triggers: authored::card_5061::RULES.triggers, activated: authored::card_5061::RULES.activated, enters: authored::card_5061::RULES.enters, entry: authored::card_5061::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5061::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wildvine Pummeler", oracle_id: Some("6c34674f-856b-4062-87d5-6ed73d9a9855"), mana_cost: "{6}{G}", type_line: "Creature — Giant Berserker", oracle_keywords: &["Reach", "Trample", "Vivid"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_5068::RULES.keywords, deck_limit: authored::card_5068::RULES.deck_limit }, effect: authored::card_5068::RULES.checked_effect(), triggers: authored::card_5068::RULES.triggers, activated: authored::card_5068::RULES.activated, enters: authored::card_5068::RULES.enters, entry: authored::card_5068::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 6 }, rules: &authored::card_5068::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Winnowing", oracle_id: Some("8b834f83-951b-4b5c-b9f1-3d860baa3c0e"), mana_cost: "{4}{W}{W}", type_line: "Sorcery", oracle_keywords: &["Convoke"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_5081::RULES.keywords, deck_limit: authored::card_5081::RULES.deck_limit }, effect: authored::card_5081::RULES.checked_effect(), triggers: authored::card_5081::RULES.triggers, activated: authored::card_5081::RULES.activated, enters: authored::card_5081::RULES.enters, entry: authored::card_5081::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_5081::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wistfulness", oracle_id: Some("e5e8fce4-c97a-4ae4-9583-003c565e3bd6"), mana_cost: "{3}{G/U}{G/U}", type_line: "Creature — Elemental Incarnation", oracle_keywords: &["Evoke"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_5094::RULES.keywords, deck_limit: authored::card_5094::RULES.deck_limit }, effect: authored::card_5094::RULES.checked_effect(), triggers: authored::card_5094::RULES.triggers, activated: authored::card_5094::RULES.activated, enters: authored::card_5094::RULES.enters, entry: authored::card_5094::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 3 }, rules: &authored::card_5094::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Oko, Shadowmoor Scion", oracle_id: None, mana_cost: "", type_line: "Legendary Planeswalker — Oko", oracle_keywords: &["Mill", "Transform"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_5473::RULES.keywords, deck_limit: authored::card_5473::RULES.deck_limit }, effect: authored::card_5473::RULES.checked_effect(), triggers: authored::card_5473::RULES.triggers, activated: authored::card_5473::RULES.activated, enters: authored::card_5473::RULES.enters, entry: authored::card_5473::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5473::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Brigid, Doun's Mind", oracle_id: None, mana_cost: "", type_line: "Legendary Creature — Kithkin Soldier", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_5495::RULES.keywords, deck_limit: authored::card_5495::RULES.deck_limit }, effect: authored::card_5495::RULES.checked_effect(), triggers: authored::card_5495::RULES.triggers, activated: authored::card_5495::RULES.activated, enters: authored::card_5495::RULES.enters, entry: authored::card_5495::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5495::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ashling, Rimebound", oracle_id: None, mana_cost: "", type_line: "Legendary Creature — Elemental Wizard", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_5496::RULES.keywords, deck_limit: authored::card_5496::RULES.deck_limit }, effect: authored::card_5496::RULES.checked_effect(), triggers: authored::card_5496::RULES.triggers, activated: authored::card_5496::RULES.activated, enters: authored::card_5496::RULES.enters, entry: authored::card_5496::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5496::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Trystan, Penitent Culler", oracle_id: None, mana_cost: "", type_line: "Legendary Creature — Elf Warlock", oracle_keywords: &["Deathtouch"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_5497::RULES.keywords, deck_limit: authored::card_5497::RULES.deck_limit }, effect: authored::card_5497::RULES.checked_effect(), triggers: authored::card_5497::RULES.triggers, activated: authored::card_5497::RULES.activated, enters: authored::card_5497::RULES.enters, entry: authored::card_5497::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5497::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Isilu, Carrier of Twilight", oracle_id: None, mana_cost: "", type_line: "Legendary Creature — Elemental God", oracle_keywords: &["Flying", "Lifelink"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_5498::RULES.keywords, deck_limit: authored::card_5498::RULES.deck_limit }, effect: authored::card_5498::RULES.checked_effect(), triggers: authored::card_5498::RULES.triggers, activated: authored::card_5498::RULES.activated, enters: authored::card_5498::RULES.enters, entry: authored::card_5498::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5498::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sygg, Wanderbrine Shield", oracle_id: None, mana_cost: "", type_line: "Legendary Creature — Merfolk Rogue", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_5499::RULES.keywords, deck_limit: authored::card_5499::RULES.deck_limit }, effect: authored::card_5499::RULES.checked_effect(), triggers: authored::card_5499::RULES.triggers, activated: authored::card_5499::RULES.activated, enters: authored::card_5499::RULES.enters, entry: authored::card_5499::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5499::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Grub, Notorious Auntie", oracle_id: None, mana_cost: "", type_line: "Legendary Creature — Goblin Warrior", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_5500::RULES.keywords, deck_limit: authored::card_5500::RULES.deck_limit }, effect: authored::card_5500::RULES.checked_effect(), triggers: authored::card_5500::RULES.triggers, activated: authored::card_5500::RULES.activated, enters: authored::card_5500::RULES.enters, entry: authored::card_5500::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5500::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/lluwen_worm_1_1_black_green", oracle_id: None, mana_cost: "", type_line: "Creature — Worm", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5501::RULES.keywords, deck_limit: authored::card_5501::RULES.deck_limit }, effect: authored::card_5501::RULES.checked_effect(), triggers: authored::card_5501::RULES.triggers, activated: authored::card_5501::RULES.activated, enters: authored::card_5501::RULES.enters, entry: authored::card_5501::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5501::RULES },
];
}
pub use cards::ENTRIES;
