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
pub(super) mod card_8121 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/adeline_resplendent_cathar.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8122 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/ambitious_farmhand_seasoned_cathar.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8123 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/seasoned_cathar.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8124 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/beloved_beggar_generous_soul.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8125 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/generous_soul.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8126 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/bereaved_survivor_dauntless_avenger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8127 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/dauntless_avenger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8128 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/blessed_defiance.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8129 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/borrowed_time.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8130 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/brutal_cathar_moonrage_brute.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8131 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/moonrage_brute.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8132 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/candlegrove_witch.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8133 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/candletrap.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8134 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/cathar_s_call.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8135 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/celestus_sanctifier.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8136 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/chaplain_of_alms_chapel_shieldgeist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8137 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/chapel_shieldgeist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8138 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/clarion_cathars.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8139 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/curse_of_silence.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8140 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/duelcraft_trainer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8141 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/enduring_angel_angelic_enforcer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8142 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/angelic_enforcer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8143 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/fateful_absence.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8144 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/flare_of_faith.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8145 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/gavony_dawnguard.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8146 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/gavony_silversmith.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8147 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/gavony_trapper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8148 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/hedgewitch_s_mask.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8149 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/homestead_courage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8150 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/intrepid_adversary.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8151 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/loyal_gryff.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8152 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/lunarch_veteran_luminous_phantom.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8153 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/luminous_phantom.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8154 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/mourning_patrol_morning_apparition.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8155 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/morning_apparition.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8156 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/odric_s_outrider.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8157 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/ritual_guardian.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8158 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/ritual_of_hope.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8159 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/search_party_captain.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8160 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/sigarda_s_splendor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8161 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/sigardian_savior.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8162 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/soul_guide_gryff.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8163 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/sungold_barrage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8164 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/sungold_sentinel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8165 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/sunset_revelry.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8166 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/thraben_exorcism.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8167 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/unruly_mob.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8168 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/vanquish_the_horde.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8169 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/baithook_angler_hook_haunt_drifter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8170 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/hook_haunt_drifter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8171 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/component_collector.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8172 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/consider.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8173 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/covetous_castaway_ghostly_castigator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8174 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/ghostly_castigator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8175 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/curse_of_surveillance.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8176 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/delver_of_secrets_insectile_aberration.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8177 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/insectile_aberration.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8178 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/devious_cover_up.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8179 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/dissipate.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8180 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/drownyard_amalgam.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8181 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/fading_hope.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8182 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/falcon_abomination.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8183 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/firmament_sage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8184 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/flip_the_switch.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8185 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/galedrifter_waildrifter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8186 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/waildrifter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8187 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/geistwave.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8188 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/grafted_identity.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8189 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/larder_zombie.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8190 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/lier_disciple_of_the_drowned.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8191 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/locked_in_the_cemetery.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8192 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/malevolent_hermit_benevolent_geist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8193 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/benevolent_geist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8194 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/memory_deluge.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8195 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/mysterious_tome_chilling_chronicle.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8196 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/chilling_chronicle.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8197 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/nebelgast_intruder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8198 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/ominous_roost.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8199 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/organ_hoarder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8200 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/otherworldly_gaze.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8201 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/overwhelmed_archivist_archive_haunt.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8202 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/archive_haunt.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8203 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/patrician_geist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8204 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/phantom_carriage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8205 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/poppet_stitcher_poppet_factory.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8206 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/poppet_factory.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8207 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/revenge_of_the_drowned.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8208 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/secrets_of_the_key.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8209 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/shipwreck_sifters.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8210 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/skaab_wrangler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8211 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/sludge_monster.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8212 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/spectral_adversary.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8213 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/startle.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8214 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/stormrider_spirit.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8215 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/suspicious_stowaway_seafaring_werewolf.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8216 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/seafaring_werewolf.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8217 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/triskaidekaphile.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8218 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/unblinking_observer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8219 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/vivisection.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8220 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/arrogant_outlaw.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8221 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/baneblade_scoundrel_baneclaw_marauder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8222 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/baneclaw_marauder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8223 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/bat_whisperer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8224 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/bladebrand.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8225 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/blood_pact.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8226 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/bloodline_culling.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8227 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/champion_of_the_perished.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8228 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/covert_cutpurse_covetous_geist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8229 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/covetous_geist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8230 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/crawl_from_the_cellar.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8231 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/curse_of_leeches_leeching_lurker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8232 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/leeching_lurker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8233 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/defenestrate.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8234 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/diregraf_horde.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8235 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/dreadhound.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8236 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/ecstatic_awakener_awoken_demon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8237 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/awoken_demon.rs"));
const _: () = assert!(matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8238 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/foul_play.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8239 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/ghoulish_procession.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8240 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/gisa_glorious_resurrector.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8241 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/graveyard_trespasser_graveyard_glutton.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8242 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/graveyard_glutton.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8243 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/heirloom_mirror_inherited_fiend.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8244 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/inherited_fiend.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8245 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/hobbling_zombie.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8246 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/infernal_grasp.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8247 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/jadar_ghoulcaller_of_nephalia.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8248 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/jerren_corrupted_bishop_ormendahl_the_corrupter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8249 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/ormendahl_the_corrupter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8250 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/lord_of_the_forsaken.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8251 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/mask_of_griselbrand.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8252 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/the_meathook_massacre.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8253 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/morbid_opportunist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8254 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/morkrut_behemoth.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8255 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/necrosynthesis.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8256 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/no_way_out.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8257 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/novice_occultist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8258 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/olivia_s_midnight_ambush.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8259 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/rotten_reunion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8260 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/shady_traveler_stalking_predator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8261 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/stalking_predator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8262 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/siege_zombie.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8263 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/slaughter_specialist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8264 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/tainted_adversary.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8265 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/vengeful_strangler_strangling_grasp.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8266 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/strangling_grasp.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8267 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/abandon_the_post.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8268 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/ardent_elementalist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8269 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/bloodthirsty_adversary.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8270 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/brimstone_vandal.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8271 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/burn_down_the_house.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8272 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/burn_the_accursed.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8273 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/cathartic_pyre.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8274 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/curse_of_shaken_faith.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8275 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/electric_revelation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8276 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/falkenrath_perforator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8277 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/falkenrath_pit_fighter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8278 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/famished_foragers.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8279 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/fangblade_brigand_fangblade_eviscerator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8280 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/fangblade_eviscerator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8281 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/festival_crasher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8282 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/flame_channeler_embodiment_of_flame.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8283 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/embodiment_of_flame.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8284 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/geistflame_reservoir.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8285 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/harvesttide_infiltrator_harvesttide_assailant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8286 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/harvesttide_assailant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8287 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/immolation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8288 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/lambholt_harrier.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8289 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/light_up_the_night.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8290 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/lunar_frenzy.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8291 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/moonrager_s_slash.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8292 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/moonveil_regent.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8293 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/mounted_dreadknight.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8294 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/neonate_s_rush.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8295 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/obsessive_astronomer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8296 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/pack_s_betrayal.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8297 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/play_with_fire.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8298 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/purifying_dragon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8299 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/raze_the_effigy.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8300 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/reckless_stormseeker_storm_charged_slasher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8301 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/storm_charged_slasher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8302 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/seize_the_storm.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8303 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/smoldering_egg_ashmouth_dragon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8304 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/ashmouth_dragon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8305 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/spellrune_painter_spellrune_howler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8306 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/spellrune_howler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8307 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/stolen_vitality.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8308 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/sunstreak_phoenix.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8309 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/tavern_ruffian_tavern_smasher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8310 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/tavern_smasher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8311 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/thermo_alchemist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8312 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/village_watch_village_reavers.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8313 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/village_reavers.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8314 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/voldaren_ambusher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8315 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/voldaren_stinger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8316 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/augur_of_autumn.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8317 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/bird_admirer_wing_shredder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8318 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/wing_shredder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8319 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/bounding_wolf.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8320 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/briarbridge_tracker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8321 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/brood_weaver.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8322 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/burly_breaker_dire_strain_demolisher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8323 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/dire_strain_demolisher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8324 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/candlelit_cavalry.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8325 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/clear_shot.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8326 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/consuming_blob.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8327 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/contortionist_troupe.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8328 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/dawnhart_mentor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8329 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/dawnhart_rejuvenator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8330 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/deathbonnet_sprout_deathbonnet_hulk.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8331 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/deathbonnet_hulk.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8332 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/defend_the_celestus.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8333 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/dryad_s_revival.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8334 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/duel_for_dominance.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8335 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/eccentric_farmer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8336 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/harvesttide_sentry.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8337 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/hound_tamer_untamed_pup.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8338 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/untamed_pup.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8339 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/howl_of_the_hunt.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8340 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/might_of_the_old_ways.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8341 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/outland_liberator_frenzied_trapbreaker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8342 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/frenzied_trapbreaker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8343 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/path_to_the_festival.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8344 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/pestilent_wolf.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8345 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/plummet.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8346 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/primal_adversary.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8347 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/return_to_nature.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8348 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/rise_of_the_ants.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8349 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/saryth_the_viper_s_fang.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8350 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/shadowbeast_sighting.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8351 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/storm_the_festival.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8352 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/tapping_at_the_window.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8353 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/timberland_guide.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8354 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/tireless_hauler_dire_strain_brawler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8355 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/dire_strain_brawler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8356 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/tovolar_s_huntmaster_tovolar_s_packleader.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8357 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/tovolar_s_packleader.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8358 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/turn_the_earth.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8359 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/unnatural_growth.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8360 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/willow_geist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8361 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/wrenn_and_seven.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8362 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/angelfire_ignition.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8363 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/arcane_infusion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8364 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/arlinn_the_pack_s_hope_arlinn_the_moon_s_fury.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8365 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/arlinn_the_moon_s_fury.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8366 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/bladestitched_skaab.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8367 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/can_t_stay_away.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8368 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/corpse_cobble.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8369 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/croaking_counterpart.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8370 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/dawnhart_wardens.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8371 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/dennick_pious_apprentice_dennick_pious_apparition.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8372 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/dennick_pious_apparition.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8373 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/devoted_grafkeeper_departed_soulkeeper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8374 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/departed_soulkeeper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8375 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/dire_strain_rampage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8376 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/diregraf_rebirth.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8377 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/faithful_mending.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8378 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/fleshtaker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8379 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/florian_voldaren_scion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8380 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/galvanic_iteration.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8381 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/ghoulcaller_s_harvest.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8382 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/grizzly_ghoul.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8383 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/hallowed_respite.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8384 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/hungry_for_more.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8385 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/join_the_dance.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8386 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/katilda_dawnhart_prime.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8387 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/kessig_naturalist_lord_of_the_ulvenwald.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8388 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/lord_of_the_ulvenwald.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8389 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/liesa_forgotten_archangel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8390 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/ludevic_necrogenius_olag_ludevic_s_hubris.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8391 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/olag_ludevic_s_hubris.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8392 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/old_stickfingers.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8393 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/rem_karolus_stalwart_slayer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8394 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/rite_of_harmony.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8395 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/rite_of_oblivion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8396 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/rootcoil_creeper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8397 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/sacred_fire.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8398 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/sigarda_champion_of_light.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8399 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/siphon_insight.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8400 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/slogurk_the_overslime.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8401 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/storm_skreelix.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8402 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/sunrise_cavalier.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8403 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/teferi_who_slows_the_sunset.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8404 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/tovolar_dire_overlord_tovolar_the_midnight_scourge.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8405 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/tovolar_the_midnight_scourge.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8406 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/unnatural_moonrise.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8407 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/vadrik_astral_archmage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8408 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/vampire_socialite.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8409 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/wake_to_slaughter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8410 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/winterthorn_blessing.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8411 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/the_celestus.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8412 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/crossroads_candleguide.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8413 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/jack_o_lantern.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8414 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/moonsilver_key.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8415 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/mystic_skull_mystic_monstrosity.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8416 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/mystic_monstrosity.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8417 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/pithing_needle.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8418 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/silver_bolt.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8419 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/stuffed_bear.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8420 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/field_of_ruin.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8421 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/hostile_hostel_creeping_inn.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8422 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/mid/creeping_inn.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
}
#[rustfmt::skip]
pub static ENTRIES: [CatalogueEntry; 302] = [
CatalogueEntry { definition: Definition { info: CardInfo { name: "Adeline, Resplendent Cathar", oracle_id: Some("38515f89-348b-4cf3-b7bd-1f6fe4ce2fba"), mana_cost: "{1}{W}{W}", type_line: "Legendary Creature — Human Knight", oracle_keywords: &["Vigilance"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8121::RULES.keywords, deck_limit: authored::card_8121::RULES.deck_limit }, effect: authored::card_8121::RULES.checked_effect(), triggers: authored::card_8121::RULES.triggers, activated: authored::card_8121::RULES.activated, enters: authored::card_8121::RULES.enters, entry: authored::card_8121::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8121::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ambitious Farmhand", oracle_id: Some("b85e7ab2-6f57-4b65-8c16-034b342996f0"), mana_cost: "{1}{W}", type_line: "Creature — Human Peasant", oracle_keywords: &["Transform", "Coven"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8122::RULES.keywords, deck_limit: authored::card_8122::RULES.deck_limit }, effect: authored::card_8122::RULES.checked_effect(), triggers: authored::card_8122::RULES.triggers, activated: authored::card_8122::RULES.activated, enters: authored::card_8122::RULES.enters, entry: authored::card_8122::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8122::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Seasoned Cathar", oracle_id: None, mana_cost: "", type_line: "Creature — Human Knight", oracle_keywords: &["Lifelink"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8123::RULES.keywords, deck_limit: authored::card_8123::RULES.deck_limit }, effect: authored::card_8123::RULES.checked_effect(), triggers: authored::card_8123::RULES.triggers, activated: authored::card_8123::RULES.activated, enters: authored::card_8123::RULES.enters, entry: authored::card_8123::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8123::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Beloved Beggar", oracle_id: Some("74c9cc13-c03f-4322-82af-b7bce1f2a0d8"), mana_cost: "{1}{W}", type_line: "Creature — Human Peasant", oracle_keywords: &["Transform", "Disturb"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8124::RULES.keywords, deck_limit: authored::card_8124::RULES.deck_limit }, effect: authored::card_8124::RULES.checked_effect(), triggers: authored::card_8124::RULES.triggers, activated: authored::card_8124::RULES.activated, enters: authored::card_8124::RULES.enters, entry: authored::card_8124::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8124::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Generous Soul", oracle_id: None, mana_cost: "", type_line: "Creature — Spirit", oracle_keywords: &["Flying", "Vigilance"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8125::RULES.keywords, deck_limit: authored::card_8125::RULES.deck_limit }, effect: authored::card_8125::RULES.checked_effect(), triggers: authored::card_8125::RULES.triggers, activated: authored::card_8125::RULES.activated, enters: authored::card_8125::RULES.enters, entry: authored::card_8125::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8125::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bereaved Survivor", oracle_id: Some("bfa60dd1-fcc8-4126-ab7a-4695c74f5bce"), mana_cost: "{2}{W}", type_line: "Creature — Human Peasant", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8126::RULES.keywords, deck_limit: authored::card_8126::RULES.deck_limit }, effect: authored::card_8126::RULES.checked_effect(), triggers: authored::card_8126::RULES.triggers, activated: authored::card_8126::RULES.activated, enters: authored::card_8126::RULES.enters, entry: authored::card_8126::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8126::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dauntless Avenger", oracle_id: None, mana_cost: "", type_line: "Creature — Human Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8127::RULES.keywords, deck_limit: authored::card_8127::RULES.deck_limit }, effect: authored::card_8127::RULES.checked_effect(), triggers: authored::card_8127::RULES.triggers, activated: authored::card_8127::RULES.activated, enters: authored::card_8127::RULES.enters, entry: authored::card_8127::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8127::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Blessed Defiance", oracle_id: Some("04e3d36f-5dec-422c-a371-15e135fdface"), mana_cost: "{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8128::RULES.keywords, deck_limit: authored::card_8128::RULES.deck_limit }, effect: authored::card_8128::RULES.checked_effect(), triggers: authored::card_8128::RULES.triggers, activated: authored::card_8128::RULES.activated, enters: authored::card_8128::RULES.enters, entry: authored::card_8128::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8128::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Borrowed Time", oracle_id: Some("f1ac4e0e-5633-46e4-9a21-d3924e481d13"), mana_cost: "{2}{W}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8129::RULES.keywords, deck_limit: authored::card_8129::RULES.deck_limit }, effect: authored::card_8129::RULES.checked_effect(), triggers: authored::card_8129::RULES.triggers, activated: authored::card_8129::RULES.activated, enters: authored::card_8129::RULES.enters, entry: authored::card_8129::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8129::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Brutal Cathar", oracle_id: Some("1ed2d8e0-462b-468e-8fd3-1f3c6d99fb8a"), mana_cost: "{2}{W}", type_line: "Creature — Human Soldier Werewolf", oracle_keywords: &["Transform", "Daybound"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8130::RULES.keywords, deck_limit: authored::card_8130::RULES.deck_limit }, effect: authored::card_8130::RULES.checked_effect(), triggers: authored::card_8130::RULES.triggers, activated: authored::card_8130::RULES.activated, enters: authored::card_8130::RULES.enters, entry: authored::card_8130::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8130::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Moonrage Brute", oracle_id: None, mana_cost: "", type_line: "Creature — Werewolf", oracle_keywords: &["Transform", "First strike", "Ward", "Nightbound"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8131::RULES.keywords, deck_limit: authored::card_8131::RULES.deck_limit }, effect: authored::card_8131::RULES.checked_effect(), triggers: authored::card_8131::RULES.triggers, activated: authored::card_8131::RULES.activated, enters: authored::card_8131::RULES.enters, entry: authored::card_8131::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8131::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Candlegrove Witch", oracle_id: Some("95f47e9b-0290-4ec4-a1ba-bc5a432ffab2"), mana_cost: "{1}{W}", type_line: "Creature — Human Warlock", oracle_keywords: &["Coven"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8132::RULES.keywords, deck_limit: authored::card_8132::RULES.deck_limit }, effect: authored::card_8132::RULES.checked_effect(), triggers: authored::card_8132::RULES.triggers, activated: authored::card_8132::RULES.activated, enters: authored::card_8132::RULES.enters, entry: authored::card_8132::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8132::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Candletrap", oracle_id: Some("089788ce-d06c-4a85-915c-82e2cb5b0103"), mana_cost: "{W}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant", "Coven"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8133::RULES.keywords, deck_limit: authored::card_8133::RULES.deck_limit }, effect: authored::card_8133::RULES.checked_effect(), triggers: authored::card_8133::RULES.triggers, activated: authored::card_8133::RULES.activated, enters: authored::card_8133::RULES.enters, entry: authored::card_8133::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8133::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cathar's Call", oracle_id: Some("433e92d2-899a-4eed-98b9-80de5d25494b"), mana_cost: "{2}{W}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8134::RULES.keywords, deck_limit: authored::card_8134::RULES.deck_limit }, effect: authored::card_8134::RULES.checked_effect(), triggers: authored::card_8134::RULES.triggers, activated: authored::card_8134::RULES.activated, enters: authored::card_8134::RULES.enters, entry: authored::card_8134::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8134::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Celestus Sanctifier", oracle_id: Some("6885aa03-fbfe-4c2e-a785-0865788574b4"), mana_cost: "{2}{W}", type_line: "Creature — Human Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8135::RULES.keywords, deck_limit: authored::card_8135::RULES.deck_limit }, effect: authored::card_8135::RULES.checked_effect(), triggers: authored::card_8135::RULES.triggers, activated: authored::card_8135::RULES.activated, enters: authored::card_8135::RULES.enters, entry: authored::card_8135::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8135::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Chaplain of Alms", oracle_id: Some("c21d1ca3-3d19-4b4d-bbfa-07b5b7bcea4b"), mana_cost: "{W}", type_line: "Creature — Human Cleric", oracle_keywords: &["Transform", "First strike", "Ward", "Disturb"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8136::RULES.keywords, deck_limit: authored::card_8136::RULES.deck_limit }, effect: authored::card_8136::RULES.checked_effect(), triggers: authored::card_8136::RULES.triggers, activated: authored::card_8136::RULES.activated, enters: authored::card_8136::RULES.enters, entry: authored::card_8136::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8136::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Chapel Shieldgeist", oracle_id: None, mana_cost: "", type_line: "Creature — Spirit Cleric", oracle_keywords: &["Flying", "First strike"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8137::RULES.keywords, deck_limit: authored::card_8137::RULES.deck_limit }, effect: authored::card_8137::RULES.checked_effect(), triggers: authored::card_8137::RULES.triggers, activated: authored::card_8137::RULES.activated, enters: authored::card_8137::RULES.enters, entry: authored::card_8137::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8137::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Clarion Cathars", oracle_id: Some("193f9b12-ee34-40c2-9315-6794416a4f62"), mana_cost: "{3}{W}", type_line: "Creature — Human Knight", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8138::RULES.keywords, deck_limit: authored::card_8138::RULES.deck_limit }, effect: authored::card_8138::RULES.checked_effect(), triggers: authored::card_8138::RULES.triggers, activated: authored::card_8138::RULES.activated, enters: authored::card_8138::RULES.enters, entry: authored::card_8138::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_8138::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Curse of Silence", oracle_id: Some("36e267c5-ea98-4e26-b2b4-3faa05493eb4"), mana_cost: "{W}", type_line: "Enchantment — Aura Curse", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8139::RULES.keywords, deck_limit: authored::card_8139::RULES.deck_limit }, effect: authored::card_8139::RULES.checked_effect(), triggers: authored::card_8139::RULES.triggers, activated: authored::card_8139::RULES.activated, enters: authored::card_8139::RULES.enters, entry: authored::card_8139::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8139::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Duelcraft Trainer", oracle_id: Some("81713b4d-85df-4b2c-9673-4f5162590149"), mana_cost: "{3}{W}", type_line: "Creature — Human Soldier", oracle_keywords: &["First strike", "Coven"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8140::RULES.keywords, deck_limit: authored::card_8140::RULES.deck_limit }, effect: authored::card_8140::RULES.checked_effect(), triggers: authored::card_8140::RULES.triggers, activated: authored::card_8140::RULES.activated, enters: authored::card_8140::RULES.enters, entry: authored::card_8140::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_8140::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Enduring Angel", oracle_id: Some("93d1e21b-7326-4aad-9f6e-e0e391845a18"), mana_cost: "{2}{W}{W}{W}", type_line: "Creature — Angel", oracle_keywords: &["Flying", "Transform", "Double strike"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8141::RULES.keywords, deck_limit: authored::card_8141::RULES.deck_limit }, effect: authored::card_8141::RULES.checked_effect(), triggers: authored::card_8141::RULES.triggers, activated: authored::card_8141::RULES.activated, enters: authored::card_8141::RULES.enters, entry: authored::card_8141::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [3, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8141::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Angelic Enforcer", oracle_id: None, mana_cost: "", type_line: "Creature — Angel", oracle_keywords: &["Flying", "Double"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8142::RULES.keywords, deck_limit: authored::card_8142::RULES.deck_limit }, effect: authored::card_8142::RULES.checked_effect(), triggers: authored::card_8142::RULES.triggers, activated: authored::card_8142::RULES.activated, enters: authored::card_8142::RULES.enters, entry: authored::card_8142::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8142::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fateful Absence", oracle_id: Some("35bba442-1aec-4d33-b502-4c580d61644b"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &["Investigate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8143::RULES.keywords, deck_limit: authored::card_8143::RULES.deck_limit }, effect: authored::card_8143::RULES.checked_effect(), triggers: authored::card_8143::RULES.triggers, activated: authored::card_8143::RULES.activated, enters: authored::card_8143::RULES.enters, entry: authored::card_8143::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8143::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Flare of Faith", oracle_id: Some("13ebe447-1f8f-4b12-9e35-9d334a863c19"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8144::RULES.keywords, deck_limit: authored::card_8144::RULES.deck_limit }, effect: authored::card_8144::RULES.checked_effect(), triggers: authored::card_8144::RULES.triggers, activated: authored::card_8144::RULES.activated, enters: authored::card_8144::RULES.enters, entry: authored::card_8144::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8144::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gavony Dawnguard", oracle_id: Some("2788cc1e-18b6-4506-be4c-f4056600e33c"), mana_cost: "{1}{W}{W}", type_line: "Creature — Human Soldier", oracle_keywords: &["Ward"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8145::RULES.keywords, deck_limit: authored::card_8145::RULES.deck_limit }, effect: authored::card_8145::RULES.checked_effect(), triggers: authored::card_8145::RULES.triggers, activated: authored::card_8145::RULES.activated, enters: authored::card_8145::RULES.enters, entry: authored::card_8145::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8145::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gavony Silversmith", oracle_id: Some("a0ee4faa-1ab0-4b4f-a564-ee2358500daf"), mana_cost: "{3}{W}", type_line: "Creature — Human Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8146::RULES.keywords, deck_limit: authored::card_8146::RULES.deck_limit }, effect: authored::card_8146::RULES.checked_effect(), triggers: authored::card_8146::RULES.triggers, activated: authored::card_8146::RULES.activated, enters: authored::card_8146::RULES.enters, entry: authored::card_8146::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_8146::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gavony Trapper", oracle_id: Some("d4da20c7-ae4a-44c6-8f03-9e719ccee8c9"), mana_cost: "{W}", type_line: "Creature — Human Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8147::RULES.keywords, deck_limit: authored::card_8147::RULES.deck_limit }, effect: authored::card_8147::RULES.checked_effect(), triggers: authored::card_8147::RULES.triggers, activated: authored::card_8147::RULES.activated, enters: authored::card_8147::RULES.enters, entry: authored::card_8147::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8147::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hedgewitch's Mask", oracle_id: Some("c74f6a83-a280-450e-969d-6b3fa28c8744"), mana_cost: "{W}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8148::RULES.keywords, deck_limit: authored::card_8148::RULES.deck_limit }, effect: authored::card_8148::RULES.checked_effect(), triggers: authored::card_8148::RULES.triggers, activated: authored::card_8148::RULES.activated, enters: authored::card_8148::RULES.enters, entry: authored::card_8148::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8148::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Homestead Courage", oracle_id: Some("203eb24c-f135-44e2-bdae-80b7b3d0fb15"), mana_cost: "{W}", type_line: "Sorcery", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8149::RULES.keywords, deck_limit: authored::card_8149::RULES.deck_limit }, effect: authored::card_8149::RULES.checked_effect(), triggers: authored::card_8149::RULES.triggers, activated: authored::card_8149::RULES.activated, enters: authored::card_8149::RULES.enters, entry: authored::card_8149::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8149::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Intrepid Adversary", oracle_id: Some("b72fde5e-862a-45e8-9880-f2c16975a9ac"), mana_cost: "{1}{W}", type_line: "Creature — Human Scout", oracle_keywords: &["Lifelink"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8150::RULES.keywords, deck_limit: authored::card_8150::RULES.deck_limit }, effect: authored::card_8150::RULES.checked_effect(), triggers: authored::card_8150::RULES.triggers, activated: authored::card_8150::RULES.activated, enters: authored::card_8150::RULES.enters, entry: authored::card_8150::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8150::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Loyal Gryff", oracle_id: Some("f5c07218-c8bf-4990-a366-f3c065d0b30c"), mana_cost: "{2}{W}", type_line: "Creature — Hippogriff", oracle_keywords: &["Flying", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8151::RULES.keywords, deck_limit: authored::card_8151::RULES.deck_limit }, effect: authored::card_8151::RULES.checked_effect(), triggers: authored::card_8151::RULES.triggers, activated: authored::card_8151::RULES.activated, enters: authored::card_8151::RULES.enters, entry: authored::card_8151::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8151::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lunarch Veteran", oracle_id: Some("0761a0e7-d443-4bab-bb15-307c83d4a6a1"), mana_cost: "{W}", type_line: "Creature — Human Cleric", oracle_keywords: &["Transform", "Disturb"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8152::RULES.keywords, deck_limit: authored::card_8152::RULES.deck_limit }, effect: authored::card_8152::RULES.checked_effect(), triggers: authored::card_8152::RULES.triggers, activated: authored::card_8152::RULES.activated, enters: authored::card_8152::RULES.enters, entry: authored::card_8152::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8152::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Luminous Phantom", oracle_id: None, mana_cost: "", type_line: "Creature — Spirit Cleric", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8153::RULES.keywords, deck_limit: authored::card_8153::RULES.deck_limit }, effect: authored::card_8153::RULES.checked_effect(), triggers: authored::card_8153::RULES.triggers, activated: authored::card_8153::RULES.activated, enters: authored::card_8153::RULES.enters, entry: authored::card_8153::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8153::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mourning Patrol", oracle_id: Some("600db821-4210-4996-a3f7-e05a143e50c2"), mana_cost: "{2}{W}", type_line: "Creature — Human Soldier", oracle_keywords: &["Vigilance", "Transform", "Disturb"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8154::RULES.keywords, deck_limit: authored::card_8154::RULES.deck_limit }, effect: authored::card_8154::RULES.checked_effect(), triggers: authored::card_8154::RULES.triggers, activated: authored::card_8154::RULES.activated, enters: authored::card_8154::RULES.enters, entry: authored::card_8154::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8154::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Morning Apparition", oracle_id: None, mana_cost: "", type_line: "Creature — Spirit Soldier", oracle_keywords: &["Flying", "Vigilance"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8155::RULES.keywords, deck_limit: authored::card_8155::RULES.deck_limit }, effect: authored::card_8155::RULES.checked_effect(), triggers: authored::card_8155::RULES.triggers, activated: authored::card_8155::RULES.activated, enters: authored::card_8155::RULES.enters, entry: authored::card_8155::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8155::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Odric's Outrider", oracle_id: Some("a5a9a314-81a0-4b11-9cf9-daeaea98b33c"), mana_cost: "{3}{W}", type_line: "Creature — Human Knight", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8156::RULES.keywords, deck_limit: authored::card_8156::RULES.deck_limit }, effect: authored::card_8156::RULES.checked_effect(), triggers: authored::card_8156::RULES.triggers, activated: authored::card_8156::RULES.activated, enters: authored::card_8156::RULES.enters, entry: authored::card_8156::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_8156::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ritual Guardian", oracle_id: Some("9f4719f2-0eab-464b-9ae5-2b96717ae08d"), mana_cost: "{2}{W}", type_line: "Creature — Human Soldier", oracle_keywords: &["Coven"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8157::RULES.keywords, deck_limit: authored::card_8157::RULES.deck_limit }, effect: authored::card_8157::RULES.checked_effect(), triggers: authored::card_8157::RULES.triggers, activated: authored::card_8157::RULES.activated, enters: authored::card_8157::RULES.enters, entry: authored::card_8157::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8157::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ritual of Hope", oracle_id: Some("8afe3d28-be3e-416c-9457-8a2af85b2eec"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &["Coven"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8158::RULES.keywords, deck_limit: authored::card_8158::RULES.deck_limit }, effect: authored::card_8158::RULES.checked_effect(), triggers: authored::card_8158::RULES.triggers, activated: authored::card_8158::RULES.activated, enters: authored::card_8158::RULES.enters, entry: authored::card_8158::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8158::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Search Party Captain", oracle_id: Some("8721b0a6-52ff-4749-92db-82bb36f5a73e"), mana_cost: "{3}{W}", type_line: "Creature — Human Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8159::RULES.keywords, deck_limit: authored::card_8159::RULES.deck_limit }, effect: authored::card_8159::RULES.checked_effect(), triggers: authored::card_8159::RULES.triggers, activated: authored::card_8159::RULES.activated, enters: authored::card_8159::RULES.enters, entry: authored::card_8159::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_8159::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sigarda's Splendor", oracle_id: Some("71a3d0ce-052b-41eb-a70f-0c716149a55f"), mana_cost: "{2}{W}{W}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8160::RULES.keywords, deck_limit: authored::card_8160::RULES.deck_limit }, effect: authored::card_8160::RULES.checked_effect(), triggers: authored::card_8160::RULES.triggers, activated: authored::card_8160::RULES.activated, enters: authored::card_8160::RULES.enters, entry: authored::card_8160::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8160::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sigardian Savior", oracle_id: Some("14bc9e20-a6ad-4eca-8c5c-5459ce078d9a"), mana_cost: "{3}{W}{W}", type_line: "Creature — Angel", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8161::RULES.keywords, deck_limit: authored::card_8161::RULES.deck_limit }, effect: authored::card_8161::RULES.checked_effect(), triggers: authored::card_8161::RULES.triggers, activated: authored::card_8161::RULES.activated, enters: authored::card_8161::RULES.enters, entry: authored::card_8161::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_8161::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Soul-Guide Gryff", oracle_id: Some("e26a08de-6108-4051-9c42-b5ce9dd8b533"), mana_cost: "{4}{W}", type_line: "Creature — Hippogriff Spirit", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8162::RULES.keywords, deck_limit: authored::card_8162::RULES.deck_limit }, effect: authored::card_8162::RULES.checked_effect(), triggers: authored::card_8162::RULES.triggers, activated: authored::card_8162::RULES.activated, enters: authored::card_8162::RULES.enters, entry: authored::card_8162::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_8162::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sungold Barrage", oracle_id: Some("2a33d0ea-9b19-4fde-8e7a-2a9d17f716ea"), mana_cost: "{2}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8163::RULES.keywords, deck_limit: authored::card_8163::RULES.deck_limit }, effect: authored::card_8163::RULES.checked_effect(), triggers: authored::card_8163::RULES.triggers, activated: authored::card_8163::RULES.activated, enters: authored::card_8163::RULES.enters, entry: authored::card_8163::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8163::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sungold Sentinel", oracle_id: Some("410f5067-3380-4afb-9881-4b3bf0268493"), mana_cost: "{1}{W}", type_line: "Creature — Human Soldier", oracle_keywords: &["Coven"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8164::RULES.keywords, deck_limit: authored::card_8164::RULES.deck_limit }, effect: authored::card_8164::RULES.checked_effect(), triggers: authored::card_8164::RULES.triggers, activated: authored::card_8164::RULES.activated, enters: authored::card_8164::RULES.enters, entry: authored::card_8164::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8164::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sunset Revelry", oracle_id: Some("65779f3b-7fc5-4847-99d7-78f697d34c3d"), mana_cost: "{1}{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8165::RULES.keywords, deck_limit: authored::card_8165::RULES.deck_limit }, effect: authored::card_8165::RULES.checked_effect(), triggers: authored::card_8165::RULES.triggers, activated: authored::card_8165::RULES.activated, enters: authored::card_8165::RULES.enters, entry: authored::card_8165::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8165::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thraben Exorcism", oracle_id: Some("b43e25d8-1c8b-4316-84f3-c4ec6f77092e"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8166::RULES.keywords, deck_limit: authored::card_8166::RULES.deck_limit }, effect: authored::card_8166::RULES.checked_effect(), triggers: authored::card_8166::RULES.triggers, activated: authored::card_8166::RULES.activated, enters: authored::card_8166::RULES.enters, entry: authored::card_8166::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8166::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Unruly Mob", oracle_id: Some("05d0b904-a680-4f2f-aaa1-e227a7fe7e79"), mana_cost: "{1}{W}", type_line: "Creature — Human", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8167::RULES.keywords, deck_limit: authored::card_8167::RULES.deck_limit }, effect: authored::card_8167::RULES.checked_effect(), triggers: authored::card_8167::RULES.triggers, activated: authored::card_8167::RULES.activated, enters: authored::card_8167::RULES.enters, entry: authored::card_8167::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8167::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vanquish the Horde", oracle_id: Some("a332e80a-dc51-4dc6-bc85-e114a1c6fdb8"), mana_cost: "{6}{W}{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8168::RULES.keywords, deck_limit: authored::card_8168::RULES.deck_limit }, effect: authored::card_8168::RULES.checked_effect(), triggers: authored::card_8168::RULES.triggers, activated: authored::card_8168::RULES.activated, enters: authored::card_8168::RULES.enters, entry: authored::card_8168::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 6 }, rules: &authored::card_8168::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Baithook Angler", oracle_id: Some("c6bb4b41-8dae-429a-b928-ae9d39c74711"), mana_cost: "{1}{U}", type_line: "Creature — Human Peasant", oracle_keywords: &["Transform", "Disturb"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8169::RULES.keywords, deck_limit: authored::card_8169::RULES.deck_limit }, effect: authored::card_8169::RULES.checked_effect(), triggers: authored::card_8169::RULES.triggers, activated: authored::card_8169::RULES.activated, enters: authored::card_8169::RULES.enters, entry: authored::card_8169::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8169::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hook-Haunt Drifter", oracle_id: None, mana_cost: "", type_line: "Creature — Spirit", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8170::RULES.keywords, deck_limit: authored::card_8170::RULES.deck_limit }, effect: authored::card_8170::RULES.checked_effect(), triggers: authored::card_8170::RULES.triggers, activated: authored::card_8170::RULES.activated, enters: authored::card_8170::RULES.enters, entry: authored::card_8170::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8170::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Component Collector", oracle_id: Some("6950ab0f-f448-4ed1-9dd4-868cc79a5982"), mana_cost: "{2}{U}", type_line: "Creature — Homunculus", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8171::RULES.keywords, deck_limit: authored::card_8171::RULES.deck_limit }, effect: authored::card_8171::RULES.checked_effect(), triggers: authored::card_8171::RULES.triggers, activated: authored::card_8171::RULES.activated, enters: authored::card_8171::RULES.enters, entry: authored::card_8171::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8171::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Consider", oracle_id: Some("4c9bcba6-87b5-4fb3-97ee-6fe5b739337d"), mana_cost: "{U}", type_line: "Instant", oracle_keywords: &["Surveil"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8172::RULES.keywords, deck_limit: authored::card_8172::RULES.deck_limit }, effect: authored::card_8172::RULES.checked_effect(), triggers: authored::card_8172::RULES.triggers, activated: authored::card_8172::RULES.activated, enters: authored::card_8172::RULES.enters, entry: authored::card_8172::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8172::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Covetous Castaway", oracle_id: Some("8f3e6554-eb8a-4096-81a3-2411186d9cb4"), mana_cost: "{1}{U}", type_line: "Creature — Human", oracle_keywords: &["Transform", "Mill", "Disturb"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8173::RULES.keywords, deck_limit: authored::card_8173::RULES.deck_limit }, effect: authored::card_8173::RULES.checked_effect(), triggers: authored::card_8173::RULES.triggers, activated: authored::card_8173::RULES.activated, enters: authored::card_8173::RULES.enters, entry: authored::card_8173::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8173::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ghostly Castigator", oracle_id: None, mana_cost: "", type_line: "Creature — Spirit", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8174::RULES.keywords, deck_limit: authored::card_8174::RULES.deck_limit }, effect: authored::card_8174::RULES.checked_effect(), triggers: authored::card_8174::RULES.triggers, activated: authored::card_8174::RULES.activated, enters: authored::card_8174::RULES.enters, entry: authored::card_8174::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8174::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Curse of Surveillance", oracle_id: Some("4fd061f2-7269-4eea-bc7c-95a123893efa"), mana_cost: "{4}{U}", type_line: "Enchantment — Aura Curse", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8175::RULES.keywords, deck_limit: authored::card_8175::RULES.deck_limit }, effect: authored::card_8175::RULES.checked_effect(), triggers: authored::card_8175::RULES.triggers, activated: authored::card_8175::RULES.activated, enters: authored::card_8175::RULES.enters, entry: authored::card_8175::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_8175::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Delver of Secrets", oracle_id: Some("edd531b9-f615-4399-8c8c-1c5e18c4acbf"), mana_cost: "{U}", type_line: "Creature — Human Wizard", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8176::RULES.keywords, deck_limit: authored::card_8176::RULES.deck_limit }, effect: authored::card_8176::RULES.checked_effect(), triggers: authored::card_8176::RULES.triggers, activated: authored::card_8176::RULES.activated, enters: authored::card_8176::RULES.enters, entry: authored::card_8176::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8176::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Insectile Aberration", oracle_id: None, mana_cost: "", type_line: "Creature — Human Insect", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8177::RULES.keywords, deck_limit: authored::card_8177::RULES.deck_limit }, effect: authored::card_8177::RULES.checked_effect(), triggers: authored::card_8177::RULES.triggers, activated: authored::card_8177::RULES.activated, enters: authored::card_8177::RULES.enters, entry: authored::card_8177::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8177::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Devious Cover-Up", oracle_id: Some("feb221fb-59bf-4671-a53f-1bbe8e9c2ca9"), mana_cost: "{2}{U}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8178::RULES.keywords, deck_limit: authored::card_8178::RULES.deck_limit }, effect: authored::card_8178::RULES.checked_effect(), triggers: authored::card_8178::RULES.triggers, activated: authored::card_8178::RULES.activated, enters: authored::card_8178::RULES.enters, entry: authored::card_8178::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8178::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dissipate", oracle_id: Some("4b2e9aa9-6f91-41de-84b6-e9a89be06a53"), mana_cost: "{1}{U}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8179::RULES.keywords, deck_limit: authored::card_8179::RULES.deck_limit }, effect: authored::card_8179::RULES.checked_effect(), triggers: authored::card_8179::RULES.triggers, activated: authored::card_8179::RULES.activated, enters: authored::card_8179::RULES.enters, entry: authored::card_8179::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8179::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Drownyard Amalgam", oracle_id: Some("2378d6fc-b6ba-4a44-b951-5698ed507e4c"), mana_cost: "{4}{U}", type_line: "Creature — Zombie Horror", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8180::RULES.keywords, deck_limit: authored::card_8180::RULES.deck_limit }, effect: authored::card_8180::RULES.checked_effect(), triggers: authored::card_8180::RULES.triggers, activated: authored::card_8180::RULES.activated, enters: authored::card_8180::RULES.enters, entry: authored::card_8180::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_8180::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fading Hope", oracle_id: Some("64883ef2-c536-42e2-b52f-cfd1984fcdfd"), mana_cost: "{U}", type_line: "Instant", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8181::RULES.keywords, deck_limit: authored::card_8181::RULES.deck_limit }, effect: authored::card_8181::RULES.checked_effect(), triggers: authored::card_8181::RULES.triggers, activated: authored::card_8181::RULES.activated, enters: authored::card_8181::RULES.enters, entry: authored::card_8181::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8181::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Falcon Abomination", oracle_id: Some("21eea63f-72b2-4155-bfad-f9937a8f8614"), mana_cost: "{2}{U}", type_line: "Creature — Zombie Bird", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8182::RULES.keywords, deck_limit: authored::card_8182::RULES.deck_limit }, effect: authored::card_8182::RULES.checked_effect(), triggers: authored::card_8182::RULES.triggers, activated: authored::card_8182::RULES.activated, enters: authored::card_8182::RULES.enters, entry: authored::card_8182::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8182::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Firmament Sage", oracle_id: Some("57163ade-fe89-4ba0-98a9-daeeed5badb9"), mana_cost: "{3}{U}", type_line: "Creature — Human Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8183::RULES.keywords, deck_limit: authored::card_8183::RULES.deck_limit }, effect: authored::card_8183::RULES.checked_effect(), triggers: authored::card_8183::RULES.triggers, activated: authored::card_8183::RULES.activated, enters: authored::card_8183::RULES.enters, entry: authored::card_8183::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_8183::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Flip the Switch", oracle_id: Some("a28eb946-c7f2-4c90-ab6c-b194e290e33d"), mana_cost: "{2}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8184::RULES.keywords, deck_limit: authored::card_8184::RULES.deck_limit }, effect: authored::card_8184::RULES.checked_effect(), triggers: authored::card_8184::RULES.triggers, activated: authored::card_8184::RULES.activated, enters: authored::card_8184::RULES.enters, entry: authored::card_8184::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8184::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Galedrifter", oracle_id: Some("ba88575a-4b9a-40cd-abbc-4539912c9455"), mana_cost: "{3}{U}", type_line: "Creature — Hippogriff", oracle_keywords: &["Flying", "Transform", "Disturb"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8185::RULES.keywords, deck_limit: authored::card_8185::RULES.deck_limit }, effect: authored::card_8185::RULES.checked_effect(), triggers: authored::card_8185::RULES.triggers, activated: authored::card_8185::RULES.activated, enters: authored::card_8185::RULES.enters, entry: authored::card_8185::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_8185::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Waildrifter", oracle_id: None, mana_cost: "", type_line: "Creature — Hippogriff Spirit", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8186::RULES.keywords, deck_limit: authored::card_8186::RULES.deck_limit }, effect: authored::card_8186::RULES.checked_effect(), triggers: authored::card_8186::RULES.triggers, activated: authored::card_8186::RULES.activated, enters: authored::card_8186::RULES.enters, entry: authored::card_8186::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8186::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Geistwave", oracle_id: Some("14d5ed90-0aa7-48f0-9017-83912b9e89d1"), mana_cost: "{1}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8187::RULES.keywords, deck_limit: authored::card_8187::RULES.deck_limit }, effect: authored::card_8187::RULES.checked_effect(), triggers: authored::card_8187::RULES.triggers, activated: authored::card_8187::RULES.activated, enters: authored::card_8187::RULES.enters, entry: authored::card_8187::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8187::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Grafted Identity", oracle_id: Some("e4fb97b5-0d4a-4c9a-bd51-42ff723b5854"), mana_cost: "{2}{U}{U}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8188::RULES.keywords, deck_limit: authored::card_8188::RULES.deck_limit }, effect: authored::card_8188::RULES.checked_effect(), triggers: authored::card_8188::RULES.triggers, activated: authored::card_8188::RULES.activated, enters: authored::card_8188::RULES.enters, entry: authored::card_8188::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8188::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Larder Zombie", oracle_id: Some("61ab4548-5da9-4351-87e7-a3afc93d4bf5"), mana_cost: "{U}", type_line: "Creature — Zombie", oracle_keywords: &["Surveil", "Defender"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8189::RULES.keywords, deck_limit: authored::card_8189::RULES.deck_limit }, effect: authored::card_8189::RULES.checked_effect(), triggers: authored::card_8189::RULES.triggers, activated: authored::card_8189::RULES.activated, enters: authored::card_8189::RULES.enters, entry: authored::card_8189::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8189::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lier, Disciple of the Drowned", oracle_id: Some("f224db3d-cdd2-43f2-b625-4b861efa6449"), mana_cost: "{3}{U}{U}", type_line: "Legendary Creature — Human Wizard", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8190::RULES.keywords, deck_limit: authored::card_8190::RULES.deck_limit }, effect: authored::card_8190::RULES.checked_effect(), triggers: authored::card_8190::RULES.triggers, activated: authored::card_8190::RULES.activated, enters: authored::card_8190::RULES.enters, entry: authored::card_8190::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_8190::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Locked in the Cemetery", oracle_id: Some("035f0aae-9c23-4b22-8c87-0d66b84b7962"), mana_cost: "{1}{U}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8191::RULES.keywords, deck_limit: authored::card_8191::RULES.deck_limit }, effect: authored::card_8191::RULES.checked_effect(), triggers: authored::card_8191::RULES.triggers, activated: authored::card_8191::RULES.activated, enters: authored::card_8191::RULES.enters, entry: authored::card_8191::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8191::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Malevolent Hermit", oracle_id: Some("51233ade-70cd-4539-9f41-5ffab761da54"), mana_cost: "{1}{U}", type_line: "Creature — Human Wizard", oracle_keywords: &["Transform", "Disturb"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8192::RULES.keywords, deck_limit: authored::card_8192::RULES.deck_limit }, effect: authored::card_8192::RULES.checked_effect(), triggers: authored::card_8192::RULES.triggers, activated: authored::card_8192::RULES.activated, enters: authored::card_8192::RULES.enters, entry: authored::card_8192::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8192::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Benevolent Geist", oracle_id: None, mana_cost: "", type_line: "Creature — Spirit Wizard", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8193::RULES.keywords, deck_limit: authored::card_8193::RULES.deck_limit }, effect: authored::card_8193::RULES.checked_effect(), triggers: authored::card_8193::RULES.triggers, activated: authored::card_8193::RULES.activated, enters: authored::card_8193::RULES.enters, entry: authored::card_8193::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8193::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Memory Deluge", oracle_id: Some("e6fd55f2-7e26-469c-a44a-ea2eb90e19a9"), mana_cost: "{2}{U}{U}", type_line: "Instant", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8194::RULES.keywords, deck_limit: authored::card_8194::RULES.deck_limit }, effect: authored::card_8194::RULES.checked_effect(), triggers: authored::card_8194::RULES.triggers, activated: authored::card_8194::RULES.activated, enters: authored::card_8194::RULES.enters, entry: authored::card_8194::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8194::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mysterious Tome", oracle_id: Some("b32253d6-5f00-40a8-a7e5-dc4655cd288c"), mana_cost: "{2}{U}", type_line: "Artifact — Book", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8195::RULES.keywords, deck_limit: authored::card_8195::RULES.deck_limit }, effect: authored::card_8195::RULES.checked_effect(), triggers: authored::card_8195::RULES.triggers, activated: authored::card_8195::RULES.activated, enters: authored::card_8195::RULES.enters, entry: authored::card_8195::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8195::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Chilling Chronicle", oracle_id: None, mana_cost: "", type_line: "Artifact — Book", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8196::RULES.keywords, deck_limit: authored::card_8196::RULES.deck_limit }, effect: authored::card_8196::RULES.checked_effect(), triggers: authored::card_8196::RULES.triggers, activated: authored::card_8196::RULES.activated, enters: authored::card_8196::RULES.enters, entry: authored::card_8196::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8196::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nebelgast Intruder", oracle_id: Some("4c591977-f2af-4a6e-a0be-3dfb45a3598b"), mana_cost: "{2}{U}", type_line: "Creature — Spirit", oracle_keywords: &["Flying", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8197::RULES.keywords, deck_limit: authored::card_8197::RULES.deck_limit }, effect: authored::card_8197::RULES.checked_effect(), triggers: authored::card_8197::RULES.triggers, activated: authored::card_8197::RULES.activated, enters: authored::card_8197::RULES.enters, entry: authored::card_8197::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8197::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ominous Roost", oracle_id: Some("745fc118-ffab-45c6-b51a-7bef2f6931e8"), mana_cost: "{2}{U}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8198::RULES.keywords, deck_limit: authored::card_8198::RULES.deck_limit }, effect: authored::card_8198::RULES.checked_effect(), triggers: authored::card_8198::RULES.triggers, activated: authored::card_8198::RULES.activated, enters: authored::card_8198::RULES.enters, entry: authored::card_8198::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8198::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Organ Hoarder", oracle_id: Some("a6f0dcbc-ca45-4ae8-961e-e42ef8d8a975"), mana_cost: "{3}{U}", type_line: "Creature — Zombie", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8199::RULES.keywords, deck_limit: authored::card_8199::RULES.deck_limit }, effect: authored::card_8199::RULES.checked_effect(), triggers: authored::card_8199::RULES.triggers, activated: authored::card_8199::RULES.activated, enters: authored::card_8199::RULES.enters, entry: authored::card_8199::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_8199::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Otherworldly Gaze", oracle_id: Some("be668c2d-71ea-4346-8980-1fbf5e4cbed3"), mana_cost: "{U}", type_line: "Instant", oracle_keywords: &["Surveil", "Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8200::RULES.keywords, deck_limit: authored::card_8200::RULES.deck_limit }, effect: authored::card_8200::RULES.checked_effect(), triggers: authored::card_8200::RULES.triggers, activated: authored::card_8200::RULES.activated, enters: authored::card_8200::RULES.enters, entry: authored::card_8200::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8200::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Overwhelmed Archivist", oracle_id: Some("13c90d78-cfb1-4d40-a35e-1fd170450b45"), mana_cost: "{2}{U}", type_line: "Creature — Human Wizard", oracle_keywords: &["Transform", "Disturb"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8201::RULES.keywords, deck_limit: authored::card_8201::RULES.deck_limit }, effect: authored::card_8201::RULES.checked_effect(), triggers: authored::card_8201::RULES.triggers, activated: authored::card_8201::RULES.activated, enters: authored::card_8201::RULES.enters, entry: authored::card_8201::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8201::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Archive Haunt", oracle_id: None, mana_cost: "", type_line: "Creature — Spirit Wizard", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8202::RULES.keywords, deck_limit: authored::card_8202::RULES.deck_limit }, effect: authored::card_8202::RULES.checked_effect(), triggers: authored::card_8202::RULES.triggers, activated: authored::card_8202::RULES.activated, enters: authored::card_8202::RULES.enters, entry: authored::card_8202::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8202::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Patrician Geist", oracle_id: Some("1f65c853-5262-4b75-b324-1fe0c165170d"), mana_cost: "{2}{U}", type_line: "Creature — Spirit Knight", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8203::RULES.keywords, deck_limit: authored::card_8203::RULES.deck_limit }, effect: authored::card_8203::RULES.checked_effect(), triggers: authored::card_8203::RULES.triggers, activated: authored::card_8203::RULES.activated, enters: authored::card_8203::RULES.enters, entry: authored::card_8203::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8203::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Phantom Carriage", oracle_id: Some("d95e7282-b298-4410-baac-01766d6852e3"), mana_cost: "{4}{U}{U}", type_line: "Creature — Spirit", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8204::RULES.keywords, deck_limit: authored::card_8204::RULES.deck_limit }, effect: authored::card_8204::RULES.checked_effect(), triggers: authored::card_8204::RULES.triggers, activated: authored::card_8204::RULES.activated, enters: authored::card_8204::RULES.enters, entry: authored::card_8204::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_8204::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Poppet Stitcher", oracle_id: Some("bc2d0702-b140-4b78-8a8f-3a6d19073b59"), mana_cost: "{2}{U}", type_line: "Creature — Human Wizard", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8205::RULES.keywords, deck_limit: authored::card_8205::RULES.deck_limit }, effect: authored::card_8205::RULES.checked_effect(), triggers: authored::card_8205::RULES.triggers, activated: authored::card_8205::RULES.activated, enters: authored::card_8205::RULES.enters, entry: authored::card_8205::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8205::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Poppet Factory", oracle_id: None, mana_cost: "", type_line: "Artifact", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8206::RULES.keywords, deck_limit: authored::card_8206::RULES.deck_limit }, effect: authored::card_8206::RULES.checked_effect(), triggers: authored::card_8206::RULES.triggers, activated: authored::card_8206::RULES.activated, enters: authored::card_8206::RULES.enters, entry: authored::card_8206::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8206::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Revenge of the Drowned", oracle_id: Some("d5d869bc-8996-4d19-9e32-d1cfb968875c"), mana_cost: "{3}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8207::RULES.keywords, deck_limit: authored::card_8207::RULES.deck_limit }, effect: authored::card_8207::RULES.checked_effect(), triggers: authored::card_8207::RULES.triggers, activated: authored::card_8207::RULES.activated, enters: authored::card_8207::RULES.enters, entry: authored::card_8207::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_8207::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Secrets of the Key", oracle_id: Some("55c7ce94-3cd3-42f3-9dd8-0c118fa626c8"), mana_cost: "{U}", type_line: "Instant", oracle_keywords: &["Investigate", "Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8208::RULES.keywords, deck_limit: authored::card_8208::RULES.deck_limit }, effect: authored::card_8208::RULES.checked_effect(), triggers: authored::card_8208::RULES.triggers, activated: authored::card_8208::RULES.activated, enters: authored::card_8208::RULES.enters, entry: authored::card_8208::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8208::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shipwreck Sifters", oracle_id: Some("d70ee6f1-541b-43b4-897c-68a231beb894"), mana_cost: "{1}{U}", type_line: "Creature — Spirit", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8209::RULES.keywords, deck_limit: authored::card_8209::RULES.deck_limit }, effect: authored::card_8209::RULES.checked_effect(), triggers: authored::card_8209::RULES.triggers, activated: authored::card_8209::RULES.activated, enters: authored::card_8209::RULES.enters, entry: authored::card_8209::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8209::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Skaab Wrangler", oracle_id: Some("8de2ce5a-9345-4d2b-a248-868268f36836"), mana_cost: "{1}{U}", type_line: "Creature — Human Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8210::RULES.keywords, deck_limit: authored::card_8210::RULES.deck_limit }, effect: authored::card_8210::RULES.checked_effect(), triggers: authored::card_8210::RULES.triggers, activated: authored::card_8210::RULES.activated, enters: authored::card_8210::RULES.enters, entry: authored::card_8210::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8210::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sludge Monster", oracle_id: Some("2802fc92-49a0-43c8-bc10-24882eeee3f1"), mana_cost: "{3}{U}{U}", type_line: "Creature — Horror", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8211::RULES.keywords, deck_limit: authored::card_8211::RULES.deck_limit }, effect: authored::card_8211::RULES.checked_effect(), triggers: authored::card_8211::RULES.triggers, activated: authored::card_8211::RULES.activated, enters: authored::card_8211::RULES.enters, entry: authored::card_8211::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_8211::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spectral Adversary", oracle_id: Some("0de4171e-5908-408e-9852-25f148d0fb47"), mana_cost: "{1}{U}", type_line: "Creature — Spirit", oracle_keywords: &["Flying", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8212::RULES.keywords, deck_limit: authored::card_8212::RULES.deck_limit }, effect: authored::card_8212::RULES.checked_effect(), triggers: authored::card_8212::RULES.triggers, activated: authored::card_8212::RULES.activated, enters: authored::card_8212::RULES.enters, entry: authored::card_8212::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8212::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Startle", oracle_id: Some("7996222e-68c8-4a5c-9531-c60cdd88ae05"), mana_cost: "{1}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8213::RULES.keywords, deck_limit: authored::card_8213::RULES.deck_limit }, effect: authored::card_8213::RULES.checked_effect(), triggers: authored::card_8213::RULES.triggers, activated: authored::card_8213::RULES.activated, enters: authored::card_8213::RULES.enters, entry: authored::card_8213::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8213::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stormrider Spirit", oracle_id: Some("2c378f72-917c-49d4-ba68-51ebaf18d976"), mana_cost: "{4}{U}", type_line: "Creature — Spirit", oracle_keywords: &["Flying", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8214::RULES.keywords, deck_limit: authored::card_8214::RULES.deck_limit }, effect: authored::card_8214::RULES.checked_effect(), triggers: authored::card_8214::RULES.triggers, activated: authored::card_8214::RULES.activated, enters: authored::card_8214::RULES.enters, entry: authored::card_8214::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_8214::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Suspicious Stowaway", oracle_id: Some("da412474-1da8-409b-bd7b-87cbfc239fb0"), mana_cost: "{1}{U}", type_line: "Creature — Human Rogue Werewolf", oracle_keywords: &["Transform", "Daybound"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8215::RULES.keywords, deck_limit: authored::card_8215::RULES.deck_limit }, effect: authored::card_8215::RULES.checked_effect(), triggers: authored::card_8215::RULES.triggers, activated: authored::card_8215::RULES.activated, enters: authored::card_8215::RULES.enters, entry: authored::card_8215::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8215::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Seafaring Werewolf", oracle_id: None, mana_cost: "", type_line: "Creature — Werewolf", oracle_keywords: &["Transform", "Nightbound"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8216::RULES.keywords, deck_limit: authored::card_8216::RULES.deck_limit }, effect: authored::card_8216::RULES.checked_effect(), triggers: authored::card_8216::RULES.triggers, activated: authored::card_8216::RULES.activated, enters: authored::card_8216::RULES.enters, entry: authored::card_8216::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8216::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Triskaidekaphile", oracle_id: Some("ef238ba8-acf0-4e62-9abd-5291886a32e8"), mana_cost: "{1}{U}", type_line: "Creature — Human Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8217::RULES.keywords, deck_limit: authored::card_8217::RULES.deck_limit }, effect: authored::card_8217::RULES.checked_effect(), triggers: authored::card_8217::RULES.triggers, activated: authored::card_8217::RULES.activated, enters: authored::card_8217::RULES.enters, entry: authored::card_8217::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8217::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Unblinking Observer", oracle_id: Some("871c4b27-990a-4947-b962-8a6d0bfd85ad"), mana_cost: "{1}{U}", type_line: "Creature — Homunculus", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8218::RULES.keywords, deck_limit: authored::card_8218::RULES.deck_limit }, effect: authored::card_8218::RULES.checked_effect(), triggers: authored::card_8218::RULES.triggers, activated: authored::card_8218::RULES.activated, enters: authored::card_8218::RULES.enters, entry: authored::card_8218::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8218::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vivisection", oracle_id: Some("46f78c42-85d1-4cd4-9fc3-d5fdec04a4c8"), mana_cost: "{3}{U}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8219::RULES.keywords, deck_limit: authored::card_8219::RULES.deck_limit }, effect: authored::card_8219::RULES.checked_effect(), triggers: authored::card_8219::RULES.triggers, activated: authored::card_8219::RULES.activated, enters: authored::card_8219::RULES.enters, entry: authored::card_8219::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_8219::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Arrogant Outlaw", oracle_id: Some("f202712d-7cd1-47aa-9664-526a884a1be2"), mana_cost: "{2}{B}", type_line: "Creature — Vampire Noble", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8220::RULES.keywords, deck_limit: authored::card_8220::RULES.deck_limit }, effect: authored::card_8220::RULES.checked_effect(), triggers: authored::card_8220::RULES.triggers, activated: authored::card_8220::RULES.activated, enters: authored::card_8220::RULES.enters, entry: authored::card_8220::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_8220::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Baneblade Scoundrel", oracle_id: Some("4f5da665-e880-4325-a9e2-6fc4ca1d807a"), mana_cost: "{3}{B}", type_line: "Creature — Human Rogue Werewolf", oracle_keywords: &["Transform", "Daybound"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8221::RULES.keywords, deck_limit: authored::card_8221::RULES.deck_limit }, effect: authored::card_8221::RULES.checked_effect(), triggers: authored::card_8221::RULES.triggers, activated: authored::card_8221::RULES.activated, enters: authored::card_8221::RULES.enters, entry: authored::card_8221::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_8221::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Baneclaw Marauder", oracle_id: None, mana_cost: "", type_line: "Creature — Werewolf", oracle_keywords: &["Transform", "Nightbound"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8222::RULES.keywords, deck_limit: authored::card_8222::RULES.deck_limit }, effect: authored::card_8222::RULES.checked_effect(), triggers: authored::card_8222::RULES.triggers, activated: authored::card_8222::RULES.activated, enters: authored::card_8222::RULES.enters, entry: authored::card_8222::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8222::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bat Whisperer", oracle_id: Some("f20f6da9-d678-486b-99f9-7121669fef81"), mana_cost: "{3}{B}", type_line: "Creature — Vampire", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8223::RULES.keywords, deck_limit: authored::card_8223::RULES.deck_limit }, effect: authored::card_8223::RULES.checked_effect(), triggers: authored::card_8223::RULES.triggers, activated: authored::card_8223::RULES.activated, enters: authored::card_8223::RULES.enters, entry: authored::card_8223::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_8223::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bladebrand", oracle_id: Some("b9cf9f1e-0280-43b6-9d58-262052dcb8a8"), mana_cost: "{1}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8224::RULES.keywords, deck_limit: authored::card_8224::RULES.deck_limit }, effect: authored::card_8224::RULES.checked_effect(), triggers: authored::card_8224::RULES.triggers, activated: authored::card_8224::RULES.activated, enters: authored::card_8224::RULES.enters, entry: authored::card_8224::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_8224::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Blood Pact", oracle_id: Some("cfc5a284-7238-4c98-9d2f-7e5c3329be7b"), mana_cost: "{2}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8225::RULES.keywords, deck_limit: authored::card_8225::RULES.deck_limit }, effect: authored::card_8225::RULES.checked_effect(), triggers: authored::card_8225::RULES.triggers, activated: authored::card_8225::RULES.activated, enters: authored::card_8225::RULES.enters, entry: authored::card_8225::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_8225::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bloodline Culling", oracle_id: Some("0b7fabe8-bc44-47b1-93bb-b895a1bd0aa9"), mana_cost: "{1}{B}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8226::RULES.keywords, deck_limit: authored::card_8226::RULES.deck_limit }, effect: authored::card_8226::RULES.checked_effect(), triggers: authored::card_8226::RULES.triggers, activated: authored::card_8226::RULES.activated, enters: authored::card_8226::RULES.enters, entry: authored::card_8226::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 1 }, rules: &authored::card_8226::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Champion of the Perished", oracle_id: Some("f3654fbd-16a5-4953-84ac-534e8421032f"), mana_cost: "{B}", type_line: "Creature — Zombie", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8227::RULES.keywords, deck_limit: authored::card_8227::RULES.deck_limit }, effect: authored::card_8227::RULES.checked_effect(), triggers: authored::card_8227::RULES.triggers, activated: authored::card_8227::RULES.activated, enters: authored::card_8227::RULES.enters, entry: authored::card_8227::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_8227::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Covert Cutpurse", oracle_id: Some("5d0b8dc6-f4b6-4650-805d-4240d4a4ab82"), mana_cost: "{2}{B}", type_line: "Creature — Human Rogue", oracle_keywords: &["Transform", "Disturb"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8228::RULES.keywords, deck_limit: authored::card_8228::RULES.deck_limit }, effect: authored::card_8228::RULES.checked_effect(), triggers: authored::card_8228::RULES.triggers, activated: authored::card_8228::RULES.activated, enters: authored::card_8228::RULES.enters, entry: authored::card_8228::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_8228::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Covetous Geist", oracle_id: None, mana_cost: "", type_line: "Creature — Spirit Rogue", oracle_keywords: &["Deathtouch", "Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8229::RULES.keywords, deck_limit: authored::card_8229::RULES.deck_limit }, effect: authored::card_8229::RULES.checked_effect(), triggers: authored::card_8229::RULES.triggers, activated: authored::card_8229::RULES.activated, enters: authored::card_8229::RULES.enters, entry: authored::card_8229::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8229::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Crawl from the Cellar", oracle_id: Some("16c99713-f19e-4b25-9b03-6a8d8203adfe"), mana_cost: "{B}", type_line: "Sorcery", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8230::RULES.keywords, deck_limit: authored::card_8230::RULES.deck_limit }, effect: authored::card_8230::RULES.checked_effect(), triggers: authored::card_8230::RULES.triggers, activated: authored::card_8230::RULES.activated, enters: authored::card_8230::RULES.enters, entry: authored::card_8230::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_8230::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Curse of Leeches", oracle_id: Some("44eb0caa-ba16-49e4-915c-bd5e1ce770e6"), mana_cost: "{2}{B}", type_line: "Enchantment — Aura Curse", oracle_keywords: &["Transform", "Daybound", "Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8231::RULES.keywords, deck_limit: authored::card_8231::RULES.deck_limit }, effect: authored::card_8231::RULES.checked_effect(), triggers: authored::card_8231::RULES.triggers, activated: authored::card_8231::RULES.activated, enters: authored::card_8231::RULES.enters, entry: authored::card_8231::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_8231::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Leeching Lurker", oracle_id: None, mana_cost: "", type_line: "Creature — Leech Horror", oracle_keywords: &["Lifelink", "Transform", "Nightbound"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8232::RULES.keywords, deck_limit: authored::card_8232::RULES.deck_limit }, effect: authored::card_8232::RULES.checked_effect(), triggers: authored::card_8232::RULES.triggers, activated: authored::card_8232::RULES.activated, enters: authored::card_8232::RULES.enters, entry: authored::card_8232::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8232::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Defenestrate", oracle_id: Some("caf840e8-c1d3-4570-8542-432a765c09ff"), mana_cost: "{2}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8233::RULES.keywords, deck_limit: authored::card_8233::RULES.deck_limit }, effect: authored::card_8233::RULES.checked_effect(), triggers: authored::card_8233::RULES.triggers, activated: authored::card_8233::RULES.activated, enters: authored::card_8233::RULES.enters, entry: authored::card_8233::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_8233::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Diregraf Horde", oracle_id: Some("d7947858-f11d-438c-8ad3-991afe950a11"), mana_cost: "{4}{B}", type_line: "Creature — Zombie", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8234::RULES.keywords, deck_limit: authored::card_8234::RULES.deck_limit }, effect: authored::card_8234::RULES.checked_effect(), triggers: authored::card_8234::RULES.triggers, activated: authored::card_8234::RULES.activated, enters: authored::card_8234::RULES.enters, entry: authored::card_8234::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_8234::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dreadhound", oracle_id: Some("5ed533a7-82b0-4a71-a9e9-4dffe9d18851"), mana_cost: "{4}{B}{B}", type_line: "Creature — Demon Dog", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8235::RULES.keywords, deck_limit: authored::card_8235::RULES.deck_limit }, effect: authored::card_8235::RULES.checked_effect(), triggers: authored::card_8235::RULES.triggers, activated: authored::card_8235::RULES.activated, enters: authored::card_8235::RULES.enters, entry: authored::card_8235::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 4 }, rules: &authored::card_8235::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ecstatic Awakener", oracle_id: Some("26ff3da5-4e02-41d1-a52f-3f8e87b01a77"), mana_cost: "{B}", type_line: "Creature — Human Wizard", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8236::RULES.keywords, deck_limit: authored::card_8236::RULES.deck_limit }, effect: authored::card_8236::RULES.checked_effect(), triggers: authored::card_8236::RULES.triggers, activated: authored::card_8236::RULES.activated, enters: authored::card_8236::RULES.enters, entry: authored::card_8236::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_8236::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Awoken Demon", oracle_id: None, mana_cost: "", type_line: "Creature — Demon", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8237::RULES.keywords, deck_limit: authored::card_8237::RULES.deck_limit }, effect: authored::card_8237::RULES.checked_effect(), triggers: authored::card_8237::RULES.triggers, activated: authored::card_8237::RULES.activated, enters: authored::card_8237::RULES.enters, entry: authored::card_8237::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8237::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Foul Play", oracle_id: Some("773c7a1e-0f59-4606-a2fc-c47bda760ecd"), mana_cost: "{1}{B}", type_line: "Sorcery", oracle_keywords: &["Investigate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8238::RULES.keywords, deck_limit: authored::card_8238::RULES.deck_limit }, effect: authored::card_8238::RULES.checked_effect(), triggers: authored::card_8238::RULES.triggers, activated: authored::card_8238::RULES.activated, enters: authored::card_8238::RULES.enters, entry: authored::card_8238::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_8238::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ghoulish Procession", oracle_id: Some("39e20898-cf01-48dc-8972-7ac500c3fa79"), mana_cost: "{1}{B}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8239::RULES.keywords, deck_limit: authored::card_8239::RULES.deck_limit }, effect: authored::card_8239::RULES.checked_effect(), triggers: authored::card_8239::RULES.triggers, activated: authored::card_8239::RULES.activated, enters: authored::card_8239::RULES.enters, entry: authored::card_8239::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_8239::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gisa, Glorious Resurrector", oracle_id: Some("f1354b1b-896c-4492-b0c0-3dd07c6d3917"), mana_cost: "{2}{B}{B}", type_line: "Legendary Creature — Human Wizard", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8240::RULES.keywords, deck_limit: authored::card_8240::RULES.deck_limit }, effect: authored::card_8240::RULES.checked_effect(), triggers: authored::card_8240::RULES.triggers, activated: authored::card_8240::RULES.activated, enters: authored::card_8240::RULES.enters, entry: authored::card_8240::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 2 }, rules: &authored::card_8240::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Graveyard Trespasser", oracle_id: Some("0bbd6cad-9b6f-45a6-9f2e-d7b4853586ae"), mana_cost: "{2}{B}", type_line: "Creature — Human Werewolf", oracle_keywords: &["Transform", "Daybound", "Ward"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8241::RULES.keywords, deck_limit: authored::card_8241::RULES.deck_limit }, effect: authored::card_8241::RULES.checked_effect(), triggers: authored::card_8241::RULES.triggers, activated: authored::card_8241::RULES.activated, enters: authored::card_8241::RULES.enters, entry: authored::card_8241::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_8241::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Graveyard Glutton", oracle_id: None, mana_cost: "", type_line: "Creature — Werewolf", oracle_keywords: &["Transform", "Ward", "Nightbound"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8242::RULES.keywords, deck_limit: authored::card_8242::RULES.deck_limit }, effect: authored::card_8242::RULES.checked_effect(), triggers: authored::card_8242::RULES.triggers, activated: authored::card_8242::RULES.activated, enters: authored::card_8242::RULES.enters, entry: authored::card_8242::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8242::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Heirloom Mirror", oracle_id: Some("b33390dd-f2f8-4059-83a9-45c0edccd5e4"), mana_cost: "{1}{B}", type_line: "Artifact", oracle_keywords: &["Transform", "Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8243::RULES.keywords, deck_limit: authored::card_8243::RULES.deck_limit }, effect: authored::card_8243::RULES.checked_effect(), triggers: authored::card_8243::RULES.triggers, activated: authored::card_8243::RULES.activated, enters: authored::card_8243::RULES.enters, entry: authored::card_8243::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_8243::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Inherited Fiend", oracle_id: None, mana_cost: "", type_line: "Creature — Demon", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8244::RULES.keywords, deck_limit: authored::card_8244::RULES.deck_limit }, effect: authored::card_8244::RULES.checked_effect(), triggers: authored::card_8244::RULES.triggers, activated: authored::card_8244::RULES.activated, enters: authored::card_8244::RULES.enters, entry: authored::card_8244::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8244::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hobbling Zombie", oracle_id: Some("9d1c3ec1-00a4-4890-93a3-e3cf137ca7e4"), mana_cost: "{2}{B}", type_line: "Creature — Zombie", oracle_keywords: &["Deathtouch"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8245::RULES.keywords, deck_limit: authored::card_8245::RULES.deck_limit }, effect: authored::card_8245::RULES.checked_effect(), triggers: authored::card_8245::RULES.triggers, activated: authored::card_8245::RULES.activated, enters: authored::card_8245::RULES.enters, entry: authored::card_8245::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_8245::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Infernal Grasp", oracle_id: Some("94f0a572-e91c-4b56-a5d1-6cbbeabd210d"), mana_cost: "{1}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8246::RULES.keywords, deck_limit: authored::card_8246::RULES.deck_limit }, effect: authored::card_8246::RULES.checked_effect(), triggers: authored::card_8246::RULES.triggers, activated: authored::card_8246::RULES.activated, enters: authored::card_8246::RULES.enters, entry: authored::card_8246::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_8246::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Jadar, Ghoulcaller of Nephalia", oracle_id: Some("fb3defc0-c93a-4423-9ff9-c399f8a8ef1f"), mana_cost: "{1}{B}", type_line: "Legendary Creature — Human Wizard", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8247::RULES.keywords, deck_limit: authored::card_8247::RULES.deck_limit }, effect: authored::card_8247::RULES.checked_effect(), triggers: authored::card_8247::RULES.triggers, activated: authored::card_8247::RULES.activated, enters: authored::card_8247::RULES.enters, entry: authored::card_8247::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_8247::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Jerren, Corrupted Bishop", oracle_id: Some("20d0df30-013c-47c0-b70b-d628d427d30b"), mana_cost: "{2}{B}", type_line: "Legendary Creature — Human Cleric", oracle_keywords: &["Transform"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8248::RULES.keywords, deck_limit: authored::card_8248::RULES.deck_limit }, effect: authored::card_8248::RULES.checked_effect(), triggers: authored::card_8248::RULES.triggers, activated: authored::card_8248::RULES.activated, enters: authored::card_8248::RULES.enters, entry: authored::card_8248::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_8248::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ormendahl, the Corrupter", oracle_id: None, mana_cost: "", type_line: "Legendary Creature — Demon", oracle_keywords: &["Flying", "Lifelink", "Trample"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8249::RULES.keywords, deck_limit: authored::card_8249::RULES.deck_limit }, effect: authored::card_8249::RULES.checked_effect(), triggers: authored::card_8249::RULES.triggers, activated: authored::card_8249::RULES.activated, enters: authored::card_8249::RULES.enters, entry: authored::card_8249::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8249::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lord of the Forsaken", oracle_id: Some("3a25d1e2-63d8-4a93-b0ce-f9307736b3f9"), mana_cost: "{4}{B}{B}", type_line: "Creature — Demon", oracle_keywords: &["Flying", "Trample", "Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8250::RULES.keywords, deck_limit: authored::card_8250::RULES.deck_limit }, effect: authored::card_8250::RULES.checked_effect(), triggers: authored::card_8250::RULES.triggers, activated: authored::card_8250::RULES.activated, enters: authored::card_8250::RULES.enters, entry: authored::card_8250::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 4 }, rules: &authored::card_8250::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mask of Griselbrand", oracle_id: Some("b46da6bd-578c-4040-97c3-0005b78e31be"), mana_cost: "{1}{B}{B}", type_line: "Legendary Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8251::RULES.keywords, deck_limit: authored::card_8251::RULES.deck_limit }, effect: authored::card_8251::RULES.checked_effect(), triggers: authored::card_8251::RULES.triggers, activated: authored::card_8251::RULES.activated, enters: authored::card_8251::RULES.enters, entry: authored::card_8251::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 1 }, rules: &authored::card_8251::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Meathook Massacre", oracle_id: Some("127de52b-df75-4342-95a0-20d84c5bf916"), mana_cost: "{X}{B}{B}", type_line: "Legendary Enchantment", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8252::RULES.keywords, deck_limit: authored::card_8252::RULES.deck_limit }, effect: authored::card_8252::RULES.checked_effect(), triggers: authored::card_8252::RULES.triggers, activated: authored::card_8252::RULES.activated, enters: authored::card_8252::RULES.enters, entry: authored::card_8252::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 0 }, rules: &authored::card_8252::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Morbid Opportunist", oracle_id: Some("322f44f0-e6da-4ee0-b474-e7d5e9a461c5"), mana_cost: "{2}{B}", type_line: "Creature — Human Rogue", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8253::RULES.keywords, deck_limit: authored::card_8253::RULES.deck_limit }, effect: authored::card_8253::RULES.checked_effect(), triggers: authored::card_8253::RULES.triggers, activated: authored::card_8253::RULES.activated, enters: authored::card_8253::RULES.enters, entry: authored::card_8253::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_8253::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Morkrut Behemoth", oracle_id: Some("76c2571d-7d45-4c7a-99d1-302e2b26f8f6"), mana_cost: "{4}{B}", type_line: "Creature — Zombie Giant", oracle_keywords: &["Menace"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8254::RULES.keywords, deck_limit: authored::card_8254::RULES.deck_limit }, effect: authored::card_8254::RULES.checked_effect(), triggers: authored::card_8254::RULES.triggers, activated: authored::card_8254::RULES.activated, enters: authored::card_8254::RULES.enters, entry: authored::card_8254::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_8254::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Necrosynthesis", oracle_id: Some("661618a2-54c7-4136-beff-fff5ff7d84cb"), mana_cost: "{1}{B}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8255::RULES.keywords, deck_limit: authored::card_8255::RULES.deck_limit }, effect: authored::card_8255::RULES.checked_effect(), triggers: authored::card_8255::RULES.triggers, activated: authored::card_8255::RULES.activated, enters: authored::card_8255::RULES.enters, entry: authored::card_8255::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_8255::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "No Way Out", oracle_id: Some("8cbbb1f4-4654-4865-a14c-0c94cd5d8b19"), mana_cost: "{2}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8256::RULES.keywords, deck_limit: authored::card_8256::RULES.deck_limit }, effect: authored::card_8256::RULES.checked_effect(), triggers: authored::card_8256::RULES.triggers, activated: authored::card_8256::RULES.activated, enters: authored::card_8256::RULES.enters, entry: authored::card_8256::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_8256::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Novice Occultist", oracle_id: Some("e51f5b41-5465-4b1d-b96a-544762657ca5"), mana_cost: "{1}{B}", type_line: "Creature — Human Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8257::RULES.keywords, deck_limit: authored::card_8257::RULES.deck_limit }, effect: authored::card_8257::RULES.checked_effect(), triggers: authored::card_8257::RULES.triggers, activated: authored::card_8257::RULES.activated, enters: authored::card_8257::RULES.enters, entry: authored::card_8257::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_8257::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Olivia's Midnight Ambush", oracle_id: Some("a3b8a08b-5409-4d5f-9bab-8a7a6376a5b9"), mana_cost: "{1}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8258::RULES.keywords, deck_limit: authored::card_8258::RULES.deck_limit }, effect: authored::card_8258::RULES.checked_effect(), triggers: authored::card_8258::RULES.triggers, activated: authored::card_8258::RULES.activated, enters: authored::card_8258::RULES.enters, entry: authored::card_8258::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_8258::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rotten Reunion", oracle_id: Some("1bde8eaa-9beb-4529-b540-5e0155c09713"), mana_cost: "{B}", type_line: "Instant", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8259::RULES.keywords, deck_limit: authored::card_8259::RULES.deck_limit }, effect: authored::card_8259::RULES.checked_effect(), triggers: authored::card_8259::RULES.triggers, activated: authored::card_8259::RULES.activated, enters: authored::card_8259::RULES.enters, entry: authored::card_8259::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_8259::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shady Traveler", oracle_id: Some("10be1b27-bc9f-4c6e-ac85-f1fa8b2a34d6"), mana_cost: "{2}{B}", type_line: "Creature — Human Werewolf", oracle_keywords: &["Transform", "Daybound", "Menace"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8260::RULES.keywords, deck_limit: authored::card_8260::RULES.deck_limit }, effect: authored::card_8260::RULES.checked_effect(), triggers: authored::card_8260::RULES.triggers, activated: authored::card_8260::RULES.activated, enters: authored::card_8260::RULES.enters, entry: authored::card_8260::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_8260::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stalking Predator", oracle_id: None, mana_cost: "", type_line: "Creature — Werewolf", oracle_keywords: &["Transform", "Menace", "Nightbound"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8261::RULES.keywords, deck_limit: authored::card_8261::RULES.deck_limit }, effect: authored::card_8261::RULES.checked_effect(), triggers: authored::card_8261::RULES.triggers, activated: authored::card_8261::RULES.activated, enters: authored::card_8261::RULES.enters, entry: authored::card_8261::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8261::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Siege Zombie", oracle_id: Some("a7756bc2-26ce-4044-a322-a898af8a393d"), mana_cost: "{1}{B}", type_line: "Creature — Zombie", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8262::RULES.keywords, deck_limit: authored::card_8262::RULES.deck_limit }, effect: authored::card_8262::RULES.checked_effect(), triggers: authored::card_8262::RULES.triggers, activated: authored::card_8262::RULES.activated, enters: authored::card_8262::RULES.enters, entry: authored::card_8262::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_8262::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Slaughter Specialist", oracle_id: Some("ab431f93-73bb-49d9-9321-a0712f096ed7"), mana_cost: "{1}{B}", type_line: "Creature — Vampire Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8263::RULES.keywords, deck_limit: authored::card_8263::RULES.deck_limit }, effect: authored::card_8263::RULES.checked_effect(), triggers: authored::card_8263::RULES.triggers, activated: authored::card_8263::RULES.activated, enters: authored::card_8263::RULES.enters, entry: authored::card_8263::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_8263::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tainted Adversary", oracle_id: Some("8bed92cc-b3f8-4201-bcbc-44535ff1bd96"), mana_cost: "{1}{B}", type_line: "Creature — Zombie", oracle_keywords: &["Deathtouch"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8264::RULES.keywords, deck_limit: authored::card_8264::RULES.deck_limit }, effect: authored::card_8264::RULES.checked_effect(), triggers: authored::card_8264::RULES.triggers, activated: authored::card_8264::RULES.activated, enters: authored::card_8264::RULES.enters, entry: authored::card_8264::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_8264::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vengeful Strangler", oracle_id: Some("ffc1fe11-0ecb-4497-a266-0817c79477e9"), mana_cost: "{1}{B}", type_line: "Creature — Human Rogue", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8265::RULES.keywords, deck_limit: authored::card_8265::RULES.deck_limit }, effect: authored::card_8265::RULES.checked_effect(), triggers: authored::card_8265::RULES.triggers, activated: authored::card_8265::RULES.activated, enters: authored::card_8265::RULES.enters, entry: authored::card_8265::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_8265::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Strangling Grasp", oracle_id: None, mana_cost: "", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8266::RULES.keywords, deck_limit: authored::card_8266::RULES.deck_limit }, effect: authored::card_8266::RULES.checked_effect(), triggers: authored::card_8266::RULES.triggers, activated: authored::card_8266::RULES.activated, enters: authored::card_8266::RULES.enters, entry: authored::card_8266::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8266::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Abandon the Post", oracle_id: Some("5404c6a5-399d-4237-b03c-41b6a1b79050"), mana_cost: "{1}{R}", type_line: "Sorcery", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8267::RULES.keywords, deck_limit: authored::card_8267::RULES.deck_limit }, effect: authored::card_8267::RULES.checked_effect(), triggers: authored::card_8267::RULES.triggers, activated: authored::card_8267::RULES.activated, enters: authored::card_8267::RULES.enters, entry: authored::card_8267::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_8267::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ardent Elementalist", oracle_id: Some("1edd4f50-05ee-43e0-a288-c26666910c8b"), mana_cost: "{3}{R}", type_line: "Creature — Human Shaman", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8268::RULES.keywords, deck_limit: authored::card_8268::RULES.deck_limit }, effect: authored::card_8268::RULES.checked_effect(), triggers: authored::card_8268::RULES.triggers, activated: authored::card_8268::RULES.activated, enters: authored::card_8268::RULES.enters, entry: authored::card_8268::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_8268::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bloodthirsty Adversary", oracle_id: Some("3b943c3e-1f18-4997-b6d0-28ef75aed88e"), mana_cost: "{1}{R}", type_line: "Creature — Vampire", oracle_keywords: &["Haste"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8269::RULES.keywords, deck_limit: authored::card_8269::RULES.deck_limit }, effect: authored::card_8269::RULES.checked_effect(), triggers: authored::card_8269::RULES.triggers, activated: authored::card_8269::RULES.activated, enters: authored::card_8269::RULES.enters, entry: authored::card_8269::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_8269::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Brimstone Vandal", oracle_id: Some("7af23925-6d32-407d-9a99-a57b2ebb63ac"), mana_cost: "{2}{R}", type_line: "Creature — Devil", oracle_keywords: &["Menace"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8270::RULES.keywords, deck_limit: authored::card_8270::RULES.deck_limit }, effect: authored::card_8270::RULES.checked_effect(), triggers: authored::card_8270::RULES.triggers, activated: authored::card_8270::RULES.activated, enters: authored::card_8270::RULES.enters, entry: authored::card_8270::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_8270::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Burn Down the House", oracle_id: Some("0ec54683-a65c-461d-862e-585b6499d6a5"), mana_cost: "{3}{R}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8271::RULES.keywords, deck_limit: authored::card_8271::RULES.deck_limit }, effect: authored::card_8271::RULES.checked_effect(), triggers: authored::card_8271::RULES.triggers, activated: authored::card_8271::RULES.activated, enters: authored::card_8271::RULES.enters, entry: authored::card_8271::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_8271::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Burn the Accursed", oracle_id: Some("b5aae42b-3fde-4f10-b85e-882c528badef"), mana_cost: "{4}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8272::RULES.keywords, deck_limit: authored::card_8272::RULES.deck_limit }, effect: authored::card_8272::RULES.checked_effect(), triggers: authored::card_8272::RULES.triggers, activated: authored::card_8272::RULES.activated, enters: authored::card_8272::RULES.enters, entry: authored::card_8272::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 4 }, rules: &authored::card_8272::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cathartic Pyre", oracle_id: Some("f7e55117-69fb-412e-b16e-d92e0f95f629"), mana_cost: "{1}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8273::RULES.keywords, deck_limit: authored::card_8273::RULES.deck_limit }, effect: authored::card_8273::RULES.checked_effect(), triggers: authored::card_8273::RULES.triggers, activated: authored::card_8273::RULES.activated, enters: authored::card_8273::RULES.enters, entry: authored::card_8273::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_8273::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Curse of Shaken Faith", oracle_id: Some("297494f0-1f79-4f77-b68b-6ed858e21f4e"), mana_cost: "{1}{R}", type_line: "Enchantment — Aura Curse", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8274::RULES.keywords, deck_limit: authored::card_8274::RULES.deck_limit }, effect: authored::card_8274::RULES.checked_effect(), triggers: authored::card_8274::RULES.triggers, activated: authored::card_8274::RULES.activated, enters: authored::card_8274::RULES.enters, entry: authored::card_8274::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_8274::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Electric Revelation", oracle_id: Some("c92af0f4-e5f1-4731-a781-b2ca360867a7"), mana_cost: "{2}{R}", type_line: "Instant", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8275::RULES.keywords, deck_limit: authored::card_8275::RULES.deck_limit }, effect: authored::card_8275::RULES.checked_effect(), triggers: authored::card_8275::RULES.triggers, activated: authored::card_8275::RULES.activated, enters: authored::card_8275::RULES.enters, entry: authored::card_8275::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_8275::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Falkenrath Perforator", oracle_id: Some("6e991808-fea4-46a8-9e87-7b5917f33ce8"), mana_cost: "{1}{R}", type_line: "Creature — Vampire", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8276::RULES.keywords, deck_limit: authored::card_8276::RULES.deck_limit }, effect: authored::card_8276::RULES.checked_effect(), triggers: authored::card_8276::RULES.triggers, activated: authored::card_8276::RULES.activated, enters: authored::card_8276::RULES.enters, entry: authored::card_8276::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_8276::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Falkenrath Pit Fighter", oracle_id: Some("46d6bc30-9a21-4476-947b-87951cd9c882"), mana_cost: "{R}", type_line: "Creature — Vampire Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8277::RULES.keywords, deck_limit: authored::card_8277::RULES.deck_limit }, effect: authored::card_8277::RULES.checked_effect(), triggers: authored::card_8277::RULES.triggers, activated: authored::card_8277::RULES.activated, enters: authored::card_8277::RULES.enters, entry: authored::card_8277::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_8277::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Famished Foragers", oracle_id: Some("e95f22dd-b89a-4836-86ad-5a9a1627af38"), mana_cost: "{3}{R}", type_line: "Creature — Vampire", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8278::RULES.keywords, deck_limit: authored::card_8278::RULES.deck_limit }, effect: authored::card_8278::RULES.checked_effect(), triggers: authored::card_8278::RULES.triggers, activated: authored::card_8278::RULES.activated, enters: authored::card_8278::RULES.enters, entry: authored::card_8278::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_8278::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fangblade Brigand", oracle_id: Some("dbd22a65-4ccb-4435-ae27-03a47a86d630"), mana_cost: "{3}{R}", type_line: "Creature — Human Werewolf", oracle_keywords: &["Transform", "Daybound"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8279::RULES.keywords, deck_limit: authored::card_8279::RULES.deck_limit }, effect: authored::card_8279::RULES.checked_effect(), triggers: authored::card_8279::RULES.triggers, activated: authored::card_8279::RULES.activated, enters: authored::card_8279::RULES.enters, entry: authored::card_8279::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_8279::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fangblade Eviscerator", oracle_id: None, mana_cost: "", type_line: "Creature — Werewolf", oracle_keywords: &["Transform", "Nightbound"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8280::RULES.keywords, deck_limit: authored::card_8280::RULES.deck_limit }, effect: authored::card_8280::RULES.checked_effect(), triggers: authored::card_8280::RULES.triggers, activated: authored::card_8280::RULES.activated, enters: authored::card_8280::RULES.enters, entry: authored::card_8280::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8280::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Festival Crasher", oracle_id: Some("e6ddea98-b23f-44de-a63d-5d5dfad60e71"), mana_cost: "{1}{R}", type_line: "Creature — Devil", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8281::RULES.keywords, deck_limit: authored::card_8281::RULES.deck_limit }, effect: authored::card_8281::RULES.checked_effect(), triggers: authored::card_8281::RULES.triggers, activated: authored::card_8281::RULES.activated, enters: authored::card_8281::RULES.enters, entry: authored::card_8281::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_8281::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Flame Channeler", oracle_id: Some("ca8950ce-43d9-47bd-85f3-58c1fad42420"), mana_cost: "{1}{R}", type_line: "Creature — Human Wizard", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8282::RULES.keywords, deck_limit: authored::card_8282::RULES.deck_limit }, effect: authored::card_8282::RULES.checked_effect(), triggers: authored::card_8282::RULES.triggers, activated: authored::card_8282::RULES.activated, enters: authored::card_8282::RULES.enters, entry: authored::card_8282::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_8282::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Embodiment of Flame", oracle_id: None, mana_cost: "", type_line: "Creature — Elemental Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8283::RULES.keywords, deck_limit: authored::card_8283::RULES.deck_limit }, effect: authored::card_8283::RULES.checked_effect(), triggers: authored::card_8283::RULES.triggers, activated: authored::card_8283::RULES.activated, enters: authored::card_8283::RULES.enters, entry: authored::card_8283::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8283::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Geistflame Reservoir", oracle_id: Some("143714b8-30ae-42c2-84d9-e58aed7dff5b"), mana_cost: "{2}{R}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8284::RULES.keywords, deck_limit: authored::card_8284::RULES.deck_limit }, effect: authored::card_8284::RULES.checked_effect(), triggers: authored::card_8284::RULES.triggers, activated: authored::card_8284::RULES.activated, enters: authored::card_8284::RULES.enters, entry: authored::card_8284::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_8284::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Harvesttide Infiltrator", oracle_id: Some("8669f2e1-3e98-4fa5-ba4f-a0860b92c609"), mana_cost: "{2}{R}", type_line: "Creature — Human Werewolf", oracle_keywords: &["Transform", "Daybound", "Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8285::RULES.keywords, deck_limit: authored::card_8285::RULES.deck_limit }, effect: authored::card_8285::RULES.checked_effect(), triggers: authored::card_8285::RULES.triggers, activated: authored::card_8285::RULES.activated, enters: authored::card_8285::RULES.enters, entry: authored::card_8285::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_8285::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Harvesttide Assailant", oracle_id: None, mana_cost: "", type_line: "Creature — Werewolf", oracle_keywords: &["Transform", "Trample", "Nightbound"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8286::RULES.keywords, deck_limit: authored::card_8286::RULES.deck_limit }, effect: authored::card_8286::RULES.checked_effect(), triggers: authored::card_8286::RULES.triggers, activated: authored::card_8286::RULES.activated, enters: authored::card_8286::RULES.enters, entry: authored::card_8286::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8286::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Immolation", oracle_id: Some("9f40ad89-3767-4837-a078-f2dcfaf368df"), mana_cost: "{R}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8287::RULES.keywords, deck_limit: authored::card_8287::RULES.deck_limit }, effect: authored::card_8287::RULES.checked_effect(), triggers: authored::card_8287::RULES.triggers, activated: authored::card_8287::RULES.activated, enters: authored::card_8287::RULES.enters, entry: authored::card_8287::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_8287::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lambholt Harrier", oracle_id: Some("84c7d60a-7a7a-4344-8db5-d658792e3ac4"), mana_cost: "{1}{R}", type_line: "Creature — Wolf", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8288::RULES.keywords, deck_limit: authored::card_8288::RULES.deck_limit }, effect: authored::card_8288::RULES.checked_effect(), triggers: authored::card_8288::RULES.triggers, activated: authored::card_8288::RULES.activated, enters: authored::card_8288::RULES.enters, entry: authored::card_8288::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_8288::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Light Up the Night", oracle_id: Some("4669926b-93f9-4d80-aee3-492fbf8e0a0a"), mana_cost: "{X}{R}", type_line: "Sorcery", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8289::RULES.keywords, deck_limit: authored::card_8289::RULES.deck_limit }, effect: authored::card_8289::RULES.checked_effect(), triggers: authored::card_8289::RULES.triggers, activated: authored::card_8289::RULES.activated, enters: authored::card_8289::RULES.enters, entry: authored::card_8289::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_8289::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lunar Frenzy", oracle_id: Some("d95fc2cb-5e49-4a22-a93e-d21cf64dcd84"), mana_cost: "{X}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8290::RULES.keywords, deck_limit: authored::card_8290::RULES.deck_limit }, effect: authored::card_8290::RULES.checked_effect(), triggers: authored::card_8290::RULES.triggers, activated: authored::card_8290::RULES.activated, enters: authored::card_8290::RULES.enters, entry: authored::card_8290::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_8290::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Moonrager's Slash", oracle_id: Some("40a41774-fe50-438d-85e4-7f2beb29fb82"), mana_cost: "{2}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8291::RULES.keywords, deck_limit: authored::card_8291::RULES.deck_limit }, effect: authored::card_8291::RULES.checked_effect(), triggers: authored::card_8291::RULES.triggers, activated: authored::card_8291::RULES.activated, enters: authored::card_8291::RULES.enters, entry: authored::card_8291::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_8291::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Moonveil Regent", oracle_id: Some("61c2a2cb-6424-4a20-81fb-f8e15a8f95ce"), mana_cost: "{3}{R}", type_line: "Creature — Dragon", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8292::RULES.keywords, deck_limit: authored::card_8292::RULES.deck_limit }, effect: authored::card_8292::RULES.checked_effect(), triggers: authored::card_8292::RULES.triggers, activated: authored::card_8292::RULES.activated, enters: authored::card_8292::RULES.enters, entry: authored::card_8292::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_8292::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mounted Dreadknight", oracle_id: Some("b5e42be3-6bfc-4905-9237-cb8d53e2349e"), mana_cost: "{4}{R}", type_line: "Creature — Vampire Knight", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8293::RULES.keywords, deck_limit: authored::card_8293::RULES.deck_limit }, effect: authored::card_8293::RULES.checked_effect(), triggers: authored::card_8293::RULES.triggers, activated: authored::card_8293::RULES.activated, enters: authored::card_8293::RULES.enters, entry: authored::card_8293::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 4 }, rules: &authored::card_8293::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Neonate's Rush", oracle_id: Some("721aeedc-1de5-40d0-a04c-a2ebc056d06a"), mana_cost: "{2}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8294::RULES.keywords, deck_limit: authored::card_8294::RULES.deck_limit }, effect: authored::card_8294::RULES.checked_effect(), triggers: authored::card_8294::RULES.triggers, activated: authored::card_8294::RULES.activated, enters: authored::card_8294::RULES.enters, entry: authored::card_8294::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_8294::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Obsessive Astronomer", oracle_id: Some("fde06097-1cf1-4774-b6ca-7cf15dfe4837"), mana_cost: "{1}{R}", type_line: "Creature — Human Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8295::RULES.keywords, deck_limit: authored::card_8295::RULES.deck_limit }, effect: authored::card_8295::RULES.checked_effect(), triggers: authored::card_8295::RULES.triggers, activated: authored::card_8295::RULES.activated, enters: authored::card_8295::RULES.enters, entry: authored::card_8295::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_8295::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pack's Betrayal", oracle_id: Some("5b7abe71-0be3-4dd4-880e-88b65b47ea4d"), mana_cost: "{2}{R}", type_line: "Sorcery", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8296::RULES.keywords, deck_limit: authored::card_8296::RULES.deck_limit }, effect: authored::card_8296::RULES.checked_effect(), triggers: authored::card_8296::RULES.triggers, activated: authored::card_8296::RULES.activated, enters: authored::card_8296::RULES.enters, entry: authored::card_8296::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_8296::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Play with Fire", oracle_id: Some("5ffc1e77-152b-4a82-8ea8-2c79cc31d5ef"), mana_cost: "{R}", type_line: "Instant", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8297::RULES.keywords, deck_limit: authored::card_8297::RULES.deck_limit }, effect: authored::card_8297::RULES.checked_effect(), triggers: authored::card_8297::RULES.triggers, activated: authored::card_8297::RULES.activated, enters: authored::card_8297::RULES.enters, entry: authored::card_8297::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_8297::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Purifying Dragon", oracle_id: Some("a45762af-4aac-40b3-a983-ea441b04c5ee"), mana_cost: "{3}{R}{R}", type_line: "Creature — Dragon", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8298::RULES.keywords, deck_limit: authored::card_8298::RULES.deck_limit }, effect: authored::card_8298::RULES.checked_effect(), triggers: authored::card_8298::RULES.triggers, activated: authored::card_8298::RULES.activated, enters: authored::card_8298::RULES.enters, entry: authored::card_8298::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_8298::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Raze the Effigy", oracle_id: Some("9286ddc5-8151-4129-aaf6-2a2abe7047e5"), mana_cost: "{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8299::RULES.keywords, deck_limit: authored::card_8299::RULES.deck_limit }, effect: authored::card_8299::RULES.checked_effect(), triggers: authored::card_8299::RULES.triggers, activated: authored::card_8299::RULES.activated, enters: authored::card_8299::RULES.enters, entry: authored::card_8299::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_8299::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Reckless Stormseeker", oracle_id: Some("ea5fd21a-c23a-49ee-aab8-0a9618d65c11"), mana_cost: "{2}{R}", type_line: "Creature — Human Werewolf", oracle_keywords: &["Transform", "Daybound"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8300::RULES.keywords, deck_limit: authored::card_8300::RULES.deck_limit }, effect: authored::card_8300::RULES.checked_effect(), triggers: authored::card_8300::RULES.triggers, activated: authored::card_8300::RULES.activated, enters: authored::card_8300::RULES.enters, entry: authored::card_8300::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_8300::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Storm-Charged Slasher", oracle_id: None, mana_cost: "", type_line: "Creature — Werewolf", oracle_keywords: &["Transform", "Nightbound"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8301::RULES.keywords, deck_limit: authored::card_8301::RULES.deck_limit }, effect: authored::card_8301::RULES.checked_effect(), triggers: authored::card_8301::RULES.triggers, activated: authored::card_8301::RULES.activated, enters: authored::card_8301::RULES.enters, entry: authored::card_8301::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8301::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Seize the Storm", oracle_id: Some("d3455e93-3a05-42db-945d-c4c85f4ac827"), mana_cost: "{4}{R}", type_line: "Sorcery", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8302::RULES.keywords, deck_limit: authored::card_8302::RULES.deck_limit }, effect: authored::card_8302::RULES.checked_effect(), triggers: authored::card_8302::RULES.triggers, activated: authored::card_8302::RULES.activated, enters: authored::card_8302::RULES.enters, entry: authored::card_8302::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 4 }, rules: &authored::card_8302::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Smoldering Egg", oracle_id: Some("7493d78c-26c4-402e-bec5-6449773d0344"), mana_cost: "{1}{R}", type_line: "Creature — Dragon Egg", oracle_keywords: &["Transform", "Defender"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8303::RULES.keywords, deck_limit: authored::card_8303::RULES.deck_limit }, effect: authored::card_8303::RULES.checked_effect(), triggers: authored::card_8303::RULES.triggers, activated: authored::card_8303::RULES.activated, enters: authored::card_8303::RULES.enters, entry: authored::card_8303::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_8303::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ashmouth Dragon", oracle_id: None, mana_cost: "", type_line: "Creature — Dragon", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8304::RULES.keywords, deck_limit: authored::card_8304::RULES.deck_limit }, effect: authored::card_8304::RULES.checked_effect(), triggers: authored::card_8304::RULES.triggers, activated: authored::card_8304::RULES.activated, enters: authored::card_8304::RULES.enters, entry: authored::card_8304::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8304::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spellrune Painter", oracle_id: Some("4ff8c359-430f-434e-ac1e-822abdc28360"), mana_cost: "{2}{R}", type_line: "Creature — Human Shaman Werewolf", oracle_keywords: &["Transform", "Daybound"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8305::RULES.keywords, deck_limit: authored::card_8305::RULES.deck_limit }, effect: authored::card_8305::RULES.checked_effect(), triggers: authored::card_8305::RULES.triggers, activated: authored::card_8305::RULES.activated, enters: authored::card_8305::RULES.enters, entry: authored::card_8305::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_8305::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spellrune Howler", oracle_id: None, mana_cost: "", type_line: "Creature — Werewolf", oracle_keywords: &["Transform", "Nightbound"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8306::RULES.keywords, deck_limit: authored::card_8306::RULES.deck_limit }, effect: authored::card_8306::RULES.checked_effect(), triggers: authored::card_8306::RULES.triggers, activated: authored::card_8306::RULES.activated, enters: authored::card_8306::RULES.enters, entry: authored::card_8306::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8306::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stolen Vitality", oracle_id: Some("bd7454f3-57bc-44f4-bd58-54e883c699fd"), mana_cost: "{1}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8307::RULES.keywords, deck_limit: authored::card_8307::RULES.deck_limit }, effect: authored::card_8307::RULES.checked_effect(), triggers: authored::card_8307::RULES.triggers, activated: authored::card_8307::RULES.activated, enters: authored::card_8307::RULES.enters, entry: authored::card_8307::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_8307::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sunstreak Phoenix", oracle_id: Some("94f14f42-ea66-4432-81cc-667ad62a4497"), mana_cost: "{2}{R}{R}", type_line: "Creature — Phoenix", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8308::RULES.keywords, deck_limit: authored::card_8308::RULES.deck_limit }, effect: authored::card_8308::RULES.checked_effect(), triggers: authored::card_8308::RULES.triggers, activated: authored::card_8308::RULES.activated, enters: authored::card_8308::RULES.enters, entry: authored::card_8308::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 2 }, rules: &authored::card_8308::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tavern Ruffian", oracle_id: Some("73a3b9a1-37a0-469a-9557-8c118a1ee78f"), mana_cost: "{3}{R}", type_line: "Creature — Human Warrior Werewolf", oracle_keywords: &["Transform", "Daybound"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8309::RULES.keywords, deck_limit: authored::card_8309::RULES.deck_limit }, effect: authored::card_8309::RULES.checked_effect(), triggers: authored::card_8309::RULES.triggers, activated: authored::card_8309::RULES.activated, enters: authored::card_8309::RULES.enters, entry: authored::card_8309::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_8309::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tavern Smasher", oracle_id: None, mana_cost: "", type_line: "Creature — Werewolf", oracle_keywords: &["Transform", "Nightbound"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8310::RULES.keywords, deck_limit: authored::card_8310::RULES.deck_limit }, effect: authored::card_8310::RULES.checked_effect(), triggers: authored::card_8310::RULES.triggers, activated: authored::card_8310::RULES.activated, enters: authored::card_8310::RULES.enters, entry: authored::card_8310::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8310::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thermo-Alchemist", oracle_id: Some("228fbae1-423e-461d-b8c3-55786938a3cb"), mana_cost: "{1}{R}", type_line: "Creature — Human Shaman", oracle_keywords: &["Defender"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8311::RULES.keywords, deck_limit: authored::card_8311::RULES.deck_limit }, effect: authored::card_8311::RULES.checked_effect(), triggers: authored::card_8311::RULES.triggers, activated: authored::card_8311::RULES.activated, enters: authored::card_8311::RULES.enters, entry: authored::card_8311::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_8311::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Village Watch", oracle_id: Some("b2ecaae4-41ee-4c61-b5ce-db4364b307fc"), mana_cost: "{4}{R}", type_line: "Creature — Human Werewolf", oracle_keywords: &["Transform", "Daybound", "Haste"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8312::RULES.keywords, deck_limit: authored::card_8312::RULES.deck_limit }, effect: authored::card_8312::RULES.checked_effect(), triggers: authored::card_8312::RULES.triggers, activated: authored::card_8312::RULES.activated, enters: authored::card_8312::RULES.enters, entry: authored::card_8312::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 4 }, rules: &authored::card_8312::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Village Reavers", oracle_id: None, mana_cost: "", type_line: "Creature — Werewolf", oracle_keywords: &["Transform", "Nightbound"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8313::RULES.keywords, deck_limit: authored::card_8313::RULES.deck_limit }, effect: authored::card_8313::RULES.checked_effect(), triggers: authored::card_8313::RULES.triggers, activated: authored::card_8313::RULES.activated, enters: authored::card_8313::RULES.enters, entry: authored::card_8313::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8313::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Voldaren Ambusher", oracle_id: Some("897f666e-0dda-4577-a3d7-792e3ac2f460"), mana_cost: "{2}{R}", type_line: "Creature — Vampire Archer", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8314::RULES.keywords, deck_limit: authored::card_8314::RULES.deck_limit }, effect: authored::card_8314::RULES.checked_effect(), triggers: authored::card_8314::RULES.triggers, activated: authored::card_8314::RULES.activated, enters: authored::card_8314::RULES.enters, entry: authored::card_8314::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_8314::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Voldaren Stinger", oracle_id: Some("5bd66394-6e1e-4b13-8824-e83768fb533e"), mana_cost: "{R}", type_line: "Creature — Vampire Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8315::RULES.keywords, deck_limit: authored::card_8315::RULES.deck_limit }, effect: authored::card_8315::RULES.checked_effect(), triggers: authored::card_8315::RULES.triggers, activated: authored::card_8315::RULES.activated, enters: authored::card_8315::RULES.enters, entry: authored::card_8315::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_8315::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Augur of Autumn", oracle_id: Some("9e774188-caa1-4b62-b9cc-547f8e444b7f"), mana_cost: "{1}{G}{G}", type_line: "Creature — Human Druid", oracle_keywords: &["Coven"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8316::RULES.keywords, deck_limit: authored::card_8316::RULES.deck_limit }, effect: authored::card_8316::RULES.checked_effect(), triggers: authored::card_8316::RULES.triggers, activated: authored::card_8316::RULES.activated, enters: authored::card_8316::RULES.enters, entry: authored::card_8316::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 1 }, rules: &authored::card_8316::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bird Admirer", oracle_id: Some("58bd02ae-2676-4c9c-b24e-2bd51be8bde7"), mana_cost: "{2}{G}", type_line: "Creature — Human Archer Werewolf", oracle_keywords: &["Reach", "Transform", "Daybound"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8317::RULES.keywords, deck_limit: authored::card_8317::RULES.deck_limit }, effect: authored::card_8317::RULES.checked_effect(), triggers: authored::card_8317::RULES.triggers, activated: authored::card_8317::RULES.activated, enters: authored::card_8317::RULES.enters, entry: authored::card_8317::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_8317::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wing Shredder", oracle_id: None, mana_cost: "", type_line: "Creature — Werewolf", oracle_keywords: &["Reach", "Transform", "Nightbound"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8318::RULES.keywords, deck_limit: authored::card_8318::RULES.deck_limit }, effect: authored::card_8318::RULES.checked_effect(), triggers: authored::card_8318::RULES.triggers, activated: authored::card_8318::RULES.activated, enters: authored::card_8318::RULES.enters, entry: authored::card_8318::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8318::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bounding Wolf", oracle_id: Some("257f7c29-8857-429e-a421-9262982804e0"), mana_cost: "{2}{G}", type_line: "Creature — Wolf", oracle_keywords: &["Reach", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8319::RULES.keywords, deck_limit: authored::card_8319::RULES.deck_limit }, effect: authored::card_8319::RULES.checked_effect(), triggers: authored::card_8319::RULES.triggers, activated: authored::card_8319::RULES.activated, enters: authored::card_8319::RULES.enters, entry: authored::card_8319::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_8319::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Briarbridge Tracker", oracle_id: Some("8fe6e954-f19b-4d11-83d3-74c634d51bad"), mana_cost: "{2}{G}", type_line: "Creature — Human Scout", oracle_keywords: &["Investigate", "Vigilance"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8320::RULES.keywords, deck_limit: authored::card_8320::RULES.deck_limit }, effect: authored::card_8320::RULES.checked_effect(), triggers: authored::card_8320::RULES.triggers, activated: authored::card_8320::RULES.activated, enters: authored::card_8320::RULES.enters, entry: authored::card_8320::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_8320::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Brood Weaver", oracle_id: Some("f0a7ef59-7897-4e84-a85e-1fcbe3dc9f6a"), mana_cost: "{3}{G}", type_line: "Creature — Spider", oracle_keywords: &["Reach"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8321::RULES.keywords, deck_limit: authored::card_8321::RULES.deck_limit }, effect: authored::card_8321::RULES.checked_effect(), triggers: authored::card_8321::RULES.triggers, activated: authored::card_8321::RULES.activated, enters: authored::card_8321::RULES.enters, entry: authored::card_8321::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_8321::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Burly Breaker", oracle_id: Some("4cbfb898-e1ca-4e34-9cb2-11ba50272984"), mana_cost: "{3}{G}{G}", type_line: "Creature — Human Werewolf", oracle_keywords: &["Transform", "Daybound", "Ward"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8322::RULES.keywords, deck_limit: authored::card_8322::RULES.deck_limit }, effect: authored::card_8322::RULES.checked_effect(), triggers: authored::card_8322::RULES.triggers, activated: authored::card_8322::RULES.activated, enters: authored::card_8322::RULES.enters, entry: authored::card_8322::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 3 }, rules: &authored::card_8322::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dire-Strain Demolisher", oracle_id: None, mana_cost: "", type_line: "Creature — Werewolf", oracle_keywords: &["Transform", "Ward", "Nightbound"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8323::RULES.keywords, deck_limit: authored::card_8323::RULES.deck_limit }, effect: authored::card_8323::RULES.checked_effect(), triggers: authored::card_8323::RULES.triggers, activated: authored::card_8323::RULES.activated, enters: authored::card_8323::RULES.enters, entry: authored::card_8323::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8323::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Candlelit Cavalry", oracle_id: Some("edfd2614-8875-4741-b64b-390afc0d2376"), mana_cost: "{4}{G}", type_line: "Creature — Human Knight", oracle_keywords: &["Coven"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8324::RULES.keywords, deck_limit: authored::card_8324::RULES.deck_limit }, effect: authored::card_8324::RULES.checked_effect(), triggers: authored::card_8324::RULES.triggers, activated: authored::card_8324::RULES.activated, enters: authored::card_8324::RULES.enters, entry: authored::card_8324::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_8324::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Clear Shot", oracle_id: Some("0b8defd2-8530-47d7-a0c6-27aa5162dff6"), mana_cost: "{2}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8325::RULES.keywords, deck_limit: authored::card_8325::RULES.deck_limit }, effect: authored::card_8325::RULES.checked_effect(), triggers: authored::card_8325::RULES.triggers, activated: authored::card_8325::RULES.activated, enters: authored::card_8325::RULES.enters, entry: authored::card_8325::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_8325::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Consuming Blob", oracle_id: Some("818292cc-6261-47e4-b573-d92f03da6ded"), mana_cost: "{3}{G}{G}", type_line: "Creature — Ooze", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8326::RULES.keywords, deck_limit: authored::card_8326::RULES.deck_limit }, effect: authored::card_8326::RULES.checked_effect(), triggers: authored::card_8326::RULES.triggers, activated: authored::card_8326::RULES.activated, enters: authored::card_8326::RULES.enters, entry: authored::card_8326::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 3 }, rules: &authored::card_8326::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Contortionist Troupe", oracle_id: Some("be9bee08-ac04-42bc-93be-5a77482a7690"), mana_cost: "{X}{G}", type_line: "Creature — Human", oracle_keywords: &["Coven"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8327::RULES.keywords, deck_limit: authored::card_8327::RULES.deck_limit }, effect: authored::card_8327::RULES.checked_effect(), triggers: authored::card_8327::RULES.triggers, activated: authored::card_8327::RULES.activated, enters: authored::card_8327::RULES.enters, entry: authored::card_8327::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_8327::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dawnhart Mentor", oracle_id: Some("e12fb44a-524e-4603-a89c-fad8204fdb2b"), mana_cost: "{2}{G}", type_line: "Creature — Human Warlock", oracle_keywords: &["Coven"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8328::RULES.keywords, deck_limit: authored::card_8328::RULES.deck_limit }, effect: authored::card_8328::RULES.checked_effect(), triggers: authored::card_8328::RULES.triggers, activated: authored::card_8328::RULES.activated, enters: authored::card_8328::RULES.enters, entry: authored::card_8328::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_8328::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dawnhart Rejuvenator", oracle_id: Some("c6e92911-a100-43eb-ab4b-3778b0db1918"), mana_cost: "{3}{G}", type_line: "Creature — Human Warlock", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8329::RULES.keywords, deck_limit: authored::card_8329::RULES.deck_limit }, effect: authored::card_8329::RULES.checked_effect(), triggers: authored::card_8329::RULES.triggers, activated: authored::card_8329::RULES.activated, enters: authored::card_8329::RULES.enters, entry: authored::card_8329::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_8329::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deathbonnet Sprout", oracle_id: Some("c92d6f26-5856-42dc-9ee5-21292d78a1fb"), mana_cost: "{G}", type_line: "Creature — Fungus", oracle_keywords: &["Transform", "Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8330::RULES.keywords, deck_limit: authored::card_8330::RULES.deck_limit }, effect: authored::card_8330::RULES.checked_effect(), triggers: authored::card_8330::RULES.triggers, activated: authored::card_8330::RULES.activated, enters: authored::card_8330::RULES.enters, entry: authored::card_8330::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_8330::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deathbonnet Hulk", oracle_id: None, mana_cost: "", type_line: "Creature — Fungus Horror", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8331::RULES.keywords, deck_limit: authored::card_8331::RULES.deck_limit }, effect: authored::card_8331::RULES.checked_effect(), triggers: authored::card_8331::RULES.triggers, activated: authored::card_8331::RULES.activated, enters: authored::card_8331::RULES.enters, entry: authored::card_8331::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8331::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Defend the Celestus", oracle_id: Some("c079a636-cfd4-49cd-bcd4-54375b3fa355"), mana_cost: "{2}{G}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8332::RULES.keywords, deck_limit: authored::card_8332::RULES.deck_limit }, effect: authored::card_8332::RULES.checked_effect(), triggers: authored::card_8332::RULES.triggers, activated: authored::card_8332::RULES.activated, enters: authored::card_8332::RULES.enters, entry: authored::card_8332::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 2 }, rules: &authored::card_8332::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dryad's Revival", oracle_id: Some("8a69a0f0-5f0f-4098-ab6d-be3233af5cd3"), mana_cost: "{2}{G}", type_line: "Sorcery", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8333::RULES.keywords, deck_limit: authored::card_8333::RULES.deck_limit }, effect: authored::card_8333::RULES.checked_effect(), triggers: authored::card_8333::RULES.triggers, activated: authored::card_8333::RULES.activated, enters: authored::card_8333::RULES.enters, entry: authored::card_8333::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_8333::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Duel for Dominance", oracle_id: Some("5064a55a-9692-4a67-9e82-16250b9140d1"), mana_cost: "{1}{G}", type_line: "Instant", oracle_keywords: &["Fight", "Coven"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8334::RULES.keywords, deck_limit: authored::card_8334::RULES.deck_limit }, effect: authored::card_8334::RULES.checked_effect(), triggers: authored::card_8334::RULES.triggers, activated: authored::card_8334::RULES.activated, enters: authored::card_8334::RULES.enters, entry: authored::card_8334::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_8334::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Eccentric Farmer", oracle_id: Some("b51a852c-ccde-4d23-a3f3-a002f7eacdab"), mana_cost: "{2}{G}", type_line: "Creature — Human Peasant", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8335::RULES.keywords, deck_limit: authored::card_8335::RULES.deck_limit }, effect: authored::card_8335::RULES.checked_effect(), triggers: authored::card_8335::RULES.triggers, activated: authored::card_8335::RULES.activated, enters: authored::card_8335::RULES.enters, entry: authored::card_8335::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_8335::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Harvesttide Sentry", oracle_id: Some("6cd6b56d-d69e-4144-a6c7-8c066629435b"), mana_cost: "{1}{G}", type_line: "Creature — Human Warrior", oracle_keywords: &["Coven"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8336::RULES.keywords, deck_limit: authored::card_8336::RULES.deck_limit }, effect: authored::card_8336::RULES.checked_effect(), triggers: authored::card_8336::RULES.triggers, activated: authored::card_8336::RULES.activated, enters: authored::card_8336::RULES.enters, entry: authored::card_8336::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_8336::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hound Tamer", oracle_id: Some("e9208fc2-616d-4c32-bd66-76a8bf85a6b5"), mana_cost: "{2}{G}", type_line: "Creature — Human Werewolf", oracle_keywords: &["Transform", "Daybound", "Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8337::RULES.keywords, deck_limit: authored::card_8337::RULES.deck_limit }, effect: authored::card_8337::RULES.checked_effect(), triggers: authored::card_8337::RULES.triggers, activated: authored::card_8337::RULES.activated, enters: authored::card_8337::RULES.enters, entry: authored::card_8337::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_8337::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Untamed Pup", oracle_id: None, mana_cost: "", type_line: "Creature — Werewolf", oracle_keywords: &["Transform", "Trample", "Nightbound"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8338::RULES.keywords, deck_limit: authored::card_8338::RULES.deck_limit }, effect: authored::card_8338::RULES.checked_effect(), triggers: authored::card_8338::RULES.triggers, activated: authored::card_8338::RULES.activated, enters: authored::card_8338::RULES.enters, entry: authored::card_8338::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8338::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Howl of the Hunt", oracle_id: Some("22fe038e-033e-4632-a0d7-116492cded83"), mana_cost: "{2}{G}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8339::RULES.keywords, deck_limit: authored::card_8339::RULES.deck_limit }, effect: authored::card_8339::RULES.checked_effect(), triggers: authored::card_8339::RULES.triggers, activated: authored::card_8339::RULES.activated, enters: authored::card_8339::RULES.enters, entry: authored::card_8339::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_8339::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Might of the Old Ways", oracle_id: Some("266d3f06-c982-4427-b421-7520e5da5c2e"), mana_cost: "{1}{G}", type_line: "Instant", oracle_keywords: &["Coven"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8340::RULES.keywords, deck_limit: authored::card_8340::RULES.deck_limit }, effect: authored::card_8340::RULES.checked_effect(), triggers: authored::card_8340::RULES.triggers, activated: authored::card_8340::RULES.activated, enters: authored::card_8340::RULES.enters, entry: authored::card_8340::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_8340::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Outland Liberator", oracle_id: Some("9545f126-062f-4410-a362-e16255a128d6"), mana_cost: "{1}{G}", type_line: "Creature — Human Werewolf", oracle_keywords: &["Transform", "Daybound"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8341::RULES.keywords, deck_limit: authored::card_8341::RULES.deck_limit }, effect: authored::card_8341::RULES.checked_effect(), triggers: authored::card_8341::RULES.triggers, activated: authored::card_8341::RULES.activated, enters: authored::card_8341::RULES.enters, entry: authored::card_8341::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_8341::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Frenzied Trapbreaker", oracle_id: None, mana_cost: "", type_line: "Creature — Werewolf", oracle_keywords: &["Transform", "Nightbound"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8342::RULES.keywords, deck_limit: authored::card_8342::RULES.deck_limit }, effect: authored::card_8342::RULES.checked_effect(), triggers: authored::card_8342::RULES.triggers, activated: authored::card_8342::RULES.activated, enters: authored::card_8342::RULES.enters, entry: authored::card_8342::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8342::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Path to the Festival", oracle_id: Some("e54d4ecf-ebcc-4374-98e7-c682f83c82a9"), mana_cost: "{2}{G}", type_line: "Sorcery", oracle_keywords: &["Flashback", "Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8343::RULES.keywords, deck_limit: authored::card_8343::RULES.deck_limit }, effect: authored::card_8343::RULES.checked_effect(), triggers: authored::card_8343::RULES.triggers, activated: authored::card_8343::RULES.activated, enters: authored::card_8343::RULES.enters, entry: authored::card_8343::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_8343::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pestilent Wolf", oracle_id: Some("39940633-ef64-408e-ae8f-ade201fe7f06"), mana_cost: "{1}{G}", type_line: "Creature — Wolf", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8344::RULES.keywords, deck_limit: authored::card_8344::RULES.deck_limit }, effect: authored::card_8344::RULES.checked_effect(), triggers: authored::card_8344::RULES.triggers, activated: authored::card_8344::RULES.activated, enters: authored::card_8344::RULES.enters, entry: authored::card_8344::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_8344::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Plummet", oracle_id: Some("85bde6ac-3dd4-4946-8b57-24f57e3eae2b"), mana_cost: "{1}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8345::RULES.keywords, deck_limit: authored::card_8345::RULES.deck_limit }, effect: authored::card_8345::RULES.checked_effect(), triggers: authored::card_8345::RULES.triggers, activated: authored::card_8345::RULES.activated, enters: authored::card_8345::RULES.enters, entry: authored::card_8345::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_8345::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Primal Adversary", oracle_id: Some("087d6330-c9de-42b7-a804-1202bc6aa682"), mana_cost: "{2}{G}", type_line: "Creature — Wolf", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8346::RULES.keywords, deck_limit: authored::card_8346::RULES.deck_limit }, effect: authored::card_8346::RULES.checked_effect(), triggers: authored::card_8346::RULES.triggers, activated: authored::card_8346::RULES.activated, enters: authored::card_8346::RULES.enters, entry: authored::card_8346::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_8346::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Return to Nature", oracle_id: Some("777b8ec4-a783-4297-96b7-4f200d0eb734"), mana_cost: "{1}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8347::RULES.keywords, deck_limit: authored::card_8347::RULES.deck_limit }, effect: authored::card_8347::RULES.checked_effect(), triggers: authored::card_8347::RULES.triggers, activated: authored::card_8347::RULES.activated, enters: authored::card_8347::RULES.enters, entry: authored::card_8347::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_8347::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rise of the Ants", oracle_id: Some("d9d33dcd-3352-478e-afc4-40f2ff369c39"), mana_cost: "{4}{G}{G}", type_line: "Sorcery", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8348::RULES.keywords, deck_limit: authored::card_8348::RULES.deck_limit }, effect: authored::card_8348::RULES.checked_effect(), triggers: authored::card_8348::RULES.triggers, activated: authored::card_8348::RULES.activated, enters: authored::card_8348::RULES.enters, entry: authored::card_8348::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 4 }, rules: &authored::card_8348::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Saryth, the Viper's Fang", oracle_id: Some("4e07a0b3-f340-4ed1-a8a9-c25fe6f37fb3"), mana_cost: "{2}{G}{G}", type_line: "Legendary Creature — Human Warlock", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8349::RULES.keywords, deck_limit: authored::card_8349::RULES.deck_limit }, effect: authored::card_8349::RULES.checked_effect(), triggers: authored::card_8349::RULES.triggers, activated: authored::card_8349::RULES.activated, enters: authored::card_8349::RULES.enters, entry: authored::card_8349::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 2 }, rules: &authored::card_8349::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shadowbeast Sighting", oracle_id: Some("f05d5632-0a82-45bf-b66e-22cf4080ed5e"), mana_cost: "{3}{G}", type_line: "Sorcery", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8350::RULES.keywords, deck_limit: authored::card_8350::RULES.deck_limit }, effect: authored::card_8350::RULES.checked_effect(), triggers: authored::card_8350::RULES.triggers, activated: authored::card_8350::RULES.activated, enters: authored::card_8350::RULES.enters, entry: authored::card_8350::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_8350::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Storm the Festival", oracle_id: Some("5d03188b-fbc4-4e16-9fe6-db98dbdb7f68"), mana_cost: "{3}{G}{G}{G}", type_line: "Sorcery", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8351::RULES.keywords, deck_limit: authored::card_8351::RULES.deck_limit }, effect: authored::card_8351::RULES.checked_effect(), triggers: authored::card_8351::RULES.triggers, activated: authored::card_8351::RULES.activated, enters: authored::card_8351::RULES.enters, entry: authored::card_8351::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 3, 0], generic: 3 }, rules: &authored::card_8351::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tapping at the Window", oracle_id: Some("d5b80d04-1650-4b5d-9f9b-091ecd17b6e8"), mana_cost: "{1}{G}", type_line: "Sorcery", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8352::RULES.keywords, deck_limit: authored::card_8352::RULES.deck_limit }, effect: authored::card_8352::RULES.checked_effect(), triggers: authored::card_8352::RULES.triggers, activated: authored::card_8352::RULES.activated, enters: authored::card_8352::RULES.enters, entry: authored::card_8352::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_8352::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Timberland Guide", oracle_id: Some("bd8ba76f-d9e1-4c4d-83e1-6782fa3d01ba"), mana_cost: "{1}{G}", type_line: "Creature — Human Scout", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8353::RULES.keywords, deck_limit: authored::card_8353::RULES.deck_limit }, effect: authored::card_8353::RULES.checked_effect(), triggers: authored::card_8353::RULES.triggers, activated: authored::card_8353::RULES.activated, enters: authored::card_8353::RULES.enters, entry: authored::card_8353::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_8353::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tireless Hauler", oracle_id: Some("c31e9db3-5d9d-470a-871a-b4b5b0536db5"), mana_cost: "{4}{G}", type_line: "Creature — Human Werewolf", oracle_keywords: &["Vigilance", "Transform", "Daybound"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8354::RULES.keywords, deck_limit: authored::card_8354::RULES.deck_limit }, effect: authored::card_8354::RULES.checked_effect(), triggers: authored::card_8354::RULES.triggers, activated: authored::card_8354::RULES.activated, enters: authored::card_8354::RULES.enters, entry: authored::card_8354::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_8354::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dire-Strain Brawler", oracle_id: None, mana_cost: "", type_line: "Creature — Werewolf", oracle_keywords: &["Vigilance", "Transform", "Nightbound"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8355::RULES.keywords, deck_limit: authored::card_8355::RULES.deck_limit }, effect: authored::card_8355::RULES.checked_effect(), triggers: authored::card_8355::RULES.triggers, activated: authored::card_8355::RULES.activated, enters: authored::card_8355::RULES.enters, entry: authored::card_8355::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8355::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tovolar's Huntmaster", oracle_id: Some("18563bc9-6090-4629-b304-89a67d93f635"), mana_cost: "{4}{G}{G}", type_line: "Creature — Human Werewolf", oracle_keywords: &["Transform", "Daybound"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8356::RULES.keywords, deck_limit: authored::card_8356::RULES.deck_limit }, effect: authored::card_8356::RULES.checked_effect(), triggers: authored::card_8356::RULES.triggers, activated: authored::card_8356::RULES.activated, enters: authored::card_8356::RULES.enters, entry: authored::card_8356::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 4 }, rules: &authored::card_8356::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tovolar's Packleader", oracle_id: None, mana_cost: "", type_line: "Creature — Werewolf", oracle_keywords: &["Transform", "Fight", "Nightbound"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8357::RULES.keywords, deck_limit: authored::card_8357::RULES.deck_limit }, effect: authored::card_8357::RULES.checked_effect(), triggers: authored::card_8357::RULES.triggers, activated: authored::card_8357::RULES.activated, enters: authored::card_8357::RULES.enters, entry: authored::card_8357::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8357::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Turn the Earth", oracle_id: Some("ebb445f7-75da-4af4-9153-93d419c838e0"), mana_cost: "{G}", type_line: "Instant", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8358::RULES.keywords, deck_limit: authored::card_8358::RULES.deck_limit }, effect: authored::card_8358::RULES.checked_effect(), triggers: authored::card_8358::RULES.triggers, activated: authored::card_8358::RULES.activated, enters: authored::card_8358::RULES.enters, entry: authored::card_8358::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_8358::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Unnatural Growth", oracle_id: Some("7324abaa-48da-439d-9339-b0ea5eea612e"), mana_cost: "{1}{G}{G}{G}{G}", type_line: "Enchantment", oracle_keywords: &["Double"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8359::RULES.keywords, deck_limit: authored::card_8359::RULES.deck_limit }, effect: authored::card_8359::RULES.checked_effect(), triggers: authored::card_8359::RULES.triggers, activated: authored::card_8359::RULES.activated, enters: authored::card_8359::RULES.enters, entry: authored::card_8359::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 4, 0], generic: 1 }, rules: &authored::card_8359::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Willow Geist", oracle_id: Some("7a7096a7-ef1b-4015-b1eb-5c2174d7ec9a"), mana_cost: "{G}", type_line: "Creature — Treefolk Spirit", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8360::RULES.keywords, deck_limit: authored::card_8360::RULES.deck_limit }, effect: authored::card_8360::RULES.checked_effect(), triggers: authored::card_8360::RULES.triggers, activated: authored::card_8360::RULES.activated, enters: authored::card_8360::RULES.enters, entry: authored::card_8360::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_8360::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wrenn and Seven", oracle_id: Some("63a509ea-cedc-40e9-b4e8-0ff4fc356485"), mana_cost: "{3}{G}{G}", type_line: "Legendary Planeswalker — Wrenn", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8361::RULES.keywords, deck_limit: authored::card_8361::RULES.deck_limit }, effect: authored::card_8361::RULES.checked_effect(), triggers: authored::card_8361::RULES.triggers, activated: authored::card_8361::RULES.activated, enters: authored::card_8361::RULES.enters, entry: authored::card_8361::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 3 }, rules: &authored::card_8361::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Angelfire Ignition", oracle_id: Some("29e1c6e3-d76e-4388-b4e9-f732fdec4338"), mana_cost: "{1}{R}{W}", type_line: "Sorcery", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8362::RULES.keywords, deck_limit: authored::card_8362::RULES.deck_limit }, effect: authored::card_8362::RULES.checked_effect(), triggers: authored::card_8362::RULES.triggers, activated: authored::card_8362::RULES.activated, enters: authored::card_8362::RULES.enters, entry: authored::card_8362::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_8362::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Arcane Infusion", oracle_id: Some("d5251d47-11de-41f7-9965-1f921e12d927"), mana_cost: "{U}{R}", type_line: "Instant", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8363::RULES.keywords, deck_limit: authored::card_8363::RULES.deck_limit }, effect: authored::card_8363::RULES.checked_effect(), triggers: authored::card_8363::RULES.triggers, activated: authored::card_8363::RULES.activated, enters: authored::card_8363::RULES.enters, entry: authored::card_8363::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_8363::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Arlinn, the Pack's Hope", oracle_id: Some("f227ce07-7e96-4a36-ab7c-9be6e777d649"), mana_cost: "{2}{R}{G}", type_line: "Legendary Planeswalker — Arlinn", oracle_keywords: &["Transform", "Daybound"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8364::RULES.keywords, deck_limit: authored::card_8364::RULES.deck_limit }, effect: authored::card_8364::RULES.checked_effect(), triggers: authored::card_8364::RULES.triggers, activated: authored::card_8364::RULES.activated, enters: authored::card_8364::RULES.enters, entry: authored::card_8364::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 2 }, rules: &authored::card_8364::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Arlinn, the Moon's Fury", oracle_id: None, mana_cost: "", type_line: "Legendary Planeswalker — Arlinn", oracle_keywords: &["Transform", "Nightbound"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8365::RULES.keywords, deck_limit: authored::card_8365::RULES.deck_limit }, effect: authored::card_8365::RULES.checked_effect(), triggers: authored::card_8365::RULES.triggers, activated: authored::card_8365::RULES.activated, enters: authored::card_8365::RULES.enters, entry: authored::card_8365::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8365::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bladestitched Skaab", oracle_id: Some("d72b8254-3df8-431b-955a-ec2aea493e2b"), mana_cost: "{U}{B}", type_line: "Creature — Zombie Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8366::RULES.keywords, deck_limit: authored::card_8366::RULES.deck_limit }, effect: authored::card_8366::RULES.checked_effect(), triggers: authored::card_8366::RULES.triggers, activated: authored::card_8366::RULES.activated, enters: authored::card_8366::RULES.enters, entry: authored::card_8366::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_8366::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Can't Stay Away", oracle_id: Some("69ae219e-bf97-4626-9b16-7901f51f0343"), mana_cost: "{W}{B}", type_line: "Sorcery", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8367::RULES.keywords, deck_limit: authored::card_8367::RULES.deck_limit }, effect: authored::card_8367::RULES.checked_effect(), triggers: authored::card_8367::RULES.triggers, activated: authored::card_8367::RULES.activated, enters: authored::card_8367::RULES.enters, entry: authored::card_8367::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_8367::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Corpse Cobble", oracle_id: Some("5b0b6c8f-472a-4ee2-8368-3b17a2df498d"), mana_cost: "{U}{B}", type_line: "Instant", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8368::RULES.keywords, deck_limit: authored::card_8368::RULES.deck_limit }, effect: authored::card_8368::RULES.checked_effect(), triggers: authored::card_8368::RULES.triggers, activated: authored::card_8368::RULES.activated, enters: authored::card_8368::RULES.enters, entry: authored::card_8368::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_8368::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Croaking Counterpart", oracle_id: Some("142b2f24-49f6-4ef8-9731-9ae2e513f796"), mana_cost: "{1}{G}{U}", type_line: "Sorcery", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8369::RULES.keywords, deck_limit: authored::card_8369::RULES.deck_limit }, effect: authored::card_8369::RULES.checked_effect(), triggers: authored::card_8369::RULES.triggers, activated: authored::card_8369::RULES.activated, enters: authored::card_8369::RULES.enters, entry: authored::card_8369::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_8369::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dawnhart Wardens", oracle_id: Some("0604ed6c-a85f-41da-a163-0c414e57d133"), mana_cost: "{1}{G}{W}", type_line: "Creature — Human Warlock", oracle_keywords: &["Vigilance", "Coven"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8370::RULES.keywords, deck_limit: authored::card_8370::RULES.deck_limit }, effect: authored::card_8370::RULES.checked_effect(), triggers: authored::card_8370::RULES.triggers, activated: authored::card_8370::RULES.activated, enters: authored::card_8370::RULES.enters, entry: authored::card_8370::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_8370::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dennick, Pious Apprentice", oracle_id: Some("45802eb2-6848-416c-95e0-c1c1ea0620d0"), mana_cost: "{W}{U}", type_line: "Legendary Creature — Human Soldier", oracle_keywords: &["Lifelink", "Transform", "Disturb"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8371::RULES.keywords, deck_limit: authored::card_8371::RULES.deck_limit }, effect: authored::card_8371::RULES.checked_effect(), triggers: authored::card_8371::RULES.triggers, activated: authored::card_8371::RULES.activated, enters: authored::card_8371::RULES.enters, entry: authored::card_8371::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8371::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dennick, Pious Apparition", oracle_id: None, mana_cost: "", type_line: "Legendary Creature — Spirit Soldier", oracle_keywords: &["Flying", "Investigate"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8372::RULES.keywords, deck_limit: authored::card_8372::RULES.deck_limit }, effect: authored::card_8372::RULES.checked_effect(), triggers: authored::card_8372::RULES.triggers, activated: authored::card_8372::RULES.activated, enters: authored::card_8372::RULES.enters, entry: authored::card_8372::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8372::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Devoted Grafkeeper", oracle_id: Some("0a154fb2-9f23-4c22-baee-728492385d6d"), mana_cost: "{W}{U}", type_line: "Creature — Human Peasant", oracle_keywords: &["Transform", "Mill", "Disturb"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8373::RULES.keywords, deck_limit: authored::card_8373::RULES.deck_limit }, effect: authored::card_8373::RULES.checked_effect(), triggers: authored::card_8373::RULES.triggers, activated: authored::card_8373::RULES.activated, enters: authored::card_8373::RULES.enters, entry: authored::card_8373::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8373::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Departed Soulkeeper", oracle_id: None, mana_cost: "", type_line: "Creature — Spirit", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8374::RULES.keywords, deck_limit: authored::card_8374::RULES.deck_limit }, effect: authored::card_8374::RULES.checked_effect(), triggers: authored::card_8374::RULES.triggers, activated: authored::card_8374::RULES.activated, enters: authored::card_8374::RULES.enters, entry: authored::card_8374::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8374::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dire-Strain Rampage", oracle_id: Some("55281479-9d30-4f3e-afd0-66b0df5de68c"), mana_cost: "{1}{R}{G}", type_line: "Sorcery", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8375::RULES.keywords, deck_limit: authored::card_8375::RULES.deck_limit }, effect: authored::card_8375::RULES.checked_effect(), triggers: authored::card_8375::RULES.triggers, activated: authored::card_8375::RULES.activated, enters: authored::card_8375::RULES.enters, entry: authored::card_8375::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 1 }, rules: &authored::card_8375::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Diregraf Rebirth", oracle_id: Some("1920254f-0f65-4426-aabc-f3807476b67b"), mana_cost: "{3}{B}{G}", type_line: "Sorcery", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8376::RULES.keywords, deck_limit: authored::card_8376::RULES.deck_limit }, effect: authored::card_8376::RULES.checked_effect(), triggers: authored::card_8376::RULES.triggers, activated: authored::card_8376::RULES.activated, enters: authored::card_8376::RULES.enters, entry: authored::card_8376::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 3 }, rules: &authored::card_8376::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Faithful Mending", oracle_id: Some("b997a982-09e1-4ae1-a972-3c2e5f101e8c"), mana_cost: "{W}{U}", type_line: "Instant", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8377::RULES.keywords, deck_limit: authored::card_8377::RULES.deck_limit }, effect: authored::card_8377::RULES.checked_effect(), triggers: authored::card_8377::RULES.triggers, activated: authored::card_8377::RULES.activated, enters: authored::card_8377::RULES.enters, entry: authored::card_8377::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8377::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fleshtaker", oracle_id: Some("14d5fdb3-14a3-461d-8515-a520c2c9e666"), mana_cost: "{W}{B}", type_line: "Creature — Human Assassin", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8378::RULES.keywords, deck_limit: authored::card_8378::RULES.deck_limit }, effect: authored::card_8378::RULES.checked_effect(), triggers: authored::card_8378::RULES.triggers, activated: authored::card_8378::RULES.activated, enters: authored::card_8378::RULES.enters, entry: authored::card_8378::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_8378::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Florian, Voldaren Scion", oracle_id: Some("d74a2cbf-4d13-401d-9b3f-bfbde4942afd"), mana_cost: "{1}{B}{R}", type_line: "Legendary Creature — Vampire Noble", oracle_keywords: &["First strike"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8379::RULES.keywords, deck_limit: authored::card_8379::RULES.deck_limit }, effect: authored::card_8379::RULES.checked_effect(), triggers: authored::card_8379::RULES.triggers, activated: authored::card_8379::RULES.activated, enters: authored::card_8379::RULES.enters, entry: authored::card_8379::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 1 }, rules: &authored::card_8379::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Galvanic Iteration", oracle_id: Some("c51ed6e3-813b-49c4-b1de-7f92a77f8f6e"), mana_cost: "{U}{R}", type_line: "Instant", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8380::RULES.keywords, deck_limit: authored::card_8380::RULES.deck_limit }, effect: authored::card_8380::RULES.checked_effect(), triggers: authored::card_8380::RULES.triggers, activated: authored::card_8380::RULES.activated, enters: authored::card_8380::RULES.enters, entry: authored::card_8380::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_8380::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ghoulcaller's Harvest", oracle_id: Some("bbef4d8e-5861-4d50-9589-14b46c71e9af"), mana_cost: "{B}{G}", type_line: "Sorcery", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8381::RULES.keywords, deck_limit: authored::card_8381::RULES.deck_limit }, effect: authored::card_8381::RULES.checked_effect(), triggers: authored::card_8381::RULES.triggers, activated: authored::card_8381::RULES.activated, enters: authored::card_8381::RULES.enters, entry: authored::card_8381::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 0 }, rules: &authored::card_8381::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Grizzly Ghoul", oracle_id: Some("86783f8d-26c9-4b8c-a697-ab6facafeb67"), mana_cost: "{2}{B}{G}", type_line: "Creature — Zombie Bear", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8382::RULES.keywords, deck_limit: authored::card_8382::RULES.deck_limit }, effect: authored::card_8382::RULES.checked_effect(), triggers: authored::card_8382::RULES.triggers, activated: authored::card_8382::RULES.activated, enters: authored::card_8382::RULES.enters, entry: authored::card_8382::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 2 }, rules: &authored::card_8382::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hallowed Respite", oracle_id: Some("2d72454f-3d87-4acc-9f46-b8c579f44af8"), mana_cost: "{W}{U}", type_line: "Sorcery", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8383::RULES.keywords, deck_limit: authored::card_8383::RULES.deck_limit }, effect: authored::card_8383::RULES.checked_effect(), triggers: authored::card_8383::RULES.triggers, activated: authored::card_8383::RULES.activated, enters: authored::card_8383::RULES.enters, entry: authored::card_8383::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8383::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hungry for More", oracle_id: Some("3eaf1e6b-bf4c-4ea8-83ea-6827470fd802"), mana_cost: "{B}{R}", type_line: "Sorcery", oracle_keywords: &["Lifelink", "Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8384::RULES.keywords, deck_limit: authored::card_8384::RULES.deck_limit }, effect: authored::card_8384::RULES.checked_effect(), triggers: authored::card_8384::RULES.triggers, activated: authored::card_8384::RULES.activated, enters: authored::card_8384::RULES.enters, entry: authored::card_8384::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 0 }, rules: &authored::card_8384::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Join the Dance", oracle_id: Some("d8fc015c-7e6d-441d-bbeb-98ca74b21314"), mana_cost: "{G}{W}", type_line: "Sorcery", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8385::RULES.keywords, deck_limit: authored::card_8385::RULES.deck_limit }, effect: authored::card_8385::RULES.checked_effect(), triggers: authored::card_8385::RULES.triggers, activated: authored::card_8385::RULES.activated, enters: authored::card_8385::RULES.enters, entry: authored::card_8385::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_8385::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Katilda, Dawnhart Prime", oracle_id: Some("6c728edd-ab67-44ce-b19d-aa98dfce68bb"), mana_cost: "{G}{W}", type_line: "Legendary Creature — Human Warlock", oracle_keywords: &["Protection"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8386::RULES.keywords, deck_limit: authored::card_8386::RULES.deck_limit }, effect: authored::card_8386::RULES.checked_effect(), triggers: authored::card_8386::RULES.triggers, activated: authored::card_8386::RULES.activated, enters: authored::card_8386::RULES.enters, entry: authored::card_8386::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_8386::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kessig Naturalist", oracle_id: Some("54f8acb1-58f3-49d1-bff8-c1b578245936"), mana_cost: "{R}{G}", type_line: "Creature — Human Werewolf", oracle_keywords: &["Transform", "Daybound"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8387::RULES.keywords, deck_limit: authored::card_8387::RULES.deck_limit }, effect: authored::card_8387::RULES.checked_effect(), triggers: authored::card_8387::RULES.triggers, activated: authored::card_8387::RULES.activated, enters: authored::card_8387::RULES.enters, entry: authored::card_8387::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 0 }, rules: &authored::card_8387::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lord of the Ulvenwald", oracle_id: None, mana_cost: "", type_line: "Creature — Werewolf", oracle_keywords: &["Transform", "Nightbound"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8388::RULES.keywords, deck_limit: authored::card_8388::RULES.deck_limit }, effect: authored::card_8388::RULES.checked_effect(), triggers: authored::card_8388::RULES.triggers, activated: authored::card_8388::RULES.activated, enters: authored::card_8388::RULES.enters, entry: authored::card_8388::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8388::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Liesa, Forgotten Archangel", oracle_id: Some("efcaadbe-24e3-4dfc-b08c-a910f003d427"), mana_cost: "{2}{W}{W}{B}", type_line: "Legendary Creature — Angel", oracle_keywords: &["Flying", "Lifelink"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8389::RULES.keywords, deck_limit: authored::card_8389::RULES.deck_limit }, effect: authored::card_8389::RULES.checked_effect(), triggers: authored::card_8389::RULES.triggers, activated: authored::card_8389::RULES.activated, enters: authored::card_8389::RULES.enters, entry: authored::card_8389::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_8389::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ludevic, Necrogenius", oracle_id: Some("f6f684f6-0c8a-4676-ba4e-d3e064293128"), mana_cost: "{U}{B}", type_line: "Legendary Creature — Human Wizard", oracle_keywords: &["Transform", "Mill"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8390::RULES.keywords, deck_limit: authored::card_8390::RULES.deck_limit }, effect: authored::card_8390::RULES.checked_effect(), triggers: authored::card_8390::RULES.triggers, activated: authored::card_8390::RULES.activated, enters: authored::card_8390::RULES.enters, entry: authored::card_8390::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_8390::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Olag, Ludevic's Hubris", oracle_id: None, mana_cost: "", type_line: "Legendary Creature — Zombie", oracle_keywords: &["Transform"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8391::RULES.keywords, deck_limit: authored::card_8391::RULES.deck_limit }, effect: authored::card_8391::RULES.checked_effect(), triggers: authored::card_8391::RULES.triggers, activated: authored::card_8391::RULES.activated, enters: authored::card_8391::RULES.enters, entry: authored::card_8391::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8391::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Old Stickfingers", oracle_id: Some("1d85eec2-80db-466c-bd48-d2a12866e8bd"), mana_cost: "{X}{B}{G}", type_line: "Legendary Creature — Horror", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8392::RULES.keywords, deck_limit: authored::card_8392::RULES.deck_limit }, effect: authored::card_8392::RULES.checked_effect(), triggers: authored::card_8392::RULES.triggers, activated: authored::card_8392::RULES.activated, enters: authored::card_8392::RULES.enters, entry: authored::card_8392::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 0 }, rules: &authored::card_8392::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rem Karolus, Stalwart Slayer", oracle_id: Some("21971c8b-ff9b-40f8-8c9a-93d26c2615b7"), mana_cost: "{1}{R}{W}", type_line: "Legendary Creature — Human Knight", oracle_keywords: &["Flying", "Haste"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8393::RULES.keywords, deck_limit: authored::card_8393::RULES.deck_limit }, effect: authored::card_8393::RULES.checked_effect(), triggers: authored::card_8393::RULES.triggers, activated: authored::card_8393::RULES.activated, enters: authored::card_8393::RULES.enters, entry: authored::card_8393::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_8393::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rite of Harmony", oracle_id: Some("af94fd87-ea37-49eb-b5e6-0b1846f23859"), mana_cost: "{G}{W}", type_line: "Instant", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8394::RULES.keywords, deck_limit: authored::card_8394::RULES.deck_limit }, effect: authored::card_8394::RULES.checked_effect(), triggers: authored::card_8394::RULES.triggers, activated: authored::card_8394::RULES.activated, enters: authored::card_8394::RULES.enters, entry: authored::card_8394::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_8394::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rite of Oblivion", oracle_id: Some("99957aa7-b654-41b5-9b96-7bce47545d25"), mana_cost: "{W}{B}", type_line: "Sorcery", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8395::RULES.keywords, deck_limit: authored::card_8395::RULES.deck_limit }, effect: authored::card_8395::RULES.checked_effect(), triggers: authored::card_8395::RULES.triggers, activated: authored::card_8395::RULES.activated, enters: authored::card_8395::RULES.enters, entry: authored::card_8395::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_8395::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rootcoil Creeper", oracle_id: Some("101f06f8-7980-41d1-98fa-3cb959380737"), mana_cost: "{G}{U}", type_line: "Creature — Plant Horror", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8396::RULES.keywords, deck_limit: authored::card_8396::RULES.deck_limit }, effect: authored::card_8396::RULES.checked_effect(), triggers: authored::card_8396::RULES.triggers, activated: authored::card_8396::RULES.activated, enters: authored::card_8396::RULES.enters, entry: authored::card_8396::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_8396::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sacred Fire", oracle_id: Some("812bf52c-37f5-41c9-8a69-009fddbafb3f"), mana_cost: "{R}{W}", type_line: "Instant", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8397::RULES.keywords, deck_limit: authored::card_8397::RULES.deck_limit }, effect: authored::card_8397::RULES.checked_effect(), triggers: authored::card_8397::RULES.triggers, activated: authored::card_8397::RULES.activated, enters: authored::card_8397::RULES.enters, entry: authored::card_8397::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_8397::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sigarda, Champion of Light", oracle_id: Some("24919141-82d2-42ad-963c-e53511a868b3"), mana_cost: "{1}{G}{W}{W}", type_line: "Legendary Creature — Angel", oracle_keywords: &["Flying", "Trample", "Coven"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8398::RULES.keywords, deck_limit: authored::card_8398::RULES.deck_limit }, effect: authored::card_8398::RULES.checked_effect(), triggers: authored::card_8398::RULES.triggers, activated: authored::card_8398::RULES.activated, enters: authored::card_8398::RULES.enters, entry: authored::card_8398::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_8398::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Siphon Insight", oracle_id: Some("aee82122-d13e-4175-b499-9dde718e4da9"), mana_cost: "{U}{B}", type_line: "Instant", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8399::RULES.keywords, deck_limit: authored::card_8399::RULES.deck_limit }, effect: authored::card_8399::RULES.checked_effect(), triggers: authored::card_8399::RULES.triggers, activated: authored::card_8399::RULES.activated, enters: authored::card_8399::RULES.enters, entry: authored::card_8399::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_8399::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Slogurk, the Overslime", oracle_id: Some("cee836f1-87a4-43db-a6ea-55575a4ce781"), mana_cost: "{1}{G}{U}", type_line: "Legendary Creature — Ooze", oracle_keywords: &["Trample"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8400::RULES.keywords, deck_limit: authored::card_8400::RULES.deck_limit }, effect: authored::card_8400::RULES.checked_effect(), triggers: authored::card_8400::RULES.triggers, activated: authored::card_8400::RULES.activated, enters: authored::card_8400::RULES.enters, entry: authored::card_8400::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_8400::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Storm Skreelix", oracle_id: Some("0ccd1084-64bb-41ee-81c0-666af434b8df"), mana_cost: "{3}{U}{R}", type_line: "Creature — Drake Horror", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8401::RULES.keywords, deck_limit: authored::card_8401::RULES.deck_limit }, effect: authored::card_8401::RULES.checked_effect(), triggers: authored::card_8401::RULES.triggers, activated: authored::card_8401::RULES.activated, enters: authored::card_8401::RULES.enters, entry: authored::card_8401::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_8401::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sunrise Cavalier", oracle_id: Some("0718ea67-ced3-46bc-9164-8841e6bd73ae"), mana_cost: "{1}{R}{W}", type_line: "Creature — Human Knight", oracle_keywords: &["Haste", "Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8402::RULES.keywords, deck_limit: authored::card_8402::RULES.deck_limit }, effect: authored::card_8402::RULES.checked_effect(), triggers: authored::card_8402::RULES.triggers, activated: authored::card_8402::RULES.activated, enters: authored::card_8402::RULES.enters, entry: authored::card_8402::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_8402::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Teferi, Who Slows the Sunset", oracle_id: Some("98c389ed-b960-42e2-9c76-a062f77c9a78"), mana_cost: "{2}{W}{U}", type_line: "Legendary Planeswalker — Teferi", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8403::RULES.keywords, deck_limit: authored::card_8403::RULES.deck_limit }, effect: authored::card_8403::RULES.checked_effect(), triggers: authored::card_8403::RULES.triggers, activated: authored::card_8403::RULES.activated, enters: authored::card_8403::RULES.enters, entry: authored::card_8403::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8403::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tovolar, Dire Overlord", oracle_id: Some("45d49831-548a-4a0e-9a18-9f7397913895"), mana_cost: "{1}{R}{G}", type_line: "Legendary Creature — Human Werewolf", oracle_keywords: &["Daybound", "Transform"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8404::RULES.keywords, deck_limit: authored::card_8404::RULES.deck_limit }, effect: authored::card_8404::RULES.checked_effect(), triggers: authored::card_8404::RULES.triggers, activated: authored::card_8404::RULES.activated, enters: authored::card_8404::RULES.enters, entry: authored::card_8404::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 1 }, rules: &authored::card_8404::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tovolar, the Midnight Scourge", oracle_id: None, mana_cost: "", type_line: "Legendary Creature — Werewolf", oracle_keywords: &["Transform", "Nightbound"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8405::RULES.keywords, deck_limit: authored::card_8405::RULES.deck_limit }, effect: authored::card_8405::RULES.checked_effect(), triggers: authored::card_8405::RULES.triggers, activated: authored::card_8405::RULES.activated, enters: authored::card_8405::RULES.enters, entry: authored::card_8405::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8405::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Unnatural Moonrise", oracle_id: Some("df33b298-9e4b-4522-96e5-c8d8d6af2bb4"), mana_cost: "{R}{G}", type_line: "Sorcery", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8406::RULES.keywords, deck_limit: authored::card_8406::RULES.deck_limit }, effect: authored::card_8406::RULES.checked_effect(), triggers: authored::card_8406::RULES.triggers, activated: authored::card_8406::RULES.activated, enters: authored::card_8406::RULES.enters, entry: authored::card_8406::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 0 }, rules: &authored::card_8406::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vadrik, Astral Archmage", oracle_id: Some("a9ab17ce-ba07-4ce8-99f9-9c4c633957f7"), mana_cost: "{1}{U}{R}", type_line: "Legendary Creature — Human Wizard", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8407::RULES.keywords, deck_limit: authored::card_8407::RULES.deck_limit }, effect: authored::card_8407::RULES.checked_effect(), triggers: authored::card_8407::RULES.triggers, activated: authored::card_8407::RULES.activated, enters: authored::card_8407::RULES.enters, entry: authored::card_8407::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_8407::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vampire Socialite", oracle_id: Some("91a45e96-2a93-4c48-b472-11904d2b856d"), mana_cost: "{B}{R}", type_line: "Creature — Vampire Noble", oracle_keywords: &["Menace"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8408::RULES.keywords, deck_limit: authored::card_8408::RULES.deck_limit }, effect: authored::card_8408::RULES.checked_effect(), triggers: authored::card_8408::RULES.triggers, activated: authored::card_8408::RULES.activated, enters: authored::card_8408::RULES.enters, entry: authored::card_8408::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 0 }, rules: &authored::card_8408::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wake to Slaughter", oracle_id: Some("78eb5399-8c8b-4310-b585-e4ccd9d7c9cc"), mana_cost: "{3}{B}{R}", type_line: "Sorcery", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8409::RULES.keywords, deck_limit: authored::card_8409::RULES.deck_limit }, effect: authored::card_8409::RULES.checked_effect(), triggers: authored::card_8409::RULES.triggers, activated: authored::card_8409::RULES.activated, enters: authored::card_8409::RULES.enters, entry: authored::card_8409::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 3 }, rules: &authored::card_8409::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Winterthorn Blessing", oracle_id: Some("4b4bdbdc-3934-471b-9027-31277e7765ab"), mana_cost: "{G}{U}", type_line: "Sorcery", oracle_keywords: &["Flashback"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8410::RULES.keywords, deck_limit: authored::card_8410::RULES.deck_limit }, effect: authored::card_8410::RULES.checked_effect(), triggers: authored::card_8410::RULES.triggers, activated: authored::card_8410::RULES.activated, enters: authored::card_8410::RULES.enters, entry: authored::card_8410::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_8410::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Celestus", oracle_id: Some("c0ad2b5f-066b-424b-bddf-d3014731e599"), mana_cost: "{3}", type_line: "Legendary Artifact", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8411::RULES.keywords, deck_limit: authored::card_8411::RULES.deck_limit }, effect: authored::card_8411::RULES.checked_effect(), triggers: authored::card_8411::RULES.triggers, activated: authored::card_8411::RULES.activated, enters: authored::card_8411::RULES.enters, entry: authored::card_8411::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_8411::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Crossroads Candleguide", oracle_id: Some("1b817184-4965-4186-bfa9-6d9cf198050e"), mana_cost: "{4}", type_line: "Artifact Creature — Scarecrow", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8412::RULES.keywords, deck_limit: authored::card_8412::RULES.deck_limit }, effect: authored::card_8412::RULES.checked_effect(), triggers: authored::card_8412::RULES.triggers, activated: authored::card_8412::RULES.activated, enters: authored::card_8412::RULES.enters, entry: authored::card_8412::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_8412::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Jack-o'-Lantern", oracle_id: Some("192b5dd7-f420-4d5b-86d6-66e86fa67f41"), mana_cost: "{1}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8413::RULES.keywords, deck_limit: authored::card_8413::RULES.deck_limit }, effect: authored::card_8413::RULES.checked_effect(), triggers: authored::card_8413::RULES.triggers, activated: authored::card_8413::RULES.activated, enters: authored::card_8413::RULES.enters, entry: authored::card_8413::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8413::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Moonsilver Key", oracle_id: Some("373395b2-f04b-46c9-b9f4-4f6815b71009"), mana_cost: "{2}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8414::RULES.keywords, deck_limit: authored::card_8414::RULES.deck_limit }, effect: authored::card_8414::RULES.checked_effect(), triggers: authored::card_8414::RULES.triggers, activated: authored::card_8414::RULES.activated, enters: authored::card_8414::RULES.enters, entry: authored::card_8414::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8414::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mystic Skull", oracle_id: Some("1a7e367e-1d8d-463d-a35f-4bad44a5ebea"), mana_cost: "{2}", type_line: "Artifact", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8415::RULES.keywords, deck_limit: authored::card_8415::RULES.deck_limit }, effect: authored::card_8415::RULES.checked_effect(), triggers: authored::card_8415::RULES.triggers, activated: authored::card_8415::RULES.activated, enters: authored::card_8415::RULES.enters, entry: authored::card_8415::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8415::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mystic Monstrosity", oracle_id: None, mana_cost: "", type_line: "Artifact Creature — Construct", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8416::RULES.keywords, deck_limit: authored::card_8416::RULES.deck_limit }, effect: authored::card_8416::RULES.checked_effect(), triggers: authored::card_8416::RULES.triggers, activated: authored::card_8416::RULES.activated, enters: authored::card_8416::RULES.enters, entry: authored::card_8416::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8416::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pithing Needle", oracle_id: Some("a188fe7e-68de-4c7c-806c-bfe8fc7b44bf"), mana_cost: "{1}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8417::RULES.keywords, deck_limit: authored::card_8417::RULES.deck_limit }, effect: authored::card_8417::RULES.checked_effect(), triggers: authored::card_8417::RULES.triggers, activated: authored::card_8417::RULES.activated, enters: authored::card_8417::RULES.enters, entry: authored::card_8417::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8417::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Silver Bolt", oracle_id: Some("b29a0686-2246-47a9-974d-4425e8a5546c"), mana_cost: "{1}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8418::RULES.keywords, deck_limit: authored::card_8418::RULES.deck_limit }, effect: authored::card_8418::RULES.checked_effect(), triggers: authored::card_8418::RULES.triggers, activated: authored::card_8418::RULES.activated, enters: authored::card_8418::RULES.enters, entry: authored::card_8418::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8418::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stuffed Bear", oracle_id: Some("1402c116-194e-49ca-a8c1-09ca659c220c"), mana_cost: "{2}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8419::RULES.keywords, deck_limit: authored::card_8419::RULES.deck_limit }, effect: authored::card_8419::RULES.checked_effect(), triggers: authored::card_8419::RULES.triggers, activated: authored::card_8419::RULES.activated, enters: authored::card_8419::RULES.enters, entry: authored::card_8419::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8419::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Field of Ruin", oracle_id: Some("f825c98f-a327-440b-8c0d-ebe02e23bfb7"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8420::RULES.keywords, deck_limit: authored::card_8420::RULES.deck_limit }, effect: authored::card_8420::RULES.checked_effect(), triggers: authored::card_8420::RULES.triggers, activated: authored::card_8420::RULES.activated, enters: authored::card_8420::RULES.enters, entry: authored::card_8420::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8420::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hostile Hostel", oracle_id: Some("1b340f71-502f-48e9-85ed-9af62f356115"), mana_cost: "", type_line: "Land", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8421::RULES.keywords, deck_limit: authored::card_8421::RULES.deck_limit }, effect: authored::card_8421::RULES.checked_effect(), triggers: authored::card_8421::RULES.triggers, activated: authored::card_8421::RULES.activated, enters: authored::card_8421::RULES.enters, entry: authored::card_8421::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8421::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Creeping Inn", oracle_id: None, mana_cost: "", type_line: "Artifact Creature — Horror Construct", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8422::RULES.keywords, deck_limit: authored::card_8422::RULES.deck_limit }, effect: authored::card_8422::RULES.checked_effect(), triggers: authored::card_8422::RULES.triggers, activated: authored::card_8422::RULES.activated, enters: authored::card_8422::RULES.enters, entry: authored::card_8422::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8422::RULES },
];
}
pub use cards::ENTRIES;
