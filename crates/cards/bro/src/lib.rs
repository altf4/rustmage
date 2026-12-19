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
pub(super) mod card_6686 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/aeronaut_cavalry.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6687 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/aeronaut_s_wings.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6688 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/air_marshal.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6689 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/airlift_chaplain.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6690 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/alloy_animist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6691 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/ambush_paratrooper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6692 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/arbalest_engineers.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6693 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/arcane_proxy.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype, Some(card) if card.index() == 6953) && RULES.extras.prototype_parent.is_none(), "prototype inset differs from provenance");
}
pub(super) mod card_6694 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/argivian_avenger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6695 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/argoth_sanctum_of_nature.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6696 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/argothian_opportunist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6697 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/argothian_sprite.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6698 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/arms_race.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6699 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/artificer_s_dragon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6700 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/ashnod_s_harvester.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6701 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/ashnod_s_intervention.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6702 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/ashnod_flesh_mechanist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6703 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/audacity.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6704 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/autonomous_assembler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype, Some(card) if card.index() == 6950) && RULES.extras.prototype_parent.is_none(), "prototype inset differs from provenance");
}
pub(super) mod card_6705 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/awaken_the_woods.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6706 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/battery_bearer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6707 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/battlefield_butcher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6708 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/battlefield_forge.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6709 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/bitter_reunion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6710 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/bladecoil_serpent.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6711 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/blanchwood_prowler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6712 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/blast_zone.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6713 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/blitz_automaton.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype, Some(card) if card.index() == 6959) && RULES.extras.prototype_parent.is_none(), "prototype inset differs from provenance");
}
pub(super) mod card_6714 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/boulderbranch_golem.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype, Some(card) if card.index() == 6962) && RULES.extras.prototype_parent.is_none(), "prototype inset differs from provenance");
}
pub(super) mod card_6715 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/brotherhood_s_end.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6716 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/brushland.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6717 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/burrowing_razormaw.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6718 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/calamity_s_wake.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6719 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/carrion_locust.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6720 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/citanul_stalwart.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6721 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/cityscape_leveler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6722 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/clay_champion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6723 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/clay_revenant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6724 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/coastal_bulwark.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6725 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/combat_courier.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6726 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/combat_thresher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype, Some(card) if card.index() == 6951) && RULES.extras.prototype_parent.is_none(), "prototype inset differs from provenance");
}
pub(super) mod card_6727 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/conscripted_infantry.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6728 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/corrupt.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6729 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/cradle_clearcutter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype, Some(card) if card.index() == 6963) && RULES.extras.prototype_parent.is_none(), "prototype inset differs from provenance");
}
pub(super) mod card_6730 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/curate.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6731 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/deathbloom_ritualist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6732 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/defabricate.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6733 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/depth_charge_colossus.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype, Some(card) if card.index() == 6954) && RULES.extras.prototype_parent.is_none(), "prototype inset differs from provenance");
}
pub(super) mod card_6734 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/desynchronize.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6735 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/diabolic_intent.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6736 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/disciples_of_gix.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6737 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/disfigure.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6738 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/draconic_destiny.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6739 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/drafna_founder_of_lat_nam.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6740 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/dreams_of_steel_and_oil.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6741 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/dredging_claw.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6742 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/dwarven_forge_chanter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6743 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/emergency_weld.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6744 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/energy_refractor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6745 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/epic_confrontation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6746 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/evangel_of_synthesis.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6747 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/excavation_explosion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6748 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/fade_from_history.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6749 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/fallaji_archaeologist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6750 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/fallaji_chaindancer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6751 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/fallaji_dragon_engine.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype, Some(card) if card.index() == 6960) && RULES.extras.prototype_parent.is_none(), "prototype inset differs from provenance");
}
pub(super) mod card_6752 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/fallaji_excavation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6753 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/fallaji_vanguard.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6754 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/fateful_handoff.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6755 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/fauna_shaman.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6756 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/feldon_ronom_excavator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6757 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/flow_of_knowledge.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6758 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/fog_of_war.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6759 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/forging_the_anchor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6760 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/fortified_beachhead.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6761 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/gaea_s_courser.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6762 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/gaea_s_gift.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6763 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/geology_enthusiast.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6764 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/gix_s_caress.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6765 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/gix_s_command.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6766 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/gix_yawgmoth_praetor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6767 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/gixian_infiltrator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6768 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/gixian_puppeteer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6769 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/gixian_skullflayer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6770 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/gnarlroot_pallbearer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6771 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/gnawing_vermin.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6772 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/go_for_the_throat.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6773 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/goblin_blast_runner.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6774 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/goring_warplow.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype, Some(card) if card.index() == 6957) && RULES.extras.prototype_parent.is_none(), "prototype inset differs from provenance");
}
pub(super) mod card_6775 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/great_desert_prospector.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6776 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/gruesome_realization.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6777 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/gurgling_anointer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6778 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/gwenna_eyes_of_gaea.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6779 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/hajar_loyal_bodyguard.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6780 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/hall_of_tagsin.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6781 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/harbin_vanguard_aviator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6782 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/haywire_mite.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6783 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/heavyweight_demolisher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6784 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/hero_of_the_dunes.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6785 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/hoarding_recluse.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6786 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/horned_stoneseeker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6787 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/hostile_negotiations.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6788 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/hulking_metamorph.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype, Some(card) if card.index() == 6955) && RULES.extras.prototype_parent.is_none(), "prototype inset differs from provenance");
}
pub(super) mod card_6789 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/hurkyl_s_final_meditation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6790 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/hurkyl_master_wizard.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6791 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/in_the_trenches.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6792 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/involuntary_cooldown.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6793 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/iron_craw_crusher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype, Some(card) if card.index() == 6964) && RULES.extras.prototype_parent.is_none(), "prototype inset differs from provenance");
}
pub(super) mod card_6794 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/junkyard_genius.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6795 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/kayla_s_command.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6796 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/kayla_s_reconstruction.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6797 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/keeper_of_the_cadence.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6798 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/kill_zone_acrobat.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6799 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/koilos_roc.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6800 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/lat_nam_adept.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6801 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/lay_down_arms.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6802 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/legions_to_ashes.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6803 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/levitating_statue.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6804 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/liberator_urza_s_battlethopter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6805 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/llanowar_wastes.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6806 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/loran_of_the_third_path.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6807 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/loran_s_escape.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6808 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/loran_disciple_of_history.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6809 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/machine_over_matter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6810 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/mask_of_the_jadecrafter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6811 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/mass_production.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6812 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/mechanized_warfare.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6813 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/meticulous_excavation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6814 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/mightstone_s_animation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6815 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/military_discipline.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6816 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/mine_worker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6817 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/misery_s_shadow.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6818 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/mishra_s_command.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6819 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/mishra_s_domination.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6820 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/mishra_s_foundry.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6821 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/mishra_s_juggernaut.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6822 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/mishra_s_onslaught.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6823 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/mishra_s_research_desk.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6824 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/mishra_claimed_by_gix.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6825 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/mishra_excavation_prodigy.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6826 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/mishra_lost_to_phyrexia.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6827 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/mishra_tamer_of_mak_fawa.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6828 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/moment_of_defiance.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6829 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/monastery_swiftspear.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6830 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/myrel_shield_of_argive.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6831 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/no_one_left_behind.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6832 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/obstinate_baloth.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6833 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/one_with_the_multiverse.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6834 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/over_the_top.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6835 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/overwhelming_remorse.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6836 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/penregon_strongbull.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6837 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/perennial_behemoth.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6838 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/perimeter_patrol.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6839 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/phalanx_vanguard.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6840 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/phyrexian_dragon_engine.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6841 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/phyrexian_fleshgorger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype, Some(card) if card.index() == 6958) && RULES.extras.prototype_parent.is_none(), "prototype inset differs from provenance");
}
pub(super) mod card_6842 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/platoon_dispenser.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6843 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/portal_to_phyrexia.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6844 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/power_plant_worker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6845 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/powerstone_engineer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6846 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/powerstone_fracture.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6847 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/prison_sentence.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6848 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/pyrrhic_blast.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6849 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/queen_kayla_bin_kroog.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6850 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/ravenous_gigamole.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6851 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/raze_to_the_ground.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6852 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/razorlash_transmogrant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6853 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/recommission.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6854 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/reconstructed_thopter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6855 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/recruitment_officer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6856 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/repair_and_recharge.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6857 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/rescue_retriever.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6858 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/retrieval_agent.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6859 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/roc_hunter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6860 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/rootwire_amalgam.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype, Some(card) if card.index() == 6965) && RULES.extras.prototype_parent.is_none(), "prototype inset differs from provenance");
}
pub(super) mod card_6861 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/rust_goliath.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype, Some(card) if card.index() == 6966) && RULES.extras.prototype_parent.is_none(), "prototype inset differs from provenance");
}
pub(super) mod card_6862 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/saheeli_filigree_master.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6863 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/sardian_cliffstomper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6864 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/sarinth_greatwurm.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6865 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/sarinth_steelseeker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6866 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/scatter_ray.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6867 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/scrapwork_cohort.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6868 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/scrapwork_mutt.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6869 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/scrapwork_rager.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6870 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/shoot_down.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6871 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/sibling_rivalry.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6872 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/siege_veteran.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6873 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/simian_simulacrum.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6874 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/skitterbeam_battalion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype, Some(card) if card.index() == 6961) && RULES.extras.prototype_parent.is_none(), "prototype inset differs from provenance");
}
pub(super) mod card_6875 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/skyfisher_spider.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6876 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/skystrike_officer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6877 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/slagstone_refinery.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6878 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/soul_partition.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6879 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/spectrum_sentinel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6880 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/splitting_the_powerstone.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6881 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/spotter_thopter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype, Some(card) if card.index() == 6956) && RULES.extras.prototype_parent.is_none(), "prototype inset differs from provenance");
}
pub(super) mod card_6882 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/static_net.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6883 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/steel_exemplar.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6884 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/steel_seraph.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype, Some(card) if card.index() == 6952) && RULES.extras.prototype_parent.is_none(), "prototype inset differs from provenance");
}
pub(super) mod card_6885 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/stern_lesson.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6886 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/stone_retrieval_unit.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6887 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/su_chi_cave_guard.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6888 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/supply_drop.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6889 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/surge_engine.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6890 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/survivor_of_korlis.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6891 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/swiftgear_drake.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6892 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/symmetry_matrix.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6893 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/take_flight.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6894 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/tawnos_s_tinkering.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6895 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/tawnos_the_toymaker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6896 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/teething_wurmlet.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6897 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/teferi_temporal_pilgrim.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6898 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/terisian_mindbreaker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6899 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/terror_ballista.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6900 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/the_fall_of_kroog.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6901 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/the_mightstone_and_weakstone.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6902 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/the_stasis_coffin.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6903 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/the_stone_brain.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6904 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/the_temporal_anchor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6905 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/third_path_iconoclast.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6906 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/third_path_savant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6907 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/thopter_architect.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6908 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/thopter_mechanic.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6909 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/thran_power_suit.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6910 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/thran_spider.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6911 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/thran_vigil.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6912 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/thraxodemon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6913 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/titania_s_command.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6914 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/titania_gaea_incarnate.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6915 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/titania_voice_of_gaea.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6916 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/tocasia_s_dig_site.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6917 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/tocasia_s_onulet.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6918 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/tocasia_s_welcome.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6919 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/tocasia_dig_site_mentor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6920 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/tomakul_honor_guard.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6921 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/tomakul_scrapsmith.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6922 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/tower_worker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6923 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/transmogrant_altar.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6924 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/transmogrant_s_crown.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6925 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/trench_stalker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6926 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/tyrant_of_kher_ridges.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6927 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/underground_river.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6928 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/union_of_the_third_path.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6929 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/unleash_shell.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6930 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/urza_s_command.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6931 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/urza_s_rebuff.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6932 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/urza_s_sylex.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6933 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/urza_lord_protector.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6934 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/urza_planeswalker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6935 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/urza_powerstone_prodigy.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6936 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/urza_prince_of_kroog.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6937 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/veteran_s_powerblade.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6938 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/visions_of_phyrexia.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6939 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/warlord_s_elite.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6940 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/wasteful_harvest.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6941 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/weakstone_s_subjugation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6942 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/whirling_strike.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6943 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/wing_commando.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6944 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/woodcaller_automaton.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype, Some(card) if card.index() == 6967) && RULES.extras.prototype_parent.is_none(), "prototype inset differs from provenance");
}
pub(super) mod card_6945 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/yotian_dissident.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6946 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/yotian_frontliner.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6947 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/yotian_medic.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6948 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/yotian_tactician.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6949 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/zephyr_sentinel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_6950 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/autonomous_assembler_prototype.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype_parent, Some(card) if card.index() == 6704) && RULES.extras.prototype.is_none(), "prototype parent differs from provenance");
}
pub(super) mod card_6951 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/combat_thresher_prototype.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype_parent, Some(card) if card.index() == 6726) && RULES.extras.prototype.is_none(), "prototype parent differs from provenance");
}
pub(super) mod card_6952 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/steel_seraph_prototype.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype_parent, Some(card) if card.index() == 6884) && RULES.extras.prototype.is_none(), "prototype parent differs from provenance");
}
pub(super) mod card_6953 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/arcane_proxy_prototype.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype_parent, Some(card) if card.index() == 6693) && RULES.extras.prototype.is_none(), "prototype parent differs from provenance");
}
pub(super) mod card_6954 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/depth_charge_colossus_prototype.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype_parent, Some(card) if card.index() == 6733) && RULES.extras.prototype.is_none(), "prototype parent differs from provenance");
}
pub(super) mod card_6955 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/hulking_metamorph_prototype.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype_parent, Some(card) if card.index() == 6788) && RULES.extras.prototype.is_none(), "prototype parent differs from provenance");
}
pub(super) mod card_6956 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/spotter_thopter_prototype.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype_parent, Some(card) if card.index() == 6881) && RULES.extras.prototype.is_none(), "prototype parent differs from provenance");
}
pub(super) mod card_6957 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/goring_warplow_prototype.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype_parent, Some(card) if card.index() == 6774) && RULES.extras.prototype.is_none(), "prototype parent differs from provenance");
}
pub(super) mod card_6958 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/phyrexian_fleshgorger_prototype.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype_parent, Some(card) if card.index() == 6841) && RULES.extras.prototype.is_none(), "prototype parent differs from provenance");
}
pub(super) mod card_6959 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/blitz_automaton_prototype.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype_parent, Some(card) if card.index() == 6713) && RULES.extras.prototype.is_none(), "prototype parent differs from provenance");
}
pub(super) mod card_6960 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/fallaji_dragon_engine_prototype.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype_parent, Some(card) if card.index() == 6751) && RULES.extras.prototype.is_none(), "prototype parent differs from provenance");
}
pub(super) mod card_6961 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/skitterbeam_battalion_prototype.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype_parent, Some(card) if card.index() == 6874) && RULES.extras.prototype.is_none(), "prototype parent differs from provenance");
}
pub(super) mod card_6962 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/boulderbranch_golem_prototype.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype_parent, Some(card) if card.index() == 6714) && RULES.extras.prototype.is_none(), "prototype parent differs from provenance");
}
pub(super) mod card_6963 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/cradle_clearcutter_prototype.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype_parent, Some(card) if card.index() == 6729) && RULES.extras.prototype.is_none(), "prototype parent differs from provenance");
}
pub(super) mod card_6964 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/iron_craw_crusher_prototype.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype_parent, Some(card) if card.index() == 6793) && RULES.extras.prototype.is_none(), "prototype parent differs from provenance");
}
pub(super) mod card_6965 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/rootwire_amalgam_prototype.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype_parent, Some(card) if card.index() == 6860) && RULES.extras.prototype.is_none(), "prototype parent differs from provenance");
}
pub(super) mod card_6966 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/rust_goliath_prototype.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype_parent, Some(card) if card.index() == 6861) && RULES.extras.prototype.is_none(), "prototype parent differs from provenance");
}
pub(super) mod card_6967 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/bro/woodcaller_automaton_prototype.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.prototype_parent, Some(card) if card.index() == 6944) && RULES.extras.prototype.is_none(), "prototype parent differs from provenance");
}
}
#[rustfmt::skip]
pub static ENTRIES: [CatalogueEntry; 282] = [
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aeronaut Cavalry", oracle_id: Some("153292f9-e0d1-43a7-a083-275c49d0554a"), mana_cost: "{4}{W}", type_line: "Creature — Human Soldier", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6686::RULES.keywords, deck_limit: authored::card_6686::RULES.deck_limit }, effect: authored::card_6686::RULES.checked_effect(), triggers: authored::card_6686::RULES.triggers, activated: authored::card_6686::RULES.activated, enters: authored::card_6686::RULES.enters, entry: authored::card_6686::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_6686::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aeronaut's Wings", oracle_id: Some("e3bad2e2-1024-4261-b3d7-82a6998416fd"), mana_cost: "{2}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6687::RULES.keywords, deck_limit: authored::card_6687::RULES.deck_limit }, effect: authored::card_6687::RULES.checked_effect(), triggers: authored::card_6687::RULES.triggers, activated: authored::card_6687::RULES.activated, enters: authored::card_6687::RULES.enters, entry: authored::card_6687::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6687::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Air Marshal", oracle_id: Some("59b2edf0-00e4-4cd4-88ac-6dd74e9b1b14"), mana_cost: "{1}{U}", type_line: "Creature — Human Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6688::RULES.keywords, deck_limit: authored::card_6688::RULES.deck_limit }, effect: authored::card_6688::RULES.checked_effect(), triggers: authored::card_6688::RULES.triggers, activated: authored::card_6688::RULES.activated, enters: authored::card_6688::RULES.enters, entry: authored::card_6688::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6688::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Airlift Chaplain", oracle_id: Some("719aeb50-c8cf-4cd8-b74c-d2cef408b52e"), mana_cost: "{2}{W}", type_line: "Creature — Human Cleric", oracle_keywords: &["Flying", "Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6689::RULES.keywords, deck_limit: authored::card_6689::RULES.deck_limit }, effect: authored::card_6689::RULES.checked_effect(), triggers: authored::card_6689::RULES.triggers, activated: authored::card_6689::RULES.activated, enters: authored::card_6689::RULES.enters, entry: authored::card_6689::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6689::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Alloy Animist", oracle_id: Some("4acacdd2-a736-43a2-ad67-891b9bd124f8"), mana_cost: "{G}", type_line: "Creature — Human Druid", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6690::RULES.keywords, deck_limit: authored::card_6690::RULES.deck_limit }, effect: authored::card_6690::RULES.checked_effect(), triggers: authored::card_6690::RULES.triggers, activated: authored::card_6690::RULES.activated, enters: authored::card_6690::RULES.enters, entry: authored::card_6690::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_6690::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ambush Paratrooper", oracle_id: Some("cd583365-27cc-4170-b138-4b3dd0d842b6"), mana_cost: "{1}{W}", type_line: "Creature — Human Soldier", oracle_keywords: &["Flying", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6691::RULES.keywords, deck_limit: authored::card_6691::RULES.deck_limit }, effect: authored::card_6691::RULES.checked_effect(), triggers: authored::card_6691::RULES.triggers, activated: authored::card_6691::RULES.activated, enters: authored::card_6691::RULES.enters, entry: authored::card_6691::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6691::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Arbalest Engineers", oracle_id: Some("06bea0b2-1d0f-4d64-a13e-723d08042e83"), mana_cost: "{1}{R}{G}", type_line: "Creature — Human Artificer", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6692::RULES.keywords, deck_limit: authored::card_6692::RULES.deck_limit }, effect: authored::card_6692::RULES.checked_effect(), triggers: authored::card_6692::RULES.triggers, activated: authored::card_6692::RULES.activated, enters: authored::card_6692::RULES.enters, entry: authored::card_6692::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 1 }, rules: &authored::card_6692::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Arcane Proxy", oracle_id: Some("792f8235-f23b-4858-bdd4-c7a186b7a470"), mana_cost: "{7}", type_line: "Artifact Creature — Wizard", oracle_keywords: &["Prototype"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6693::RULES.keywords, deck_limit: authored::card_6693::RULES.deck_limit }, effect: authored::card_6693::RULES.checked_effect(), triggers: authored::card_6693::RULES.triggers, activated: authored::card_6693::RULES.activated, enters: authored::card_6693::RULES.enters, entry: authored::card_6693::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 7 }, rules: &authored::card_6693::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Argivian Avenger", oracle_id: Some("d215cd4a-412c-4632-ab2d-de51103e6a7d"), mana_cost: "{6}", type_line: "Artifact Creature — Shapeshifter", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6694::RULES.keywords, deck_limit: authored::card_6694::RULES.deck_limit }, effect: authored::card_6694::RULES.checked_effect(), triggers: authored::card_6694::RULES.triggers, activated: authored::card_6694::RULES.activated, enters: authored::card_6694::RULES.enters, entry: authored::card_6694::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 6 }, rules: &authored::card_6694::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Argoth, Sanctum of Nature", oracle_id: Some("62648946-1708-48f4-ba40-c057563ab11b"), mana_cost: "", type_line: "Land", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6695::RULES.keywords, deck_limit: authored::card_6695::RULES.deck_limit }, effect: authored::card_6695::RULES.checked_effect(), triggers: authored::card_6695::RULES.triggers, activated: authored::card_6695::RULES.activated, enters: authored::card_6695::RULES.enters, entry: authored::card_6695::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6695::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Argothian Opportunist", oracle_id: Some("cc9d3868-9814-4506-80b3-660bc462ff98"), mana_cost: "{2}{G}", type_line: "Creature — Human Scout", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6696::RULES.keywords, deck_limit: authored::card_6696::RULES.deck_limit }, effect: authored::card_6696::RULES.checked_effect(), triggers: authored::card_6696::RULES.triggers, activated: authored::card_6696::RULES.activated, enters: authored::card_6696::RULES.enters, entry: authored::card_6696::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_6696::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Argothian Sprite", oracle_id: Some("0dbcc5d8-9533-48fd-a69d-bbc6c72aaac5"), mana_cost: "{1}{G}", type_line: "Creature — Faerie", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6697::RULES.keywords, deck_limit: authored::card_6697::RULES.deck_limit }, effect: authored::card_6697::RULES.checked_effect(), triggers: authored::card_6697::RULES.triggers, activated: authored::card_6697::RULES.activated, enters: authored::card_6697::RULES.enters, entry: authored::card_6697::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_6697::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Arms Race", oracle_id: Some("e801c5bd-68e6-4a74-bed3-addd18db3b2b"), mana_cost: "{3}{R}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6698::RULES.keywords, deck_limit: authored::card_6698::RULES.deck_limit }, effect: authored::card_6698::RULES.checked_effect(), triggers: authored::card_6698::RULES.triggers, activated: authored::card_6698::RULES.activated, enters: authored::card_6698::RULES.enters, entry: authored::card_6698::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_6698::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Artificer's Dragon", oracle_id: Some("4284ff9f-4085-4874-abc7-95467cb759a5"), mana_cost: "{6}", type_line: "Artifact Creature — Dragon", oracle_keywords: &["Flying", "Unearth"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6699::RULES.keywords, deck_limit: authored::card_6699::RULES.deck_limit }, effect: authored::card_6699::RULES.checked_effect(), triggers: authored::card_6699::RULES.triggers, activated: authored::card_6699::RULES.activated, enters: authored::card_6699::RULES.enters, entry: authored::card_6699::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 6 }, rules: &authored::card_6699::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ashnod's Harvester", oracle_id: Some("9ea87566-43da-4ebd-a904-ae8b8830c3a2"), mana_cost: "{2}", type_line: "Artifact Creature — Construct", oracle_keywords: &["Unearth"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6700::RULES.keywords, deck_limit: authored::card_6700::RULES.deck_limit }, effect: authored::card_6700::RULES.checked_effect(), triggers: authored::card_6700::RULES.triggers, activated: authored::card_6700::RULES.activated, enters: authored::card_6700::RULES.enters, entry: authored::card_6700::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6700::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ashnod's Intervention", oracle_id: Some("c1a7d108-8073-42a5-ade0-a0643d078268"), mana_cost: "{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6701::RULES.keywords, deck_limit: authored::card_6701::RULES.deck_limit }, effect: authored::card_6701::RULES.checked_effect(), triggers: authored::card_6701::RULES.triggers, activated: authored::card_6701::RULES.activated, enters: authored::card_6701::RULES.enters, entry: authored::card_6701::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_6701::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ashnod, Flesh Mechanist", oracle_id: Some("7dfae95e-f67e-49e3-b68a-40ea7e5099dd"), mana_cost: "{B}", type_line: "Legendary Creature — Human Artificer", oracle_keywords: &["Deathtouch"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6702::RULES.keywords, deck_limit: authored::card_6702::RULES.deck_limit }, effect: authored::card_6702::RULES.checked_effect(), triggers: authored::card_6702::RULES.triggers, activated: authored::card_6702::RULES.activated, enters: authored::card_6702::RULES.enters, entry: authored::card_6702::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_6702::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Audacity", oracle_id: Some("4eb8d877-ee46-4bbe-99da-fee9e238ca58"), mana_cost: "{G}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6703::RULES.keywords, deck_limit: authored::card_6703::RULES.deck_limit }, effect: authored::card_6703::RULES.checked_effect(), triggers: authored::card_6703::RULES.triggers, activated: authored::card_6703::RULES.activated, enters: authored::card_6703::RULES.enters, entry: authored::card_6703::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_6703::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Autonomous Assembler", oracle_id: Some("3afdc98e-aeeb-43e9-bdcd-0c51da44d2f8"), mana_cost: "{5}", type_line: "Artifact Creature — Assembly-Worker", oracle_keywords: &["Vigilance", "Prototype"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6704::RULES.keywords, deck_limit: authored::card_6704::RULES.deck_limit }, effect: authored::card_6704::RULES.checked_effect(), triggers: authored::card_6704::RULES.triggers, activated: authored::card_6704::RULES.activated, enters: authored::card_6704::RULES.enters, entry: authored::card_6704::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_6704::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Awaken the Woods", oracle_id: Some("3cc79d36-1a24-4395-8ad1-915a65db8a60"), mana_cost: "{X}{G}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6705::RULES.keywords, deck_limit: authored::card_6705::RULES.deck_limit }, effect: authored::card_6705::RULES.checked_effect(), triggers: authored::card_6705::RULES.triggers, activated: authored::card_6705::RULES.activated, enters: authored::card_6705::RULES.enters, entry: authored::card_6705::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 0 }, rules: &authored::card_6705::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Battery Bearer", oracle_id: Some("de6fd93e-16d8-4855-a655-1cc0755c5d15"), mana_cost: "{2}{G}{U}", type_line: "Creature — Human Artificer", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6706::RULES.keywords, deck_limit: authored::card_6706::RULES.deck_limit }, effect: authored::card_6706::RULES.checked_effect(), triggers: authored::card_6706::RULES.triggers, activated: authored::card_6706::RULES.activated, enters: authored::card_6706::RULES.enters, entry: authored::card_6706::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_6706::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Battlefield Butcher", oracle_id: Some("2978ba77-c0ce-4411-99c7-ef05dd602c8d"), mana_cost: "{2}{B}", type_line: "Creature — Human Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6707::RULES.keywords, deck_limit: authored::card_6707::RULES.deck_limit }, effect: authored::card_6707::RULES.checked_effect(), triggers: authored::card_6707::RULES.triggers, activated: authored::card_6707::RULES.activated, enters: authored::card_6707::RULES.enters, entry: authored::card_6707::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_6707::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Battlefield Forge", oracle_id: Some("6b75b94e-83b7-457e-ac41-7ca90b5a59aa"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6708::RULES.keywords, deck_limit: authored::card_6708::RULES.deck_limit }, effect: authored::card_6708::RULES.checked_effect(), triggers: authored::card_6708::RULES.triggers, activated: authored::card_6708::RULES.activated, enters: authored::card_6708::RULES.enters, entry: authored::card_6708::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6708::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bitter Reunion", oracle_id: Some("173e86f4-17f3-44f5-8073-78e7e2e12c4a"), mana_cost: "{1}{R}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6709::RULES.keywords, deck_limit: authored::card_6709::RULES.deck_limit }, effect: authored::card_6709::RULES.checked_effect(), triggers: authored::card_6709::RULES.triggers, activated: authored::card_6709::RULES.activated, enters: authored::card_6709::RULES.enters, entry: authored::card_6709::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_6709::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bladecoil Serpent", oracle_id: Some("e469bb22-57f1-4555-b3c0-9ea108e6cc12"), mana_cost: "{X}{6}", type_line: "Artifact Creature — Serpent", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6710::RULES.keywords, deck_limit: authored::card_6710::RULES.deck_limit }, effect: authored::card_6710::RULES.checked_effect(), triggers: authored::card_6710::RULES.triggers, activated: authored::card_6710::RULES.activated, enters: authored::card_6710::RULES.enters, entry: authored::card_6710::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 6 }, rules: &authored::card_6710::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Blanchwood Prowler", oracle_id: Some("8d1a367a-542e-4b94-b466-c922c5fb717b"), mana_cost: "{1}{G}", type_line: "Creature — Elemental", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6711::RULES.keywords, deck_limit: authored::card_6711::RULES.deck_limit }, effect: authored::card_6711::RULES.checked_effect(), triggers: authored::card_6711::RULES.triggers, activated: authored::card_6711::RULES.activated, enters: authored::card_6711::RULES.enters, entry: authored::card_6711::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_6711::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Blast Zone", oracle_id: Some("393a254f-be31-431a-9341-a51286f8cbce"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6712::RULES.keywords, deck_limit: authored::card_6712::RULES.deck_limit }, effect: authored::card_6712::RULES.checked_effect(), triggers: authored::card_6712::RULES.triggers, activated: authored::card_6712::RULES.activated, enters: authored::card_6712::RULES.enters, entry: authored::card_6712::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6712::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Blitz Automaton", oracle_id: Some("19f344ee-031d-4346-9553-c5d32b02df43"), mana_cost: "{7}", type_line: "Artifact Creature — Construct", oracle_keywords: &["Haste", "Prototype"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6713::RULES.keywords, deck_limit: authored::card_6713::RULES.deck_limit }, effect: authored::card_6713::RULES.checked_effect(), triggers: authored::card_6713::RULES.triggers, activated: authored::card_6713::RULES.activated, enters: authored::card_6713::RULES.enters, entry: authored::card_6713::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 7 }, rules: &authored::card_6713::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Boulderbranch Golem", oracle_id: Some("82caf3e2-da42-4851-b4db-546e2403c4bf"), mana_cost: "{7}", type_line: "Artifact Creature — Golem", oracle_keywords: &["Prototype"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6714::RULES.keywords, deck_limit: authored::card_6714::RULES.deck_limit }, effect: authored::card_6714::RULES.checked_effect(), triggers: authored::card_6714::RULES.triggers, activated: authored::card_6714::RULES.activated, enters: authored::card_6714::RULES.enters, entry: authored::card_6714::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 7 }, rules: &authored::card_6714::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Brotherhood's End", oracle_id: Some("fe7bf8ca-88ae-4c6d-8d71-ef170a87c0d0"), mana_cost: "{1}{R}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6715::RULES.keywords, deck_limit: authored::card_6715::RULES.deck_limit }, effect: authored::card_6715::RULES.checked_effect(), triggers: authored::card_6715::RULES.triggers, activated: authored::card_6715::RULES.activated, enters: authored::card_6715::RULES.enters, entry: authored::card_6715::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 1 }, rules: &authored::card_6715::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Brushland", oracle_id: Some("5eb8b497-ec9a-4a89-ad29-1ec3ca82da7c"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6716::RULES.keywords, deck_limit: authored::card_6716::RULES.deck_limit }, effect: authored::card_6716::RULES.checked_effect(), triggers: authored::card_6716::RULES.triggers, activated: authored::card_6716::RULES.activated, enters: authored::card_6716::RULES.enters, entry: authored::card_6716::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6716::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Burrowing Razormaw", oracle_id: Some("8551e1df-47eb-419e-8dd2-e96b9a450912"), mana_cost: "{2}{G}", type_line: "Creature — Beast", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6717::RULES.keywords, deck_limit: authored::card_6717::RULES.deck_limit }, effect: authored::card_6717::RULES.checked_effect(), triggers: authored::card_6717::RULES.triggers, activated: authored::card_6717::RULES.activated, enters: authored::card_6717::RULES.enters, entry: authored::card_6717::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_6717::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Calamity's Wake", oracle_id: Some("a6436330-f35a-4d31-9230-03e0c62f9e7e"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6718::RULES.keywords, deck_limit: authored::card_6718::RULES.deck_limit }, effect: authored::card_6718::RULES.checked_effect(), triggers: authored::card_6718::RULES.triggers, activated: authored::card_6718::RULES.activated, enters: authored::card_6718::RULES.enters, entry: authored::card_6718::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6718::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Carrion Locust", oracle_id: Some("04e5ecda-9646-4bc3-addf-cca471553fbe"), mana_cost: "{2}{B}", type_line: "Creature — Insect Horror", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6719::RULES.keywords, deck_limit: authored::card_6719::RULES.deck_limit }, effect: authored::card_6719::RULES.checked_effect(), triggers: authored::card_6719::RULES.triggers, activated: authored::card_6719::RULES.activated, enters: authored::card_6719::RULES.enters, entry: authored::card_6719::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_6719::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Citanul Stalwart", oracle_id: Some("ce291948-125d-493d-8770-8b3aac515f9b"), mana_cost: "{G}", type_line: "Creature — Elf Druid Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6720::RULES.keywords, deck_limit: authored::card_6720::RULES.deck_limit }, effect: authored::card_6720::RULES.checked_effect(), triggers: authored::card_6720::RULES.triggers, activated: authored::card_6720::RULES.activated, enters: authored::card_6720::RULES.enters, entry: authored::card_6720::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_6720::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cityscape Leveler", oracle_id: Some("d4d65797-2b92-4265-9169-133120c86c7f"), mana_cost: "{8}", type_line: "Artifact Creature — Construct", oracle_keywords: &["Unearth", "Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6721::RULES.keywords, deck_limit: authored::card_6721::RULES.deck_limit }, effect: authored::card_6721::RULES.checked_effect(), triggers: authored::card_6721::RULES.triggers, activated: authored::card_6721::RULES.activated, enters: authored::card_6721::RULES.enters, entry: authored::card_6721::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 8 }, rules: &authored::card_6721::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Clay Champion", oracle_id: Some("80920ac0-2bbe-4439-a937-282f63e23141"), mana_cost: "{X}{4}", type_line: "Artifact Creature — Construct", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6722::RULES.keywords, deck_limit: authored::card_6722::RULES.deck_limit }, effect: authored::card_6722::RULES.checked_effect(), triggers: authored::card_6722::RULES.triggers, activated: authored::card_6722::RULES.activated, enters: authored::card_6722::RULES.enters, entry: authored::card_6722::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_6722::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Clay Revenant", oracle_id: Some("c183186b-d92c-45a2-92d1-42e0df2b441f"), mana_cost: "{1}", type_line: "Artifact Creature — Golem", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6723::RULES.keywords, deck_limit: authored::card_6723::RULES.deck_limit }, effect: authored::card_6723::RULES.checked_effect(), triggers: authored::card_6723::RULES.triggers, activated: authored::card_6723::RULES.activated, enters: authored::card_6723::RULES.enters, entry: authored::card_6723::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6723::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Coastal Bulwark", oracle_id: Some("449ed4b4-9e1e-4181-9090-af91802eba49"), mana_cost: "{2}", type_line: "Artifact Creature — Wall", oracle_keywords: &["Surveil", "Defender"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6724::RULES.keywords, deck_limit: authored::card_6724::RULES.deck_limit }, effect: authored::card_6724::RULES.checked_effect(), triggers: authored::card_6724::RULES.triggers, activated: authored::card_6724::RULES.activated, enters: authored::card_6724::RULES.enters, entry: authored::card_6724::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6724::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Combat Courier", oracle_id: Some("54d32245-c796-4e8e-b61e-c218e3902565"), mana_cost: "{1}", type_line: "Artifact Creature — Construct", oracle_keywords: &["Unearth"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6725::RULES.keywords, deck_limit: authored::card_6725::RULES.deck_limit }, effect: authored::card_6725::RULES.checked_effect(), triggers: authored::card_6725::RULES.triggers, activated: authored::card_6725::RULES.activated, enters: authored::card_6725::RULES.enters, entry: authored::card_6725::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6725::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Combat Thresher", oracle_id: Some("0c460bdd-460b-4312-9ed2-32f3809a7d36"), mana_cost: "{7}", type_line: "Artifact Creature — Construct", oracle_keywords: &["Double strike", "Prototype"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6726::RULES.keywords, deck_limit: authored::card_6726::RULES.deck_limit }, effect: authored::card_6726::RULES.checked_effect(), triggers: authored::card_6726::RULES.triggers, activated: authored::card_6726::RULES.activated, enters: authored::card_6726::RULES.enters, entry: authored::card_6726::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 7 }, rules: &authored::card_6726::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Conscripted Infantry", oracle_id: Some("cf0f3aee-78b6-4a98-8e09-8861b73c2e74"), mana_cost: "{2}{R}", type_line: "Creature — Human Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6727::RULES.keywords, deck_limit: authored::card_6727::RULES.deck_limit }, effect: authored::card_6727::RULES.checked_effect(), triggers: authored::card_6727::RULES.triggers, activated: authored::card_6727::RULES.activated, enters: authored::card_6727::RULES.enters, entry: authored::card_6727::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_6727::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Corrupt", oracle_id: Some("a88a1c53-7de3-423a-a95a-24ed5666ab96"), mana_cost: "{5}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6728::RULES.keywords, deck_limit: authored::card_6728::RULES.deck_limit }, effect: authored::card_6728::RULES.checked_effect(), triggers: authored::card_6728::RULES.triggers, activated: authored::card_6728::RULES.activated, enters: authored::card_6728::RULES.enters, entry: authored::card_6728::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 5 }, rules: &authored::card_6728::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cradle Clearcutter", oracle_id: Some("225f53ef-da42-47a0-b773-d2aad3338c72"), mana_cost: "{6}", type_line: "Artifact Creature — Golem", oracle_keywords: &["Prototype"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6729::RULES.keywords, deck_limit: authored::card_6729::RULES.deck_limit }, effect: authored::card_6729::RULES.checked_effect(), triggers: authored::card_6729::RULES.triggers, activated: authored::card_6729::RULES.activated, enters: authored::card_6729::RULES.enters, entry: authored::card_6729::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 6 }, rules: &authored::card_6729::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Curate", oracle_id: Some("75e8907d-f726-4a63-ba8b-c0fd4936734e"), mana_cost: "{1}{U}", type_line: "Instant", oracle_keywords: &["Surveil"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6730::RULES.keywords, deck_limit: authored::card_6730::RULES.deck_limit }, effect: authored::card_6730::RULES.checked_effect(), triggers: authored::card_6730::RULES.triggers, activated: authored::card_6730::RULES.activated, enters: authored::card_6730::RULES.enters, entry: authored::card_6730::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6730::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deathbloom Ritualist", oracle_id: Some("b52148c3-fe97-4cc0-a814-a5a0f5d426f6"), mana_cost: "{3}{B}{G}", type_line: "Creature — Elf Warlock", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6731::RULES.keywords, deck_limit: authored::card_6731::RULES.deck_limit }, effect: authored::card_6731::RULES.checked_effect(), triggers: authored::card_6731::RULES.triggers, activated: authored::card_6731::RULES.activated, enters: authored::card_6731::RULES.enters, entry: authored::card_6731::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 3 }, rules: &authored::card_6731::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Defabricate", oracle_id: Some("60fc5eb0-95d6-49b0-a538-945ef599e484"), mana_cost: "{1}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6732::RULES.keywords, deck_limit: authored::card_6732::RULES.deck_limit }, effect: authored::card_6732::RULES.checked_effect(), triggers: authored::card_6732::RULES.triggers, activated: authored::card_6732::RULES.activated, enters: authored::card_6732::RULES.enters, entry: authored::card_6732::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6732::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Depth Charge Colossus", oracle_id: Some("f376f4c6-4526-4ae3-a84a-e8ea50fe78b6"), mana_cost: "{9}", type_line: "Artifact Creature — Dreadnought", oracle_keywords: &["Prototype"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6733::RULES.keywords, deck_limit: authored::card_6733::RULES.deck_limit }, effect: authored::card_6733::RULES.checked_effect(), triggers: authored::card_6733::RULES.triggers, activated: authored::card_6733::RULES.activated, enters: authored::card_6733::RULES.enters, entry: authored::card_6733::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 9 }, rules: &authored::card_6733::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Desynchronize", oracle_id: Some("dae81b1b-28dd-4f7f-9bcb-65e72eaa37e2"), mana_cost: "{4}{U}", type_line: "Instant", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6734::RULES.keywords, deck_limit: authored::card_6734::RULES.deck_limit }, effect: authored::card_6734::RULES.checked_effect(), triggers: authored::card_6734::RULES.triggers, activated: authored::card_6734::RULES.activated, enters: authored::card_6734::RULES.enters, entry: authored::card_6734::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_6734::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Diabolic Intent", oracle_id: Some("038519b9-bca8-4b27-b5ac-2409595469d0"), mana_cost: "{1}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6735::RULES.keywords, deck_limit: authored::card_6735::RULES.deck_limit }, effect: authored::card_6735::RULES.checked_effect(), triggers: authored::card_6735::RULES.triggers, activated: authored::card_6735::RULES.activated, enters: authored::card_6735::RULES.enters, entry: authored::card_6735::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_6735::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Disciples of Gix", oracle_id: Some("cb7e451b-a9d2-4f50-9651-b5df34e34d99"), mana_cost: "{4}{B}{B}", type_line: "Creature — Phyrexian Human", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6736::RULES.keywords, deck_limit: authored::card_6736::RULES.deck_limit }, effect: authored::card_6736::RULES.checked_effect(), triggers: authored::card_6736::RULES.triggers, activated: authored::card_6736::RULES.activated, enters: authored::card_6736::RULES.enters, entry: authored::card_6736::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 4 }, rules: &authored::card_6736::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Disfigure", oracle_id: Some("77eafe49-b9c5-461d-89c5-cec217dd2974"), mana_cost: "{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6737::RULES.keywords, deck_limit: authored::card_6737::RULES.deck_limit }, effect: authored::card_6737::RULES.checked_effect(), triggers: authored::card_6737::RULES.triggers, activated: authored::card_6737::RULES.activated, enters: authored::card_6737::RULES.enters, entry: authored::card_6737::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_6737::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Draconic Destiny", oracle_id: Some("f034137e-c19f-48af-a2f2-f767bf87a275"), mana_cost: "{1}{R}{R}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6738::RULES.keywords, deck_limit: authored::card_6738::RULES.deck_limit }, effect: authored::card_6738::RULES.checked_effect(), triggers: authored::card_6738::RULES.triggers, activated: authored::card_6738::RULES.activated, enters: authored::card_6738::RULES.enters, entry: authored::card_6738::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 1 }, rules: &authored::card_6738::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Drafna, Founder of Lat-Nam", oracle_id: Some("ed2e8718-4b20-4310-96ce-05a29a24ef32"), mana_cost: "{1}{U}", type_line: "Legendary Creature — Human Artificer Advisor", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6739::RULES.keywords, deck_limit: authored::card_6739::RULES.deck_limit }, effect: authored::card_6739::RULES.checked_effect(), triggers: authored::card_6739::RULES.triggers, activated: authored::card_6739::RULES.activated, enters: authored::card_6739::RULES.enters, entry: authored::card_6739::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6739::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dreams of Steel and Oil", oracle_id: Some("8c308ebf-df5e-4f47-9b97-5c31944fe91c"), mana_cost: "{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6740::RULES.keywords, deck_limit: authored::card_6740::RULES.deck_limit }, effect: authored::card_6740::RULES.checked_effect(), triggers: authored::card_6740::RULES.triggers, activated: authored::card_6740::RULES.activated, enters: authored::card_6740::RULES.enters, entry: authored::card_6740::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_6740::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dredging Claw", oracle_id: Some("3808afb9-962f-48ba-94c5-6b3eae7053d0"), mana_cost: "{2}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6741::RULES.keywords, deck_limit: authored::card_6741::RULES.deck_limit }, effect: authored::card_6741::RULES.checked_effect(), triggers: authored::card_6741::RULES.triggers, activated: authored::card_6741::RULES.activated, enters: authored::card_6741::RULES.enters, entry: authored::card_6741::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6741::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dwarven Forge-Chanter", oracle_id: Some("e69a8970-3ead-479d-860a-26ed65f9c846"), mana_cost: "{1}{R}", type_line: "Creature — Dwarf Wizard", oracle_keywords: &["Prowess", "Ward"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6742::RULES.keywords, deck_limit: authored::card_6742::RULES.deck_limit }, effect: authored::card_6742::RULES.checked_effect(), triggers: authored::card_6742::RULES.triggers, activated: authored::card_6742::RULES.activated, enters: authored::card_6742::RULES.enters, entry: authored::card_6742::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_6742::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Emergency Weld", oracle_id: Some("86b0e978-5b4e-4bb7-bfda-be899c632d8e"), mana_cost: "{1}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6743::RULES.keywords, deck_limit: authored::card_6743::RULES.deck_limit }, effect: authored::card_6743::RULES.checked_effect(), triggers: authored::card_6743::RULES.triggers, activated: authored::card_6743::RULES.activated, enters: authored::card_6743::RULES.enters, entry: authored::card_6743::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_6743::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Energy Refractor", oracle_id: Some("fd9dde4c-bacd-48d8-b4c9-a6a04f0b3338"), mana_cost: "{2}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6744::RULES.keywords, deck_limit: authored::card_6744::RULES.deck_limit }, effect: authored::card_6744::RULES.checked_effect(), triggers: authored::card_6744::RULES.triggers, activated: authored::card_6744::RULES.activated, enters: authored::card_6744::RULES.enters, entry: authored::card_6744::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6744::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Epic Confrontation", oracle_id: Some("31123cb5-2dd5-4f2b-a2fd-8f87095972c6"), mana_cost: "{1}{G}", type_line: "Sorcery", oracle_keywords: &["Fight"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6745::RULES.keywords, deck_limit: authored::card_6745::RULES.deck_limit }, effect: authored::card_6745::RULES.checked_effect(), triggers: authored::card_6745::RULES.triggers, activated: authored::card_6745::RULES.activated, enters: authored::card_6745::RULES.enters, entry: authored::card_6745::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_6745::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Evangel of Synthesis", oracle_id: Some("dc0bc051-2d5c-4b7f-9902-4f9d5ef8f19d"), mana_cost: "{U}{B}", type_line: "Creature — Phyrexian Human Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6746::RULES.keywords, deck_limit: authored::card_6746::RULES.deck_limit }, effect: authored::card_6746::RULES.checked_effect(), triggers: authored::card_6746::RULES.triggers, activated: authored::card_6746::RULES.activated, enters: authored::card_6746::RULES.enters, entry: authored::card_6746::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_6746::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Excavation Explosion", oracle_id: Some("4bb75182-6dd4-42f7-9541-d484d0b57897"), mana_cost: "{2}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6747::RULES.keywords, deck_limit: authored::card_6747::RULES.deck_limit }, effect: authored::card_6747::RULES.checked_effect(), triggers: authored::card_6747::RULES.triggers, activated: authored::card_6747::RULES.activated, enters: authored::card_6747::RULES.enters, entry: authored::card_6747::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_6747::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fade from History", oracle_id: Some("533767ca-7208-4c88-b160-375479b68285"), mana_cost: "{2}{G}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6748::RULES.keywords, deck_limit: authored::card_6748::RULES.deck_limit }, effect: authored::card_6748::RULES.checked_effect(), triggers: authored::card_6748::RULES.triggers, activated: authored::card_6748::RULES.activated, enters: authored::card_6748::RULES.enters, entry: authored::card_6748::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 2 }, rules: &authored::card_6748::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fallaji Archaeologist", oracle_id: Some("bf037457-82e3-45fd-bc17-5bc25e66c15e"), mana_cost: "{1}{U}", type_line: "Creature — Human Scout", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6749::RULES.keywords, deck_limit: authored::card_6749::RULES.deck_limit }, effect: authored::card_6749::RULES.checked_effect(), triggers: authored::card_6749::RULES.triggers, activated: authored::card_6749::RULES.activated, enters: authored::card_6749::RULES.enters, entry: authored::card_6749::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6749::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fallaji Chaindancer", oracle_id: Some("cb690399-0fb8-4bd8-a73d-5e0e594ff2ae"), mana_cost: "{3}{R}", type_line: "Creature — Human Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6750::RULES.keywords, deck_limit: authored::card_6750::RULES.deck_limit }, effect: authored::card_6750::RULES.checked_effect(), triggers: authored::card_6750::RULES.triggers, activated: authored::card_6750::RULES.activated, enters: authored::card_6750::RULES.enters, entry: authored::card_6750::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_6750::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fallaji Dragon Engine", oracle_id: Some("dc8cca38-df2a-4cef-973c-a482505be66f"), mana_cost: "{8}", type_line: "Artifact Creature — Dragon", oracle_keywords: &["Prototype", "Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6751::RULES.keywords, deck_limit: authored::card_6751::RULES.deck_limit }, effect: authored::card_6751::RULES.checked_effect(), triggers: authored::card_6751::RULES.triggers, activated: authored::card_6751::RULES.activated, enters: authored::card_6751::RULES.enters, entry: authored::card_6751::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 8 }, rules: &authored::card_6751::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fallaji Excavation", oracle_id: Some("b13c91be-079a-46f1-8a99-b7dba99bb9c0"), mana_cost: "{3}{G}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6752::RULES.keywords, deck_limit: authored::card_6752::RULES.deck_limit }, effect: authored::card_6752::RULES.checked_effect(), triggers: authored::card_6752::RULES.triggers, activated: authored::card_6752::RULES.activated, enters: authored::card_6752::RULES.enters, entry: authored::card_6752::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 3 }, rules: &authored::card_6752::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fallaji Vanguard", oracle_id: Some("e60b23ba-2258-4da1-b873-452ee215846b"), mana_cost: "{2}{R}{W}", type_line: "Creature — Human Soldier", oracle_keywords: &["First strike"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6753::RULES.keywords, deck_limit: authored::card_6753::RULES.deck_limit }, effect: authored::card_6753::RULES.checked_effect(), triggers: authored::card_6753::RULES.triggers, activated: authored::card_6753::RULES.activated, enters: authored::card_6753::RULES.enters, entry: authored::card_6753::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_6753::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fateful Handoff", oracle_id: Some("1ecde43f-e418-437b-8b8f-efe120f96cb3"), mana_cost: "{3}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6754::RULES.keywords, deck_limit: authored::card_6754::RULES.deck_limit }, effect: authored::card_6754::RULES.checked_effect(), triggers: authored::card_6754::RULES.triggers, activated: authored::card_6754::RULES.activated, enters: authored::card_6754::RULES.enters, entry: authored::card_6754::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_6754::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fauna Shaman", oracle_id: Some("35b8fa77-4e85-418b-b335-cd1af127075c"), mana_cost: "{1}{G}", type_line: "Creature — Elf Shaman", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6755::RULES.keywords, deck_limit: authored::card_6755::RULES.deck_limit }, effect: authored::card_6755::RULES.checked_effect(), triggers: authored::card_6755::RULES.triggers, activated: authored::card_6755::RULES.activated, enters: authored::card_6755::RULES.enters, entry: authored::card_6755::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_6755::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Feldon, Ronom Excavator", oracle_id: Some("76c97e3d-a9be-4ed7-a2ef-f97870d8f58a"), mana_cost: "{1}{R}", type_line: "Legendary Creature — Human Artificer", oracle_keywords: &["Haste"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6756::RULES.keywords, deck_limit: authored::card_6756::RULES.deck_limit }, effect: authored::card_6756::RULES.checked_effect(), triggers: authored::card_6756::RULES.triggers, activated: authored::card_6756::RULES.activated, enters: authored::card_6756::RULES.enters, entry: authored::card_6756::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_6756::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Flow of Knowledge", oracle_id: Some("b65f20de-52fa-4904-bbfe-7ba53ccd8ae5"), mana_cost: "{4}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6757::RULES.keywords, deck_limit: authored::card_6757::RULES.deck_limit }, effect: authored::card_6757::RULES.checked_effect(), triggers: authored::card_6757::RULES.triggers, activated: authored::card_6757::RULES.activated, enters: authored::card_6757::RULES.enters, entry: authored::card_6757::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_6757::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fog of War", oracle_id: Some("103ca069-0bfe-4976-bee1-75406273875d"), mana_cost: "{2}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6758::RULES.keywords, deck_limit: authored::card_6758::RULES.deck_limit }, effect: authored::card_6758::RULES.checked_effect(), triggers: authored::card_6758::RULES.triggers, activated: authored::card_6758::RULES.activated, enters: authored::card_6758::RULES.enters, entry: authored::card_6758::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_6758::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Forging the Anchor", oracle_id: Some("17c5b5c9-5c58-46dc-b0a7-a635b9997bb8"), mana_cost: "{2}{U}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6759::RULES.keywords, deck_limit: authored::card_6759::RULES.deck_limit }, effect: authored::card_6759::RULES.checked_effect(), triggers: authored::card_6759::RULES.triggers, activated: authored::card_6759::RULES.activated, enters: authored::card_6759::RULES.enters, entry: authored::card_6759::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6759::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fortified Beachhead", oracle_id: Some("387fe395-e4a0-4fb2-8d6c-88a1a21d2ed8"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6760::RULES.keywords, deck_limit: authored::card_6760::RULES.deck_limit }, effect: authored::card_6760::RULES.checked_effect(), triggers: authored::card_6760::RULES.triggers, activated: authored::card_6760::RULES.activated, enters: authored::card_6760::RULES.enters, entry: authored::card_6760::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6760::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gaea's Courser", oracle_id: Some("5d13aa6a-5a04-45e0-bb33-daa707ffaf9f"), mana_cost: "{4}{G}", type_line: "Creature — Centaur Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6761::RULES.keywords, deck_limit: authored::card_6761::RULES.deck_limit }, effect: authored::card_6761::RULES.checked_effect(), triggers: authored::card_6761::RULES.triggers, activated: authored::card_6761::RULES.activated, enters: authored::card_6761::RULES.enters, entry: authored::card_6761::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_6761::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gaea's Gift", oracle_id: Some("2cb95721-56c8-4008-8055-579a5a97fc8b"), mana_cost: "{1}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6762::RULES.keywords, deck_limit: authored::card_6762::RULES.deck_limit }, effect: authored::card_6762::RULES.checked_effect(), triggers: authored::card_6762::RULES.triggers, activated: authored::card_6762::RULES.activated, enters: authored::card_6762::RULES.enters, entry: authored::card_6762::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_6762::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Geology Enthusiast", oracle_id: Some("c7c1352a-0332-4495-a384-8d6fed01f91b"), mana_cost: "{3}{U}{U}", type_line: "Creature — Human Artificer", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6763::RULES.keywords, deck_limit: authored::card_6763::RULES.deck_limit }, effect: authored::card_6763::RULES.checked_effect(), triggers: authored::card_6763::RULES.triggers, activated: authored::card_6763::RULES.activated, enters: authored::card_6763::RULES.enters, entry: authored::card_6763::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6763::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gix's Caress", oracle_id: Some("0180bed7-892a-4af9-ac4b-96c9cd4beb42"), mana_cost: "{2}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6764::RULES.keywords, deck_limit: authored::card_6764::RULES.deck_limit }, effect: authored::card_6764::RULES.checked_effect(), triggers: authored::card_6764::RULES.triggers, activated: authored::card_6764::RULES.activated, enters: authored::card_6764::RULES.enters, entry: authored::card_6764::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_6764::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gix's Command", oracle_id: Some("9270eb03-4600-40cc-83a5-ea987d5d4978"), mana_cost: "{3}{B}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6765::RULES.keywords, deck_limit: authored::card_6765::RULES.deck_limit }, effect: authored::card_6765::RULES.checked_effect(), triggers: authored::card_6765::RULES.triggers, activated: authored::card_6765::RULES.activated, enters: authored::card_6765::RULES.enters, entry: authored::card_6765::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 3 }, rules: &authored::card_6765::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gix, Yawgmoth Praetor", oracle_id: Some("928d977e-cff0-4e0e-83bb-16d73a754f35"), mana_cost: "{1}{B}{B}", type_line: "Legendary Creature — Phyrexian Praetor", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6766::RULES.keywords, deck_limit: authored::card_6766::RULES.deck_limit }, effect: authored::card_6766::RULES.checked_effect(), triggers: authored::card_6766::RULES.triggers, activated: authored::card_6766::RULES.activated, enters: authored::card_6766::RULES.enters, entry: authored::card_6766::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 1 }, rules: &authored::card_6766::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gixian Infiltrator", oracle_id: Some("2497926c-b253-4400-b540-776ee2cd807c"), mana_cost: "{1}{B}", type_line: "Creature — Phyrexian Human", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6767::RULES.keywords, deck_limit: authored::card_6767::RULES.deck_limit }, effect: authored::card_6767::RULES.checked_effect(), triggers: authored::card_6767::RULES.triggers, activated: authored::card_6767::RULES.activated, enters: authored::card_6767::RULES.enters, entry: authored::card_6767::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_6767::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gixian Puppeteer", oracle_id: Some("9d6a9a37-a245-4503-baeb-9488553798ab"), mana_cost: "{3}{B}", type_line: "Creature — Phyrexian Warlock", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6768::RULES.keywords, deck_limit: authored::card_6768::RULES.deck_limit }, effect: authored::card_6768::RULES.checked_effect(), triggers: authored::card_6768::RULES.triggers, activated: authored::card_6768::RULES.activated, enters: authored::card_6768::RULES.enters, entry: authored::card_6768::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_6768::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gixian Skullflayer", oracle_id: Some("0b2a59a3-cf87-48fe-99e2-4c2063119b55"), mana_cost: "{2}{B}", type_line: "Creature — Phyrexian Human Assassin", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6769::RULES.keywords, deck_limit: authored::card_6769::RULES.deck_limit }, effect: authored::card_6769::RULES.checked_effect(), triggers: authored::card_6769::RULES.triggers, activated: authored::card_6769::RULES.activated, enters: authored::card_6769::RULES.enters, entry: authored::card_6769::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_6769::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gnarlroot Pallbearer", oracle_id: Some("18da85d4-2a51-45c0-a18c-bce9bc39fa64"), mana_cost: "{4}{G}{G}", type_line: "Creature — Treefolk Druid", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6770::RULES.keywords, deck_limit: authored::card_6770::RULES.deck_limit }, effect: authored::card_6770::RULES.checked_effect(), triggers: authored::card_6770::RULES.triggers, activated: authored::card_6770::RULES.activated, enters: authored::card_6770::RULES.enters, entry: authored::card_6770::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 4 }, rules: &authored::card_6770::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gnawing Vermin", oracle_id: Some("33ef3d51-845d-460b-97a0-95e7591cf466"), mana_cost: "{B}", type_line: "Creature — Rat", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6771::RULES.keywords, deck_limit: authored::card_6771::RULES.deck_limit }, effect: authored::card_6771::RULES.checked_effect(), triggers: authored::card_6771::RULES.triggers, activated: authored::card_6771::RULES.activated, enters: authored::card_6771::RULES.enters, entry: authored::card_6771::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_6771::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Go for the Throat", oracle_id: Some("2f092562-9e17-43cd-aeb8-d0567f99363e"), mana_cost: "{1}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6772::RULES.keywords, deck_limit: authored::card_6772::RULES.deck_limit }, effect: authored::card_6772::RULES.checked_effect(), triggers: authored::card_6772::RULES.triggers, activated: authored::card_6772::RULES.activated, enters: authored::card_6772::RULES.enters, entry: authored::card_6772::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_6772::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Goblin Blast-Runner", oracle_id: Some("8b69da01-3ba5-4a61-9e26-e879b6d8b63e"), mana_cost: "{R}", type_line: "Creature — Goblin", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6773::RULES.keywords, deck_limit: authored::card_6773::RULES.deck_limit }, effect: authored::card_6773::RULES.checked_effect(), triggers: authored::card_6773::RULES.triggers, activated: authored::card_6773::RULES.activated, enters: authored::card_6773::RULES.enters, entry: authored::card_6773::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_6773::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Goring Warplow", oracle_id: Some("02457c7f-eced-4bf3-9b61-309b4ceab2d5"), mana_cost: "{6}", type_line: "Artifact Creature — Construct", oracle_keywords: &["Prototype", "Deathtouch"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6774::RULES.keywords, deck_limit: authored::card_6774::RULES.deck_limit }, effect: authored::card_6774::RULES.checked_effect(), triggers: authored::card_6774::RULES.triggers, activated: authored::card_6774::RULES.activated, enters: authored::card_6774::RULES.enters, entry: authored::card_6774::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 6 }, rules: &authored::card_6774::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Great Desert Prospector", oracle_id: Some("37278877-e7d8-47b6-a65f-37c7f85e3a0a"), mana_cost: "{4}{W}", type_line: "Creature — Human Artificer", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6775::RULES.keywords, deck_limit: authored::card_6775::RULES.deck_limit }, effect: authored::card_6775::RULES.checked_effect(), triggers: authored::card_6775::RULES.triggers, activated: authored::card_6775::RULES.activated, enters: authored::card_6775::RULES.enters, entry: authored::card_6775::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_6775::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gruesome Realization", oracle_id: Some("c24e34e7-0ac6-451a-b73b-31c7f96d123f"), mana_cost: "{1}{B}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6776::RULES.keywords, deck_limit: authored::card_6776::RULES.deck_limit }, effect: authored::card_6776::RULES.checked_effect(), triggers: authored::card_6776::RULES.triggers, activated: authored::card_6776::RULES.activated, enters: authored::card_6776::RULES.enters, entry: authored::card_6776::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 1 }, rules: &authored::card_6776::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gurgling Anointer", oracle_id: Some("22fa5324-ed3b-4b97-89b4-31c1f86d6ead"), mana_cost: "{2}{B}", type_line: "Creature — Phyrexian Horror", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6777::RULES.keywords, deck_limit: authored::card_6777::RULES.deck_limit }, effect: authored::card_6777::RULES.checked_effect(), triggers: authored::card_6777::RULES.triggers, activated: authored::card_6777::RULES.activated, enters: authored::card_6777::RULES.enters, entry: authored::card_6777::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_6777::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gwenna, Eyes of Gaea", oracle_id: Some("7d95e72a-461e-4993-a190-847466a4b17c"), mana_cost: "{2}{G}", type_line: "Legendary Creature — Elf Druid Scout", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6778::RULES.keywords, deck_limit: authored::card_6778::RULES.deck_limit }, effect: authored::card_6778::RULES.checked_effect(), triggers: authored::card_6778::RULES.triggers, activated: authored::card_6778::RULES.activated, enters: authored::card_6778::RULES.enters, entry: authored::card_6778::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_6778::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hajar, Loyal Bodyguard", oracle_id: Some("63584001-7f58-42ee-b072-914baa66c78a"), mana_cost: "{R}{G}", type_line: "Legendary Creature — Human Soldier", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6779::RULES.keywords, deck_limit: authored::card_6779::RULES.deck_limit }, effect: authored::card_6779::RULES.checked_effect(), triggers: authored::card_6779::RULES.triggers, activated: authored::card_6779::RULES.activated, enters: authored::card_6779::RULES.enters, entry: authored::card_6779::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 0 }, rules: &authored::card_6779::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hall of Tagsin", oracle_id: Some("fd809587-773c-47ec-8676-cefef6d1e38f"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6780::RULES.keywords, deck_limit: authored::card_6780::RULES.deck_limit }, effect: authored::card_6780::RULES.checked_effect(), triggers: authored::card_6780::RULES.triggers, activated: authored::card_6780::RULES.activated, enters: authored::card_6780::RULES.enters, entry: authored::card_6780::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6780::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Harbin, Vanguard Aviator", oracle_id: Some("d827575f-e364-4a20-887e-3091e5501a4f"), mana_cost: "{W}{U}", type_line: "Legendary Creature — Human Soldier", oracle_keywords: &["Flying"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6781::RULES.keywords, deck_limit: authored::card_6781::RULES.deck_limit }, effect: authored::card_6781::RULES.checked_effect(), triggers: authored::card_6781::RULES.triggers, activated: authored::card_6781::RULES.activated, enters: authored::card_6781::RULES.enters, entry: authored::card_6781::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6781::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Haywire Mite", oracle_id: Some("749d2994-44e7-40d3-8630-7bebed239e9e"), mana_cost: "{1}", type_line: "Artifact Creature — Insect", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6782::RULES.keywords, deck_limit: authored::card_6782::RULES.deck_limit }, effect: authored::card_6782::RULES.checked_effect(), triggers: authored::card_6782::RULES.triggers, activated: authored::card_6782::RULES.activated, enters: authored::card_6782::RULES.enters, entry: authored::card_6782::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6782::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Heavyweight Demolisher", oracle_id: Some("fe71ada0-ac86-4035-9b6b-4c24ae65034c"), mana_cost: "{7}", type_line: "Artifact Creature — Construct", oracle_keywords: &["Unearth", "Menace"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6783::RULES.keywords, deck_limit: authored::card_6783::RULES.deck_limit }, effect: authored::card_6783::RULES.checked_effect(), triggers: authored::card_6783::RULES.triggers, activated: authored::card_6783::RULES.activated, enters: authored::card_6783::RULES.enters, entry: authored::card_6783::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 7 }, rules: &authored::card_6783::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hero of the Dunes", oracle_id: Some("eb6f936e-8dba-49da-84fc-de240b11b8e4"), mana_cost: "{3}{W}{B}", type_line: "Creature — Human Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6784::RULES.keywords, deck_limit: authored::card_6784::RULES.deck_limit }, effect: authored::card_6784::RULES.checked_effect(), triggers: authored::card_6784::RULES.triggers, activated: authored::card_6784::RULES.activated, enters: authored::card_6784::RULES.enters, entry: authored::card_6784::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_6784::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hoarding Recluse", oracle_id: Some("5fc09704-56cf-4e47-bd96-27ac34434941"), mana_cost: "{3}{G}", type_line: "Creature — Spider", oracle_keywords: &["Reach", "Deathtouch"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6785::RULES.keywords, deck_limit: authored::card_6785::RULES.deck_limit }, effect: authored::card_6785::RULES.checked_effect(), triggers: authored::card_6785::RULES.triggers, activated: authored::card_6785::RULES.activated, enters: authored::card_6785::RULES.enters, entry: authored::card_6785::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_6785::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Horned Stoneseeker", oracle_id: Some("78d74d6a-e1aa-4d70-92c3-b5338959d2fb"), mana_cost: "{1}{R}", type_line: "Creature — Lizard", oracle_keywords: &["Menace"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6786::RULES.keywords, deck_limit: authored::card_6786::RULES.deck_limit }, effect: authored::card_6786::RULES.checked_effect(), triggers: authored::card_6786::RULES.triggers, activated: authored::card_6786::RULES.activated, enters: authored::card_6786::RULES.enters, entry: authored::card_6786::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_6786::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hostile Negotiations", oracle_id: Some("c5cbd852-c42f-4592-a0bb-a8bffa2dd2f4"), mana_cost: "{3}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6787::RULES.keywords, deck_limit: authored::card_6787::RULES.deck_limit }, effect: authored::card_6787::RULES.checked_effect(), triggers: authored::card_6787::RULES.triggers, activated: authored::card_6787::RULES.activated, enters: authored::card_6787::RULES.enters, entry: authored::card_6787::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_6787::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hulking Metamorph", oracle_id: Some("b2b09dc3-8239-4f3b-91d2-e7cbbdc062f7"), mana_cost: "{9}", type_line: "Artifact Creature — Shapeshifter", oracle_keywords: &["Prototype"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6788::RULES.keywords, deck_limit: authored::card_6788::RULES.deck_limit }, effect: authored::card_6788::RULES.checked_effect(), triggers: authored::card_6788::RULES.triggers, activated: authored::card_6788::RULES.activated, enters: authored::card_6788::RULES.enters, entry: authored::card_6788::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 9 }, rules: &authored::card_6788::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hurkyl's Final Meditation", oracle_id: Some("a2099033-42d9-47ac-90c7-b41b55b7dadd"), mana_cost: "{4}{U}{U}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6789::RULES.keywords, deck_limit: authored::card_6789::RULES.deck_limit }, effect: authored::card_6789::RULES.checked_effect(), triggers: authored::card_6789::RULES.triggers, activated: authored::card_6789::RULES.activated, enters: authored::card_6789::RULES.enters, entry: authored::card_6789::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 3, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_6789::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hurkyl, Master Wizard", oracle_id: Some("957df9f4-73e9-4540-b838-52f65d0c62ee"), mana_cost: "{1}{U}{U}", type_line: "Legendary Creature — Human Wizard Advisor", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6790::RULES.keywords, deck_limit: authored::card_6790::RULES.deck_limit }, effect: authored::card_6790::RULES.checked_effect(), triggers: authored::card_6790::RULES.triggers, activated: authored::card_6790::RULES.activated, enters: authored::card_6790::RULES.enters, entry: authored::card_6790::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6790::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "In the Trenches", oracle_id: Some("1612a08f-fc1f-45cf-ae03-5f021a46869d"), mana_cost: "{1}{W}{W}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6791::RULES.keywords, deck_limit: authored::card_6791::RULES.deck_limit }, effect: authored::card_6791::RULES.checked_effect(), triggers: authored::card_6791::RULES.triggers, activated: authored::card_6791::RULES.activated, enters: authored::card_6791::RULES.enters, entry: authored::card_6791::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6791::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Involuntary Cooldown", oracle_id: Some("4640ce0e-f82f-4bfd-93fc-2d865863fc2e"), mana_cost: "{3}{U}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6792::RULES.keywords, deck_limit: authored::card_6792::RULES.deck_limit }, effect: authored::card_6792::RULES.checked_effect(), triggers: authored::card_6792::RULES.triggers, activated: authored::card_6792::RULES.activated, enters: authored::card_6792::RULES.enters, entry: authored::card_6792::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6792::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Iron-Craw Crusher", oracle_id: Some("b04f45de-cb35-45a4-b039-0bf008c3ca56"), mana_cost: "{7}", type_line: "Artifact Creature — Wurm", oracle_keywords: &["Prototype"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6793::RULES.keywords, deck_limit: authored::card_6793::RULES.deck_limit }, effect: authored::card_6793::RULES.checked_effect(), triggers: authored::card_6793::RULES.triggers, activated: authored::card_6793::RULES.activated, enters: authored::card_6793::RULES.enters, entry: authored::card_6793::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 7 }, rules: &authored::card_6793::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Junkyard Genius", oracle_id: Some("68d4d753-5e53-48a6-8ba2-56020893c239"), mana_cost: "{1}{B}{R}", type_line: "Creature — Human Artificer", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6794::RULES.keywords, deck_limit: authored::card_6794::RULES.deck_limit }, effect: authored::card_6794::RULES.checked_effect(), triggers: authored::card_6794::RULES.triggers, activated: authored::card_6794::RULES.activated, enters: authored::card_6794::RULES.enters, entry: authored::card_6794::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 1 }, rules: &authored::card_6794::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kayla's Command", oracle_id: Some("3d937cd9-b1e1-406d-9e29-3b9d3ceea3be"), mana_cost: "{1}{W}{W}", type_line: "Sorcery", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6795::RULES.keywords, deck_limit: authored::card_6795::RULES.deck_limit }, effect: authored::card_6795::RULES.checked_effect(), triggers: authored::card_6795::RULES.triggers, activated: authored::card_6795::RULES.activated, enters: authored::card_6795::RULES.enters, entry: authored::card_6795::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6795::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kayla's Reconstruction", oracle_id: Some("43bae4b3-57e8-4d9a-9d1b-9805b0e0fff5"), mana_cost: "{X}{W}{W}{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6796::RULES.keywords, deck_limit: authored::card_6796::RULES.deck_limit }, effect: authored::card_6796::RULES.checked_effect(), triggers: authored::card_6796::RULES.triggers, activated: authored::card_6796::RULES.activated, enters: authored::card_6796::RULES.enters, entry: authored::card_6796::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [3, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6796::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Keeper of the Cadence", oracle_id: Some("3b3c5fc6-6c4a-4e23-9625-5954d1986160"), mana_cost: "{4}{U}", type_line: "Creature — Human Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6797::RULES.keywords, deck_limit: authored::card_6797::RULES.deck_limit }, effect: authored::card_6797::RULES.checked_effect(), triggers: authored::card_6797::RULES.triggers, activated: authored::card_6797::RULES.activated, enters: authored::card_6797::RULES.enters, entry: authored::card_6797::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_6797::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kill-Zone Acrobat", oracle_id: Some("7c3982c5-6af3-4937-8d1f-e006f4e89342"), mana_cost: "{2}{B}", type_line: "Creature — Human Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6798::RULES.keywords, deck_limit: authored::card_6798::RULES.deck_limit }, effect: authored::card_6798::RULES.checked_effect(), triggers: authored::card_6798::RULES.triggers, activated: authored::card_6798::RULES.activated, enters: authored::card_6798::RULES.enters, entry: authored::card_6798::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_6798::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Koilos Roc", oracle_id: Some("0956c0f5-ff1d-43d5-88de-4c2d603cf798"), mana_cost: "{4}{U}", type_line: "Creature — Bird", oracle_keywords: &["Flying", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6799::RULES.keywords, deck_limit: authored::card_6799::RULES.deck_limit }, effect: authored::card_6799::RULES.checked_effect(), triggers: authored::card_6799::RULES.triggers, activated: authored::card_6799::RULES.activated, enters: authored::card_6799::RULES.enters, entry: authored::card_6799::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_6799::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lat-Nam Adept", oracle_id: Some("0d5a1870-6d26-47e7-a86c-f3ff15cb0707"), mana_cost: "{3}{U}", type_line: "Creature — Human Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6800::RULES.keywords, deck_limit: authored::card_6800::RULES.deck_limit }, effect: authored::card_6800::RULES.checked_effect(), triggers: authored::card_6800::RULES.triggers, activated: authored::card_6800::RULES.activated, enters: authored::card_6800::RULES.enters, entry: authored::card_6800::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6800::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lay Down Arms", oracle_id: Some("aa91d092-7f4a-4e4d-85db-e200692f3d9d"), mana_cost: "{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6801::RULES.keywords, deck_limit: authored::card_6801::RULES.deck_limit }, effect: authored::card_6801::RULES.checked_effect(), triggers: authored::card_6801::RULES.triggers, activated: authored::card_6801::RULES.activated, enters: authored::card_6801::RULES.enters, entry: authored::card_6801::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6801::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Legions to Ashes", oracle_id: Some("dc29cb25-57f5-4cac-9764-efa644b41296"), mana_cost: "{1}{W}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6802::RULES.keywords, deck_limit: authored::card_6802::RULES.deck_limit }, effect: authored::card_6802::RULES.checked_effect(), triggers: authored::card_6802::RULES.triggers, activated: authored::card_6802::RULES.activated, enters: authored::card_6802::RULES.enters, entry: authored::card_6802::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_6802::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Levitating Statue", oracle_id: Some("259ca16d-7753-402b-bcd0-2425500dee99"), mana_cost: "{2}", type_line: "Artifact", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6803::RULES.keywords, deck_limit: authored::card_6803::RULES.deck_limit }, effect: authored::card_6803::RULES.checked_effect(), triggers: authored::card_6803::RULES.triggers, activated: authored::card_6803::RULES.activated, enters: authored::card_6803::RULES.enters, entry: authored::card_6803::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6803::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Liberator, Urza's Battlethopter", oracle_id: Some("798a4a6f-7443-4e8e-afcb-0a694fdfcbb3"), mana_cost: "{3}", type_line: "Legendary Artifact Creature — Thopter", oracle_keywords: &["Flying", "Flash"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6804::RULES.keywords, deck_limit: authored::card_6804::RULES.deck_limit }, effect: authored::card_6804::RULES.checked_effect(), triggers: authored::card_6804::RULES.triggers, activated: authored::card_6804::RULES.activated, enters: authored::card_6804::RULES.enters, entry: authored::card_6804::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6804::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Llanowar Wastes", oracle_id: Some("32116127-cf96-4a1b-8896-a1ebc087b597"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6805::RULES.keywords, deck_limit: authored::card_6805::RULES.deck_limit }, effect: authored::card_6805::RULES.checked_effect(), triggers: authored::card_6805::RULES.triggers, activated: authored::card_6805::RULES.activated, enters: authored::card_6805::RULES.enters, entry: authored::card_6805::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6805::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Loran of the Third Path", oracle_id: Some("b3d81980-76f2-44e2-b1c9-01e30c726312"), mana_cost: "{2}{W}", type_line: "Legendary Creature — Human Artificer", oracle_keywords: &["Vigilance"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6806::RULES.keywords, deck_limit: authored::card_6806::RULES.deck_limit }, effect: authored::card_6806::RULES.checked_effect(), triggers: authored::card_6806::RULES.triggers, activated: authored::card_6806::RULES.activated, enters: authored::card_6806::RULES.enters, entry: authored::card_6806::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6806::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Loran's Escape", oracle_id: Some("1a9048d6-f3fa-4f3b-9baa-35318177bc6e"), mana_cost: "{W}", type_line: "Instant", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6807::RULES.keywords, deck_limit: authored::card_6807::RULES.deck_limit }, effect: authored::card_6807::RULES.checked_effect(), triggers: authored::card_6807::RULES.triggers, activated: authored::card_6807::RULES.activated, enters: authored::card_6807::RULES.enters, entry: authored::card_6807::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6807::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Loran, Disciple of History", oracle_id: Some("9d1f232c-e904-46f6-a4b7-24ca2ede711c"), mana_cost: "{3}{W}", type_line: "Legendary Creature — Human Artificer", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6808::RULES.keywords, deck_limit: authored::card_6808::RULES.deck_limit }, effect: authored::card_6808::RULES.checked_effect(), triggers: authored::card_6808::RULES.triggers, activated: authored::card_6808::RULES.activated, enters: authored::card_6808::RULES.enters, entry: authored::card_6808::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6808::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Machine Over Matter", oracle_id: Some("37069c66-c17a-40ac-80f4-14ef49d18008"), mana_cost: "{1}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6809::RULES.keywords, deck_limit: authored::card_6809::RULES.deck_limit }, effect: authored::card_6809::RULES.checked_effect(), triggers: authored::card_6809::RULES.triggers, activated: authored::card_6809::RULES.activated, enters: authored::card_6809::RULES.enters, entry: authored::card_6809::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6809::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mask of the Jadecrafter", oracle_id: Some("b1870fff-b87e-434e-8d4c-d9e60f7f4284"), mana_cost: "{2}", type_line: "Artifact", oracle_keywords: &["Unearth"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6810::RULES.keywords, deck_limit: authored::card_6810::RULES.deck_limit }, effect: authored::card_6810::RULES.checked_effect(), triggers: authored::card_6810::RULES.triggers, activated: authored::card_6810::RULES.activated, enters: authored::card_6810::RULES.enters, entry: authored::card_6810::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6810::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mass Production", oracle_id: Some("20150b58-a442-472c-8191-b44581322eeb"), mana_cost: "{5}{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6811::RULES.keywords, deck_limit: authored::card_6811::RULES.deck_limit }, effect: authored::card_6811::RULES.checked_effect(), triggers: authored::card_6811::RULES.triggers, activated: authored::card_6811::RULES.activated, enters: authored::card_6811::RULES.enters, entry: authored::card_6811::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_6811::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mechanized Warfare", oracle_id: Some("c912a43b-8994-434e-84c0-f4cf58abbd42"), mana_cost: "{1}{R}{R}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6812::RULES.keywords, deck_limit: authored::card_6812::RULES.deck_limit }, effect: authored::card_6812::RULES.checked_effect(), triggers: authored::card_6812::RULES.triggers, activated: authored::card_6812::RULES.activated, enters: authored::card_6812::RULES.enters, entry: authored::card_6812::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 1 }, rules: &authored::card_6812::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Meticulous Excavation", oracle_id: Some("6dff1d15-604f-4eea-9b7a-0c0ba6afbbac"), mana_cost: "{W}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6813::RULES.keywords, deck_limit: authored::card_6813::RULES.deck_limit }, effect: authored::card_6813::RULES.checked_effect(), triggers: authored::card_6813::RULES.triggers, activated: authored::card_6813::RULES.activated, enters: authored::card_6813::RULES.enters, entry: authored::card_6813::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6813::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mightstone's Animation", oracle_id: Some("de68a69a-0c4e-43b9-821d-2fe2269b5e48"), mana_cost: "{3}{U}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6814::RULES.keywords, deck_limit: authored::card_6814::RULES.deck_limit }, effect: authored::card_6814::RULES.checked_effect(), triggers: authored::card_6814::RULES.triggers, activated: authored::card_6814::RULES.activated, enters: authored::card_6814::RULES.enters, entry: authored::card_6814::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6814::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Military Discipline", oracle_id: Some("c910c1c0-2b78-4e0f-bb55-e0581b2e07e8"), mana_cost: "{W}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6815::RULES.keywords, deck_limit: authored::card_6815::RULES.deck_limit }, effect: authored::card_6815::RULES.checked_effect(), triggers: authored::card_6815::RULES.triggers, activated: authored::card_6815::RULES.activated, enters: authored::card_6815::RULES.enters, entry: authored::card_6815::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6815::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mine Worker", oracle_id: Some("4de71245-9d9b-44ca-9c13-37dc3dfbbcd5"), mana_cost: "{2}", type_line: "Artifact Creature — Assembly-Worker", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6816::RULES.keywords, deck_limit: authored::card_6816::RULES.deck_limit }, effect: authored::card_6816::RULES.checked_effect(), triggers: authored::card_6816::RULES.triggers, activated: authored::card_6816::RULES.activated, enters: authored::card_6816::RULES.enters, entry: authored::card_6816::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6816::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Misery's Shadow", oracle_id: Some("928c62fe-9c4d-4e89-bd7a-0d3b6a81f393"), mana_cost: "{1}{B}", type_line: "Creature — Shade", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6817::RULES.keywords, deck_limit: authored::card_6817::RULES.deck_limit }, effect: authored::card_6817::RULES.checked_effect(), triggers: authored::card_6817::RULES.triggers, activated: authored::card_6817::RULES.activated, enters: authored::card_6817::RULES.enters, entry: authored::card_6817::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_6817::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mishra's Command", oracle_id: Some("25434ea3-bcfa-4dae-a16e-10ab87ce32af"), mana_cost: "{X}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6818::RULES.keywords, deck_limit: authored::card_6818::RULES.deck_limit }, effect: authored::card_6818::RULES.checked_effect(), triggers: authored::card_6818::RULES.triggers, activated: authored::card_6818::RULES.activated, enters: authored::card_6818::RULES.enters, entry: authored::card_6818::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_6818::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mishra's Domination", oracle_id: Some("ede2354a-64b0-402c-8fbe-9da90f811a9b"), mana_cost: "{1}{R}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6819::RULES.keywords, deck_limit: authored::card_6819::RULES.deck_limit }, effect: authored::card_6819::RULES.checked_effect(), triggers: authored::card_6819::RULES.triggers, activated: authored::card_6819::RULES.activated, enters: authored::card_6819::RULES.enters, entry: authored::card_6819::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_6819::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mishra's Foundry", oracle_id: Some("b43e9772-6ad4-49c7-9557-b18ee1e4587d"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6820::RULES.keywords, deck_limit: authored::card_6820::RULES.deck_limit }, effect: authored::card_6820::RULES.checked_effect(), triggers: authored::card_6820::RULES.triggers, activated: authored::card_6820::RULES.activated, enters: authored::card_6820::RULES.enters, entry: authored::card_6820::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6820::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mishra's Juggernaut", oracle_id: Some("fa6fa2f5-eb9b-402e-82f4-e0a8d30df245"), mana_cost: "{5}", type_line: "Artifact Creature — Juggernaut", oracle_keywords: &["Unearth", "Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6821::RULES.keywords, deck_limit: authored::card_6821::RULES.deck_limit }, effect: authored::card_6821::RULES.checked_effect(), triggers: authored::card_6821::RULES.triggers, activated: authored::card_6821::RULES.activated, enters: authored::card_6821::RULES.enters, entry: authored::card_6821::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_6821::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mishra's Onslaught", oracle_id: Some("3684edb5-bbf1-4ed7-b5b7-f24b452dbd64"), mana_cost: "{3}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6822::RULES.keywords, deck_limit: authored::card_6822::RULES.deck_limit }, effect: authored::card_6822::RULES.checked_effect(), triggers: authored::card_6822::RULES.triggers, activated: authored::card_6822::RULES.activated, enters: authored::card_6822::RULES.enters, entry: authored::card_6822::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_6822::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mishra's Research Desk", oracle_id: Some("95ac482c-c6ad-49b4-937e-460241ae355f"), mana_cost: "{1}", type_line: "Artifact", oracle_keywords: &["Unearth"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6823::RULES.keywords, deck_limit: authored::card_6823::RULES.deck_limit }, effect: authored::card_6823::RULES.checked_effect(), triggers: authored::card_6823::RULES.triggers, activated: authored::card_6823::RULES.activated, enters: authored::card_6823::RULES.enters, entry: authored::card_6823::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6823::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mishra, Claimed by Gix", oracle_id: Some("26a623a1-60c9-47e3-af96-616e29551865"), mana_cost: "{2}{B}{R}", type_line: "Legendary Creature — Phyrexian Human Artificer", oracle_keywords: &["Meld"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6824::RULES.keywords, deck_limit: authored::card_6824::RULES.deck_limit }, effect: authored::card_6824::RULES.checked_effect(), triggers: authored::card_6824::RULES.triggers, activated: authored::card_6824::RULES.activated, enters: authored::card_6824::RULES.enters, entry: authored::card_6824::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 2 }, rules: &authored::card_6824::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mishra, Excavation Prodigy", oracle_id: Some("4eba0e29-985b-4763-9a70-0946ba044b43"), mana_cost: "{2}{R}", type_line: "Legendary Creature — Human Artificer", oracle_keywords: &["Haste"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6825::RULES.keywords, deck_limit: authored::card_6825::RULES.deck_limit }, effect: authored::card_6825::RULES.checked_effect(), triggers: authored::card_6825::RULES.triggers, activated: authored::card_6825::RULES.activated, enters: authored::card_6825::RULES.enters, entry: authored::card_6825::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_6825::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mishra, Lost to Phyrexia", oracle_id: Some("3989308a-4c0f-493a-b38f-cb4f5019dfe7"), mana_cost: "", type_line: "Legendary Artifact Creature — Phyrexian Artificer", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6826::RULES.keywords, deck_limit: authored::card_6826::RULES.deck_limit }, effect: authored::card_6826::RULES.checked_effect(), triggers: authored::card_6826::RULES.triggers, activated: authored::card_6826::RULES.activated, enters: authored::card_6826::RULES.enters, entry: authored::card_6826::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6826::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mishra, Tamer of Mak Fawa", oracle_id: Some("3be40d81-9be5-4f39-8ce4-920c26cf2748"), mana_cost: "{3}{B}{R}", type_line: "Legendary Creature — Human Artificer", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6827::RULES.keywords, deck_limit: authored::card_6827::RULES.deck_limit }, effect: authored::card_6827::RULES.checked_effect(), triggers: authored::card_6827::RULES.triggers, activated: authored::card_6827::RULES.activated, enters: authored::card_6827::RULES.enters, entry: authored::card_6827::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 3 }, rules: &authored::card_6827::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Moment of Defiance", oracle_id: Some("257f81fb-b3c9-4ebe-9889-dd0ef960bba3"), mana_cost: "{2}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6828::RULES.keywords, deck_limit: authored::card_6828::RULES.deck_limit }, effect: authored::card_6828::RULES.checked_effect(), triggers: authored::card_6828::RULES.triggers, activated: authored::card_6828::RULES.activated, enters: authored::card_6828::RULES.enters, entry: authored::card_6828::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_6828::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Monastery Swiftspear", oracle_id: Some("dafd2713-d1bc-474b-b390-d2ff20b5375e"), mana_cost: "{R}", type_line: "Creature — Human Monk", oracle_keywords: &["Prowess", "Haste"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6829::RULES.keywords, deck_limit: authored::card_6829::RULES.deck_limit }, effect: authored::card_6829::RULES.checked_effect(), triggers: authored::card_6829::RULES.triggers, activated: authored::card_6829::RULES.activated, enters: authored::card_6829::RULES.enters, entry: authored::card_6829::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_6829::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Myrel, Shield of Argive", oracle_id: Some("503094aa-6f8f-42c1-ad5a-9305934e5f0c"), mana_cost: "{3}{W}", type_line: "Legendary Creature — Human Soldier", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6830::RULES.keywords, deck_limit: authored::card_6830::RULES.deck_limit }, effect: authored::card_6830::RULES.checked_effect(), triggers: authored::card_6830::RULES.triggers, activated: authored::card_6830::RULES.activated, enters: authored::card_6830::RULES.enters, entry: authored::card_6830::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6830::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "No One Left Behind", oracle_id: Some("afe8fd01-f0c7-46a5-9e9c-e8b9599cd19a"), mana_cost: "{4}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6831::RULES.keywords, deck_limit: authored::card_6831::RULES.deck_limit }, effect: authored::card_6831::RULES.checked_effect(), triggers: authored::card_6831::RULES.triggers, activated: authored::card_6831::RULES.activated, enters: authored::card_6831::RULES.enters, entry: authored::card_6831::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_6831::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Obstinate Baloth", oracle_id: Some("ee2ab1ab-be1e-4e56-99f2-7784f7350b41"), mana_cost: "{2}{G}{G}", type_line: "Creature — Beast", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6832::RULES.keywords, deck_limit: authored::card_6832::RULES.deck_limit }, effect: authored::card_6832::RULES.checked_effect(), triggers: authored::card_6832::RULES.triggers, activated: authored::card_6832::RULES.activated, enters: authored::card_6832::RULES.enters, entry: authored::card_6832::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 2 }, rules: &authored::card_6832::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "One with the Multiverse", oracle_id: Some("06bb4272-25d1-46db-8585-15f919267e1e"), mana_cost: "{6}{U}{U}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6833::RULES.keywords, deck_limit: authored::card_6833::RULES.deck_limit }, effect: authored::card_6833::RULES.checked_effect(), triggers: authored::card_6833::RULES.triggers, activated: authored::card_6833::RULES.activated, enters: authored::card_6833::RULES.enters, entry: authored::card_6833::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 6 }, rules: &authored::card_6833::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Over the Top", oracle_id: Some("b82d8bdf-e292-490a-aee7-d830cc2c29df"), mana_cost: "{5}{R}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6834::RULES.keywords, deck_limit: authored::card_6834::RULES.deck_limit }, effect: authored::card_6834::RULES.checked_effect(), triggers: authored::card_6834::RULES.triggers, activated: authored::card_6834::RULES.activated, enters: authored::card_6834::RULES.enters, entry: authored::card_6834::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 5 }, rules: &authored::card_6834::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Overwhelming Remorse", oracle_id: Some("bb4507c1-1e5d-48b5-8fc0-1d26bd1c9e72"), mana_cost: "{4}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6835::RULES.keywords, deck_limit: authored::card_6835::RULES.deck_limit }, effect: authored::card_6835::RULES.checked_effect(), triggers: authored::card_6835::RULES.triggers, activated: authored::card_6835::RULES.activated, enters: authored::card_6835::RULES.enters, entry: authored::card_6835::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_6835::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Penregon Strongbull", oracle_id: Some("a4e34111-aefd-4c61-a6e3-ac8895799c3f"), mana_cost: "{2}{R}", type_line: "Creature — Minotaur", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6836::RULES.keywords, deck_limit: authored::card_6836::RULES.deck_limit }, effect: authored::card_6836::RULES.checked_effect(), triggers: authored::card_6836::RULES.triggers, activated: authored::card_6836::RULES.activated, enters: authored::card_6836::RULES.enters, entry: authored::card_6836::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_6836::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Perennial Behemoth", oracle_id: Some("ee4b7aca-31dd-4369-8e85-b300892b9b41"), mana_cost: "{5}", type_line: "Artifact Creature — Beast", oracle_keywords: &["Unearth"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6837::RULES.keywords, deck_limit: authored::card_6837::RULES.deck_limit }, effect: authored::card_6837::RULES.checked_effect(), triggers: authored::card_6837::RULES.triggers, activated: authored::card_6837::RULES.activated, enters: authored::card_6837::RULES.enters, entry: authored::card_6837::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_6837::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Perimeter Patrol", oracle_id: Some("ef625caf-c5d3-47f4-b1fb-bd040c5d864c"), mana_cost: "{2}{G}", type_line: "Creature — Human Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6838::RULES.keywords, deck_limit: authored::card_6838::RULES.deck_limit }, effect: authored::card_6838::RULES.checked_effect(), triggers: authored::card_6838::RULES.triggers, activated: authored::card_6838::RULES.activated, enters: authored::card_6838::RULES.enters, entry: authored::card_6838::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_6838::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Phalanx Vanguard", oracle_id: Some("265f461e-d076-4119-8ea4-96360305f3a0"), mana_cost: "{1}{W}", type_line: "Creature — Human Soldier", oracle_keywords: &["Vigilance"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6839::RULES.keywords, deck_limit: authored::card_6839::RULES.deck_limit }, effect: authored::card_6839::RULES.checked_effect(), triggers: authored::card_6839::RULES.triggers, activated: authored::card_6839::RULES.activated, enters: authored::card_6839::RULES.enters, entry: authored::card_6839::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6839::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Phyrexian Dragon Engine", oracle_id: Some("022b42a6-ee0f-4080-b973-c1b68938c3be"), mana_cost: "{3}", type_line: "Artifact Creature — Phyrexian Dragon", oracle_keywords: &["Unearth", "Double strike"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6840::RULES.keywords, deck_limit: authored::card_6840::RULES.deck_limit }, effect: authored::card_6840::RULES.checked_effect(), triggers: authored::card_6840::RULES.triggers, activated: authored::card_6840::RULES.activated, enters: authored::card_6840::RULES.enters, entry: authored::card_6840::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6840::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Phyrexian Fleshgorger", oracle_id: Some("d3a5a830-cd14-49da-9412-c50049c74c92"), mana_cost: "{7}", type_line: "Artifact Creature — Phyrexian Wurm", oracle_keywords: &["Lifelink", "Menace", "Ward", "Prototype"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6841::RULES.keywords, deck_limit: authored::card_6841::RULES.deck_limit }, effect: authored::card_6841::RULES.checked_effect(), triggers: authored::card_6841::RULES.triggers, activated: authored::card_6841::RULES.activated, enters: authored::card_6841::RULES.enters, entry: authored::card_6841::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 7 }, rules: &authored::card_6841::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Platoon Dispenser", oracle_id: Some("339c39d9-7e10-458e-b602-4f0550840436"), mana_cost: "{5}", type_line: "Artifact Creature — Construct", oracle_keywords: &["Unearth"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6842::RULES.keywords, deck_limit: authored::card_6842::RULES.deck_limit }, effect: authored::card_6842::RULES.checked_effect(), triggers: authored::card_6842::RULES.triggers, activated: authored::card_6842::RULES.activated, enters: authored::card_6842::RULES.enters, entry: authored::card_6842::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_6842::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Portal to Phyrexia", oracle_id: Some("301d1d8e-d3fc-4010-8b29-4724fa0b31cd"), mana_cost: "{9}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6843::RULES.keywords, deck_limit: authored::card_6843::RULES.deck_limit }, effect: authored::card_6843::RULES.checked_effect(), triggers: authored::card_6843::RULES.triggers, activated: authored::card_6843::RULES.activated, enters: authored::card_6843::RULES.enters, entry: authored::card_6843::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 9 }, rules: &authored::card_6843::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Power Plant Worker", oracle_id: Some("054c6250-ac96-42f6-931d-925761ab7764"), mana_cost: "{5}", type_line: "Artifact Creature — Assembly-Worker", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6844::RULES.keywords, deck_limit: authored::card_6844::RULES.deck_limit }, effect: authored::card_6844::RULES.checked_effect(), triggers: authored::card_6844::RULES.triggers, activated: authored::card_6844::RULES.activated, enters: authored::card_6844::RULES.enters, entry: authored::card_6844::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_6844::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Powerstone Engineer", oracle_id: Some("f2ffc999-609f-4424-8d40-ebc042357a40"), mana_cost: "{1}{W}", type_line: "Creature — Human Artificer", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6845::RULES.keywords, deck_limit: authored::card_6845::RULES.deck_limit }, effect: authored::card_6845::RULES.checked_effect(), triggers: authored::card_6845::RULES.triggers, activated: authored::card_6845::RULES.activated, enters: authored::card_6845::RULES.enters, entry: authored::card_6845::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6845::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Powerstone Fracture", oracle_id: Some("f13baf38-27fc-4c5d-8fee-459eefdb32da"), mana_cost: "{1}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6846::RULES.keywords, deck_limit: authored::card_6846::RULES.deck_limit }, effect: authored::card_6846::RULES.checked_effect(), triggers: authored::card_6846::RULES.triggers, activated: authored::card_6846::RULES.activated, enters: authored::card_6846::RULES.enters, entry: authored::card_6846::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_6846::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Prison Sentence", oracle_id: Some("6d9f2fe0-5657-45b4-9431-36e0f6c8eba2"), mana_cost: "{2}{W}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant", "Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6847::RULES.keywords, deck_limit: authored::card_6847::RULES.deck_limit }, effect: authored::card_6847::RULES.checked_effect(), triggers: authored::card_6847::RULES.triggers, activated: authored::card_6847::RULES.activated, enters: authored::card_6847::RULES.enters, entry: authored::card_6847::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6847::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pyrrhic Blast", oracle_id: Some("98ec58aa-8776-4a19-bff8-e288a9bd6bac"), mana_cost: "{3}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6848::RULES.keywords, deck_limit: authored::card_6848::RULES.deck_limit }, effect: authored::card_6848::RULES.checked_effect(), triggers: authored::card_6848::RULES.triggers, activated: authored::card_6848::RULES.activated, enters: authored::card_6848::RULES.enters, entry: authored::card_6848::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_6848::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Queen Kayla bin-Kroog", oracle_id: Some("10c2428f-6e4a-4b92-9087-720242a5c25c"), mana_cost: "{1}{R}{W}", type_line: "Legendary Creature — Human Noble", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6849::RULES.keywords, deck_limit: authored::card_6849::RULES.deck_limit }, effect: authored::card_6849::RULES.checked_effect(), triggers: authored::card_6849::RULES.triggers, activated: authored::card_6849::RULES.activated, enters: authored::card_6849::RULES.enters, entry: authored::card_6849::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_6849::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ravenous Gigamole", oracle_id: Some("68f4e3e5-2f0d-4d2d-84f6-d1e824a0dcf0"), mana_cost: "{3}{B}", type_line: "Creature — Mole Horror", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6850::RULES.keywords, deck_limit: authored::card_6850::RULES.deck_limit }, effect: authored::card_6850::RULES.checked_effect(), triggers: authored::card_6850::RULES.triggers, activated: authored::card_6850::RULES.activated, enters: authored::card_6850::RULES.enters, entry: authored::card_6850::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_6850::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Raze to the Ground", oracle_id: Some("efe24eed-e1e2-4807-ae61-2e5be529ae3c"), mana_cost: "{2}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6851::RULES.keywords, deck_limit: authored::card_6851::RULES.deck_limit }, effect: authored::card_6851::RULES.checked_effect(), triggers: authored::card_6851::RULES.triggers, activated: authored::card_6851::RULES.activated, enters: authored::card_6851::RULES.enters, entry: authored::card_6851::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_6851::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Razorlash Transmogrant", oracle_id: Some("580996d4-db9a-4b57-a0e1-a2dbb524121a"), mana_cost: "{2}", type_line: "Artifact Creature — Zombie", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6852::RULES.keywords, deck_limit: authored::card_6852::RULES.deck_limit }, effect: authored::card_6852::RULES.checked_effect(), triggers: authored::card_6852::RULES.triggers, activated: authored::card_6852::RULES.activated, enters: authored::card_6852::RULES.enters, entry: authored::card_6852::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6852::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Recommission", oracle_id: Some("e43e8c00-f1e7-49d2-bb27-f1c16d85cc22"), mana_cost: "{1}{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6853::RULES.keywords, deck_limit: authored::card_6853::RULES.deck_limit }, effect: authored::card_6853::RULES.checked_effect(), triggers: authored::card_6853::RULES.triggers, activated: authored::card_6853::RULES.activated, enters: authored::card_6853::RULES.enters, entry: authored::card_6853::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6853::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Reconstructed Thopter", oracle_id: Some("c87ff8e8-a3da-4848-9881-fbc896acf7c5"), mana_cost: "{3}", type_line: "Artifact Creature — Thopter", oracle_keywords: &["Flying", "Unearth"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6854::RULES.keywords, deck_limit: authored::card_6854::RULES.deck_limit }, effect: authored::card_6854::RULES.checked_effect(), triggers: authored::card_6854::RULES.triggers, activated: authored::card_6854::RULES.activated, enters: authored::card_6854::RULES.enters, entry: authored::card_6854::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6854::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Recruitment Officer", oracle_id: Some("97dfc025-afc2-42d8-a20a-f29d60754a2e"), mana_cost: "{W}", type_line: "Creature — Human Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6855::RULES.keywords, deck_limit: authored::card_6855::RULES.deck_limit }, effect: authored::card_6855::RULES.checked_effect(), triggers: authored::card_6855::RULES.triggers, activated: authored::card_6855::RULES.activated, enters: authored::card_6855::RULES.enters, entry: authored::card_6855::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6855::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Repair and Recharge", oracle_id: Some("4f42517b-e62e-4b8c-8c56-cb32fb62c478"), mana_cost: "{3}{W}{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6856::RULES.keywords, deck_limit: authored::card_6856::RULES.deck_limit }, effect: authored::card_6856::RULES.checked_effect(), triggers: authored::card_6856::RULES.triggers, activated: authored::card_6856::RULES.activated, enters: authored::card_6856::RULES.enters, entry: authored::card_6856::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6856::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rescue Retriever", oracle_id: Some("86f9897f-84aa-4c8d-8335-cfdb2f565311"), mana_cost: "{3}{W}{W}", type_line: "Creature — Dog Soldier", oracle_keywords: &["Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6857::RULES.keywords, deck_limit: authored::card_6857::RULES.deck_limit }, effect: authored::card_6857::RULES.checked_effect(), triggers: authored::card_6857::RULES.triggers, activated: authored::card_6857::RULES.activated, enters: authored::card_6857::RULES.enters, entry: authored::card_6857::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6857::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Retrieval Agent", oracle_id: Some("2a6a1e58-85a9-436e-b1a0-373baa44d6f2"), mana_cost: "{3}{U}", type_line: "Creature — Human Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6858::RULES.keywords, deck_limit: authored::card_6858::RULES.deck_limit }, effect: authored::card_6858::RULES.checked_effect(), triggers: authored::card_6858::RULES.triggers, activated: authored::card_6858::RULES.activated, enters: authored::card_6858::RULES.enters, entry: authored::card_6858::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6858::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Roc Hunter", oracle_id: Some("0ed811b7-6ead-4906-9e40-9096b735e271"), mana_cost: "{1}{R}", type_line: "Creature — Human Soldier", oracle_keywords: &["Reach"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6859::RULES.keywords, deck_limit: authored::card_6859::RULES.deck_limit }, effect: authored::card_6859::RULES.checked_effect(), triggers: authored::card_6859::RULES.triggers, activated: authored::card_6859::RULES.activated, enters: authored::card_6859::RULES.enters, entry: authored::card_6859::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_6859::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rootwire Amalgam", oracle_id: Some("7644148f-3b26-447d-9f52-28c94c111b69"), mana_cost: "{5}", type_line: "Artifact Creature — Golem", oracle_keywords: &["Prototype"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6860::RULES.keywords, deck_limit: authored::card_6860::RULES.deck_limit }, effect: authored::card_6860::RULES.checked_effect(), triggers: authored::card_6860::RULES.triggers, activated: authored::card_6860::RULES.activated, enters: authored::card_6860::RULES.enters, entry: authored::card_6860::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_6860::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rust Goliath", oracle_id: Some("61df991d-32e7-4b6b-b8e6-700ba915c3f2"), mana_cost: "{10}", type_line: "Artifact Creature — Construct", oracle_keywords: &["Reach", "Trample", "Prototype"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6861::RULES.keywords, deck_limit: authored::card_6861::RULES.deck_limit }, effect: authored::card_6861::RULES.checked_effect(), triggers: authored::card_6861::RULES.triggers, activated: authored::card_6861::RULES.activated, enters: authored::card_6861::RULES.enters, entry: authored::card_6861::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 10 }, rules: &authored::card_6861::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Saheeli, Filigree Master", oracle_id: Some("68cf7415-b434-4284-89b4-c7d44a003eb8"), mana_cost: "{2}{U}{R}", type_line: "Legendary Planeswalker — Saheeli", oracle_keywords: &["Scry"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6862::RULES.keywords, deck_limit: authored::card_6862::RULES.deck_limit }, effect: authored::card_6862::RULES.checked_effect(), triggers: authored::card_6862::RULES.triggers, activated: authored::card_6862::RULES.activated, enters: authored::card_6862::RULES.enters, entry: authored::card_6862::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_6862::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sardian Cliffstomper", oracle_id: Some("20f3bc44-c7fa-4d5a-adb9-2dd1d2d66ffe"), mana_cost: "{1}{R}", type_line: "Creature — Minotaur Barbarian", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6863::RULES.keywords, deck_limit: authored::card_6863::RULES.deck_limit }, effect: authored::card_6863::RULES.checked_effect(), triggers: authored::card_6863::RULES.triggers, activated: authored::card_6863::RULES.activated, enters: authored::card_6863::RULES.enters, entry: authored::card_6863::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_6863::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sarinth Greatwurm", oracle_id: Some("5b5b9390-bb3a-4f71-809a-cfe2a6566b59"), mana_cost: "{4}{R}{G}", type_line: "Creature — Wurm", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6864::RULES.keywords, deck_limit: authored::card_6864::RULES.deck_limit }, effect: authored::card_6864::RULES.checked_effect(), triggers: authored::card_6864::RULES.triggers, activated: authored::card_6864::RULES.activated, enters: authored::card_6864::RULES.enters, entry: authored::card_6864::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 4 }, rules: &authored::card_6864::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sarinth Steelseeker", oracle_id: Some("dacf7f0d-9ce2-4e28-98a5-e7ec270a4c83"), mana_cost: "{1}{G}", type_line: "Creature — Human Artificer Scout", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6865::RULES.keywords, deck_limit: authored::card_6865::RULES.deck_limit }, effect: authored::card_6865::RULES.checked_effect(), triggers: authored::card_6865::RULES.triggers, activated: authored::card_6865::RULES.activated, enters: authored::card_6865::RULES.enters, entry: authored::card_6865::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_6865::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Scatter Ray", oracle_id: Some("b515dfc6-1a1e-46d6-a7a3-0e3af8279f49"), mana_cost: "{1}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6866::RULES.keywords, deck_limit: authored::card_6866::RULES.deck_limit }, effect: authored::card_6866::RULES.checked_effect(), triggers: authored::card_6866::RULES.triggers, activated: authored::card_6866::RULES.activated, enters: authored::card_6866::RULES.enters, entry: authored::card_6866::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6866::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Scrapwork Cohort", oracle_id: Some("149694e6-5cf0-4983-9546-a4bd579b2ade"), mana_cost: "{4}", type_line: "Artifact Creature — Soldier", oracle_keywords: &["Unearth"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6867::RULES.keywords, deck_limit: authored::card_6867::RULES.deck_limit }, effect: authored::card_6867::RULES.checked_effect(), triggers: authored::card_6867::RULES.triggers, activated: authored::card_6867::RULES.activated, enters: authored::card_6867::RULES.enters, entry: authored::card_6867::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_6867::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Scrapwork Mutt", oracle_id: Some("5906b378-c7a7-44fd-a63b-55a347d97854"), mana_cost: "{2}", type_line: "Artifact Creature — Dog", oracle_keywords: &["Unearth"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6868::RULES.keywords, deck_limit: authored::card_6868::RULES.deck_limit }, effect: authored::card_6868::RULES.checked_effect(), triggers: authored::card_6868::RULES.triggers, activated: authored::card_6868::RULES.activated, enters: authored::card_6868::RULES.enters, entry: authored::card_6868::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6868::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Scrapwork Rager", oracle_id: Some("552867ec-5741-4e34-813f-4aaf185661f7"), mana_cost: "{4}", type_line: "Artifact Creature — Phyrexian Horror", oracle_keywords: &["Unearth"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6869::RULES.keywords, deck_limit: authored::card_6869::RULES.deck_limit }, effect: authored::card_6869::RULES.checked_effect(), triggers: authored::card_6869::RULES.triggers, activated: authored::card_6869::RULES.activated, enters: authored::card_6869::RULES.enters, entry: authored::card_6869::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_6869::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shoot Down", oracle_id: Some("2a89feeb-9e66-4539-bd75-7d9d53f52d49"), mana_cost: "{3}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6870::RULES.keywords, deck_limit: authored::card_6870::RULES.deck_limit }, effect: authored::card_6870::RULES.checked_effect(), triggers: authored::card_6870::RULES.triggers, activated: authored::card_6870::RULES.activated, enters: authored::card_6870::RULES.enters, entry: authored::card_6870::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_6870::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sibling Rivalry", oracle_id: Some("7fa1430f-cd2e-4071-a161-e32a61e33714"), mana_cost: "{3}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6871::RULES.keywords, deck_limit: authored::card_6871::RULES.deck_limit }, effect: authored::card_6871::RULES.checked_effect(), triggers: authored::card_6871::RULES.triggers, activated: authored::card_6871::RULES.activated, enters: authored::card_6871::RULES.enters, entry: authored::card_6871::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_6871::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Siege Veteran", oracle_id: Some("4d4fc571-a859-4460-a3c7-3f76a671ab1b"), mana_cost: "{2}{W}", type_line: "Creature — Human Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6872::RULES.keywords, deck_limit: authored::card_6872::RULES.deck_limit }, effect: authored::card_6872::RULES.checked_effect(), triggers: authored::card_6872::RULES.triggers, activated: authored::card_6872::RULES.activated, enters: authored::card_6872::RULES.enters, entry: authored::card_6872::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6872::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Simian Simulacrum", oracle_id: Some("77eb44ca-53e9-4924-b19f-31732f14ef14"), mana_cost: "{3}", type_line: "Artifact Creature — Ape", oracle_keywords: &["Unearth"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6873::RULES.keywords, deck_limit: authored::card_6873::RULES.deck_limit }, effect: authored::card_6873::RULES.checked_effect(), triggers: authored::card_6873::RULES.triggers, activated: authored::card_6873::RULES.activated, enters: authored::card_6873::RULES.enters, entry: authored::card_6873::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6873::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Skitterbeam Battalion", oracle_id: Some("ff1dd9c1-d1e5-49dd-b8b2-df3e4a41d3e5"), mana_cost: "{9}", type_line: "Artifact Creature — Construct", oracle_keywords: &["Haste", "Trample", "Prototype"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6874::RULES.keywords, deck_limit: authored::card_6874::RULES.deck_limit }, effect: authored::card_6874::RULES.checked_effect(), triggers: authored::card_6874::RULES.triggers, activated: authored::card_6874::RULES.activated, enters: authored::card_6874::RULES.enters, entry: authored::card_6874::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 9 }, rules: &authored::card_6874::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Skyfisher Spider", oracle_id: Some("67158085-4807-4f0e-8599-c55ec7ec252e"), mana_cost: "{2}{B}{G}", type_line: "Creature — Spider", oracle_keywords: &["Reach"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6875::RULES.keywords, deck_limit: authored::card_6875::RULES.deck_limit }, effect: authored::card_6875::RULES.checked_effect(), triggers: authored::card_6875::RULES.triggers, activated: authored::card_6875::RULES.activated, enters: authored::card_6875::RULES.enters, entry: authored::card_6875::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 2 }, rules: &authored::card_6875::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Skystrike Officer", oracle_id: Some("862798c6-1c38-4bb9-b4a1-3ef1fcf8f7f7"), mana_cost: "{2}{U}", type_line: "Creature — Human Soldier", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6876::RULES.keywords, deck_limit: authored::card_6876::RULES.deck_limit }, effect: authored::card_6876::RULES.checked_effect(), triggers: authored::card_6876::RULES.triggers, activated: authored::card_6876::RULES.activated, enters: authored::card_6876::RULES.enters, entry: authored::card_6876::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6876::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Slagstone Refinery", oracle_id: Some("a23c4378-9242-46a0-9f62-ca91f0baa428"), mana_cost: "{4}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6877::RULES.keywords, deck_limit: authored::card_6877::RULES.deck_limit }, effect: authored::card_6877::RULES.checked_effect(), triggers: authored::card_6877::RULES.triggers, activated: authored::card_6877::RULES.activated, enters: authored::card_6877::RULES.enters, entry: authored::card_6877::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_6877::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Soul Partition", oracle_id: Some("2cfd5c18-47d0-4549-aacc-2428db21df2f"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6878::RULES.keywords, deck_limit: authored::card_6878::RULES.deck_limit }, effect: authored::card_6878::RULES.checked_effect(), triggers: authored::card_6878::RULES.triggers, activated: authored::card_6878::RULES.activated, enters: authored::card_6878::RULES.enters, entry: authored::card_6878::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6878::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spectrum Sentinel", oracle_id: Some("7c13d0ad-1235-41f7-8f9a-f39d7c544b74"), mana_cost: "{1}", type_line: "Artifact Creature — Soldier", oracle_keywords: &["Protection"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6879::RULES.keywords, deck_limit: authored::card_6879::RULES.deck_limit }, effect: authored::card_6879::RULES.checked_effect(), triggers: authored::card_6879::RULES.triggers, activated: authored::card_6879::RULES.activated, enters: authored::card_6879::RULES.enters, entry: authored::card_6879::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6879::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Splitting the Powerstone", oracle_id: Some("178828a5-c202-4503-9755-fc6bb2390209"), mana_cost: "{2}{U}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6880::RULES.keywords, deck_limit: authored::card_6880::RULES.deck_limit }, effect: authored::card_6880::RULES.checked_effect(), triggers: authored::card_6880::RULES.triggers, activated: authored::card_6880::RULES.activated, enters: authored::card_6880::RULES.enters, entry: authored::card_6880::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6880::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spotter Thopter", oracle_id: Some("ccf13531-60bd-4ebd-9a5b-68e2d05ce620"), mana_cost: "{8}", type_line: "Artifact Creature — Thopter", oracle_keywords: &["Prototype", "Scry", "Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6881::RULES.keywords, deck_limit: authored::card_6881::RULES.deck_limit }, effect: authored::card_6881::RULES.checked_effect(), triggers: authored::card_6881::RULES.triggers, activated: authored::card_6881::RULES.activated, enters: authored::card_6881::RULES.enters, entry: authored::card_6881::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 8 }, rules: &authored::card_6881::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Static Net", oracle_id: Some("3f285781-ee03-4a58-a85e-a33f5efffc9d"), mana_cost: "{3}{W}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6882::RULES.keywords, deck_limit: authored::card_6882::RULES.deck_limit }, effect: authored::card_6882::RULES.checked_effect(), triggers: authored::card_6882::RULES.triggers, activated: authored::card_6882::RULES.activated, enters: authored::card_6882::RULES.enters, entry: authored::card_6882::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6882::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Steel Exemplar", oracle_id: Some("ab3b72e3-9a49-4c95-8016-22fa02ad7663"), mana_cost: "{5}", type_line: "Artifact Creature — Wizard", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6883::RULES.keywords, deck_limit: authored::card_6883::RULES.deck_limit }, effect: authored::card_6883::RULES.checked_effect(), triggers: authored::card_6883::RULES.triggers, activated: authored::card_6883::RULES.activated, enters: authored::card_6883::RULES.enters, entry: authored::card_6883::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_6883::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Steel Seraph", oracle_id: Some("7ff8940f-d798-41eb-b82e-a1eba2163fe7"), mana_cost: "{6}", type_line: "Artifact Creature — Angel", oracle_keywords: &["Prototype", "Flying", "Vigilance"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6884::RULES.keywords, deck_limit: authored::card_6884::RULES.deck_limit }, effect: authored::card_6884::RULES.checked_effect(), triggers: authored::card_6884::RULES.triggers, activated: authored::card_6884::RULES.activated, enters: authored::card_6884::RULES.enters, entry: authored::card_6884::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 6 }, rules: &authored::card_6884::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stern Lesson", oracle_id: Some("8315aa34-08b8-403e-a2e6-796a2d6978ad"), mana_cost: "{2}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6885::RULES.keywords, deck_limit: authored::card_6885::RULES.deck_limit }, effect: authored::card_6885::RULES.checked_effect(), triggers: authored::card_6885::RULES.triggers, activated: authored::card_6885::RULES.activated, enters: authored::card_6885::RULES.enters, entry: authored::card_6885::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6885::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stone Retrieval Unit", oracle_id: Some("31d9a771-09ae-4cd4-bd19-6012f839a9e8"), mana_cost: "{4}", type_line: "Artifact Creature — Construct", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6886::RULES.keywords, deck_limit: authored::card_6886::RULES.deck_limit }, effect: authored::card_6886::RULES.checked_effect(), triggers: authored::card_6886::RULES.triggers, activated: authored::card_6886::RULES.activated, enters: authored::card_6886::RULES.enters, entry: authored::card_6886::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_6886::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Su-Chi Cave Guard", oracle_id: Some("28264920-9d14-4661-83b8-56f950fbff39"), mana_cost: "{8}", type_line: "Artifact Creature — Construct", oracle_keywords: &["Vigilance", "Ward"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6887::RULES.keywords, deck_limit: authored::card_6887::RULES.deck_limit }, effect: authored::card_6887::RULES.checked_effect(), triggers: authored::card_6887::RULES.triggers, activated: authored::card_6887::RULES.activated, enters: authored::card_6887::RULES.enters, entry: authored::card_6887::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 8 }, rules: &authored::card_6887::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Supply Drop", oracle_id: Some("9594b8e0-a176-447a-a52e-e1a77175b748"), mana_cost: "{3}", type_line: "Artifact", oracle_keywords: &["Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6888::RULES.keywords, deck_limit: authored::card_6888::RULES.deck_limit }, effect: authored::card_6888::RULES.checked_effect(), triggers: authored::card_6888::RULES.triggers, activated: authored::card_6888::RULES.activated, enters: authored::card_6888::RULES.enters, entry: authored::card_6888::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6888::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Surge Engine", oracle_id: Some("864d9db7-34ca-4440-8d6d-096f9eddedd4"), mana_cost: "{2}", type_line: "Artifact Creature — Construct", oracle_keywords: &["Defender"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6889::RULES.keywords, deck_limit: authored::card_6889::RULES.deck_limit }, effect: authored::card_6889::RULES.checked_effect(), triggers: authored::card_6889::RULES.triggers, activated: authored::card_6889::RULES.activated, enters: authored::card_6889::RULES.enters, entry: authored::card_6889::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6889::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Survivor of Korlis", oracle_id: Some("ca7a25f4-c280-48b8-9e04-b15f4c13e569"), mana_cost: "{W}", type_line: "Creature — Human Soldier", oracle_keywords: &["First strike", "Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6890::RULES.keywords, deck_limit: authored::card_6890::RULES.deck_limit }, effect: authored::card_6890::RULES.checked_effect(), triggers: authored::card_6890::RULES.triggers, activated: authored::card_6890::RULES.activated, enters: authored::card_6890::RULES.enters, entry: authored::card_6890::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6890::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Swiftgear Drake", oracle_id: Some("b7618312-6835-4851-9651-b5402001b3b0"), mana_cost: "{5}", type_line: "Artifact Creature — Drake", oracle_keywords: &["Flying", "Haste"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6891::RULES.keywords, deck_limit: authored::card_6891::RULES.deck_limit }, effect: authored::card_6891::RULES.checked_effect(), triggers: authored::card_6891::RULES.triggers, activated: authored::card_6891::RULES.activated, enters: authored::card_6891::RULES.enters, entry: authored::card_6891::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_6891::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Symmetry Matrix", oracle_id: Some("2f6d129c-e6ad-4f35-b8b1-56a101fdd5db"), mana_cost: "{4}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6892::RULES.keywords, deck_limit: authored::card_6892::RULES.deck_limit }, effect: authored::card_6892::RULES.checked_effect(), triggers: authored::card_6892::RULES.triggers, activated: authored::card_6892::RULES.activated, enters: authored::card_6892::RULES.enters, entry: authored::card_6892::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_6892::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Take Flight", oracle_id: Some("b4cf61e5-b2b7-4fb9-addf-db84dec49681"), mana_cost: "{3}{U}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6893::RULES.keywords, deck_limit: authored::card_6893::RULES.deck_limit }, effect: authored::card_6893::RULES.checked_effect(), triggers: authored::card_6893::RULES.triggers, activated: authored::card_6893::RULES.activated, enters: authored::card_6893::RULES.enters, entry: authored::card_6893::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6893::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tawnos's Tinkering", oracle_id: Some("bd101a9b-4c1e-44c8-b9ef-cd79c4d28f36"), mana_cost: "{3}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6894::RULES.keywords, deck_limit: authored::card_6894::RULES.deck_limit }, effect: authored::card_6894::RULES.checked_effect(), triggers: authored::card_6894::RULES.triggers, activated: authored::card_6894::RULES.activated, enters: authored::card_6894::RULES.enters, entry: authored::card_6894::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_6894::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tawnos, the Toymaker", oracle_id: Some("48cce741-cfbd-4ed9-a7ac-38880867a286"), mana_cost: "{3}{G}{U}", type_line: "Legendary Creature — Human Artificer", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6895::RULES.keywords, deck_limit: authored::card_6895::RULES.deck_limit }, effect: authored::card_6895::RULES.checked_effect(), triggers: authored::card_6895::RULES.triggers, activated: authored::card_6895::RULES.activated, enters: authored::card_6895::RULES.enters, entry: authored::card_6895::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_6895::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Teething Wurmlet", oracle_id: Some("a44ceede-9934-4d4e-8b8c-e087b3ef74d4"), mana_cost: "{G}", type_line: "Creature — Wurm", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6896::RULES.keywords, deck_limit: authored::card_6896::RULES.deck_limit }, effect: authored::card_6896::RULES.checked_effect(), triggers: authored::card_6896::RULES.triggers, activated: authored::card_6896::RULES.activated, enters: authored::card_6896::RULES.enters, entry: authored::card_6896::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_6896::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Teferi, Temporal Pilgrim", oracle_id: Some("5f0fa785-37ab-46a8-9ec0-6f8b29576d93"), mana_cost: "{3}{U}{U}", type_line: "Legendary Planeswalker — Teferi", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6897::RULES.keywords, deck_limit: authored::card_6897::RULES.deck_limit }, effect: authored::card_6897::RULES.checked_effect(), triggers: authored::card_6897::RULES.triggers, activated: authored::card_6897::RULES.activated, enters: authored::card_6897::RULES.enters, entry: authored::card_6897::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6897::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Terisian Mindbreaker", oracle_id: Some("d16fcb45-7fe7-4640-a325-badb64cadd62"), mana_cost: "{7}", type_line: "Artifact Creature — Juggernaut", oracle_keywords: &["Unearth", "Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6898::RULES.keywords, deck_limit: authored::card_6898::RULES.deck_limit }, effect: authored::card_6898::RULES.checked_effect(), triggers: authored::card_6898::RULES.triggers, activated: authored::card_6898::RULES.activated, enters: authored::card_6898::RULES.enters, entry: authored::card_6898::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 7 }, rules: &authored::card_6898::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Terror Ballista", oracle_id: Some("3044a00d-7f88-47e8-9110-2e898b20416c"), mana_cost: "{7}", type_line: "Artifact Creature — Construct", oracle_keywords: &["Unearth", "Menace"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6899::RULES.keywords, deck_limit: authored::card_6899::RULES.deck_limit }, effect: authored::card_6899::RULES.checked_effect(), triggers: authored::card_6899::RULES.triggers, activated: authored::card_6899::RULES.activated, enters: authored::card_6899::RULES.enters, entry: authored::card_6899::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 7 }, rules: &authored::card_6899::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Fall of Kroog", oracle_id: Some("bfd8d447-7253-40d0-a153-78e9700045d7"), mana_cost: "{4}{R}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6900::RULES.keywords, deck_limit: authored::card_6900::RULES.deck_limit }, effect: authored::card_6900::RULES.checked_effect(), triggers: authored::card_6900::RULES.triggers, activated: authored::card_6900::RULES.activated, enters: authored::card_6900::RULES.enters, entry: authored::card_6900::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 4 }, rules: &authored::card_6900::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Mightstone and Weakstone", oracle_id: Some("c396db03-bf11-4e20-b630-4f9aa8fd78da"), mana_cost: "{5}", type_line: "Legendary Artifact — Powerstone", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6901::RULES.keywords, deck_limit: authored::card_6901::RULES.deck_limit }, effect: authored::card_6901::RULES.checked_effect(), triggers: authored::card_6901::RULES.triggers, activated: authored::card_6901::RULES.activated, enters: authored::card_6901::RULES.enters, entry: authored::card_6901::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_6901::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Stasis Coffin", oracle_id: Some("a46bfaf5-e631-4603-850a-f0074395b2f5"), mana_cost: "{3}", type_line: "Legendary Artifact", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6902::RULES.keywords, deck_limit: authored::card_6902::RULES.deck_limit }, effect: authored::card_6902::RULES.checked_effect(), triggers: authored::card_6902::RULES.triggers, activated: authored::card_6902::RULES.activated, enters: authored::card_6902::RULES.enters, entry: authored::card_6902::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6902::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Stone Brain", oracle_id: Some("b28dcb41-5e47-4719-892f-da009a5d50b4"), mana_cost: "{2}", type_line: "Legendary Artifact", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6903::RULES.keywords, deck_limit: authored::card_6903::RULES.deck_limit }, effect: authored::card_6903::RULES.checked_effect(), triggers: authored::card_6903::RULES.triggers, activated: authored::card_6903::RULES.activated, enters: authored::card_6903::RULES.enters, entry: authored::card_6903::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6903::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Temporal Anchor", oracle_id: Some("168f2fbb-8cf7-43e0-8bb6-5e4cc3c1e363"), mana_cost: "{3}{U}{U}{U}", type_line: "Legendary Artifact", oracle_keywords: &["Scry"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6904::RULES.keywords, deck_limit: authored::card_6904::RULES.deck_limit }, effect: authored::card_6904::RULES.checked_effect(), triggers: authored::card_6904::RULES.triggers, activated: authored::card_6904::RULES.activated, enters: authored::card_6904::RULES.enters, entry: authored::card_6904::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 3, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6904::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Third Path Iconoclast", oracle_id: Some("f7156897-2b02-4ecd-868d-d4d59244e9ed"), mana_cost: "{U}{R}", type_line: "Creature — Human Monk", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6905::RULES.keywords, deck_limit: authored::card_6905::RULES.deck_limit }, effect: authored::card_6905::RULES.checked_effect(), triggers: authored::card_6905::RULES.triggers, activated: authored::card_6905::RULES.activated, enters: authored::card_6905::RULES.enters, entry: authored::card_6905::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_6905::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Third Path Savant", oracle_id: Some("6024cb2d-a6e7-4adc-8b34-7f4e0cac16ce"), mana_cost: "{2}{U}", type_line: "Creature — Human Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6906::RULES.keywords, deck_limit: authored::card_6906::RULES.deck_limit }, effect: authored::card_6906::RULES.checked_effect(), triggers: authored::card_6906::RULES.triggers, activated: authored::card_6906::RULES.activated, enters: authored::card_6906::RULES.enters, entry: authored::card_6906::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6906::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thopter Architect", oracle_id: Some("3194fe3d-57d3-4dab-ab39-3778b75150fa"), mana_cost: "{3}{W}", type_line: "Creature — Human Artificer", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6907::RULES.keywords, deck_limit: authored::card_6907::RULES.deck_limit }, effect: authored::card_6907::RULES.checked_effect(), triggers: authored::card_6907::RULES.triggers, activated: authored::card_6907::RULES.activated, enters: authored::card_6907::RULES.enters, entry: authored::card_6907::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6907::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thopter Mechanic", oracle_id: Some("a7e7be75-646d-4c99-8388-15bb422c8e25"), mana_cost: "{1}{U}", type_line: "Creature — Human Artificer", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6908::RULES.keywords, deck_limit: authored::card_6908::RULES.deck_limit }, effect: authored::card_6908::RULES.checked_effect(), triggers: authored::card_6908::RULES.triggers, activated: authored::card_6908::RULES.activated, enters: authored::card_6908::RULES.enters, entry: authored::card_6908::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6908::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thran Power Suit", oracle_id: Some("3952c288-5633-4e40-abe6-18940d079644"), mana_cost: "{2}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6909::RULES.keywords, deck_limit: authored::card_6909::RULES.deck_limit }, effect: authored::card_6909::RULES.checked_effect(), triggers: authored::card_6909::RULES.triggers, activated: authored::card_6909::RULES.activated, enters: authored::card_6909::RULES.enters, entry: authored::card_6909::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6909::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thran Spider", oracle_id: Some("78d710ea-fbf5-4855-b874-b53478bf4a87"), mana_cost: "{3}", type_line: "Artifact Creature — Spider", oracle_keywords: &["Reach"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6910::RULES.keywords, deck_limit: authored::card_6910::RULES.deck_limit }, effect: authored::card_6910::RULES.checked_effect(), triggers: authored::card_6910::RULES.triggers, activated: authored::card_6910::RULES.activated, enters: authored::card_6910::RULES.enters, entry: authored::card_6910::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6910::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thran Vigil", oracle_id: Some("01c179aa-533e-47e1-b6e5-c35587a39680"), mana_cost: "{1}{B}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6911::RULES.keywords, deck_limit: authored::card_6911::RULES.deck_limit }, effect: authored::card_6911::RULES.checked_effect(), triggers: authored::card_6911::RULES.triggers, activated: authored::card_6911::RULES.activated, enters: authored::card_6911::RULES.enters, entry: authored::card_6911::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_6911::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thraxodemon", oracle_id: Some("01cf689c-5a64-4ecf-b45d-3f385c9b212b"), mana_cost: "{1}{B}", type_line: "Creature — Demon", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6912::RULES.keywords, deck_limit: authored::card_6912::RULES.deck_limit }, effect: authored::card_6912::RULES.checked_effect(), triggers: authored::card_6912::RULES.triggers, activated: authored::card_6912::RULES.activated, enters: authored::card_6912::RULES.enters, entry: authored::card_6912::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_6912::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Titania's Command", oracle_id: Some("7aae0a3d-8882-4485-a126-f06ea6593dcb"), mana_cost: "{4}{G}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6913::RULES.keywords, deck_limit: authored::card_6913::RULES.deck_limit }, effect: authored::card_6913::RULES.checked_effect(), triggers: authored::card_6913::RULES.triggers, activated: authored::card_6913::RULES.activated, enters: authored::card_6913::RULES.enters, entry: authored::card_6913::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 4 }, rules: &authored::card_6913::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Titania, Gaea Incarnate", oracle_id: Some("43230d70-4d60-4ceb-bb45-fbc043280652"), mana_cost: "", type_line: "Legendary Creature — Elemental Avatar", oracle_keywords: &["Reach", "Vigilance", "Haste", "Trample"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6914::RULES.keywords, deck_limit: authored::card_6914::RULES.deck_limit }, effect: authored::card_6914::RULES.checked_effect(), triggers: authored::card_6914::RULES.triggers, activated: authored::card_6914::RULES.activated, enters: authored::card_6914::RULES.enters, entry: authored::card_6914::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6914::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Titania, Voice of Gaea", oracle_id: Some("42bccda5-1754-4619-b94f-7a72f934a718"), mana_cost: "{1}{G}{G}", type_line: "Legendary Creature — Elemental", oracle_keywords: &["Reach", "Meld"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6915::RULES.keywords, deck_limit: authored::card_6915::RULES.deck_limit }, effect: authored::card_6915::RULES.checked_effect(), triggers: authored::card_6915::RULES.triggers, activated: authored::card_6915::RULES.activated, enters: authored::card_6915::RULES.enters, entry: authored::card_6915::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 1 }, rules: &authored::card_6915::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tocasia's Dig Site", oracle_id: Some("a91f93fd-e428-4a36-b1b3-604b47a34287"), mana_cost: "", type_line: "Land", oracle_keywords: &["Surveil"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6916::RULES.keywords, deck_limit: authored::card_6916::RULES.deck_limit }, effect: authored::card_6916::RULES.checked_effect(), triggers: authored::card_6916::RULES.triggers, activated: authored::card_6916::RULES.activated, enters: authored::card_6916::RULES.enters, entry: authored::card_6916::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6916::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tocasia's Onulet", oracle_id: Some("150dd67b-4de2-4fcd-b753-e4096de911a2"), mana_cost: "{5}", type_line: "Artifact Creature — Construct", oracle_keywords: &["Unearth"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6917::RULES.keywords, deck_limit: authored::card_6917::RULES.deck_limit }, effect: authored::card_6917::RULES.checked_effect(), triggers: authored::card_6917::RULES.triggers, activated: authored::card_6917::RULES.activated, enters: authored::card_6917::RULES.enters, entry: authored::card_6917::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_6917::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tocasia's Welcome", oracle_id: Some("25c983e0-a8c9-4784-91a4-8fe04c6df882"), mana_cost: "{2}{W}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6918::RULES.keywords, deck_limit: authored::card_6918::RULES.deck_limit }, effect: authored::card_6918::RULES.checked_effect(), triggers: authored::card_6918::RULES.triggers, activated: authored::card_6918::RULES.activated, enters: authored::card_6918::RULES.enters, entry: authored::card_6918::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6918::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tocasia, Dig Site Mentor", oracle_id: Some("e790f7e6-45f5-45df-b8e5-bcbda4f69f8a"), mana_cost: "{1}{G}{W}{U}", type_line: "Legendary Creature — Human Artificer", oracle_keywords: &["Surveil"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6919::RULES.keywords, deck_limit: authored::card_6919::RULES.deck_limit }, effect: authored::card_6919::RULES.checked_effect(), triggers: authored::card_6919::RULES.triggers, activated: authored::card_6919::RULES.activated, enters: authored::card_6919::RULES.enters, entry: authored::card_6919::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_6919::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tomakul Honor Guard", oracle_id: Some("b68cf4e6-205e-40b6-b28b-f4b7d8af7017"), mana_cost: "{1}{G}", type_line: "Creature — Human Soldier", oracle_keywords: &["Ward"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6920::RULES.keywords, deck_limit: authored::card_6920::RULES.deck_limit }, effect: authored::card_6920::RULES.checked_effect(), triggers: authored::card_6920::RULES.triggers, activated: authored::card_6920::RULES.activated, enters: authored::card_6920::RULES.enters, entry: authored::card_6920::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_6920::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tomakul Scrapsmith", oracle_id: Some("d1559911-6621-4fd6-8b3e-16e82baf849e"), mana_cost: "{2}{R}", type_line: "Creature — Human Artificer", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6921::RULES.keywords, deck_limit: authored::card_6921::RULES.deck_limit }, effect: authored::card_6921::RULES.checked_effect(), triggers: authored::card_6921::RULES.triggers, activated: authored::card_6921::RULES.activated, enters: authored::card_6921::RULES.enters, entry: authored::card_6921::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_6921::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tower Worker", oracle_id: Some("2f995678-c315-4afe-845b-8c8ae863de6e"), mana_cost: "{3}", type_line: "Artifact Creature — Assembly-Worker", oracle_keywords: &["Reach"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6922::RULES.keywords, deck_limit: authored::card_6922::RULES.deck_limit }, effect: authored::card_6922::RULES.checked_effect(), triggers: authored::card_6922::RULES.triggers, activated: authored::card_6922::RULES.activated, enters: authored::card_6922::RULES.enters, entry: authored::card_6922::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6922::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Transmogrant Altar", oracle_id: Some("239fea8d-c49d-40bc-96e1-b84d328a0e1e"), mana_cost: "{3}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6923::RULES.keywords, deck_limit: authored::card_6923::RULES.deck_limit }, effect: authored::card_6923::RULES.checked_effect(), triggers: authored::card_6923::RULES.triggers, activated: authored::card_6923::RULES.activated, enters: authored::card_6923::RULES.enters, entry: authored::card_6923::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6923::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Transmogrant's Crown", oracle_id: Some("767c82a7-ed42-4ef3-9d79-dd95e48f4326"), mana_cost: "{2}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6924::RULES.keywords, deck_limit: authored::card_6924::RULES.deck_limit }, effect: authored::card_6924::RULES.checked_effect(), triggers: authored::card_6924::RULES.triggers, activated: authored::card_6924::RULES.activated, enters: authored::card_6924::RULES.enters, entry: authored::card_6924::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6924::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Trench Stalker", oracle_id: Some("5a0c215a-2164-4cb8-89ff-2558b6b42dca"), mana_cost: "{4}{B}", type_line: "Creature — Beast Horror", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6925::RULES.keywords, deck_limit: authored::card_6925::RULES.deck_limit }, effect: authored::card_6925::RULES.checked_effect(), triggers: authored::card_6925::RULES.triggers, activated: authored::card_6925::RULES.activated, enters: authored::card_6925::RULES.enters, entry: authored::card_6925::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_6925::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tyrant of Kher Ridges", oracle_id: Some("e7c06af6-8d96-4bfa-8baf-9e80f741e8cb"), mana_cost: "{4}{R}{R}", type_line: "Creature — Dragon", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6926::RULES.keywords, deck_limit: authored::card_6926::RULES.deck_limit }, effect: authored::card_6926::RULES.checked_effect(), triggers: authored::card_6926::RULES.triggers, activated: authored::card_6926::RULES.activated, enters: authored::card_6926::RULES.enters, entry: authored::card_6926::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 4 }, rules: &authored::card_6926::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Underground River", oracle_id: Some("857febd9-cdd7-4f8e-a852-d88084b0cfbc"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6927::RULES.keywords, deck_limit: authored::card_6927::RULES.deck_limit }, effect: authored::card_6927::RULES.checked_effect(), triggers: authored::card_6927::RULES.triggers, activated: authored::card_6927::RULES.activated, enters: authored::card_6927::RULES.enters, entry: authored::card_6927::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6927::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Union of the Third Path", oracle_id: Some("4492c329-174a-44aa-be4d-9f018173b9a7"), mana_cost: "{2}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6928::RULES.keywords, deck_limit: authored::card_6928::RULES.deck_limit }, effect: authored::card_6928::RULES.checked_effect(), triggers: authored::card_6928::RULES.triggers, activated: authored::card_6928::RULES.activated, enters: authored::card_6928::RULES.enters, entry: authored::card_6928::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6928::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Unleash Shell", oracle_id: Some("9eaca93d-6c3d-4489-8652-b575a4cd931f"), mana_cost: "{3}{R}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6929::RULES.keywords, deck_limit: authored::card_6929::RULES.deck_limit }, effect: authored::card_6929::RULES.checked_effect(), triggers: authored::card_6929::RULES.triggers, activated: authored::card_6929::RULES.activated, enters: authored::card_6929::RULES.enters, entry: authored::card_6929::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_6929::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Urza's Command", oracle_id: Some("f5c30dec-072c-4f02-b5d8-5eccfd1cffcf"), mana_cost: "{2}{U}{U}", type_line: "Instant", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6930::RULES.keywords, deck_limit: authored::card_6930::RULES.deck_limit }, effect: authored::card_6930::RULES.checked_effect(), triggers: authored::card_6930::RULES.triggers, activated: authored::card_6930::RULES.activated, enters: authored::card_6930::RULES.enters, entry: authored::card_6930::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6930::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Urza's Rebuff", oracle_id: Some("db3b294a-87b1-4dda-b1f6-ea63a9722faf"), mana_cost: "{1}{U}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6931::RULES.keywords, deck_limit: authored::card_6931::RULES.deck_limit }, effect: authored::card_6931::RULES.checked_effect(), triggers: authored::card_6931::RULES.triggers, activated: authored::card_6931::RULES.activated, enters: authored::card_6931::RULES.enters, entry: authored::card_6931::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6931::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Urza's Sylex", oracle_id: Some("fb4d99c2-daec-430a-9ca2-5a178a96618b"), mana_cost: "{3}", type_line: "Legendary Artifact", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6932::RULES.keywords, deck_limit: authored::card_6932::RULES.deck_limit }, effect: authored::card_6932::RULES.checked_effect(), triggers: authored::card_6932::RULES.triggers, activated: authored::card_6932::RULES.activated, enters: authored::card_6932::RULES.enters, entry: authored::card_6932::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6932::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Urza, Lord Protector", oracle_id: Some("df2af646-3e5b-43a3-8f3e-50565889f456"), mana_cost: "{1}{W}{U}", type_line: "Legendary Creature — Human Artificer", oracle_keywords: &["Meld"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6933::RULES.keywords, deck_limit: authored::card_6933::RULES.deck_limit }, effect: authored::card_6933::RULES.checked_effect(), triggers: authored::card_6933::RULES.triggers, activated: authored::card_6933::RULES.activated, enters: authored::card_6933::RULES.enters, entry: authored::card_6933::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6933::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Urza, Planeswalker", oracle_id: Some("759406d7-44ae-4260-9ef5-3bb2c92f751a"), mana_cost: "", type_line: "Legendary Planeswalker — Urza", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6934::RULES.keywords, deck_limit: authored::card_6934::RULES.deck_limit }, effect: authored::card_6934::RULES.checked_effect(), triggers: authored::card_6934::RULES.triggers, activated: authored::card_6934::RULES.activated, enters: authored::card_6934::RULES.enters, entry: authored::card_6934::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6934::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Urza, Powerstone Prodigy", oracle_id: Some("8ad7fdd2-bff5-4434-a3f9-1f5ce0ed573b"), mana_cost: "{2}{U}", type_line: "Legendary Creature — Human Artificer", oracle_keywords: &["Vigilance"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6935::RULES.keywords, deck_limit: authored::card_6935::RULES.deck_limit }, effect: authored::card_6935::RULES.checked_effect(), triggers: authored::card_6935::RULES.triggers, activated: authored::card_6935::RULES.activated, enters: authored::card_6935::RULES.enters, entry: authored::card_6935::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6935::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Urza, Prince of Kroog", oracle_id: Some("6a448862-e8d8-4a08-8e3d-5460afa29b4d"), mana_cost: "{2}{W}{U}", type_line: "Legendary Creature — Human Artificer", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_6936::RULES.keywords, deck_limit: authored::card_6936::RULES.deck_limit }, effect: authored::card_6936::RULES.checked_effect(), triggers: authored::card_6936::RULES.triggers, activated: authored::card_6936::RULES.activated, enters: authored::card_6936::RULES.enters, entry: authored::card_6936::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6936::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Veteran's Powerblade", oracle_id: Some("da0b4e01-b312-4f37-a034-824ce58db02e"), mana_cost: "{3}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6937::RULES.keywords, deck_limit: authored::card_6937::RULES.deck_limit }, effect: authored::card_6937::RULES.checked_effect(), triggers: authored::card_6937::RULES.triggers, activated: authored::card_6937::RULES.activated, enters: authored::card_6937::RULES.enters, entry: authored::card_6937::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6937::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Visions of Phyrexia", oracle_id: Some("634b46a6-ec8b-41f0-8eb6-1e9144035847"), mana_cost: "{2}{R}{R}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6938::RULES.keywords, deck_limit: authored::card_6938::RULES.deck_limit }, effect: authored::card_6938::RULES.checked_effect(), triggers: authored::card_6938::RULES.triggers, activated: authored::card_6938::RULES.activated, enters: authored::card_6938::RULES.enters, entry: authored::card_6938::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 2 }, rules: &authored::card_6938::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Warlord's Elite", oracle_id: Some("ee2c8714-6e85-4eb5-9bd6-057b6abfb136"), mana_cost: "{2}{W}", type_line: "Creature — Human Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6939::RULES.keywords, deck_limit: authored::card_6939::RULES.deck_limit }, effect: authored::card_6939::RULES.checked_effect(), triggers: authored::card_6939::RULES.triggers, activated: authored::card_6939::RULES.activated, enters: authored::card_6939::RULES.enters, entry: authored::card_6939::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6939::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wasteful Harvest", oracle_id: Some("d44627c0-1617-4706-bbeb-0169745364c7"), mana_cost: "{2}{G}", type_line: "Instant", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6940::RULES.keywords, deck_limit: authored::card_6940::RULES.deck_limit }, effect: authored::card_6940::RULES.checked_effect(), triggers: authored::card_6940::RULES.triggers, activated: authored::card_6940::RULES.activated, enters: authored::card_6940::RULES.enters, entry: authored::card_6940::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_6940::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Weakstone's Subjugation", oracle_id: Some("4c3745ff-6e1e-4660-abe6-1a30611ec00c"), mana_cost: "{U}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6941::RULES.keywords, deck_limit: authored::card_6941::RULES.deck_limit }, effect: authored::card_6941::RULES.checked_effect(), triggers: authored::card_6941::RULES.triggers, activated: authored::card_6941::RULES.activated, enters: authored::card_6941::RULES.enters, entry: authored::card_6941::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_6941::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Whirling Strike", oracle_id: Some("6b37b0ef-7e89-447f-a189-b3ea7b42143f"), mana_cost: "{1}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6942::RULES.keywords, deck_limit: authored::card_6942::RULES.deck_limit }, effect: authored::card_6942::RULES.checked_effect(), triggers: authored::card_6942::RULES.triggers, activated: authored::card_6942::RULES.activated, enters: authored::card_6942::RULES.enters, entry: authored::card_6942::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_6942::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wing Commando", oracle_id: Some("423c8465-82cd-4f54-b5ac-022b7ebcf3e4"), mana_cost: "{2}{U}", type_line: "Creature — Human Soldier", oracle_keywords: &["Flying", "Prowess"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6943::RULES.keywords, deck_limit: authored::card_6943::RULES.deck_limit }, effect: authored::card_6943::RULES.checked_effect(), triggers: authored::card_6943::RULES.triggers, activated: authored::card_6943::RULES.activated, enters: authored::card_6943::RULES.enters, entry: authored::card_6943::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6943::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Woodcaller Automaton", oracle_id: Some("124c3af4-8545-479a-b44c-446da1c8b535"), mana_cost: "{10}", type_line: "Artifact Creature — Construct", oracle_keywords: &["Prototype"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6944::RULES.keywords, deck_limit: authored::card_6944::RULES.deck_limit }, effect: authored::card_6944::RULES.checked_effect(), triggers: authored::card_6944::RULES.triggers, activated: authored::card_6944::RULES.activated, enters: authored::card_6944::RULES.enters, entry: authored::card_6944::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 10 }, rules: &authored::card_6944::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Yotian Dissident", oracle_id: Some("6ad61622-a70f-423c-99e3-b1ef6ead0b31"), mana_cost: "{G}{W}", type_line: "Creature — Human Artificer", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6945::RULES.keywords, deck_limit: authored::card_6945::RULES.deck_limit }, effect: authored::card_6945::RULES.checked_effect(), triggers: authored::card_6945::RULES.triggers, activated: authored::card_6945::RULES.activated, enters: authored::card_6945::RULES.enters, entry: authored::card_6945::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_6945::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Yotian Frontliner", oracle_id: Some("cd39e485-71ba-40cb-8608-f5a0dfb7ef5f"), mana_cost: "{1}", type_line: "Artifact Creature — Soldier", oracle_keywords: &["Unearth"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6946::RULES.keywords, deck_limit: authored::card_6946::RULES.deck_limit }, effect: authored::card_6946::RULES.checked_effect(), triggers: authored::card_6946::RULES.triggers, activated: authored::card_6946::RULES.activated, enters: authored::card_6946::RULES.enters, entry: authored::card_6946::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6946::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Yotian Medic", oracle_id: Some("d218b9ad-3a6f-4bda-90c6-3f869c6c4e6d"), mana_cost: "{2}{W}", type_line: "Creature — Human Cleric Soldier", oracle_keywords: &["Lifelink"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6947::RULES.keywords, deck_limit: authored::card_6947::RULES.deck_limit }, effect: authored::card_6947::RULES.checked_effect(), triggers: authored::card_6947::RULES.triggers, activated: authored::card_6947::RULES.activated, enters: authored::card_6947::RULES.enters, entry: authored::card_6947::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6947::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Yotian Tactician", oracle_id: Some("0d9d7f04-6319-4596-8b74-de5a794936e5"), mana_cost: "{2}{W}{U}", type_line: "Creature — Human Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6948::RULES.keywords, deck_limit: authored::card_6948::RULES.deck_limit }, effect: authored::card_6948::RULES.checked_effect(), triggers: authored::card_6948::RULES.triggers, activated: authored::card_6948::RULES.activated, enters: authored::card_6948::RULES.enters, entry: authored::card_6948::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6948::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Zephyr Sentinel", oracle_id: Some("dcddd143-a7d9-4a38-a2da-dd6bd2e48205"), mana_cost: "{1}{U}", type_line: "Creature — Human Soldier", oracle_keywords: &["Flying", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6949::RULES.keywords, deck_limit: authored::card_6949::RULES.deck_limit }, effect: authored::card_6949::RULES.checked_effect(), triggers: authored::card_6949::RULES.triggers, activated: authored::card_6949::RULES.activated, enters: authored::card_6949::RULES.enters, entry: authored::card_6949::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6949::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Autonomous Assembler", oracle_id: Some("3afdc98e-aeeb-43e9-bdcd-0c51da44d2f8"), mana_cost: "{1}{W}", type_line: "Artifact Creature — Assembly-Worker", oracle_keywords: &["Vigilance", "Prototype"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6950::RULES.keywords, deck_limit: authored::card_6950::RULES.deck_limit }, effect: authored::card_6950::RULES.checked_effect(), triggers: authored::card_6950::RULES.triggers, activated: authored::card_6950::RULES.activated, enters: authored::card_6950::RULES.enters, entry: authored::card_6950::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6950::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Combat Thresher", oracle_id: Some("0c460bdd-460b-4312-9ed2-32f3809a7d36"), mana_cost: "{2}{W}", type_line: "Artifact Creature — Construct", oracle_keywords: &["Double strike", "Prototype"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6951::RULES.keywords, deck_limit: authored::card_6951::RULES.deck_limit }, effect: authored::card_6951::RULES.checked_effect(), triggers: authored::card_6951::RULES.triggers, activated: authored::card_6951::RULES.activated, enters: authored::card_6951::RULES.enters, entry: authored::card_6951::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6951::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Steel Seraph", oracle_id: Some("7ff8940f-d798-41eb-b82e-a1eba2163fe7"), mana_cost: "{1}{W}{W}", type_line: "Artifact Creature — Angel", oracle_keywords: &["Prototype", "Flying", "Vigilance"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6952::RULES.keywords, deck_limit: authored::card_6952::RULES.deck_limit }, effect: authored::card_6952::RULES.checked_effect(), triggers: authored::card_6952::RULES.triggers, activated: authored::card_6952::RULES.activated, enters: authored::card_6952::RULES.enters, entry: authored::card_6952::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6952::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Arcane Proxy", oracle_id: Some("792f8235-f23b-4858-bdd4-c7a186b7a470"), mana_cost: "{1}{U}{U}", type_line: "Artifact Creature — Wizard", oracle_keywords: &["Prototype"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6953::RULES.keywords, deck_limit: authored::card_6953::RULES.deck_limit }, effect: authored::card_6953::RULES.checked_effect(), triggers: authored::card_6953::RULES.triggers, activated: authored::card_6953::RULES.activated, enters: authored::card_6953::RULES.enters, entry: authored::card_6953::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_6953::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Depth Charge Colossus", oracle_id: Some("f376f4c6-4526-4ae3-a84a-e8ea50fe78b6"), mana_cost: "{4}{U}{U}", type_line: "Artifact Creature — Dreadnought", oracle_keywords: &["Prototype"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6954::RULES.keywords, deck_limit: authored::card_6954::RULES.deck_limit }, effect: authored::card_6954::RULES.checked_effect(), triggers: authored::card_6954::RULES.triggers, activated: authored::card_6954::RULES.activated, enters: authored::card_6954::RULES.enters, entry: authored::card_6954::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_6954::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hulking Metamorph", oracle_id: Some("b2b09dc3-8239-4f3b-91d2-e7cbbdc062f7"), mana_cost: "{2}{U}{U}", type_line: "Artifact Creature — Shapeshifter", oracle_keywords: &["Prototype"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6955::RULES.keywords, deck_limit: authored::card_6955::RULES.deck_limit }, effect: authored::card_6955::RULES.checked_effect(), triggers: authored::card_6955::RULES.triggers, activated: authored::card_6955::RULES.activated, enters: authored::card_6955::RULES.enters, entry: authored::card_6955::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_6955::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spotter Thopter", oracle_id: Some("ccf13531-60bd-4ebd-9a5b-68e2d05ce620"), mana_cost: "{3}{U}", type_line: "Artifact Creature — Thopter", oracle_keywords: &["Prototype", "Scry", "Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6956::RULES.keywords, deck_limit: authored::card_6956::RULES.deck_limit }, effect: authored::card_6956::RULES.checked_effect(), triggers: authored::card_6956::RULES.triggers, activated: authored::card_6956::RULES.activated, enters: authored::card_6956::RULES.enters, entry: authored::card_6956::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_6956::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Goring Warplow", oracle_id: Some("02457c7f-eced-4bf3-9b61-309b4ceab2d5"), mana_cost: "{1}{B}", type_line: "Artifact Creature — Construct", oracle_keywords: &["Prototype", "Deathtouch"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6957::RULES.keywords, deck_limit: authored::card_6957::RULES.deck_limit }, effect: authored::card_6957::RULES.checked_effect(), triggers: authored::card_6957::RULES.triggers, activated: authored::card_6957::RULES.activated, enters: authored::card_6957::RULES.enters, entry: authored::card_6957::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_6957::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Phyrexian Fleshgorger", oracle_id: Some("d3a5a830-cd14-49da-9412-c50049c74c92"), mana_cost: "{1}{B}{B}", type_line: "Artifact Creature — Phyrexian Wurm", oracle_keywords: &["Lifelink", "Menace", "Ward", "Prototype"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6958::RULES.keywords, deck_limit: authored::card_6958::RULES.deck_limit }, effect: authored::card_6958::RULES.checked_effect(), triggers: authored::card_6958::RULES.triggers, activated: authored::card_6958::RULES.activated, enters: authored::card_6958::RULES.enters, entry: authored::card_6958::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 1 }, rules: &authored::card_6958::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Blitz Automaton", oracle_id: Some("19f344ee-031d-4346-9553-c5d32b02df43"), mana_cost: "{2}{R}", type_line: "Artifact Creature — Construct", oracle_keywords: &["Haste", "Prototype"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6959::RULES.keywords, deck_limit: authored::card_6959::RULES.deck_limit }, effect: authored::card_6959::RULES.checked_effect(), triggers: authored::card_6959::RULES.triggers, activated: authored::card_6959::RULES.activated, enters: authored::card_6959::RULES.enters, entry: authored::card_6959::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_6959::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fallaji Dragon Engine", oracle_id: Some("dc8cca38-df2a-4cef-973c-a482505be66f"), mana_cost: "{2}{R}", type_line: "Artifact Creature — Dragon", oracle_keywords: &["Prototype", "Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6960::RULES.keywords, deck_limit: authored::card_6960::RULES.deck_limit }, effect: authored::card_6960::RULES.checked_effect(), triggers: authored::card_6960::RULES.triggers, activated: authored::card_6960::RULES.activated, enters: authored::card_6960::RULES.enters, entry: authored::card_6960::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_6960::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Skitterbeam Battalion", oracle_id: Some("ff1dd9c1-d1e5-49dd-b8b2-df3e4a41d3e5"), mana_cost: "{3}{R}{R}", type_line: "Artifact Creature — Construct", oracle_keywords: &["Haste", "Trample", "Prototype"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6961::RULES.keywords, deck_limit: authored::card_6961::RULES.deck_limit }, effect: authored::card_6961::RULES.checked_effect(), triggers: authored::card_6961::RULES.triggers, activated: authored::card_6961::RULES.activated, enters: authored::card_6961::RULES.enters, entry: authored::card_6961::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_6961::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Boulderbranch Golem", oracle_id: Some("82caf3e2-da42-4851-b4db-546e2403c4bf"), mana_cost: "{3}{G}", type_line: "Artifact Creature — Golem", oracle_keywords: &["Prototype"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6962::RULES.keywords, deck_limit: authored::card_6962::RULES.deck_limit }, effect: authored::card_6962::RULES.checked_effect(), triggers: authored::card_6962::RULES.triggers, activated: authored::card_6962::RULES.activated, enters: authored::card_6962::RULES.enters, entry: authored::card_6962::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_6962::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cradle Clearcutter", oracle_id: Some("225f53ef-da42-47a0-b773-d2aad3338c72"), mana_cost: "{2}{G}", type_line: "Artifact Creature — Golem", oracle_keywords: &["Prototype"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6963::RULES.keywords, deck_limit: authored::card_6963::RULES.deck_limit }, effect: authored::card_6963::RULES.checked_effect(), triggers: authored::card_6963::RULES.triggers, activated: authored::card_6963::RULES.activated, enters: authored::card_6963::RULES.enters, entry: authored::card_6963::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_6963::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Iron-Craw Crusher", oracle_id: Some("b04f45de-cb35-45a4-b039-0bf008c3ca56"), mana_cost: "{2}{G}{G}", type_line: "Artifact Creature — Wurm", oracle_keywords: &["Prototype"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6964::RULES.keywords, deck_limit: authored::card_6964::RULES.deck_limit }, effect: authored::card_6964::RULES.checked_effect(), triggers: authored::card_6964::RULES.triggers, activated: authored::card_6964::RULES.activated, enters: authored::card_6964::RULES.enters, entry: authored::card_6964::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 2 }, rules: &authored::card_6964::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rootwire Amalgam", oracle_id: Some("7644148f-3b26-447d-9f52-28c94c111b69"), mana_cost: "{1}{G}", type_line: "Artifact Creature — Golem", oracle_keywords: &["Prototype"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6965::RULES.keywords, deck_limit: authored::card_6965::RULES.deck_limit }, effect: authored::card_6965::RULES.checked_effect(), triggers: authored::card_6965::RULES.triggers, activated: authored::card_6965::RULES.activated, enters: authored::card_6965::RULES.enters, entry: authored::card_6965::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_6965::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rust Goliath", oracle_id: Some("61df991d-32e7-4b6b-b8e6-700ba915c3f2"), mana_cost: "{3}{G}{G}", type_line: "Artifact Creature — Construct", oracle_keywords: &["Reach", "Trample", "Prototype"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6966::RULES.keywords, deck_limit: authored::card_6966::RULES.deck_limit }, effect: authored::card_6966::RULES.checked_effect(), triggers: authored::card_6966::RULES.triggers, activated: authored::card_6966::RULES.activated, enters: authored::card_6966::RULES.enters, entry: authored::card_6966::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 3 }, rules: &authored::card_6966::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Woodcaller Automaton", oracle_id: Some("124c3af4-8545-479a-b44c-446da1c8b535"), mana_cost: "{2}{G}{G}", type_line: "Artifact Creature — Construct", oracle_keywords: &["Prototype"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_6967::RULES.keywords, deck_limit: authored::card_6967::RULES.deck_limit }, effect: authored::card_6967::RULES.checked_effect(), triggers: authored::card_6967::RULES.triggers, activated: authored::card_6967::RULES.activated, enters: authored::card_6967::RULES.enters, entry: authored::card_6967::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 2 }, rules: &authored::card_6967::RULES },
];
}
pub use cards::ENTRIES;
