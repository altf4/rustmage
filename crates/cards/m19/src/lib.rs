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
pub(super) mod card_1747 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/gigantosaurus.rs"));
const _: () = assert!(matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2478 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/leonin_vanguard.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11684 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/aegis_of_the_heavens.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11685 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/aethershield_artificer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11686 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/ajani_s_influence.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11687 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/ajani_s_last_stand.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11688 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/ajani_s_welcome.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11689 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/ajani_adversary_of_tyrants.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11690 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/ajani_wise_counselor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11691 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/amulet_of_safekeeping.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11692 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/angel_of_the_dawn.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11693 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/arcane_encyclopedia.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11694 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/cavalry_drillmaster.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11695 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/chaos_wand.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11696 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/cleansing_nova.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11697 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/court_cleric.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11698 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/crucible_of_worlds.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11699 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/desecrated_tomb.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11700 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/dragon_s_hoard.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11701 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/dwarven_priest.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11702 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/explosive_apparatus.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11703 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/field_creeper.rs"));
const _: () = assert!(matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11704 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/fountain_of_renewal.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11705 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/gallant_cavalry.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11706 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/gargoyle_sentinel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11707 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/gearsmith_guardian.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11708 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/hieromancer_s_cage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11709 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/isolate.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11710 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/knight_of_the_tusk.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11711 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/knight_s_pledge.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11712 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/knightly_valor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11713 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/lena_selfless_champion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11714 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/leonin_warleader.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11715 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/loxodon_line_breaker.rs"));
const _: () = assert!(matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11716 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/magistrate_s_scepter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11717 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/manalith.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11718 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/mighty_leap.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11719 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/militia_bugler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11720 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/millstone.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11721 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/novice_knight.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11722 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/oreskos_swiftclaw.rs"));
const _: () = assert!(matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11723 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/pegasus_courser.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11724 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/pendulum_of_patterns.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11725 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/remorseful_cleric.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11726 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/rogue_s_gloves.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11727 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/rustwing_falcon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11728 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/shield_mare.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11729 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/sigiled_sword_of_valeron.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11730 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/silverbeak_griffin.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11731 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/star_crowned_stag.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11732 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/sun_sentinel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11733 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/suncleanser.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11734 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/tezzeret_s_gatebreaker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11735 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/tezzeret_s_strider.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11736 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/transmogrifying_wand.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11737 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/trusty_packbeast.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11738 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/valiant_knight.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11739 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/aerial_engineer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11740 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/aether_tunnel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11741 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/arcades_the_strategist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11742 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/aven_wind_mage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11743 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/aviation_pioneer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11744 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/brawl_bash_ogre.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11745 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/chromium_the_mutable.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11746 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/departed_deckhand.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11747 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/disperse.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11748 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/djinn_of_wishes.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11749 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/draconic_disciple.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11750 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/dwindle.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11751 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/gearsmith_prodigy.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11752 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/ghostform.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11753 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/horizon_scholar.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11754 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/metamorphic_alteration.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11755 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/mirror_image.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11756 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/mist_cloaked_herald.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11757 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/mistcaller.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11758 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/nexus_of_fate.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11759 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/nicol_bolas_the_ravager_nicol_bolas_the_arisen.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_11760 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/nicol_bolas_the_arisen.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11761 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/omenspeaker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11762 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/one_with_the_machine.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11763 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/palladia_mors_the_ruiner.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11764 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/patient_rebuilding.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11765 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/poison_tip_archer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11766 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/psychic_corrosion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11767 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/psychic_symbiont.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11768 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/regal_bloodlord.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11769 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/sai_master_thopterist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11770 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/salvager_of_secrets.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11771 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/satyr_enchanter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11772 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/scholar_of_stars.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11773 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/sift.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11774 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/skilled_animator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11775 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/skyrider_patrol.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11776 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/sleep.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11777 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/supreme_phantom.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11778 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/surge_mare.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11779 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/switcheroo.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11780 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/tezzeret_artifice_master.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11781 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/tezzeret_cruel_machinist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11782 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/tolarian_scholar.rs"));
const _: () = assert!(matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11783 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/uncomfortable_chill.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11784 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/vaevictis_asmadi_the_dire.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11785 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/waterknot.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11786 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/windreader_sphinx.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11787 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/abnormal_endurance.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11788 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/alpine_moon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11789 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/apex_of_power.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11790 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/arisen_gorgon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11791 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/banefire.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11792 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/blood_divination.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11793 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/boggart_brute.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11794 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/bone_dragon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11795 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/catalyst_elemental.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11796 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/dark_dweller_oracle.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11797 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/demanding_dragon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11798 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/demon_of_catastrophes.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11799 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/dismissive_pyromancer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11800 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/doublecast.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11801 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/dragon_egg.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11802 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/electrify.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11803 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/fell_specter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11804 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/fiery_finish.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11805 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/fraying_omnipotence.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11806 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/goblin_instigator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11807 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/goblin_motivator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11808 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/goblin_trashmaster.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11809 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/grasping_scoundrel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11810 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/graveyard_marshal.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11811 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/havoc_devils.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11812 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/hired_blade.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11813 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/infectious_horror.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11814 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/infernal_reckoning.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11815 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/inferno_hellion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11816 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/isareth_the_awakener.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11817 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/lava_axe.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11818 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/lich_s_caress.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11819 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/lightning_mare.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11820 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/liliana_s_contract.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11821 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/liliana_s_spoils.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11822 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/liliana_untouched_by_death.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11823 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/liliana_the_necromancer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11824 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/nightmare_s_thirst.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11825 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/open_the_graves.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11826 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/phylactery_lich.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11827 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/plague_mare.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11828 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/radiating_lightning.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11829 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/ravenous_harpy.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11830 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/rise_from_the_grave.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11831 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/sarkhan_s_dragonfire.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11832 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/sarkhan_s_unsealing.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11833 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/sarkhan_s_whelp.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11834 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/sarkhan_dragonsoul.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11835 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/sarkhan_fireblood.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11836 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/siegebreaker_giant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11837 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/skymarch_bloodletter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11838 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/smelt.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11839 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/sovereign_s_bite.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11840 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/sparktongue_dragon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11841 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/spit_flame.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11842 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/stitcher_s_supplier.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11843 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/strangling_spores.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11844 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/tattered_mummy.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11845 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/thud.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11846 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/trumpet_blast.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11847 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/two_headed_zombie.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11848 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/vampire_sovereign.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11849 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/cinder_barrens.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11850 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/colossal_majesty.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11851 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/daggerback_basilisk.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11852 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/declare_dominance.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11853 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/detection_tower.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11854 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/druid_of_horns.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11855 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/dryad_greenseeker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11856 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/elvish_clancaller.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11857 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/elvish_rejuvenator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11858 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/forsaken_sanctuary.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11859 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/foul_orchard.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11860 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/ghastbark_twins.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11861 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/ghirapur_guide.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11862 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/giant_spider.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11863 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/goreclaw_terror_of_qal_sisma.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11864 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/highland_game.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11865 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/highland_lake.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11866 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/hungering_hydra.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11867 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/meandering_river.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11868 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/naturalize.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11869 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/prodigious_growth.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11870 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/recollect.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11871 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/reliquary_tower.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11872 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/rhox_oracle.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11873 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/runic_armasaur.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11874 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/rupture_spire.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11875 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/scapeshift.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11876 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/skalla_wolf.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11877 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/stone_quarry.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11878 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/submerged_boneyard.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11879 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/talons_of_wildwood.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11880 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/thorn_lieutenant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11881 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/thornhide_wolves.rs"));
const _: () = assert!(matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11882 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/timber_gorge.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11883 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/tranquil_expanse.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11884 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/ursine_champion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11885 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/vigilant_baloth.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11886 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/vine_mare.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11887 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/vivien_of_the_arkbow.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11888 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/vivien_s_invocation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11889 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/vivien_s_jaguar.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11890 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/wall_of_vines.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_11891 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/m19/woodland_stream.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
}
#[rustfmt::skip]
pub static ENTRIES: [CatalogueEntry; 210] = [
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gigantosaurus", oracle_id: Some("e666bae7-dd51-4921-8b89-7e8d423caba0"), mana_cost: "{G}{G}{G}{G}{G}", type_line: "Creature — Dinosaur", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1747::RULES.keywords, deck_limit: authored::card_1747::RULES.deck_limit }, effect: authored::card_1747::RULES.checked_effect(), triggers: authored::card_1747::RULES.triggers, activated: authored::card_1747::RULES.activated, enters: authored::card_1747::RULES.enters, entry: authored::card_1747::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 5, 0], generic: 0 }, rules: &authored::card_1747::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Leonin Vanguard", oracle_id: Some("de1e1352-adb2-4ac1-bb2a-ee654d5c727d"), mana_cost: "{W}", type_line: "Creature — Cat Soldier", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2478::RULES.keywords, deck_limit: authored::card_2478::RULES.deck_limit }, effect: authored::card_2478::RULES.checked_effect(), triggers: authored::card_2478::RULES.triggers, activated: authored::card_2478::RULES.activated, enters: authored::card_2478::RULES.enters, entry: authored::card_2478::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_2478::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aegis of the Heavens", oracle_id: Some("f8e1b38a-2a77-4cf1-8bef-31acb61ede10"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11684::RULES.keywords, deck_limit: authored::card_11684::RULES.deck_limit }, effect: authored::card_11684::RULES.checked_effect(), triggers: authored::card_11684::RULES.triggers, activated: authored::card_11684::RULES.activated, enters: authored::card_11684::RULES.enters, entry: authored::card_11684::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_11684::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aethershield Artificer", oracle_id: Some("d2575513-72fa-49c7-be6b-9f6f85950f88"), mana_cost: "{3}{W}", type_line: "Creature — Dwarf Artificer", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11685::RULES.keywords, deck_limit: authored::card_11685::RULES.deck_limit }, effect: authored::card_11685::RULES.checked_effect(), triggers: authored::card_11685::RULES.triggers, activated: authored::card_11685::RULES.activated, enters: authored::card_11685::RULES.enters, entry: authored::card_11685::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_11685::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ajani's Influence", oracle_id: Some("2a3e3f3b-1f74-4ac7-b5ac-7c3cb9cc38a6"), mana_cost: "{2}{W}{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11686::RULES.keywords, deck_limit: authored::card_11686::RULES.deck_limit }, effect: authored::card_11686::RULES.checked_effect(), triggers: authored::card_11686::RULES.triggers, activated: authored::card_11686::RULES.activated, enters: authored::card_11686::RULES.enters, entry: authored::card_11686::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_11686::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ajani's Last Stand", oracle_id: Some("17c4807c-158e-4a86-90f1-d8fb2ebe892a"), mana_cost: "{2}{W}{W}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11687::RULES.keywords, deck_limit: authored::card_11687::RULES.deck_limit }, effect: authored::card_11687::RULES.checked_effect(), triggers: authored::card_11687::RULES.triggers, activated: authored::card_11687::RULES.activated, enters: authored::card_11687::RULES.enters, entry: authored::card_11687::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_11687::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ajani's Welcome", oracle_id: Some("4a782bf9-4051-4613-8852-33b0d85a0edd"), mana_cost: "{W}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11688::RULES.keywords, deck_limit: authored::card_11688::RULES.deck_limit }, effect: authored::card_11688::RULES.checked_effect(), triggers: authored::card_11688::RULES.triggers, activated: authored::card_11688::RULES.activated, enters: authored::card_11688::RULES.enters, entry: authored::card_11688::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_11688::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ajani, Adversary of Tyrants", oracle_id: Some("b25bea73-7444-4ee2-8022-611461506117"), mana_cost: "{2}{W}{W}", type_line: "Legendary Planeswalker — Ajani", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_11689::RULES.keywords, deck_limit: authored::card_11689::RULES.deck_limit }, effect: authored::card_11689::RULES.checked_effect(), triggers: authored::card_11689::RULES.triggers, activated: authored::card_11689::RULES.activated, enters: authored::card_11689::RULES.enters, entry: authored::card_11689::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_11689::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ajani, Wise Counselor", oracle_id: Some("341f198b-beb6-4a44-af91-a64a5989c865"), mana_cost: "{3}{W}{W}", type_line: "Legendary Planeswalker — Ajani", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_11690::RULES.keywords, deck_limit: authored::card_11690::RULES.deck_limit }, effect: authored::card_11690::RULES.checked_effect(), triggers: authored::card_11690::RULES.triggers, activated: authored::card_11690::RULES.activated, enters: authored::card_11690::RULES.enters, entry: authored::card_11690::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_11690::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Amulet of Safekeeping", oracle_id: Some("98709d61-4da4-4d3a-a654-bb2a7a0edb6b"), mana_cost: "{2}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11691::RULES.keywords, deck_limit: authored::card_11691::RULES.deck_limit }, effect: authored::card_11691::RULES.checked_effect(), triggers: authored::card_11691::RULES.triggers, activated: authored::card_11691::RULES.activated, enters: authored::card_11691::RULES.enters, entry: authored::card_11691::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_11691::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Angel of the Dawn", oracle_id: Some("f63ea0e5-7769-4a22-bbb3-658281141d8c"), mana_cost: "{4}{W}", type_line: "Creature — Angel", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11692::RULES.keywords, deck_limit: authored::card_11692::RULES.deck_limit }, effect: authored::card_11692::RULES.checked_effect(), triggers: authored::card_11692::RULES.triggers, activated: authored::card_11692::RULES.activated, enters: authored::card_11692::RULES.enters, entry: authored::card_11692::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_11692::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Arcane Encyclopedia", oracle_id: Some("d91ea728-2d69-42cb-bb5d-e2b058f0d7b1"), mana_cost: "{3}", type_line: "Artifact — Book", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11693::RULES.keywords, deck_limit: authored::card_11693::RULES.deck_limit }, effect: authored::card_11693::RULES.checked_effect(), triggers: authored::card_11693::RULES.triggers, activated: authored::card_11693::RULES.activated, enters: authored::card_11693::RULES.enters, entry: authored::card_11693::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_11693::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cavalry Drillmaster", oracle_id: Some("d89bbfe7-e7ef-4f1c-a6b5-6d8ef4079daa"), mana_cost: "{1}{W}", type_line: "Creature — Human Knight", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11694::RULES.keywords, deck_limit: authored::card_11694::RULES.deck_limit }, effect: authored::card_11694::RULES.checked_effect(), triggers: authored::card_11694::RULES.triggers, activated: authored::card_11694::RULES.activated, enters: authored::card_11694::RULES.enters, entry: authored::card_11694::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_11694::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Chaos Wand", oracle_id: Some("0b95c115-6745-4ce1-896b-9021e93c161e"), mana_cost: "{3}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11695::RULES.keywords, deck_limit: authored::card_11695::RULES.deck_limit }, effect: authored::card_11695::RULES.checked_effect(), triggers: authored::card_11695::RULES.triggers, activated: authored::card_11695::RULES.activated, enters: authored::card_11695::RULES.enters, entry: authored::card_11695::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_11695::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cleansing Nova", oracle_id: Some("aff34f28-f707-4458-8af3-1bd5b13a6b10"), mana_cost: "{3}{W}{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11696::RULES.keywords, deck_limit: authored::card_11696::RULES.deck_limit }, effect: authored::card_11696::RULES.checked_effect(), triggers: authored::card_11696::RULES.triggers, activated: authored::card_11696::RULES.activated, enters: authored::card_11696::RULES.enters, entry: authored::card_11696::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_11696::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Court Cleric", oracle_id: Some("dec9edbb-677b-4773-8bc4-b388d7592276"), mana_cost: "{W}", type_line: "Creature — Human Cleric", oracle_keywords: &["Lifelink"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11697::RULES.keywords, deck_limit: authored::card_11697::RULES.deck_limit }, effect: authored::card_11697::RULES.checked_effect(), triggers: authored::card_11697::RULES.triggers, activated: authored::card_11697::RULES.activated, enters: authored::card_11697::RULES.enters, entry: authored::card_11697::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_11697::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Crucible of Worlds", oracle_id: Some("33c722cf-b4bf-431f-aefd-ee96241a7fbf"), mana_cost: "{3}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11698::RULES.keywords, deck_limit: authored::card_11698::RULES.deck_limit }, effect: authored::card_11698::RULES.checked_effect(), triggers: authored::card_11698::RULES.triggers, activated: authored::card_11698::RULES.activated, enters: authored::card_11698::RULES.enters, entry: authored::card_11698::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_11698::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Desecrated Tomb", oracle_id: Some("07ff619a-21ee-44b6-b666-ceab4a78096a"), mana_cost: "{3}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11699::RULES.keywords, deck_limit: authored::card_11699::RULES.deck_limit }, effect: authored::card_11699::RULES.checked_effect(), triggers: authored::card_11699::RULES.triggers, activated: authored::card_11699::RULES.activated, enters: authored::card_11699::RULES.enters, entry: authored::card_11699::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_11699::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dragon's Hoard", oracle_id: Some("8cf77dc4-763b-41b7-a5da-0ef2734f08e6"), mana_cost: "{3}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11700::RULES.keywords, deck_limit: authored::card_11700::RULES.deck_limit }, effect: authored::card_11700::RULES.checked_effect(), triggers: authored::card_11700::RULES.triggers, activated: authored::card_11700::RULES.activated, enters: authored::card_11700::RULES.enters, entry: authored::card_11700::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_11700::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dwarven Priest", oracle_id: Some("6a077a9b-d725-4b14-957f-1586db2adf59"), mana_cost: "{3}{W}", type_line: "Creature — Dwarf Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11701::RULES.keywords, deck_limit: authored::card_11701::RULES.deck_limit }, effect: authored::card_11701::RULES.checked_effect(), triggers: authored::card_11701::RULES.triggers, activated: authored::card_11701::RULES.activated, enters: authored::card_11701::RULES.enters, entry: authored::card_11701::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_11701::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Explosive Apparatus", oracle_id: Some("ab8301da-f9f7-4d90-afae-bd7e60834c22"), mana_cost: "{1}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11702::RULES.keywords, deck_limit: authored::card_11702::RULES.deck_limit }, effect: authored::card_11702::RULES.checked_effect(), triggers: authored::card_11702::RULES.triggers, activated: authored::card_11702::RULES.activated, enters: authored::card_11702::RULES.enters, entry: authored::card_11702::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_11702::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Field Creeper", oracle_id: Some("e6584e39-099c-437f-9239-fa718cac85af"), mana_cost: "{2}", type_line: "Artifact Creature — Scarecrow", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11703::RULES.keywords, deck_limit: authored::card_11703::RULES.deck_limit }, effect: authored::card_11703::RULES.checked_effect(), triggers: authored::card_11703::RULES.triggers, activated: authored::card_11703::RULES.activated, enters: authored::card_11703::RULES.enters, entry: authored::card_11703::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_11703::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fountain of Renewal", oracle_id: Some("df024c55-c008-48ec-a1a5-02ce336e3de6"), mana_cost: "{1}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11704::RULES.keywords, deck_limit: authored::card_11704::RULES.deck_limit }, effect: authored::card_11704::RULES.checked_effect(), triggers: authored::card_11704::RULES.triggers, activated: authored::card_11704::RULES.activated, enters: authored::card_11704::RULES.enters, entry: authored::card_11704::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_11704::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gallant Cavalry", oracle_id: Some("b500c460-2814-47a4-b307-17ca519f3565"), mana_cost: "{3}{W}", type_line: "Creature — Human Knight", oracle_keywords: &["Vigilance"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11705::RULES.keywords, deck_limit: authored::card_11705::RULES.deck_limit }, effect: authored::card_11705::RULES.checked_effect(), triggers: authored::card_11705::RULES.triggers, activated: authored::card_11705::RULES.activated, enters: authored::card_11705::RULES.enters, entry: authored::card_11705::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_11705::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gargoyle Sentinel", oracle_id: Some("893f319f-6e3d-4230-bb65-4f9179b18fad"), mana_cost: "{3}", type_line: "Artifact Creature — Gargoyle", oracle_keywords: &["Defender"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11706::RULES.keywords, deck_limit: authored::card_11706::RULES.deck_limit }, effect: authored::card_11706::RULES.checked_effect(), triggers: authored::card_11706::RULES.triggers, activated: authored::card_11706::RULES.activated, enters: authored::card_11706::RULES.enters, entry: authored::card_11706::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_11706::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gearsmith Guardian", oracle_id: Some("0c0f7092-3fe6-4a6e-8b4e-803810b43e50"), mana_cost: "{5}", type_line: "Artifact Creature — Construct", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11707::RULES.keywords, deck_limit: authored::card_11707::RULES.deck_limit }, effect: authored::card_11707::RULES.checked_effect(), triggers: authored::card_11707::RULES.triggers, activated: authored::card_11707::RULES.activated, enters: authored::card_11707::RULES.enters, entry: authored::card_11707::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_11707::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hieromancer's Cage", oracle_id: Some("207c7f93-3abf-44c5-ace6-3f86359c9745"), mana_cost: "{3}{W}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11708::RULES.keywords, deck_limit: authored::card_11708::RULES.deck_limit }, effect: authored::card_11708::RULES.checked_effect(), triggers: authored::card_11708::RULES.triggers, activated: authored::card_11708::RULES.activated, enters: authored::card_11708::RULES.enters, entry: authored::card_11708::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_11708::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Isolate", oracle_id: Some("f42d4556-5be2-4861-9f88-1b630b43eff2"), mana_cost: "{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11709::RULES.keywords, deck_limit: authored::card_11709::RULES.deck_limit }, effect: authored::card_11709::RULES.checked_effect(), triggers: authored::card_11709::RULES.triggers, activated: authored::card_11709::RULES.activated, enters: authored::card_11709::RULES.enters, entry: authored::card_11709::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_11709::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Knight of the Tusk", oracle_id: Some("524d81fb-33f5-4e77-ae41-477b91e67be4"), mana_cost: "{4}{W}{W}", type_line: "Creature — Human Knight", oracle_keywords: &["Vigilance"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11710::RULES.keywords, deck_limit: authored::card_11710::RULES.deck_limit }, effect: authored::card_11710::RULES.checked_effect(), triggers: authored::card_11710::RULES.triggers, activated: authored::card_11710::RULES.activated, enters: authored::card_11710::RULES.enters, entry: authored::card_11710::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_11710::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Knight's Pledge", oracle_id: Some("63604320-68de-415e-b1f9-dd0f85c5d8a3"), mana_cost: "{1}{W}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11711::RULES.keywords, deck_limit: authored::card_11711::RULES.deck_limit }, effect: authored::card_11711::RULES.checked_effect(), triggers: authored::card_11711::RULES.triggers, activated: authored::card_11711::RULES.activated, enters: authored::card_11711::RULES.enters, entry: authored::card_11711::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_11711::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Knightly Valor", oracle_id: Some("9ba6cec6-97bf-4a83-9ffa-77e187d0945b"), mana_cost: "{4}{W}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11712::RULES.keywords, deck_limit: authored::card_11712::RULES.deck_limit }, effect: authored::card_11712::RULES.checked_effect(), triggers: authored::card_11712::RULES.triggers, activated: authored::card_11712::RULES.activated, enters: authored::card_11712::RULES.enters, entry: authored::card_11712::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_11712::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lena, Selfless Champion", oracle_id: Some("a8a8407c-d0e3-4311-82ed-1ab1f75159d9"), mana_cost: "{4}{W}{W}", type_line: "Legendary Creature — Human Knight", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_11713::RULES.keywords, deck_limit: authored::card_11713::RULES.deck_limit }, effect: authored::card_11713::RULES.checked_effect(), triggers: authored::card_11713::RULES.triggers, activated: authored::card_11713::RULES.activated, enters: authored::card_11713::RULES.enters, entry: authored::card_11713::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_11713::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Leonin Warleader", oracle_id: Some("8b1351e6-165e-4ca3-96d5-4774b3176362"), mana_cost: "{2}{W}{W}", type_line: "Creature — Cat Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11714::RULES.keywords, deck_limit: authored::card_11714::RULES.deck_limit }, effect: authored::card_11714::RULES.checked_effect(), triggers: authored::card_11714::RULES.triggers, activated: authored::card_11714::RULES.activated, enters: authored::card_11714::RULES.enters, entry: authored::card_11714::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_11714::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Loxodon Line Breaker", oracle_id: Some("57f0f55d-4cf9-4a35-96dd-05c24c2a9a4f"), mana_cost: "{2}{W}", type_line: "Creature — Elephant Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11715::RULES.keywords, deck_limit: authored::card_11715::RULES.deck_limit }, effect: authored::card_11715::RULES.checked_effect(), triggers: authored::card_11715::RULES.triggers, activated: authored::card_11715::RULES.activated, enters: authored::card_11715::RULES.enters, entry: authored::card_11715::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_11715::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Magistrate's Scepter", oracle_id: Some("487485a6-cf79-48c0-bea9-0ec6b3ee253c"), mana_cost: "{3}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11716::RULES.keywords, deck_limit: authored::card_11716::RULES.deck_limit }, effect: authored::card_11716::RULES.checked_effect(), triggers: authored::card_11716::RULES.triggers, activated: authored::card_11716::RULES.activated, enters: authored::card_11716::RULES.enters, entry: authored::card_11716::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_11716::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Manalith", oracle_id: Some("bd9e416a-89b3-4912-be9b-49fce6a93dc9"), mana_cost: "{3}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11717::RULES.keywords, deck_limit: authored::card_11717::RULES.deck_limit }, effect: authored::card_11717::RULES.checked_effect(), triggers: authored::card_11717::RULES.triggers, activated: authored::card_11717::RULES.activated, enters: authored::card_11717::RULES.enters, entry: authored::card_11717::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_11717::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mighty Leap", oracle_id: Some("593caa15-e1d1-477f-bbb4-124d7a7b81f3"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11718::RULES.keywords, deck_limit: authored::card_11718::RULES.deck_limit }, effect: authored::card_11718::RULES.checked_effect(), triggers: authored::card_11718::RULES.triggers, activated: authored::card_11718::RULES.activated, enters: authored::card_11718::RULES.enters, entry: authored::card_11718::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_11718::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Militia Bugler", oracle_id: Some("edb6ae9e-a41c-4d82-97bf-4be00e98364c"), mana_cost: "{2}{W}", type_line: "Creature — Human Soldier", oracle_keywords: &["Vigilance"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11719::RULES.keywords, deck_limit: authored::card_11719::RULES.deck_limit }, effect: authored::card_11719::RULES.checked_effect(), triggers: authored::card_11719::RULES.triggers, activated: authored::card_11719::RULES.activated, enters: authored::card_11719::RULES.enters, entry: authored::card_11719::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_11719::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Millstone", oracle_id: Some("3212e47a-5492-4c50-9d4a-6ea562f1a6e1"), mana_cost: "{2}", type_line: "Artifact", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11720::RULES.keywords, deck_limit: authored::card_11720::RULES.deck_limit }, effect: authored::card_11720::RULES.checked_effect(), triggers: authored::card_11720::RULES.triggers, activated: authored::card_11720::RULES.activated, enters: authored::card_11720::RULES.enters, entry: authored::card_11720::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_11720::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Novice Knight", oracle_id: Some("916d2a0d-1c3e-4102-958d-524b6b4df509"), mana_cost: "{W}", type_line: "Creature — Human Knight", oracle_keywords: &["Defender"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11721::RULES.keywords, deck_limit: authored::card_11721::RULES.deck_limit }, effect: authored::card_11721::RULES.checked_effect(), triggers: authored::card_11721::RULES.triggers, activated: authored::card_11721::RULES.activated, enters: authored::card_11721::RULES.enters, entry: authored::card_11721::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_11721::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Oreskos Swiftclaw", oracle_id: Some("014d00fc-434a-4b06-84b2-afd930677d61"), mana_cost: "{1}{W}", type_line: "Creature — Cat Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11722::RULES.keywords, deck_limit: authored::card_11722::RULES.deck_limit }, effect: authored::card_11722::RULES.checked_effect(), triggers: authored::card_11722::RULES.triggers, activated: authored::card_11722::RULES.activated, enters: authored::card_11722::RULES.enters, entry: authored::card_11722::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_11722::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pegasus Courser", oracle_id: Some("24db5905-d513-42c6-9e9d-114ac5cbd21d"), mana_cost: "{2}{W}", type_line: "Creature — Pegasus", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11723::RULES.keywords, deck_limit: authored::card_11723::RULES.deck_limit }, effect: authored::card_11723::RULES.checked_effect(), triggers: authored::card_11723::RULES.triggers, activated: authored::card_11723::RULES.activated, enters: authored::card_11723::RULES.enters, entry: authored::card_11723::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_11723::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pendulum of Patterns", oracle_id: Some("992075d5-f413-4896-b75e-7bb2d589c50e"), mana_cost: "{2}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11724::RULES.keywords, deck_limit: authored::card_11724::RULES.deck_limit }, effect: authored::card_11724::RULES.checked_effect(), triggers: authored::card_11724::RULES.triggers, activated: authored::card_11724::RULES.activated, enters: authored::card_11724::RULES.enters, entry: authored::card_11724::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_11724::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Remorseful Cleric", oracle_id: Some("c40bc9f6-2b72-4ae1-b912-50075af59628"), mana_cost: "{1}{W}", type_line: "Creature — Spirit Cleric", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11725::RULES.keywords, deck_limit: authored::card_11725::RULES.deck_limit }, effect: authored::card_11725::RULES.checked_effect(), triggers: authored::card_11725::RULES.triggers, activated: authored::card_11725::RULES.activated, enters: authored::card_11725::RULES.enters, entry: authored::card_11725::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_11725::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rogue's Gloves", oracle_id: Some("308d7868-49f9-47a3-a7b1-4b0332d610f1"), mana_cost: "{2}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11726::RULES.keywords, deck_limit: authored::card_11726::RULES.deck_limit }, effect: authored::card_11726::RULES.checked_effect(), triggers: authored::card_11726::RULES.triggers, activated: authored::card_11726::RULES.activated, enters: authored::card_11726::RULES.enters, entry: authored::card_11726::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_11726::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rustwing Falcon", oracle_id: Some("438ee544-78a2-4e32-9343-70838b60ac16"), mana_cost: "{W}", type_line: "Creature — Bird", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11727::RULES.keywords, deck_limit: authored::card_11727::RULES.deck_limit }, effect: authored::card_11727::RULES.checked_effect(), triggers: authored::card_11727::RULES.triggers, activated: authored::card_11727::RULES.activated, enters: authored::card_11727::RULES.enters, entry: authored::card_11727::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_11727::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shield Mare", oracle_id: Some("e07b6988-9ee7-4f20-8aa5-7dfa87ff507b"), mana_cost: "{1}{W}{W}", type_line: "Creature — Horse", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11728::RULES.keywords, deck_limit: authored::card_11728::RULES.deck_limit }, effect: authored::card_11728::RULES.checked_effect(), triggers: authored::card_11728::RULES.triggers, activated: authored::card_11728::RULES.activated, enters: authored::card_11728::RULES.enters, entry: authored::card_11728::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_11728::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sigiled Sword of Valeron", oracle_id: Some("f1c4269a-1d99-4f3b-8107-a005df3468d5"), mana_cost: "{3}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11729::RULES.keywords, deck_limit: authored::card_11729::RULES.deck_limit }, effect: authored::card_11729::RULES.checked_effect(), triggers: authored::card_11729::RULES.triggers, activated: authored::card_11729::RULES.activated, enters: authored::card_11729::RULES.enters, entry: authored::card_11729::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_11729::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Silverbeak Griffin", oracle_id: Some("e9f410c1-d93d-4291-95fc-513832fb36e0"), mana_cost: "{W}{W}", type_line: "Creature — Griffin", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11730::RULES.keywords, deck_limit: authored::card_11730::RULES.deck_limit }, effect: authored::card_11730::RULES.checked_effect(), triggers: authored::card_11730::RULES.triggers, activated: authored::card_11730::RULES.activated, enters: authored::card_11730::RULES.enters, entry: authored::card_11730::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_11730::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Star-Crowned Stag", oracle_id: Some("a375b739-6a6c-4e07-9b1c-a304f84ea2cc"), mana_cost: "{3}{W}", type_line: "Creature — Elk", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11731::RULES.keywords, deck_limit: authored::card_11731::RULES.deck_limit }, effect: authored::card_11731::RULES.checked_effect(), triggers: authored::card_11731::RULES.triggers, activated: authored::card_11731::RULES.activated, enters: authored::card_11731::RULES.enters, entry: authored::card_11731::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_11731::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sun Sentinel", oracle_id: Some("4db00a5e-7dbe-4387-90e9-c21ec1daa448"), mana_cost: "{1}{W}", type_line: "Creature — Human Soldier", oracle_keywords: &["Vigilance"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11732::RULES.keywords, deck_limit: authored::card_11732::RULES.deck_limit }, effect: authored::card_11732::RULES.checked_effect(), triggers: authored::card_11732::RULES.triggers, activated: authored::card_11732::RULES.activated, enters: authored::card_11732::RULES.enters, entry: authored::card_11732::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_11732::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Suncleanser", oracle_id: Some("437661f7-a32f-45c9-a006-05a1e38ee8d9"), mana_cost: "{1}{W}", type_line: "Creature — Human Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11733::RULES.keywords, deck_limit: authored::card_11733::RULES.deck_limit }, effect: authored::card_11733::RULES.checked_effect(), triggers: authored::card_11733::RULES.triggers, activated: authored::card_11733::RULES.activated, enters: authored::card_11733::RULES.enters, entry: authored::card_11733::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_11733::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tezzeret's Gatebreaker", oracle_id: Some("eb35d7e5-eddd-4e02-99ac-1a42cd575041"), mana_cost: "{4}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11734::RULES.keywords, deck_limit: authored::card_11734::RULES.deck_limit }, effect: authored::card_11734::RULES.checked_effect(), triggers: authored::card_11734::RULES.triggers, activated: authored::card_11734::RULES.activated, enters: authored::card_11734::RULES.enters, entry: authored::card_11734::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_11734::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tezzeret's Strider", oracle_id: Some("cac79a2b-1de3-4461-95ac-fa0f1129cd6b"), mana_cost: "{3}", type_line: "Artifact Creature — Golem", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11735::RULES.keywords, deck_limit: authored::card_11735::RULES.deck_limit }, effect: authored::card_11735::RULES.checked_effect(), triggers: authored::card_11735::RULES.triggers, activated: authored::card_11735::RULES.activated, enters: authored::card_11735::RULES.enters, entry: authored::card_11735::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_11735::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Transmogrifying Wand", oracle_id: Some("921345ce-2eaf-4b95-b65d-1c27204665ed"), mana_cost: "{3}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11736::RULES.keywords, deck_limit: authored::card_11736::RULES.deck_limit }, effect: authored::card_11736::RULES.checked_effect(), triggers: authored::card_11736::RULES.triggers, activated: authored::card_11736::RULES.activated, enters: authored::card_11736::RULES.enters, entry: authored::card_11736::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_11736::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Trusty Packbeast", oracle_id: Some("12c7289f-da53-403a-a607-227f43c7e171"), mana_cost: "{2}{W}", type_line: "Creature — Beast", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11737::RULES.keywords, deck_limit: authored::card_11737::RULES.deck_limit }, effect: authored::card_11737::RULES.checked_effect(), triggers: authored::card_11737::RULES.triggers, activated: authored::card_11737::RULES.activated, enters: authored::card_11737::RULES.enters, entry: authored::card_11737::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_11737::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Valiant Knight", oracle_id: Some("b5c03abf-4297-4402-9107-539e92d41f2f"), mana_cost: "{3}{W}", type_line: "Creature — Human Knight", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11738::RULES.keywords, deck_limit: authored::card_11738::RULES.deck_limit }, effect: authored::card_11738::RULES.checked_effect(), triggers: authored::card_11738::RULES.triggers, activated: authored::card_11738::RULES.activated, enters: authored::card_11738::RULES.enters, entry: authored::card_11738::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_11738::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aerial Engineer", oracle_id: Some("27f5969e-d613-4cbc-87af-98899bb5c58a"), mana_cost: "{2}{W}{U}", type_line: "Creature — Human Artificer", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11739::RULES.keywords, deck_limit: authored::card_11739::RULES.deck_limit }, effect: authored::card_11739::RULES.checked_effect(), triggers: authored::card_11739::RULES.triggers, activated: authored::card_11739::RULES.activated, enters: authored::card_11739::RULES.enters, entry: authored::card_11739::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_11739::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aether Tunnel", oracle_id: Some("0a90d1fb-7a76-4b62-b001-4a539a8e5df1"), mana_cost: "{1}{U}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11740::RULES.keywords, deck_limit: authored::card_11740::RULES.deck_limit }, effect: authored::card_11740::RULES.checked_effect(), triggers: authored::card_11740::RULES.triggers, activated: authored::card_11740::RULES.activated, enters: authored::card_11740::RULES.enters, entry: authored::card_11740::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_11740::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Arcades, the Strategist", oracle_id: Some("e7fc5ad6-f2f0-4b06-a61b-05022db9d93b"), mana_cost: "{1}{G}{W}{U}", type_line: "Legendary Creature — Elder Dragon", oracle_keywords: &["Flying", "Vigilance"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_11741::RULES.keywords, deck_limit: authored::card_11741::RULES.deck_limit }, effect: authored::card_11741::RULES.checked_effect(), triggers: authored::card_11741::RULES.triggers, activated: authored::card_11741::RULES.activated, enters: authored::card_11741::RULES.enters, entry: authored::card_11741::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_11741::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aven Wind Mage", oracle_id: Some("ad5f9a18-89a5-4bcb-9cd7-5399ffd252d3"), mana_cost: "{2}{U}", type_line: "Creature — Bird Wizard", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11742::RULES.keywords, deck_limit: authored::card_11742::RULES.deck_limit }, effect: authored::card_11742::RULES.checked_effect(), triggers: authored::card_11742::RULES.triggers, activated: authored::card_11742::RULES.activated, enters: authored::card_11742::RULES.enters, entry: authored::card_11742::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_11742::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aviation Pioneer", oracle_id: Some("ad11ff81-acaa-4529-ba15-718dadbea259"), mana_cost: "{2}{U}", type_line: "Creature — Human Artificer", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11743::RULES.keywords, deck_limit: authored::card_11743::RULES.deck_limit }, effect: authored::card_11743::RULES.checked_effect(), triggers: authored::card_11743::RULES.triggers, activated: authored::card_11743::RULES.activated, enters: authored::card_11743::RULES.enters, entry: authored::card_11743::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_11743::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Brawl-Bash Ogre", oracle_id: Some("0156bfbc-26bc-4699-a7ff-437f7c043716"), mana_cost: "{2}{B}{R}", type_line: "Creature — Ogre Warrior", oracle_keywords: &["Menace"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11744::RULES.keywords, deck_limit: authored::card_11744::RULES.deck_limit }, effect: authored::card_11744::RULES.checked_effect(), triggers: authored::card_11744::RULES.triggers, activated: authored::card_11744::RULES.activated, enters: authored::card_11744::RULES.enters, entry: authored::card_11744::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 2 }, rules: &authored::card_11744::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Chromium, the Mutable", oracle_id: Some("58d8ff36-4a4d-40e0-b812-3d23b2c7606a"), mana_cost: "{4}{W}{U}{B}", type_line: "Legendary Creature — Elder Dragon", oracle_keywords: &["Flying", "Flash"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_11745::RULES.keywords, deck_limit: authored::card_11745::RULES.deck_limit }, effect: authored::card_11745::RULES.checked_effect(), triggers: authored::card_11745::RULES.triggers, activated: authored::card_11745::RULES.activated, enters: authored::card_11745::RULES.enters, entry: authored::card_11745::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_11745::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Departed Deckhand", oracle_id: Some("a620a765-97ba-4687-acfd-4dec7da75d9f"), mana_cost: "{1}{U}", type_line: "Creature — Spirit Pirate", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11746::RULES.keywords, deck_limit: authored::card_11746::RULES.deck_limit }, effect: authored::card_11746::RULES.checked_effect(), triggers: authored::card_11746::RULES.triggers, activated: authored::card_11746::RULES.activated, enters: authored::card_11746::RULES.enters, entry: authored::card_11746::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_11746::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Disperse", oracle_id: Some("9d8fe3f8-5027-4f9e-999e-e277caa96478"), mana_cost: "{1}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11747::RULES.keywords, deck_limit: authored::card_11747::RULES.deck_limit }, effect: authored::card_11747::RULES.checked_effect(), triggers: authored::card_11747::RULES.triggers, activated: authored::card_11747::RULES.activated, enters: authored::card_11747::RULES.enters, entry: authored::card_11747::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_11747::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Djinn of Wishes", oracle_id: Some("a34c3012-f787-4998-93c7-89c4decaa1ba"), mana_cost: "{3}{U}{U}", type_line: "Creature — Djinn", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11748::RULES.keywords, deck_limit: authored::card_11748::RULES.deck_limit }, effect: authored::card_11748::RULES.checked_effect(), triggers: authored::card_11748::RULES.triggers, activated: authored::card_11748::RULES.activated, enters: authored::card_11748::RULES.enters, entry: authored::card_11748::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_11748::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Draconic Disciple", oracle_id: Some("781cee5f-f9cb-42ed-b408-543d297bf96d"), mana_cost: "{1}{R}{G}", type_line: "Creature — Human Shaman", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11749::RULES.keywords, deck_limit: authored::card_11749::RULES.deck_limit }, effect: authored::card_11749::RULES.checked_effect(), triggers: authored::card_11749::RULES.triggers, activated: authored::card_11749::RULES.activated, enters: authored::card_11749::RULES.enters, entry: authored::card_11749::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 1 }, rules: &authored::card_11749::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dwindle", oracle_id: Some("48a8fce6-b493-4b1d-8ac8-2a4f4b4781b5"), mana_cost: "{2}{U}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11750::RULES.keywords, deck_limit: authored::card_11750::RULES.deck_limit }, effect: authored::card_11750::RULES.checked_effect(), triggers: authored::card_11750::RULES.triggers, activated: authored::card_11750::RULES.activated, enters: authored::card_11750::RULES.enters, entry: authored::card_11750::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_11750::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gearsmith Prodigy", oracle_id: Some("589d6b67-17ad-4ca7-9b0c-1b919bf03a27"), mana_cost: "{U}", type_line: "Creature — Human Artificer", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11751::RULES.keywords, deck_limit: authored::card_11751::RULES.deck_limit }, effect: authored::card_11751::RULES.checked_effect(), triggers: authored::card_11751::RULES.triggers, activated: authored::card_11751::RULES.activated, enters: authored::card_11751::RULES.enters, entry: authored::card_11751::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_11751::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ghostform", oracle_id: Some("8d813b72-8ead-4a61-88ff-e93c8d843196"), mana_cost: "{1}{U}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11752::RULES.keywords, deck_limit: authored::card_11752::RULES.deck_limit }, effect: authored::card_11752::RULES.checked_effect(), triggers: authored::card_11752::RULES.triggers, activated: authored::card_11752::RULES.activated, enters: authored::card_11752::RULES.enters, entry: authored::card_11752::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_11752::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Horizon Scholar", oracle_id: Some("29933a32-3738-4ec5-aa6d-ce3684e2e5a3"), mana_cost: "{5}{U}", type_line: "Creature — Sphinx", oracle_keywords: &["Scry", "Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11753::RULES.keywords, deck_limit: authored::card_11753::RULES.deck_limit }, effect: authored::card_11753::RULES.checked_effect(), triggers: authored::card_11753::RULES.triggers, activated: authored::card_11753::RULES.activated, enters: authored::card_11753::RULES.enters, entry: authored::card_11753::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_11753::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Metamorphic Alteration", oracle_id: Some("2518a4f2-607f-41bb-9389-2009138d6b09"), mana_cost: "{1}{U}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11754::RULES.keywords, deck_limit: authored::card_11754::RULES.deck_limit }, effect: authored::card_11754::RULES.checked_effect(), triggers: authored::card_11754::RULES.triggers, activated: authored::card_11754::RULES.activated, enters: authored::card_11754::RULES.enters, entry: authored::card_11754::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_11754::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mirror Image", oracle_id: Some("7275fb8c-571a-4c4c-889a-829419332e51"), mana_cost: "{2}{U}", type_line: "Creature — Shapeshifter", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11755::RULES.keywords, deck_limit: authored::card_11755::RULES.deck_limit }, effect: authored::card_11755::RULES.checked_effect(), triggers: authored::card_11755::RULES.triggers, activated: authored::card_11755::RULES.activated, enters: authored::card_11755::RULES.enters, entry: authored::card_11755::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_11755::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mist-Cloaked Herald", oracle_id: Some("74255add-2894-4c31-81c1-d38873fa325f"), mana_cost: "{U}", type_line: "Creature — Merfolk Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11756::RULES.keywords, deck_limit: authored::card_11756::RULES.deck_limit }, effect: authored::card_11756::RULES.checked_effect(), triggers: authored::card_11756::RULES.triggers, activated: authored::card_11756::RULES.activated, enters: authored::card_11756::RULES.enters, entry: authored::card_11756::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_11756::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mistcaller", oracle_id: Some("808d5a67-8c38-42f5-9413-8771d8b4ae38"), mana_cost: "{U}", type_line: "Creature — Merfolk Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11757::RULES.keywords, deck_limit: authored::card_11757::RULES.deck_limit }, effect: authored::card_11757::RULES.checked_effect(), triggers: authored::card_11757::RULES.triggers, activated: authored::card_11757::RULES.activated, enters: authored::card_11757::RULES.enters, entry: authored::card_11757::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_11757::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nexus of Fate", oracle_id: Some("6c1d22d4-f28e-4041-a9b6-1575e8929b61"), mana_cost: "{5}{U}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11758::RULES.keywords, deck_limit: authored::card_11758::RULES.deck_limit }, effect: authored::card_11758::RULES.checked_effect(), triggers: authored::card_11758::RULES.triggers, activated: authored::card_11758::RULES.activated, enters: authored::card_11758::RULES.enters, entry: authored::card_11758::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_11758::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nicol Bolas, the Ravager", oracle_id: Some("55e4b27e-5447-4fc2-8cae-a03e344600c6"), mana_cost: "{1}{U}{B}{R}", type_line: "Legendary Creature — Elder Dragon", oracle_keywords: &["Flying", "Transform"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_11759::RULES.keywords, deck_limit: authored::card_11759::RULES.deck_limit }, effect: authored::card_11759::RULES.checked_effect(), triggers: authored::card_11759::RULES.triggers, activated: authored::card_11759::RULES.activated, enters: authored::card_11759::RULES.enters, entry: authored::card_11759::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 1, 1, 0, 0], generic: 1 }, rules: &authored::card_11759::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nicol Bolas, the Arisen", oracle_id: None, mana_cost: "", type_line: "Legendary Planeswalker — Bolas", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_11760::RULES.keywords, deck_limit: authored::card_11760::RULES.deck_limit }, effect: authored::card_11760::RULES.checked_effect(), triggers: authored::card_11760::RULES.triggers, activated: authored::card_11760::RULES.activated, enters: authored::card_11760::RULES.enters, entry: authored::card_11760::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_11760::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Omenspeaker", oracle_id: Some("43d7fcf3-acc2-4e9b-a466-c73b1b6c58af"), mana_cost: "{1}{U}", type_line: "Creature — Human Wizard", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11761::RULES.keywords, deck_limit: authored::card_11761::RULES.deck_limit }, effect: authored::card_11761::RULES.checked_effect(), triggers: authored::card_11761::RULES.triggers, activated: authored::card_11761::RULES.activated, enters: authored::card_11761::RULES.enters, entry: authored::card_11761::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_11761::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "One with the Machine", oracle_id: Some("757eadac-dd29-4a7f-8683-5bc823168326"), mana_cost: "{3}{U}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11762::RULES.keywords, deck_limit: authored::card_11762::RULES.deck_limit }, effect: authored::card_11762::RULES.checked_effect(), triggers: authored::card_11762::RULES.triggers, activated: authored::card_11762::RULES.activated, enters: authored::card_11762::RULES.enters, entry: authored::card_11762::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_11762::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Palladia-Mors, the Ruiner", oracle_id: Some("4c2b10ba-1930-4da8-9570-c89b2e239e3e"), mana_cost: "{3}{R}{G}{W}", type_line: "Legendary Creature — Elder Dragon", oracle_keywords: &["Flying", "Vigilance", "Trample"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_11763::RULES.keywords, deck_limit: authored::card_11763::RULES.deck_limit }, effect: authored::card_11763::RULES.checked_effect(), triggers: authored::card_11763::RULES.triggers, activated: authored::card_11763::RULES.activated, enters: authored::card_11763::RULES.enters, entry: authored::card_11763::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 1, 0], generic: 3 }, rules: &authored::card_11763::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Patient Rebuilding", oracle_id: Some("df9fe645-6f7b-44a0-ab69-b68cb7e525cd"), mana_cost: "{3}{U}{U}", type_line: "Enchantment", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11764::RULES.keywords, deck_limit: authored::card_11764::RULES.deck_limit }, effect: authored::card_11764::RULES.checked_effect(), triggers: authored::card_11764::RULES.triggers, activated: authored::card_11764::RULES.activated, enters: authored::card_11764::RULES.enters, entry: authored::card_11764::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_11764::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Poison-Tip Archer", oracle_id: Some("d0e810bb-5f38-4045-a718-30d423c05659"), mana_cost: "{2}{B}{G}", type_line: "Creature — Elf Archer", oracle_keywords: &["Reach", "Deathtouch"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11765::RULES.keywords, deck_limit: authored::card_11765::RULES.deck_limit }, effect: authored::card_11765::RULES.checked_effect(), triggers: authored::card_11765::RULES.triggers, activated: authored::card_11765::RULES.activated, enters: authored::card_11765::RULES.enters, entry: authored::card_11765::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 2 }, rules: &authored::card_11765::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Psychic Corrosion", oracle_id: Some("328b42f1-d679-4f9c-80e3-38fe3b965d10"), mana_cost: "{2}{U}", type_line: "Enchantment", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11766::RULES.keywords, deck_limit: authored::card_11766::RULES.deck_limit }, effect: authored::card_11766::RULES.checked_effect(), triggers: authored::card_11766::RULES.triggers, activated: authored::card_11766::RULES.activated, enters: authored::card_11766::RULES.enters, entry: authored::card_11766::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_11766::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Psychic Symbiont", oracle_id: Some("34439fb2-0272-4624-aa4c-9ea439b60489"), mana_cost: "{4}{U}{B}", type_line: "Creature — Nightmare Horror", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11767::RULES.keywords, deck_limit: authored::card_11767::RULES.deck_limit }, effect: authored::card_11767::RULES.checked_effect(), triggers: authored::card_11767::RULES.triggers, activated: authored::card_11767::RULES.activated, enters: authored::card_11767::RULES.enters, entry: authored::card_11767::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_11767::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Regal Bloodlord", oracle_id: Some("ce9d3382-23ca-4d35-ad30-5e2b75517012"), mana_cost: "{3}{W}{B}", type_line: "Creature — Vampire Soldier", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11768::RULES.keywords, deck_limit: authored::card_11768::RULES.deck_limit }, effect: authored::card_11768::RULES.checked_effect(), triggers: authored::card_11768::RULES.triggers, activated: authored::card_11768::RULES.activated, enters: authored::card_11768::RULES.enters, entry: authored::card_11768::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_11768::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sai, Master Thopterist", oracle_id: Some("52241b9c-7a69-4176-9234-8bdab09d8e64"), mana_cost: "{2}{U}", type_line: "Legendary Creature — Human Artificer", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_11769::RULES.keywords, deck_limit: authored::card_11769::RULES.deck_limit }, effect: authored::card_11769::RULES.checked_effect(), triggers: authored::card_11769::RULES.triggers, activated: authored::card_11769::RULES.activated, enters: authored::card_11769::RULES.enters, entry: authored::card_11769::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_11769::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Salvager of Secrets", oracle_id: Some("3e400e13-6cae-45e6-b5cc-5b5f9d74dec5"), mana_cost: "{3}{U}{U}", type_line: "Creature — Merfolk Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11770::RULES.keywords, deck_limit: authored::card_11770::RULES.deck_limit }, effect: authored::card_11770::RULES.checked_effect(), triggers: authored::card_11770::RULES.triggers, activated: authored::card_11770::RULES.activated, enters: authored::card_11770::RULES.enters, entry: authored::card_11770::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_11770::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Satyr Enchanter", oracle_id: Some("aa321138-b1a7-4b8e-a2ca-b9ce65704e92"), mana_cost: "{1}{G}{W}", type_line: "Creature — Satyr Druid", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11771::RULES.keywords, deck_limit: authored::card_11771::RULES.deck_limit }, effect: authored::card_11771::RULES.checked_effect(), triggers: authored::card_11771::RULES.triggers, activated: authored::card_11771::RULES.activated, enters: authored::card_11771::RULES.enters, entry: authored::card_11771::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_11771::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Scholar of Stars", oracle_id: Some("0753aee4-33db-48c5-9854-16a9d91535b2"), mana_cost: "{3}{U}", type_line: "Creature — Human Artificer", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11772::RULES.keywords, deck_limit: authored::card_11772::RULES.deck_limit }, effect: authored::card_11772::RULES.checked_effect(), triggers: authored::card_11772::RULES.triggers, activated: authored::card_11772::RULES.activated, enters: authored::card_11772::RULES.enters, entry: authored::card_11772::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_11772::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sift", oracle_id: Some("6e060984-2015-4dc4-b53d-ab6bf2abdacc"), mana_cost: "{3}{U}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11773::RULES.keywords, deck_limit: authored::card_11773::RULES.deck_limit }, effect: authored::card_11773::RULES.checked_effect(), triggers: authored::card_11773::RULES.triggers, activated: authored::card_11773::RULES.activated, enters: authored::card_11773::RULES.enters, entry: authored::card_11773::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_11773::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Skilled Animator", oracle_id: Some("6e51a0b2-e07f-4c9d-b055-dd1dcd2e29d4"), mana_cost: "{2}{U}", type_line: "Creature — Human Artificer", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11774::RULES.keywords, deck_limit: authored::card_11774::RULES.deck_limit }, effect: authored::card_11774::RULES.checked_effect(), triggers: authored::card_11774::RULES.triggers, activated: authored::card_11774::RULES.activated, enters: authored::card_11774::RULES.enters, entry: authored::card_11774::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_11774::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Skyrider Patrol", oracle_id: Some("104386d9-93b4-4a18-86d5-68718b474f4a"), mana_cost: "{2}{G}{U}", type_line: "Creature — Elf Scout", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11775::RULES.keywords, deck_limit: authored::card_11775::RULES.deck_limit }, effect: authored::card_11775::RULES.checked_effect(), triggers: authored::card_11775::RULES.triggers, activated: authored::card_11775::RULES.activated, enters: authored::card_11775::RULES.enters, entry: authored::card_11775::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_11775::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sleep", oracle_id: Some("9b93ff69-f195-4d72-8e1d-574c3e53bca8"), mana_cost: "{2}{U}{U}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11776::RULES.keywords, deck_limit: authored::card_11776::RULES.deck_limit }, effect: authored::card_11776::RULES.checked_effect(), triggers: authored::card_11776::RULES.triggers, activated: authored::card_11776::RULES.activated, enters: authored::card_11776::RULES.enters, entry: authored::card_11776::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_11776::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Supreme Phantom", oracle_id: Some("9c5f4d02-eedb-4c6c-9f13-1b7a45382483"), mana_cost: "{1}{U}", type_line: "Creature — Spirit", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11777::RULES.keywords, deck_limit: authored::card_11777::RULES.deck_limit }, effect: authored::card_11777::RULES.checked_effect(), triggers: authored::card_11777::RULES.triggers, activated: authored::card_11777::RULES.activated, enters: authored::card_11777::RULES.enters, entry: authored::card_11777::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_11777::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Surge Mare", oracle_id: Some("8342de86-5b11-486d-8012-f0f9d2ded8c4"), mana_cost: "{U}{U}", type_line: "Creature — Horse Fish", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11778::RULES.keywords, deck_limit: authored::card_11778::RULES.deck_limit }, effect: authored::card_11778::RULES.checked_effect(), triggers: authored::card_11778::RULES.triggers, activated: authored::card_11778::RULES.activated, enters: authored::card_11778::RULES.enters, entry: authored::card_11778::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_11778::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Switcheroo", oracle_id: Some("68227969-39cf-42cf-b3b8-cf8a04647d7e"), mana_cost: "{4}{U}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11779::RULES.keywords, deck_limit: authored::card_11779::RULES.deck_limit }, effect: authored::card_11779::RULES.checked_effect(), triggers: authored::card_11779::RULES.triggers, activated: authored::card_11779::RULES.activated, enters: authored::card_11779::RULES.enters, entry: authored::card_11779::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_11779::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tezzeret, Artifice Master", oracle_id: Some("e22824cf-07a1-4c83-b6c4-9d8fcff3892f"), mana_cost: "{3}{U}{U}", type_line: "Legendary Planeswalker — Tezzeret", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_11780::RULES.keywords, deck_limit: authored::card_11780::RULES.deck_limit }, effect: authored::card_11780::RULES.checked_effect(), triggers: authored::card_11780::RULES.triggers, activated: authored::card_11780::RULES.activated, enters: authored::card_11780::RULES.enters, entry: authored::card_11780::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_11780::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tezzeret, Cruel Machinist", oracle_id: Some("e5a95145-dc29-4bfc-bb14-b7a269268366"), mana_cost: "{4}{U}{U}", type_line: "Legendary Planeswalker — Tezzeret", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_11781::RULES.keywords, deck_limit: authored::card_11781::RULES.deck_limit }, effect: authored::card_11781::RULES.checked_effect(), triggers: authored::card_11781::RULES.triggers, activated: authored::card_11781::RULES.activated, enters: authored::card_11781::RULES.enters, entry: authored::card_11781::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_11781::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tolarian Scholar", oracle_id: Some("8a268636-75d5-4631-8272-8b001f569db5"), mana_cost: "{2}{U}", type_line: "Creature — Human Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11782::RULES.keywords, deck_limit: authored::card_11782::RULES.deck_limit }, effect: authored::card_11782::RULES.checked_effect(), triggers: authored::card_11782::RULES.triggers, activated: authored::card_11782::RULES.activated, enters: authored::card_11782::RULES.enters, entry: authored::card_11782::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_11782::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Uncomfortable Chill", oracle_id: Some("d6596336-8177-4475-95b9-a21858563276"), mana_cost: "{2}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11783::RULES.keywords, deck_limit: authored::card_11783::RULES.deck_limit }, effect: authored::card_11783::RULES.checked_effect(), triggers: authored::card_11783::RULES.triggers, activated: authored::card_11783::RULES.activated, enters: authored::card_11783::RULES.enters, entry: authored::card_11783::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_11783::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vaevictis Asmadi, the Dire", oracle_id: Some("c42ce2e9-4dfe-468a-8f41-49e187cb91d4"), mana_cost: "{3}{B}{R}{G}", type_line: "Legendary Creature — Elder Dragon", oracle_keywords: &["Flying"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_11784::RULES.keywords, deck_limit: authored::card_11784::RULES.deck_limit }, effect: authored::card_11784::RULES.checked_effect(), triggers: authored::card_11784::RULES.triggers, activated: authored::card_11784::RULES.activated, enters: authored::card_11784::RULES.enters, entry: authored::card_11784::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 1, 1, 0], generic: 3 }, rules: &authored::card_11784::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Waterknot", oracle_id: Some("002100cd-1ab1-44da-93a0-1269d47a712a"), mana_cost: "{1}{U}{U}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11785::RULES.keywords, deck_limit: authored::card_11785::RULES.deck_limit }, effect: authored::card_11785::RULES.checked_effect(), triggers: authored::card_11785::RULES.triggers, activated: authored::card_11785::RULES.activated, enters: authored::card_11785::RULES.enters, entry: authored::card_11785::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_11785::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Windreader Sphinx", oracle_id: Some("5e038a3a-fbab-46c2-8773-1327d953da16"), mana_cost: "{5}{U}{U}", type_line: "Creature — Sphinx", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11786::RULES.keywords, deck_limit: authored::card_11786::RULES.deck_limit }, effect: authored::card_11786::RULES.checked_effect(), triggers: authored::card_11786::RULES.triggers, activated: authored::card_11786::RULES.activated, enters: authored::card_11786::RULES.enters, entry: authored::card_11786::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_11786::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Abnormal Endurance", oracle_id: Some("edbf1b87-2d1e-47e6-a04e-a2b1646af7d9"), mana_cost: "{1}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11787::RULES.keywords, deck_limit: authored::card_11787::RULES.deck_limit }, effect: authored::card_11787::RULES.checked_effect(), triggers: authored::card_11787::RULES.triggers, activated: authored::card_11787::RULES.activated, enters: authored::card_11787::RULES.enters, entry: authored::card_11787::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_11787::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Alpine Moon", oracle_id: Some("8b46b50c-f824-4c4e-86de-38065c6f9a64"), mana_cost: "{R}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11788::RULES.keywords, deck_limit: authored::card_11788::RULES.deck_limit }, effect: authored::card_11788::RULES.checked_effect(), triggers: authored::card_11788::RULES.triggers, activated: authored::card_11788::RULES.activated, enters: authored::card_11788::RULES.enters, entry: authored::card_11788::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_11788::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Apex of Power", oracle_id: Some("d06eedb4-bd5a-4864-9505-a570a745d165"), mana_cost: "{7}{R}{R}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11789::RULES.keywords, deck_limit: authored::card_11789::RULES.deck_limit }, effect: authored::card_11789::RULES.checked_effect(), triggers: authored::card_11789::RULES.triggers, activated: authored::card_11789::RULES.activated, enters: authored::card_11789::RULES.enters, entry: authored::card_11789::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 3, 0, 0], generic: 7 }, rules: &authored::card_11789::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Arisen Gorgon", oracle_id: Some("69858691-1190-4454-af0a-87c2ac4ab6ec"), mana_cost: "{1}{B}{B}", type_line: "Creature — Zombie Gorgon", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11790::RULES.keywords, deck_limit: authored::card_11790::RULES.deck_limit }, effect: authored::card_11790::RULES.checked_effect(), triggers: authored::card_11790::RULES.triggers, activated: authored::card_11790::RULES.activated, enters: authored::card_11790::RULES.enters, entry: authored::card_11790::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 1 }, rules: &authored::card_11790::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Banefire", oracle_id: Some("5eff8a06-e0d6-435a-a7c0-db9f9d98636a"), mana_cost: "{X}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11791::RULES.keywords, deck_limit: authored::card_11791::RULES.deck_limit }, effect: authored::card_11791::RULES.checked_effect(), triggers: authored::card_11791::RULES.triggers, activated: authored::card_11791::RULES.activated, enters: authored::card_11791::RULES.enters, entry: authored::card_11791::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_11791::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Blood Divination", oracle_id: Some("c1cf9d74-e700-456a-9e5a-1c4df22db268"), mana_cost: "{3}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11792::RULES.keywords, deck_limit: authored::card_11792::RULES.deck_limit }, effect: authored::card_11792::RULES.checked_effect(), triggers: authored::card_11792::RULES.triggers, activated: authored::card_11792::RULES.activated, enters: authored::card_11792::RULES.enters, entry: authored::card_11792::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_11792::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Boggart Brute", oracle_id: Some("880793a2-84b0-4ae1-9bb8-6e942e3dc723"), mana_cost: "{2}{R}", type_line: "Creature — Goblin Warrior", oracle_keywords: &["Menace"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11793::RULES.keywords, deck_limit: authored::card_11793::RULES.deck_limit }, effect: authored::card_11793::RULES.checked_effect(), triggers: authored::card_11793::RULES.triggers, activated: authored::card_11793::RULES.activated, enters: authored::card_11793::RULES.enters, entry: authored::card_11793::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_11793::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bone Dragon", oracle_id: Some("51926430-b98a-424d-9347-c36938132825"), mana_cost: "{3}{B}{B}", type_line: "Creature — Dragon Skeleton", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11794::RULES.keywords, deck_limit: authored::card_11794::RULES.deck_limit }, effect: authored::card_11794::RULES.checked_effect(), triggers: authored::card_11794::RULES.triggers, activated: authored::card_11794::RULES.activated, enters: authored::card_11794::RULES.enters, entry: authored::card_11794::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 3 }, rules: &authored::card_11794::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Catalyst Elemental", oracle_id: Some("7779525d-080d-4669-bb65-af532bf0983e"), mana_cost: "{2}{R}", type_line: "Creature — Elemental", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11795::RULES.keywords, deck_limit: authored::card_11795::RULES.deck_limit }, effect: authored::card_11795::RULES.checked_effect(), triggers: authored::card_11795::RULES.triggers, activated: authored::card_11795::RULES.activated, enters: authored::card_11795::RULES.enters, entry: authored::card_11795::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_11795::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dark-Dweller Oracle", oracle_id: Some("17917b7a-2b2b-4a96-a21e-10cd91375660"), mana_cost: "{1}{R}", type_line: "Creature — Goblin Shaman", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11796::RULES.keywords, deck_limit: authored::card_11796::RULES.deck_limit }, effect: authored::card_11796::RULES.checked_effect(), triggers: authored::card_11796::RULES.triggers, activated: authored::card_11796::RULES.activated, enters: authored::card_11796::RULES.enters, entry: authored::card_11796::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_11796::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Demanding Dragon", oracle_id: Some("c8f1e3bd-bbf0-4750-b054-03553fc61850"), mana_cost: "{3}{R}{R}", type_line: "Creature — Dragon", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11797::RULES.keywords, deck_limit: authored::card_11797::RULES.deck_limit }, effect: authored::card_11797::RULES.checked_effect(), triggers: authored::card_11797::RULES.triggers, activated: authored::card_11797::RULES.activated, enters: authored::card_11797::RULES.enters, entry: authored::card_11797::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_11797::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Demon of Catastrophes", oracle_id: Some("2e0b838d-c858-4aa5-999e-c4ef9d29571b"), mana_cost: "{2}{B}{B}", type_line: "Creature — Demon", oracle_keywords: &["Flying", "Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11798::RULES.keywords, deck_limit: authored::card_11798::RULES.deck_limit }, effect: authored::card_11798::RULES.checked_effect(), triggers: authored::card_11798::RULES.triggers, activated: authored::card_11798::RULES.activated, enters: authored::card_11798::RULES.enters, entry: authored::card_11798::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 2 }, rules: &authored::card_11798::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dismissive Pyromancer", oracle_id: Some("f040310d-d6ac-4d77-9f76-ca325eddf306"), mana_cost: "{1}{R}", type_line: "Creature — Human Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11799::RULES.keywords, deck_limit: authored::card_11799::RULES.deck_limit }, effect: authored::card_11799::RULES.checked_effect(), triggers: authored::card_11799::RULES.triggers, activated: authored::card_11799::RULES.activated, enters: authored::card_11799::RULES.enters, entry: authored::card_11799::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_11799::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Doublecast", oracle_id: Some("946675f5-8998-4f1b-934b-85ffe6e2f002"), mana_cost: "{R}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11800::RULES.keywords, deck_limit: authored::card_11800::RULES.deck_limit }, effect: authored::card_11800::RULES.checked_effect(), triggers: authored::card_11800::RULES.triggers, activated: authored::card_11800::RULES.activated, enters: authored::card_11800::RULES.enters, entry: authored::card_11800::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 0 }, rules: &authored::card_11800::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dragon Egg", oracle_id: Some("8f561498-66e7-4cbf-8cb9-e6fd4717993d"), mana_cost: "{2}{R}", type_line: "Creature — Dragon Egg", oracle_keywords: &["Defender"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11801::RULES.keywords, deck_limit: authored::card_11801::RULES.deck_limit }, effect: authored::card_11801::RULES.checked_effect(), triggers: authored::card_11801::RULES.triggers, activated: authored::card_11801::RULES.activated, enters: authored::card_11801::RULES.enters, entry: authored::card_11801::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_11801::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Electrify", oracle_id: Some("da952213-9a3c-4e13-bc5a-55d1e5dbaa5b"), mana_cost: "{3}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11802::RULES.keywords, deck_limit: authored::card_11802::RULES.deck_limit }, effect: authored::card_11802::RULES.checked_effect(), triggers: authored::card_11802::RULES.triggers, activated: authored::card_11802::RULES.activated, enters: authored::card_11802::RULES.enters, entry: authored::card_11802::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_11802::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fell Specter", oracle_id: Some("d655a1c9-b84d-4069-a2ca-3aa0dacab3e1"), mana_cost: "{3}{B}", type_line: "Creature — Specter", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11803::RULES.keywords, deck_limit: authored::card_11803::RULES.deck_limit }, effect: authored::card_11803::RULES.checked_effect(), triggers: authored::card_11803::RULES.triggers, activated: authored::card_11803::RULES.activated, enters: authored::card_11803::RULES.enters, entry: authored::card_11803::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_11803::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fiery Finish", oracle_id: Some("afa3eb61-624c-4abe-bf1e-58fa3b4c14a6"), mana_cost: "{4}{R}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11804::RULES.keywords, deck_limit: authored::card_11804::RULES.deck_limit }, effect: authored::card_11804::RULES.checked_effect(), triggers: authored::card_11804::RULES.triggers, activated: authored::card_11804::RULES.activated, enters: authored::card_11804::RULES.enters, entry: authored::card_11804::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 4 }, rules: &authored::card_11804::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fraying Omnipotence", oracle_id: Some("3b00068d-ad07-417c-bbb3-5f980615fb06"), mana_cost: "{3}{B}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11805::RULES.keywords, deck_limit: authored::card_11805::RULES.deck_limit }, effect: authored::card_11805::RULES.checked_effect(), triggers: authored::card_11805::RULES.triggers, activated: authored::card_11805::RULES.activated, enters: authored::card_11805::RULES.enters, entry: authored::card_11805::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 3 }, rules: &authored::card_11805::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Goblin Instigator", oracle_id: Some("8b022754-6d16-470e-b754-4df6e4f4709e"), mana_cost: "{1}{R}", type_line: "Creature — Goblin Rogue", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11806::RULES.keywords, deck_limit: authored::card_11806::RULES.deck_limit }, effect: authored::card_11806::RULES.checked_effect(), triggers: authored::card_11806::RULES.triggers, activated: authored::card_11806::RULES.activated, enters: authored::card_11806::RULES.enters, entry: authored::card_11806::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_11806::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Goblin Motivator", oracle_id: Some("df67597f-42a8-4fa7-b426-d7db8b384445"), mana_cost: "{R}", type_line: "Creature — Goblin Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11807::RULES.keywords, deck_limit: authored::card_11807::RULES.deck_limit }, effect: authored::card_11807::RULES.checked_effect(), triggers: authored::card_11807::RULES.triggers, activated: authored::card_11807::RULES.activated, enters: authored::card_11807::RULES.enters, entry: authored::card_11807::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_11807::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Goblin Trashmaster", oracle_id: Some("0283bf5e-ddf2-4a4a-a7cf-d3e27eed7e7d"), mana_cost: "{2}{R}{R}", type_line: "Creature — Goblin Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11808::RULES.keywords, deck_limit: authored::card_11808::RULES.deck_limit }, effect: authored::card_11808::RULES.checked_effect(), triggers: authored::card_11808::RULES.triggers, activated: authored::card_11808::RULES.activated, enters: authored::card_11808::RULES.enters, entry: authored::card_11808::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 2 }, rules: &authored::card_11808::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Grasping Scoundrel", oracle_id: Some("d8c3298f-da96-46ee-8b46-ce1d0df95f62"), mana_cost: "{B}", type_line: "Creature — Human Pirate", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11809::RULES.keywords, deck_limit: authored::card_11809::RULES.deck_limit }, effect: authored::card_11809::RULES.checked_effect(), triggers: authored::card_11809::RULES.triggers, activated: authored::card_11809::RULES.activated, enters: authored::card_11809::RULES.enters, entry: authored::card_11809::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_11809::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Graveyard Marshal", oracle_id: Some("216c5a72-ef87-4ada-bf52-437e50874be5"), mana_cost: "{B}{B}", type_line: "Creature — Zombie Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11810::RULES.keywords, deck_limit: authored::card_11810::RULES.deck_limit }, effect: authored::card_11810::RULES.checked_effect(), triggers: authored::card_11810::RULES.triggers, activated: authored::card_11810::RULES.activated, enters: authored::card_11810::RULES.enters, entry: authored::card_11810::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 0 }, rules: &authored::card_11810::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Havoc Devils", oracle_id: Some("be1c2607-091a-41e7-ae4c-73c7e5689739"), mana_cost: "{2}{R}{R}", type_line: "Creature — Devil", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11811::RULES.keywords, deck_limit: authored::card_11811::RULES.deck_limit }, effect: authored::card_11811::RULES.checked_effect(), triggers: authored::card_11811::RULES.triggers, activated: authored::card_11811::RULES.activated, enters: authored::card_11811::RULES.enters, entry: authored::card_11811::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 2 }, rules: &authored::card_11811::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hired Blade", oracle_id: Some("fed32c9c-7458-4143-b0b2-45ca23ba25ee"), mana_cost: "{2}{B}", type_line: "Creature — Human Assassin", oracle_keywords: &["Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11812::RULES.keywords, deck_limit: authored::card_11812::RULES.deck_limit }, effect: authored::card_11812::RULES.checked_effect(), triggers: authored::card_11812::RULES.triggers, activated: authored::card_11812::RULES.activated, enters: authored::card_11812::RULES.enters, entry: authored::card_11812::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_11812::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Infectious Horror", oracle_id: Some("0931206b-eed2-40d0-9496-5ecefc7f8f90"), mana_cost: "{3}{B}", type_line: "Creature — Zombie Horror", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11813::RULES.keywords, deck_limit: authored::card_11813::RULES.deck_limit }, effect: authored::card_11813::RULES.checked_effect(), triggers: authored::card_11813::RULES.triggers, activated: authored::card_11813::RULES.activated, enters: authored::card_11813::RULES.enters, entry: authored::card_11813::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_11813::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Infernal Reckoning", oracle_id: Some("32aa920c-0d91-4bc9-803c-d13857688d10"), mana_cost: "{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11814::RULES.keywords, deck_limit: authored::card_11814::RULES.deck_limit }, effect: authored::card_11814::RULES.checked_effect(), triggers: authored::card_11814::RULES.triggers, activated: authored::card_11814::RULES.activated, enters: authored::card_11814::RULES.enters, entry: authored::card_11814::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_11814::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Inferno Hellion", oracle_id: Some("68c88a4c-8c2b-4e6f-b835-7e269eb073c8"), mana_cost: "{3}{R}", type_line: "Creature — Hellion", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11815::RULES.keywords, deck_limit: authored::card_11815::RULES.deck_limit }, effect: authored::card_11815::RULES.checked_effect(), triggers: authored::card_11815::RULES.triggers, activated: authored::card_11815::RULES.activated, enters: authored::card_11815::RULES.enters, entry: authored::card_11815::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_11815::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Isareth the Awakener", oracle_id: Some("7af0e2da-9163-42d9-bf69-439cc61cd28d"), mana_cost: "{1}{B}{B}", type_line: "Legendary Creature — Human Wizard", oracle_keywords: &["Deathtouch"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_11816::RULES.keywords, deck_limit: authored::card_11816::RULES.deck_limit }, effect: authored::card_11816::RULES.checked_effect(), triggers: authored::card_11816::RULES.triggers, activated: authored::card_11816::RULES.activated, enters: authored::card_11816::RULES.enters, entry: authored::card_11816::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 1 }, rules: &authored::card_11816::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lava Axe", oracle_id: Some("387b6b07-a283-412d-94c3-f7f1dc76e858"), mana_cost: "{4}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11817::RULES.keywords, deck_limit: authored::card_11817::RULES.deck_limit }, effect: authored::card_11817::RULES.checked_effect(), triggers: authored::card_11817::RULES.triggers, activated: authored::card_11817::RULES.activated, enters: authored::card_11817::RULES.enters, entry: authored::card_11817::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 4 }, rules: &authored::card_11817::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lich's Caress", oracle_id: Some("01b3af6d-ab7d-4137-a94a-1cf2cbfd9d44"), mana_cost: "{3}{B}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11818::RULES.keywords, deck_limit: authored::card_11818::RULES.deck_limit }, effect: authored::card_11818::RULES.checked_effect(), triggers: authored::card_11818::RULES.triggers, activated: authored::card_11818::RULES.activated, enters: authored::card_11818::RULES.enters, entry: authored::card_11818::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 3 }, rules: &authored::card_11818::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lightning Mare", oracle_id: Some("7c7948c6-5144-4df0-8e33-117710ae00af"), mana_cost: "{R}{R}", type_line: "Creature — Elemental Horse", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11819::RULES.keywords, deck_limit: authored::card_11819::RULES.deck_limit }, effect: authored::card_11819::RULES.checked_effect(), triggers: authored::card_11819::RULES.triggers, activated: authored::card_11819::RULES.activated, enters: authored::card_11819::RULES.enters, entry: authored::card_11819::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 0 }, rules: &authored::card_11819::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Liliana's Contract", oracle_id: Some("6858702a-e563-4dcb-a50d-65406cea7c86"), mana_cost: "{3}{B}{B}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11820::RULES.keywords, deck_limit: authored::card_11820::RULES.deck_limit }, effect: authored::card_11820::RULES.checked_effect(), triggers: authored::card_11820::RULES.triggers, activated: authored::card_11820::RULES.activated, enters: authored::card_11820::RULES.enters, entry: authored::card_11820::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 3 }, rules: &authored::card_11820::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Liliana's Spoils", oracle_id: Some("751da0fa-0ab1-4b8c-81bb-d86a0a280ac4"), mana_cost: "{3}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11821::RULES.keywords, deck_limit: authored::card_11821::RULES.deck_limit }, effect: authored::card_11821::RULES.checked_effect(), triggers: authored::card_11821::RULES.triggers, activated: authored::card_11821::RULES.activated, enters: authored::card_11821::RULES.enters, entry: authored::card_11821::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_11821::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Liliana, Untouched by Death", oracle_id: Some("4f66489c-5a19-40ad-9126-461fa8231f1b"), mana_cost: "{2}{B}{B}", type_line: "Legendary Planeswalker — Liliana", oracle_keywords: &["Mill"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_11822::RULES.keywords, deck_limit: authored::card_11822::RULES.deck_limit }, effect: authored::card_11822::RULES.checked_effect(), triggers: authored::card_11822::RULES.triggers, activated: authored::card_11822::RULES.activated, enters: authored::card_11822::RULES.enters, entry: authored::card_11822::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 2 }, rules: &authored::card_11822::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Liliana, the Necromancer", oracle_id: Some("f3ad60a6-05d0-48a1-a804-7900d306d613"), mana_cost: "{3}{B}{B}", type_line: "Legendary Planeswalker — Liliana", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_11823::RULES.keywords, deck_limit: authored::card_11823::RULES.deck_limit }, effect: authored::card_11823::RULES.checked_effect(), triggers: authored::card_11823::RULES.triggers, activated: authored::card_11823::RULES.activated, enters: authored::card_11823::RULES.enters, entry: authored::card_11823::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 3 }, rules: &authored::card_11823::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nightmare's Thirst", oracle_id: Some("9ecf56b9-1f36-4030-8333-1675ccc663d9"), mana_cost: "{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11824::RULES.keywords, deck_limit: authored::card_11824::RULES.deck_limit }, effect: authored::card_11824::RULES.checked_effect(), triggers: authored::card_11824::RULES.triggers, activated: authored::card_11824::RULES.activated, enters: authored::card_11824::RULES.enters, entry: authored::card_11824::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_11824::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Open the Graves", oracle_id: Some("28778958-a1f9-4fea-b551-c193d1257f18"), mana_cost: "{3}{B}{B}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11825::RULES.keywords, deck_limit: authored::card_11825::RULES.deck_limit }, effect: authored::card_11825::RULES.checked_effect(), triggers: authored::card_11825::RULES.triggers, activated: authored::card_11825::RULES.activated, enters: authored::card_11825::RULES.enters, entry: authored::card_11825::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 3 }, rules: &authored::card_11825::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Phylactery Lich", oracle_id: Some("520c4d88-34b6-4a26-81ca-65eb8b10461c"), mana_cost: "{B}{B}{B}", type_line: "Creature — Zombie", oracle_keywords: &["Indestructible"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11826::RULES.keywords, deck_limit: authored::card_11826::RULES.deck_limit }, effect: authored::card_11826::RULES.checked_effect(), triggers: authored::card_11826::RULES.triggers, activated: authored::card_11826::RULES.activated, enters: authored::card_11826::RULES.enters, entry: authored::card_11826::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 3, 0, 0, 0], generic: 0 }, rules: &authored::card_11826::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Plague Mare", oracle_id: Some("4cd096ac-dd67-4208-a3ad-8e6061b442c6"), mana_cost: "{1}{B}{B}", type_line: "Creature — Nightmare Horse", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11827::RULES.keywords, deck_limit: authored::card_11827::RULES.deck_limit }, effect: authored::card_11827::RULES.checked_effect(), triggers: authored::card_11827::RULES.triggers, activated: authored::card_11827::RULES.activated, enters: authored::card_11827::RULES.enters, entry: authored::card_11827::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 1 }, rules: &authored::card_11827::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Radiating Lightning", oracle_id: Some("9794f397-dd86-4cfe-a431-5f8d8c6b68ea"), mana_cost: "{3}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11828::RULES.keywords, deck_limit: authored::card_11828::RULES.deck_limit }, effect: authored::card_11828::RULES.checked_effect(), triggers: authored::card_11828::RULES.triggers, activated: authored::card_11828::RULES.activated, enters: authored::card_11828::RULES.enters, entry: authored::card_11828::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_11828::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ravenous Harpy", oracle_id: Some("e9ccec56-ec2b-4ab8-b929-6e4795711db9"), mana_cost: "{2}{B}", type_line: "Creature — Harpy", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11829::RULES.keywords, deck_limit: authored::card_11829::RULES.deck_limit }, effect: authored::card_11829::RULES.checked_effect(), triggers: authored::card_11829::RULES.triggers, activated: authored::card_11829::RULES.activated, enters: authored::card_11829::RULES.enters, entry: authored::card_11829::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_11829::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rise from the Grave", oracle_id: Some("4e769107-0f32-4181-9e57-ffebc2228d3a"), mana_cost: "{4}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11830::RULES.keywords, deck_limit: authored::card_11830::RULES.deck_limit }, effect: authored::card_11830::RULES.checked_effect(), triggers: authored::card_11830::RULES.triggers, activated: authored::card_11830::RULES.activated, enters: authored::card_11830::RULES.enters, entry: authored::card_11830::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_11830::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sarkhan's Dragonfire", oracle_id: Some("2a08d878-7816-4d0a-9532-4f2d3c8eee90"), mana_cost: "{3}{R}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11831::RULES.keywords, deck_limit: authored::card_11831::RULES.deck_limit }, effect: authored::card_11831::RULES.checked_effect(), triggers: authored::card_11831::RULES.triggers, activated: authored::card_11831::RULES.activated, enters: authored::card_11831::RULES.enters, entry: authored::card_11831::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_11831::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sarkhan's Unsealing", oracle_id: Some("c27c9514-7b5a-461a-a109-f8abafd83523"), mana_cost: "{3}{R}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11832::RULES.keywords, deck_limit: authored::card_11832::RULES.deck_limit }, effect: authored::card_11832::RULES.checked_effect(), triggers: authored::card_11832::RULES.triggers, activated: authored::card_11832::RULES.activated, enters: authored::card_11832::RULES.enters, entry: authored::card_11832::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_11832::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sarkhan's Whelp", oracle_id: Some("482f5fc8-ca3b-4280-8cf7-a1c55f8b9f12"), mana_cost: "{2}{R}", type_line: "Creature — Dragon", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11833::RULES.keywords, deck_limit: authored::card_11833::RULES.deck_limit }, effect: authored::card_11833::RULES.checked_effect(), triggers: authored::card_11833::RULES.triggers, activated: authored::card_11833::RULES.activated, enters: authored::card_11833::RULES.enters, entry: authored::card_11833::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_11833::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sarkhan, Dragonsoul", oracle_id: Some("c2c1e44c-2a19-466f-a6d5-4cb71a940b86"), mana_cost: "{4}{R}{R}", type_line: "Legendary Planeswalker — Sarkhan", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_11834::RULES.keywords, deck_limit: authored::card_11834::RULES.deck_limit }, effect: authored::card_11834::RULES.checked_effect(), triggers: authored::card_11834::RULES.triggers, activated: authored::card_11834::RULES.activated, enters: authored::card_11834::RULES.enters, entry: authored::card_11834::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 4 }, rules: &authored::card_11834::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sarkhan, Fireblood", oracle_id: Some("074cbe14-a0c8-4772-955a-b4052333d6ce"), mana_cost: "{1}{R}{R}", type_line: "Legendary Planeswalker — Sarkhan", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_11835::RULES.keywords, deck_limit: authored::card_11835::RULES.deck_limit }, effect: authored::card_11835::RULES.checked_effect(), triggers: authored::card_11835::RULES.triggers, activated: authored::card_11835::RULES.activated, enters: authored::card_11835::RULES.enters, entry: authored::card_11835::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 1 }, rules: &authored::card_11835::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Siegebreaker Giant", oracle_id: Some("fcd281e3-f336-449f-a887-4b98dc14dfe7"), mana_cost: "{3}{R}{R}", type_line: "Creature — Giant Warrior", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11836::RULES.keywords, deck_limit: authored::card_11836::RULES.deck_limit }, effect: authored::card_11836::RULES.checked_effect(), triggers: authored::card_11836::RULES.triggers, activated: authored::card_11836::RULES.activated, enters: authored::card_11836::RULES.enters, entry: authored::card_11836::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_11836::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Skymarch Bloodletter", oracle_id: Some("41684707-5118-45cf-892d-46b66045d026"), mana_cost: "{2}{B}", type_line: "Creature — Vampire Soldier", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11837::RULES.keywords, deck_limit: authored::card_11837::RULES.deck_limit }, effect: authored::card_11837::RULES.checked_effect(), triggers: authored::card_11837::RULES.triggers, activated: authored::card_11837::RULES.activated, enters: authored::card_11837::RULES.enters, entry: authored::card_11837::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_11837::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Smelt", oracle_id: Some("b5f4b732-099c-46e7-a03d-d8e4c78245b8"), mana_cost: "{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11838::RULES.keywords, deck_limit: authored::card_11838::RULES.deck_limit }, effect: authored::card_11838::RULES.checked_effect(), triggers: authored::card_11838::RULES.triggers, activated: authored::card_11838::RULES.activated, enters: authored::card_11838::RULES.enters, entry: authored::card_11838::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_11838::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sovereign's Bite", oracle_id: Some("13718d93-fe46-4a18-a511-88649ef1c9de"), mana_cost: "{1}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11839::RULES.keywords, deck_limit: authored::card_11839::RULES.deck_limit }, effect: authored::card_11839::RULES.checked_effect(), triggers: authored::card_11839::RULES.triggers, activated: authored::card_11839::RULES.activated, enters: authored::card_11839::RULES.enters, entry: authored::card_11839::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_11839::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sparktongue Dragon", oracle_id: Some("1817acd5-5ed0-47b8-8e56-4715a488867e"), mana_cost: "{3}{R}{R}", type_line: "Creature — Dragon", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11840::RULES.keywords, deck_limit: authored::card_11840::RULES.deck_limit }, effect: authored::card_11840::RULES.checked_effect(), triggers: authored::card_11840::RULES.triggers, activated: authored::card_11840::RULES.activated, enters: authored::card_11840::RULES.enters, entry: authored::card_11840::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_11840::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spit Flame", oracle_id: Some("f63278e0-3c67-421d-87ce-67725e5e74df"), mana_cost: "{2}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11841::RULES.keywords, deck_limit: authored::card_11841::RULES.deck_limit }, effect: authored::card_11841::RULES.checked_effect(), triggers: authored::card_11841::RULES.triggers, activated: authored::card_11841::RULES.activated, enters: authored::card_11841::RULES.enters, entry: authored::card_11841::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_11841::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stitcher's Supplier", oracle_id: Some("7fd61a18-6e4f-40c5-aa00-3d101ec1ec82"), mana_cost: "{B}", type_line: "Creature — Zombie", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11842::RULES.keywords, deck_limit: authored::card_11842::RULES.deck_limit }, effect: authored::card_11842::RULES.checked_effect(), triggers: authored::card_11842::RULES.triggers, activated: authored::card_11842::RULES.activated, enters: authored::card_11842::RULES.enters, entry: authored::card_11842::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_11842::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Strangling Spores", oracle_id: Some("444493a6-0f90-4847-9619-4ea8fbf7cf6f"), mana_cost: "{3}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11843::RULES.keywords, deck_limit: authored::card_11843::RULES.deck_limit }, effect: authored::card_11843::RULES.checked_effect(), triggers: authored::card_11843::RULES.triggers, activated: authored::card_11843::RULES.activated, enters: authored::card_11843::RULES.enters, entry: authored::card_11843::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_11843::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tattered Mummy", oracle_id: Some("066e7379-d439-41cb-a8c9-60964040b110"), mana_cost: "{1}{B}", type_line: "Creature — Zombie Jackal", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11844::RULES.keywords, deck_limit: authored::card_11844::RULES.deck_limit }, effect: authored::card_11844::RULES.checked_effect(), triggers: authored::card_11844::RULES.triggers, activated: authored::card_11844::RULES.activated, enters: authored::card_11844::RULES.enters, entry: authored::card_11844::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_11844::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thud", oracle_id: Some("5d2a9859-1353-4431-9343-f5999450acd1"), mana_cost: "{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11845::RULES.keywords, deck_limit: authored::card_11845::RULES.deck_limit }, effect: authored::card_11845::RULES.checked_effect(), triggers: authored::card_11845::RULES.triggers, activated: authored::card_11845::RULES.activated, enters: authored::card_11845::RULES.enters, entry: authored::card_11845::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_11845::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Trumpet Blast", oracle_id: Some("d3b408e7-4d39-47a3-b00c-846903f8ae77"), mana_cost: "{2}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11846::RULES.keywords, deck_limit: authored::card_11846::RULES.deck_limit }, effect: authored::card_11846::RULES.checked_effect(), triggers: authored::card_11846::RULES.triggers, activated: authored::card_11846::RULES.activated, enters: authored::card_11846::RULES.enters, entry: authored::card_11846::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_11846::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Two-Headed Zombie", oracle_id: Some("7e280770-9a8f-4445-84d2-3b9cac659136"), mana_cost: "{3}{B}", type_line: "Creature — Zombie", oracle_keywords: &["Menace"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11847::RULES.keywords, deck_limit: authored::card_11847::RULES.deck_limit }, effect: authored::card_11847::RULES.checked_effect(), triggers: authored::card_11847::RULES.triggers, activated: authored::card_11847::RULES.activated, enters: authored::card_11847::RULES.enters, entry: authored::card_11847::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_11847::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vampire Sovereign", oracle_id: Some("49c7b7c6-c8dc-4871-9103-b057d2034c3e"), mana_cost: "{3}{B}{B}", type_line: "Creature — Vampire Noble", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11848::RULES.keywords, deck_limit: authored::card_11848::RULES.deck_limit }, effect: authored::card_11848::RULES.checked_effect(), triggers: authored::card_11848::RULES.triggers, activated: authored::card_11848::RULES.activated, enters: authored::card_11848::RULES.enters, entry: authored::card_11848::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 3 }, rules: &authored::card_11848::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cinder Barrens", oracle_id: Some("f155a05f-9f5e-4875-a407-103b85ce30ee"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11849::RULES.keywords, deck_limit: authored::card_11849::RULES.deck_limit }, effect: authored::card_11849::RULES.checked_effect(), triggers: authored::card_11849::RULES.triggers, activated: authored::card_11849::RULES.activated, enters: authored::card_11849::RULES.enters, entry: authored::card_11849::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_11849::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Colossal Majesty", oracle_id: Some("cac95494-0db0-4bec-8665-998431a6f76b"), mana_cost: "{2}{G}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11850::RULES.keywords, deck_limit: authored::card_11850::RULES.deck_limit }, effect: authored::card_11850::RULES.checked_effect(), triggers: authored::card_11850::RULES.triggers, activated: authored::card_11850::RULES.activated, enters: authored::card_11850::RULES.enters, entry: authored::card_11850::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_11850::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Daggerback Basilisk", oracle_id: Some("ea4d30c7-7c39-46d5-9b71-a7ebc3e219a1"), mana_cost: "{2}{G}", type_line: "Creature — Basilisk", oracle_keywords: &["Deathtouch"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11851::RULES.keywords, deck_limit: authored::card_11851::RULES.deck_limit }, effect: authored::card_11851::RULES.checked_effect(), triggers: authored::card_11851::RULES.triggers, activated: authored::card_11851::RULES.activated, enters: authored::card_11851::RULES.enters, entry: authored::card_11851::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_11851::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Declare Dominance", oracle_id: Some("db640c5b-4548-44b1-a9cd-cc6838707dbb"), mana_cost: "{3}{G}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11852::RULES.keywords, deck_limit: authored::card_11852::RULES.deck_limit }, effect: authored::card_11852::RULES.checked_effect(), triggers: authored::card_11852::RULES.triggers, activated: authored::card_11852::RULES.activated, enters: authored::card_11852::RULES.enters, entry: authored::card_11852::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 3 }, rules: &authored::card_11852::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Detection Tower", oracle_id: Some("93695c16-c441-492d-af12-b57df9739846"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11853::RULES.keywords, deck_limit: authored::card_11853::RULES.deck_limit }, effect: authored::card_11853::RULES.checked_effect(), triggers: authored::card_11853::RULES.triggers, activated: authored::card_11853::RULES.activated, enters: authored::card_11853::RULES.enters, entry: authored::card_11853::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_11853::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Druid of Horns", oracle_id: Some("06c12fcc-1c08-40a0-a0da-e139c42f083f"), mana_cost: "{3}{G}", type_line: "Creature — Human Druid", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11854::RULES.keywords, deck_limit: authored::card_11854::RULES.deck_limit }, effect: authored::card_11854::RULES.checked_effect(), triggers: authored::card_11854::RULES.triggers, activated: authored::card_11854::RULES.activated, enters: authored::card_11854::RULES.enters, entry: authored::card_11854::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_11854::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dryad Greenseeker", oracle_id: Some("5c43c1d7-1899-45c1-992b-443873890d78"), mana_cost: "{1}{G}", type_line: "Creature — Dryad", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11855::RULES.keywords, deck_limit: authored::card_11855::RULES.deck_limit }, effect: authored::card_11855::RULES.checked_effect(), triggers: authored::card_11855::RULES.triggers, activated: authored::card_11855::RULES.activated, enters: authored::card_11855::RULES.enters, entry: authored::card_11855::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_11855::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Elvish Clancaller", oracle_id: Some("a8f5440e-5d4b-420a-8cfd-27a3c72be0d2"), mana_cost: "{G}{G}", type_line: "Creature — Elf Druid", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11856::RULES.keywords, deck_limit: authored::card_11856::RULES.deck_limit }, effect: authored::card_11856::RULES.checked_effect(), triggers: authored::card_11856::RULES.triggers, activated: authored::card_11856::RULES.activated, enters: authored::card_11856::RULES.enters, entry: authored::card_11856::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 0 }, rules: &authored::card_11856::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Elvish Rejuvenator", oracle_id: Some("71d14755-b81d-4aec-b94d-1637884a5844"), mana_cost: "{2}{G}", type_line: "Creature — Elf Druid", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11857::RULES.keywords, deck_limit: authored::card_11857::RULES.deck_limit }, effect: authored::card_11857::RULES.checked_effect(), triggers: authored::card_11857::RULES.triggers, activated: authored::card_11857::RULES.activated, enters: authored::card_11857::RULES.enters, entry: authored::card_11857::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_11857::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Forsaken Sanctuary", oracle_id: Some("941b0dd1-0df2-48ee-8829-615e9c3177a7"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11858::RULES.keywords, deck_limit: authored::card_11858::RULES.deck_limit }, effect: authored::card_11858::RULES.checked_effect(), triggers: authored::card_11858::RULES.triggers, activated: authored::card_11858::RULES.activated, enters: authored::card_11858::RULES.enters, entry: authored::card_11858::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_11858::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Foul Orchard", oracle_id: Some("ad6a2776-801f-4743-8268-6d654122171e"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11859::RULES.keywords, deck_limit: authored::card_11859::RULES.deck_limit }, effect: authored::card_11859::RULES.checked_effect(), triggers: authored::card_11859::RULES.triggers, activated: authored::card_11859::RULES.activated, enters: authored::card_11859::RULES.enters, entry: authored::card_11859::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_11859::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ghastbark Twins", oracle_id: Some("bdd0d01d-b9f2-4c3f-9b3b-04e122013de5"), mana_cost: "{5}{G}{G}", type_line: "Creature — Treefolk", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11860::RULES.keywords, deck_limit: authored::card_11860::RULES.deck_limit }, effect: authored::card_11860::RULES.checked_effect(), triggers: authored::card_11860::RULES.triggers, activated: authored::card_11860::RULES.activated, enters: authored::card_11860::RULES.enters, entry: authored::card_11860::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 5 }, rules: &authored::card_11860::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ghirapur Guide", oracle_id: Some("92d5bb7e-08ba-448e-8763-f47c89505e80"), mana_cost: "{2}{G}", type_line: "Creature — Elf Scout", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11861::RULES.keywords, deck_limit: authored::card_11861::RULES.deck_limit }, effect: authored::card_11861::RULES.checked_effect(), triggers: authored::card_11861::RULES.triggers, activated: authored::card_11861::RULES.activated, enters: authored::card_11861::RULES.enters, entry: authored::card_11861::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_11861::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Giant Spider", oracle_id: Some("e740ce2f-2134-473c-afa1-1b6d2d1e38ef"), mana_cost: "{3}{G}", type_line: "Creature — Spider", oracle_keywords: &["Reach"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11862::RULES.keywords, deck_limit: authored::card_11862::RULES.deck_limit }, effect: authored::card_11862::RULES.checked_effect(), triggers: authored::card_11862::RULES.triggers, activated: authored::card_11862::RULES.activated, enters: authored::card_11862::RULES.enters, entry: authored::card_11862::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_11862::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Goreclaw, Terror of Qal Sisma", oracle_id: Some("befb211f-37ca-4083-98d4-9ff1f28be3f2"), mana_cost: "{3}{G}", type_line: "Legendary Creature — Bear", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_11863::RULES.keywords, deck_limit: authored::card_11863::RULES.deck_limit }, effect: authored::card_11863::RULES.checked_effect(), triggers: authored::card_11863::RULES.triggers, activated: authored::card_11863::RULES.activated, enters: authored::card_11863::RULES.enters, entry: authored::card_11863::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_11863::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Highland Game", oracle_id: Some("0e0d40a6-e0a4-4fb2-be72-314f7d66b7eb"), mana_cost: "{1}{G}", type_line: "Creature — Elk", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11864::RULES.keywords, deck_limit: authored::card_11864::RULES.deck_limit }, effect: authored::card_11864::RULES.checked_effect(), triggers: authored::card_11864::RULES.triggers, activated: authored::card_11864::RULES.activated, enters: authored::card_11864::RULES.enters, entry: authored::card_11864::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_11864::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Highland Lake", oracle_id: Some("c643365a-4255-4d23-adb9-0f8b456f0838"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11865::RULES.keywords, deck_limit: authored::card_11865::RULES.deck_limit }, effect: authored::card_11865::RULES.checked_effect(), triggers: authored::card_11865::RULES.triggers, activated: authored::card_11865::RULES.activated, enters: authored::card_11865::RULES.enters, entry: authored::card_11865::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_11865::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hungering Hydra", oracle_id: Some("d1dde190-8124-4590-9507-801ea4c8cde3"), mana_cost: "{X}{G}", type_line: "Creature — Hydra", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11866::RULES.keywords, deck_limit: authored::card_11866::RULES.deck_limit }, effect: authored::card_11866::RULES.checked_effect(), triggers: authored::card_11866::RULES.triggers, activated: authored::card_11866::RULES.activated, enters: authored::card_11866::RULES.enters, entry: authored::card_11866::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_11866::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Meandering River", oracle_id: Some("2d9663be-c466-4191-85e2-a69ce0965432"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11867::RULES.keywords, deck_limit: authored::card_11867::RULES.deck_limit }, effect: authored::card_11867::RULES.checked_effect(), triggers: authored::card_11867::RULES.triggers, activated: authored::card_11867::RULES.activated, enters: authored::card_11867::RULES.enters, entry: authored::card_11867::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_11867::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Naturalize", oracle_id: Some("bdb3ca68-ec1f-4e16-81cc-d23f8f52c728"), mana_cost: "{1}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11868::RULES.keywords, deck_limit: authored::card_11868::RULES.deck_limit }, effect: authored::card_11868::RULES.checked_effect(), triggers: authored::card_11868::RULES.triggers, activated: authored::card_11868::RULES.activated, enters: authored::card_11868::RULES.enters, entry: authored::card_11868::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_11868::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Prodigious Growth", oracle_id: Some("15d63e5d-dc4d-4e5f-8043-78039a49732b"), mana_cost: "{4}{G}{G}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11869::RULES.keywords, deck_limit: authored::card_11869::RULES.deck_limit }, effect: authored::card_11869::RULES.checked_effect(), triggers: authored::card_11869::RULES.triggers, activated: authored::card_11869::RULES.activated, enters: authored::card_11869::RULES.enters, entry: authored::card_11869::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 4 }, rules: &authored::card_11869::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Recollect", oracle_id: Some("5b38fafb-3999-46dc-928b-1677625c1943"), mana_cost: "{2}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11870::RULES.keywords, deck_limit: authored::card_11870::RULES.deck_limit }, effect: authored::card_11870::RULES.checked_effect(), triggers: authored::card_11870::RULES.triggers, activated: authored::card_11870::RULES.activated, enters: authored::card_11870::RULES.enters, entry: authored::card_11870::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_11870::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Reliquary Tower", oracle_id: Some("c23e5b80-08d2-4e24-9908-fe2aa4f30f6f"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11871::RULES.keywords, deck_limit: authored::card_11871::RULES.deck_limit }, effect: authored::card_11871::RULES.checked_effect(), triggers: authored::card_11871::RULES.triggers, activated: authored::card_11871::RULES.activated, enters: authored::card_11871::RULES.enters, entry: authored::card_11871::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_11871::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rhox Oracle", oracle_id: Some("d26d1cce-3bcf-48d4-abce-8b12ca7b7432"), mana_cost: "{4}{G}", type_line: "Creature — Rhino Monk", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11872::RULES.keywords, deck_limit: authored::card_11872::RULES.deck_limit }, effect: authored::card_11872::RULES.checked_effect(), triggers: authored::card_11872::RULES.triggers, activated: authored::card_11872::RULES.activated, enters: authored::card_11872::RULES.enters, entry: authored::card_11872::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_11872::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Runic Armasaur", oracle_id: Some("48e8ae59-a234-498e-9dae-bac8d1424ea5"), mana_cost: "{1}{G}{G}", type_line: "Creature — Dinosaur", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11873::RULES.keywords, deck_limit: authored::card_11873::RULES.deck_limit }, effect: authored::card_11873::RULES.checked_effect(), triggers: authored::card_11873::RULES.triggers, activated: authored::card_11873::RULES.activated, enters: authored::card_11873::RULES.enters, entry: authored::card_11873::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 1 }, rules: &authored::card_11873::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rupture Spire", oracle_id: Some("7eadffcb-1e15-44c1-b1db-78c71b8ec1ce"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11874::RULES.keywords, deck_limit: authored::card_11874::RULES.deck_limit }, effect: authored::card_11874::RULES.checked_effect(), triggers: authored::card_11874::RULES.triggers, activated: authored::card_11874::RULES.activated, enters: authored::card_11874::RULES.enters, entry: authored::card_11874::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_11874::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Scapeshift", oracle_id: Some("c235015e-a7a9-4f8d-bf4a-cf68b3847f83"), mana_cost: "{2}{G}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11875::RULES.keywords, deck_limit: authored::card_11875::RULES.deck_limit }, effect: authored::card_11875::RULES.checked_effect(), triggers: authored::card_11875::RULES.triggers, activated: authored::card_11875::RULES.activated, enters: authored::card_11875::RULES.enters, entry: authored::card_11875::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 2 }, rules: &authored::card_11875::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Skalla Wolf", oracle_id: Some("22da0659-7cd0-4277-b6d2-7d954dcd7729"), mana_cost: "{3}{G}{G}", type_line: "Creature — Wolf Spirit", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11876::RULES.keywords, deck_limit: authored::card_11876::RULES.deck_limit }, effect: authored::card_11876::RULES.checked_effect(), triggers: authored::card_11876::RULES.triggers, activated: authored::card_11876::RULES.activated, enters: authored::card_11876::RULES.enters, entry: authored::card_11876::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 3 }, rules: &authored::card_11876::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stone Quarry", oracle_id: Some("90bccf66-58ec-445d-ac96-c6013054a1b4"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11877::RULES.keywords, deck_limit: authored::card_11877::RULES.deck_limit }, effect: authored::card_11877::RULES.checked_effect(), triggers: authored::card_11877::RULES.triggers, activated: authored::card_11877::RULES.activated, enters: authored::card_11877::RULES.enters, entry: authored::card_11877::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_11877::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Submerged Boneyard", oracle_id: Some("f27d52e6-aab9-4f95-ae46-33d1173bf4fe"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11878::RULES.keywords, deck_limit: authored::card_11878::RULES.deck_limit }, effect: authored::card_11878::RULES.checked_effect(), triggers: authored::card_11878::RULES.triggers, activated: authored::card_11878::RULES.activated, enters: authored::card_11878::RULES.enters, entry: authored::card_11878::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_11878::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Talons of Wildwood", oracle_id: Some("2ff309e3-90e0-40e7-a277-3df057f8f198"), mana_cost: "{1}{G}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11879::RULES.keywords, deck_limit: authored::card_11879::RULES.deck_limit }, effect: authored::card_11879::RULES.checked_effect(), triggers: authored::card_11879::RULES.triggers, activated: authored::card_11879::RULES.activated, enters: authored::card_11879::RULES.enters, entry: authored::card_11879::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_11879::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thorn Lieutenant", oracle_id: Some("2b761ce6-4fb1-4f22-b51c-d9f25f62b39a"), mana_cost: "{1}{G}", type_line: "Creature — Elf Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11880::RULES.keywords, deck_limit: authored::card_11880::RULES.deck_limit }, effect: authored::card_11880::RULES.checked_effect(), triggers: authored::card_11880::RULES.triggers, activated: authored::card_11880::RULES.activated, enters: authored::card_11880::RULES.enters, entry: authored::card_11880::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_11880::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thornhide Wolves", oracle_id: Some("c5c221e6-dafe-4661-b920-3faed9551802"), mana_cost: "{4}{G}", type_line: "Creature — Wolf", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11881::RULES.keywords, deck_limit: authored::card_11881::RULES.deck_limit }, effect: authored::card_11881::RULES.checked_effect(), triggers: authored::card_11881::RULES.triggers, activated: authored::card_11881::RULES.activated, enters: authored::card_11881::RULES.enters, entry: authored::card_11881::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_11881::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Timber Gorge", oracle_id: Some("00b34fab-5a80-4a4d-b6cf-72479197677a"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11882::RULES.keywords, deck_limit: authored::card_11882::RULES.deck_limit }, effect: authored::card_11882::RULES.checked_effect(), triggers: authored::card_11882::RULES.triggers, activated: authored::card_11882::RULES.activated, enters: authored::card_11882::RULES.enters, entry: authored::card_11882::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_11882::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tranquil Expanse", oracle_id: Some("a5478263-47c9-447f-9c7a-c77ce0752947"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11883::RULES.keywords, deck_limit: authored::card_11883::RULES.deck_limit }, effect: authored::card_11883::RULES.checked_effect(), triggers: authored::card_11883::RULES.triggers, activated: authored::card_11883::RULES.activated, enters: authored::card_11883::RULES.enters, entry: authored::card_11883::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_11883::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ursine Champion", oracle_id: Some("4f142d99-8146-4b16-a2cc-ac03da19b960"), mana_cost: "{1}{G}", type_line: "Creature — Human Berserker", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11884::RULES.keywords, deck_limit: authored::card_11884::RULES.deck_limit }, effect: authored::card_11884::RULES.checked_effect(), triggers: authored::card_11884::RULES.triggers, activated: authored::card_11884::RULES.activated, enters: authored::card_11884::RULES.enters, entry: authored::card_11884::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_11884::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vigilant Baloth", oracle_id: Some("caf1bc69-a8d7-454b-9cc6-2e4d003776a8"), mana_cost: "{3}{G}{G}", type_line: "Creature — Beast", oracle_keywords: &["Vigilance"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11885::RULES.keywords, deck_limit: authored::card_11885::RULES.deck_limit }, effect: authored::card_11885::RULES.checked_effect(), triggers: authored::card_11885::RULES.triggers, activated: authored::card_11885::RULES.activated, enters: authored::card_11885::RULES.enters, entry: authored::card_11885::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 3 }, rules: &authored::card_11885::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vine Mare", oracle_id: Some("499c7ee3-08a3-4f40-809a-3f7087ab9b24"), mana_cost: "{2}{G}{G}", type_line: "Creature — Elemental Horse", oracle_keywords: &["Hexproof"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11886::RULES.keywords, deck_limit: authored::card_11886::RULES.deck_limit }, effect: authored::card_11886::RULES.checked_effect(), triggers: authored::card_11886::RULES.triggers, activated: authored::card_11886::RULES.activated, enters: authored::card_11886::RULES.enters, entry: authored::card_11886::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 2 }, rules: &authored::card_11886::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vivien of the Arkbow", oracle_id: Some("34fe53c2-8909-4786-b5c0-331de997ff81"), mana_cost: "{4}{G}{G}", type_line: "Legendary Planeswalker — Vivien", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_11887::RULES.keywords, deck_limit: authored::card_11887::RULES.deck_limit }, effect: authored::card_11887::RULES.checked_effect(), triggers: authored::card_11887::RULES.triggers, activated: authored::card_11887::RULES.activated, enters: authored::card_11887::RULES.enters, entry: authored::card_11887::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 4 }, rules: &authored::card_11887::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vivien's Invocation", oracle_id: Some("5e2b30d2-81e9-40cd-86dd-3ec5dd06ced0"), mana_cost: "{5}{G}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11888::RULES.keywords, deck_limit: authored::card_11888::RULES.deck_limit }, effect: authored::card_11888::RULES.checked_effect(), triggers: authored::card_11888::RULES.triggers, activated: authored::card_11888::RULES.activated, enters: authored::card_11888::RULES.enters, entry: authored::card_11888::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 5 }, rules: &authored::card_11888::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vivien's Jaguar", oracle_id: Some("32412a41-2929-4417-90bc-21c5659eeb72"), mana_cost: "{2}{G}", type_line: "Creature — Cat Spirit", oracle_keywords: &["Reach"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11889::RULES.keywords, deck_limit: authored::card_11889::RULES.deck_limit }, effect: authored::card_11889::RULES.checked_effect(), triggers: authored::card_11889::RULES.triggers, activated: authored::card_11889::RULES.activated, enters: authored::card_11889::RULES.enters, entry: authored::card_11889::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_11889::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wall of Vines", oracle_id: Some("51ce0158-c9a5-4fa5-9704-46ab02f01b86"), mana_cost: "{G}", type_line: "Creature — Plant Wall", oracle_keywords: &["Reach", "Defender"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11890::RULES.keywords, deck_limit: authored::card_11890::RULES.deck_limit }, effect: authored::card_11890::RULES.checked_effect(), triggers: authored::card_11890::RULES.triggers, activated: authored::card_11890::RULES.activated, enters: authored::card_11890::RULES.enters, entry: authored::card_11890::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_11890::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Woodland Stream", oracle_id: Some("e887fb3f-d4c9-4022-8f75-1de6ec94af96"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_11891::RULES.keywords, deck_limit: authored::card_11891::RULES.deck_limit }, effect: authored::card_11891::RULES.checked_effect(), triggers: authored::card_11891::RULES.triggers, activated: authored::card_11891::RULES.activated, enters: authored::card_11891::RULES.enters, entry: authored::card_11891::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_11891::RULES },
];
}
pub use cards::ENTRIES;
