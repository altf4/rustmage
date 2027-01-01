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
pub(super) mod card_19710 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/abhorrent_overlord.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19711 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/agent_of_the_fates.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19712 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/akroan_hoplite.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19713 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/akroan_horse.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19714 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/anax_and_cymede.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19715 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/anger_of_the_gods.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19716 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/anthousa_setessan_hero.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19717 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/arbor_colossus.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19718 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/artisan_of_forms.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19719 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/artisan_s_sorrow.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19720 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/ashen_rider.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19721 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/ashiok_nightmare_weaver.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19722 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/asphodel_wanderer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19723 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/baleful_eidolon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.bestow, Some((card, _)) if card.index() == 19724) && RULES.extras.bestow_parent.is_none(), "bestow spell differs from provenance");
}
pub(super) mod card_19724 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/bestow_baleful_eidolon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.bestow_parent, Some(card) if card.index() == 19723) && RULES.extras.bestow.is_none(), "bestow parent differs from provenance");
}
pub(super) mod card_19725 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/battlewise_hoplite.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19726 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/bident_of_thassa.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19727 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/boon_satyr.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.bestow, Some((card, _)) if card.index() == 19728) && RULES.extras.bestow_parent.is_none(), "bestow spell differs from provenance");
}
pub(super) mod card_19728 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/bestow_boon_satyr.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.bestow_parent, Some(card) if card.index() == 19727) && RULES.extras.bestow.is_none(), "bestow parent differs from provenance");
}
pub(super) mod card_19729 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/boon_of_erebos.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19730 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/bow_of_nylea.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19731 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/cavern_lampad.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.bestow, Some((card, _)) if card.index() == 19732) && RULES.extras.bestow_parent.is_none(), "bestow spell differs from provenance");
}
pub(super) mod card_19732 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/bestow_cavern_lampad.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.bestow_parent, Some(card) if card.index() == 19731) && RULES.extras.bestow.is_none(), "bestow parent differs from provenance");
}
pub(super) mod card_19733 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/celestial_archon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.bestow, Some((card, _)) if card.index() == 19734) && RULES.extras.bestow_parent.is_none(), "bestow spell differs from provenance");
}
pub(super) mod card_19734 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/bestow_celestial_archon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.bestow_parent, Some(card) if card.index() == 19733) && RULES.extras.bestow.is_none(), "bestow parent differs from provenance");
}
pub(super) mod card_19735 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/centaur_battlemaster.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19736 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/chained_to_the_rocks.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19737 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/colossus_of_akros.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19738 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/coordinated_assault.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19739 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/curse_of_the_swine.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19740 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/cutthroat_maneuver.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19741 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/dark_betrayal.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19742 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/dauntless_onslaught.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19743 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/daxos_of_meletis.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19744 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/deathbellow_raider.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19745 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/decorated_griffin.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19746 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/defend_the_hearth.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19747 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/destructive_revelry.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19748 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/elspeth_sun_s_champion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19749 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/ember_swallower.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19750 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/erebos_s_emissary.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.bestow, Some((card, _)) if card.index() == 19751) && RULES.extras.bestow_parent.is_none(), "bestow spell differs from provenance");
}
pub(super) mod card_19751 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/bestow_erebos_s_emissary.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.bestow_parent, Some(card) if card.index() == 19750) && RULES.extras.bestow.is_none(), "bestow parent differs from provenance");
}
pub(super) mod card_19752 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/erebos_god_of_the_dead.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19753 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/evangel_of_heliod.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19754 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/fabled_hero.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19755 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/fanatic_of_mogis.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19756 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/favored_hoplite.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19757 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/firedrinker_satyr.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19758 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/flamecast_wheel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19759 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/flamespeaker_adept.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19760 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/fleecemane_lion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19761 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/gainsay.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19762 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/gift_of_immortality.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19763 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/glare_of_heresy.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19764 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/hammer_of_purphoros.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19765 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/heliod_s_emissary.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.bestow, Some((card, _)) if card.index() == 19766) && RULES.extras.bestow_parent.is_none(), "bestow spell differs from provenance");
}
pub(super) mod card_19766 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/bestow_heliod_s_emissary.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.bestow_parent, Some(card) if card.index() == 19765) && RULES.extras.bestow.is_none(), "bestow parent differs from provenance");
}
pub(super) mod card_19767 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/heliod_god_of_the_sun.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19768 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/hopeful_eidolon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.bestow, Some((card, _)) if card.index() == 19769) && RULES.extras.bestow_parent.is_none(), "bestow spell differs from provenance");
}
pub(super) mod card_19769 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/bestow_hopeful_eidolon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.bestow_parent, Some(card) if card.index() == 19768) && RULES.extras.bestow.is_none(), "bestow parent differs from provenance");
}
pub(super) mod card_19770 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/horizon_chimera.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19771 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/hundred_handed_one.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19772 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/hunt_the_hunter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19773 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/hythonia_the_cruel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19774 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/ill_tempered_cyclops.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19775 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/insatiable_harpy.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19776 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/karametra_s_acolyte.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19777 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/keepsake_gorgon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19778 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/kragma_warcaller.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19779 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/labyrinth_champion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19780 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/leafcrown_dryad.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.bestow, Some((card, _)) if card.index() == 19781) && RULES.extras.bestow_parent.is_none(), "bestow spell differs from provenance");
}
pub(super) mod card_19781 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/bestow_leafcrown_dryad.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.bestow_parent, Some(card) if card.index() == 19780) && RULES.extras.bestow.is_none(), "bestow parent differs from provenance");
}
pub(super) mod card_19782 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/master_of_waves.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19783 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/medomai_the_ageless.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19784 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/meletis_charlatan.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19785 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/mistcutter_hydra.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19786 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/mogis_s_marauder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19787 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/nemesis_of_mortals.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19788 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/nessian_asp.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19789 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/nighthowler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.bestow, Some((card, _)) if card.index() == 19790) && RULES.extras.bestow_parent.is_none(), "bestow spell differs from provenance");
}
pub(super) mod card_19790 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/bestow_nighthowler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.bestow_parent, Some(card) if card.index() == 19789) && RULES.extras.bestow.is_none(), "bestow parent differs from provenance");
}
pub(super) mod card_19791 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/nimbus_naiad.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.bestow, Some((card, _)) if card.index() == 19792) && RULES.extras.bestow_parent.is_none(), "bestow spell differs from provenance");
}
pub(super) mod card_19792 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/bestow_nimbus_naiad.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.bestow_parent, Some(card) if card.index() == 19791) && RULES.extras.bestow.is_none(), "bestow parent differs from provenance");
}
pub(super) mod card_19793 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/nykthos_shrine_to_nyx.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19794 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/nylea_s_emissary.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.bestow, Some((card, _)) if card.index() == 19795) && RULES.extras.bestow_parent.is_none(), "bestow spell differs from provenance");
}
pub(super) mod card_19795 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/bestow_nylea_s_emissary.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.bestow_parent, Some(card) if card.index() == 19794) && RULES.extras.bestow.is_none(), "bestow parent differs from provenance");
}
pub(super) mod card_19796 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/nylea_s_presence.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19797 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/nylea_god_of_the_hunt.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19798 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/observant_alseid.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.bestow, Some((card, _)) if card.index() == 19799) && RULES.extras.bestow_parent.is_none(), "bestow spell differs from provenance");
}
pub(super) mod card_19799 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/bestow_observant_alseid.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.bestow_parent, Some(card) if card.index() == 19798) && RULES.extras.bestow.is_none(), "bestow parent differs from provenance");
}
pub(super) mod card_19800 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/ordeal_of_erebos.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19801 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/ordeal_of_heliod.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19802 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/ordeal_of_purphoros.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19803 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/ordeal_of_thassa.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19804 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/peak_eruption.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19805 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/phalanx_leader.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19806 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/pharika_s_mender.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19807 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/polis_crusher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19808 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/polukranos_world_eater.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19809 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/prognostic_sphinx.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19810 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/prophet_of_kruphix.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19811 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/prowler_s_helm.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19812 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/psychic_intrusion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19813 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/purphoros_s_emissary.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.bestow, Some((card, _)) if card.index() == 19814) && RULES.extras.bestow_parent.is_none(), "bestow spell differs from provenance");
}
pub(super) mod card_19814 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/bestow_purphoros_s_emissary.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.bestow_parent, Some(card) if card.index() == 19813) && RULES.extras.bestow.is_none(), "bestow parent differs from provenance");
}
pub(super) mod card_19815 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/purphoros_god_of_the_forge.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19816 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/pyxis_of_pandemonium.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19817 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/rage_of_purphoros.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19818 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/rageblood_shaman.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19819 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/reaper_of_the_wilds.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19820 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/rescue_from_the_underworld.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19821 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/reverent_hunter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19822 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/satyr_piper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19823 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/sea_god_s_revenge.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19824 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/sealock_monster.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19825 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/sentry_of_the_underworld.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19826 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/shipbreaker_kraken.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19827 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/shipwreck_singer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19828 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/soldier_of_the_pantheon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19829 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/spear_of_heliod.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19830 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/spearpoint_oread.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.bestow, Some((card, _)) if card.index() == 19831) && RULES.extras.bestow_parent.is_none(), "bestow spell differs from provenance");
}
pub(super) mod card_19831 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/bestow_spearpoint_oread.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.bestow_parent, Some(card) if card.index() == 19830) && RULES.extras.bestow.is_none(), "bestow parent differs from provenance");
}
pub(super) mod card_19832 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/spellheart_chimera.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19833 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/steam_augury.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19834 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/stoneshock_giant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19835 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/stormbreath_dragon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19836 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/swan_song.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19837 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/sylvan_caryatid.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19838 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/thassa_s_emissary.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.bestow, Some((card, _)) if card.index() == 19839) && RULES.extras.bestow_parent.is_none(), "bestow spell differs from provenance");
}
pub(super) mod card_19839 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/bestow_thassa_s_emissary.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(matches!(RULES.extras.bestow_parent, Some(card) if card.index() == 19838) && RULES.extras.bestow.is_none(), "bestow parent differs from provenance");
}
pub(super) mod card_19840 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/thassa_god_of_the_sea.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19841 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/thoughtseize.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19842 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/titan_of_eternal_fire.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19843 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/tormented_hero.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19844 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/triad_of_fates.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19845 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/triton_fortune_hunter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19846 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/triton_tactics.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19847 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/tymaret_the_murder_king.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19848 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/underworld_cerberus.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19849 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/vanquish_the_foul.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19850 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/warriors_lesson.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19851 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/whip_of_erebos.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19852 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/witches_eye.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19853 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/xenagos_the_reveler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19854 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/token_cleric.rs"));
const _: () = assert!(matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19855 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/token_bird.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19856 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/token_elemental.rs"));
const _: () = assert!(matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19857 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/token_harpy.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19858 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/token_golem.rs"));
const _: () = assert!(matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_19859 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/ths/emblem_elspeth_sun_s_champion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
}
#[rustfmt::skip]
pub static ENTRIES: [CatalogueEntry; 150] = [
CatalogueEntry { definition: Definition { info: CardInfo { name: "Abhorrent Overlord", oracle_id: Some("13f63240-a6bb-4333-a3dd-818725c6fb73"), mana_cost: "{5}{B}{B}", type_line: "Creature — Demon", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19710::RULES.keywords, deck_limit: authored::card_19710::RULES.deck_limit }, effect: authored::card_19710::RULES.checked_effect(), triggers: authored::card_19710::RULES.triggers, activated: authored::card_19710::RULES.activated, enters: authored::card_19710::RULES.enters, entry: authored::card_19710::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 5 }, rules: &authored::card_19710::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Agent of the Fates", oracle_id: Some("45f88a6a-ac8a-4a53-a96b-f09ca33c79ba"), mana_cost: "{1}{B}{B}", type_line: "Creature — Human Assassin", oracle_keywords: &["Heroic", "Deathtouch"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19711::RULES.keywords, deck_limit: authored::card_19711::RULES.deck_limit }, effect: authored::card_19711::RULES.checked_effect(), triggers: authored::card_19711::RULES.triggers, activated: authored::card_19711::RULES.activated, enters: authored::card_19711::RULES.enters, entry: authored::card_19711::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 1 }, rules: &authored::card_19711::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Akroan Hoplite", oracle_id: Some("e15db59f-4477-4139-8e7e-741ab4584e7f"), mana_cost: "{R}{W}", type_line: "Creature — Human Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19712::RULES.keywords, deck_limit: authored::card_19712::RULES.deck_limit }, effect: authored::card_19712::RULES.checked_effect(), triggers: authored::card_19712::RULES.triggers, activated: authored::card_19712::RULES.activated, enters: authored::card_19712::RULES.enters, entry: authored::card_19712::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_19712::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Akroan Horse", oracle_id: Some("8d0213d7-9e25-49d2-93fa-1d346cb2e869"), mana_cost: "{4}", type_line: "Artifact Creature — Horse", oracle_keywords: &["Defender"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19713::RULES.keywords, deck_limit: authored::card_19713::RULES.deck_limit }, effect: authored::card_19713::RULES.checked_effect(), triggers: authored::card_19713::RULES.triggers, activated: authored::card_19713::RULES.activated, enters: authored::card_19713::RULES.enters, entry: authored::card_19713::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_19713::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Anax and Cymede", oracle_id: Some("9c4219db-1a7a-4d61-bb8b-7998cfed1faf"), mana_cost: "{1}{R}{W}", type_line: "Legendary Creature — Human Soldier", oracle_keywords: &["Vigilance", "Heroic", "First strike"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_19714::RULES.keywords, deck_limit: authored::card_19714::RULES.deck_limit }, effect: authored::card_19714::RULES.checked_effect(), triggers: authored::card_19714::RULES.triggers, activated: authored::card_19714::RULES.activated, enters: authored::card_19714::RULES.enters, entry: authored::card_19714::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_19714::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Anger of the Gods", oracle_id: Some("3a7fe095-8278-4b1d-bec4-19b35bdcdd1b"), mana_cost: "{1}{R}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19715::RULES.keywords, deck_limit: authored::card_19715::RULES.deck_limit }, effect: authored::card_19715::RULES.checked_effect(), triggers: authored::card_19715::RULES.triggers, activated: authored::card_19715::RULES.activated, enters: authored::card_19715::RULES.enters, entry: authored::card_19715::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 1 }, rules: &authored::card_19715::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Anthousa, Setessan Hero", oracle_id: Some("141f952b-9e9f-48c5-9c88-b1504dfa73bc"), mana_cost: "{3}{G}{G}", type_line: "Legendary Creature — Human Warrior", oracle_keywords: &["Heroic"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_19716::RULES.keywords, deck_limit: authored::card_19716::RULES.deck_limit }, effect: authored::card_19716::RULES.checked_effect(), triggers: authored::card_19716::RULES.triggers, activated: authored::card_19716::RULES.activated, enters: authored::card_19716::RULES.enters, entry: authored::card_19716::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 3 }, rules: &authored::card_19716::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Arbor Colossus", oracle_id: Some("bec585af-0c59-46a7-838f-d747c80a9e97"), mana_cost: "{2}{G}{G}{G}", type_line: "Creature — Giant", oracle_keywords: &["Reach", "Monstrosity"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19717::RULES.keywords, deck_limit: authored::card_19717::RULES.deck_limit }, effect: authored::card_19717::RULES.checked_effect(), triggers: authored::card_19717::RULES.triggers, activated: authored::card_19717::RULES.activated, enters: authored::card_19717::RULES.enters, entry: authored::card_19717::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 3, 0], generic: 2 }, rules: &authored::card_19717::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Artisan of Forms", oracle_id: Some("3e8abec7-1e18-460a-9d88-30969755ebd2"), mana_cost: "{1}{U}", type_line: "Creature — Human Wizard", oracle_keywords: &["Heroic"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19718::RULES.keywords, deck_limit: authored::card_19718::RULES.deck_limit }, effect: authored::card_19718::RULES.checked_effect(), triggers: authored::card_19718::RULES.triggers, activated: authored::card_19718::RULES.activated, enters: authored::card_19718::RULES.enters, entry: authored::card_19718::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_19718::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Artisan's Sorrow", oracle_id: Some("115fd5ac-460b-49a3-83ed-9d56a7aecb14"), mana_cost: "{3}{G}", type_line: "Instant", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19719::RULES.keywords, deck_limit: authored::card_19719::RULES.deck_limit }, effect: authored::card_19719::RULES.checked_effect(), triggers: authored::card_19719::RULES.triggers, activated: authored::card_19719::RULES.activated, enters: authored::card_19719::RULES.enters, entry: authored::card_19719::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_19719::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ashen Rider", oracle_id: Some("455f66eb-3e33-4b51-9ec1-32288bdd3a68"), mana_cost: "{4}{W}{W}{B}{B}", type_line: "Creature — Archon", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19720::RULES.keywords, deck_limit: authored::card_19720::RULES.deck_limit }, effect: authored::card_19720::RULES.checked_effect(), triggers: authored::card_19720::RULES.triggers, activated: authored::card_19720::RULES.activated, enters: authored::card_19720::RULES.enters, entry: authored::card_19720::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 2, 0, 0, 0], generic: 4 }, rules: &authored::card_19720::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ashiok, Nightmare Weaver", oracle_id: Some("b6f52260-9ad5-4024-acf9-d77f3c08c872"), mana_cost: "{1}{U}{B}", type_line: "Legendary Planeswalker — Ashiok", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_19721::RULES.keywords, deck_limit: authored::card_19721::RULES.deck_limit }, effect: authored::card_19721::RULES.checked_effect(), triggers: authored::card_19721::RULES.triggers, activated: authored::card_19721::RULES.activated, enters: authored::card_19721::RULES.enters, entry: authored::card_19721::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_19721::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Asphodel Wanderer", oracle_id: Some("a6ffcbc9-0990-4d95-a995-1b2f321256d7"), mana_cost: "{B}", type_line: "Creature — Skeleton Soldier", oracle_keywords: &["Regenerate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19722::RULES.keywords, deck_limit: authored::card_19722::RULES.deck_limit }, effect: authored::card_19722::RULES.checked_effect(), triggers: authored::card_19722::RULES.triggers, activated: authored::card_19722::RULES.activated, enters: authored::card_19722::RULES.enters, entry: authored::card_19722::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_19722::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Baleful Eidolon", oracle_id: Some("0930a976-f69e-44a8-8b19-72095f20ed13"), mana_cost: "{1}{B}", type_line: "Enchantment Creature — Spirit", oracle_keywords: &["Bestow", "Deathtouch"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19723::RULES.keywords, deck_limit: authored::card_19723::RULES.deck_limit }, effect: authored::card_19723::RULES.checked_effect(), triggers: authored::card_19723::RULES.triggers, activated: authored::card_19723::RULES.activated, enters: authored::card_19723::RULES.enters, entry: authored::card_19723::RULES.entry, kind: 33, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_19723::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Baleful Eidolon", oracle_id: Some("0930a976-f69e-44a8-8b19-72095f20ed13"), mana_cost: "{1}{B}", type_line: "Enchantment — Aura", oracle_keywords: &["Bestow", "Deathtouch"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19724::RULES.keywords, deck_limit: authored::card_19724::RULES.deck_limit }, effect: authored::card_19724::RULES.checked_effect(), triggers: authored::card_19724::RULES.triggers, activated: authored::card_19724::RULES.activated, enters: authored::card_19724::RULES.enters, entry: authored::card_19724::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_19724::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Battlewise Hoplite", oracle_id: Some("416de3dd-c15d-4596-9386-5cac53302724"), mana_cost: "{W}{U}", type_line: "Creature — Human Soldier", oracle_keywords: &["Heroic", "Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19725::RULES.keywords, deck_limit: authored::card_19725::RULES.deck_limit }, effect: authored::card_19725::RULES.checked_effect(), triggers: authored::card_19725::RULES.triggers, activated: authored::card_19725::RULES.activated, enters: authored::card_19725::RULES.enters, entry: authored::card_19725::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_19725::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bident of Thassa", oracle_id: Some("e1afaef7-9fa3-4662-a95f-adfb0da9fd11"), mana_cost: "{2}{U}{U}", type_line: "Legendary Enchantment Artifact", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_19726::RULES.keywords, deck_limit: authored::card_19726::RULES.deck_limit }, effect: authored::card_19726::RULES.checked_effect(), triggers: authored::card_19726::RULES.triggers, activated: authored::card_19726::RULES.activated, enters: authored::card_19726::RULES.enters, entry: authored::card_19726::RULES.entry, kind: 48, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_19726::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Boon Satyr", oracle_id: Some("aedcd2fb-813a-4915-b7b9-ac7479863462"), mana_cost: "{1}{G}{G}", type_line: "Enchantment Creature — Satyr", oracle_keywords: &["Bestow", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19727::RULES.keywords, deck_limit: authored::card_19727::RULES.deck_limit }, effect: authored::card_19727::RULES.checked_effect(), triggers: authored::card_19727::RULES.triggers, activated: authored::card_19727::RULES.activated, enters: authored::card_19727::RULES.enters, entry: authored::card_19727::RULES.entry, kind: 33, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 1 }, rules: &authored::card_19727::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Boon Satyr", oracle_id: Some("aedcd2fb-813a-4915-b7b9-ac7479863462"), mana_cost: "{1}{G}{G}", type_line: "Enchantment — Aura", oracle_keywords: &["Bestow", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19728::RULES.keywords, deck_limit: authored::card_19728::RULES.deck_limit }, effect: authored::card_19728::RULES.checked_effect(), triggers: authored::card_19728::RULES.triggers, activated: authored::card_19728::RULES.activated, enters: authored::card_19728::RULES.enters, entry: authored::card_19728::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 1 }, rules: &authored::card_19728::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Boon of Erebos", oracle_id: Some("55821968-baf2-4fa6-8376-9ec305e27b3b"), mana_cost: "{B}", type_line: "Instant", oracle_keywords: &["Regenerate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19729::RULES.keywords, deck_limit: authored::card_19729::RULES.deck_limit }, effect: authored::card_19729::RULES.checked_effect(), triggers: authored::card_19729::RULES.triggers, activated: authored::card_19729::RULES.activated, enters: authored::card_19729::RULES.enters, entry: authored::card_19729::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_19729::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bow of Nylea", oracle_id: Some("361b965f-2ce7-49f8-84e7-7325ea0c948d"), mana_cost: "{1}{G}{G}", type_line: "Legendary Enchantment Artifact", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_19730::RULES.keywords, deck_limit: authored::card_19730::RULES.deck_limit }, effect: authored::card_19730::RULES.checked_effect(), triggers: authored::card_19730::RULES.triggers, activated: authored::card_19730::RULES.activated, enters: authored::card_19730::RULES.enters, entry: authored::card_19730::RULES.entry, kind: 48, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 1 }, rules: &authored::card_19730::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cavern Lampad", oracle_id: Some("6ead91e1-4062-4080-bbc7-a4b62f8c6111"), mana_cost: "{3}{B}", type_line: "Enchantment Creature — Nymph", oracle_keywords: &["Bestow", "Intimidate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19731::RULES.keywords, deck_limit: authored::card_19731::RULES.deck_limit }, effect: authored::card_19731::RULES.checked_effect(), triggers: authored::card_19731::RULES.triggers, activated: authored::card_19731::RULES.activated, enters: authored::card_19731::RULES.enters, entry: authored::card_19731::RULES.entry, kind: 33, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_19731::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cavern Lampad", oracle_id: Some("6ead91e1-4062-4080-bbc7-a4b62f8c6111"), mana_cost: "{3}{B}", type_line: "Enchantment — Aura", oracle_keywords: &["Bestow", "Intimidate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19732::RULES.keywords, deck_limit: authored::card_19732::RULES.deck_limit }, effect: authored::card_19732::RULES.checked_effect(), triggers: authored::card_19732::RULES.triggers, activated: authored::card_19732::RULES.activated, enters: authored::card_19732::RULES.enters, entry: authored::card_19732::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_19732::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Celestial Archon", oracle_id: Some("d2b29bb0-9fb5-46cd-a546-fa6c4ff6113c"), mana_cost: "{3}{W}{W}", type_line: "Enchantment Creature — Archon", oracle_keywords: &["Flying", "First strike", "Bestow"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19733::RULES.keywords, deck_limit: authored::card_19733::RULES.deck_limit }, effect: authored::card_19733::RULES.checked_effect(), triggers: authored::card_19733::RULES.triggers, activated: authored::card_19733::RULES.activated, enters: authored::card_19733::RULES.enters, entry: authored::card_19733::RULES.entry, kind: 33, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_19733::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Celestial Archon", oracle_id: Some("d2b29bb0-9fb5-46cd-a546-fa6c4ff6113c"), mana_cost: "{3}{W}{W}", type_line: "Enchantment — Aura", oracle_keywords: &["Flying", "First strike", "Bestow"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19734::RULES.keywords, deck_limit: authored::card_19734::RULES.deck_limit }, effect: authored::card_19734::RULES.checked_effect(), triggers: authored::card_19734::RULES.triggers, activated: authored::card_19734::RULES.activated, enters: authored::card_19734::RULES.enters, entry: authored::card_19734::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_19734::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Centaur Battlemaster", oracle_id: Some("4b854749-f3a5-4199-bbfa-83090b8ccc25"), mana_cost: "{3}{G}{G}", type_line: "Creature — Centaur Warrior", oracle_keywords: &["Heroic"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19735::RULES.keywords, deck_limit: authored::card_19735::RULES.deck_limit }, effect: authored::card_19735::RULES.checked_effect(), triggers: authored::card_19735::RULES.triggers, activated: authored::card_19735::RULES.activated, enters: authored::card_19735::RULES.enters, entry: authored::card_19735::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 3 }, rules: &authored::card_19735::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Chained to the Rocks", oracle_id: Some("afb0c14c-41ac-4536-bfce-f1c36066b278"), mana_cost: "{W}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19736::RULES.keywords, deck_limit: authored::card_19736::RULES.deck_limit }, effect: authored::card_19736::RULES.checked_effect(), triggers: authored::card_19736::RULES.triggers, activated: authored::card_19736::RULES.activated, enters: authored::card_19736::RULES.enters, entry: authored::card_19736::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_19736::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Colossus of Akros", oracle_id: Some("96d508a6-ecd2-4a97-8802-df099a372084"), mana_cost: "{8}", type_line: "Artifact Creature — Golem", oracle_keywords: &["Indestructible", "Monstrosity", "Defender"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19737::RULES.keywords, deck_limit: authored::card_19737::RULES.deck_limit }, effect: authored::card_19737::RULES.checked_effect(), triggers: authored::card_19737::RULES.triggers, activated: authored::card_19737::RULES.activated, enters: authored::card_19737::RULES.enters, entry: authored::card_19737::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 8 }, rules: &authored::card_19737::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Coordinated Assault", oracle_id: Some("ba14843d-6b7f-4e3d-b5ba-fc573fa8bf50"), mana_cost: "{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19738::RULES.keywords, deck_limit: authored::card_19738::RULES.deck_limit }, effect: authored::card_19738::RULES.checked_effect(), triggers: authored::card_19738::RULES.triggers, activated: authored::card_19738::RULES.activated, enters: authored::card_19738::RULES.enters, entry: authored::card_19738::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_19738::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Curse of the Swine", oracle_id: Some("5669ea7c-c4fc-494c-896b-4bce9b494817"), mana_cost: "{X}{U}{U}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19739::RULES.keywords, deck_limit: authored::card_19739::RULES.deck_limit }, effect: authored::card_19739::RULES.checked_effect(), triggers: authored::card_19739::RULES.triggers, activated: authored::card_19739::RULES.activated, enters: authored::card_19739::RULES.enters, entry: authored::card_19739::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_19739::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cutthroat Maneuver", oracle_id: Some("28a24aeb-1ede-4331-adae-6b2dfcd3e4da"), mana_cost: "{3}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19740::RULES.keywords, deck_limit: authored::card_19740::RULES.deck_limit }, effect: authored::card_19740::RULES.checked_effect(), triggers: authored::card_19740::RULES.triggers, activated: authored::card_19740::RULES.activated, enters: authored::card_19740::RULES.enters, entry: authored::card_19740::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_19740::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dark Betrayal", oracle_id: Some("d3ebe9ae-108f-4d23-a236-35d632889cf8"), mana_cost: "{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19741::RULES.keywords, deck_limit: authored::card_19741::RULES.deck_limit }, effect: authored::card_19741::RULES.checked_effect(), triggers: authored::card_19741::RULES.triggers, activated: authored::card_19741::RULES.activated, enters: authored::card_19741::RULES.enters, entry: authored::card_19741::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_19741::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dauntless Onslaught", oracle_id: Some("ce29f71a-6662-4be4-9915-5a4be87288e0"), mana_cost: "{2}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19742::RULES.keywords, deck_limit: authored::card_19742::RULES.deck_limit }, effect: authored::card_19742::RULES.checked_effect(), triggers: authored::card_19742::RULES.triggers, activated: authored::card_19742::RULES.activated, enters: authored::card_19742::RULES.enters, entry: authored::card_19742::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_19742::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Daxos of Meletis", oracle_id: Some("4cf10cb6-b082-4c0d-89e9-43cd39716201"), mana_cost: "{1}{W}{U}", type_line: "Legendary Creature — Human Soldier", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_19743::RULES.keywords, deck_limit: authored::card_19743::RULES.deck_limit }, effect: authored::card_19743::RULES.checked_effect(), triggers: authored::card_19743::RULES.triggers, activated: authored::card_19743::RULES.activated, enters: authored::card_19743::RULES.enters, entry: authored::card_19743::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_19743::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deathbellow Raider", oracle_id: Some("3b14e7ea-e01c-421d-acd2-0b70436ca6aa"), mana_cost: "{1}{R}", type_line: "Creature — Minotaur Berserker", oracle_keywords: &["Regenerate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19744::RULES.keywords, deck_limit: authored::card_19744::RULES.deck_limit }, effect: authored::card_19744::RULES.checked_effect(), triggers: authored::card_19744::RULES.triggers, activated: authored::card_19744::RULES.activated, enters: authored::card_19744::RULES.enters, entry: authored::card_19744::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_19744::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Decorated Griffin", oracle_id: Some("8356b1fe-02f8-4bb9-bcdb-bb7454eb18ed"), mana_cost: "{4}{W}", type_line: "Creature — Griffin", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19745::RULES.keywords, deck_limit: authored::card_19745::RULES.deck_limit }, effect: authored::card_19745::RULES.checked_effect(), triggers: authored::card_19745::RULES.triggers, activated: authored::card_19745::RULES.activated, enters: authored::card_19745::RULES.enters, entry: authored::card_19745::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_19745::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Defend the Hearth", oracle_id: Some("1dd64972-5713-4c25-b7a5-a35a56886ef4"), mana_cost: "{1}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19746::RULES.keywords, deck_limit: authored::card_19746::RULES.deck_limit }, effect: authored::card_19746::RULES.checked_effect(), triggers: authored::card_19746::RULES.triggers, activated: authored::card_19746::RULES.activated, enters: authored::card_19746::RULES.enters, entry: authored::card_19746::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_19746::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Destructive Revelry", oracle_id: Some("7165fade-ea96-4026-bc80-620729b8f70c"), mana_cost: "{R}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19747::RULES.keywords, deck_limit: authored::card_19747::RULES.deck_limit }, effect: authored::card_19747::RULES.checked_effect(), triggers: authored::card_19747::RULES.triggers, activated: authored::card_19747::RULES.activated, enters: authored::card_19747::RULES.enters, entry: authored::card_19747::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 0 }, rules: &authored::card_19747::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Elspeth, Sun's Champion", oracle_id: Some("05e6b243-48a6-4a42-bc5f-413441de9c33"), mana_cost: "{4}{W}{W}", type_line: "Legendary Planeswalker — Elspeth", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_19748::RULES.keywords, deck_limit: authored::card_19748::RULES.deck_limit }, effect: authored::card_19748::RULES.checked_effect(), triggers: authored::card_19748::RULES.triggers, activated: authored::card_19748::RULES.activated, enters: authored::card_19748::RULES.enters, entry: authored::card_19748::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_19748::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ember Swallower", oracle_id: Some("0cdc86c4-8c68-4ba6-8165-511f32156a4c"), mana_cost: "{2}{R}{R}", type_line: "Creature — Elemental", oracle_keywords: &["Monstrosity"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19749::RULES.keywords, deck_limit: authored::card_19749::RULES.deck_limit }, effect: authored::card_19749::RULES.checked_effect(), triggers: authored::card_19749::RULES.triggers, activated: authored::card_19749::RULES.activated, enters: authored::card_19749::RULES.enters, entry: authored::card_19749::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 2 }, rules: &authored::card_19749::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Erebos's Emissary", oracle_id: Some("dc39c52b-9bee-4cec-a970-1867314944ef"), mana_cost: "{3}{B}", type_line: "Enchantment Creature — Snake", oracle_keywords: &["Bestow"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19750::RULES.keywords, deck_limit: authored::card_19750::RULES.deck_limit }, effect: authored::card_19750::RULES.checked_effect(), triggers: authored::card_19750::RULES.triggers, activated: authored::card_19750::RULES.activated, enters: authored::card_19750::RULES.enters, entry: authored::card_19750::RULES.entry, kind: 33, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_19750::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Erebos's Emissary", oracle_id: Some("dc39c52b-9bee-4cec-a970-1867314944ef"), mana_cost: "{3}{B}", type_line: "Enchantment — Aura", oracle_keywords: &["Bestow"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19751::RULES.keywords, deck_limit: authored::card_19751::RULES.deck_limit }, effect: authored::card_19751::RULES.checked_effect(), triggers: authored::card_19751::RULES.triggers, activated: authored::card_19751::RULES.activated, enters: authored::card_19751::RULES.enters, entry: authored::card_19751::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_19751::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Erebos, God of the Dead", oracle_id: Some("1cfc7b12-a595-492d-81ee-bd100ba7de6a"), mana_cost: "{3}{B}", type_line: "Legendary Enchantment Creature — God", oracle_keywords: &["Indestructible"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_19752::RULES.keywords, deck_limit: authored::card_19752::RULES.deck_limit }, effect: authored::card_19752::RULES.checked_effect(), triggers: authored::card_19752::RULES.triggers, activated: authored::card_19752::RULES.activated, enters: authored::card_19752::RULES.enters, entry: authored::card_19752::RULES.entry, kind: 33, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_19752::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Evangel of Heliod", oracle_id: Some("4fbe1c02-f5bf-47c7-80de-09a32d01e5db"), mana_cost: "{4}{W}{W}", type_line: "Creature — Human Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19753::RULES.keywords, deck_limit: authored::card_19753::RULES.deck_limit }, effect: authored::card_19753::RULES.checked_effect(), triggers: authored::card_19753::RULES.triggers, activated: authored::card_19753::RULES.activated, enters: authored::card_19753::RULES.enters, entry: authored::card_19753::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_19753::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fabled Hero", oracle_id: Some("f9fd9b1c-4c00-4db7-bbfe-7fd5d8bb9258"), mana_cost: "{1}{W}{W}", type_line: "Creature — Human Soldier", oracle_keywords: &["Heroic", "Double strike"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19754::RULES.keywords, deck_limit: authored::card_19754::RULES.deck_limit }, effect: authored::card_19754::RULES.checked_effect(), triggers: authored::card_19754::RULES.triggers, activated: authored::card_19754::RULES.activated, enters: authored::card_19754::RULES.enters, entry: authored::card_19754::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_19754::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fanatic of Mogis", oracle_id: Some("f19d06af-6caf-41d8-8d0a-d5d50bd67900"), mana_cost: "{3}{R}", type_line: "Creature — Minotaur Shaman", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19755::RULES.keywords, deck_limit: authored::card_19755::RULES.deck_limit }, effect: authored::card_19755::RULES.checked_effect(), triggers: authored::card_19755::RULES.triggers, activated: authored::card_19755::RULES.activated, enters: authored::card_19755::RULES.enters, entry: authored::card_19755::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_19755::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Favored Hoplite", oracle_id: Some("145a15f9-89a9-4eb7-9924-e768f17e7e68"), mana_cost: "{W}", type_line: "Creature — Human Soldier", oracle_keywords: &["Heroic"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19756::RULES.keywords, deck_limit: authored::card_19756::RULES.deck_limit }, effect: authored::card_19756::RULES.checked_effect(), triggers: authored::card_19756::RULES.triggers, activated: authored::card_19756::RULES.activated, enters: authored::card_19756::RULES.enters, entry: authored::card_19756::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_19756::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Firedrinker Satyr", oracle_id: Some("bb107b33-ae2e-4d45-b537-1e6e25c66ec8"), mana_cost: "{R}", type_line: "Creature — Satyr Shaman", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19757::RULES.keywords, deck_limit: authored::card_19757::RULES.deck_limit }, effect: authored::card_19757::RULES.checked_effect(), triggers: authored::card_19757::RULES.triggers, activated: authored::card_19757::RULES.activated, enters: authored::card_19757::RULES.enters, entry: authored::card_19757::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_19757::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Flamecast Wheel", oracle_id: Some("58f70225-17b5-4aa6-a62a-89c57e31ecc1"), mana_cost: "{1}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19758::RULES.keywords, deck_limit: authored::card_19758::RULES.deck_limit }, effect: authored::card_19758::RULES.checked_effect(), triggers: authored::card_19758::RULES.triggers, activated: authored::card_19758::RULES.activated, enters: authored::card_19758::RULES.enters, entry: authored::card_19758::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_19758::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Flamespeaker Adept", oracle_id: Some("ab0707fb-b404-433d-b845-0d50d01cd72e"), mana_cost: "{2}{R}", type_line: "Creature — Human Shaman", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19759::RULES.keywords, deck_limit: authored::card_19759::RULES.deck_limit }, effect: authored::card_19759::RULES.checked_effect(), triggers: authored::card_19759::RULES.triggers, activated: authored::card_19759::RULES.activated, enters: authored::card_19759::RULES.enters, entry: authored::card_19759::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_19759::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fleecemane Lion", oracle_id: Some("e3c8cdf7-a26a-45eb-9498-99b618cfba99"), mana_cost: "{G}{W}", type_line: "Creature — Cat", oracle_keywords: &["Monstrosity"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19760::RULES.keywords, deck_limit: authored::card_19760::RULES.deck_limit }, effect: authored::card_19760::RULES.checked_effect(), triggers: authored::card_19760::RULES.triggers, activated: authored::card_19760::RULES.activated, enters: authored::card_19760::RULES.enters, entry: authored::card_19760::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_19760::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gainsay", oracle_id: Some("5115eb6b-efae-4561-912a-f7909cc75775"), mana_cost: "{1}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19761::RULES.keywords, deck_limit: authored::card_19761::RULES.deck_limit }, effect: authored::card_19761::RULES.checked_effect(), triggers: authored::card_19761::RULES.triggers, activated: authored::card_19761::RULES.activated, enters: authored::card_19761::RULES.enters, entry: authored::card_19761::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_19761::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gift of Immortality", oracle_id: Some("2c11c72f-5b04-47d8-bdf8-8d9d197ebc1b"), mana_cost: "{2}{W}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19762::RULES.keywords, deck_limit: authored::card_19762::RULES.deck_limit }, effect: authored::card_19762::RULES.checked_effect(), triggers: authored::card_19762::RULES.triggers, activated: authored::card_19762::RULES.activated, enters: authored::card_19762::RULES.enters, entry: authored::card_19762::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_19762::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Glare of Heresy", oracle_id: Some("6e127e6e-b292-4398-b3fa-8b520a7d26a3"), mana_cost: "{1}{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19763::RULES.keywords, deck_limit: authored::card_19763::RULES.deck_limit }, effect: authored::card_19763::RULES.checked_effect(), triggers: authored::card_19763::RULES.triggers, activated: authored::card_19763::RULES.activated, enters: authored::card_19763::RULES.enters, entry: authored::card_19763::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_19763::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hammer of Purphoros", oracle_id: Some("212d058b-69c6-4dc2-8c93-bdfe26dc2ffe"), mana_cost: "{1}{R}{R}", type_line: "Legendary Enchantment Artifact", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_19764::RULES.keywords, deck_limit: authored::card_19764::RULES.deck_limit }, effect: authored::card_19764::RULES.checked_effect(), triggers: authored::card_19764::RULES.triggers, activated: authored::card_19764::RULES.activated, enters: authored::card_19764::RULES.enters, entry: authored::card_19764::RULES.entry, kind: 48, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 1 }, rules: &authored::card_19764::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Heliod's Emissary", oracle_id: Some("182c9af9-d867-4848-ab36-ac7b1914f41a"), mana_cost: "{3}{W}", type_line: "Enchantment Creature — Elk", oracle_keywords: &["Bestow"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19765::RULES.keywords, deck_limit: authored::card_19765::RULES.deck_limit }, effect: authored::card_19765::RULES.checked_effect(), triggers: authored::card_19765::RULES.triggers, activated: authored::card_19765::RULES.activated, enters: authored::card_19765::RULES.enters, entry: authored::card_19765::RULES.entry, kind: 33, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_19765::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Heliod's Emissary", oracle_id: Some("182c9af9-d867-4848-ab36-ac7b1914f41a"), mana_cost: "{3}{W}", type_line: "Enchantment — Aura", oracle_keywords: &["Bestow"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19766::RULES.keywords, deck_limit: authored::card_19766::RULES.deck_limit }, effect: authored::card_19766::RULES.checked_effect(), triggers: authored::card_19766::RULES.triggers, activated: authored::card_19766::RULES.activated, enters: authored::card_19766::RULES.enters, entry: authored::card_19766::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_19766::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Heliod, God of the Sun", oracle_id: Some("4ea488b2-5ba0-4565-b928-570c8e03b926"), mana_cost: "{3}{W}", type_line: "Legendary Enchantment Creature — God", oracle_keywords: &["Indestructible"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_19767::RULES.keywords, deck_limit: authored::card_19767::RULES.deck_limit }, effect: authored::card_19767::RULES.checked_effect(), triggers: authored::card_19767::RULES.triggers, activated: authored::card_19767::RULES.activated, enters: authored::card_19767::RULES.enters, entry: authored::card_19767::RULES.entry, kind: 33, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_19767::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hopeful Eidolon", oracle_id: Some("13c1ca1e-cd17-49ef-bc31-97bff99ec1e3"), mana_cost: "{W}", type_line: "Enchantment Creature — Spirit", oracle_keywords: &["Lifelink", "Bestow"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19768::RULES.keywords, deck_limit: authored::card_19768::RULES.deck_limit }, effect: authored::card_19768::RULES.checked_effect(), triggers: authored::card_19768::RULES.triggers, activated: authored::card_19768::RULES.activated, enters: authored::card_19768::RULES.enters, entry: authored::card_19768::RULES.entry, kind: 33, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_19768::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hopeful Eidolon", oracle_id: Some("13c1ca1e-cd17-49ef-bc31-97bff99ec1e3"), mana_cost: "{W}", type_line: "Enchantment — Aura", oracle_keywords: &["Lifelink", "Bestow"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19769::RULES.keywords, deck_limit: authored::card_19769::RULES.deck_limit }, effect: authored::card_19769::RULES.checked_effect(), triggers: authored::card_19769::RULES.triggers, activated: authored::card_19769::RULES.activated, enters: authored::card_19769::RULES.enters, entry: authored::card_19769::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_19769::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Horizon Chimera", oracle_id: Some("a1ed77f9-51ac-4cca-a9ce-d3874f3948ad"), mana_cost: "{2}{G}{U}", type_line: "Creature — Chimera", oracle_keywords: &["Flying", "Trample", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19770::RULES.keywords, deck_limit: authored::card_19770::RULES.deck_limit }, effect: authored::card_19770::RULES.checked_effect(), triggers: authored::card_19770::RULES.triggers, activated: authored::card_19770::RULES.activated, enters: authored::card_19770::RULES.enters, entry: authored::card_19770::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_19770::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hundred-Handed One", oracle_id: Some("954aaaa7-c3c1-4696-9ace-bcb5359b1709"), mana_cost: "{2}{W}{W}", type_line: "Creature — Giant", oracle_keywords: &["Vigilance", "Monstrosity"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19771::RULES.keywords, deck_limit: authored::card_19771::RULES.deck_limit }, effect: authored::card_19771::RULES.checked_effect(), triggers: authored::card_19771::RULES.triggers, activated: authored::card_19771::RULES.activated, enters: authored::card_19771::RULES.enters, entry: authored::card_19771::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_19771::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hunt the Hunter", oracle_id: Some("00afc724-be09-4e92-a50c-88011bd10ccd"), mana_cost: "{G}", type_line: "Sorcery", oracle_keywords: &["Fight"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19772::RULES.keywords, deck_limit: authored::card_19772::RULES.deck_limit }, effect: authored::card_19772::RULES.checked_effect(), triggers: authored::card_19772::RULES.triggers, activated: authored::card_19772::RULES.activated, enters: authored::card_19772::RULES.enters, entry: authored::card_19772::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_19772::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hythonia the Cruel", oracle_id: Some("48e3d832-2fe9-4ffd-8258-75451100dcfc"), mana_cost: "{4}{B}{B}", type_line: "Legendary Creature — Gorgon", oracle_keywords: &["Monstrosity", "Deathtouch"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_19773::RULES.keywords, deck_limit: authored::card_19773::RULES.deck_limit }, effect: authored::card_19773::RULES.checked_effect(), triggers: authored::card_19773::RULES.triggers, activated: authored::card_19773::RULES.activated, enters: authored::card_19773::RULES.enters, entry: authored::card_19773::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 4 }, rules: &authored::card_19773::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ill-Tempered Cyclops", oracle_id: Some("07f62413-92cc-4f44-a827-a7c3a7318602"), mana_cost: "{3}{R}", type_line: "Creature — Cyclops", oracle_keywords: &["Trample", "Monstrosity"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19774::RULES.keywords, deck_limit: authored::card_19774::RULES.deck_limit }, effect: authored::card_19774::RULES.checked_effect(), triggers: authored::card_19774::RULES.triggers, activated: authored::card_19774::RULES.activated, enters: authored::card_19774::RULES.enters, entry: authored::card_19774::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_19774::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Insatiable Harpy", oracle_id: Some("6774c0ce-103e-471b-8de0-f325805674ca"), mana_cost: "{2}{B}{B}", type_line: "Creature — Harpy", oracle_keywords: &["Flying", "Lifelink"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19775::RULES.keywords, deck_limit: authored::card_19775::RULES.deck_limit }, effect: authored::card_19775::RULES.checked_effect(), triggers: authored::card_19775::RULES.triggers, activated: authored::card_19775::RULES.activated, enters: authored::card_19775::RULES.enters, entry: authored::card_19775::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 2 }, rules: &authored::card_19775::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Karametra's Acolyte", oracle_id: Some("e8cf80a1-6908-4adb-88e7-2015672d4905"), mana_cost: "{3}{G}", type_line: "Creature — Human Druid", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19776::RULES.keywords, deck_limit: authored::card_19776::RULES.deck_limit }, effect: authored::card_19776::RULES.checked_effect(), triggers: authored::card_19776::RULES.triggers, activated: authored::card_19776::RULES.activated, enters: authored::card_19776::RULES.enters, entry: authored::card_19776::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_19776::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Keepsake Gorgon", oracle_id: Some("3aa58e5a-1b5e-4fb3-bf2d-9bad8126b6e6"), mana_cost: "{3}{B}{B}", type_line: "Creature — Gorgon", oracle_keywords: &["Monstrosity", "Deathtouch"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19777::RULES.keywords, deck_limit: authored::card_19777::RULES.deck_limit }, effect: authored::card_19777::RULES.checked_effect(), triggers: authored::card_19777::RULES.triggers, activated: authored::card_19777::RULES.activated, enters: authored::card_19777::RULES.enters, entry: authored::card_19777::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 3 }, rules: &authored::card_19777::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kragma Warcaller", oracle_id: Some("da04b438-aa49-4736-b0ed-131bbe70b566"), mana_cost: "{3}{B}{R}", type_line: "Creature — Minotaur Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19778::RULES.keywords, deck_limit: authored::card_19778::RULES.deck_limit }, effect: authored::card_19778::RULES.checked_effect(), triggers: authored::card_19778::RULES.triggers, activated: authored::card_19778::RULES.activated, enters: authored::card_19778::RULES.enters, entry: authored::card_19778::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 3 }, rules: &authored::card_19778::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Labyrinth Champion", oracle_id: Some("e1a22f41-0543-4e85-8fb8-93c018b461aa"), mana_cost: "{3}{R}", type_line: "Creature — Human Warrior", oracle_keywords: &["Heroic"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19779::RULES.keywords, deck_limit: authored::card_19779::RULES.deck_limit }, effect: authored::card_19779::RULES.checked_effect(), triggers: authored::card_19779::RULES.triggers, activated: authored::card_19779::RULES.activated, enters: authored::card_19779::RULES.enters, entry: authored::card_19779::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_19779::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Leafcrown Dryad", oracle_id: Some("01914751-af8e-4aea-a254-6fa4f9fd3457"), mana_cost: "{1}{G}", type_line: "Enchantment Creature — Nymph Dryad", oracle_keywords: &["Reach", "Bestow"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19780::RULES.keywords, deck_limit: authored::card_19780::RULES.deck_limit }, effect: authored::card_19780::RULES.checked_effect(), triggers: authored::card_19780::RULES.triggers, activated: authored::card_19780::RULES.activated, enters: authored::card_19780::RULES.enters, entry: authored::card_19780::RULES.entry, kind: 33, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_19780::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Leafcrown Dryad", oracle_id: Some("01914751-af8e-4aea-a254-6fa4f9fd3457"), mana_cost: "{1}{G}", type_line: "Enchantment — Aura", oracle_keywords: &["Reach", "Bestow"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19781::RULES.keywords, deck_limit: authored::card_19781::RULES.deck_limit }, effect: authored::card_19781::RULES.checked_effect(), triggers: authored::card_19781::RULES.triggers, activated: authored::card_19781::RULES.activated, enters: authored::card_19781::RULES.enters, entry: authored::card_19781::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_19781::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Master of Waves", oracle_id: Some("07d40173-53e7-4328-a3b0-6214d93855b6"), mana_cost: "{3}{U}", type_line: "Creature — Merfolk Wizard", oracle_keywords: &["Protection"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19782::RULES.keywords, deck_limit: authored::card_19782::RULES.deck_limit }, effect: authored::card_19782::RULES.checked_effect(), triggers: authored::card_19782::RULES.triggers, activated: authored::card_19782::RULES.activated, enters: authored::card_19782::RULES.enters, entry: authored::card_19782::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_19782::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Medomai the Ageless", oracle_id: Some("b6b91ea7-a22c-4835-8c62-3360b0fd3a8b"), mana_cost: "{4}{W}{U}", type_line: "Legendary Creature — Sphinx", oracle_keywords: &["Flying"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_19783::RULES.keywords, deck_limit: authored::card_19783::RULES.deck_limit }, effect: authored::card_19783::RULES.checked_effect(), triggers: authored::card_19783::RULES.triggers, activated: authored::card_19783::RULES.activated, enters: authored::card_19783::RULES.enters, entry: authored::card_19783::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_19783::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Meletis Charlatan", oracle_id: Some("11dfe74c-bc8e-4d58-b526-41ea5b409135"), mana_cost: "{2}{U}", type_line: "Creature — Human Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19784::RULES.keywords, deck_limit: authored::card_19784::RULES.deck_limit }, effect: authored::card_19784::RULES.checked_effect(), triggers: authored::card_19784::RULES.triggers, activated: authored::card_19784::RULES.activated, enters: authored::card_19784::RULES.enters, entry: authored::card_19784::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_19784::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mistcutter Hydra", oracle_id: Some("30b5b764-478a-46fa-8f95-a1f515925a2d"), mana_cost: "{X}{G}", type_line: "Creature — Hydra", oracle_keywords: &["Protection", "Haste"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19785::RULES.keywords, deck_limit: authored::card_19785::RULES.deck_limit }, effect: authored::card_19785::RULES.checked_effect(), triggers: authored::card_19785::RULES.triggers, activated: authored::card_19785::RULES.activated, enters: authored::card_19785::RULES.enters, entry: authored::card_19785::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_19785::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mogis's Marauder", oracle_id: Some("7a8bfc6b-0a24-42ad-a2c5-ac8d29d4c1b9"), mana_cost: "{2}{B}", type_line: "Creature — Human Berserker", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19786::RULES.keywords, deck_limit: authored::card_19786::RULES.deck_limit }, effect: authored::card_19786::RULES.checked_effect(), triggers: authored::card_19786::RULES.triggers, activated: authored::card_19786::RULES.activated, enters: authored::card_19786::RULES.enters, entry: authored::card_19786::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_19786::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nemesis of Mortals", oracle_id: Some("599fc217-e0a3-45ee-b9aa-cd7f181dcdf3"), mana_cost: "{4}{G}{G}", type_line: "Creature — Snake", oracle_keywords: &["Monstrosity"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19787::RULES.keywords, deck_limit: authored::card_19787::RULES.deck_limit }, effect: authored::card_19787::RULES.checked_effect(), triggers: authored::card_19787::RULES.triggers, activated: authored::card_19787::RULES.activated, enters: authored::card_19787::RULES.enters, entry: authored::card_19787::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 4 }, rules: &authored::card_19787::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nessian Asp", oracle_id: Some("8b46e077-f667-432f-ab5b-8256a7378311"), mana_cost: "{4}{G}", type_line: "Creature — Snake", oracle_keywords: &["Reach", "Monstrosity"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19788::RULES.keywords, deck_limit: authored::card_19788::RULES.deck_limit }, effect: authored::card_19788::RULES.checked_effect(), triggers: authored::card_19788::RULES.triggers, activated: authored::card_19788::RULES.activated, enters: authored::card_19788::RULES.enters, entry: authored::card_19788::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_19788::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nighthowler", oracle_id: Some("57b3f7fc-1812-4134-a645-6cef48a8aa71"), mana_cost: "{1}{B}{B}", type_line: "Enchantment Creature — Horror", oracle_keywords: &["Bestow"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19789::RULES.keywords, deck_limit: authored::card_19789::RULES.deck_limit }, effect: authored::card_19789::RULES.checked_effect(), triggers: authored::card_19789::RULES.triggers, activated: authored::card_19789::RULES.activated, enters: authored::card_19789::RULES.enters, entry: authored::card_19789::RULES.entry, kind: 33, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 1 }, rules: &authored::card_19789::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nighthowler", oracle_id: Some("57b3f7fc-1812-4134-a645-6cef48a8aa71"), mana_cost: "{1}{B}{B}", type_line: "Enchantment — Aura", oracle_keywords: &["Bestow"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19790::RULES.keywords, deck_limit: authored::card_19790::RULES.deck_limit }, effect: authored::card_19790::RULES.checked_effect(), triggers: authored::card_19790::RULES.triggers, activated: authored::card_19790::RULES.activated, enters: authored::card_19790::RULES.enters, entry: authored::card_19790::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 1 }, rules: &authored::card_19790::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nimbus Naiad", oracle_id: Some("1b3b14b9-088d-48df-8d21-54ee68989ac0"), mana_cost: "{2}{U}", type_line: "Enchantment Creature — Nymph", oracle_keywords: &["Flying", "Bestow"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19791::RULES.keywords, deck_limit: authored::card_19791::RULES.deck_limit }, effect: authored::card_19791::RULES.checked_effect(), triggers: authored::card_19791::RULES.triggers, activated: authored::card_19791::RULES.activated, enters: authored::card_19791::RULES.enters, entry: authored::card_19791::RULES.entry, kind: 33, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_19791::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nimbus Naiad", oracle_id: Some("1b3b14b9-088d-48df-8d21-54ee68989ac0"), mana_cost: "{2}{U}", type_line: "Enchantment — Aura", oracle_keywords: &["Flying", "Bestow"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19792::RULES.keywords, deck_limit: authored::card_19792::RULES.deck_limit }, effect: authored::card_19792::RULES.checked_effect(), triggers: authored::card_19792::RULES.triggers, activated: authored::card_19792::RULES.activated, enters: authored::card_19792::RULES.enters, entry: authored::card_19792::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_19792::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nykthos, Shrine to Nyx", oracle_id: Some("84dc18f0-8225-4b40-a165-b10321e41769"), mana_cost: "", type_line: "Legendary Land", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_19793::RULES.keywords, deck_limit: authored::card_19793::RULES.deck_limit }, effect: authored::card_19793::RULES.checked_effect(), triggers: authored::card_19793::RULES.triggers, activated: authored::card_19793::RULES.activated, enters: authored::card_19793::RULES.enters, entry: authored::card_19793::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_19793::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nylea's Emissary", oracle_id: Some("ec30e221-ffc8-4867-ba9c-f39712b3aa93"), mana_cost: "{3}{G}", type_line: "Enchantment Creature — Cat", oracle_keywords: &["Trample", "Bestow"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19794::RULES.keywords, deck_limit: authored::card_19794::RULES.deck_limit }, effect: authored::card_19794::RULES.checked_effect(), triggers: authored::card_19794::RULES.triggers, activated: authored::card_19794::RULES.activated, enters: authored::card_19794::RULES.enters, entry: authored::card_19794::RULES.entry, kind: 33, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_19794::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nylea's Emissary", oracle_id: Some("ec30e221-ffc8-4867-ba9c-f39712b3aa93"), mana_cost: "{3}{G}", type_line: "Enchantment — Aura", oracle_keywords: &["Trample", "Bestow"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19795::RULES.keywords, deck_limit: authored::card_19795::RULES.deck_limit }, effect: authored::card_19795::RULES.checked_effect(), triggers: authored::card_19795::RULES.triggers, activated: authored::card_19795::RULES.activated, enters: authored::card_19795::RULES.enters, entry: authored::card_19795::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_19795::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nylea's Presence", oracle_id: Some("93fe5eed-520f-467a-8e27-6f40eaa727e8"), mana_cost: "{1}{G}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19796::RULES.keywords, deck_limit: authored::card_19796::RULES.deck_limit }, effect: authored::card_19796::RULES.checked_effect(), triggers: authored::card_19796::RULES.triggers, activated: authored::card_19796::RULES.activated, enters: authored::card_19796::RULES.enters, entry: authored::card_19796::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_19796::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nylea, God of the Hunt", oracle_id: Some("43674fdf-496f-42dc-8a0a-5c42a7c7d910"), mana_cost: "{3}{G}", type_line: "Legendary Enchantment Creature — God", oracle_keywords: &["Indestructible"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_19797::RULES.keywords, deck_limit: authored::card_19797::RULES.deck_limit }, effect: authored::card_19797::RULES.checked_effect(), triggers: authored::card_19797::RULES.triggers, activated: authored::card_19797::RULES.activated, enters: authored::card_19797::RULES.enters, entry: authored::card_19797::RULES.entry, kind: 33, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_19797::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Observant Alseid", oracle_id: Some("0eb0c9d2-bc5a-4ba3-bd83-57af1da51c3b"), mana_cost: "{2}{W}", type_line: "Enchantment Creature — Nymph", oracle_keywords: &["Vigilance", "Bestow"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19798::RULES.keywords, deck_limit: authored::card_19798::RULES.deck_limit }, effect: authored::card_19798::RULES.checked_effect(), triggers: authored::card_19798::RULES.triggers, activated: authored::card_19798::RULES.activated, enters: authored::card_19798::RULES.enters, entry: authored::card_19798::RULES.entry, kind: 33, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_19798::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Observant Alseid", oracle_id: Some("0eb0c9d2-bc5a-4ba3-bd83-57af1da51c3b"), mana_cost: "{2}{W}", type_line: "Enchantment — Aura", oracle_keywords: &["Vigilance", "Bestow"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19799::RULES.keywords, deck_limit: authored::card_19799::RULES.deck_limit }, effect: authored::card_19799::RULES.checked_effect(), triggers: authored::card_19799::RULES.triggers, activated: authored::card_19799::RULES.activated, enters: authored::card_19799::RULES.enters, entry: authored::card_19799::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_19799::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ordeal of Erebos", oracle_id: Some("e12497ba-2c49-4609-befa-ebba828bedd6"), mana_cost: "{1}{B}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19800::RULES.keywords, deck_limit: authored::card_19800::RULES.deck_limit }, effect: authored::card_19800::RULES.checked_effect(), triggers: authored::card_19800::RULES.triggers, activated: authored::card_19800::RULES.activated, enters: authored::card_19800::RULES.enters, entry: authored::card_19800::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_19800::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ordeal of Heliod", oracle_id: Some("a6861402-4819-4d85-8b60-677471f40d7d"), mana_cost: "{1}{W}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19801::RULES.keywords, deck_limit: authored::card_19801::RULES.deck_limit }, effect: authored::card_19801::RULES.checked_effect(), triggers: authored::card_19801::RULES.triggers, activated: authored::card_19801::RULES.activated, enters: authored::card_19801::RULES.enters, entry: authored::card_19801::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_19801::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ordeal of Purphoros", oracle_id: Some("652d282d-6dec-4043-a531-480f12ba471e"), mana_cost: "{1}{R}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19802::RULES.keywords, deck_limit: authored::card_19802::RULES.deck_limit }, effect: authored::card_19802::RULES.checked_effect(), triggers: authored::card_19802::RULES.triggers, activated: authored::card_19802::RULES.activated, enters: authored::card_19802::RULES.enters, entry: authored::card_19802::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_19802::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ordeal of Thassa", oracle_id: Some("38e7be61-944e-46f2-be76-fde8b0c19905"), mana_cost: "{1}{U}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19803::RULES.keywords, deck_limit: authored::card_19803::RULES.deck_limit }, effect: authored::card_19803::RULES.checked_effect(), triggers: authored::card_19803::RULES.triggers, activated: authored::card_19803::RULES.activated, enters: authored::card_19803::RULES.enters, entry: authored::card_19803::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_19803::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Peak Eruption", oracle_id: Some("f34eb8a9-63af-452b-8957-8587bf4fd956"), mana_cost: "{2}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19804::RULES.keywords, deck_limit: authored::card_19804::RULES.deck_limit }, effect: authored::card_19804::RULES.checked_effect(), triggers: authored::card_19804::RULES.triggers, activated: authored::card_19804::RULES.activated, enters: authored::card_19804::RULES.enters, entry: authored::card_19804::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_19804::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Phalanx Leader", oracle_id: Some("857db7e0-254a-4920-a71d-9bab6555342f"), mana_cost: "{W}{W}", type_line: "Creature — Human Soldier", oracle_keywords: &["Heroic"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19805::RULES.keywords, deck_limit: authored::card_19805::RULES.deck_limit }, effect: authored::card_19805::RULES.checked_effect(), triggers: authored::card_19805::RULES.triggers, activated: authored::card_19805::RULES.activated, enters: authored::card_19805::RULES.enters, entry: authored::card_19805::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_19805::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pharika's Mender", oracle_id: Some("00771a33-7443-43f9-a61e-1737b62b1f81"), mana_cost: "{3}{B}{G}", type_line: "Creature — Gorgon", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19806::RULES.keywords, deck_limit: authored::card_19806::RULES.deck_limit }, effect: authored::card_19806::RULES.checked_effect(), triggers: authored::card_19806::RULES.triggers, activated: authored::card_19806::RULES.activated, enters: authored::card_19806::RULES.enters, entry: authored::card_19806::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 3 }, rules: &authored::card_19806::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Polis Crusher", oracle_id: Some("ffd6f55f-2592-46a5-94da-cb9424783004"), mana_cost: "{2}{R}{G}", type_line: "Creature — Cyclops", oracle_keywords: &["Protection", "Trample", "Monstrosity"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19807::RULES.keywords, deck_limit: authored::card_19807::RULES.deck_limit }, effect: authored::card_19807::RULES.checked_effect(), triggers: authored::card_19807::RULES.triggers, activated: authored::card_19807::RULES.activated, enters: authored::card_19807::RULES.enters, entry: authored::card_19807::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 2 }, rules: &authored::card_19807::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Polukranos, World Eater", oracle_id: Some("ecbf5560-853a-43a9-bf70-ac8d403b0ce8"), mana_cost: "{2}{G}{G}", type_line: "Legendary Creature — Hydra", oracle_keywords: &["Monstrosity"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_19808::RULES.keywords, deck_limit: authored::card_19808::RULES.deck_limit }, effect: authored::card_19808::RULES.checked_effect(), triggers: authored::card_19808::RULES.triggers, activated: authored::card_19808::RULES.activated, enters: authored::card_19808::RULES.enters, entry: authored::card_19808::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 2 }, rules: &authored::card_19808::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Prognostic Sphinx", oracle_id: Some("92c470c9-1373-4f3a-9805-5e9613874793"), mana_cost: "{3}{U}{U}", type_line: "Creature — Sphinx", oracle_keywords: &["Scry", "Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19809::RULES.keywords, deck_limit: authored::card_19809::RULES.deck_limit }, effect: authored::card_19809::RULES.checked_effect(), triggers: authored::card_19809::RULES.triggers, activated: authored::card_19809::RULES.activated, enters: authored::card_19809::RULES.enters, entry: authored::card_19809::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_19809::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Prophet of Kruphix", oracle_id: Some("372351fd-58f7-4cb8-8644-5fbc94ccb145"), mana_cost: "{3}{G}{U}", type_line: "Creature — Human Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19810::RULES.keywords, deck_limit: authored::card_19810::RULES.deck_limit }, effect: authored::card_19810::RULES.checked_effect(), triggers: authored::card_19810::RULES.triggers, activated: authored::card_19810::RULES.activated, enters: authored::card_19810::RULES.enters, entry: authored::card_19810::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_19810::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Prowler's Helm", oracle_id: Some("603ef53f-6191-4229-b85f-adad6f4503ce"), mana_cost: "{2}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19811::RULES.keywords, deck_limit: authored::card_19811::RULES.deck_limit }, effect: authored::card_19811::RULES.checked_effect(), triggers: authored::card_19811::RULES.triggers, activated: authored::card_19811::RULES.activated, enters: authored::card_19811::RULES.enters, entry: authored::card_19811::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_19811::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Psychic Intrusion", oracle_id: Some("fdb10291-b5e0-4da8-a103-8e7ac7f8177b"), mana_cost: "{3}{U}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19812::RULES.keywords, deck_limit: authored::card_19812::RULES.deck_limit }, effect: authored::card_19812::RULES.checked_effect(), triggers: authored::card_19812::RULES.triggers, activated: authored::card_19812::RULES.activated, enters: authored::card_19812::RULES.enters, entry: authored::card_19812::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_19812::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Purphoros's Emissary", oracle_id: Some("d78d7fd6-778b-4030-a776-29ddce83e33f"), mana_cost: "{3}{R}", type_line: "Enchantment Creature — Ox", oracle_keywords: &["Menace", "Bestow"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19813::RULES.keywords, deck_limit: authored::card_19813::RULES.deck_limit }, effect: authored::card_19813::RULES.checked_effect(), triggers: authored::card_19813::RULES.triggers, activated: authored::card_19813::RULES.activated, enters: authored::card_19813::RULES.enters, entry: authored::card_19813::RULES.entry, kind: 33, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_19813::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Purphoros's Emissary", oracle_id: Some("d78d7fd6-778b-4030-a776-29ddce83e33f"), mana_cost: "{3}{R}", type_line: "Enchantment — Aura", oracle_keywords: &["Menace", "Bestow"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19814::RULES.keywords, deck_limit: authored::card_19814::RULES.deck_limit }, effect: authored::card_19814::RULES.checked_effect(), triggers: authored::card_19814::RULES.triggers, activated: authored::card_19814::RULES.activated, enters: authored::card_19814::RULES.enters, entry: authored::card_19814::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_19814::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Purphoros, God of the Forge", oracle_id: Some("4fdbbec2-e921-4b63-958d-f9ba1e417197"), mana_cost: "{3}{R}", type_line: "Legendary Enchantment Creature — God", oracle_keywords: &["Indestructible"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_19815::RULES.keywords, deck_limit: authored::card_19815::RULES.deck_limit }, effect: authored::card_19815::RULES.checked_effect(), triggers: authored::card_19815::RULES.triggers, activated: authored::card_19815::RULES.activated, enters: authored::card_19815::RULES.enters, entry: authored::card_19815::RULES.entry, kind: 33, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_19815::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pyxis of Pandemonium", oracle_id: Some("4b746fe1-4c11-4dfd-bdc9-edd394478861"), mana_cost: "{1}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19816::RULES.keywords, deck_limit: authored::card_19816::RULES.deck_limit }, effect: authored::card_19816::RULES.checked_effect(), triggers: authored::card_19816::RULES.triggers, activated: authored::card_19816::RULES.activated, enters: authored::card_19816::RULES.enters, entry: authored::card_19816::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_19816::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rage of Purphoros", oracle_id: Some("d6667a93-c706-451f-a83d-ffe5b9b9e53e"), mana_cost: "{4}{R}", type_line: "Sorcery", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19817::RULES.keywords, deck_limit: authored::card_19817::RULES.deck_limit }, effect: authored::card_19817::RULES.checked_effect(), triggers: authored::card_19817::RULES.triggers, activated: authored::card_19817::RULES.activated, enters: authored::card_19817::RULES.enters, entry: authored::card_19817::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 4 }, rules: &authored::card_19817::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rageblood Shaman", oracle_id: Some("2608f905-a678-4e40-9e73-cf1c42ec880d"), mana_cost: "{1}{R}{R}", type_line: "Creature — Minotaur Shaman", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19818::RULES.keywords, deck_limit: authored::card_19818::RULES.deck_limit }, effect: authored::card_19818::RULES.checked_effect(), triggers: authored::card_19818::RULES.triggers, activated: authored::card_19818::RULES.activated, enters: authored::card_19818::RULES.enters, entry: authored::card_19818::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 1 }, rules: &authored::card_19818::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Reaper of the Wilds", oracle_id: Some("10494ce1-7a38-44ae-9881-a83e44daaf7b"), mana_cost: "{2}{B}{G}", type_line: "Creature — Gorgon", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19819::RULES.keywords, deck_limit: authored::card_19819::RULES.deck_limit }, effect: authored::card_19819::RULES.checked_effect(), triggers: authored::card_19819::RULES.triggers, activated: authored::card_19819::RULES.activated, enters: authored::card_19819::RULES.enters, entry: authored::card_19819::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 2 }, rules: &authored::card_19819::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rescue from the Underworld", oracle_id: Some("7217ea53-3685-48d6-9df1-58a551f8c979"), mana_cost: "{4}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19820::RULES.keywords, deck_limit: authored::card_19820::RULES.deck_limit }, effect: authored::card_19820::RULES.checked_effect(), triggers: authored::card_19820::RULES.triggers, activated: authored::card_19820::RULES.activated, enters: authored::card_19820::RULES.enters, entry: authored::card_19820::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_19820::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Reverent Hunter", oracle_id: Some("7b4502bc-9ece-4fd2-978d-bcfdb9358475"), mana_cost: "{2}{G}", type_line: "Creature — Human Archer", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19821::RULES.keywords, deck_limit: authored::card_19821::RULES.deck_limit }, effect: authored::card_19821::RULES.checked_effect(), triggers: authored::card_19821::RULES.triggers, activated: authored::card_19821::RULES.activated, enters: authored::card_19821::RULES.enters, entry: authored::card_19821::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_19821::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Satyr Piper", oracle_id: Some("d15eed8e-6c2c-4427-9f72-a46e90c562b9"), mana_cost: "{2}{G}", type_line: "Creature — Satyr Rogue", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19822::RULES.keywords, deck_limit: authored::card_19822::RULES.deck_limit }, effect: authored::card_19822::RULES.checked_effect(), triggers: authored::card_19822::RULES.triggers, activated: authored::card_19822::RULES.activated, enters: authored::card_19822::RULES.enters, entry: authored::card_19822::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_19822::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sea God's Revenge", oracle_id: Some("8ab71a49-ce81-44f7-b940-50e7aba64df9"), mana_cost: "{5}{U}", type_line: "Sorcery", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19823::RULES.keywords, deck_limit: authored::card_19823::RULES.deck_limit }, effect: authored::card_19823::RULES.checked_effect(), triggers: authored::card_19823::RULES.triggers, activated: authored::card_19823::RULES.activated, enters: authored::card_19823::RULES.enters, entry: authored::card_19823::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_19823::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sealock Monster", oracle_id: Some("351c4f85-8792-4710-8cc9-d3e36657f6db"), mana_cost: "{3}{U}{U}", type_line: "Creature — Octopus", oracle_keywords: &["Monstrosity"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19824::RULES.keywords, deck_limit: authored::card_19824::RULES.deck_limit }, effect: authored::card_19824::RULES.checked_effect(), triggers: authored::card_19824::RULES.triggers, activated: authored::card_19824::RULES.activated, enters: authored::card_19824::RULES.enters, entry: authored::card_19824::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_19824::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sentry of the Underworld", oracle_id: Some("fd4d83fa-070c-46bf-a620-041f69acdea9"), mana_cost: "{3}{W}{B}", type_line: "Creature — Griffin Skeleton", oracle_keywords: &["Flying", "Vigilance", "Regenerate"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19825::RULES.keywords, deck_limit: authored::card_19825::RULES.deck_limit }, effect: authored::card_19825::RULES.checked_effect(), triggers: authored::card_19825::RULES.triggers, activated: authored::card_19825::RULES.activated, enters: authored::card_19825::RULES.enters, entry: authored::card_19825::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_19825::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shipbreaker Kraken", oracle_id: Some("dda7a088-61e3-4c47-b9e0-529fc047f77e"), mana_cost: "{4}{U}{U}", type_line: "Creature — Kraken", oracle_keywords: &["Monstrosity"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19826::RULES.keywords, deck_limit: authored::card_19826::RULES.deck_limit }, effect: authored::card_19826::RULES.checked_effect(), triggers: authored::card_19826::RULES.triggers, activated: authored::card_19826::RULES.activated, enters: authored::card_19826::RULES.enters, entry: authored::card_19826::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_19826::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shipwreck Singer", oracle_id: Some("8aae6f84-02ac-4f8f-9721-b12138588b6b"), mana_cost: "{U}{B}", type_line: "Creature — Siren", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19827::RULES.keywords, deck_limit: authored::card_19827::RULES.deck_limit }, effect: authored::card_19827::RULES.checked_effect(), triggers: authored::card_19827::RULES.triggers, activated: authored::card_19827::RULES.activated, enters: authored::card_19827::RULES.enters, entry: authored::card_19827::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_19827::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Soldier of the Pantheon", oracle_id: Some("a97f3131-586b-440f-a646-50d65e12e13f"), mana_cost: "{W}", type_line: "Creature — Human Soldier", oracle_keywords: &["Protection"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19828::RULES.keywords, deck_limit: authored::card_19828::RULES.deck_limit }, effect: authored::card_19828::RULES.checked_effect(), triggers: authored::card_19828::RULES.triggers, activated: authored::card_19828::RULES.activated, enters: authored::card_19828::RULES.enters, entry: authored::card_19828::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_19828::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spear of Heliod", oracle_id: Some("fd66aa66-75a2-41b6-8d57-dc4b9c221ccb"), mana_cost: "{1}{W}{W}", type_line: "Legendary Enchantment Artifact", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_19829::RULES.keywords, deck_limit: authored::card_19829::RULES.deck_limit }, effect: authored::card_19829::RULES.checked_effect(), triggers: authored::card_19829::RULES.triggers, activated: authored::card_19829::RULES.activated, enters: authored::card_19829::RULES.enters, entry: authored::card_19829::RULES.entry, kind: 48, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_19829::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spearpoint Oread", oracle_id: Some("2fa7bb26-18eb-4ff0-8558-f6f3981a84ce"), mana_cost: "{2}{R}", type_line: "Enchantment Creature — Nymph", oracle_keywords: &["First strike", "Bestow"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19830::RULES.keywords, deck_limit: authored::card_19830::RULES.deck_limit }, effect: authored::card_19830::RULES.checked_effect(), triggers: authored::card_19830::RULES.triggers, activated: authored::card_19830::RULES.activated, enters: authored::card_19830::RULES.enters, entry: authored::card_19830::RULES.entry, kind: 33, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_19830::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spearpoint Oread", oracle_id: Some("2fa7bb26-18eb-4ff0-8558-f6f3981a84ce"), mana_cost: "{2}{R}", type_line: "Enchantment — Aura", oracle_keywords: &["First strike", "Bestow"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19831::RULES.keywords, deck_limit: authored::card_19831::RULES.deck_limit }, effect: authored::card_19831::RULES.checked_effect(), triggers: authored::card_19831::RULES.triggers, activated: authored::card_19831::RULES.activated, enters: authored::card_19831::RULES.enters, entry: authored::card_19831::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_19831::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spellheart Chimera", oracle_id: Some("9745fc92-4955-48e3-a6c8-1300891cf078"), mana_cost: "{1}{U}{R}", type_line: "Creature — Chimera", oracle_keywords: &["Flying", "Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19832::RULES.keywords, deck_limit: authored::card_19832::RULES.deck_limit }, effect: authored::card_19832::RULES.checked_effect(), triggers: authored::card_19832::RULES.triggers, activated: authored::card_19832::RULES.activated, enters: authored::card_19832::RULES.enters, entry: authored::card_19832::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_19832::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Steam Augury", oracle_id: Some("0aa556a6-66aa-42f1-ba41-0001e10c20a4"), mana_cost: "{2}{U}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19833::RULES.keywords, deck_limit: authored::card_19833::RULES.deck_limit }, effect: authored::card_19833::RULES.checked_effect(), triggers: authored::card_19833::RULES.triggers, activated: authored::card_19833::RULES.activated, enters: authored::card_19833::RULES.enters, entry: authored::card_19833::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_19833::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stoneshock Giant", oracle_id: Some("dd2c0046-dc31-44f7-8601-7ec77515b926"), mana_cost: "{3}{R}{R}", type_line: "Creature — Giant", oracle_keywords: &["Monstrosity"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19834::RULES.keywords, deck_limit: authored::card_19834::RULES.deck_limit }, effect: authored::card_19834::RULES.checked_effect(), triggers: authored::card_19834::RULES.triggers, activated: authored::card_19834::RULES.activated, enters: authored::card_19834::RULES.enters, entry: authored::card_19834::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_19834::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stormbreath Dragon", oracle_id: Some("7a770865-9383-45aa-883f-21ee649d1ea3"), mana_cost: "{3}{R}{R}", type_line: "Creature — Dragon", oracle_keywords: &["Flying", "Protection", "Haste", "Monstrosity"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19835::RULES.keywords, deck_limit: authored::card_19835::RULES.deck_limit }, effect: authored::card_19835::RULES.checked_effect(), triggers: authored::card_19835::RULES.triggers, activated: authored::card_19835::RULES.activated, enters: authored::card_19835::RULES.enters, entry: authored::card_19835::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_19835::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Swan Song", oracle_id: Some("8ddfc283-c9b4-41a5-af88-cf0068e986cc"), mana_cost: "{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19836::RULES.keywords, deck_limit: authored::card_19836::RULES.deck_limit }, effect: authored::card_19836::RULES.checked_effect(), triggers: authored::card_19836::RULES.triggers, activated: authored::card_19836::RULES.activated, enters: authored::card_19836::RULES.enters, entry: authored::card_19836::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_19836::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sylvan Caryatid", oracle_id: Some("13d4c46b-c2d6-44cc-a252-4a991d471854"), mana_cost: "{1}{G}", type_line: "Creature — Plant", oracle_keywords: &["Hexproof", "Defender"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19837::RULES.keywords, deck_limit: authored::card_19837::RULES.deck_limit }, effect: authored::card_19837::RULES.checked_effect(), triggers: authored::card_19837::RULES.triggers, activated: authored::card_19837::RULES.activated, enters: authored::card_19837::RULES.enters, entry: authored::card_19837::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_19837::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thassa's Emissary", oracle_id: Some("fcb97d06-e0b8-4a13-ab7c-1304ccb7ace2"), mana_cost: "{3}{U}", type_line: "Enchantment Creature — Crab", oracle_keywords: &["Bestow"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19838::RULES.keywords, deck_limit: authored::card_19838::RULES.deck_limit }, effect: authored::card_19838::RULES.checked_effect(), triggers: authored::card_19838::RULES.triggers, activated: authored::card_19838::RULES.activated, enters: authored::card_19838::RULES.enters, entry: authored::card_19838::RULES.entry, kind: 33, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_19838::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thassa's Emissary", oracle_id: Some("fcb97d06-e0b8-4a13-ab7c-1304ccb7ace2"), mana_cost: "{3}{U}", type_line: "Enchantment — Aura", oracle_keywords: &["Bestow"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19839::RULES.keywords, deck_limit: authored::card_19839::RULES.deck_limit }, effect: authored::card_19839::RULES.checked_effect(), triggers: authored::card_19839::RULES.triggers, activated: authored::card_19839::RULES.activated, enters: authored::card_19839::RULES.enters, entry: authored::card_19839::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_19839::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thassa, God of the Sea", oracle_id: Some("69e5df2f-be1f-4608-a90f-3e2f51e2fea4"), mana_cost: "{2}{U}", type_line: "Legendary Enchantment Creature — God", oracle_keywords: &["Indestructible", "Scry"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_19840::RULES.keywords, deck_limit: authored::card_19840::RULES.deck_limit }, effect: authored::card_19840::RULES.checked_effect(), triggers: authored::card_19840::RULES.triggers, activated: authored::card_19840::RULES.activated, enters: authored::card_19840::RULES.enters, entry: authored::card_19840::RULES.entry, kind: 33, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_19840::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thoughtseize", oracle_id: Some("edd8d1e8-be43-4c38-bb3a-83081fbaf0b5"), mana_cost: "{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19841::RULES.keywords, deck_limit: authored::card_19841::RULES.deck_limit }, effect: authored::card_19841::RULES.checked_effect(), triggers: authored::card_19841::RULES.triggers, activated: authored::card_19841::RULES.activated, enters: authored::card_19841::RULES.enters, entry: authored::card_19841::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_19841::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Titan of Eternal Fire", oracle_id: Some("490df8a0-182a-40b8-a36e-f2666fa7c7fa"), mana_cost: "{5}{R}", type_line: "Creature — Giant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19842::RULES.keywords, deck_limit: authored::card_19842::RULES.deck_limit }, effect: authored::card_19842::RULES.checked_effect(), triggers: authored::card_19842::RULES.triggers, activated: authored::card_19842::RULES.activated, enters: authored::card_19842::RULES.enters, entry: authored::card_19842::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 5 }, rules: &authored::card_19842::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tormented Hero", oracle_id: Some("47fbb4f0-565b-4682-9971-0735210c76e5"), mana_cost: "{B}", type_line: "Creature — Human Warrior", oracle_keywords: &["Heroic"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19843::RULES.keywords, deck_limit: authored::card_19843::RULES.deck_limit }, effect: authored::card_19843::RULES.checked_effect(), triggers: authored::card_19843::RULES.triggers, activated: authored::card_19843::RULES.activated, enters: authored::card_19843::RULES.enters, entry: authored::card_19843::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_19843::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Triad of Fates", oracle_id: Some("fd09875f-71a1-41c2-b404-ff58f4d4cb6c"), mana_cost: "{2}{W}{B}", type_line: "Legendary Creature — Human Wizard", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_19844::RULES.keywords, deck_limit: authored::card_19844::RULES.deck_limit }, effect: authored::card_19844::RULES.checked_effect(), triggers: authored::card_19844::RULES.triggers, activated: authored::card_19844::RULES.activated, enters: authored::card_19844::RULES.enters, entry: authored::card_19844::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_19844::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Triton Fortune Hunter", oracle_id: Some("f84637f0-1a04-4fd1-85d9-8e8f5d444800"), mana_cost: "{2}{U}", type_line: "Creature — Merfolk Soldier", oracle_keywords: &["Heroic"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19845::RULES.keywords, deck_limit: authored::card_19845::RULES.deck_limit }, effect: authored::card_19845::RULES.checked_effect(), triggers: authored::card_19845::RULES.triggers, activated: authored::card_19845::RULES.activated, enters: authored::card_19845::RULES.enters, entry: authored::card_19845::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_19845::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Triton Tactics", oracle_id: Some("55b72176-e428-4d2a-a701-237e8c8de22e"), mana_cost: "{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19846::RULES.keywords, deck_limit: authored::card_19846::RULES.deck_limit }, effect: authored::card_19846::RULES.checked_effect(), triggers: authored::card_19846::RULES.triggers, activated: authored::card_19846::RULES.activated, enters: authored::card_19846::RULES.enters, entry: authored::card_19846::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_19846::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tymaret, the Murder King", oracle_id: Some("0a029c61-b1de-427b-a8e8-36f3a23f001b"), mana_cost: "{B}{R}", type_line: "Legendary Creature — Zombie Warrior", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_19847::RULES.keywords, deck_limit: authored::card_19847::RULES.deck_limit }, effect: authored::card_19847::RULES.checked_effect(), triggers: authored::card_19847::RULES.triggers, activated: authored::card_19847::RULES.activated, enters: authored::card_19847::RULES.enters, entry: authored::card_19847::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 0 }, rules: &authored::card_19847::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Underworld Cerberus", oracle_id: Some("a36c2b76-d595-42ba-b8c2-bb8f02639981"), mana_cost: "{3}{B}{R}", type_line: "Creature — Dog", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19848::RULES.keywords, deck_limit: authored::card_19848::RULES.deck_limit }, effect: authored::card_19848::RULES.checked_effect(), triggers: authored::card_19848::RULES.triggers, activated: authored::card_19848::RULES.activated, enters: authored::card_19848::RULES.enters, entry: authored::card_19848::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 3 }, rules: &authored::card_19848::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vanquish the Foul", oracle_id: Some("6990ac82-49d4-412d-9c3d-1e7fb5479313"), mana_cost: "{5}{W}", type_line: "Sorcery", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19849::RULES.keywords, deck_limit: authored::card_19849::RULES.deck_limit }, effect: authored::card_19849::RULES.checked_effect(), triggers: authored::card_19849::RULES.triggers, activated: authored::card_19849::RULES.activated, enters: authored::card_19849::RULES.enters, entry: authored::card_19849::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_19849::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Warriors' Lesson", oracle_id: Some("1d4605c0-47c5-4561-ab53-9cff677330aa"), mana_cost: "{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19850::RULES.keywords, deck_limit: authored::card_19850::RULES.deck_limit }, effect: authored::card_19850::RULES.checked_effect(), triggers: authored::card_19850::RULES.triggers, activated: authored::card_19850::RULES.activated, enters: authored::card_19850::RULES.enters, entry: authored::card_19850::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_19850::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Whip of Erebos", oracle_id: Some("53987a39-c18c-4c13-b1ea-fd1b2a369f9e"), mana_cost: "{2}{B}{B}", type_line: "Legendary Enchantment Artifact", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_19851::RULES.keywords, deck_limit: authored::card_19851::RULES.deck_limit }, effect: authored::card_19851::RULES.checked_effect(), triggers: authored::card_19851::RULES.triggers, activated: authored::card_19851::RULES.activated, enters: authored::card_19851::RULES.enters, entry: authored::card_19851::RULES.entry, kind: 48, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 2 }, rules: &authored::card_19851::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Witches' Eye", oracle_id: Some("c8d479b8-b96c-4382-97d3-68d85cf371ba"), mana_cost: "{1}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip", "Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19852::RULES.keywords, deck_limit: authored::card_19852::RULES.deck_limit }, effect: authored::card_19852::RULES.checked_effect(), triggers: authored::card_19852::RULES.triggers, activated: authored::card_19852::RULES.activated, enters: authored::card_19852::RULES.enters, entry: authored::card_19852::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_19852::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Xenagos, the Reveler", oracle_id: Some("942a318e-90eb-4f10-bb30-2e10f5cc922a"), mana_cost: "{2}{R}{G}", type_line: "Legendary Planeswalker — Xenagos", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_19853::RULES.keywords, deck_limit: authored::card_19853::RULES.deck_limit }, effect: authored::card_19853::RULES.checked_effect(), triggers: authored::card_19853::RULES.triggers, activated: authored::card_19853::RULES.activated, enters: authored::card_19853::RULES.enters, entry: authored::card_19853::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 2 }, rules: &authored::card_19853::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/ths-cleric", oracle_id: None, mana_cost: "", type_line: "Enchantment Creature — Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19854::RULES.keywords, deck_limit: authored::card_19854::RULES.deck_limit }, effect: authored::card_19854::RULES.checked_effect(), triggers: authored::card_19854::RULES.triggers, activated: authored::card_19854::RULES.activated, enters: authored::card_19854::RULES.enters, entry: authored::card_19854::RULES.entry, kind: 33, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_19854::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/ths-bird", oracle_id: None, mana_cost: "", type_line: "Creature — Bird", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19855::RULES.keywords, deck_limit: authored::card_19855::RULES.deck_limit }, effect: authored::card_19855::RULES.checked_effect(), triggers: authored::card_19855::RULES.triggers, activated: authored::card_19855::RULES.activated, enters: authored::card_19855::RULES.enters, entry: authored::card_19855::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_19855::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/ths-elemental", oracle_id: None, mana_cost: "", type_line: "Creature — Elemental", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19856::RULES.keywords, deck_limit: authored::card_19856::RULES.deck_limit }, effect: authored::card_19856::RULES.checked_effect(), triggers: authored::card_19856::RULES.triggers, activated: authored::card_19856::RULES.activated, enters: authored::card_19856::RULES.enters, entry: authored::card_19856::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_19856::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/ths-harpy", oracle_id: None, mana_cost: "", type_line: "Creature — Harpy", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19857::RULES.keywords, deck_limit: authored::card_19857::RULES.deck_limit }, effect: authored::card_19857::RULES.checked_effect(), triggers: authored::card_19857::RULES.triggers, activated: authored::card_19857::RULES.activated, enters: authored::card_19857::RULES.enters, entry: authored::card_19857::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_19857::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/ths-golem", oracle_id: None, mana_cost: "", type_line: "Enchantment Artifact Creature — Golem", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19858::RULES.keywords, deck_limit: authored::card_19858::RULES.deck_limit }, effect: authored::card_19858::RULES.checked_effect(), triggers: authored::card_19858::RULES.triggers, activated: authored::card_19858::RULES.activated, enters: authored::card_19858::RULES.enters, entry: authored::card_19858::RULES.entry, kind: 49, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_19858::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@emblem/ths-elspeth-sun-s-champion", oracle_id: None, mana_cost: "", type_line: "Emblem — Elspeth", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_19859::RULES.keywords, deck_limit: authored::card_19859::RULES.deck_limit }, effect: authored::card_19859::RULES.checked_effect(), triggers: authored::card_19859::RULES.triggers, activated: authored::card_19859::RULES.activated, enters: authored::card_19859::RULES.enters, entry: authored::card_19859::RULES.entry, kind: 0, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_19859::RULES },
];
}
pub use cards::ENTRIES;
