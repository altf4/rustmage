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
pub(super) mod card_18164 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/token_human_cleric.rs"));
const _: () = assert!(matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18165 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/brain_in_a_jar.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18166 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/choked_estuary.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18167 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/corrupted_grafstone.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18168 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/drownyard_temple.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18169 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/foreboding_ruins.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18170 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/fortified_village.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18171 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/game_trail.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18172 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/harvest_hand_scrounged_scythe.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18173 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/scrounged_scythe.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18174 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/murderer_s_axe.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18175 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/neglected_heirloom_ashmouth_blade.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18176 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/ashmouth_blade.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18177 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/port_town.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18178 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/runaway_carriage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18179 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/skeleton_key.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18180 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/slayer_s_plate.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18181 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/tamiyo_s_journal.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18182 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/thraben_gargoyle_stonewing_antagonizer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18183 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/stonewing_antagonizer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18184 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/westvale_abbey_ormendahl_profane_prince.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18185 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/ormendahl_profane_prince.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18186 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/emblem_jace_unraveler_of_secrets.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18187 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/aberrant_researcher_perfected_form.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18188 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/perfected_form.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18189 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/always_watching.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18190 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/angel_of_deliverance.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18191 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/archangel_avacyn_avacyn_the_purifier.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18192 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/avacyn_the_purifier.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18193 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/avacynian_missionaries_lunarch_inquisitors.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18194 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/lunarch_inquisitors.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18195 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/bound_by_moonsilver.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18196 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/broken_concentration.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18197 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/bygone_bishop.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18198 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/compelling_deterrence.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18199 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/confirm_suspicions.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18200 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/daring_sleuth_bearer_of_overwhelming_truths.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18201 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/bearer_of_overwhelming_truths.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18202 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/declaration_in_stone.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18203 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/descend_upon_the_sinful.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18204 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/drogskol_cavalry.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18205 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/drunau_corpse_trawler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18206 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/eerie_interlude.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18207 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/engulf_the_shore.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18208 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/epiphany_at_the_drownyard.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18209 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/erdwal_illuminator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18210 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/fleeting_memories.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18211 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/forgotten_creation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18212 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/geralf_s_masterpiece.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18213 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/ghostly_wings.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18214 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/gryff_s_boon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18215 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/hanweir_militia_captain_westvale_cult_leader.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18216 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/westvale_cult_leader.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18217 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/hope_against_hope.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18218 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/humble_the_brute.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18219 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/invasive_surgery.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18220 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/invocation_of_saint_traft.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18221 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/jace_unraveler_of_secrets.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18222 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/manic_scribe.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18223 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/nahiri_s_machinations.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18224 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/nearheath_chaplain.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18225 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/nephalia_moondrakes.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18226 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/not_forgotten.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18227 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/odric_lunarch_marshal.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18228 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/ongoing_investigation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18229 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/open_the_armory.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18230 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/paranoid_parish_blade.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18231 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/pious_evangel_wayward_disciple.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18232 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/wayward_disciple.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18233 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/pore_over_the_pages.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18234 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/rattlechains.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18235 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/reaper_of_flight_moonsilver.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18236 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/rise_from_the_tides.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18237 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/silburlind_snapper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18238 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/silverstrike.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18239 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/spectral_shepherd.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18240 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/startled_awake_persistent_nightmare.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18241 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/persistent_nightmare.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18242 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/stitchwing_skaab.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18243 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/tenacity.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18244 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/thalia_s_lieutenant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18245 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/thing_in_the_ice_awoken_horror.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18246 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/awoken_horror.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18247 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/topplegeist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18248 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/town_gossipmonger_incited_rabble.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18249 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/incited_rabble.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18250 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/trail_of_evidence.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18251 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/uninvited_geist_unimpeded_trespasser.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18252 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/unimpeded_trespasser.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18253 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/welcome_to_the_fold.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18254 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/token_vampire_knight.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18255 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/accursed_witch_infectious_curse.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18256 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/infectious_curse.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18257 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/asylum_visitor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18258 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/avacyn_s_judgment.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18259 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/behind_the_scenes.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18260 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/behold_the_beyond.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18261 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/biting_rain.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18262 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/breakneck_rider_neck_breaker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18263 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/neck_breaker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18264 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/burn_from_within.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18265 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/call_the_bloodline.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18266 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/convicted_killer_branded_howler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18267 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/branded_howler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18268 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/creeping_dread.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18269 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/dance_with_devils.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18270 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/devils_playground.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18271 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/diregraf_colossus.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18272 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/dissension_in_the_ranks.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18273 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/elusive_tormentor_insidious_mist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18274 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/insidious_mist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18275 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/ever_after.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18276 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/falkenrath_gorger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18277 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/flameblade_angel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18278 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/from_under_the_floorboards.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18279 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/gatstaf_arsonists_gatstaf_ravagers.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18280 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/gatstaf_ravagers.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18281 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/geier_reach_bandit_vildin_pack_alpha.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18282 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/vildin_pack_alpha.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18283 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/geistblast.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18284 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/ghoulsteed.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18285 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/gibbering_fiend.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18286 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/goldnight_castigator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18287 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/harness_the_storm.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18288 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/heir_of_falkenrath_heir_to_the_night.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18289 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/heir_to_the_night.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18290 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/howlpack_wolf.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18291 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/incorrigible_youths.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18292 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/indulgent_aristocrat.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18293 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/inner_struggle.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18294 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/kessig_forgemaster_flameheart_werewolf.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18295 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/flameheart_werewolf.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18296 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/kindly_stranger_demon_possessed_witch.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18297 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/demon_possessed_witch.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18298 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/liliana_s_indignation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18299 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/malevolent_whispers.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18300 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/markov_dreadknight.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18301 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/mindwrack_demon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18302 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/morkrut_necropod.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18303 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/olivia_s_bloodsworn.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18304 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/olivia_mobilized_for_war.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18305 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/pale_rider_of_trostad.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18306 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/pick_the_brain.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18307 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/ravenous_bloodseeker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18308 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/relentless_dead.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18309 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/scourge_wolf.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18310 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/sin_prodder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18311 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/sinister_concoction.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18312 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/skin_invasion_skin_shedder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18313 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/skin_shedder.rs"));
const _: () = assert!(matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18314 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/spiteful_motives.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18315 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/stensia_masquerade.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18316 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/to_the_slaughter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18317 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/tooth_collector.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18318 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/triskaidekaphobia.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18319 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/ulrich_s_kindred.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18320 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/village_messenger_moonrise_intruder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18321 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/moonrise_intruder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18322 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/wolf_of_devil_s_breach.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18323 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/token_ooze.rs"));
const _: () = assert!(matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18324 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/emblem_arlinn_embraced_by_the_moon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18325 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/altered_ego.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18326 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/anguished_unmaking.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18327 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/arlinn_kord_arlinn_embraced_by_the_moon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18328 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/arlinn_embraced_by_the_moon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18329 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/autumnal_gloom_ancient_of_the_equinox.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18330 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/ancient_of_the_equinox.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18331 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/briarbridge_patrol.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18332 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/crawling_sensation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18333 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/cryptolith_rite.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18334 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/cult_of_the_waxing_moon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18335 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/deathcap_cultivator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18336 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/duskwatch_recruiter_krallenhorde_howler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18337 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/krallenhorde_howler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18338 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/fevered_visions.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18339 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/fork_in_the_road.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18340 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/gloomwidow.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18341 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/graf_mole.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18342 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/hermit_of_the_natterknolls_lone_wolf_of_the_natterknolls.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18343 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/lone_wolf_of_the_natterknolls.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18344 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/hinterland_logger_timber_shredder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18345 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/timber_shredder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18346 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/howlpack_resurgence.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18347 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/inexorable_blob.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18348 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/lambholt_pacifist_lambholt_butcher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18349 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/lambholt_butcher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18350 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/moonlight_hunt.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18351 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/nahiri_the_harbinger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18352 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/obsessive_skinner.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18353 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/pack_guardian.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18354 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/prized_amalgam.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18355 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/sage_of_ancient_lore_werewolf_of_ancient_hunger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18356 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/werewolf_of_ancient_hunger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18357 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/seasons_past.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18358 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/second_harvest.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18359 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/sigarda_heron_s_grace.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18360 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/silverfur_partisan.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18361 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/solitary_hunter_one_of_the_pack.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_18362 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/one_of_the_pack.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18363 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/sorin_grim_nemesis.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18364 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/soul_swallower.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18365 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/the_gitrog_monster.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18366 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/tireless_tracker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18367 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/traverse_the_ulvenwald.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18368 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/ulvenwald_hydra.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18369 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/ulvenwald_mysteries.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18370 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/veteran_cathar.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_18371 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/soi/weirding_wood.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
}
#[rustfmt::skip]
pub static ENTRIES: [CatalogueEntry; 208] = [
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/soi-human-cleric", oracle_id: None, mana_cost: "", type_line: "Creature — Human Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18164::RULES.keywords, deck_limit: authored::card_18164::RULES.deck_limit }, effect: authored::card_18164::RULES.checked_effect(), triggers: authored::card_18164::RULES.triggers, activated: authored::card_18164::RULES.activated, enters: authored::card_18164::RULES.enters, entry: authored::card_18164::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18164::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Brain in a Jar", oracle_id: Some("321dbd10-1d48-49fc-ba6a-1df241a53338"), mana_cost: "{2}", type_line: "Artifact", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18165::RULES.keywords, deck_limit: authored::card_18165::RULES.deck_limit }, effect: authored::card_18165::RULES.checked_effect(), triggers: authored::card_18165::RULES.triggers, activated: authored::card_18165::RULES.activated, enters: authored::card_18165::RULES.enters, entry: authored::card_18165::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18165::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Choked Estuary", oracle_id: Some("d473b507-8c33-4118-bc10-b0a268776074"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18166::RULES.keywords, deck_limit: authored::card_18166::RULES.deck_limit }, effect: authored::card_18166::RULES.checked_effect(), triggers: authored::card_18166::RULES.triggers, activated: authored::card_18166::RULES.activated, enters: authored::card_18166::RULES.enters, entry: authored::card_18166::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18166::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Corrupted Grafstone", oracle_id: Some("4c702b96-3288-435d-9154-5b7454419896"), mana_cost: "{2}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18167::RULES.keywords, deck_limit: authored::card_18167::RULES.deck_limit }, effect: authored::card_18167::RULES.checked_effect(), triggers: authored::card_18167::RULES.triggers, activated: authored::card_18167::RULES.activated, enters: authored::card_18167::RULES.enters, entry: authored::card_18167::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18167::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Drownyard Temple", oracle_id: Some("c30f9be4-c274-4ad0-b5d7-7d3421aa4277"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18168::RULES.keywords, deck_limit: authored::card_18168::RULES.deck_limit }, effect: authored::card_18168::RULES.checked_effect(), triggers: authored::card_18168::RULES.triggers, activated: authored::card_18168::RULES.activated, enters: authored::card_18168::RULES.enters, entry: authored::card_18168::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18168::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Foreboding Ruins", oracle_id: Some("5c87e2fa-77f1-4978-b25f-f14d227301d1"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18169::RULES.keywords, deck_limit: authored::card_18169::RULES.deck_limit }, effect: authored::card_18169::RULES.checked_effect(), triggers: authored::card_18169::RULES.triggers, activated: authored::card_18169::RULES.activated, enters: authored::card_18169::RULES.enters, entry: authored::card_18169::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18169::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fortified Village", oracle_id: Some("56f1a16a-9f41-41fb-b580-c200bca27cd6"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18170::RULES.keywords, deck_limit: authored::card_18170::RULES.deck_limit }, effect: authored::card_18170::RULES.checked_effect(), triggers: authored::card_18170::RULES.triggers, activated: authored::card_18170::RULES.activated, enters: authored::card_18170::RULES.enters, entry: authored::card_18170::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18170::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Game Trail", oracle_id: Some("00de57d2-7cb6-4337-9bc6-f6711e4dfabf"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18171::RULES.keywords, deck_limit: authored::card_18171::RULES.deck_limit }, effect: authored::card_18171::RULES.checked_effect(), triggers: authored::card_18171::RULES.triggers, activated: authored::card_18171::RULES.activated, enters: authored::card_18171::RULES.enters, entry: authored::card_18171::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18171::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Harvest Hand", oracle_id: Some("ffd3c928-af42-4d69-8d22-a4c72f93b1c7"), mana_cost: "{3}", type_line: "Artifact Creature — Scarecrow", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18172::RULES.keywords, deck_limit: authored::card_18172::RULES.deck_limit }, effect: authored::card_18172::RULES.checked_effect(), triggers: authored::card_18172::RULES.triggers, activated: authored::card_18172::RULES.activated, enters: authored::card_18172::RULES.enters, entry: authored::card_18172::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18172::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Scrounged Scythe", oracle_id: None, mana_cost: "", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18173::RULES.keywords, deck_limit: authored::card_18173::RULES.deck_limit }, effect: authored::card_18173::RULES.checked_effect(), triggers: authored::card_18173::RULES.triggers, activated: authored::card_18173::RULES.activated, enters: authored::card_18173::RULES.enters, entry: authored::card_18173::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18173::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Murderer's Axe", oracle_id: Some("f0ea953a-10c3-4ec7-8f03-f7aed75dbb94"), mana_cost: "{4}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18174::RULES.keywords, deck_limit: authored::card_18174::RULES.deck_limit }, effect: authored::card_18174::RULES.checked_effect(), triggers: authored::card_18174::RULES.triggers, activated: authored::card_18174::RULES.activated, enters: authored::card_18174::RULES.enters, entry: authored::card_18174::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_18174::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Neglected Heirloom", oracle_id: Some("1374498c-58fd-40b9-b63b-f87fedc42e58"), mana_cost: "{1}", type_line: "Artifact — Equipment", oracle_keywords: &["Transform", "Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18175::RULES.keywords, deck_limit: authored::card_18175::RULES.deck_limit }, effect: authored::card_18175::RULES.checked_effect(), triggers: authored::card_18175::RULES.triggers, activated: authored::card_18175::RULES.activated, enters: authored::card_18175::RULES.enters, entry: authored::card_18175::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18175::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ashmouth Blade", oracle_id: None, mana_cost: "", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18176::RULES.keywords, deck_limit: authored::card_18176::RULES.deck_limit }, effect: authored::card_18176::RULES.checked_effect(), triggers: authored::card_18176::RULES.triggers, activated: authored::card_18176::RULES.activated, enters: authored::card_18176::RULES.enters, entry: authored::card_18176::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18176::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Port Town", oracle_id: Some("458d2b12-f578-4392-98d3-c3bc83f316c4"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18177::RULES.keywords, deck_limit: authored::card_18177::RULES.deck_limit }, effect: authored::card_18177::RULES.checked_effect(), triggers: authored::card_18177::RULES.triggers, activated: authored::card_18177::RULES.activated, enters: authored::card_18177::RULES.enters, entry: authored::card_18177::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18177::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Runaway Carriage", oracle_id: Some("67c16435-54ef-4786-85cd-cacca4f06670"), mana_cost: "{4}", type_line: "Artifact Creature — Construct", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18178::RULES.keywords, deck_limit: authored::card_18178::RULES.deck_limit }, effect: authored::card_18178::RULES.checked_effect(), triggers: authored::card_18178::RULES.triggers, activated: authored::card_18178::RULES.activated, enters: authored::card_18178::RULES.enters, entry: authored::card_18178::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_18178::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Skeleton Key", oracle_id: Some("328834f6-1f49-417a-a2d6-d430b8dca177"), mana_cost: "{1}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18179::RULES.keywords, deck_limit: authored::card_18179::RULES.deck_limit }, effect: authored::card_18179::RULES.checked_effect(), triggers: authored::card_18179::RULES.triggers, activated: authored::card_18179::RULES.activated, enters: authored::card_18179::RULES.enters, entry: authored::card_18179::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18179::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Slayer's Plate", oracle_id: Some("05004b4a-2e2c-4a88-a994-8576684fb64a"), mana_cost: "{3}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18180::RULES.keywords, deck_limit: authored::card_18180::RULES.deck_limit }, effect: authored::card_18180::RULES.checked_effect(), triggers: authored::card_18180::RULES.triggers, activated: authored::card_18180::RULES.activated, enters: authored::card_18180::RULES.enters, entry: authored::card_18180::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18180::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tamiyo's Journal", oracle_id: Some("20591a83-7138-4876-b088-035bd3788be3"), mana_cost: "{5}", type_line: "Legendary Artifact — Book", oracle_keywords: &["Investigate"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18181::RULES.keywords, deck_limit: authored::card_18181::RULES.deck_limit }, effect: authored::card_18181::RULES.checked_effect(), triggers: authored::card_18181::RULES.triggers, activated: authored::card_18181::RULES.activated, enters: authored::card_18181::RULES.enters, entry: authored::card_18181::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_18181::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thraben Gargoyle", oracle_id: Some("9b5cf592-8385-4115-b27a-98f42bdf6329"), mana_cost: "{1}", type_line: "Artifact Creature — Gargoyle", oracle_keywords: &["Transform", "Defender"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18182::RULES.keywords, deck_limit: authored::card_18182::RULES.deck_limit }, effect: authored::card_18182::RULES.checked_effect(), triggers: authored::card_18182::RULES.triggers, activated: authored::card_18182::RULES.activated, enters: authored::card_18182::RULES.enters, entry: authored::card_18182::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18182::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stonewing Antagonizer", oracle_id: None, mana_cost: "", type_line: "Artifact Creature — Gargoyle Horror", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18183::RULES.keywords, deck_limit: authored::card_18183::RULES.deck_limit }, effect: authored::card_18183::RULES.checked_effect(), triggers: authored::card_18183::RULES.triggers, activated: authored::card_18183::RULES.activated, enters: authored::card_18183::RULES.enters, entry: authored::card_18183::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18183::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Westvale Abbey", oracle_id: Some("04eeb9ad-5c59-411b-8809-db8349838588"), mana_cost: "", type_line: "Land", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18184::RULES.keywords, deck_limit: authored::card_18184::RULES.deck_limit }, effect: authored::card_18184::RULES.checked_effect(), triggers: authored::card_18184::RULES.triggers, activated: authored::card_18184::RULES.activated, enters: authored::card_18184::RULES.enters, entry: authored::card_18184::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18184::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ormendahl, Profane Prince", oracle_id: None, mana_cost: "", type_line: "Legendary Creature — Demon", oracle_keywords: &["Flying", "Lifelink", "Indestructible", "Haste"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18185::RULES.keywords, deck_limit: authored::card_18185::RULES.deck_limit }, effect: authored::card_18185::RULES.checked_effect(), triggers: authored::card_18185::RULES.triggers, activated: authored::card_18185::RULES.activated, enters: authored::card_18185::RULES.enters, entry: authored::card_18185::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18185::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@emblem/soi-jace-unraveler-of-secrets", oracle_id: None, mana_cost: "", type_line: "Emblem — Jace", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18186::RULES.keywords, deck_limit: authored::card_18186::RULES.deck_limit }, effect: authored::card_18186::RULES.checked_effect(), triggers: authored::card_18186::RULES.triggers, activated: authored::card_18186::RULES.activated, enters: authored::card_18186::RULES.enters, entry: authored::card_18186::RULES.entry, kind: 0, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18186::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aberrant Researcher", oracle_id: Some("722ee05f-6815-41b7-9813-5ec3902c1e9f"), mana_cost: "{3}{U}", type_line: "Creature — Human Insect", oracle_keywords: &["Flying", "Transform", "Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18187::RULES.keywords, deck_limit: authored::card_18187::RULES.deck_limit }, effect: authored::card_18187::RULES.checked_effect(), triggers: authored::card_18187::RULES.triggers, activated: authored::card_18187::RULES.activated, enters: authored::card_18187::RULES.enters, entry: authored::card_18187::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18187::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Perfected Form", oracle_id: None, mana_cost: "", type_line: "Creature — Insect Horror", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18188::RULES.keywords, deck_limit: authored::card_18188::RULES.deck_limit }, effect: authored::card_18188::RULES.checked_effect(), triggers: authored::card_18188::RULES.triggers, activated: authored::card_18188::RULES.activated, enters: authored::card_18188::RULES.enters, entry: authored::card_18188::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18188::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Always Watching", oracle_id: Some("c2153115-bc12-458d-baeb-538ec61e1242"), mana_cost: "{1}{W}{W}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18189::RULES.keywords, deck_limit: authored::card_18189::RULES.deck_limit }, effect: authored::card_18189::RULES.checked_effect(), triggers: authored::card_18189::RULES.triggers, activated: authored::card_18189::RULES.activated, enters: authored::card_18189::RULES.enters, entry: authored::card_18189::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18189::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Angel of Deliverance", oracle_id: Some("f888f3ba-8316-4c10-bf97-873731f7d364"), mana_cost: "{6}{W}{W}", type_line: "Creature — Angel", oracle_keywords: &["Flying", "Delirium"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18190::RULES.keywords, deck_limit: authored::card_18190::RULES.deck_limit }, effect: authored::card_18190::RULES.checked_effect(), triggers: authored::card_18190::RULES.triggers, activated: authored::card_18190::RULES.activated, enters: authored::card_18190::RULES.enters, entry: authored::card_18190::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 6 }, rules: &authored::card_18190::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Archangel Avacyn", oracle_id: Some("432b37a5-d32a-4b78-91ab-860aa026b7cc"), mana_cost: "{3}{W}{W}", type_line: "Legendary Creature — Angel", oracle_keywords: &["Flying", "Vigilance", "Transform", "Flash"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18191::RULES.keywords, deck_limit: authored::card_18191::RULES.deck_limit }, effect: authored::card_18191::RULES.checked_effect(), triggers: authored::card_18191::RULES.triggers, activated: authored::card_18191::RULES.activated, enters: authored::card_18191::RULES.enters, entry: authored::card_18191::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18191::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Avacyn, the Purifier", oracle_id: None, mana_cost: "", type_line: "Legendary Creature — Angel", oracle_keywords: &["Flying"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18192::RULES.keywords, deck_limit: authored::card_18192::RULES.deck_limit }, effect: authored::card_18192::RULES.checked_effect(), triggers: authored::card_18192::RULES.triggers, activated: authored::card_18192::RULES.activated, enters: authored::card_18192::RULES.enters, entry: authored::card_18192::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18192::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Avacynian Missionaries", oracle_id: Some("5b356a01-900c-4fe5-93bd-45629528c484"), mana_cost: "{3}{W}", type_line: "Creature — Human Cleric", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18193::RULES.keywords, deck_limit: authored::card_18193::RULES.deck_limit }, effect: authored::card_18193::RULES.checked_effect(), triggers: authored::card_18193::RULES.triggers, activated: authored::card_18193::RULES.activated, enters: authored::card_18193::RULES.enters, entry: authored::card_18193::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18193::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lunarch Inquisitors", oracle_id: None, mana_cost: "", type_line: "Creature — Human Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18194::RULES.keywords, deck_limit: authored::card_18194::RULES.deck_limit }, effect: authored::card_18194::RULES.checked_effect(), triggers: authored::card_18194::RULES.triggers, activated: authored::card_18194::RULES.activated, enters: authored::card_18194::RULES.enters, entry: authored::card_18194::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18194::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bound by Moonsilver", oracle_id: Some("7a98a1d1-7366-4b38-9047-48269790d328"), mana_cost: "{2}{W}", type_line: "Enchantment — Aura", oracle_keywords: &["Transform", "Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18195::RULES.keywords, deck_limit: authored::card_18195::RULES.deck_limit }, effect: authored::card_18195::RULES.checked_effect(), triggers: authored::card_18195::RULES.triggers, activated: authored::card_18195::RULES.activated, enters: authored::card_18195::RULES.enters, entry: authored::card_18195::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18195::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Broken Concentration", oracle_id: Some("7b0fa80e-6b16-4a4a-9776-6a91f145fc63"), mana_cost: "{1}{U}{U}", type_line: "Instant", oracle_keywords: &["Madness"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18196::RULES.keywords, deck_limit: authored::card_18196::RULES.deck_limit }, effect: authored::card_18196::RULES.checked_effect(), triggers: authored::card_18196::RULES.triggers, activated: authored::card_18196::RULES.activated, enters: authored::card_18196::RULES.enters, entry: authored::card_18196::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18196::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bygone Bishop", oracle_id: Some("a47d9ea3-95fe-4774-8e72-30e7f56756f4"), mana_cost: "{2}{W}", type_line: "Creature — Spirit Cleric", oracle_keywords: &["Flying", "Investigate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18197::RULES.keywords, deck_limit: authored::card_18197::RULES.deck_limit }, effect: authored::card_18197::RULES.checked_effect(), triggers: authored::card_18197::RULES.triggers, activated: authored::card_18197::RULES.activated, enters: authored::card_18197::RULES.enters, entry: authored::card_18197::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18197::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Compelling Deterrence", oracle_id: Some("fb0c9048-73ee-434b-a018-dbfbe32e56f5"), mana_cost: "{1}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18198::RULES.keywords, deck_limit: authored::card_18198::RULES.deck_limit }, effect: authored::card_18198::RULES.checked_effect(), triggers: authored::card_18198::RULES.triggers, activated: authored::card_18198::RULES.activated, enters: authored::card_18198::RULES.enters, entry: authored::card_18198::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18198::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Confirm Suspicions", oracle_id: Some("a30d076b-c942-45e4-b943-3749ce955291"), mana_cost: "{3}{U}{U}", type_line: "Instant", oracle_keywords: &["Investigate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18199::RULES.keywords, deck_limit: authored::card_18199::RULES.deck_limit }, effect: authored::card_18199::RULES.checked_effect(), triggers: authored::card_18199::RULES.triggers, activated: authored::card_18199::RULES.activated, enters: authored::card_18199::RULES.enters, entry: authored::card_18199::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18199::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Daring Sleuth", oracle_id: Some("69ca69c7-403b-4b5d-be08-d9dce8ce410e"), mana_cost: "{1}{U}", type_line: "Creature — Human Rogue", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18200::RULES.keywords, deck_limit: authored::card_18200::RULES.deck_limit }, effect: authored::card_18200::RULES.checked_effect(), triggers: authored::card_18200::RULES.triggers, activated: authored::card_18200::RULES.activated, enters: authored::card_18200::RULES.enters, entry: authored::card_18200::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18200::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bearer of Overwhelming Truths", oracle_id: None, mana_cost: "", type_line: "Creature — Human Wizard", oracle_keywords: &["Prowess", "Investigate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18201::RULES.keywords, deck_limit: authored::card_18201::RULES.deck_limit }, effect: authored::card_18201::RULES.checked_effect(), triggers: authored::card_18201::RULES.triggers, activated: authored::card_18201::RULES.activated, enters: authored::card_18201::RULES.enters, entry: authored::card_18201::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18201::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Declaration in Stone", oracle_id: Some("49554441-bb48-4829-b8d6-55e687a6c2e2"), mana_cost: "{1}{W}", type_line: "Sorcery", oracle_keywords: &["Investigate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18202::RULES.keywords, deck_limit: authored::card_18202::RULES.deck_limit }, effect: authored::card_18202::RULES.checked_effect(), triggers: authored::card_18202::RULES.triggers, activated: authored::card_18202::RULES.activated, enters: authored::card_18202::RULES.enters, entry: authored::card_18202::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18202::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Descend upon the Sinful", oracle_id: Some("9cbf95f4-3510-420b-9355-645450f4493d"), mana_cost: "{4}{W}{W}", type_line: "Sorcery", oracle_keywords: &["Delirium"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18203::RULES.keywords, deck_limit: authored::card_18203::RULES.deck_limit }, effect: authored::card_18203::RULES.checked_effect(), triggers: authored::card_18203::RULES.triggers, activated: authored::card_18203::RULES.activated, enters: authored::card_18203::RULES.enters, entry: authored::card_18203::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_18203::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Drogskol Cavalry", oracle_id: Some("a8bac5a8-5a60-4f7a-a4d6-cb922da92472"), mana_cost: "{5}{W}{W}", type_line: "Creature — Spirit Knight", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18204::RULES.keywords, deck_limit: authored::card_18204::RULES.deck_limit }, effect: authored::card_18204::RULES.checked_effect(), triggers: authored::card_18204::RULES.triggers, activated: authored::card_18204::RULES.activated, enters: authored::card_18204::RULES.enters, entry: authored::card_18204::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_18204::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Drunau Corpse Trawler", oracle_id: Some("870ca989-0e72-4e74-9570-57e129298f2e"), mana_cost: "{3}{U}", type_line: "Creature — Zombie", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18205::RULES.keywords, deck_limit: authored::card_18205::RULES.deck_limit }, effect: authored::card_18205::RULES.checked_effect(), triggers: authored::card_18205::RULES.triggers, activated: authored::card_18205::RULES.activated, enters: authored::card_18205::RULES.enters, entry: authored::card_18205::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18205::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Eerie Interlude", oracle_id: Some("0634091a-a74c-4cea-b6d1-7324a725554a"), mana_cost: "{2}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18206::RULES.keywords, deck_limit: authored::card_18206::RULES.deck_limit }, effect: authored::card_18206::RULES.checked_effect(), triggers: authored::card_18206::RULES.triggers, activated: authored::card_18206::RULES.activated, enters: authored::card_18206::RULES.enters, entry: authored::card_18206::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18206::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Engulf the Shore", oracle_id: Some("a3d4ed7c-c586-4581-96dc-977636d27583"), mana_cost: "{3}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18207::RULES.keywords, deck_limit: authored::card_18207::RULES.deck_limit }, effect: authored::card_18207::RULES.checked_effect(), triggers: authored::card_18207::RULES.triggers, activated: authored::card_18207::RULES.activated, enters: authored::card_18207::RULES.enters, entry: authored::card_18207::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18207::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Epiphany at the Drownyard", oracle_id: Some("33befbd6-56ac-45a7-a4d0-448167162707"), mana_cost: "{X}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18208::RULES.keywords, deck_limit: authored::card_18208::RULES.deck_limit }, effect: authored::card_18208::RULES.checked_effect(), triggers: authored::card_18208::RULES.triggers, activated: authored::card_18208::RULES.activated, enters: authored::card_18208::RULES.enters, entry: authored::card_18208::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18208::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Erdwal Illuminator", oracle_id: Some("5ff4ef34-acb9-46c3-8530-f4b093807066"), mana_cost: "{1}{U}", type_line: "Creature — Spirit", oracle_keywords: &["Flying", "Investigate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18209::RULES.keywords, deck_limit: authored::card_18209::RULES.deck_limit }, effect: authored::card_18209::RULES.checked_effect(), triggers: authored::card_18209::RULES.triggers, activated: authored::card_18209::RULES.activated, enters: authored::card_18209::RULES.enters, entry: authored::card_18209::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18209::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fleeting Memories", oracle_id: Some("fbb0173d-7ec9-4f43-b457-f8de6703497e"), mana_cost: "{2}{U}", type_line: "Enchantment", oracle_keywords: &["Investigate", "Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18210::RULES.keywords, deck_limit: authored::card_18210::RULES.deck_limit }, effect: authored::card_18210::RULES.checked_effect(), triggers: authored::card_18210::RULES.triggers, activated: authored::card_18210::RULES.activated, enters: authored::card_18210::RULES.enters, entry: authored::card_18210::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18210::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Forgotten Creation", oracle_id: Some("c26964c7-4259-4281-b450-f0c2ed34b37c"), mana_cost: "{3}{U}", type_line: "Creature — Zombie Horror", oracle_keywords: &["Skulk"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18211::RULES.keywords, deck_limit: authored::card_18211::RULES.deck_limit }, effect: authored::card_18211::RULES.checked_effect(), triggers: authored::card_18211::RULES.triggers, activated: authored::card_18211::RULES.activated, enters: authored::card_18211::RULES.enters, entry: authored::card_18211::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18211::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Geralf's Masterpiece", oracle_id: Some("dacab848-89ca-46cc-b796-21fc2c218e78"), mana_cost: "{3}{U}{U}", type_line: "Creature — Zombie Horror", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18212::RULES.keywords, deck_limit: authored::card_18212::RULES.deck_limit }, effect: authored::card_18212::RULES.checked_effect(), triggers: authored::card_18212::RULES.triggers, activated: authored::card_18212::RULES.activated, enters: authored::card_18212::RULES.enters, entry: authored::card_18212::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18212::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ghostly Wings", oracle_id: Some("b07d8095-c5e2-4bf8-b055-af97ce5df4a4"), mana_cost: "{1}{U}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18213::RULES.keywords, deck_limit: authored::card_18213::RULES.deck_limit }, effect: authored::card_18213::RULES.checked_effect(), triggers: authored::card_18213::RULES.triggers, activated: authored::card_18213::RULES.activated, enters: authored::card_18213::RULES.enters, entry: authored::card_18213::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18213::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gryff's Boon", oracle_id: Some("f62f3f4e-d506-43a9-91d8-bbc86e0a9167"), mana_cost: "{W}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18214::RULES.keywords, deck_limit: authored::card_18214::RULES.deck_limit }, effect: authored::card_18214::RULES.checked_effect(), triggers: authored::card_18214::RULES.triggers, activated: authored::card_18214::RULES.activated, enters: authored::card_18214::RULES.enters, entry: authored::card_18214::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18214::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hanweir Militia Captain", oracle_id: Some("2d8eba16-cfca-4a38-bde0-6ee36c67231a"), mana_cost: "{1}{W}", type_line: "Creature — Human Soldier", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18215::RULES.keywords, deck_limit: authored::card_18215::RULES.deck_limit }, effect: authored::card_18215::RULES.checked_effect(), triggers: authored::card_18215::RULES.triggers, activated: authored::card_18215::RULES.activated, enters: authored::card_18215::RULES.enters, entry: authored::card_18215::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18215::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Westvale Cult Leader", oracle_id: None, mana_cost: "", type_line: "Creature — Human Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18216::RULES.keywords, deck_limit: authored::card_18216::RULES.deck_limit }, effect: authored::card_18216::RULES.checked_effect(), triggers: authored::card_18216::RULES.triggers, activated: authored::card_18216::RULES.activated, enters: authored::card_18216::RULES.enters, entry: authored::card_18216::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18216::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hope Against Hope", oracle_id: Some("553b9606-0519-4b85-b6ae-acc126e537e1"), mana_cost: "{2}{W}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18217::RULES.keywords, deck_limit: authored::card_18217::RULES.deck_limit }, effect: authored::card_18217::RULES.checked_effect(), triggers: authored::card_18217::RULES.triggers, activated: authored::card_18217::RULES.activated, enters: authored::card_18217::RULES.enters, entry: authored::card_18217::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18217::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Humble the Brute", oracle_id: Some("bea6606c-ea9a-4199-a8cd-b35d7c47fd7b"), mana_cost: "{4}{W}", type_line: "Instant", oracle_keywords: &["Investigate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18218::RULES.keywords, deck_limit: authored::card_18218::RULES.deck_limit }, effect: authored::card_18218::RULES.checked_effect(), triggers: authored::card_18218::RULES.triggers, activated: authored::card_18218::RULES.activated, enters: authored::card_18218::RULES.enters, entry: authored::card_18218::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_18218::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invasive Surgery", oracle_id: Some("545f56c6-b10f-4868-8aa8-ea3154980854"), mana_cost: "{U}", type_line: "Instant", oracle_keywords: &["Delirium"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18219::RULES.keywords, deck_limit: authored::card_18219::RULES.deck_limit }, effect: authored::card_18219::RULES.checked_effect(), triggers: authored::card_18219::RULES.triggers, activated: authored::card_18219::RULES.activated, enters: authored::card_18219::RULES.enters, entry: authored::card_18219::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18219::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Invocation of Saint Traft", oracle_id: Some("cd6e9465-f4eb-482d-9c49-3a16b52c997c"), mana_cost: "{1}{W}{U}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18220::RULES.keywords, deck_limit: authored::card_18220::RULES.deck_limit }, effect: authored::card_18220::RULES.checked_effect(), triggers: authored::card_18220::RULES.triggers, activated: authored::card_18220::RULES.activated, enters: authored::card_18220::RULES.enters, entry: authored::card_18220::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18220::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Jace, Unraveler of Secrets", oracle_id: Some("ac29873e-28c3-4933-b427-61d34ff0afcd"), mana_cost: "{3}{U}{U}", type_line: "Legendary Planeswalker — Jace", oracle_keywords: &["Scry"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18221::RULES.keywords, deck_limit: authored::card_18221::RULES.deck_limit }, effect: authored::card_18221::RULES.checked_effect(), triggers: authored::card_18221::RULES.triggers, activated: authored::card_18221::RULES.activated, enters: authored::card_18221::RULES.enters, entry: authored::card_18221::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18221::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Manic Scribe", oracle_id: Some("d2ef475d-6043-4da8-83f0-dffa76052707"), mana_cost: "{1}{U}", type_line: "Creature — Human Wizard", oracle_keywords: &["Delirium", "Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18222::RULES.keywords, deck_limit: authored::card_18222::RULES.deck_limit }, effect: authored::card_18222::RULES.checked_effect(), triggers: authored::card_18222::RULES.triggers, activated: authored::card_18222::RULES.activated, enters: authored::card_18222::RULES.enters, entry: authored::card_18222::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18222::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nahiri's Machinations", oracle_id: Some("b119e0de-6af4-4b5b-9920-187f0a414231"), mana_cost: "{1}{W}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18223::RULES.keywords, deck_limit: authored::card_18223::RULES.deck_limit }, effect: authored::card_18223::RULES.checked_effect(), triggers: authored::card_18223::RULES.triggers, activated: authored::card_18223::RULES.activated, enters: authored::card_18223::RULES.enters, entry: authored::card_18223::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18223::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nearheath Chaplain", oracle_id: Some("16c587db-d07b-47ab-8b03-c3b2cc7144f5"), mana_cost: "{3}{W}", type_line: "Creature — Human Cleric", oracle_keywords: &["Lifelink"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18224::RULES.keywords, deck_limit: authored::card_18224::RULES.deck_limit }, effect: authored::card_18224::RULES.checked_effect(), triggers: authored::card_18224::RULES.triggers, activated: authored::card_18224::RULES.activated, enters: authored::card_18224::RULES.enters, entry: authored::card_18224::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18224::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nephalia Moondrakes", oracle_id: Some("95649140-7978-4684-a1f1-af771e1d345a"), mana_cost: "{5}{U}{U}", type_line: "Creature — Drake", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18225::RULES.keywords, deck_limit: authored::card_18225::RULES.deck_limit }, effect: authored::card_18225::RULES.checked_effect(), triggers: authored::card_18225::RULES.triggers, activated: authored::card_18225::RULES.activated, enters: authored::card_18225::RULES.enters, entry: authored::card_18225::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_18225::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Not Forgotten", oracle_id: Some("e0fa6d08-1808-4a29-b1e4-5cec9d31d798"), mana_cost: "{1}{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18226::RULES.keywords, deck_limit: authored::card_18226::RULES.deck_limit }, effect: authored::card_18226::RULES.checked_effect(), triggers: authored::card_18226::RULES.triggers, activated: authored::card_18226::RULES.activated, enters: authored::card_18226::RULES.enters, entry: authored::card_18226::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18226::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Odric, Lunarch Marshal", oracle_id: Some("bad76170-c773-4be5-9457-20dc9f745cb4"), mana_cost: "{3}{W}", type_line: "Legendary Creature — Human Soldier", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18227::RULES.keywords, deck_limit: authored::card_18227::RULES.deck_limit }, effect: authored::card_18227::RULES.checked_effect(), triggers: authored::card_18227::RULES.triggers, activated: authored::card_18227::RULES.activated, enters: authored::card_18227::RULES.enters, entry: authored::card_18227::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18227::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ongoing Investigation", oracle_id: Some("68227832-2916-49b9-92bb-c09b8a0c13f5"), mana_cost: "{1}{U}", type_line: "Enchantment", oracle_keywords: &["Investigate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18228::RULES.keywords, deck_limit: authored::card_18228::RULES.deck_limit }, effect: authored::card_18228::RULES.checked_effect(), triggers: authored::card_18228::RULES.triggers, activated: authored::card_18228::RULES.activated, enters: authored::card_18228::RULES.enters, entry: authored::card_18228::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18228::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Open the Armory", oracle_id: Some("2ecf7771-8061-4710-ad2e-80b092ae0b4b"), mana_cost: "{1}{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18229::RULES.keywords, deck_limit: authored::card_18229::RULES.deck_limit }, effect: authored::card_18229::RULES.checked_effect(), triggers: authored::card_18229::RULES.triggers, activated: authored::card_18229::RULES.activated, enters: authored::card_18229::RULES.enters, entry: authored::card_18229::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18229::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Paranoid Parish-Blade", oracle_id: Some("d1c2b124-5290-4e66-9f6b-4db4d662a74c"), mana_cost: "{2}{W}", type_line: "Creature — Human Soldier", oracle_keywords: &["Delirium"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18230::RULES.keywords, deck_limit: authored::card_18230::RULES.deck_limit }, effect: authored::card_18230::RULES.checked_effect(), triggers: authored::card_18230::RULES.triggers, activated: authored::card_18230::RULES.activated, enters: authored::card_18230::RULES.enters, entry: authored::card_18230::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18230::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pious Evangel", oracle_id: Some("e2fc5069-374b-4feb-acd9-976ddf90e504"), mana_cost: "{2}{W}", type_line: "Creature — Human Cleric", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18231::RULES.keywords, deck_limit: authored::card_18231::RULES.deck_limit }, effect: authored::card_18231::RULES.checked_effect(), triggers: authored::card_18231::RULES.triggers, activated: authored::card_18231::RULES.activated, enters: authored::card_18231::RULES.enters, entry: authored::card_18231::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18231::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wayward Disciple", oracle_id: None, mana_cost: "", type_line: "Creature — Human Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18232::RULES.keywords, deck_limit: authored::card_18232::RULES.deck_limit }, effect: authored::card_18232::RULES.checked_effect(), triggers: authored::card_18232::RULES.triggers, activated: authored::card_18232::RULES.activated, enters: authored::card_18232::RULES.enters, entry: authored::card_18232::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18232::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pore Over the Pages", oracle_id: Some("55fe5ec3-1c81-4e9d-9e4c-f68ce6d7c2de"), mana_cost: "{3}{U}{U}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18233::RULES.keywords, deck_limit: authored::card_18233::RULES.deck_limit }, effect: authored::card_18233::RULES.checked_effect(), triggers: authored::card_18233::RULES.triggers, activated: authored::card_18233::RULES.activated, enters: authored::card_18233::RULES.enters, entry: authored::card_18233::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18233::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rattlechains", oracle_id: Some("ee2ca311-7639-436d-8ecb-d2aad075f25f"), mana_cost: "{1}{U}", type_line: "Creature — Spirit", oracle_keywords: &["Flying", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18234::RULES.keywords, deck_limit: authored::card_18234::RULES.deck_limit }, effect: authored::card_18234::RULES.checked_effect(), triggers: authored::card_18234::RULES.triggers, activated: authored::card_18234::RULES.activated, enters: authored::card_18234::RULES.enters, entry: authored::card_18234::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18234::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Reaper of Flight Moonsilver", oracle_id: Some("94cce37a-a752-4cde-a5b5-e8a15f8af52c"), mana_cost: "{3}{W}{W}", type_line: "Creature — Angel", oracle_keywords: &["Flying", "Delirium"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18235::RULES.keywords, deck_limit: authored::card_18235::RULES.deck_limit }, effect: authored::card_18235::RULES.checked_effect(), triggers: authored::card_18235::RULES.triggers, activated: authored::card_18235::RULES.activated, enters: authored::card_18235::RULES.enters, entry: authored::card_18235::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18235::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rise from the Tides", oracle_id: Some("390b862a-2a85-44bd-832c-f5bbd3eb4ea0"), mana_cost: "{5}{U}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18236::RULES.keywords, deck_limit: authored::card_18236::RULES.deck_limit }, effect: authored::card_18236::RULES.checked_effect(), triggers: authored::card_18236::RULES.triggers, activated: authored::card_18236::RULES.activated, enters: authored::card_18236::RULES.enters, entry: authored::card_18236::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_18236::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Silburlind Snapper", oracle_id: Some("eb2fe2f7-60f7-44d3-8d4a-4e102012435d"), mana_cost: "{5}{U}", type_line: "Creature — Turtle", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18237::RULES.keywords, deck_limit: authored::card_18237::RULES.deck_limit }, effect: authored::card_18237::RULES.checked_effect(), triggers: authored::card_18237::RULES.triggers, activated: authored::card_18237::RULES.activated, enters: authored::card_18237::RULES.enters, entry: authored::card_18237::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_18237::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Silverstrike", oracle_id: Some("8652fa06-33dc-4fe5-90cb-83cbfe5c681b"), mana_cost: "{3}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18238::RULES.keywords, deck_limit: authored::card_18238::RULES.deck_limit }, effect: authored::card_18238::RULES.checked_effect(), triggers: authored::card_18238::RULES.triggers, activated: authored::card_18238::RULES.activated, enters: authored::card_18238::RULES.enters, entry: authored::card_18238::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18238::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spectral Shepherd", oracle_id: Some("d28b7c07-ef65-4187-a15e-2180bdc593d1"), mana_cost: "{2}{W}", type_line: "Creature — Spirit", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18239::RULES.keywords, deck_limit: authored::card_18239::RULES.deck_limit }, effect: authored::card_18239::RULES.checked_effect(), triggers: authored::card_18239::RULES.triggers, activated: authored::card_18239::RULES.activated, enters: authored::card_18239::RULES.enters, entry: authored::card_18239::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18239::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Startled Awake", oracle_id: Some("99d42ae8-8cee-449b-812b-98a81a593077"), mana_cost: "{2}{U}{U}", type_line: "Sorcery", oracle_keywords: &["Transform", "Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18240::RULES.keywords, deck_limit: authored::card_18240::RULES.deck_limit }, effect: authored::card_18240::RULES.checked_effect(), triggers: authored::card_18240::RULES.triggers, activated: authored::card_18240::RULES.activated, enters: authored::card_18240::RULES.enters, entry: authored::card_18240::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18240::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Persistent Nightmare", oracle_id: None, mana_cost: "", type_line: "Creature — Nightmare", oracle_keywords: &["Skulk"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18241::RULES.keywords, deck_limit: authored::card_18241::RULES.deck_limit }, effect: authored::card_18241::RULES.checked_effect(), triggers: authored::card_18241::RULES.triggers, activated: authored::card_18241::RULES.activated, enters: authored::card_18241::RULES.enters, entry: authored::card_18241::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18241::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stitchwing Skaab", oracle_id: Some("0b40e537-d385-450d-93a9-b60a25bfe508"), mana_cost: "{3}{U}", type_line: "Creature — Zombie Horror", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18242::RULES.keywords, deck_limit: authored::card_18242::RULES.deck_limit }, effect: authored::card_18242::RULES.checked_effect(), triggers: authored::card_18242::RULES.triggers, activated: authored::card_18242::RULES.activated, enters: authored::card_18242::RULES.enters, entry: authored::card_18242::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18242::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tenacity", oracle_id: Some("7dfe701f-6572-4733-9da5-09397600bba7"), mana_cost: "{3}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18243::RULES.keywords, deck_limit: authored::card_18243::RULES.deck_limit }, effect: authored::card_18243::RULES.checked_effect(), triggers: authored::card_18243::RULES.triggers, activated: authored::card_18243::RULES.activated, enters: authored::card_18243::RULES.enters, entry: authored::card_18243::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_18243::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thalia's Lieutenant", oracle_id: Some("91508175-fa1d-4c51-99d4-036a2de6abb0"), mana_cost: "{1}{W}", type_line: "Creature — Human Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18244::RULES.keywords, deck_limit: authored::card_18244::RULES.deck_limit }, effect: authored::card_18244::RULES.checked_effect(), triggers: authored::card_18244::RULES.triggers, activated: authored::card_18244::RULES.activated, enters: authored::card_18244::RULES.enters, entry: authored::card_18244::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18244::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thing in the Ice", oracle_id: Some("f2c10591-4c0c-4286-af91-e8d8d10a4c9d"), mana_cost: "{1}{U}", type_line: "Creature — Horror", oracle_keywords: &["Transform", "Defender"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18245::RULES.keywords, deck_limit: authored::card_18245::RULES.deck_limit }, effect: authored::card_18245::RULES.checked_effect(), triggers: authored::card_18245::RULES.triggers, activated: authored::card_18245::RULES.activated, enters: authored::card_18245::RULES.enters, entry: authored::card_18245::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_18245::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Awoken Horror", oracle_id: None, mana_cost: "", type_line: "Creature — Kraken Horror", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18246::RULES.keywords, deck_limit: authored::card_18246::RULES.deck_limit }, effect: authored::card_18246::RULES.checked_effect(), triggers: authored::card_18246::RULES.triggers, activated: authored::card_18246::RULES.activated, enters: authored::card_18246::RULES.enters, entry: authored::card_18246::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18246::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Topplegeist", oracle_id: Some("4a71f404-e48d-4c86-882e-4e21c8210dea"), mana_cost: "{W}", type_line: "Creature — Spirit", oracle_keywords: &["Flying", "Delirium"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18247::RULES.keywords, deck_limit: authored::card_18247::RULES.deck_limit }, effect: authored::card_18247::RULES.checked_effect(), triggers: authored::card_18247::RULES.triggers, activated: authored::card_18247::RULES.activated, enters: authored::card_18247::RULES.enters, entry: authored::card_18247::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18247::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Town Gossipmonger", oracle_id: Some("8a8e225b-14e4-464f-bebe-89b4c9be7fe1"), mana_cost: "{W}", type_line: "Creature — Human", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18248::RULES.keywords, deck_limit: authored::card_18248::RULES.deck_limit }, effect: authored::card_18248::RULES.checked_effect(), triggers: authored::card_18248::RULES.triggers, activated: authored::card_18248::RULES.activated, enters: authored::card_18248::RULES.enters, entry: authored::card_18248::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18248::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Incited Rabble", oracle_id: None, mana_cost: "", type_line: "Creature — Human", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18249::RULES.keywords, deck_limit: authored::card_18249::RULES.deck_limit }, effect: authored::card_18249::RULES.checked_effect(), triggers: authored::card_18249::RULES.triggers, activated: authored::card_18249::RULES.activated, enters: authored::card_18249::RULES.enters, entry: authored::card_18249::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18249::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Trail of Evidence", oracle_id: Some("e10065ba-fe24-4974-a500-d4151397a4d9"), mana_cost: "{2}{U}", type_line: "Enchantment", oracle_keywords: &["Investigate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18250::RULES.keywords, deck_limit: authored::card_18250::RULES.deck_limit }, effect: authored::card_18250::RULES.checked_effect(), triggers: authored::card_18250::RULES.triggers, activated: authored::card_18250::RULES.activated, enters: authored::card_18250::RULES.enters, entry: authored::card_18250::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18250::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Uninvited Geist", oracle_id: Some("5c975dbb-aabb-43fe-877c-c3950019a584"), mana_cost: "{2}{U}", type_line: "Creature — Spirit", oracle_keywords: &["Skulk", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18251::RULES.keywords, deck_limit: authored::card_18251::RULES.deck_limit }, effect: authored::card_18251::RULES.checked_effect(), triggers: authored::card_18251::RULES.triggers, activated: authored::card_18251::RULES.activated, enters: authored::card_18251::RULES.enters, entry: authored::card_18251::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18251::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Unimpeded Trespasser", oracle_id: None, mana_cost: "", type_line: "Creature — Spirit", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18252::RULES.keywords, deck_limit: authored::card_18252::RULES.deck_limit }, effect: authored::card_18252::RULES.checked_effect(), triggers: authored::card_18252::RULES.triggers, activated: authored::card_18252::RULES.activated, enters: authored::card_18252::RULES.enters, entry: authored::card_18252::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18252::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Welcome to the Fold", oracle_id: Some("b8647f54-f50b-4bc6-bd44-fda25ef189fa"), mana_cost: "{2}{U}{U}", type_line: "Sorcery", oracle_keywords: &["Madness"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18253::RULES.keywords, deck_limit: authored::card_18253::RULES.deck_limit }, effect: authored::card_18253::RULES.checked_effect(), triggers: authored::card_18253::RULES.triggers, activated: authored::card_18253::RULES.activated, enters: authored::card_18253::RULES.enters, entry: authored::card_18253::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_18253::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/soi-vampire-knight", oracle_id: None, mana_cost: "", type_line: "Creature — Vampire Knight", oracle_keywords: &["Lifelink"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18254::RULES.keywords, deck_limit: authored::card_18254::RULES.deck_limit }, effect: authored::card_18254::RULES.checked_effect(), triggers: authored::card_18254::RULES.triggers, activated: authored::card_18254::RULES.activated, enters: authored::card_18254::RULES.enters, entry: authored::card_18254::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18254::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Accursed Witch", oracle_id: Some("80b07882-e144-4815-8b6f-04b3ab343d97"), mana_cost: "{3}{B}", type_line: "Creature — Human Shaman", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18255::RULES.keywords, deck_limit: authored::card_18255::RULES.deck_limit }, effect: authored::card_18255::RULES.checked_effect(), triggers: authored::card_18255::RULES.triggers, activated: authored::card_18255::RULES.activated, enters: authored::card_18255::RULES.enters, entry: authored::card_18255::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_18255::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Infectious Curse", oracle_id: None, mana_cost: "", type_line: "Enchantment — Aura Curse", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18256::RULES.keywords, deck_limit: authored::card_18256::RULES.deck_limit }, effect: authored::card_18256::RULES.checked_effect(), triggers: authored::card_18256::RULES.triggers, activated: authored::card_18256::RULES.activated, enters: authored::card_18256::RULES.enters, entry: authored::card_18256::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18256::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Asylum Visitor", oracle_id: Some("870deab4-8570-40e9-aeda-ac3726cebb84"), mana_cost: "{1}{B}", type_line: "Creature — Vampire Wizard", oracle_keywords: &["Madness"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18257::RULES.keywords, deck_limit: authored::card_18257::RULES.deck_limit }, effect: authored::card_18257::RULES.checked_effect(), triggers: authored::card_18257::RULES.triggers, activated: authored::card_18257::RULES.activated, enters: authored::card_18257::RULES.enters, entry: authored::card_18257::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_18257::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Avacyn's Judgment", oracle_id: Some("f3ae58ed-8ef7-4e0a-945f-1f622157236b"), mana_cost: "{1}{R}", type_line: "Sorcery", oracle_keywords: &["Madness"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18258::RULES.keywords, deck_limit: authored::card_18258::RULES.deck_limit }, effect: authored::card_18258::RULES.checked_effect(), triggers: authored::card_18258::RULES.triggers, activated: authored::card_18258::RULES.activated, enters: authored::card_18258::RULES.enters, entry: authored::card_18258::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_18258::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Behind the Scenes", oracle_id: Some("e84837bd-4f94-43e1-876e-d82cae6ee247"), mana_cost: "{2}{B}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18259::RULES.keywords, deck_limit: authored::card_18259::RULES.deck_limit }, effect: authored::card_18259::RULES.checked_effect(), triggers: authored::card_18259::RULES.triggers, activated: authored::card_18259::RULES.activated, enters: authored::card_18259::RULES.enters, entry: authored::card_18259::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_18259::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Behold the Beyond", oracle_id: Some("b2402ac0-8ab8-413c-bac4-9f4ba2163c58"), mana_cost: "{5}{B}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18260::RULES.keywords, deck_limit: authored::card_18260::RULES.deck_limit }, effect: authored::card_18260::RULES.checked_effect(), triggers: authored::card_18260::RULES.triggers, activated: authored::card_18260::RULES.activated, enters: authored::card_18260::RULES.enters, entry: authored::card_18260::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 5 }, rules: &authored::card_18260::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Biting Rain", oracle_id: Some("485cfaca-9348-418b-a751-2ecb19f3f210"), mana_cost: "{2}{B}{B}", type_line: "Sorcery", oracle_keywords: &["Madness"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18261::RULES.keywords, deck_limit: authored::card_18261::RULES.deck_limit }, effect: authored::card_18261::RULES.checked_effect(), triggers: authored::card_18261::RULES.triggers, activated: authored::card_18261::RULES.activated, enters: authored::card_18261::RULES.enters, entry: authored::card_18261::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 2 }, rules: &authored::card_18261::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Breakneck Rider", oracle_id: Some("51685f85-06ad-4de2-a7a6-06e6f59a1cbb"), mana_cost: "{1}{R}{R}", type_line: "Creature — Human Scout Werewolf", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18262::RULES.keywords, deck_limit: authored::card_18262::RULES.deck_limit }, effect: authored::card_18262::RULES.checked_effect(), triggers: authored::card_18262::RULES.triggers, activated: authored::card_18262::RULES.activated, enters: authored::card_18262::RULES.enters, entry: authored::card_18262::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 1 }, rules: &authored::card_18262::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Neck Breaker", oracle_id: None, mana_cost: "", type_line: "Creature — Werewolf", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18263::RULES.keywords, deck_limit: authored::card_18263::RULES.deck_limit }, effect: authored::card_18263::RULES.checked_effect(), triggers: authored::card_18263::RULES.triggers, activated: authored::card_18263::RULES.activated, enters: authored::card_18263::RULES.enters, entry: authored::card_18263::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18263::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Burn from Within", oracle_id: Some("8a1ccbdb-3d89-42fb-a731-6db4241acf24"), mana_cost: "{X}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18264::RULES.keywords, deck_limit: authored::card_18264::RULES.deck_limit }, effect: authored::card_18264::RULES.checked_effect(), triggers: authored::card_18264::RULES.triggers, activated: authored::card_18264::RULES.activated, enters: authored::card_18264::RULES.enters, entry: authored::card_18264::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_18264::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Call the Bloodline", oracle_id: Some("8e90300b-c0da-4484-b065-e2fafa4e1b15"), mana_cost: "{1}{B}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18265::RULES.keywords, deck_limit: authored::card_18265::RULES.deck_limit }, effect: authored::card_18265::RULES.checked_effect(), triggers: authored::card_18265::RULES.triggers, activated: authored::card_18265::RULES.activated, enters: authored::card_18265::RULES.enters, entry: authored::card_18265::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_18265::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Convicted Killer", oracle_id: Some("c1801b5c-1a87-46d0-83d3-e8dfd94211f4"), mana_cost: "{2}{R}", type_line: "Creature — Human Werewolf", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18266::RULES.keywords, deck_limit: authored::card_18266::RULES.deck_limit }, effect: authored::card_18266::RULES.checked_effect(), triggers: authored::card_18266::RULES.triggers, activated: authored::card_18266::RULES.activated, enters: authored::card_18266::RULES.enters, entry: authored::card_18266::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_18266::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Branded Howler", oracle_id: None, mana_cost: "", type_line: "Creature — Werewolf", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18267::RULES.keywords, deck_limit: authored::card_18267::RULES.deck_limit }, effect: authored::card_18267::RULES.checked_effect(), triggers: authored::card_18267::RULES.triggers, activated: authored::card_18267::RULES.activated, enters: authored::card_18267::RULES.enters, entry: authored::card_18267::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18267::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Creeping Dread", oracle_id: Some("3bb16720-18dc-44b7-adb0-c9b7adda9ebe"), mana_cost: "{3}{B}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18268::RULES.keywords, deck_limit: authored::card_18268::RULES.deck_limit }, effect: authored::card_18268::RULES.checked_effect(), triggers: authored::card_18268::RULES.triggers, activated: authored::card_18268::RULES.activated, enters: authored::card_18268::RULES.enters, entry: authored::card_18268::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_18268::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dance with Devils", oracle_id: Some("caeb508a-c1fd-45b5-a14e-e0ac7321c9a9"), mana_cost: "{3}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18269::RULES.keywords, deck_limit: authored::card_18269::RULES.deck_limit }, effect: authored::card_18269::RULES.checked_effect(), triggers: authored::card_18269::RULES.triggers, activated: authored::card_18269::RULES.activated, enters: authored::card_18269::RULES.enters, entry: authored::card_18269::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_18269::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Devils' Playground", oracle_id: Some("ab9e2045-860a-40ab-bec1-0dffced003ef"), mana_cost: "{4}{R}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18270::RULES.keywords, deck_limit: authored::card_18270::RULES.deck_limit }, effect: authored::card_18270::RULES.checked_effect(), triggers: authored::card_18270::RULES.triggers, activated: authored::card_18270::RULES.activated, enters: authored::card_18270::RULES.enters, entry: authored::card_18270::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 4 }, rules: &authored::card_18270::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Diregraf Colossus", oracle_id: Some("fd62ad01-601f-4250-bc2a-8ef3982e45c4"), mana_cost: "{2}{B}", type_line: "Creature — Zombie Giant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18271::RULES.keywords, deck_limit: authored::card_18271::RULES.deck_limit }, effect: authored::card_18271::RULES.checked_effect(), triggers: authored::card_18271::RULES.triggers, activated: authored::card_18271::RULES.activated, enters: authored::card_18271::RULES.enters, entry: authored::card_18271::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_18271::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dissension in the Ranks", oracle_id: Some("717266b6-2bbc-4a04-8f30-e3eaf0283acd"), mana_cost: "{3}{R}{R}", type_line: "Instant", oracle_keywords: &["Fight"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18272::RULES.keywords, deck_limit: authored::card_18272::RULES.deck_limit }, effect: authored::card_18272::RULES.checked_effect(), triggers: authored::card_18272::RULES.triggers, activated: authored::card_18272::RULES.activated, enters: authored::card_18272::RULES.enters, entry: authored::card_18272::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_18272::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Elusive Tormentor", oracle_id: Some("78b86f23-650b-4347-917c-3ee8c6007e4e"), mana_cost: "{2}{B}{B}", type_line: "Creature — Vampire Wizard", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18273::RULES.keywords, deck_limit: authored::card_18273::RULES.deck_limit }, effect: authored::card_18273::RULES.checked_effect(), triggers: authored::card_18273::RULES.triggers, activated: authored::card_18273::RULES.activated, enters: authored::card_18273::RULES.enters, entry: authored::card_18273::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 2 }, rules: &authored::card_18273::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Insidious Mist", oracle_id: None, mana_cost: "", type_line: "Creature — Elemental", oracle_keywords: &["Indestructible", "Transform", "Hexproof"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18274::RULES.keywords, deck_limit: authored::card_18274::RULES.deck_limit }, effect: authored::card_18274::RULES.checked_effect(), triggers: authored::card_18274::RULES.triggers, activated: authored::card_18274::RULES.activated, enters: authored::card_18274::RULES.enters, entry: authored::card_18274::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18274::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ever After", oracle_id: Some("86be501c-6f05-4ce0-adb0-7adb135bfb93"), mana_cost: "{4}{B}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18275::RULES.keywords, deck_limit: authored::card_18275::RULES.deck_limit }, effect: authored::card_18275::RULES.checked_effect(), triggers: authored::card_18275::RULES.triggers, activated: authored::card_18275::RULES.activated, enters: authored::card_18275::RULES.enters, entry: authored::card_18275::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 4 }, rules: &authored::card_18275::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Falkenrath Gorger", oracle_id: Some("26aba6fa-830f-4a7f-8618-488d8e00215a"), mana_cost: "{R}", type_line: "Creature — Vampire Berserker", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18276::RULES.keywords, deck_limit: authored::card_18276::RULES.deck_limit }, effect: authored::card_18276::RULES.checked_effect(), triggers: authored::card_18276::RULES.triggers, activated: authored::card_18276::RULES.activated, enters: authored::card_18276::RULES.enters, entry: authored::card_18276::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_18276::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Flameblade Angel", oracle_id: Some("f912c739-27a2-4068-bf0c-0891309639df"), mana_cost: "{4}{R}{R}", type_line: "Creature — Angel", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18277::RULES.keywords, deck_limit: authored::card_18277::RULES.deck_limit }, effect: authored::card_18277::RULES.checked_effect(), triggers: authored::card_18277::RULES.triggers, activated: authored::card_18277::RULES.activated, enters: authored::card_18277::RULES.enters, entry: authored::card_18277::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 4 }, rules: &authored::card_18277::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "From Under the Floorboards", oracle_id: Some("a1fc4269-f3e4-4a59-849d-aa1727eef23a"), mana_cost: "{3}{B}{B}", type_line: "Sorcery", oracle_keywords: &["Madness"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18278::RULES.keywords, deck_limit: authored::card_18278::RULES.deck_limit }, effect: authored::card_18278::RULES.checked_effect(), triggers: authored::card_18278::RULES.triggers, activated: authored::card_18278::RULES.activated, enters: authored::card_18278::RULES.enters, entry: authored::card_18278::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 3 }, rules: &authored::card_18278::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gatstaf Arsonists", oracle_id: Some("cde622fa-a634-409d-962c-1e4c5ddf9b3b"), mana_cost: "{4}{R}", type_line: "Creature — Human Werewolf", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18279::RULES.keywords, deck_limit: authored::card_18279::RULES.deck_limit }, effect: authored::card_18279::RULES.checked_effect(), triggers: authored::card_18279::RULES.triggers, activated: authored::card_18279::RULES.activated, enters: authored::card_18279::RULES.enters, entry: authored::card_18279::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 4 }, rules: &authored::card_18279::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gatstaf Ravagers", oracle_id: None, mana_cost: "", type_line: "Creature — Werewolf", oracle_keywords: &["Transform", "Menace"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18280::RULES.keywords, deck_limit: authored::card_18280::RULES.deck_limit }, effect: authored::card_18280::RULES.checked_effect(), triggers: authored::card_18280::RULES.triggers, activated: authored::card_18280::RULES.activated, enters: authored::card_18280::RULES.enters, entry: authored::card_18280::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18280::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Geier Reach Bandit", oracle_id: Some("64720167-b88b-47f7-bfc1-d5e005c9fd68"), mana_cost: "{2}{R}", type_line: "Creature — Human Rogue Werewolf", oracle_keywords: &["Transform", "Haste"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18281::RULES.keywords, deck_limit: authored::card_18281::RULES.deck_limit }, effect: authored::card_18281::RULES.checked_effect(), triggers: authored::card_18281::RULES.triggers, activated: authored::card_18281::RULES.activated, enters: authored::card_18281::RULES.enters, entry: authored::card_18281::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_18281::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vildin-Pack Alpha", oracle_id: None, mana_cost: "", type_line: "Creature — Werewolf", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18282::RULES.keywords, deck_limit: authored::card_18282::RULES.deck_limit }, effect: authored::card_18282::RULES.checked_effect(), triggers: authored::card_18282::RULES.triggers, activated: authored::card_18282::RULES.activated, enters: authored::card_18282::RULES.enters, entry: authored::card_18282::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18282::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Geistblast", oracle_id: Some("10891656-070f-49f4-80e0-78061b773f17"), mana_cost: "{2}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18283::RULES.keywords, deck_limit: authored::card_18283::RULES.deck_limit }, effect: authored::card_18283::RULES.checked_effect(), triggers: authored::card_18283::RULES.triggers, activated: authored::card_18283::RULES.activated, enters: authored::card_18283::RULES.enters, entry: authored::card_18283::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_18283::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ghoulsteed", oracle_id: Some("dbc34afa-16bc-41f2-b74d-29bf2bfe24a9"), mana_cost: "{4}{B}", type_line: "Creature — Zombie Horse", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18284::RULES.keywords, deck_limit: authored::card_18284::RULES.deck_limit }, effect: authored::card_18284::RULES.checked_effect(), triggers: authored::card_18284::RULES.triggers, activated: authored::card_18284::RULES.activated, enters: authored::card_18284::RULES.enters, entry: authored::card_18284::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_18284::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gibbering Fiend", oracle_id: Some("2aa03852-6c38-4e91-afed-0c4cd5964598"), mana_cost: "{1}{R}", type_line: "Creature — Devil", oracle_keywords: &["Delirium"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18285::RULES.keywords, deck_limit: authored::card_18285::RULES.deck_limit }, effect: authored::card_18285::RULES.checked_effect(), triggers: authored::card_18285::RULES.triggers, activated: authored::card_18285::RULES.activated, enters: authored::card_18285::RULES.enters, entry: authored::card_18285::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_18285::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Goldnight Castigator", oracle_id: Some("d46a6e0b-d39e-42ad-b95f-6902e1b72e62"), mana_cost: "{2}{R}{R}", type_line: "Creature — Angel", oracle_keywords: &["Flying", "Haste", "Double"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18286::RULES.keywords, deck_limit: authored::card_18286::RULES.deck_limit }, effect: authored::card_18286::RULES.checked_effect(), triggers: authored::card_18286::RULES.triggers, activated: authored::card_18286::RULES.activated, enters: authored::card_18286::RULES.enters, entry: authored::card_18286::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 2 }, rules: &authored::card_18286::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Harness the Storm", oracle_id: Some("38eaf0ea-8cdd-45f4-bfb9-0f8d0fcf863a"), mana_cost: "{2}{R}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18287::RULES.keywords, deck_limit: authored::card_18287::RULES.deck_limit }, effect: authored::card_18287::RULES.checked_effect(), triggers: authored::card_18287::RULES.triggers, activated: authored::card_18287::RULES.activated, enters: authored::card_18287::RULES.enters, entry: authored::card_18287::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_18287::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Heir of Falkenrath", oracle_id: Some("d5b9c62d-fe98-4cbc-b4b6-012702bf6657"), mana_cost: "{1}{B}", type_line: "Creature — Vampire", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18288::RULES.keywords, deck_limit: authored::card_18288::RULES.deck_limit }, effect: authored::card_18288::RULES.checked_effect(), triggers: authored::card_18288::RULES.triggers, activated: authored::card_18288::RULES.activated, enters: authored::card_18288::RULES.enters, entry: authored::card_18288::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_18288::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Heir to the Night", oracle_id: None, mana_cost: "", type_line: "Creature — Vampire Berserker", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18289::RULES.keywords, deck_limit: authored::card_18289::RULES.deck_limit }, effect: authored::card_18289::RULES.checked_effect(), triggers: authored::card_18289::RULES.triggers, activated: authored::card_18289::RULES.activated, enters: authored::card_18289::RULES.enters, entry: authored::card_18289::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18289::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Howlpack Wolf", oracle_id: Some("a2fb7d03-d6bf-4716-9ca4-bd7dbcf9ae66"), mana_cost: "{2}{R}", type_line: "Creature — Wolf", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18290::RULES.keywords, deck_limit: authored::card_18290::RULES.deck_limit }, effect: authored::card_18290::RULES.checked_effect(), triggers: authored::card_18290::RULES.triggers, activated: authored::card_18290::RULES.activated, enters: authored::card_18290::RULES.enters, entry: authored::card_18290::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_18290::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Incorrigible Youths", oracle_id: Some("9c239027-c5cb-43c6-b4f3-93c269a1d853"), mana_cost: "{3}{R}{R}", type_line: "Creature — Vampire", oracle_keywords: &["Madness", "Haste"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18291::RULES.keywords, deck_limit: authored::card_18291::RULES.deck_limit }, effect: authored::card_18291::RULES.checked_effect(), triggers: authored::card_18291::RULES.triggers, activated: authored::card_18291::RULES.activated, enters: authored::card_18291::RULES.enters, entry: authored::card_18291::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_18291::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Indulgent Aristocrat", oracle_id: Some("c7054a2d-2e7b-4487-8fc3-f6a47a716fd3"), mana_cost: "{B}", type_line: "Creature — Vampire Noble", oracle_keywords: &["Lifelink"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18292::RULES.keywords, deck_limit: authored::card_18292::RULES.deck_limit }, effect: authored::card_18292::RULES.checked_effect(), triggers: authored::card_18292::RULES.triggers, activated: authored::card_18292::RULES.activated, enters: authored::card_18292::RULES.enters, entry: authored::card_18292::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_18292::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Inner Struggle", oracle_id: Some("c993ebf8-972f-41c7-9870-d7f8aa9a69d9"), mana_cost: "{3}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18293::RULES.keywords, deck_limit: authored::card_18293::RULES.deck_limit }, effect: authored::card_18293::RULES.checked_effect(), triggers: authored::card_18293::RULES.triggers, activated: authored::card_18293::RULES.activated, enters: authored::card_18293::RULES.enters, entry: authored::card_18293::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_18293::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kessig Forgemaster", oracle_id: Some("b0d66546-c6a3-4052-b86e-98c3c2ab44b3"), mana_cost: "{1}{R}", type_line: "Creature — Human Shaman Werewolf", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18294::RULES.keywords, deck_limit: authored::card_18294::RULES.deck_limit }, effect: authored::card_18294::RULES.checked_effect(), triggers: authored::card_18294::RULES.triggers, activated: authored::card_18294::RULES.activated, enters: authored::card_18294::RULES.enters, entry: authored::card_18294::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_18294::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Flameheart Werewolf", oracle_id: None, mana_cost: "", type_line: "Creature — Werewolf", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18295::RULES.keywords, deck_limit: authored::card_18295::RULES.deck_limit }, effect: authored::card_18295::RULES.checked_effect(), triggers: authored::card_18295::RULES.triggers, activated: authored::card_18295::RULES.activated, enters: authored::card_18295::RULES.enters, entry: authored::card_18295::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18295::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kindly Stranger", oracle_id: Some("7579e1a2-2747-4e37-9a7a-c13b62190195"), mana_cost: "{2}{B}", type_line: "Creature — Human", oracle_keywords: &["Delirium", "Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18296::RULES.keywords, deck_limit: authored::card_18296::RULES.deck_limit }, effect: authored::card_18296::RULES.checked_effect(), triggers: authored::card_18296::RULES.triggers, activated: authored::card_18296::RULES.activated, enters: authored::card_18296::RULES.enters, entry: authored::card_18296::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_18296::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Demon-Possessed Witch", oracle_id: None, mana_cost: "", type_line: "Creature — Human Shaman", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18297::RULES.keywords, deck_limit: authored::card_18297::RULES.deck_limit }, effect: authored::card_18297::RULES.checked_effect(), triggers: authored::card_18297::RULES.triggers, activated: authored::card_18297::RULES.activated, enters: authored::card_18297::RULES.enters, entry: authored::card_18297::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18297::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Liliana's Indignation", oracle_id: Some("c724dd2e-c62d-4a20-a1b9-54264d0b811a"), mana_cost: "{X}{B}", type_line: "Sorcery", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18298::RULES.keywords, deck_limit: authored::card_18298::RULES.deck_limit }, effect: authored::card_18298::RULES.checked_effect(), triggers: authored::card_18298::RULES.triggers, activated: authored::card_18298::RULES.activated, enters: authored::card_18298::RULES.enters, entry: authored::card_18298::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_18298::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Malevolent Whispers", oracle_id: Some("b7ff27b6-7591-44b9-86b9-ee12f795ec25"), mana_cost: "{3}{R}", type_line: "Sorcery", oracle_keywords: &["Madness"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18299::RULES.keywords, deck_limit: authored::card_18299::RULES.deck_limit }, effect: authored::card_18299::RULES.checked_effect(), triggers: authored::card_18299::RULES.triggers, activated: authored::card_18299::RULES.activated, enters: authored::card_18299::RULES.enters, entry: authored::card_18299::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_18299::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Markov Dreadknight", oracle_id: Some("73e2d8aa-3a23-4458-8cae-e9209a102197"), mana_cost: "{3}{B}{B}", type_line: "Creature — Vampire Knight", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18300::RULES.keywords, deck_limit: authored::card_18300::RULES.deck_limit }, effect: authored::card_18300::RULES.checked_effect(), triggers: authored::card_18300::RULES.triggers, activated: authored::card_18300::RULES.activated, enters: authored::card_18300::RULES.enters, entry: authored::card_18300::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 3 }, rules: &authored::card_18300::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mindwrack Demon", oracle_id: Some("3dda8d3d-89e2-4600-be8d-9b76b4f36e33"), mana_cost: "{2}{B}{B}", type_line: "Creature — Demon", oracle_keywords: &["Flying", "Delirium", "Trample", "Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18301::RULES.keywords, deck_limit: authored::card_18301::RULES.deck_limit }, effect: authored::card_18301::RULES.checked_effect(), triggers: authored::card_18301::RULES.triggers, activated: authored::card_18301::RULES.activated, enters: authored::card_18301::RULES.enters, entry: authored::card_18301::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 2 }, rules: &authored::card_18301::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Morkrut Necropod", oracle_id: Some("ed3990cd-fa67-427b-bbe4-a2b1942e9be2"), mana_cost: "{5}{B}", type_line: "Creature — Slug Horror", oracle_keywords: &["Menace"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18302::RULES.keywords, deck_limit: authored::card_18302::RULES.deck_limit }, effect: authored::card_18302::RULES.checked_effect(), triggers: authored::card_18302::RULES.triggers, activated: authored::card_18302::RULES.activated, enters: authored::card_18302::RULES.enters, entry: authored::card_18302::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 5 }, rules: &authored::card_18302::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Olivia's Bloodsworn", oracle_id: Some("e2cfbaf5-903c-49fa-b7bf-2c55087f1ffa"), mana_cost: "{1}{B}", type_line: "Creature — Vampire Soldier", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18303::RULES.keywords, deck_limit: authored::card_18303::RULES.deck_limit }, effect: authored::card_18303::RULES.checked_effect(), triggers: authored::card_18303::RULES.triggers, activated: authored::card_18303::RULES.activated, enters: authored::card_18303::RULES.enters, entry: authored::card_18303::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_18303::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Olivia, Mobilized for War", oracle_id: Some("1f8d387e-e4bb-4e76-a173-f46f7b107b95"), mana_cost: "{1}{B}{R}", type_line: "Legendary Creature — Vampire Knight", oracle_keywords: &["Flying"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18304::RULES.keywords, deck_limit: authored::card_18304::RULES.deck_limit }, effect: authored::card_18304::RULES.checked_effect(), triggers: authored::card_18304::RULES.triggers, activated: authored::card_18304::RULES.activated, enters: authored::card_18304::RULES.enters, entry: authored::card_18304::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 1 }, rules: &authored::card_18304::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pale Rider of Trostad", oracle_id: Some("6cc47c8e-9154-4517-940d-d1a7f35e5677"), mana_cost: "{1}{B}", type_line: "Creature — Spirit", oracle_keywords: &["Skulk"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18305::RULES.keywords, deck_limit: authored::card_18305::RULES.deck_limit }, effect: authored::card_18305::RULES.checked_effect(), triggers: authored::card_18305::RULES.triggers, activated: authored::card_18305::RULES.activated, enters: authored::card_18305::RULES.enters, entry: authored::card_18305::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_18305::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pick the Brain", oracle_id: Some("bef3fca4-7290-416c-a100-1b7abbe7886e"), mana_cost: "{2}{B}", type_line: "Sorcery", oracle_keywords: &["Delirium"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18306::RULES.keywords, deck_limit: authored::card_18306::RULES.deck_limit }, effect: authored::card_18306::RULES.checked_effect(), triggers: authored::card_18306::RULES.triggers, activated: authored::card_18306::RULES.activated, enters: authored::card_18306::RULES.enters, entry: authored::card_18306::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_18306::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ravenous Bloodseeker", oracle_id: Some("bc548ecb-57c4-49ef-a7aa-312bf3665fab"), mana_cost: "{1}{R}", type_line: "Creature — Vampire Berserker", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18307::RULES.keywords, deck_limit: authored::card_18307::RULES.deck_limit }, effect: authored::card_18307::RULES.checked_effect(), triggers: authored::card_18307::RULES.triggers, activated: authored::card_18307::RULES.activated, enters: authored::card_18307::RULES.enters, entry: authored::card_18307::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_18307::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Relentless Dead", oracle_id: Some("7404c078-228b-4296-bf1f-62f57bf832d9"), mana_cost: "{B}{B}", type_line: "Creature — Zombie", oracle_keywords: &["Menace"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18308::RULES.keywords, deck_limit: authored::card_18308::RULES.deck_limit }, effect: authored::card_18308::RULES.checked_effect(), triggers: authored::card_18308::RULES.triggers, activated: authored::card_18308::RULES.activated, enters: authored::card_18308::RULES.enters, entry: authored::card_18308::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 0 }, rules: &authored::card_18308::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Scourge Wolf", oracle_id: Some("fd74d0f6-bbe5-47f6-af15-a127489ca7f3"), mana_cost: "{R}{R}", type_line: "Creature — Wolf Horror", oracle_keywords: &["Delirium", "First strike"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18309::RULES.keywords, deck_limit: authored::card_18309::RULES.deck_limit }, effect: authored::card_18309::RULES.checked_effect(), triggers: authored::card_18309::RULES.triggers, activated: authored::card_18309::RULES.activated, enters: authored::card_18309::RULES.enters, entry: authored::card_18309::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 0 }, rules: &authored::card_18309::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sin Prodder", oracle_id: Some("745efa76-7063-4971-9d1b-b2b4cb336a57"), mana_cost: "{2}{R}", type_line: "Creature — Devil", oracle_keywords: &["Menace"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18310::RULES.keywords, deck_limit: authored::card_18310::RULES.deck_limit }, effect: authored::card_18310::RULES.checked_effect(), triggers: authored::card_18310::RULES.triggers, activated: authored::card_18310::RULES.activated, enters: authored::card_18310::RULES.enters, entry: authored::card_18310::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_18310::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sinister Concoction", oracle_id: Some("ffc3beec-6485-428d-a251-fa0bc21263a5"), mana_cost: "{B}", type_line: "Enchantment", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18311::RULES.keywords, deck_limit: authored::card_18311::RULES.deck_limit }, effect: authored::card_18311::RULES.checked_effect(), triggers: authored::card_18311::RULES.triggers, activated: authored::card_18311::RULES.activated, enters: authored::card_18311::RULES.enters, entry: authored::card_18311::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_18311::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Skin Invasion", oracle_id: Some("b5a146e6-053f-43ce-8b01-24505a398976"), mana_cost: "{R}", type_line: "Enchantment — Aura", oracle_keywords: &["Transform", "Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18312::RULES.keywords, deck_limit: authored::card_18312::RULES.deck_limit }, effect: authored::card_18312::RULES.checked_effect(), triggers: authored::card_18312::RULES.triggers, activated: authored::card_18312::RULES.activated, enters: authored::card_18312::RULES.enters, entry: authored::card_18312::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_18312::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Skin Shedder", oracle_id: None, mana_cost: "", type_line: "Creature — Insect Horror", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18313::RULES.keywords, deck_limit: authored::card_18313::RULES.deck_limit }, effect: authored::card_18313::RULES.checked_effect(), triggers: authored::card_18313::RULES.triggers, activated: authored::card_18313::RULES.activated, enters: authored::card_18313::RULES.enters, entry: authored::card_18313::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18313::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spiteful Motives", oracle_id: Some("a8f259b5-ef01-4f30-baa1-1b2a5419e61e"), mana_cost: "{3}{R}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18314::RULES.keywords, deck_limit: authored::card_18314::RULES.deck_limit }, effect: authored::card_18314::RULES.checked_effect(), triggers: authored::card_18314::RULES.triggers, activated: authored::card_18314::RULES.activated, enters: authored::card_18314::RULES.enters, entry: authored::card_18314::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_18314::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stensia Masquerade", oracle_id: Some("88f5d146-420b-417c-bcf1-fe0e78312a74"), mana_cost: "{2}{R}", type_line: "Enchantment", oracle_keywords: &["Madness"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18315::RULES.keywords, deck_limit: authored::card_18315::RULES.deck_limit }, effect: authored::card_18315::RULES.checked_effect(), triggers: authored::card_18315::RULES.triggers, activated: authored::card_18315::RULES.activated, enters: authored::card_18315::RULES.enters, entry: authored::card_18315::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_18315::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "To the Slaughter", oracle_id: Some("518cf9ce-14aa-4f51-81bf-f8c2692a4244"), mana_cost: "{2}{B}", type_line: "Instant", oracle_keywords: &["Delirium"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18316::RULES.keywords, deck_limit: authored::card_18316::RULES.deck_limit }, effect: authored::card_18316::RULES.checked_effect(), triggers: authored::card_18316::RULES.triggers, activated: authored::card_18316::RULES.activated, enters: authored::card_18316::RULES.enters, entry: authored::card_18316::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_18316::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tooth Collector", oracle_id: Some("b7c165a4-53a2-4117-a452-b9a8fe309c09"), mana_cost: "{2}{B}", type_line: "Creature — Human Rogue", oracle_keywords: &["Delirium"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18317::RULES.keywords, deck_limit: authored::card_18317::RULES.deck_limit }, effect: authored::card_18317::RULES.checked_effect(), triggers: authored::card_18317::RULES.triggers, activated: authored::card_18317::RULES.activated, enters: authored::card_18317::RULES.enters, entry: authored::card_18317::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_18317::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Triskaidekaphobia", oracle_id: Some("d5b131c7-29d4-4745-95e3-70bdf9bf54b3"), mana_cost: "{3}{B}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18318::RULES.keywords, deck_limit: authored::card_18318::RULES.deck_limit }, effect: authored::card_18318::RULES.checked_effect(), triggers: authored::card_18318::RULES.triggers, activated: authored::card_18318::RULES.activated, enters: authored::card_18318::RULES.enters, entry: authored::card_18318::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_18318::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ulrich's Kindred", oracle_id: Some("41fd1557-8dba-4bbf-9954-5c4f4f541812"), mana_cost: "{2}{R}", type_line: "Creature — Wolf", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18319::RULES.keywords, deck_limit: authored::card_18319::RULES.deck_limit }, effect: authored::card_18319::RULES.checked_effect(), triggers: authored::card_18319::RULES.triggers, activated: authored::card_18319::RULES.activated, enters: authored::card_18319::RULES.enters, entry: authored::card_18319::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_18319::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Village Messenger", oracle_id: Some("f6634a84-a9ce-4bbd-bc2c-3f9179b7f16a"), mana_cost: "{R}", type_line: "Creature — Human Werewolf", oracle_keywords: &["Transform", "Haste"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18320::RULES.keywords, deck_limit: authored::card_18320::RULES.deck_limit }, effect: authored::card_18320::RULES.checked_effect(), triggers: authored::card_18320::RULES.triggers, activated: authored::card_18320::RULES.activated, enters: authored::card_18320::RULES.enters, entry: authored::card_18320::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_18320::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Moonrise Intruder", oracle_id: None, mana_cost: "", type_line: "Creature — Werewolf", oracle_keywords: &["Transform", "Menace"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18321::RULES.keywords, deck_limit: authored::card_18321::RULES.deck_limit }, effect: authored::card_18321::RULES.checked_effect(), triggers: authored::card_18321::RULES.triggers, activated: authored::card_18321::RULES.activated, enters: authored::card_18321::RULES.enters, entry: authored::card_18321::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18321::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wolf of Devil's Breach", oracle_id: Some("453e72bf-a682-4ec8-9cdd-799f2acb3862"), mana_cost: "{3}{R}{R}", type_line: "Creature — Elemental Wolf", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18322::RULES.keywords, deck_limit: authored::card_18322::RULES.deck_limit }, effect: authored::card_18322::RULES.checked_effect(), triggers: authored::card_18322::RULES.triggers, activated: authored::card_18322::RULES.activated, enters: authored::card_18322::RULES.enters, entry: authored::card_18322::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_18322::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/soi-ooze", oracle_id: None, mana_cost: "", type_line: "Creature — Ooze", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18323::RULES.keywords, deck_limit: authored::card_18323::RULES.deck_limit }, effect: authored::card_18323::RULES.checked_effect(), triggers: authored::card_18323::RULES.triggers, activated: authored::card_18323::RULES.activated, enters: authored::card_18323::RULES.enters, entry: authored::card_18323::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18323::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@emblem/soi-arlinn-embraced-by-the-moon", oracle_id: None, mana_cost: "", type_line: "Emblem — Arlinn", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18324::RULES.keywords, deck_limit: authored::card_18324::RULES.deck_limit }, effect: authored::card_18324::RULES.checked_effect(), triggers: authored::card_18324::RULES.triggers, activated: authored::card_18324::RULES.activated, enters: authored::card_18324::RULES.enters, entry: authored::card_18324::RULES.entry, kind: 0, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18324::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Altered Ego", oracle_id: Some("7c35f3fd-c64e-4944-a4d5-37ce916d23c3"), mana_cost: "{X}{2}{G}{U}", type_line: "Creature — Shapeshifter", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18325::RULES.keywords, deck_limit: authored::card_18325::RULES.deck_limit }, effect: authored::card_18325::RULES.checked_effect(), triggers: authored::card_18325::RULES.triggers, activated: authored::card_18325::RULES.activated, enters: authored::card_18325::RULES.enters, entry: authored::card_18325::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_18325::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Anguished Unmaking", oracle_id: Some("ad09b3c3-c8e7-481c-8c45-e7f234935117"), mana_cost: "{1}{W}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18326::RULES.keywords, deck_limit: authored::card_18326::RULES.deck_limit }, effect: authored::card_18326::RULES.checked_effect(), triggers: authored::card_18326::RULES.triggers, activated: authored::card_18326::RULES.activated, enters: authored::card_18326::RULES.enters, entry: authored::card_18326::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_18326::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Arlinn Kord", oracle_id: Some("6bb7d0df-7a9f-4e17-8c31-7628c4b12356"), mana_cost: "{2}{R}{G}", type_line: "Legendary Planeswalker — Arlinn", oracle_keywords: &["Transform"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18327::RULES.keywords, deck_limit: authored::card_18327::RULES.deck_limit }, effect: authored::card_18327::RULES.checked_effect(), triggers: authored::card_18327::RULES.triggers, activated: authored::card_18327::RULES.activated, enters: authored::card_18327::RULES.enters, entry: authored::card_18327::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 2 }, rules: &authored::card_18327::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Arlinn, Embraced by the Moon", oracle_id: None, mana_cost: "", type_line: "Legendary Planeswalker — Arlinn", oracle_keywords: &["Transform"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18328::RULES.keywords, deck_limit: authored::card_18328::RULES.deck_limit }, effect: authored::card_18328::RULES.checked_effect(), triggers: authored::card_18328::RULES.triggers, activated: authored::card_18328::RULES.activated, enters: authored::card_18328::RULES.enters, entry: authored::card_18328::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18328::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Autumnal Gloom", oracle_id: Some("245aa786-d607-414f-ab55-b003b2b9faf4"), mana_cost: "{2}{G}", type_line: "Enchantment", oracle_keywords: &["Delirium", "Transform", "Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18329::RULES.keywords, deck_limit: authored::card_18329::RULES.deck_limit }, effect: authored::card_18329::RULES.checked_effect(), triggers: authored::card_18329::RULES.triggers, activated: authored::card_18329::RULES.activated, enters: authored::card_18329::RULES.enters, entry: authored::card_18329::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_18329::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ancient of the Equinox", oracle_id: None, mana_cost: "", type_line: "Creature — Treefolk", oracle_keywords: &["Hexproof", "Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18330::RULES.keywords, deck_limit: authored::card_18330::RULES.deck_limit }, effect: authored::card_18330::RULES.checked_effect(), triggers: authored::card_18330::RULES.triggers, activated: authored::card_18330::RULES.activated, enters: authored::card_18330::RULES.enters, entry: authored::card_18330::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18330::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Briarbridge Patrol", oracle_id: Some("784f0ca3-efe1-4e22-aedd-57cba7996fa5"), mana_cost: "{3}{G}", type_line: "Creature — Human Warrior", oracle_keywords: &["Investigate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18331::RULES.keywords, deck_limit: authored::card_18331::RULES.deck_limit }, effect: authored::card_18331::RULES.checked_effect(), triggers: authored::card_18331::RULES.triggers, activated: authored::card_18331::RULES.activated, enters: authored::card_18331::RULES.enters, entry: authored::card_18331::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_18331::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Crawling Sensation", oracle_id: Some("98441834-7da0-4d9f-88a4-a342a9b2a4c3"), mana_cost: "{2}{G}", type_line: "Enchantment", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18332::RULES.keywords, deck_limit: authored::card_18332::RULES.deck_limit }, effect: authored::card_18332::RULES.checked_effect(), triggers: authored::card_18332::RULES.triggers, activated: authored::card_18332::RULES.activated, enters: authored::card_18332::RULES.enters, entry: authored::card_18332::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_18332::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cryptolith Rite", oracle_id: Some("043f869d-b11c-4c0d-9591-2bf0df7bde55"), mana_cost: "{1}{G}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18333::RULES.keywords, deck_limit: authored::card_18333::RULES.deck_limit }, effect: authored::card_18333::RULES.checked_effect(), triggers: authored::card_18333::RULES.triggers, activated: authored::card_18333::RULES.activated, enters: authored::card_18333::RULES.enters, entry: authored::card_18333::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_18333::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cult of the Waxing Moon", oracle_id: Some("4ea5409e-9b39-434c-bdb8-8c798128f199"), mana_cost: "{4}{G}", type_line: "Creature — Human Shaman", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18334::RULES.keywords, deck_limit: authored::card_18334::RULES.deck_limit }, effect: authored::card_18334::RULES.checked_effect(), triggers: authored::card_18334::RULES.triggers, activated: authored::card_18334::RULES.activated, enters: authored::card_18334::RULES.enters, entry: authored::card_18334::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_18334::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deathcap Cultivator", oracle_id: Some("26e555f1-e0ed-4b84-8783-1c0c968f462d"), mana_cost: "{1}{G}", type_line: "Creature — Human Druid", oracle_keywords: &["Delirium"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18335::RULES.keywords, deck_limit: authored::card_18335::RULES.deck_limit }, effect: authored::card_18335::RULES.checked_effect(), triggers: authored::card_18335::RULES.triggers, activated: authored::card_18335::RULES.activated, enters: authored::card_18335::RULES.enters, entry: authored::card_18335::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_18335::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Duskwatch Recruiter", oracle_id: Some("87c43776-dd98-4e12-9b95-82d2b8f4f1ab"), mana_cost: "{1}{G}", type_line: "Creature — Human Warrior Werewolf", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18336::RULES.keywords, deck_limit: authored::card_18336::RULES.deck_limit }, effect: authored::card_18336::RULES.checked_effect(), triggers: authored::card_18336::RULES.triggers, activated: authored::card_18336::RULES.activated, enters: authored::card_18336::RULES.enters, entry: authored::card_18336::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_18336::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Krallenhorde Howler", oracle_id: None, mana_cost: "", type_line: "Creature — Werewolf", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18337::RULES.keywords, deck_limit: authored::card_18337::RULES.deck_limit }, effect: authored::card_18337::RULES.checked_effect(), triggers: authored::card_18337::RULES.triggers, activated: authored::card_18337::RULES.activated, enters: authored::card_18337::RULES.enters, entry: authored::card_18337::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18337::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fevered Visions", oracle_id: Some("70763549-4b4e-4cb8-8c02-0639ba18bb1a"), mana_cost: "{1}{U}{R}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18338::RULES.keywords, deck_limit: authored::card_18338::RULES.deck_limit }, effect: authored::card_18338::RULES.checked_effect(), triggers: authored::card_18338::RULES.triggers, activated: authored::card_18338::RULES.activated, enters: authored::card_18338::RULES.enters, entry: authored::card_18338::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_18338::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fork in the Road", oracle_id: Some("3bc12623-3852-42f0-b458-5c67fe1b7a07"), mana_cost: "{1}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18339::RULES.keywords, deck_limit: authored::card_18339::RULES.deck_limit }, effect: authored::card_18339::RULES.checked_effect(), triggers: authored::card_18339::RULES.triggers, activated: authored::card_18339::RULES.activated, enters: authored::card_18339::RULES.enters, entry: authored::card_18339::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_18339::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gloomwidow", oracle_id: Some("e5139376-cdb1-4f1e-b417-b956d6b713b9"), mana_cost: "{2}{G}", type_line: "Creature — Spider", oracle_keywords: &["Reach"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18340::RULES.keywords, deck_limit: authored::card_18340::RULES.deck_limit }, effect: authored::card_18340::RULES.checked_effect(), triggers: authored::card_18340::RULES.triggers, activated: authored::card_18340::RULES.activated, enters: authored::card_18340::RULES.enters, entry: authored::card_18340::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_18340::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Graf Mole", oracle_id: Some("5b2c6b44-99b3-496d-93ca-d5211222038f"), mana_cost: "{2}{G}", type_line: "Creature — Mole Beast", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18341::RULES.keywords, deck_limit: authored::card_18341::RULES.deck_limit }, effect: authored::card_18341::RULES.checked_effect(), triggers: authored::card_18341::RULES.triggers, activated: authored::card_18341::RULES.activated, enters: authored::card_18341::RULES.enters, entry: authored::card_18341::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_18341::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hermit of the Natterknolls", oracle_id: Some("6d32f688-a854-4d82-b654-d720b93fb766"), mana_cost: "{2}{G}", type_line: "Creature — Human Werewolf", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18342::RULES.keywords, deck_limit: authored::card_18342::RULES.deck_limit }, effect: authored::card_18342::RULES.checked_effect(), triggers: authored::card_18342::RULES.triggers, activated: authored::card_18342::RULES.activated, enters: authored::card_18342::RULES.enters, entry: authored::card_18342::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_18342::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lone Wolf of the Natterknolls", oracle_id: None, mana_cost: "", type_line: "Creature — Werewolf", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18343::RULES.keywords, deck_limit: authored::card_18343::RULES.deck_limit }, effect: authored::card_18343::RULES.checked_effect(), triggers: authored::card_18343::RULES.triggers, activated: authored::card_18343::RULES.activated, enters: authored::card_18343::RULES.enters, entry: authored::card_18343::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18343::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hinterland Logger", oracle_id: Some("29b22d41-4c6e-46de-8553-983d05f12f0f"), mana_cost: "{1}{G}", type_line: "Creature — Human Werewolf", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18344::RULES.keywords, deck_limit: authored::card_18344::RULES.deck_limit }, effect: authored::card_18344::RULES.checked_effect(), triggers: authored::card_18344::RULES.triggers, activated: authored::card_18344::RULES.activated, enters: authored::card_18344::RULES.enters, entry: authored::card_18344::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_18344::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Timber Shredder", oracle_id: None, mana_cost: "", type_line: "Creature — Werewolf", oracle_keywords: &["Transform", "Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18345::RULES.keywords, deck_limit: authored::card_18345::RULES.deck_limit }, effect: authored::card_18345::RULES.checked_effect(), triggers: authored::card_18345::RULES.triggers, activated: authored::card_18345::RULES.activated, enters: authored::card_18345::RULES.enters, entry: authored::card_18345::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18345::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Howlpack Resurgence", oracle_id: Some("614c3f71-e231-4c12-9e6b-cb8ea1d100bf"), mana_cost: "{2}{G}", type_line: "Enchantment", oracle_keywords: &["Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18346::RULES.keywords, deck_limit: authored::card_18346::RULES.deck_limit }, effect: authored::card_18346::RULES.checked_effect(), triggers: authored::card_18346::RULES.triggers, activated: authored::card_18346::RULES.activated, enters: authored::card_18346::RULES.enters, entry: authored::card_18346::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_18346::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Inexorable Blob", oracle_id: Some("bddf0772-503c-42f1-bb86-1dfeeedf4a7e"), mana_cost: "{2}{G}", type_line: "Creature — Ooze", oracle_keywords: &["Delirium"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18347::RULES.keywords, deck_limit: authored::card_18347::RULES.deck_limit }, effect: authored::card_18347::RULES.checked_effect(), triggers: authored::card_18347::RULES.triggers, activated: authored::card_18347::RULES.activated, enters: authored::card_18347::RULES.enters, entry: authored::card_18347::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_18347::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lambholt Pacifist", oracle_id: Some("e7d6ef32-616f-4c21-bcdd-467ce8296c31"), mana_cost: "{1}{G}", type_line: "Creature — Human Shaman Werewolf", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18348::RULES.keywords, deck_limit: authored::card_18348::RULES.deck_limit }, effect: authored::card_18348::RULES.checked_effect(), triggers: authored::card_18348::RULES.triggers, activated: authored::card_18348::RULES.activated, enters: authored::card_18348::RULES.enters, entry: authored::card_18348::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_18348::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lambholt Butcher", oracle_id: None, mana_cost: "", type_line: "Creature — Werewolf", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18349::RULES.keywords, deck_limit: authored::card_18349::RULES.deck_limit }, effect: authored::card_18349::RULES.checked_effect(), triggers: authored::card_18349::RULES.triggers, activated: authored::card_18349::RULES.activated, enters: authored::card_18349::RULES.enters, entry: authored::card_18349::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18349::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Moonlight Hunt", oracle_id: Some("f38a6cb4-79dd-4c12-9896-8c6655e275f8"), mana_cost: "{1}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18350::RULES.keywords, deck_limit: authored::card_18350::RULES.deck_limit }, effect: authored::card_18350::RULES.checked_effect(), triggers: authored::card_18350::RULES.triggers, activated: authored::card_18350::RULES.activated, enters: authored::card_18350::RULES.enters, entry: authored::card_18350::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_18350::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nahiri, the Harbinger", oracle_id: Some("d492eb9a-1f3b-4bf2-9a5d-0f4a4433f33f"), mana_cost: "{2}{R}{W}", type_line: "Legendary Planeswalker — Nahiri", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18351::RULES.keywords, deck_limit: authored::card_18351::RULES.deck_limit }, effect: authored::card_18351::RULES.checked_effect(), triggers: authored::card_18351::RULES.triggers, activated: authored::card_18351::RULES.activated, enters: authored::card_18351::RULES.enters, entry: authored::card_18351::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_18351::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Obsessive Skinner", oracle_id: Some("e7e59437-cdd0-476a-b1ec-231be4139d31"), mana_cost: "{1}{G}", type_line: "Creature — Human Rogue", oracle_keywords: &["Delirium"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18352::RULES.keywords, deck_limit: authored::card_18352::RULES.deck_limit }, effect: authored::card_18352::RULES.checked_effect(), triggers: authored::card_18352::RULES.triggers, activated: authored::card_18352::RULES.activated, enters: authored::card_18352::RULES.enters, entry: authored::card_18352::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_18352::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pack Guardian", oracle_id: Some("61ad6bd2-c079-44e7-a1d9-8089f086ec69"), mana_cost: "{2}{G}{G}", type_line: "Creature — Wolf Spirit", oracle_keywords: &["Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18353::RULES.keywords, deck_limit: authored::card_18353::RULES.deck_limit }, effect: authored::card_18353::RULES.checked_effect(), triggers: authored::card_18353::RULES.triggers, activated: authored::card_18353::RULES.activated, enters: authored::card_18353::RULES.enters, entry: authored::card_18353::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 2 }, rules: &authored::card_18353::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Prized Amalgam", oracle_id: Some("8499b3ec-9a61-47a4-a880-e8230b41c81b"), mana_cost: "{1}{U}{B}", type_line: "Creature — Zombie", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18354::RULES.keywords, deck_limit: authored::card_18354::RULES.deck_limit }, effect: authored::card_18354::RULES.checked_effect(), triggers: authored::card_18354::RULES.triggers, activated: authored::card_18354::RULES.activated, enters: authored::card_18354::RULES.enters, entry: authored::card_18354::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_18354::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sage of Ancient Lore", oracle_id: Some("a46454ad-d912-42f7-b228-492796161d82"), mana_cost: "{4}{G}", type_line: "Creature — Human Shaman Werewolf", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18355::RULES.keywords, deck_limit: authored::card_18355::RULES.deck_limit }, effect: authored::card_18355::RULES.checked_effect(), triggers: authored::card_18355::RULES.triggers, activated: authored::card_18355::RULES.activated, enters: authored::card_18355::RULES.enters, entry: authored::card_18355::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_18355::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Werewolf of Ancient Hunger", oracle_id: None, mana_cost: "", type_line: "Creature — Werewolf", oracle_keywords: &["Vigilance", "Transform", "Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18356::RULES.keywords, deck_limit: authored::card_18356::RULES.deck_limit }, effect: authored::card_18356::RULES.checked_effect(), triggers: authored::card_18356::RULES.triggers, activated: authored::card_18356::RULES.activated, enters: authored::card_18356::RULES.enters, entry: authored::card_18356::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18356::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Seasons Past", oracle_id: Some("c46738a4-e0d4-41dc-a20d-4800f00cea62"), mana_cost: "{4}{G}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18357::RULES.keywords, deck_limit: authored::card_18357::RULES.deck_limit }, effect: authored::card_18357::RULES.checked_effect(), triggers: authored::card_18357::RULES.triggers, activated: authored::card_18357::RULES.activated, enters: authored::card_18357::RULES.enters, entry: authored::card_18357::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 4 }, rules: &authored::card_18357::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Second Harvest", oracle_id: Some("61a6341e-0d36-44b6-8026-9c87c8ef61cb"), mana_cost: "{2}{G}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18358::RULES.keywords, deck_limit: authored::card_18358::RULES.deck_limit }, effect: authored::card_18358::RULES.checked_effect(), triggers: authored::card_18358::RULES.triggers, activated: authored::card_18358::RULES.activated, enters: authored::card_18358::RULES.enters, entry: authored::card_18358::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 2 }, rules: &authored::card_18358::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sigarda, Heron's Grace", oracle_id: Some("79b56cf8-d573-40cf-b797-6b4eef2bed23"), mana_cost: "{3}{G}{W}", type_line: "Legendary Creature — Angel", oracle_keywords: &["Flying"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18359::RULES.keywords, deck_limit: authored::card_18359::RULES.deck_limit }, effect: authored::card_18359::RULES.checked_effect(), triggers: authored::card_18359::RULES.triggers, activated: authored::card_18359::RULES.activated, enters: authored::card_18359::RULES.enters, entry: authored::card_18359::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_18359::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Silverfur Partisan", oracle_id: Some("dfeb239b-8904-4ef0-9a91-edc901b0c49a"), mana_cost: "{2}{G}", type_line: "Creature — Wolf Warrior", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18360::RULES.keywords, deck_limit: authored::card_18360::RULES.deck_limit }, effect: authored::card_18360::RULES.checked_effect(), triggers: authored::card_18360::RULES.triggers, activated: authored::card_18360::RULES.activated, enters: authored::card_18360::RULES.enters, entry: authored::card_18360::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_18360::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Solitary Hunter", oracle_id: Some("c99834dc-755f-407c-ad0e-550f8ae12198"), mana_cost: "{3}{G}", type_line: "Creature — Human Warrior Werewolf", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18361::RULES.keywords, deck_limit: authored::card_18361::RULES.deck_limit }, effect: authored::card_18361::RULES.checked_effect(), triggers: authored::card_18361::RULES.triggers, activated: authored::card_18361::RULES.activated, enters: authored::card_18361::RULES.enters, entry: authored::card_18361::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_18361::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "One of the Pack", oracle_id: None, mana_cost: "", type_line: "Creature — Werewolf", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18362::RULES.keywords, deck_limit: authored::card_18362::RULES.deck_limit }, effect: authored::card_18362::RULES.checked_effect(), triggers: authored::card_18362::RULES.triggers, activated: authored::card_18362::RULES.activated, enters: authored::card_18362::RULES.enters, entry: authored::card_18362::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_18362::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sorin, Grim Nemesis", oracle_id: Some("0a01dd05-e289-489f-b3ad-88e15e157bd0"), mana_cost: "{4}{W}{B}", type_line: "Legendary Planeswalker — Sorin", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18363::RULES.keywords, deck_limit: authored::card_18363::RULES.deck_limit }, effect: authored::card_18363::RULES.checked_effect(), triggers: authored::card_18363::RULES.triggers, activated: authored::card_18363::RULES.activated, enters: authored::card_18363::RULES.enters, entry: authored::card_18363::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_18363::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Soul Swallower", oracle_id: Some("6cc99047-91dc-4ef2-99f3-65932b82ca31"), mana_cost: "{2}{G}{G}", type_line: "Creature — Wurm", oracle_keywords: &["Delirium", "Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18364::RULES.keywords, deck_limit: authored::card_18364::RULES.deck_limit }, effect: authored::card_18364::RULES.checked_effect(), triggers: authored::card_18364::RULES.triggers, activated: authored::card_18364::RULES.activated, enters: authored::card_18364::RULES.enters, entry: authored::card_18364::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 2 }, rules: &authored::card_18364::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Gitrog Monster", oracle_id: Some("a5e54d2b-aad8-4ddd-af4b-13668913762b"), mana_cost: "{3}{B}{G}", type_line: "Legendary Creature — Frog Horror", oracle_keywords: &["Deathtouch"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_18365::RULES.keywords, deck_limit: authored::card_18365::RULES.deck_limit }, effect: authored::card_18365::RULES.checked_effect(), triggers: authored::card_18365::RULES.triggers, activated: authored::card_18365::RULES.activated, enters: authored::card_18365::RULES.enters, entry: authored::card_18365::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 3 }, rules: &authored::card_18365::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tireless Tracker", oracle_id: Some("e6555cca-e608-4c87-b835-9cd47fd1f543"), mana_cost: "{2}{G}", type_line: "Creature — Human Scout", oracle_keywords: &["Investigate", "Landfall"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18366::RULES.keywords, deck_limit: authored::card_18366::RULES.deck_limit }, effect: authored::card_18366::RULES.checked_effect(), triggers: authored::card_18366::RULES.triggers, activated: authored::card_18366::RULES.activated, enters: authored::card_18366::RULES.enters, entry: authored::card_18366::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_18366::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Traverse the Ulvenwald", oracle_id: Some("c9dd2bf5-32e0-47f7-9a49-501c262d745b"), mana_cost: "{G}", type_line: "Sorcery", oracle_keywords: &["Delirium"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18367::RULES.keywords, deck_limit: authored::card_18367::RULES.deck_limit }, effect: authored::card_18367::RULES.checked_effect(), triggers: authored::card_18367::RULES.triggers, activated: authored::card_18367::RULES.activated, enters: authored::card_18367::RULES.enters, entry: authored::card_18367::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_18367::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ulvenwald Hydra", oracle_id: Some("40b85f70-78b6-427a-9fb9-c3a72b8528ed"), mana_cost: "{4}{G}{G}", type_line: "Creature — Hydra", oracle_keywords: &["Reach"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18368::RULES.keywords, deck_limit: authored::card_18368::RULES.deck_limit }, effect: authored::card_18368::RULES.checked_effect(), triggers: authored::card_18368::RULES.triggers, activated: authored::card_18368::RULES.activated, enters: authored::card_18368::RULES.enters, entry: authored::card_18368::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 4 }, rules: &authored::card_18368::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ulvenwald Mysteries", oracle_id: Some("6588ea9a-658f-40d9-a64b-3a418ab81183"), mana_cost: "{2}{G}", type_line: "Enchantment", oracle_keywords: &["Investigate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18369::RULES.keywords, deck_limit: authored::card_18369::RULES.deck_limit }, effect: authored::card_18369::RULES.checked_effect(), triggers: authored::card_18369::RULES.triggers, activated: authored::card_18369::RULES.activated, enters: authored::card_18369::RULES.enters, entry: authored::card_18369::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_18369::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Veteran Cathar", oracle_id: Some("1eb89059-b691-431d-bcda-ab8aa14c67c8"), mana_cost: "{1}{G}", type_line: "Creature — Human Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18370::RULES.keywords, deck_limit: authored::card_18370::RULES.deck_limit }, effect: authored::card_18370::RULES.checked_effect(), triggers: authored::card_18370::RULES.triggers, activated: authored::card_18370::RULES.activated, enters: authored::card_18370::RULES.enters, entry: authored::card_18370::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_18370::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Weirding Wood", oracle_id: Some("9ce5cc2f-e223-4c3b-adc1-c0109fd31762"), mana_cost: "{2}{G}", type_line: "Enchantment — Aura", oracle_keywords: &["Investigate", "Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_18371::RULES.keywords, deck_limit: authored::card_18371::RULES.deck_limit }, effect: authored::card_18371::RULES.checked_effect(), triggers: authored::card_18371::RULES.triggers, activated: authored::card_18371::RULES.activated, enters: authored::card_18371::RULES.enters, entry: authored::card_18371::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_18371::RULES },
];
}
pub use cards::ENTRIES;
