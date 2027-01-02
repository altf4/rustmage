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
pub(super) mod card_19960 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/advent_of_the_wurm.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19961 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/aetherling.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19962 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/alive_well.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_faces, Some([left, right]) if left.index() == 19963 && right.index() == 19964), "split faces differ from provenance");
}
pub(super) mod card_19963 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/alive.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 19962), "split face parent differs from provenance");
}
pub(super) mod card_19964 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/well.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 19962), "split face parent differs from provenance");
}
pub(super) mod card_19965 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/armed_dangerous.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_faces, Some([left, right]) if left.index() == 19966 && right.index() == 19967), "split faces differ from provenance");
}
pub(super) mod card_19966 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/armed.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 19965), "split face parent differs from provenance");
}
pub(super) mod card_19967 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/dangerous.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 19965), "split face parent differs from provenance");
}
pub(super) mod card_19968 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/ascended_lawmage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19969 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/battering_krasis.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19970 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/beck_call.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_faces, Some([left, right]) if left.index() == 19971 && right.index() == 19972), "split faces differ from provenance");
}
pub(super) mod card_19971 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/beck.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 19970), "split face parent differs from provenance");
}
pub(super) mod card_19972 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/call.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 19970), "split face parent differs from provenance");
}
pub(super) mod card_19973 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/blast_of_genius.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19974 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/blaze_commando.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19975 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/blood_baron_of_vizkopa.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19976 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/blood_scrivener.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19977 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/boros_battleshaper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19978 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/breaking_entering.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_faces, Some([left, right]) if left.index() == 19979 && right.index() == 19980), "split faces differ from provenance");
}
pub(super) mod card_19979 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/breaking.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 19978), "split face parent differs from provenance");
}
pub(super) mod card_19980 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/entering.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 19978), "split face parent differs from provenance");
}
pub(super) mod card_19981 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/bred_for_the_hunt.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19982 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/bronzebeak_moa.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19983 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/carnage_gladiator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19984 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/catch_release.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_faces, Some([left, right]) if left.index() == 19985 && right.index() == 19986), "split faces differ from provenance");
}
pub(super) mod card_19985 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/catch.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 19984), "split face parent differs from provenance");
}
pub(super) mod card_19986 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/release.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 19984), "split face parent differs from provenance");
}
pub(super) mod card_19987 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/council_of_the_absolute.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19988 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/crypt_incursion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19989 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/deadbridge_chant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19990 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/debt_to_the_deathless.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19991 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/down_dirty.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_faces, Some([left, right]) if left.index() == 19992 && right.index() == 19993), "split faces differ from provenance");
}
pub(super) mod card_19992 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/down.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 19991), "split face parent differs from provenance");
}
pub(super) mod card_19993 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/dirty.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 19991), "split face parent differs from provenance");
}
pub(super) mod card_19994 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/dragonshift.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19995 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/emmara_tandris.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19996 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/exava_rakdos_blood_witch.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19997 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/far_away.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_faces, Some([left, right]) if left.index() == 19998 && right.index() == 19999), "split faces differ from provenance");
}
pub(super) mod card_19998 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/far.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 19997), "split face parent differs from provenance");
}
pub(super) mod card_19999 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/away.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 19997), "split face parent differs from provenance");
}
pub(super) mod card_20000 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/feral_animist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20001 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/flesh_blood.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_faces, Some([left, right]) if left.index() == 20002 && right.index() == 20003), "split faces differ from provenance");
}
pub(super) mod card_20002 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/flesh.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 20001), "split face parent differs from provenance");
}
pub(super) mod card_20003 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/blood.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 20001), "split face parent differs from provenance");
}
pub(super) mod card_20004 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/fluxcharger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20005 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/gaze_of_granite.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20006 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/give_take.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_faces, Some([left, right]) if left.index() == 20007 && right.index() == 20008), "split faces differ from provenance");
}
pub(super) mod card_20007 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/give.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 20006), "split face parent differs from provenance");
}
pub(super) mod card_20008 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/take.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 20006), "split face parent differs from provenance");
}
pub(super) mod card_20009 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/gleam_of_battle.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20010 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/goblin_test_pilot.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20011 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/gruul_war_chant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20012 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/haunter_of_nightveil.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20013 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/hidden_strings.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20014 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/hired_torturer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20015 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/jelenn_sphinx.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20016 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/korozda_gorgon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20017 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/krasis_incubation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20018 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/lavinia_of_the_tenth.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20019 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/legion_s_initiative.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20020 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/lyev_decree.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20021 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/master_of_cruelties.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20022 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/maw_of_the_obzedat.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20023 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/melek_izzet_paragon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20024 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/mending_touch.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20025 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/mirko_vosk_mind_drinker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20026 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/morgue_burst.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20027 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/notion_thief.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20028 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/obzedat_s_aid.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20029 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/plasm_capture.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20030 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/pontiff_of_blight.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20031 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/possibility_storm.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20032 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/profit_loss.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_faces, Some([left, right]) if left.index() == 20033 && right.index() == 20034), "split faces differ from provenance");
}
pub(super) mod card_20033 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/profit.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 20032), "split face parent differs from provenance");
}
pub(super) mod card_20034 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/loss.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 20032), "split face parent differs from provenance");
}
pub(super) mod card_20035 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/progenitor_mimic.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20036 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/protect_serve.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_faces, Some([left, right]) if left.index() == 20037 && right.index() == 20038), "split faces differ from provenance");
}
pub(super) mod card_20037 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/protect.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 20036), "split face parent differs from provenance");
}
pub(super) mod card_20038 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/serve.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 20036), "split face parent differs from provenance");
}
pub(super) mod card_20039 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/putrefy.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20040 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/pyrewild_shaman.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20041 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/rakdos_drake.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20042 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/ral_zarek.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20043 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/ready_willing.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_faces, Some([left, right]) if left.index() == 20044 && right.index() == 20045), "split faces differ from provenance");
}
pub(super) mod card_20044 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/ready.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 20043), "split face parent differs from provenance");
}
pub(super) mod card_20045 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/willing.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 20043), "split face parent differs from provenance");
}
pub(super) mod card_20046 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/reap_intellect.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20047 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/render_silent.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20048 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/renegade_krasis.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20049 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/renounce_the_guilds.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20050 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/restore_the_peace.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20051 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/rot_farm_skeleton.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20052 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/rubblebelt_maaka.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20053 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/ruric_thar_the_unbowed.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20054 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/savageborn_hydra.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20055 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/scab_clan_giant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20056 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/scion_of_vitu_ghazi.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20057 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/showstopper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20058 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/sin_collector.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20059 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/sinister_possession.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20060 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/sire_of_insanity.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20061 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/skylasher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20062 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/species_gorger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20063 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/tajic_blade_of_the_legion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20064 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/teysa_envoy_of_ghosts.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20065 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/thrashing_mossdog.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20066 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/toil_trouble.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_faces, Some([left, right]) if left.index() == 20067 && right.index() == 20068), "split faces differ from provenance");
}
pub(super) mod card_20067 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/toil.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 20066), "split face parent differs from provenance");
}
pub(super) mod card_20068 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/trouble.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 20066), "split face parent differs from provenance");
}
pub(super) mod card_20069 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/trait_doctoring.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20070 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/trostani_s_summoner.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20071 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/turn_burn.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_faces, Some([left, right]) if left.index() == 20072 && right.index() == 20073), "split faces differ from provenance");
}
pub(super) mod card_20072 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/turn.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 20071), "split face parent differs from provenance");
}
pub(super) mod card_20073 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/burn.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 20071), "split face parent differs from provenance");
}
pub(super) mod card_20074 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/varolz_the_scar_striped.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20075 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/voice_of_resurgence.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20076 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/vorel_of_the_hull_clade.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20077 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/wake_the_reflections.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20078 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/warleader_s_helix.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20079 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/warped_physique.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20080 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/weapon_surge.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20081 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/wear_tear.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_faces, Some([left, right]) if left.index() == 20082 && right.index() == 20083), "split faces differ from provenance");
}
pub(super) mod card_20082 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/wear.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 20081), "split face parent differs from provenance");
}
pub(super) mod card_20083 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/tear.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == 20081), "split face parent differs from provenance");
}
pub(super) mod card_20084 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/woodlot_crawler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20085 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/zhur_taa_ancient.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20086 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/zhur_taa_druid.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20087 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/token_wurm.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20088 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/token_soldier.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20089 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/token_rhino.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_20090 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/dgm/token_elemental.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
}
#[rustfmt::skip]
pub static ENTRIES: [CatalogueEntry; 131] = [
CatalogueEntry { definition: Definition { info: CardInfo { name: "Advent of the Wurm", oracle_id: Some("eb62aa4b-c11b-4195-ae85-cff8f78ce17b"), mana_cost: "{1}{G}{G}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19960::RULES.keywords, deck_limit: authored::card_19960::RULES.deck_limit }, effect: authored::card_19960::RULES.checked_effect(), triggers: authored::card_19960::RULES.triggers, activated: authored::card_19960::RULES.activated, enters: authored::card_19960::RULES.enters, entry: authored::card_19960::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 2, 0], generic: 1 }, rules: &authored::card_19960::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aetherling", oracle_id: Some("b980bf11-9e12-4ee9-83c1-45706d9ae344"), mana_cost: "{4}{U}{U}", type_line: "Creature — Shapeshifter", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19961::RULES.keywords, deck_limit: authored::card_19961::RULES.deck_limit }, effect: authored::card_19961::RULES.checked_effect(), triggers: authored::card_19961::RULES.triggers, activated: authored::card_19961::RULES.activated, enters: authored::card_19961::RULES.enters, entry: authored::card_19961::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_19961::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Alive // Well", oracle_id: Some("57ad3c3a-6ac7-4a35-bc07-00f6ea0988c5"), mana_cost: "{3}{G} // {W}", type_line: "Sorcery // Sorcery", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19962::RULES.keywords, deck_limit: authored::card_19962::RULES.deck_limit }, effect: authored::card_19962::RULES.checked_effect(), triggers: authored::card_19962::RULES.triggers, activated: authored::card_19962::RULES.activated, enters: authored::card_19962::RULES.enters, entry: authored::card_19962::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_19962::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Alive", oracle_id: Some("57ad3c3a-6ac7-4a35-bc07-00f6ea0988c5"), mana_cost: "{3}{G}", type_line: "Sorcery", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19963::RULES.keywords, deck_limit: authored::card_19963::RULES.deck_limit }, effect: authored::card_19963::RULES.checked_effect(), triggers: authored::card_19963::RULES.triggers, activated: authored::card_19963::RULES.activated, enters: authored::card_19963::RULES.enters, entry: authored::card_19963::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_19963::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Well", oracle_id: Some("57ad3c3a-6ac7-4a35-bc07-00f6ea0988c5"), mana_cost: "{W}", type_line: "Sorcery", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19964::RULES.keywords, deck_limit: authored::card_19964::RULES.deck_limit }, effect: authored::card_19964::RULES.checked_effect(), triggers: authored::card_19964::RULES.triggers, activated: authored::card_19964::RULES.activated, enters: authored::card_19964::RULES.enters, entry: authored::card_19964::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_19964::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Armed // Dangerous", oracle_id: Some("a0593a5b-6f76-4eb3-a1b1-9794d2d36c92"), mana_cost: "{1}{R} // {3}{G}", type_line: "Sorcery // Sorcery", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19965::RULES.keywords, deck_limit: authored::card_19965::RULES.deck_limit }, effect: authored::card_19965::RULES.checked_effect(), triggers: authored::card_19965::RULES.triggers, activated: authored::card_19965::RULES.activated, enters: authored::card_19965::RULES.enters, entry: authored::card_19965::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_19965::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Armed", oracle_id: Some("a0593a5b-6f76-4eb3-a1b1-9794d2d36c92"), mana_cost: "{1}{R}", type_line: "Sorcery", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19966::RULES.keywords, deck_limit: authored::card_19966::RULES.deck_limit }, effect: authored::card_19966::RULES.checked_effect(), triggers: authored::card_19966::RULES.triggers, activated: authored::card_19966::RULES.activated, enters: authored::card_19966::RULES.enters, entry: authored::card_19966::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_19966::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dangerous", oracle_id: Some("a0593a5b-6f76-4eb3-a1b1-9794d2d36c92"), mana_cost: "{3}{G}", type_line: "Sorcery", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19967::RULES.keywords, deck_limit: authored::card_19967::RULES.deck_limit }, effect: authored::card_19967::RULES.checked_effect(), triggers: authored::card_19967::RULES.triggers, activated: authored::card_19967::RULES.activated, enters: authored::card_19967::RULES.enters, entry: authored::card_19967::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_19967::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ascended Lawmage", oracle_id: Some("4317f4f1-d339-4940-b46e-659641035595"), mana_cost: "{2}{W}{U}", type_line: "Creature — Vedalken Wizard", oracle_keywords: &["Flying", "Hexproof"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19968::RULES.keywords, deck_limit: authored::card_19968::RULES.deck_limit }, effect: authored::card_19968::RULES.checked_effect(), triggers: authored::card_19968::RULES.triggers, activated: authored::card_19968::RULES.activated, enters: authored::card_19968::RULES.enters, entry: authored::card_19968::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_19968::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Battering Krasis", oracle_id: Some("3d0c1301-4fa7-4245-a13f-f613188eb638"), mana_cost: "{2}{G}", type_line: "Creature — Shark Beast", oracle_keywords: &["Evolve", "Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19969::RULES.keywords, deck_limit: authored::card_19969::RULES.deck_limit }, effect: authored::card_19969::RULES.checked_effect(), triggers: authored::card_19969::RULES.triggers, activated: authored::card_19969::RULES.activated, enters: authored::card_19969::RULES.enters, entry: authored::card_19969::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_19969::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Beck // Call", oracle_id: Some("5b8472c8-a7e7-46f2-aecf-e954082a5ef5"), mana_cost: "{G}{U} // {4}{W}{U}", type_line: "Sorcery // Sorcery", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19970::RULES.keywords, deck_limit: authored::card_19970::RULES.deck_limit }, effect: authored::card_19970::RULES.checked_effect(), triggers: authored::card_19970::RULES.triggers, activated: authored::card_19970::RULES.activated, enters: authored::card_19970::RULES.enters, entry: authored::card_19970::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_19970::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Beck", oracle_id: Some("5b8472c8-a7e7-46f2-aecf-e954082a5ef5"), mana_cost: "{G}{U}", type_line: "Sorcery", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19971::RULES.keywords, deck_limit: authored::card_19971::RULES.deck_limit }, effect: authored::card_19971::RULES.checked_effect(), triggers: authored::card_19971::RULES.triggers, activated: authored::card_19971::RULES.activated, enters: authored::card_19971::RULES.enters, entry: authored::card_19971::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_19971::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Call", oracle_id: Some("5b8472c8-a7e7-46f2-aecf-e954082a5ef5"), mana_cost: "{4}{W}{U}", type_line: "Sorcery", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19972::RULES.keywords, deck_limit: authored::card_19972::RULES.deck_limit }, effect: authored::card_19972::RULES.checked_effect(), triggers: authored::card_19972::RULES.triggers, activated: authored::card_19972::RULES.activated, enters: authored::card_19972::RULES.enters, entry: authored::card_19972::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_19972::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Blast of Genius", oracle_id: Some("cfe82e0f-7ac0-4de3-b1b3-a2d519b00bbd"), mana_cost: "{4}{U}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19973::RULES.keywords, deck_limit: authored::card_19973::RULES.deck_limit }, effect: authored::card_19973::RULES.checked_effect(), triggers: authored::card_19973::RULES.triggers, activated: authored::card_19973::RULES.activated, enters: authored::card_19973::RULES.enters, entry: authored::card_19973::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 4 }, rules: &authored::card_19973::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Blaze Commando", oracle_id: Some("92e2f982-f8b9-4c3b-ab50-14c025370e5c"), mana_cost: "{3}{R}{W}", type_line: "Creature — Minotaur Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19974::RULES.keywords, deck_limit: authored::card_19974::RULES.deck_limit }, effect: authored::card_19974::RULES.checked_effect(), triggers: authored::card_19974::RULES.triggers, activated: authored::card_19974::RULES.activated, enters: authored::card_19974::RULES.enters, entry: authored::card_19974::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_19974::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Blood Baron of Vizkopa", oracle_id: Some("326adf88-3f6d-4bc2-aafa-dd55c6c95784"), mana_cost: "{3}{W}{B}", type_line: "Creature — Vampire", oracle_keywords: &["Lifelink", "Protection"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19975::RULES.keywords, deck_limit: authored::card_19975::RULES.deck_limit }, effect: authored::card_19975::RULES.checked_effect(), triggers: authored::card_19975::RULES.triggers, activated: authored::card_19975::RULES.activated, enters: authored::card_19975::RULES.enters, entry: authored::card_19975::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_19975::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Blood Scrivener", oracle_id: Some("af66da4b-2f36-4dd2-a5c6-18e6023c5aba"), mana_cost: "{1}{B}", type_line: "Creature — Zombie Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19976::RULES.keywords, deck_limit: authored::card_19976::RULES.deck_limit }, effect: authored::card_19976::RULES.checked_effect(), triggers: authored::card_19976::RULES.triggers, activated: authored::card_19976::RULES.activated, enters: authored::card_19976::RULES.enters, entry: authored::card_19976::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_19976::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Boros Battleshaper", oracle_id: Some("cf5bf1ef-e40b-4fb5-8148-d4ca7a307501"), mana_cost: "{5}{R}{W}", type_line: "Creature — Minotaur Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19977::RULES.keywords, deck_limit: authored::card_19977::RULES.deck_limit }, effect: authored::card_19977::RULES.checked_effect(), triggers: authored::card_19977::RULES.triggers, activated: authored::card_19977::RULES.activated, enters: authored::card_19977::RULES.enters, entry: authored::card_19977::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 5 }, rules: &authored::card_19977::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Breaking // Entering", oracle_id: Some("043370fd-9cfe-47ce-8019-e915cee1ae95"), mana_cost: "{U}{B} // {4}{B}{R}", type_line: "Sorcery // Sorcery", oracle_keywords: &["Mill", "Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19978::RULES.keywords, deck_limit: authored::card_19978::RULES.deck_limit }, effect: authored::card_19978::RULES.checked_effect(), triggers: authored::card_19978::RULES.triggers, activated: authored::card_19978::RULES.activated, enters: authored::card_19978::RULES.enters, entry: authored::card_19978::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_19978::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Breaking", oracle_id: Some("043370fd-9cfe-47ce-8019-e915cee1ae95"), mana_cost: "{U}{B}", type_line: "Sorcery", oracle_keywords: &["Mill", "Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19979::RULES.keywords, deck_limit: authored::card_19979::RULES.deck_limit }, effect: authored::card_19979::RULES.checked_effect(), triggers: authored::card_19979::RULES.triggers, activated: authored::card_19979::RULES.activated, enters: authored::card_19979::RULES.enters, entry: authored::card_19979::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_19979::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Entering", oracle_id: Some("043370fd-9cfe-47ce-8019-e915cee1ae95"), mana_cost: "{4}{B}{R}", type_line: "Sorcery", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19980::RULES.keywords, deck_limit: authored::card_19980::RULES.deck_limit }, effect: authored::card_19980::RULES.checked_effect(), triggers: authored::card_19980::RULES.triggers, activated: authored::card_19980::RULES.activated, enters: authored::card_19980::RULES.enters, entry: authored::card_19980::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 4 }, rules: &authored::card_19980::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bred for the Hunt", oracle_id: Some("fc7cda6f-7e5e-4a56-8d67-ffdea7edf269"), mana_cost: "{1}{G}{U}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19981::RULES.keywords, deck_limit: authored::card_19981::RULES.deck_limit }, effect: authored::card_19981::RULES.checked_effect(), triggers: authored::card_19981::RULES.triggers, activated: authored::card_19981::RULES.activated, enters: authored::card_19981::RULES.enters, entry: authored::card_19981::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_19981::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bronzebeak Moa", oracle_id: Some("16f03175-9c57-4058-9c9d-9c4936e4c324"), mana_cost: "{2}{G}{W}", type_line: "Creature — Bird", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19982::RULES.keywords, deck_limit: authored::card_19982::RULES.deck_limit }, effect: authored::card_19982::RULES.checked_effect(), triggers: authored::card_19982::RULES.triggers, activated: authored::card_19982::RULES.activated, enters: authored::card_19982::RULES.enters, entry: authored::card_19982::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_19982::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Carnage Gladiator", oracle_id: Some("7d8e20e5-6456-43f5-9188-263b54c0a923"), mana_cost: "{2}{B}{R}", type_line: "Creature — Skeleton Warrior", oracle_keywords: &["Regenerate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19983::RULES.keywords, deck_limit: authored::card_19983::RULES.deck_limit }, effect: authored::card_19983::RULES.checked_effect(), triggers: authored::card_19983::RULES.triggers, activated: authored::card_19983::RULES.activated, enters: authored::card_19983::RULES.enters, entry: authored::card_19983::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 2 }, rules: &authored::card_19983::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Catch // Release", oracle_id: Some("a7df5dc0-2564-4288-bc53-59affd896f79"), mana_cost: "{1}{U}{R} // {4}{R}{W}", type_line: "Sorcery // Sorcery", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19984::RULES.keywords, deck_limit: authored::card_19984::RULES.deck_limit }, effect: authored::card_19984::RULES.checked_effect(), triggers: authored::card_19984::RULES.triggers, activated: authored::card_19984::RULES.activated, enters: authored::card_19984::RULES.enters, entry: authored::card_19984::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_19984::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Catch", oracle_id: Some("a7df5dc0-2564-4288-bc53-59affd896f79"), mana_cost: "{1}{U}{R}", type_line: "Sorcery", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19985::RULES.keywords, deck_limit: authored::card_19985::RULES.deck_limit }, effect: authored::card_19985::RULES.checked_effect(), triggers: authored::card_19985::RULES.triggers, activated: authored::card_19985::RULES.activated, enters: authored::card_19985::RULES.enters, entry: authored::card_19985::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_19985::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Release", oracle_id: Some("a7df5dc0-2564-4288-bc53-59affd896f79"), mana_cost: "{4}{R}{W}", type_line: "Sorcery", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19986::RULES.keywords, deck_limit: authored::card_19986::RULES.deck_limit }, effect: authored::card_19986::RULES.checked_effect(), triggers: authored::card_19986::RULES.triggers, activated: authored::card_19986::RULES.activated, enters: authored::card_19986::RULES.enters, entry: authored::card_19986::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 4 }, rules: &authored::card_19986::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Council of the Absolute", oracle_id: Some("464d5db8-5da1-4ced-aebf-33b3b6cb5bb2"), mana_cost: "{2}{W}{U}", type_line: "Creature — Human Advisor", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19987::RULES.keywords, deck_limit: authored::card_19987::RULES.deck_limit }, effect: authored::card_19987::RULES.checked_effect(), triggers: authored::card_19987::RULES.triggers, activated: authored::card_19987::RULES.activated, enters: authored::card_19987::RULES.enters, entry: authored::card_19987::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_19987::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Crypt Incursion", oracle_id: Some("ce00e0d0-c6f4-4fe8-97c3-7279b06d8fdb"), mana_cost: "{2}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19988::RULES.keywords, deck_limit: authored::card_19988::RULES.deck_limit }, effect: authored::card_19988::RULES.checked_effect(), triggers: authored::card_19988::RULES.triggers, activated: authored::card_19988::RULES.activated, enters: authored::card_19988::RULES.enters, entry: authored::card_19988::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_19988::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deadbridge Chant", oracle_id: Some("506667b1-7922-4959-a5b3-0f8abe8c3615"), mana_cost: "{4}{B}{G}", type_line: "Enchantment", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19989::RULES.keywords, deck_limit: authored::card_19989::RULES.deck_limit }, effect: authored::card_19989::RULES.checked_effect(), triggers: authored::card_19989::RULES.triggers, activated: authored::card_19989::RULES.activated, enters: authored::card_19989::RULES.enters, entry: authored::card_19989::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 4 }, rules: &authored::card_19989::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Debt to the Deathless", oracle_id: Some("6130f22d-7901-4f9f-b777-27bb0dacc063"), mana_cost: "{X}{W}{W}{B}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19990::RULES.keywords, deck_limit: authored::card_19990::RULES.deck_limit }, effect: authored::card_19990::RULES.checked_effect(), triggers: authored::card_19990::RULES.triggers, activated: authored::card_19990::RULES.activated, enters: authored::card_19990::RULES.enters, entry: authored::card_19990::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [2, 0, 2, 0, 0, 0], generic: 0 }, rules: &authored::card_19990::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Down // Dirty", oracle_id: Some("eba21e3b-e2b2-4e0b-82e3-f0849943fd89"), mana_cost: "{3}{B} // {2}{G}", type_line: "Sorcery // Sorcery", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19991::RULES.keywords, deck_limit: authored::card_19991::RULES.deck_limit }, effect: authored::card_19991::RULES.checked_effect(), triggers: authored::card_19991::RULES.triggers, activated: authored::card_19991::RULES.activated, enters: authored::card_19991::RULES.enters, entry: authored::card_19991::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_19991::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Down", oracle_id: Some("eba21e3b-e2b2-4e0b-82e3-f0849943fd89"), mana_cost: "{3}{B}", type_line: "Sorcery", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19992::RULES.keywords, deck_limit: authored::card_19992::RULES.deck_limit }, effect: authored::card_19992::RULES.checked_effect(), triggers: authored::card_19992::RULES.triggers, activated: authored::card_19992::RULES.activated, enters: authored::card_19992::RULES.enters, entry: authored::card_19992::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_19992::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dirty", oracle_id: Some("eba21e3b-e2b2-4e0b-82e3-f0849943fd89"), mana_cost: "{2}{G}", type_line: "Sorcery", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19993::RULES.keywords, deck_limit: authored::card_19993::RULES.deck_limit }, effect: authored::card_19993::RULES.checked_effect(), triggers: authored::card_19993::RULES.triggers, activated: authored::card_19993::RULES.activated, enters: authored::card_19993::RULES.enters, entry: authored::card_19993::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_19993::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dragonshift", oracle_id: Some("b02d24fd-62b4-4f78-96af-57f88c98c5c8"), mana_cost: "{1}{U}{R}", type_line: "Instant", oracle_keywords: &["Overload"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19994::RULES.keywords, deck_limit: authored::card_19994::RULES.deck_limit }, effect: authored::card_19994::RULES.checked_effect(), triggers: authored::card_19994::RULES.triggers, activated: authored::card_19994::RULES.activated, enters: authored::card_19994::RULES.enters, entry: authored::card_19994::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_19994::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Emmara Tandris", oracle_id: Some("38a71429-e673-4de4-80a8-f59e5cf98acc"), mana_cost: "{5}{G}{W}", type_line: "Legendary Creature — Elf Shaman", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_19995::RULES.keywords, deck_limit: authored::card_19995::RULES.deck_limit }, effect: authored::card_19995::RULES.checked_effect(), triggers: authored::card_19995::RULES.triggers, activated: authored::card_19995::RULES.activated, enters: authored::card_19995::RULES.enters, entry: authored::card_19995::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 1, 0], generic: 5 }, rules: &authored::card_19995::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Exava, Rakdos Blood Witch", oracle_id: Some("524249cd-68d9-472a-89cd-5872641ca6de"), mana_cost: "{2}{B}{R}", type_line: "Legendary Creature — Human Cleric", oracle_keywords: &["First strike", "Haste", "Unleash"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_19996::RULES.keywords, deck_limit: authored::card_19996::RULES.deck_limit }, effect: authored::card_19996::RULES.checked_effect(), triggers: authored::card_19996::RULES.triggers, activated: authored::card_19996::RULES.activated, enters: authored::card_19996::RULES.enters, entry: authored::card_19996::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 2 }, rules: &authored::card_19996::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Far // Away", oracle_id: Some("e4b1ef6a-6f05-472e-aaed-1c24dd6605c7"), mana_cost: "{1}{U} // {2}{B}", type_line: "Instant // Instant", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19997::RULES.keywords, deck_limit: authored::card_19997::RULES.deck_limit }, effect: authored::card_19997::RULES.checked_effect(), triggers: authored::card_19997::RULES.triggers, activated: authored::card_19997::RULES.activated, enters: authored::card_19997::RULES.enters, entry: authored::card_19997::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_19997::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Far", oracle_id: Some("e4b1ef6a-6f05-472e-aaed-1c24dd6605c7"), mana_cost: "{1}{U}", type_line: "Instant", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19998::RULES.keywords, deck_limit: authored::card_19998::RULES.deck_limit }, effect: authored::card_19998::RULES.checked_effect(), triggers: authored::card_19998::RULES.triggers, activated: authored::card_19998::RULES.activated, enters: authored::card_19998::RULES.enters, entry: authored::card_19998::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_19998::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Away", oracle_id: Some("e4b1ef6a-6f05-472e-aaed-1c24dd6605c7"), mana_cost: "{2}{B}", type_line: "Instant", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19999::RULES.keywords, deck_limit: authored::card_19999::RULES.deck_limit }, effect: authored::card_19999::RULES.checked_effect(), triggers: authored::card_19999::RULES.triggers, activated: authored::card_19999::RULES.activated, enters: authored::card_19999::RULES.enters, entry: authored::card_19999::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_19999::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Feral Animist", oracle_id: Some("beebed34-3a9b-4b51-aacb-1e85d76cf326"), mana_cost: "{1}{R}{G}", type_line: "Creature — Goblin Shaman", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20000::RULES.keywords, deck_limit: authored::card_20000::RULES.deck_limit }, effect: authored::card_20000::RULES.checked_effect(), triggers: authored::card_20000::RULES.triggers, activated: authored::card_20000::RULES.activated, enters: authored::card_20000::RULES.enters, entry: authored::card_20000::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 1 }, rules: &authored::card_20000::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Flesh // Blood", oracle_id: Some("0741151a-fec0-4ed3-9295-0d0f56d24165"), mana_cost: "{3}{B}{G} // {R}{G}", type_line: "Sorcery // Sorcery", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20001::RULES.keywords, deck_limit: authored::card_20001::RULES.deck_limit }, effect: authored::card_20001::RULES.checked_effect(), triggers: authored::card_20001::RULES.triggers, activated: authored::card_20001::RULES.activated, enters: authored::card_20001::RULES.enters, entry: authored::card_20001::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_20001::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Flesh", oracle_id: Some("0741151a-fec0-4ed3-9295-0d0f56d24165"), mana_cost: "{3}{B}{G}", type_line: "Sorcery", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20002::RULES.keywords, deck_limit: authored::card_20002::RULES.deck_limit }, effect: authored::card_20002::RULES.checked_effect(), triggers: authored::card_20002::RULES.triggers, activated: authored::card_20002::RULES.activated, enters: authored::card_20002::RULES.enters, entry: authored::card_20002::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 3 }, rules: &authored::card_20002::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Blood", oracle_id: Some("0741151a-fec0-4ed3-9295-0d0f56d24165"), mana_cost: "{R}{G}", type_line: "Sorcery", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20003::RULES.keywords, deck_limit: authored::card_20003::RULES.deck_limit }, effect: authored::card_20003::RULES.checked_effect(), triggers: authored::card_20003::RULES.triggers, activated: authored::card_20003::RULES.activated, enters: authored::card_20003::RULES.enters, entry: authored::card_20003::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 0 }, rules: &authored::card_20003::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fluxcharger", oracle_id: Some("99bba323-b5a4-4ff3-8ad1-2a19ed119069"), mana_cost: "{2}{U}{R}", type_line: "Creature — Weird", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20004::RULES.keywords, deck_limit: authored::card_20004::RULES.deck_limit }, effect: authored::card_20004::RULES.checked_effect(), triggers: authored::card_20004::RULES.triggers, activated: authored::card_20004::RULES.activated, enters: authored::card_20004::RULES.enters, entry: authored::card_20004::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_20004::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gaze of Granite", oracle_id: Some("103d9ad0-d655-4bd5-a899-e9f8869e333d"), mana_cost: "{X}{B}{B}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20005::RULES.keywords, deck_limit: authored::card_20005::RULES.deck_limit }, effect: authored::card_20005::RULES.checked_effect(), triggers: authored::card_20005::RULES.triggers, activated: authored::card_20005::RULES.activated, enters: authored::card_20005::RULES.enters, entry: authored::card_20005::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 1, 0], generic: 0 }, rules: &authored::card_20005::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Give // Take", oracle_id: Some("67a82d5e-a9dc-4e8c-9d23-c6d6aa1e57d1"), mana_cost: "{2}{G} // {2}{U}", type_line: "Sorcery // Sorcery", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20006::RULES.keywords, deck_limit: authored::card_20006::RULES.deck_limit }, effect: authored::card_20006::RULES.checked_effect(), triggers: authored::card_20006::RULES.triggers, activated: authored::card_20006::RULES.activated, enters: authored::card_20006::RULES.enters, entry: authored::card_20006::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_20006::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Give", oracle_id: Some("67a82d5e-a9dc-4e8c-9d23-c6d6aa1e57d1"), mana_cost: "{2}{G}", type_line: "Sorcery", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20007::RULES.keywords, deck_limit: authored::card_20007::RULES.deck_limit }, effect: authored::card_20007::RULES.checked_effect(), triggers: authored::card_20007::RULES.triggers, activated: authored::card_20007::RULES.activated, enters: authored::card_20007::RULES.enters, entry: authored::card_20007::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_20007::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Take", oracle_id: Some("67a82d5e-a9dc-4e8c-9d23-c6d6aa1e57d1"), mana_cost: "{2}{U}", type_line: "Sorcery", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20008::RULES.keywords, deck_limit: authored::card_20008::RULES.deck_limit }, effect: authored::card_20008::RULES.checked_effect(), triggers: authored::card_20008::RULES.triggers, activated: authored::card_20008::RULES.activated, enters: authored::card_20008::RULES.enters, entry: authored::card_20008::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_20008::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gleam of Battle", oracle_id: Some("19f23d9e-0c05-4028-9c64-60b9a20020f9"), mana_cost: "{4}{R}{W}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20009::RULES.keywords, deck_limit: authored::card_20009::RULES.deck_limit }, effect: authored::card_20009::RULES.checked_effect(), triggers: authored::card_20009::RULES.triggers, activated: authored::card_20009::RULES.activated, enters: authored::card_20009::RULES.enters, entry: authored::card_20009::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 4 }, rules: &authored::card_20009::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Goblin Test Pilot", oracle_id: Some("4760bb87-56e9-47eb-b5ec-6fa4dd19156e"), mana_cost: "{1}{U}{R}", type_line: "Creature — Goblin Pilot Wizard", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20010::RULES.keywords, deck_limit: authored::card_20010::RULES.deck_limit }, effect: authored::card_20010::RULES.checked_effect(), triggers: authored::card_20010::RULES.triggers, activated: authored::card_20010::RULES.activated, enters: authored::card_20010::RULES.enters, entry: authored::card_20010::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_20010::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gruul War Chant", oracle_id: Some("a9edb891-1a38-4b8a-8539-c459e8a52315"), mana_cost: "{2}{R}{G}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20011::RULES.keywords, deck_limit: authored::card_20011::RULES.deck_limit }, effect: authored::card_20011::RULES.checked_effect(), triggers: authored::card_20011::RULES.triggers, activated: authored::card_20011::RULES.activated, enters: authored::card_20011::RULES.enters, entry: authored::card_20011::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 2 }, rules: &authored::card_20011::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Haunter of Nightveil", oracle_id: Some("496c852b-ec62-4320-afbb-e19f534954c9"), mana_cost: "{3}{U}{B}", type_line: "Creature — Spirit", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20012::RULES.keywords, deck_limit: authored::card_20012::RULES.deck_limit }, effect: authored::card_20012::RULES.checked_effect(), triggers: authored::card_20012::RULES.triggers, activated: authored::card_20012::RULES.activated, enters: authored::card_20012::RULES.enters, entry: authored::card_20012::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_20012::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hidden Strings", oracle_id: Some("a50737d7-dd2d-40da-817c-f913f76b5011"), mana_cost: "{1}{U}", type_line: "Sorcery", oracle_keywords: &["Cipher"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20013::RULES.keywords, deck_limit: authored::card_20013::RULES.deck_limit }, effect: authored::card_20013::RULES.checked_effect(), triggers: authored::card_20013::RULES.triggers, activated: authored::card_20013::RULES.activated, enters: authored::card_20013::RULES.enters, entry: authored::card_20013::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_20013::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hired Torturer", oracle_id: Some("b1ad2fd3-9f39-49e7-92c5-57ab0e1da5b7"), mana_cost: "{2}{B}", type_line: "Creature — Human Rogue", oracle_keywords: &["Defender"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20014::RULES.keywords, deck_limit: authored::card_20014::RULES.deck_limit }, effect: authored::card_20014::RULES.checked_effect(), triggers: authored::card_20014::RULES.triggers, activated: authored::card_20014::RULES.activated, enters: authored::card_20014::RULES.enters, entry: authored::card_20014::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_20014::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Jelenn Sphinx", oracle_id: Some("d23b514f-3081-45da-a2cf-7ed3cf49dc24"), mana_cost: "{3}{W}{U}", type_line: "Creature — Sphinx", oracle_keywords: &["Flying", "Vigilance"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20015::RULES.keywords, deck_limit: authored::card_20015::RULES.deck_limit }, effect: authored::card_20015::RULES.checked_effect(), triggers: authored::card_20015::RULES.triggers, activated: authored::card_20015::RULES.activated, enters: authored::card_20015::RULES.enters, entry: authored::card_20015::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_20015::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Korozda Gorgon", oracle_id: Some("e9e18a5a-d265-456f-a049-fa4b7e223263"), mana_cost: "{3}{B}{G}", type_line: "Creature — Gorgon", oracle_keywords: &["Deathtouch"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20016::RULES.keywords, deck_limit: authored::card_20016::RULES.deck_limit }, effect: authored::card_20016::RULES.checked_effect(), triggers: authored::card_20016::RULES.triggers, activated: authored::card_20016::RULES.activated, enters: authored::card_20016::RULES.enters, entry: authored::card_20016::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 3 }, rules: &authored::card_20016::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Krasis Incubation", oracle_id: Some("66e2e816-5197-4151-a6c0-352c34c2eec7"), mana_cost: "{2}{G}{U}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20017::RULES.keywords, deck_limit: authored::card_20017::RULES.deck_limit }, effect: authored::card_20017::RULES.checked_effect(), triggers: authored::card_20017::RULES.triggers, activated: authored::card_20017::RULES.activated, enters: authored::card_20017::RULES.enters, entry: authored::card_20017::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_20017::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lavinia of the Tenth", oracle_id: Some("55df6fa3-3d24-46d5-b325-099336c3f0fd"), mana_cost: "{3}{W}{U}", type_line: "Legendary Creature — Human Soldier", oracle_keywords: &["Protection", "Detain"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_20018::RULES.keywords, deck_limit: authored::card_20018::RULES.deck_limit }, effect: authored::card_20018::RULES.checked_effect(), triggers: authored::card_20018::RULES.triggers, activated: authored::card_20018::RULES.activated, enters: authored::card_20018::RULES.enters, entry: authored::card_20018::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_20018::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Legion's Initiative", oracle_id: Some("7b23bceb-1b82-4c9c-b7c1-8e8ef4643fb0"), mana_cost: "{R}{W}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20019::RULES.keywords, deck_limit: authored::card_20019::RULES.deck_limit }, effect: authored::card_20019::RULES.checked_effect(), triggers: authored::card_20019::RULES.triggers, activated: authored::card_20019::RULES.activated, enters: authored::card_20019::RULES.enters, entry: authored::card_20019::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_20019::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lyev Decree", oracle_id: Some("ace64875-ca4b-45c7-8b46-29ef2f2629dd"), mana_cost: "{1}{W}", type_line: "Sorcery", oracle_keywords: &["Detain"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20020::RULES.keywords, deck_limit: authored::card_20020::RULES.deck_limit }, effect: authored::card_20020::RULES.checked_effect(), triggers: authored::card_20020::RULES.triggers, activated: authored::card_20020::RULES.activated, enters: authored::card_20020::RULES.enters, entry: authored::card_20020::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_20020::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Master of Cruelties", oracle_id: Some("d135c457-9be5-4a6e-a6fb-5b35cfb70cb0"), mana_cost: "{3}{B}{R}", type_line: "Creature — Demon", oracle_keywords: &["First strike", "Deathtouch"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20021::RULES.keywords, deck_limit: authored::card_20021::RULES.deck_limit }, effect: authored::card_20021::RULES.checked_effect(), triggers: authored::card_20021::RULES.triggers, activated: authored::card_20021::RULES.activated, enters: authored::card_20021::RULES.enters, entry: authored::card_20021::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 3 }, rules: &authored::card_20021::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Maw of the Obzedat", oracle_id: Some("ed8ec935-3359-42a1-8ac6-cac6f0e7f905"), mana_cost: "{3}{W}{B}", type_line: "Creature — Thrull", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20022::RULES.keywords, deck_limit: authored::card_20022::RULES.deck_limit }, effect: authored::card_20022::RULES.checked_effect(), triggers: authored::card_20022::RULES.triggers, activated: authored::card_20022::RULES.activated, enters: authored::card_20022::RULES.enters, entry: authored::card_20022::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_20022::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Melek, Izzet Paragon", oracle_id: Some("095d9719-0db6-43de-8e4f-a0035a4c65ed"), mana_cost: "{4}{U}{R}", type_line: "Legendary Creature — Weird Wizard", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_20023::RULES.keywords, deck_limit: authored::card_20023::RULES.deck_limit }, effect: authored::card_20023::RULES.checked_effect(), triggers: authored::card_20023::RULES.triggers, activated: authored::card_20023::RULES.activated, enters: authored::card_20023::RULES.enters, entry: authored::card_20023::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 4 }, rules: &authored::card_20023::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mending Touch", oracle_id: Some("e3172ac0-213c-4da4-8b7a-8f84bc237cde"), mana_cost: "{G}", type_line: "Instant", oracle_keywords: &["Regenerate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20024::RULES.keywords, deck_limit: authored::card_20024::RULES.deck_limit }, effect: authored::card_20024::RULES.checked_effect(), triggers: authored::card_20024::RULES.triggers, activated: authored::card_20024::RULES.activated, enters: authored::card_20024::RULES.enters, entry: authored::card_20024::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_20024::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mirko Vosk, Mind Drinker", oracle_id: Some("469da932-8186-4e54-a858-cfc72c4ded96"), mana_cost: "{3}{U}{B}", type_line: "Legendary Creature — Vampire", oracle_keywords: &["Flying"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_20025::RULES.keywords, deck_limit: authored::card_20025::RULES.deck_limit }, effect: authored::card_20025::RULES.checked_effect(), triggers: authored::card_20025::RULES.triggers, activated: authored::card_20025::RULES.activated, enters: authored::card_20025::RULES.enters, entry: authored::card_20025::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_20025::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Morgue Burst", oracle_id: Some("ee3b72ac-35b6-45d0-bb50-5a5899b291b1"), mana_cost: "{4}{B}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20026::RULES.keywords, deck_limit: authored::card_20026::RULES.deck_limit }, effect: authored::card_20026::RULES.checked_effect(), triggers: authored::card_20026::RULES.triggers, activated: authored::card_20026::RULES.activated, enters: authored::card_20026::RULES.enters, entry: authored::card_20026::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 4 }, rules: &authored::card_20026::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Notion Thief", oracle_id: Some("f8dab16e-1d50-443e-9431-8b6f1cf61c9c"), mana_cost: "{2}{U}{B}", type_line: "Creature — Human Rogue", oracle_keywords: &["Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20027::RULES.keywords, deck_limit: authored::card_20027::RULES.deck_limit }, effect: authored::card_20027::RULES.checked_effect(), triggers: authored::card_20027::RULES.triggers, activated: authored::card_20027::RULES.activated, enters: authored::card_20027::RULES.enters, entry: authored::card_20027::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_20027::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Obzedat's Aid", oracle_id: Some("f3be91ce-e99b-4a51-a0f7-a000fd9d0e14"), mana_cost: "{3}{W}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20028::RULES.keywords, deck_limit: authored::card_20028::RULES.deck_limit }, effect: authored::card_20028::RULES.checked_effect(), triggers: authored::card_20028::RULES.triggers, activated: authored::card_20028::RULES.activated, enters: authored::card_20028::RULES.enters, entry: authored::card_20028::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_20028::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Plasm Capture", oracle_id: Some("3673219d-d2b5-43ad-b0c8-58b583491158"), mana_cost: "{G}{G}{U}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20029::RULES.keywords, deck_limit: authored::card_20029::RULES.deck_limit }, effect: authored::card_20029::RULES.checked_effect(), triggers: authored::card_20029::RULES.triggers, activated: authored::card_20029::RULES.activated, enters: authored::card_20029::RULES.enters, entry: authored::card_20029::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 2, 0, 0, 2, 0], generic: 0 }, rules: &authored::card_20029::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pontiff of Blight", oracle_id: Some("f5a95092-fb71-4b55-bc54-782bd1c603e1"), mana_cost: "{4}{B}{B}", type_line: "Creature — Zombie Cleric", oracle_keywords: &["Extort"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20030::RULES.keywords, deck_limit: authored::card_20030::RULES.deck_limit }, effect: authored::card_20030::RULES.checked_effect(), triggers: authored::card_20030::RULES.triggers, activated: authored::card_20030::RULES.activated, enters: authored::card_20030::RULES.enters, entry: authored::card_20030::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 4 }, rules: &authored::card_20030::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Possibility Storm", oracle_id: Some("8586169f-cb8c-4424-ba64-a7c1cc00680e"), mana_cost: "{3}{R}{R}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20031::RULES.keywords, deck_limit: authored::card_20031::RULES.deck_limit }, effect: authored::card_20031::RULES.checked_effect(), triggers: authored::card_20031::RULES.triggers, activated: authored::card_20031::RULES.activated, enters: authored::card_20031::RULES.enters, entry: authored::card_20031::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_20031::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Profit // Loss", oracle_id: Some("c41e8a99-e4a8-4323-a59d-265266e29fa9"), mana_cost: "{1}{W} // {2}{B}", type_line: "Instant // Instant", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20032::RULES.keywords, deck_limit: authored::card_20032::RULES.deck_limit }, effect: authored::card_20032::RULES.checked_effect(), triggers: authored::card_20032::RULES.triggers, activated: authored::card_20032::RULES.activated, enters: authored::card_20032::RULES.enters, entry: authored::card_20032::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_20032::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Profit", oracle_id: Some("c41e8a99-e4a8-4323-a59d-265266e29fa9"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20033::RULES.keywords, deck_limit: authored::card_20033::RULES.deck_limit }, effect: authored::card_20033::RULES.checked_effect(), triggers: authored::card_20033::RULES.triggers, activated: authored::card_20033::RULES.activated, enters: authored::card_20033::RULES.enters, entry: authored::card_20033::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_20033::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Loss", oracle_id: Some("c41e8a99-e4a8-4323-a59d-265266e29fa9"), mana_cost: "{2}{B}", type_line: "Instant", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20034::RULES.keywords, deck_limit: authored::card_20034::RULES.deck_limit }, effect: authored::card_20034::RULES.checked_effect(), triggers: authored::card_20034::RULES.triggers, activated: authored::card_20034::RULES.activated, enters: authored::card_20034::RULES.enters, entry: authored::card_20034::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_20034::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Progenitor Mimic", oracle_id: Some("88929ea9-900f-4dbb-b16c-cf3bad4e410c"), mana_cost: "{4}{G}{U}", type_line: "Creature — Shapeshifter", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20035::RULES.keywords, deck_limit: authored::card_20035::RULES.deck_limit }, effect: authored::card_20035::RULES.checked_effect(), triggers: authored::card_20035::RULES.triggers, activated: authored::card_20035::RULES.activated, enters: authored::card_20035::RULES.enters, entry: authored::card_20035::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_20035::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Protect // Serve", oracle_id: Some("2e0cd5a5-3aee-4b32-873a-e5a40bfba3e9"), mana_cost: "{2}{W} // {1}{U}", type_line: "Instant // Instant", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20036::RULES.keywords, deck_limit: authored::card_20036::RULES.deck_limit }, effect: authored::card_20036::RULES.checked_effect(), triggers: authored::card_20036::RULES.triggers, activated: authored::card_20036::RULES.activated, enters: authored::card_20036::RULES.enters, entry: authored::card_20036::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_20036::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Protect", oracle_id: Some("2e0cd5a5-3aee-4b32-873a-e5a40bfba3e9"), mana_cost: "{2}{W}", type_line: "Instant", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20037::RULES.keywords, deck_limit: authored::card_20037::RULES.deck_limit }, effect: authored::card_20037::RULES.checked_effect(), triggers: authored::card_20037::RULES.triggers, activated: authored::card_20037::RULES.activated, enters: authored::card_20037::RULES.enters, entry: authored::card_20037::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_20037::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Serve", oracle_id: Some("2e0cd5a5-3aee-4b32-873a-e5a40bfba3e9"), mana_cost: "{1}{U}", type_line: "Instant", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20038::RULES.keywords, deck_limit: authored::card_20038::RULES.deck_limit }, effect: authored::card_20038::RULES.checked_effect(), triggers: authored::card_20038::RULES.triggers, activated: authored::card_20038::RULES.activated, enters: authored::card_20038::RULES.enters, entry: authored::card_20038::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_20038::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Putrefy", oracle_id: Some("9b271430-f53d-42d6-a547-2f286dd9bcb6"), mana_cost: "{1}{B}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20039::RULES.keywords, deck_limit: authored::card_20039::RULES.deck_limit }, effect: authored::card_20039::RULES.checked_effect(), triggers: authored::card_20039::RULES.triggers, activated: authored::card_20039::RULES.activated, enters: authored::card_20039::RULES.enters, entry: authored::card_20039::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 1 }, rules: &authored::card_20039::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pyrewild Shaman", oracle_id: Some("a1e71473-3eba-4d29-87e2-7f14acab2ccd"), mana_cost: "{2}{R}", type_line: "Creature — Goblin Shaman", oracle_keywords: &["Bloodrush"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20040::RULES.keywords, deck_limit: authored::card_20040::RULES.deck_limit }, effect: authored::card_20040::RULES.checked_effect(), triggers: authored::card_20040::RULES.triggers, activated: authored::card_20040::RULES.activated, enters: authored::card_20040::RULES.enters, entry: authored::card_20040::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_20040::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rakdos Drake", oracle_id: Some("0715167b-00b1-45a4-94a0-60d4097a1428"), mana_cost: "{2}{B}", type_line: "Creature — Drake", oracle_keywords: &["Flying", "Unleash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20041::RULES.keywords, deck_limit: authored::card_20041::RULES.deck_limit }, effect: authored::card_20041::RULES.checked_effect(), triggers: authored::card_20041::RULES.triggers, activated: authored::card_20041::RULES.activated, enters: authored::card_20041::RULES.enters, entry: authored::card_20041::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_20041::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ral Zarek", oracle_id: Some("75ed6946-e7b1-4bf8-a05c-62a2ba5a6c79"), mana_cost: "{2}{U}{R}", type_line: "Legendary Planeswalker — Ral", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_20042::RULES.keywords, deck_limit: authored::card_20042::RULES.deck_limit }, effect: authored::card_20042::RULES.checked_effect(), triggers: authored::card_20042::RULES.triggers, activated: authored::card_20042::RULES.activated, enters: authored::card_20042::RULES.enters, entry: authored::card_20042::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_20042::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ready // Willing", oracle_id: Some("44c7c6bb-2592-4d7c-8485-1815093e70be"), mana_cost: "{1}{G}{W} // {1}{W}{B}", type_line: "Instant // Instant", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20043::RULES.keywords, deck_limit: authored::card_20043::RULES.deck_limit }, effect: authored::card_20043::RULES.checked_effect(), triggers: authored::card_20043::RULES.triggers, activated: authored::card_20043::RULES.activated, enters: authored::card_20043::RULES.enters, entry: authored::card_20043::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_20043::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ready", oracle_id: Some("44c7c6bb-2592-4d7c-8485-1815093e70be"), mana_cost: "{1}{G}{W}", type_line: "Instant", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20044::RULES.keywords, deck_limit: authored::card_20044::RULES.deck_limit }, effect: authored::card_20044::RULES.checked_effect(), triggers: authored::card_20044::RULES.triggers, activated: authored::card_20044::RULES.activated, enters: authored::card_20044::RULES.enters, entry: authored::card_20044::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_20044::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Willing", oracle_id: Some("44c7c6bb-2592-4d7c-8485-1815093e70be"), mana_cost: "{1}{W}{B}", type_line: "Instant", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20045::RULES.keywords, deck_limit: authored::card_20045::RULES.deck_limit }, effect: authored::card_20045::RULES.checked_effect(), triggers: authored::card_20045::RULES.triggers, activated: authored::card_20045::RULES.activated, enters: authored::card_20045::RULES.enters, entry: authored::card_20045::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_20045::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Reap Intellect", oracle_id: Some("aa97eb3d-8b8d-418b-8615-839812d60fe0"), mana_cost: "{X}{2}{U}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20046::RULES.keywords, deck_limit: authored::card_20046::RULES.deck_limit }, effect: authored::card_20046::RULES.checked_effect(), triggers: authored::card_20046::RULES.triggers, activated: authored::card_20046::RULES.activated, enters: authored::card_20046::RULES.enters, entry: authored::card_20046::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_20046::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Render Silent", oracle_id: Some("3966bd03-a98e-43b6-a0c0-10d4d81c173c"), mana_cost: "{W}{U}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20047::RULES.keywords, deck_limit: authored::card_20047::RULES.deck_limit }, effect: authored::card_20047::RULES.checked_effect(), triggers: authored::card_20047::RULES.triggers, activated: authored::card_20047::RULES.activated, enters: authored::card_20047::RULES.enters, entry: authored::card_20047::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 2, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_20047::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Renegade Krasis", oracle_id: Some("7b7e622c-815a-44a0-88ff-62bbe8dd5582"), mana_cost: "{1}{G}{G}", type_line: "Creature — Beast Mutant", oracle_keywords: &["Evolve"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20048::RULES.keywords, deck_limit: authored::card_20048::RULES.deck_limit }, effect: authored::card_20048::RULES.checked_effect(), triggers: authored::card_20048::RULES.triggers, activated: authored::card_20048::RULES.activated, enters: authored::card_20048::RULES.enters, entry: authored::card_20048::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 1 }, rules: &authored::card_20048::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Renounce the Guilds", oracle_id: Some("c854f9e8-6a1c-4515-9912-3847978bf5d5"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20049::RULES.keywords, deck_limit: authored::card_20049::RULES.deck_limit }, effect: authored::card_20049::RULES.checked_effect(), triggers: authored::card_20049::RULES.triggers, activated: authored::card_20049::RULES.activated, enters: authored::card_20049::RULES.enters, entry: authored::card_20049::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_20049::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Restore the Peace", oracle_id: Some("aeca0661-8b71-4085-81e9-bb0884fc9831"), mana_cost: "{1}{W}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20050::RULES.keywords, deck_limit: authored::card_20050::RULES.deck_limit }, effect: authored::card_20050::RULES.checked_effect(), triggers: authored::card_20050::RULES.triggers, activated: authored::card_20050::RULES.activated, enters: authored::card_20050::RULES.enters, entry: authored::card_20050::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_20050::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rot Farm Skeleton", oracle_id: Some("f7b2c135-1b99-4b69-89d9-3fef25b509d4"), mana_cost: "{2}{B}{G}", type_line: "Creature — Plant Skeleton", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20051::RULES.keywords, deck_limit: authored::card_20051::RULES.deck_limit }, effect: authored::card_20051::RULES.checked_effect(), triggers: authored::card_20051::RULES.triggers, activated: authored::card_20051::RULES.activated, enters: authored::card_20051::RULES.enters, entry: authored::card_20051::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 2 }, rules: &authored::card_20051::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rubblebelt Maaka", oracle_id: Some("185db9c7-3936-473c-9220-ae255527aaf9"), mana_cost: "{3}{R}", type_line: "Creature — Cat", oracle_keywords: &["Bloodrush"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20052::RULES.keywords, deck_limit: authored::card_20052::RULES.deck_limit }, effect: authored::card_20052::RULES.checked_effect(), triggers: authored::card_20052::RULES.triggers, activated: authored::card_20052::RULES.activated, enters: authored::card_20052::RULES.enters, entry: authored::card_20052::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_20052::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ruric Thar, the Unbowed", oracle_id: Some("6ed13a89-4284-4c01-8099-75e2d68c8c63"), mana_cost: "{4}{R}{G}", type_line: "Legendary Creature — Ogre Warrior", oracle_keywords: &["Reach", "Vigilance"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_20053::RULES.keywords, deck_limit: authored::card_20053::RULES.deck_limit }, effect: authored::card_20053::RULES.checked_effect(), triggers: authored::card_20053::RULES.triggers, activated: authored::card_20053::RULES.activated, enters: authored::card_20053::RULES.enters, entry: authored::card_20053::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 4 }, rules: &authored::card_20053::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Savageborn Hydra", oracle_id: Some("fa8e5291-1a50-4c05-820c-8ae756364d33"), mana_cost: "{X}{R}{G}", type_line: "Creature — Hydra", oracle_keywords: &["Double strike"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20054::RULES.keywords, deck_limit: authored::card_20054::RULES.deck_limit }, effect: authored::card_20054::RULES.checked_effect(), triggers: authored::card_20054::RULES.triggers, activated: authored::card_20054::RULES.activated, enters: authored::card_20054::RULES.enters, entry: authored::card_20054::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 0 }, rules: &authored::card_20054::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Scab-Clan Giant", oracle_id: Some("1c2c2329-fdae-4894-a43f-41fd91cfd2a8"), mana_cost: "{4}{R}{G}", type_line: "Creature — Giant Warrior", oracle_keywords: &["Fight"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20055::RULES.keywords, deck_limit: authored::card_20055::RULES.deck_limit }, effect: authored::card_20055::RULES.checked_effect(), triggers: authored::card_20055::RULES.triggers, activated: authored::card_20055::RULES.activated, enters: authored::card_20055::RULES.enters, entry: authored::card_20055::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 4 }, rules: &authored::card_20055::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Scion of Vitu-Ghazi", oracle_id: Some("a34c4d5c-6ecb-4da2-8734-a2f3d35cfe8b"), mana_cost: "{3}{W}{W}", type_line: "Creature — Elemental", oracle_keywords: &["Populate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20056::RULES.keywords, deck_limit: authored::card_20056::RULES.deck_limit }, effect: authored::card_20056::RULES.checked_effect(), triggers: authored::card_20056::RULES.triggers, activated: authored::card_20056::RULES.activated, enters: authored::card_20056::RULES.enters, entry: authored::card_20056::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_20056::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Showstopper", oracle_id: Some("0441a901-31ce-419f-a898-e9a9ad4ab351"), mana_cost: "{1}{B}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20057::RULES.keywords, deck_limit: authored::card_20057::RULES.deck_limit }, effect: authored::card_20057::RULES.checked_effect(), triggers: authored::card_20057::RULES.triggers, activated: authored::card_20057::RULES.activated, enters: authored::card_20057::RULES.enters, entry: authored::card_20057::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 1 }, rules: &authored::card_20057::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sin Collector", oracle_id: Some("6bef2904-1ebe-4e7e-879a-79f4968174fb"), mana_cost: "{1}{W}{B}", type_line: "Creature — Human Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20058::RULES.keywords, deck_limit: authored::card_20058::RULES.deck_limit }, effect: authored::card_20058::RULES.checked_effect(), triggers: authored::card_20058::RULES.triggers, activated: authored::card_20058::RULES.activated, enters: authored::card_20058::RULES.enters, entry: authored::card_20058::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_20058::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sinister Possession", oracle_id: Some("6ee431f3-64ec-4015-8f5a-9c2ac6004ebd"), mana_cost: "{B}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20059::RULES.keywords, deck_limit: authored::card_20059::RULES.deck_limit }, effect: authored::card_20059::RULES.checked_effect(), triggers: authored::card_20059::RULES.triggers, activated: authored::card_20059::RULES.activated, enters: authored::card_20059::RULES.enters, entry: authored::card_20059::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_20059::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sire of Insanity", oracle_id: Some("b55d8cd6-037d-4d7c-90ec-51249d34b02e"), mana_cost: "{4}{B}{R}", type_line: "Creature — Demon", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20060::RULES.keywords, deck_limit: authored::card_20060::RULES.deck_limit }, effect: authored::card_20060::RULES.checked_effect(), triggers: authored::card_20060::RULES.triggers, activated: authored::card_20060::RULES.activated, enters: authored::card_20060::RULES.enters, entry: authored::card_20060::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 4 }, rules: &authored::card_20060::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Skylasher", oracle_id: Some("153a4c11-e75f-46d7-b684-17d500ea13e6"), mana_cost: "{1}{G}", type_line: "Creature — Insect", oracle_keywords: &["Reach", "Protection", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20061::RULES.keywords, deck_limit: authored::card_20061::RULES.deck_limit }, effect: authored::card_20061::RULES.checked_effect(), triggers: authored::card_20061::RULES.triggers, activated: authored::card_20061::RULES.activated, enters: authored::card_20061::RULES.enters, entry: authored::card_20061::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_20061::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Species Gorger", oracle_id: Some("0e741c79-5ea4-457d-a7d3-b11154459246"), mana_cost: "{3}{G}{U}", type_line: "Creature — Frog Beast", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20062::RULES.keywords, deck_limit: authored::card_20062::RULES.deck_limit }, effect: authored::card_20062::RULES.checked_effect(), triggers: authored::card_20062::RULES.triggers, activated: authored::card_20062::RULES.activated, enters: authored::card_20062::RULES.enters, entry: authored::card_20062::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_20062::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tajic, Blade of the Legion", oracle_id: Some("8951d797-6356-4f27-a6de-e013216274d6"), mana_cost: "{2}{R}{W}", type_line: "Legendary Creature — Human Soldier", oracle_keywords: &["Indestructible", "Battalion"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_20063::RULES.keywords, deck_limit: authored::card_20063::RULES.deck_limit }, effect: authored::card_20063::RULES.checked_effect(), triggers: authored::card_20063::RULES.triggers, activated: authored::card_20063::RULES.activated, enters: authored::card_20063::RULES.enters, entry: authored::card_20063::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_20063::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Teysa, Envoy of Ghosts", oracle_id: Some("98b283dc-96a6-45a3-8a3f-11458497f358"), mana_cost: "{5}{W}{B}", type_line: "Legendary Creature — Human Advisor", oracle_keywords: &["Vigilance", "Protection"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_20064::RULES.keywords, deck_limit: authored::card_20064::RULES.deck_limit }, effect: authored::card_20064::RULES.checked_effect(), triggers: authored::card_20064::RULES.triggers, activated: authored::card_20064::RULES.activated, enters: authored::card_20064::RULES.enters, entry: authored::card_20064::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 5 }, rules: &authored::card_20064::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thrashing Mossdog", oracle_id: Some("8778ddbe-9aba-4a45-a22a-5453fefef952"), mana_cost: "{3}{G}", type_line: "Creature — Plant Dog", oracle_keywords: &["Scavenge", "Reach"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20065::RULES.keywords, deck_limit: authored::card_20065::RULES.deck_limit }, effect: authored::card_20065::RULES.checked_effect(), triggers: authored::card_20065::RULES.triggers, activated: authored::card_20065::RULES.activated, enters: authored::card_20065::RULES.enters, entry: authored::card_20065::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_20065::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Toil // Trouble", oracle_id: Some("97759579-b676-46e8-b566-fcad10751920"), mana_cost: "{2}{B} // {2}{R}", type_line: "Sorcery // Sorcery", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20066::RULES.keywords, deck_limit: authored::card_20066::RULES.deck_limit }, effect: authored::card_20066::RULES.checked_effect(), triggers: authored::card_20066::RULES.triggers, activated: authored::card_20066::RULES.activated, enters: authored::card_20066::RULES.enters, entry: authored::card_20066::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_20066::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Toil", oracle_id: Some("97759579-b676-46e8-b566-fcad10751920"), mana_cost: "{2}{B}", type_line: "Sorcery", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20067::RULES.keywords, deck_limit: authored::card_20067::RULES.deck_limit }, effect: authored::card_20067::RULES.checked_effect(), triggers: authored::card_20067::RULES.triggers, activated: authored::card_20067::RULES.activated, enters: authored::card_20067::RULES.enters, entry: authored::card_20067::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_20067::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Trouble", oracle_id: Some("97759579-b676-46e8-b566-fcad10751920"), mana_cost: "{2}{R}", type_line: "Sorcery", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20068::RULES.keywords, deck_limit: authored::card_20068::RULES.deck_limit }, effect: authored::card_20068::RULES.checked_effect(), triggers: authored::card_20068::RULES.triggers, activated: authored::card_20068::RULES.activated, enters: authored::card_20068::RULES.enters, entry: authored::card_20068::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_20068::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Trait Doctoring", oracle_id: Some("3b5b926b-ee8f-4c7a-8737-1de7d18ca60d"), mana_cost: "{U}", type_line: "Sorcery", oracle_keywords: &["Cipher"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20069::RULES.keywords, deck_limit: authored::card_20069::RULES.deck_limit }, effect: authored::card_20069::RULES.checked_effect(), triggers: authored::card_20069::RULES.triggers, activated: authored::card_20069::RULES.activated, enters: authored::card_20069::RULES.enters, entry: authored::card_20069::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_20069::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Trostani's Summoner", oracle_id: Some("874e0b54-bc24-4887-abe1-1ecfd3a3abae"), mana_cost: "{5}{G}{W}", type_line: "Creature — Elf Shaman", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20070::RULES.keywords, deck_limit: authored::card_20070::RULES.deck_limit }, effect: authored::card_20070::RULES.checked_effect(), triggers: authored::card_20070::RULES.triggers, activated: authored::card_20070::RULES.activated, enters: authored::card_20070::RULES.enters, entry: authored::card_20070::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 1, 0], generic: 5 }, rules: &authored::card_20070::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Turn // Burn", oracle_id: Some("41841bbf-1c51-494b-b299-c997cce88e44"), mana_cost: "{2}{U} // {1}{R}", type_line: "Instant // Instant", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20071::RULES.keywords, deck_limit: authored::card_20071::RULES.deck_limit }, effect: authored::card_20071::RULES.checked_effect(), triggers: authored::card_20071::RULES.triggers, activated: authored::card_20071::RULES.activated, enters: authored::card_20071::RULES.enters, entry: authored::card_20071::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_20071::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Turn", oracle_id: Some("41841bbf-1c51-494b-b299-c997cce88e44"), mana_cost: "{2}{U}", type_line: "Instant", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20072::RULES.keywords, deck_limit: authored::card_20072::RULES.deck_limit }, effect: authored::card_20072::RULES.checked_effect(), triggers: authored::card_20072::RULES.triggers, activated: authored::card_20072::RULES.activated, enters: authored::card_20072::RULES.enters, entry: authored::card_20072::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_20072::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Burn", oracle_id: Some("41841bbf-1c51-494b-b299-c997cce88e44"), mana_cost: "{1}{R}", type_line: "Instant", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20073::RULES.keywords, deck_limit: authored::card_20073::RULES.deck_limit }, effect: authored::card_20073::RULES.checked_effect(), triggers: authored::card_20073::RULES.triggers, activated: authored::card_20073::RULES.activated, enters: authored::card_20073::RULES.enters, entry: authored::card_20073::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_20073::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Varolz, the Scar-Striped", oracle_id: Some("b6b83b88-0660-4227-895e-78ac43d01b66"), mana_cost: "{1}{B}{G}", type_line: "Legendary Creature — Troll Warrior", oracle_keywords: &["Regenerate"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_20074::RULES.keywords, deck_limit: authored::card_20074::RULES.deck_limit }, effect: authored::card_20074::RULES.checked_effect(), triggers: authored::card_20074::RULES.triggers, activated: authored::card_20074::RULES.activated, enters: authored::card_20074::RULES.enters, entry: authored::card_20074::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 1 }, rules: &authored::card_20074::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Voice of Resurgence", oracle_id: Some("5cbbb3f3-63a4-4983-81ea-8c405b10e63f"), mana_cost: "{G}{W}", type_line: "Creature — Elemental", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20075::RULES.keywords, deck_limit: authored::card_20075::RULES.deck_limit }, effect: authored::card_20075::RULES.checked_effect(), triggers: authored::card_20075::RULES.triggers, activated: authored::card_20075::RULES.activated, enters: authored::card_20075::RULES.enters, entry: authored::card_20075::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_20075::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vorel of the Hull Clade", oracle_id: Some("3001f971-c4db-4176-89b5-e7f4a8890c0f"), mana_cost: "{1}{G}{U}", type_line: "Legendary Creature — Human Merfolk", oracle_keywords: &["Double"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_20076::RULES.keywords, deck_limit: authored::card_20076::RULES.deck_limit }, effect: authored::card_20076::RULES.checked_effect(), triggers: authored::card_20076::RULES.triggers, activated: authored::card_20076::RULES.activated, enters: authored::card_20076::RULES.enters, entry: authored::card_20076::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_20076::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wake the Reflections", oracle_id: Some("211868ca-662b-4054-bf50-c9e16bb58c49"), mana_cost: "{W}", type_line: "Sorcery", oracle_keywords: &["Populate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20077::RULES.keywords, deck_limit: authored::card_20077::RULES.deck_limit }, effect: authored::card_20077::RULES.checked_effect(), triggers: authored::card_20077::RULES.triggers, activated: authored::card_20077::RULES.activated, enters: authored::card_20077::RULES.enters, entry: authored::card_20077::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_20077::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Warleader's Helix", oracle_id: Some("b1ea88f5-162b-4f08-bec3-be1f06dec392"), mana_cost: "{2}{R}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20078::RULES.keywords, deck_limit: authored::card_20078::RULES.deck_limit }, effect: authored::card_20078::RULES.checked_effect(), triggers: authored::card_20078::RULES.triggers, activated: authored::card_20078::RULES.activated, enters: authored::card_20078::RULES.enters, entry: authored::card_20078::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_20078::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Warped Physique", oracle_id: Some("f45fdef0-15b1-472b-9485-465c49a48a85"), mana_cost: "{U}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20079::RULES.keywords, deck_limit: authored::card_20079::RULES.deck_limit }, effect: authored::card_20079::RULES.checked_effect(), triggers: authored::card_20079::RULES.triggers, activated: authored::card_20079::RULES.activated, enters: authored::card_20079::RULES.enters, entry: authored::card_20079::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_20079::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Weapon Surge", oracle_id: Some("2c46bc05-1133-4eaf-8865-eb8a1d880bd9"), mana_cost: "{R}", type_line: "Instant", oracle_keywords: &["Overload"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20080::RULES.keywords, deck_limit: authored::card_20080::RULES.deck_limit }, effect: authored::card_20080::RULES.checked_effect(), triggers: authored::card_20080::RULES.triggers, activated: authored::card_20080::RULES.activated, enters: authored::card_20080::RULES.enters, entry: authored::card_20080::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_20080::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wear // Tear", oracle_id: Some("9842734c-1eac-4509-a731-4c22017ae586"), mana_cost: "{1}{R} // {W}", type_line: "Instant // Instant", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20081::RULES.keywords, deck_limit: authored::card_20081::RULES.deck_limit }, effect: authored::card_20081::RULES.checked_effect(), triggers: authored::card_20081::RULES.triggers, activated: authored::card_20081::RULES.activated, enters: authored::card_20081::RULES.enters, entry: authored::card_20081::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_20081::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wear", oracle_id: Some("9842734c-1eac-4509-a731-4c22017ae586"), mana_cost: "{1}{R}", type_line: "Instant", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20082::RULES.keywords, deck_limit: authored::card_20082::RULES.deck_limit }, effect: authored::card_20082::RULES.checked_effect(), triggers: authored::card_20082::RULES.triggers, activated: authored::card_20082::RULES.activated, enters: authored::card_20082::RULES.enters, entry: authored::card_20082::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_20082::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tear", oracle_id: Some("9842734c-1eac-4509-a731-4c22017ae586"), mana_cost: "{W}", type_line: "Instant", oracle_keywords: &["Fuse"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20083::RULES.keywords, deck_limit: authored::card_20083::RULES.deck_limit }, effect: authored::card_20083::RULES.checked_effect(), triggers: authored::card_20083::RULES.triggers, activated: authored::card_20083::RULES.activated, enters: authored::card_20083::RULES.enters, entry: authored::card_20083::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_20083::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Woodlot Crawler", oracle_id: Some("e5b11e43-fc7c-4cea-a44a-8af3f124e29e"), mana_cost: "{U}{B}", type_line: "Creature — Insect", oracle_keywords: &["Landwalk", "Protection", "Forestwalk"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20084::RULES.keywords, deck_limit: authored::card_20084::RULES.deck_limit }, effect: authored::card_20084::RULES.checked_effect(), triggers: authored::card_20084::RULES.triggers, activated: authored::card_20084::RULES.activated, enters: authored::card_20084::RULES.enters, entry: authored::card_20084::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_20084::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Zhur-Taa Ancient", oracle_id: Some("6543b60c-12b0-4e69-9074-6a2b468c5234"), mana_cost: "{3}{R}{G}", type_line: "Creature — Beast", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20085::RULES.keywords, deck_limit: authored::card_20085::RULES.deck_limit }, effect: authored::card_20085::RULES.checked_effect(), triggers: authored::card_20085::RULES.triggers, activated: authored::card_20085::RULES.activated, enters: authored::card_20085::RULES.enters, entry: authored::card_20085::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 3 }, rules: &authored::card_20085::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Zhur-Taa Druid", oracle_id: Some("5979310e-38c8-489f-ab9e-2723af98a3a5"), mana_cost: "{R}{G}", type_line: "Creature — Human Druid", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20086::RULES.keywords, deck_limit: authored::card_20086::RULES.deck_limit }, effect: authored::card_20086::RULES.checked_effect(), triggers: authored::card_20086::RULES.triggers, activated: authored::card_20086::RULES.activated, enters: authored::card_20086::RULES.enters, entry: authored::card_20086::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 0 }, rules: &authored::card_20086::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/dgm-wurm", oracle_id: None, mana_cost: "", type_line: "Creature — Wurm", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20087::RULES.keywords, deck_limit: authored::card_20087::RULES.deck_limit }, effect: authored::card_20087::RULES.checked_effect(), triggers: authored::card_20087::RULES.triggers, activated: authored::card_20087::RULES.activated, enters: authored::card_20087::RULES.enters, entry: authored::card_20087::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_20087::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/dgm-soldier", oracle_id: None, mana_cost: "", type_line: "Creature — Soldier", oracle_keywords: &["Haste"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20088::RULES.keywords, deck_limit: authored::card_20088::RULES.deck_limit }, effect: authored::card_20088::RULES.checked_effect(), triggers: authored::card_20088::RULES.triggers, activated: authored::card_20088::RULES.activated, enters: authored::card_20088::RULES.enters, entry: authored::card_20088::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_20088::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/dgm-rhino", oracle_id: None, mana_cost: "", type_line: "Creature — Rhino", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20089::RULES.keywords, deck_limit: authored::card_20089::RULES.deck_limit }, effect: authored::card_20089::RULES.checked_effect(), triggers: authored::card_20089::RULES.triggers, activated: authored::card_20089::RULES.activated, enters: authored::card_20089::RULES.enters, entry: authored::card_20089::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_20089::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/dgm-elemental", oracle_id: None, mana_cost: "", type_line: "Creature — Elemental", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_20090::RULES.keywords, deck_limit: authored::card_20090::RULES.deck_limit }, effect: authored::card_20090::RULES.checked_effect(), triggers: authored::card_20090::RULES.triggers, activated: authored::card_20090::RULES.activated, enters: authored::card_20090::RULES.enters, entry: authored::card_20090::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_20090::RULES },
];
}
pub use cards::ENTRIES;
