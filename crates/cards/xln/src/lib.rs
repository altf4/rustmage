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
pub(super) mod card_17202 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/token_jace_illusion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17203 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/token_pirate_menace.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17204 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/token_plant_defender.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17205 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/conqueror_s_galleon_conqueror_s_foothold.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_17206 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/conqueror_s_foothold.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17207 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/dowsing_dagger_lost_vale.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_17208 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/lost_vale.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17209 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/dragonskull_summit.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17210 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/drowned_catacomb.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17211 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/dusk_legion_dreadnought.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17212 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/elaborate_firecannon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17213 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/fell_flagship.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17214 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/glacial_fortress.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17215 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/pillar_of_origins.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17216 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/primal_amulet_primal_wellspring.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_17217 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/primal_wellspring.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17218 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/rootbound_crag.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17219 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/sentinel_totem.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17220 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/shadowed_caravel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17221 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/sleek_schooner.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17222 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/sunpetal_grove.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17223 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/thaumatic_compass_spires_of_orazca.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_17224 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/spires_of_orazca.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17225 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/unclaimed_territory.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17226 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/vanquisher_s_banner.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17227 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/angrath_s_marauders.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17228 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/arguel_s_blood_fast_temple_of_aclazotz.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_17229 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/temple_of_aclazotz.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17230 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/bishop_of_the_bloodstained.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17231 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/bloodcrazed_paladin.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17232 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/bonded_horncrest.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17233 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/boneyard_parley.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17234 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/burning_sun_s_avatar.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17235 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/captain_lannery_storm.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17236 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/captivating_crew.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17237 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/charging_monstrosaur.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17238 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/dark_nourishment.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17239 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/deadeye_tracker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17240 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/deathless_ancient.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17241 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/desperate_castaways.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17242 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/dinosaur_stampede.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17243 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/dire_fleet_ravager.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17244 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/fathom_fleet_captain.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17245 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/grim_captain_s_call.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17246 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/huatli_s_spurring.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17247 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/lightning_rig_crew.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17248 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/lurking_chupacabra.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17249 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/otepec_huntmaster.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17250 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/raiders_wake.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17251 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/rampaging_ferocidon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17252 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/raptor_hatchling.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17253 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/repeating_barrage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17254 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/revel_in_riches.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17255 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/rigging_runner.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17256 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/rowdy_crew.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17257 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/ruin_raider.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17258 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/ruthless_knave.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17259 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/sanctum_seeker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17260 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/star_of_extinction.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17261 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/storm_fleet_arsonist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17262 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/sunbird_s_invocation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17263 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/sword_point_diplomacy.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17264 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/tilonalli_s_skinshifter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17265 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/trove_of_temptation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17266 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/vance_s_blasting_cannons_spitfire_bastion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_17267 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/spitfire_bastion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17268 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/vicious_conquistador.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17269 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/vraska_s_contempt.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17270 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/walk_the_plank.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17271 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/wanted_scoundrels.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17272 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/wily_goblin.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17273 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/admiral_beckett_brass.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17274 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/atzocan_archer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17275 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/belligerent_brontodon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17276 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/carnage_tyrant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17277 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/deadeye_plunderers.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17278 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/deathgorge_scavenger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17279 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/deeproot_champion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17280 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/dire_fleet_captain.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17281 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/drover_of_the_mighty.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17282 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/emergent_growth.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17283 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/emperor_s_vanguard.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17284 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/hostage_taker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17285 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/huatli_dinosaur_knight.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17286 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/huatli_warrior_poet.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17287 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/kumena_s_speaker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17288 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/marauding_looter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17289 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/merfolk_branchwalker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17290 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/old_growth_dryads.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17291 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/raging_swordtooth.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17292 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/ranging_raptors.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17293 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/regisaur_alpha.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17294 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/ripjaw_raptor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17295 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/savage_stomp.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17296 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/shapers_of_nature.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17297 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/shapers_sanctuary.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17298 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/sky_terror.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17299 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/slice_in_twain.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17300 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/snapping_sailback.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17301 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/sun_blessed_mount.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17302 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/thundering_spineback.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17303 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/tishana_voice_of_thunder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17304 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/verdant_rebirth.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17305 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/verdant_sun_s_avatar.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17306 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/vineshaper_mystic.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17307 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/vona_butcher_of_magan.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17308 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/vraska_relic_seeker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17309 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/waker_of_the_wilds.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17310 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/wildgrowth_walker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17311 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/adanto_vanguard.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17312 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/arcane_adaptation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17313 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/ashes_of_the_abhorrent.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17314 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/axis_of_mortality.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17315 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/bellowing_aegisaur.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17316 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/bishop_of_rebirth.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17317 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/bright_reprisal.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17318 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/daring_saboteur.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17319 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/deadeye_quartermaster.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17320 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/deeproot_waters.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17321 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/dreamcaller_siren.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17322 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/duskborne_skymarcher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17323 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/emissary_of_sunrise.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17324 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/entrancing_melody.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17325 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/favorable_winds.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17326 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/fleet_swallower.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17327 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/glorifier_of_dusk.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17328 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/goring_ceratops.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17329 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/grasping_current.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17330 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/herald_of_secret_streams.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17331 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/imperial_aerosaur.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17332 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/imperial_lancer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17333 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/inspiring_cleric.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17334 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/ixalan_s_binding.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17335 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/jace_s_sentinel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17336 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/jace_cunning_castaway.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17337 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/jace_ingenious_mind_mage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17338 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/kinjalli_s_sunwing.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17339 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/kopala_warden_of_waves.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17340 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/legion_s_landing_adanto_the_first_fort.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_17341 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/adanto_the_first_fort.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17342 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/lookout_s_dispersal.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17343 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/mavren_fein_dusk_apostle.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17344 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/navigator_s_ruin.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17345 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/overflowing_insight.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17346 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/perilous_voyage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17347 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/priest_of_the_wakening_sun.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17348 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/rallying_roar.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17349 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/river_sneak.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17350 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/sanguine_sacrament.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17351 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/search_for_azcanta_azcanta_the_sunken_ruin.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_17352 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/azcanta_the_sunken_ruin.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17353 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/sheltering_light.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17354 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/siren_stormtamer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17355 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/siren_s_ruse.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17356 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/spell_swindle.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17357 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/steadfast_armasaur.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17358 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/storm_fleet_aerialist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17359 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/tempest_caller.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17360 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/tocatli_honor_guard.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_17361 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/xln/wakening_sun_s_avatar.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
}
#[rustfmt::skip]
pub static ENTRIES: [CatalogueEntry; 160] = [
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/xln-jace-illusion", oracle_id: None, mana_cost: "", type_line: "Creature — Illusion", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17202::RULES.keywords, deck_limit: authored::card_17202::RULES.deck_limit }, effect: authored::card_17202::RULES.checked_effect(), triggers: authored::card_17202::RULES.triggers, activated: authored::card_17202::RULES.activated, enters: authored::card_17202::RULES.enters, entry: authored::card_17202::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17202::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/xln-pirate-menace", oracle_id: None, mana_cost: "", type_line: "Creature — Pirate", oracle_keywords: &["Menace"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17203::RULES.keywords, deck_limit: authored::card_17203::RULES.deck_limit }, effect: authored::card_17203::RULES.checked_effect(), triggers: authored::card_17203::RULES.triggers, activated: authored::card_17203::RULES.activated, enters: authored::card_17203::RULES.enters, entry: authored::card_17203::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17203::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "@token/xln-plant-defender", oracle_id: None, mana_cost: "", type_line: "Creature — Plant", oracle_keywords: &["Defender"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17204::RULES.keywords, deck_limit: authored::card_17204::RULES.deck_limit }, effect: authored::card_17204::RULES.checked_effect(), triggers: authored::card_17204::RULES.triggers, activated: authored::card_17204::RULES.activated, enters: authored::card_17204::RULES.enters, entry: authored::card_17204::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17204::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Conqueror's Galleon", oracle_id: Some("88b18901-50cd-461c-b1bc-be900210be8e"), mana_cost: "{4}", type_line: "Artifact — Vehicle", oracle_keywords: &["Transform", "Crew"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17205::RULES.keywords, deck_limit: authored::card_17205::RULES.deck_limit }, effect: authored::card_17205::RULES.checked_effect(), triggers: authored::card_17205::RULES.triggers, activated: authored::card_17205::RULES.activated, enters: authored::card_17205::RULES.enters, entry: authored::card_17205::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_17205::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Conqueror's Foothold", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17206::RULES.keywords, deck_limit: authored::card_17206::RULES.deck_limit }, effect: authored::card_17206::RULES.checked_effect(), triggers: authored::card_17206::RULES.triggers, activated: authored::card_17206::RULES.activated, enters: authored::card_17206::RULES.enters, entry: authored::card_17206::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17206::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dowsing Dagger", oracle_id: Some("df34a6ad-ae1c-4470-8c9e-49815bba1973"), mana_cost: "{2}", type_line: "Artifact — Equipment", oracle_keywords: &["Transform", "Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17207::RULES.keywords, deck_limit: authored::card_17207::RULES.deck_limit }, effect: authored::card_17207::RULES.checked_effect(), triggers: authored::card_17207::RULES.triggers, activated: authored::card_17207::RULES.activated, enters: authored::card_17207::RULES.enters, entry: authored::card_17207::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17207::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lost Vale", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17208::RULES.keywords, deck_limit: authored::card_17208::RULES.deck_limit }, effect: authored::card_17208::RULES.checked_effect(), triggers: authored::card_17208::RULES.triggers, activated: authored::card_17208::RULES.activated, enters: authored::card_17208::RULES.enters, entry: authored::card_17208::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17208::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dragonskull Summit", oracle_id: Some("63398c02-6fb1-481d-9d9f-81063532fbc0"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17209::RULES.keywords, deck_limit: authored::card_17209::RULES.deck_limit }, effect: authored::card_17209::RULES.checked_effect(), triggers: authored::card_17209::RULES.triggers, activated: authored::card_17209::RULES.activated, enters: authored::card_17209::RULES.enters, entry: authored::card_17209::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17209::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Drowned Catacomb", oracle_id: Some("819fc966-434e-470f-91e9-a38df974ad17"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17210::RULES.keywords, deck_limit: authored::card_17210::RULES.deck_limit }, effect: authored::card_17210::RULES.checked_effect(), triggers: authored::card_17210::RULES.triggers, activated: authored::card_17210::RULES.activated, enters: authored::card_17210::RULES.enters, entry: authored::card_17210::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17210::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dusk Legion Dreadnought", oracle_id: Some("7278f382-8249-4981-9d87-47cef7dc13dd"), mana_cost: "{5}", type_line: "Artifact — Vehicle", oracle_keywords: &["Vigilance", "Crew"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17211::RULES.keywords, deck_limit: authored::card_17211::RULES.deck_limit }, effect: authored::card_17211::RULES.checked_effect(), triggers: authored::card_17211::RULES.triggers, activated: authored::card_17211::RULES.activated, enters: authored::card_17211::RULES.enters, entry: authored::card_17211::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_17211::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Elaborate Firecannon", oracle_id: Some("6e61ae7b-f2e8-421c-870b-a48c08d07503"), mana_cost: "{2}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17212::RULES.keywords, deck_limit: authored::card_17212::RULES.deck_limit }, effect: authored::card_17212::RULES.checked_effect(), triggers: authored::card_17212::RULES.triggers, activated: authored::card_17212::RULES.activated, enters: authored::card_17212::RULES.enters, entry: authored::card_17212::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17212::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fell Flagship", oracle_id: Some("e5afa88a-8bde-47fe-a890-3759f807360f"), mana_cost: "{3}", type_line: "Artifact — Vehicle", oracle_keywords: &["Crew"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17213::RULES.keywords, deck_limit: authored::card_17213::RULES.deck_limit }, effect: authored::card_17213::RULES.checked_effect(), triggers: authored::card_17213::RULES.triggers, activated: authored::card_17213::RULES.activated, enters: authored::card_17213::RULES.enters, entry: authored::card_17213::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17213::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Glacial Fortress", oracle_id: Some("027dd013-baa7-4111-b3c9-f4d1414e9c45"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17214::RULES.keywords, deck_limit: authored::card_17214::RULES.deck_limit }, effect: authored::card_17214::RULES.checked_effect(), triggers: authored::card_17214::RULES.triggers, activated: authored::card_17214::RULES.activated, enters: authored::card_17214::RULES.enters, entry: authored::card_17214::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17214::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pillar of Origins", oracle_id: Some("9e62f30d-3130-416e-b459-48b5f71f8be9"), mana_cost: "{2}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17215::RULES.keywords, deck_limit: authored::card_17215::RULES.deck_limit }, effect: authored::card_17215::RULES.checked_effect(), triggers: authored::card_17215::RULES.triggers, activated: authored::card_17215::RULES.activated, enters: authored::card_17215::RULES.enters, entry: authored::card_17215::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17215::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Primal Amulet", oracle_id: Some("8e4d0da0-c7d8-4a20-9bfd-02c1331a7a49"), mana_cost: "{4}", type_line: "Artifact", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17216::RULES.keywords, deck_limit: authored::card_17216::RULES.deck_limit }, effect: authored::card_17216::RULES.checked_effect(), triggers: authored::card_17216::RULES.triggers, activated: authored::card_17216::RULES.activated, enters: authored::card_17216::RULES.enters, entry: authored::card_17216::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_17216::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Primal Wellspring", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17217::RULES.keywords, deck_limit: authored::card_17217::RULES.deck_limit }, effect: authored::card_17217::RULES.checked_effect(), triggers: authored::card_17217::RULES.triggers, activated: authored::card_17217::RULES.activated, enters: authored::card_17217::RULES.enters, entry: authored::card_17217::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17217::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rootbound Crag", oracle_id: Some("9516c4c1-d72d-434f-97e1-6a862434a169"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17218::RULES.keywords, deck_limit: authored::card_17218::RULES.deck_limit }, effect: authored::card_17218::RULES.checked_effect(), triggers: authored::card_17218::RULES.triggers, activated: authored::card_17218::RULES.activated, enters: authored::card_17218::RULES.enters, entry: authored::card_17218::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17218::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sentinel Totem", oracle_id: Some("5432bd43-e92c-464b-9ad2-3515f3042799"), mana_cost: "{1}", type_line: "Artifact", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17219::RULES.keywords, deck_limit: authored::card_17219::RULES.deck_limit }, effect: authored::card_17219::RULES.checked_effect(), triggers: authored::card_17219::RULES.triggers, activated: authored::card_17219::RULES.activated, enters: authored::card_17219::RULES.enters, entry: authored::card_17219::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17219::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shadowed Caravel", oracle_id: Some("7986fcb6-bafb-4bbc-9f2f-fd9e2a5fcad1"), mana_cost: "{2}", type_line: "Artifact — Vehicle", oracle_keywords: &["Crew", "Explore"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17220::RULES.keywords, deck_limit: authored::card_17220::RULES.deck_limit }, effect: authored::card_17220::RULES.checked_effect(), triggers: authored::card_17220::RULES.triggers, activated: authored::card_17220::RULES.activated, enters: authored::card_17220::RULES.enters, entry: authored::card_17220::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17220::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sleek Schooner", oracle_id: Some("3284010f-aeb2-493e-9252-3b953a192a94"), mana_cost: "{3}", type_line: "Artifact — Vehicle", oracle_keywords: &["Crew"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17221::RULES.keywords, deck_limit: authored::card_17221::RULES.deck_limit }, effect: authored::card_17221::RULES.checked_effect(), triggers: authored::card_17221::RULES.triggers, activated: authored::card_17221::RULES.activated, enters: authored::card_17221::RULES.enters, entry: authored::card_17221::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17221::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sunpetal Grove", oracle_id: Some("402ec768-76fb-474e-ae74-babc90d833c4"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17222::RULES.keywords, deck_limit: authored::card_17222::RULES.deck_limit }, effect: authored::card_17222::RULES.checked_effect(), triggers: authored::card_17222::RULES.triggers, activated: authored::card_17222::RULES.activated, enters: authored::card_17222::RULES.enters, entry: authored::card_17222::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17222::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thaumatic Compass", oracle_id: Some("f9085e55-2833-41b7-9100-a35dc04dee93"), mana_cost: "{2}", type_line: "Artifact", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17223::RULES.keywords, deck_limit: authored::card_17223::RULES.deck_limit }, effect: authored::card_17223::RULES.checked_effect(), triggers: authored::card_17223::RULES.triggers, activated: authored::card_17223::RULES.activated, enters: authored::card_17223::RULES.enters, entry: authored::card_17223::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17223::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spires of Orazca", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17224::RULES.keywords, deck_limit: authored::card_17224::RULES.deck_limit }, effect: authored::card_17224::RULES.checked_effect(), triggers: authored::card_17224::RULES.triggers, activated: authored::card_17224::RULES.activated, enters: authored::card_17224::RULES.enters, entry: authored::card_17224::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17224::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Unclaimed Territory", oracle_id: Some("584b15f2-6ae9-413a-8b8d-9244dbea4878"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17225::RULES.keywords, deck_limit: authored::card_17225::RULES.deck_limit }, effect: authored::card_17225::RULES.checked_effect(), triggers: authored::card_17225::RULES.triggers, activated: authored::card_17225::RULES.activated, enters: authored::card_17225::RULES.enters, entry: authored::card_17225::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17225::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vanquisher's Banner", oracle_id: Some("8cf38025-5821-45a0-9483-266353b7e82d"), mana_cost: "{5}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17226::RULES.keywords, deck_limit: authored::card_17226::RULES.deck_limit }, effect: authored::card_17226::RULES.checked_effect(), triggers: authored::card_17226::RULES.triggers, activated: authored::card_17226::RULES.activated, enters: authored::card_17226::RULES.enters, entry: authored::card_17226::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_17226::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Angrath's Marauders", oracle_id: Some("2d4976d4-649c-4d42-ac5a-ada4b46a480c"), mana_cost: "{5}{R}{R}", type_line: "Creature — Human Pirate", oracle_keywords: &["Double"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17227::RULES.keywords, deck_limit: authored::card_17227::RULES.deck_limit }, effect: authored::card_17227::RULES.checked_effect(), triggers: authored::card_17227::RULES.triggers, activated: authored::card_17227::RULES.activated, enters: authored::card_17227::RULES.enters, entry: authored::card_17227::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 5 }, rules: &authored::card_17227::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Arguel's Blood Fast", oracle_id: Some("be2a4bc4-8af6-48c5-9421-32d26272e71a"), mana_cost: "{1}{B}", type_line: "Legendary Enchantment", oracle_keywords: &["Transform"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17228::RULES.keywords, deck_limit: authored::card_17228::RULES.deck_limit }, effect: authored::card_17228::RULES.checked_effect(), triggers: authored::card_17228::RULES.triggers, activated: authored::card_17228::RULES.activated, enters: authored::card_17228::RULES.enters, entry: authored::card_17228::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_17228::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Temple of Aclazotz", oracle_id: None, mana_cost: "", type_line: "Legendary Land", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17229::RULES.keywords, deck_limit: authored::card_17229::RULES.deck_limit }, effect: authored::card_17229::RULES.checked_effect(), triggers: authored::card_17229::RULES.triggers, activated: authored::card_17229::RULES.activated, enters: authored::card_17229::RULES.enters, entry: authored::card_17229::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17229::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bishop of the Bloodstained", oracle_id: Some("e9398f3b-c457-4fff-9b09-377c612b6a48"), mana_cost: "{3}{B}{B}", type_line: "Creature — Vampire Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17230::RULES.keywords, deck_limit: authored::card_17230::RULES.deck_limit }, effect: authored::card_17230::RULES.checked_effect(), triggers: authored::card_17230::RULES.triggers, activated: authored::card_17230::RULES.activated, enters: authored::card_17230::RULES.enters, entry: authored::card_17230::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 3 }, rules: &authored::card_17230::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bloodcrazed Paladin", oracle_id: Some("7e7ec48c-e31d-4ddf-a128-1969951dacf9"), mana_cost: "{1}{B}", type_line: "Creature — Vampire Knight", oracle_keywords: &["Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17231::RULES.keywords, deck_limit: authored::card_17231::RULES.deck_limit }, effect: authored::card_17231::RULES.checked_effect(), triggers: authored::card_17231::RULES.triggers, activated: authored::card_17231::RULES.activated, enters: authored::card_17231::RULES.enters, entry: authored::card_17231::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_17231::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bonded Horncrest", oracle_id: Some("bf71c210-8fef-4eda-a943-8c52cbae6159"), mana_cost: "{3}{R}", type_line: "Creature — Dinosaur", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17232::RULES.keywords, deck_limit: authored::card_17232::RULES.deck_limit }, effect: authored::card_17232::RULES.checked_effect(), triggers: authored::card_17232::RULES.triggers, activated: authored::card_17232::RULES.activated, enters: authored::card_17232::RULES.enters, entry: authored::card_17232::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_17232::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Boneyard Parley", oracle_id: Some("a3d048c8-e8df-4b50-a422-fc94a69f44bb"), mana_cost: "{5}{B}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17233::RULES.keywords, deck_limit: authored::card_17233::RULES.deck_limit }, effect: authored::card_17233::RULES.checked_effect(), triggers: authored::card_17233::RULES.triggers, activated: authored::card_17233::RULES.activated, enters: authored::card_17233::RULES.enters, entry: authored::card_17233::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 5 }, rules: &authored::card_17233::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Burning Sun's Avatar", oracle_id: Some("248d7759-aa73-4430-aa86-d45dc607944b"), mana_cost: "{3}{R}{R}{R}", type_line: "Creature — Dinosaur Avatar", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17234::RULES.keywords, deck_limit: authored::card_17234::RULES.deck_limit }, effect: authored::card_17234::RULES.checked_effect(), triggers: authored::card_17234::RULES.triggers, activated: authored::card_17234::RULES.activated, enters: authored::card_17234::RULES.enters, entry: authored::card_17234::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 3, 0, 0], generic: 3 }, rules: &authored::card_17234::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Captain Lannery Storm", oracle_id: Some("235bf0ba-658c-463f-b112-7478ba27bd7b"), mana_cost: "{2}{R}", type_line: "Legendary Creature — Human Pirate", oracle_keywords: &["Treasure", "Haste"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17235::RULES.keywords, deck_limit: authored::card_17235::RULES.deck_limit }, effect: authored::card_17235::RULES.checked_effect(), triggers: authored::card_17235::RULES.triggers, activated: authored::card_17235::RULES.activated, enters: authored::card_17235::RULES.enters, entry: authored::card_17235::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_17235::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Captivating Crew", oracle_id: Some("1049bc06-83de-4ed6-ae38-f259e5038a95"), mana_cost: "{3}{R}", type_line: "Creature — Human Pirate", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17236::RULES.keywords, deck_limit: authored::card_17236::RULES.deck_limit }, effect: authored::card_17236::RULES.checked_effect(), triggers: authored::card_17236::RULES.triggers, activated: authored::card_17236::RULES.activated, enters: authored::card_17236::RULES.enters, entry: authored::card_17236::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_17236::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Charging Monstrosaur", oracle_id: Some("21dd60d5-76c8-469e-8c4e-112e377d2d59"), mana_cost: "{4}{R}", type_line: "Creature — Dinosaur", oracle_keywords: &["Haste", "Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17237::RULES.keywords, deck_limit: authored::card_17237::RULES.deck_limit }, effect: authored::card_17237::RULES.checked_effect(), triggers: authored::card_17237::RULES.triggers, activated: authored::card_17237::RULES.activated, enters: authored::card_17237::RULES.enters, entry: authored::card_17237::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 4 }, rules: &authored::card_17237::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dark Nourishment", oracle_id: Some("95650a60-6f1d-4594-8b53-7fd406212207"), mana_cost: "{4}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17238::RULES.keywords, deck_limit: authored::card_17238::RULES.deck_limit }, effect: authored::card_17238::RULES.checked_effect(), triggers: authored::card_17238::RULES.triggers, activated: authored::card_17238::RULES.activated, enters: authored::card_17238::RULES.enters, entry: authored::card_17238::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_17238::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deadeye Tracker", oracle_id: Some("26184baf-5d48-4919-8df2-c98ac460b78f"), mana_cost: "{B}", type_line: "Creature — Human Pirate", oracle_keywords: &["Explore"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17239::RULES.keywords, deck_limit: authored::card_17239::RULES.deck_limit }, effect: authored::card_17239::RULES.checked_effect(), triggers: authored::card_17239::RULES.triggers, activated: authored::card_17239::RULES.activated, enters: authored::card_17239::RULES.enters, entry: authored::card_17239::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_17239::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deathless Ancient", oracle_id: Some("990dde55-8ee3-41ad-874b-60864ec28ff4"), mana_cost: "{4}{B}{B}", type_line: "Creature — Vampire Knight", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17240::RULES.keywords, deck_limit: authored::card_17240::RULES.deck_limit }, effect: authored::card_17240::RULES.checked_effect(), triggers: authored::card_17240::RULES.triggers, activated: authored::card_17240::RULES.activated, enters: authored::card_17240::RULES.enters, entry: authored::card_17240::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 4 }, rules: &authored::card_17240::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Desperate Castaways", oracle_id: Some("0432e07d-baf6-4c20-8646-08338c7dc950"), mana_cost: "{1}{B}", type_line: "Creature — Human Pirate", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17241::RULES.keywords, deck_limit: authored::card_17241::RULES.deck_limit }, effect: authored::card_17241::RULES.checked_effect(), triggers: authored::card_17241::RULES.triggers, activated: authored::card_17241::RULES.activated, enters: authored::card_17241::RULES.enters, entry: authored::card_17241::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_17241::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dinosaur Stampede", oracle_id: Some("3d6af1ee-16d2-4b82-8d9f-6d956603a746"), mana_cost: "{2}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17242::RULES.keywords, deck_limit: authored::card_17242::RULES.deck_limit }, effect: authored::card_17242::RULES.checked_effect(), triggers: authored::card_17242::RULES.triggers, activated: authored::card_17242::RULES.activated, enters: authored::card_17242::RULES.enters, entry: authored::card_17242::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_17242::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dire Fleet Ravager", oracle_id: Some("b83080af-9616-4dc3-bc47-6ef84b9ccc1b"), mana_cost: "{3}{B}{B}", type_line: "Creature — Orc Pirate Wizard", oracle_keywords: &["Menace", "Deathtouch"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17243::RULES.keywords, deck_limit: authored::card_17243::RULES.deck_limit }, effect: authored::card_17243::RULES.checked_effect(), triggers: authored::card_17243::RULES.triggers, activated: authored::card_17243::RULES.activated, enters: authored::card_17243::RULES.enters, entry: authored::card_17243::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 3 }, rules: &authored::card_17243::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fathom Fleet Captain", oracle_id: Some("7bcf3090-95c6-4384-a857-9fe571e6da85"), mana_cost: "{1}{B}", type_line: "Creature — Human Pirate", oracle_keywords: &["Menace"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17244::RULES.keywords, deck_limit: authored::card_17244::RULES.deck_limit }, effect: authored::card_17244::RULES.checked_effect(), triggers: authored::card_17244::RULES.triggers, activated: authored::card_17244::RULES.activated, enters: authored::card_17244::RULES.enters, entry: authored::card_17244::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_17244::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Grim Captain's Call", oracle_id: Some("94d3de8c-c8a2-4775-9096-d518f227f09a"), mana_cost: "{2}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17245::RULES.keywords, deck_limit: authored::card_17245::RULES.deck_limit }, effect: authored::card_17245::RULES.checked_effect(), triggers: authored::card_17245::RULES.triggers, activated: authored::card_17245::RULES.activated, enters: authored::card_17245::RULES.enters, entry: authored::card_17245::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_17245::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Huatli's Spurring", oracle_id: Some("8bba7c7d-6110-4d7f-8b28-3c5b9d3448df"), mana_cost: "{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17246::RULES.keywords, deck_limit: authored::card_17246::RULES.deck_limit }, effect: authored::card_17246::RULES.checked_effect(), triggers: authored::card_17246::RULES.triggers, activated: authored::card_17246::RULES.activated, enters: authored::card_17246::RULES.enters, entry: authored::card_17246::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_17246::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lightning-Rig Crew", oracle_id: Some("8e0f93d7-7208-4902-bd92-e7bf66d35fef"), mana_cost: "{2}{R}", type_line: "Creature — Goblin Pirate", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17247::RULES.keywords, deck_limit: authored::card_17247::RULES.deck_limit }, effect: authored::card_17247::RULES.checked_effect(), triggers: authored::card_17247::RULES.triggers, activated: authored::card_17247::RULES.activated, enters: authored::card_17247::RULES.enters, entry: authored::card_17247::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_17247::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lurking Chupacabra", oracle_id: Some("178e73f9-fc6e-4425-870e-45f96644010a"), mana_cost: "{3}{B}", type_line: "Creature — Beast Horror", oracle_keywords: &["Explore"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17248::RULES.keywords, deck_limit: authored::card_17248::RULES.deck_limit }, effect: authored::card_17248::RULES.checked_effect(), triggers: authored::card_17248::RULES.triggers, activated: authored::card_17248::RULES.activated, enters: authored::card_17248::RULES.enters, entry: authored::card_17248::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_17248::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Otepec Huntmaster", oracle_id: Some("41623eab-38b5-4058-8de2-e6b8706de7a2"), mana_cost: "{1}{R}", type_line: "Creature — Human Shaman", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17249::RULES.keywords, deck_limit: authored::card_17249::RULES.deck_limit }, effect: authored::card_17249::RULES.checked_effect(), triggers: authored::card_17249::RULES.triggers, activated: authored::card_17249::RULES.activated, enters: authored::card_17249::RULES.enters, entry: authored::card_17249::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_17249::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Raiders' Wake", oracle_id: Some("d5fd3060-358c-4a5b-aee9-1afcf6c506ba"), mana_cost: "{3}{B}", type_line: "Enchantment", oracle_keywords: &["Raid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17250::RULES.keywords, deck_limit: authored::card_17250::RULES.deck_limit }, effect: authored::card_17250::RULES.checked_effect(), triggers: authored::card_17250::RULES.triggers, activated: authored::card_17250::RULES.activated, enters: authored::card_17250::RULES.enters, entry: authored::card_17250::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_17250::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rampaging Ferocidon", oracle_id: Some("3e5ca524-8dd1-4f7f-a467-5210d768b8a1"), mana_cost: "{2}{R}", type_line: "Creature — Dinosaur", oracle_keywords: &["Menace"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17251::RULES.keywords, deck_limit: authored::card_17251::RULES.deck_limit }, effect: authored::card_17251::RULES.checked_effect(), triggers: authored::card_17251::RULES.triggers, activated: authored::card_17251::RULES.activated, enters: authored::card_17251::RULES.enters, entry: authored::card_17251::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_17251::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Raptor Hatchling", oracle_id: Some("91638137-06ba-4b21-b088-28d2b4d1d8da"), mana_cost: "{1}{R}", type_line: "Creature — Dinosaur", oracle_keywords: &["Enrage"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17252::RULES.keywords, deck_limit: authored::card_17252::RULES.deck_limit }, effect: authored::card_17252::RULES.checked_effect(), triggers: authored::card_17252::RULES.triggers, activated: authored::card_17252::RULES.activated, enters: authored::card_17252::RULES.enters, entry: authored::card_17252::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_17252::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Repeating Barrage", oracle_id: Some("a08c599e-ee75-4d2b-ae9b-0987c233dd17"), mana_cost: "{1}{R}{R}", type_line: "Sorcery", oracle_keywords: &["Raid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17253::RULES.keywords, deck_limit: authored::card_17253::RULES.deck_limit }, effect: authored::card_17253::RULES.checked_effect(), triggers: authored::card_17253::RULES.triggers, activated: authored::card_17253::RULES.activated, enters: authored::card_17253::RULES.enters, entry: authored::card_17253::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 1 }, rules: &authored::card_17253::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Revel in Riches", oracle_id: Some("cc3fcd26-c088-4335-9a35-0e11019e3d5b"), mana_cost: "{4}{B}", type_line: "Enchantment", oracle_keywords: &["Treasure"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17254::RULES.keywords, deck_limit: authored::card_17254::RULES.deck_limit }, effect: authored::card_17254::RULES.checked_effect(), triggers: authored::card_17254::RULES.triggers, activated: authored::card_17254::RULES.activated, enters: authored::card_17254::RULES.enters, entry: authored::card_17254::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_17254::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rigging Runner", oracle_id: Some("72b600e3-d671-4279-8ca6-9a3d6e774b53"), mana_cost: "{R}", type_line: "Creature — Goblin Pirate", oracle_keywords: &["First strike", "Raid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17255::RULES.keywords, deck_limit: authored::card_17255::RULES.deck_limit }, effect: authored::card_17255::RULES.checked_effect(), triggers: authored::card_17255::RULES.triggers, activated: authored::card_17255::RULES.activated, enters: authored::card_17255::RULES.enters, entry: authored::card_17255::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_17255::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rowdy Crew", oracle_id: Some("3d1d30e1-8934-4451-9b32-c6db2167fc2e"), mana_cost: "{2}{R}{R}", type_line: "Creature — Human Pirate", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17256::RULES.keywords, deck_limit: authored::card_17256::RULES.deck_limit }, effect: authored::card_17256::RULES.checked_effect(), triggers: authored::card_17256::RULES.triggers, activated: authored::card_17256::RULES.activated, enters: authored::card_17256::RULES.enters, entry: authored::card_17256::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 2 }, rules: &authored::card_17256::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ruin Raider", oracle_id: Some("d6a837d0-d4f9-45ed-bbd7-5e37a9ca3b56"), mana_cost: "{2}{B}", type_line: "Creature — Orc Pirate", oracle_keywords: &["Raid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17257::RULES.keywords, deck_limit: authored::card_17257::RULES.deck_limit }, effect: authored::card_17257::RULES.checked_effect(), triggers: authored::card_17257::RULES.triggers, activated: authored::card_17257::RULES.activated, enters: authored::card_17257::RULES.enters, entry: authored::card_17257::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_17257::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ruthless Knave", oracle_id: Some("00225c40-27ff-410f-a591-5c788c6a2bd6"), mana_cost: "{2}{B}", type_line: "Creature — Orc Pirate", oracle_keywords: &["Treasure"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17258::RULES.keywords, deck_limit: authored::card_17258::RULES.deck_limit }, effect: authored::card_17258::RULES.checked_effect(), triggers: authored::card_17258::RULES.triggers, activated: authored::card_17258::RULES.activated, enters: authored::card_17258::RULES.enters, entry: authored::card_17258::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_17258::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sanctum Seeker", oracle_id: Some("afb71560-0fc9-4ea5-9d52-d93c17d72519"), mana_cost: "{2}{B}{B}", type_line: "Creature — Vampire Knight", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17259::RULES.keywords, deck_limit: authored::card_17259::RULES.deck_limit }, effect: authored::card_17259::RULES.checked_effect(), triggers: authored::card_17259::RULES.triggers, activated: authored::card_17259::RULES.activated, enters: authored::card_17259::RULES.enters, entry: authored::card_17259::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 2 }, rules: &authored::card_17259::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Star of Extinction", oracle_id: Some("48220e6c-5752-46e0-9b7f-f0eef274d929"), mana_cost: "{5}{R}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17260::RULES.keywords, deck_limit: authored::card_17260::RULES.deck_limit }, effect: authored::card_17260::RULES.checked_effect(), triggers: authored::card_17260::RULES.triggers, activated: authored::card_17260::RULES.activated, enters: authored::card_17260::RULES.enters, entry: authored::card_17260::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 5 }, rules: &authored::card_17260::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Storm Fleet Arsonist", oracle_id: Some("36081fbb-413f-4924-a536-82add34e38be"), mana_cost: "{4}{R}", type_line: "Creature — Orc Pirate", oracle_keywords: &["Raid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17261::RULES.keywords, deck_limit: authored::card_17261::RULES.deck_limit }, effect: authored::card_17261::RULES.checked_effect(), triggers: authored::card_17261::RULES.triggers, activated: authored::card_17261::RULES.activated, enters: authored::card_17261::RULES.enters, entry: authored::card_17261::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 4 }, rules: &authored::card_17261::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sunbird's Invocation", oracle_id: Some("10d482fd-e034-4187-b148-51fe15885360"), mana_cost: "{5}{R}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17262::RULES.keywords, deck_limit: authored::card_17262::RULES.deck_limit }, effect: authored::card_17262::RULES.checked_effect(), triggers: authored::card_17262::RULES.triggers, activated: authored::card_17262::RULES.activated, enters: authored::card_17262::RULES.enters, entry: authored::card_17262::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 5 }, rules: &authored::card_17262::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sword-Point Diplomacy", oracle_id: Some("ac5585ce-2959-4eaf-af56-5dca8cdfb2d6"), mana_cost: "{2}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17263::RULES.keywords, deck_limit: authored::card_17263::RULES.deck_limit }, effect: authored::card_17263::RULES.checked_effect(), triggers: authored::card_17263::RULES.triggers, activated: authored::card_17263::RULES.activated, enters: authored::card_17263::RULES.enters, entry: authored::card_17263::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_17263::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tilonalli's Skinshifter", oracle_id: Some("23df9146-9fce-4769-b017-87aa36c79300"), mana_cost: "{2}{R}", type_line: "Creature — Human Shaman", oracle_keywords: &["Haste"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17264::RULES.keywords, deck_limit: authored::card_17264::RULES.deck_limit }, effect: authored::card_17264::RULES.checked_effect(), triggers: authored::card_17264::RULES.triggers, activated: authored::card_17264::RULES.activated, enters: authored::card_17264::RULES.enters, entry: authored::card_17264::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_17264::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Trove of Temptation", oracle_id: Some("f624c0f1-1c09-4b7a-b140-11329f27e3c7"), mana_cost: "{3}{R}", type_line: "Enchantment", oracle_keywords: &["Treasure"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17265::RULES.keywords, deck_limit: authored::card_17265::RULES.deck_limit }, effect: authored::card_17265::RULES.checked_effect(), triggers: authored::card_17265::RULES.triggers, activated: authored::card_17265::RULES.activated, enters: authored::card_17265::RULES.enters, entry: authored::card_17265::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_17265::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vance's Blasting Cannons", oracle_id: Some("5e7eca9c-a7b8-4b7b-a0a0-e8937530145a"), mana_cost: "{3}{R}", type_line: "Legendary Enchantment", oracle_keywords: &["Transform"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17266::RULES.keywords, deck_limit: authored::card_17266::RULES.deck_limit }, effect: authored::card_17266::RULES.checked_effect(), triggers: authored::card_17266::RULES.triggers, activated: authored::card_17266::RULES.activated, enters: authored::card_17266::RULES.enters, entry: authored::card_17266::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_17266::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spitfire Bastion", oracle_id: None, mana_cost: "", type_line: "Legendary Land", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17267::RULES.keywords, deck_limit: authored::card_17267::RULES.deck_limit }, effect: authored::card_17267::RULES.checked_effect(), triggers: authored::card_17267::RULES.triggers, activated: authored::card_17267::RULES.activated, enters: authored::card_17267::RULES.enters, entry: authored::card_17267::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17267::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vicious Conquistador", oracle_id: Some("26b077df-7a05-459a-b5ff-bf27767bb519"), mana_cost: "{B}", type_line: "Creature — Vampire Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17268::RULES.keywords, deck_limit: authored::card_17268::RULES.deck_limit }, effect: authored::card_17268::RULES.checked_effect(), triggers: authored::card_17268::RULES.triggers, activated: authored::card_17268::RULES.activated, enters: authored::card_17268::RULES.enters, entry: authored::card_17268::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_17268::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vraska's Contempt", oracle_id: Some("38ddbe0b-07ef-4cdf-ad6c-cd8b8ba6d206"), mana_cost: "{2}{B}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17269::RULES.keywords, deck_limit: authored::card_17269::RULES.deck_limit }, effect: authored::card_17269::RULES.checked_effect(), triggers: authored::card_17269::RULES.triggers, activated: authored::card_17269::RULES.activated, enters: authored::card_17269::RULES.enters, entry: authored::card_17269::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 2 }, rules: &authored::card_17269::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Walk the Plank", oracle_id: Some("9093e6f1-12bc-4dfb-bc78-6ead0752ad61"), mana_cost: "{B}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17270::RULES.keywords, deck_limit: authored::card_17270::RULES.deck_limit }, effect: authored::card_17270::RULES.checked_effect(), triggers: authored::card_17270::RULES.triggers, activated: authored::card_17270::RULES.activated, enters: authored::card_17270::RULES.enters, entry: authored::card_17270::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 0 }, rules: &authored::card_17270::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wanted Scoundrels", oracle_id: Some("1c63c4ca-5d5a-4ab9-af0d-ed1254b581cc"), mana_cost: "{1}{B}", type_line: "Creature — Human Pirate", oracle_keywords: &["Treasure"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17271::RULES.keywords, deck_limit: authored::card_17271::RULES.deck_limit }, effect: authored::card_17271::RULES.checked_effect(), triggers: authored::card_17271::RULES.triggers, activated: authored::card_17271::RULES.activated, enters: authored::card_17271::RULES.enters, entry: authored::card_17271::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_17271::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wily Goblin", oracle_id: Some("d27ffb4c-3a34-41aa-b464-6b897132c4ea"), mana_cost: "{R}{R}", type_line: "Creature — Goblin Pirate", oracle_keywords: &["Treasure"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17272::RULES.keywords, deck_limit: authored::card_17272::RULES.deck_limit }, effect: authored::card_17272::RULES.checked_effect(), triggers: authored::card_17272::RULES.triggers, activated: authored::card_17272::RULES.activated, enters: authored::card_17272::RULES.enters, entry: authored::card_17272::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 0 }, rules: &authored::card_17272::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Admiral Beckett Brass", oracle_id: Some("43b5e462-d860-473d-828f-6c513fc7768a"), mana_cost: "{1}{U}{B}{R}", type_line: "Legendary Creature — Human Pirate", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17273::RULES.keywords, deck_limit: authored::card_17273::RULES.deck_limit }, effect: authored::card_17273::RULES.checked_effect(), triggers: authored::card_17273::RULES.triggers, activated: authored::card_17273::RULES.activated, enters: authored::card_17273::RULES.enters, entry: authored::card_17273::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 1, 1, 0, 0], generic: 1 }, rules: &authored::card_17273::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Atzocan Archer", oracle_id: Some("aed10a6c-ef93-46a7-a5d7-c9cd2a4fd91a"), mana_cost: "{2}{G}", type_line: "Creature — Human Archer", oracle_keywords: &["Reach", "Fight"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17274::RULES.keywords, deck_limit: authored::card_17274::RULES.deck_limit }, effect: authored::card_17274::RULES.checked_effect(), triggers: authored::card_17274::RULES.triggers, activated: authored::card_17274::RULES.activated, enters: authored::card_17274::RULES.enters, entry: authored::card_17274::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_17274::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Belligerent Brontodon", oracle_id: Some("fa2d8440-a44a-44fe-8624-0e8b4be53f44"), mana_cost: "{5}{G}{W}", type_line: "Creature — Dinosaur", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17275::RULES.keywords, deck_limit: authored::card_17275::RULES.deck_limit }, effect: authored::card_17275::RULES.checked_effect(), triggers: authored::card_17275::RULES.triggers, activated: authored::card_17275::RULES.activated, enters: authored::card_17275::RULES.enters, entry: authored::card_17275::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 1, 0], generic: 5 }, rules: &authored::card_17275::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Carnage Tyrant", oracle_id: Some("8c411f4e-a091-447c-9450-d895b10b4985"), mana_cost: "{4}{G}{G}", type_line: "Creature — Dinosaur", oracle_keywords: &["Hexproof", "Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17276::RULES.keywords, deck_limit: authored::card_17276::RULES.deck_limit }, effect: authored::card_17276::RULES.checked_effect(), triggers: authored::card_17276::RULES.triggers, activated: authored::card_17276::RULES.activated, enters: authored::card_17276::RULES.enters, entry: authored::card_17276::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 4 }, rules: &authored::card_17276::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deadeye Plunderers", oracle_id: Some("597afe7c-a4ba-48d0-9c37-d9affe5ba195"), mana_cost: "{3}{U}{B}", type_line: "Creature — Human Pirate", oracle_keywords: &["Treasure"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17277::RULES.keywords, deck_limit: authored::card_17277::RULES.deck_limit }, effect: authored::card_17277::RULES.checked_effect(), triggers: authored::card_17277::RULES.triggers, activated: authored::card_17277::RULES.activated, enters: authored::card_17277::RULES.enters, entry: authored::card_17277::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_17277::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deathgorge Scavenger", oracle_id: Some("17da3654-7517-473b-89e7-0303f6f030cb"), mana_cost: "{2}{G}", type_line: "Creature — Dinosaur", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17278::RULES.keywords, deck_limit: authored::card_17278::RULES.deck_limit }, effect: authored::card_17278::RULES.checked_effect(), triggers: authored::card_17278::RULES.triggers, activated: authored::card_17278::RULES.activated, enters: authored::card_17278::RULES.enters, entry: authored::card_17278::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_17278::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deeproot Champion", oracle_id: Some("507c2921-7070-482d-8754-dc667e3315bd"), mana_cost: "{1}{G}", type_line: "Creature — Merfolk Shaman", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17279::RULES.keywords, deck_limit: authored::card_17279::RULES.deck_limit }, effect: authored::card_17279::RULES.checked_effect(), triggers: authored::card_17279::RULES.triggers, activated: authored::card_17279::RULES.activated, enters: authored::card_17279::RULES.enters, entry: authored::card_17279::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_17279::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dire Fleet Captain", oracle_id: Some("68f1da0d-1143-457a-b709-1da3c060a45d"), mana_cost: "{B}{R}", type_line: "Creature — Orc Pirate", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17280::RULES.keywords, deck_limit: authored::card_17280::RULES.deck_limit }, effect: authored::card_17280::RULES.checked_effect(), triggers: authored::card_17280::RULES.triggers, activated: authored::card_17280::RULES.activated, enters: authored::card_17280::RULES.enters, entry: authored::card_17280::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 0 }, rules: &authored::card_17280::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Drover of the Mighty", oracle_id: Some("6deba6e8-077b-4602-86af-64db766fbbd9"), mana_cost: "{1}{G}", type_line: "Creature — Human Druid", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17281::RULES.keywords, deck_limit: authored::card_17281::RULES.deck_limit }, effect: authored::card_17281::RULES.checked_effect(), triggers: authored::card_17281::RULES.triggers, activated: authored::card_17281::RULES.activated, enters: authored::card_17281::RULES.enters, entry: authored::card_17281::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_17281::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Emergent Growth", oracle_id: Some("2afd64dd-94b3-4bc6-8411-465b3e07f3c9"), mana_cost: "{3}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17282::RULES.keywords, deck_limit: authored::card_17282::RULES.deck_limit }, effect: authored::card_17282::RULES.checked_effect(), triggers: authored::card_17282::RULES.triggers, activated: authored::card_17282::RULES.activated, enters: authored::card_17282::RULES.enters, entry: authored::card_17282::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_17282::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Emperor's Vanguard", oracle_id: Some("5007425e-a626-46f7-ab7d-777af97ee724"), mana_cost: "{3}{G}", type_line: "Creature — Human Scout", oracle_keywords: &["Explore"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17283::RULES.keywords, deck_limit: authored::card_17283::RULES.deck_limit }, effect: authored::card_17283::RULES.checked_effect(), triggers: authored::card_17283::RULES.triggers, activated: authored::card_17283::RULES.activated, enters: authored::card_17283::RULES.enters, entry: authored::card_17283::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_17283::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hostage Taker", oracle_id: Some("c5c2d209-e3ef-4b0d-85f5-e7402dcf09eb"), mana_cost: "{2}{U}{B}", type_line: "Creature — Human Pirate", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17284::RULES.keywords, deck_limit: authored::card_17284::RULES.deck_limit }, effect: authored::card_17284::RULES.checked_effect(), triggers: authored::card_17284::RULES.triggers, activated: authored::card_17284::RULES.activated, enters: authored::card_17284::RULES.enters, entry: authored::card_17284::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_17284::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Huatli, Dinosaur Knight", oracle_id: Some("04aa210a-235f-4e07-87d1-0d28cdf6888b"), mana_cost: "{4}{R}{W}", type_line: "Legendary Planeswalker — Huatli", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17285::RULES.keywords, deck_limit: authored::card_17285::RULES.deck_limit }, effect: authored::card_17285::RULES.checked_effect(), triggers: authored::card_17285::RULES.triggers, activated: authored::card_17285::RULES.activated, enters: authored::card_17285::RULES.enters, entry: authored::card_17285::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 4 }, rules: &authored::card_17285::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Huatli, Warrior Poet", oracle_id: Some("3ec889bc-f4d7-492a-91c3-d3691eb90eac"), mana_cost: "{3}{R}{W}", type_line: "Legendary Planeswalker — Huatli", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17286::RULES.keywords, deck_limit: authored::card_17286::RULES.deck_limit }, effect: authored::card_17286::RULES.checked_effect(), triggers: authored::card_17286::RULES.triggers, activated: authored::card_17286::RULES.activated, enters: authored::card_17286::RULES.enters, entry: authored::card_17286::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_17286::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kumena's Speaker", oracle_id: Some("68b26aeb-4952-4ca1-9b4a-82bdca16461b"), mana_cost: "{G}", type_line: "Creature — Merfolk Shaman", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17287::RULES.keywords, deck_limit: authored::card_17287::RULES.deck_limit }, effect: authored::card_17287::RULES.checked_effect(), triggers: authored::card_17287::RULES.triggers, activated: authored::card_17287::RULES.activated, enters: authored::card_17287::RULES.enters, entry: authored::card_17287::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_17287::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Marauding Looter", oracle_id: Some("427bf4eb-3dfd-4747-be92-4a4a3d96a228"), mana_cost: "{2}{U}{R}", type_line: "Creature — Human Pirate", oracle_keywords: &["Raid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17288::RULES.keywords, deck_limit: authored::card_17288::RULES.deck_limit }, effect: authored::card_17288::RULES.checked_effect(), triggers: authored::card_17288::RULES.triggers, activated: authored::card_17288::RULES.activated, enters: authored::card_17288::RULES.enters, entry: authored::card_17288::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_17288::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Merfolk Branchwalker", oracle_id: Some("24b5dbe3-578a-4897-8215-e723f00a8f1a"), mana_cost: "{1}{G}", type_line: "Creature — Merfolk Scout", oracle_keywords: &["Explore"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17289::RULES.keywords, deck_limit: authored::card_17289::RULES.deck_limit }, effect: authored::card_17289::RULES.checked_effect(), triggers: authored::card_17289::RULES.triggers, activated: authored::card_17289::RULES.activated, enters: authored::card_17289::RULES.enters, entry: authored::card_17289::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_17289::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Old-Growth Dryads", oracle_id: Some("aa125d1c-ab8f-48ff-a6eb-d8fc2154322c"), mana_cost: "{G}", type_line: "Creature — Dryad", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17290::RULES.keywords, deck_limit: authored::card_17290::RULES.deck_limit }, effect: authored::card_17290::RULES.checked_effect(), triggers: authored::card_17290::RULES.triggers, activated: authored::card_17290::RULES.activated, enters: authored::card_17290::RULES.enters, entry: authored::card_17290::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_17290::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Raging Swordtooth", oracle_id: Some("626709bc-6c29-434f-9e3f-b84bb8a5c431"), mana_cost: "{3}{R}{G}", type_line: "Creature — Dinosaur", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17291::RULES.keywords, deck_limit: authored::card_17291::RULES.deck_limit }, effect: authored::card_17291::RULES.checked_effect(), triggers: authored::card_17291::RULES.triggers, activated: authored::card_17291::RULES.activated, enters: authored::card_17291::RULES.enters, entry: authored::card_17291::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 3 }, rules: &authored::card_17291::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ranging Raptors", oracle_id: Some("2a86b70b-34ca-45df-8aa1-c3fb2da72dc3"), mana_cost: "{2}{G}", type_line: "Creature — Dinosaur", oracle_keywords: &["Enrage"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17292::RULES.keywords, deck_limit: authored::card_17292::RULES.deck_limit }, effect: authored::card_17292::RULES.checked_effect(), triggers: authored::card_17292::RULES.triggers, activated: authored::card_17292::RULES.activated, enters: authored::card_17292::RULES.enters, entry: authored::card_17292::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_17292::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Regisaur Alpha", oracle_id: Some("0673f4e0-66ff-458c-b4ba-eb067e560cce"), mana_cost: "{3}{R}{G}", type_line: "Creature — Dinosaur", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17293::RULES.keywords, deck_limit: authored::card_17293::RULES.deck_limit }, effect: authored::card_17293::RULES.checked_effect(), triggers: authored::card_17293::RULES.triggers, activated: authored::card_17293::RULES.activated, enters: authored::card_17293::RULES.enters, entry: authored::card_17293::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 3 }, rules: &authored::card_17293::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ripjaw Raptor", oracle_id: Some("80bb9ce4-1f3c-42ca-b75f-9a6b2f42073b"), mana_cost: "{2}{G}{G}", type_line: "Creature — Dinosaur", oracle_keywords: &["Enrage"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17294::RULES.keywords, deck_limit: authored::card_17294::RULES.deck_limit }, effect: authored::card_17294::RULES.checked_effect(), triggers: authored::card_17294::RULES.triggers, activated: authored::card_17294::RULES.activated, enters: authored::card_17294::RULES.enters, entry: authored::card_17294::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 2 }, rules: &authored::card_17294::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Savage Stomp", oracle_id: Some("2ecda58d-9aa9-4857-bdc5-b6b7b70a79c0"), mana_cost: "{2}{G}", type_line: "Sorcery", oracle_keywords: &["Fight"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17295::RULES.keywords, deck_limit: authored::card_17295::RULES.deck_limit }, effect: authored::card_17295::RULES.checked_effect(), triggers: authored::card_17295::RULES.triggers, activated: authored::card_17295::RULES.activated, enters: authored::card_17295::RULES.enters, entry: authored::card_17295::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_17295::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shapers of Nature", oracle_id: Some("744f79da-240f-4d14-a98c-e2796645ae88"), mana_cost: "{1}{G}{U}", type_line: "Creature — Merfolk Shaman", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17296::RULES.keywords, deck_limit: authored::card_17296::RULES.deck_limit }, effect: authored::card_17296::RULES.checked_effect(), triggers: authored::card_17296::RULES.triggers, activated: authored::card_17296::RULES.activated, enters: authored::card_17296::RULES.enters, entry: authored::card_17296::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_17296::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shapers' Sanctuary", oracle_id: Some("15bd8fa1-0858-4029-9973-e24c86e45af3"), mana_cost: "{G}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17297::RULES.keywords, deck_limit: authored::card_17297::RULES.deck_limit }, effect: authored::card_17297::RULES.checked_effect(), triggers: authored::card_17297::RULES.triggers, activated: authored::card_17297::RULES.activated, enters: authored::card_17297::RULES.enters, entry: authored::card_17297::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_17297::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sky Terror", oracle_id: Some("5fe2ed67-55a6-4816-910f-0e3c38ea06a6"), mana_cost: "{R}{W}", type_line: "Creature — Dinosaur", oracle_keywords: &["Flying", "Menace"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17298::RULES.keywords, deck_limit: authored::card_17298::RULES.deck_limit }, effect: authored::card_17298::RULES.checked_effect(), triggers: authored::card_17298::RULES.triggers, activated: authored::card_17298::RULES.activated, enters: authored::card_17298::RULES.enters, entry: authored::card_17298::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_17298::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Slice in Twain", oracle_id: Some("a96d0065-b8c1-4843-8752-dce60bf83545"), mana_cost: "{2}{G}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17299::RULES.keywords, deck_limit: authored::card_17299::RULES.deck_limit }, effect: authored::card_17299::RULES.checked_effect(), triggers: authored::card_17299::RULES.triggers, activated: authored::card_17299::RULES.activated, enters: authored::card_17299::RULES.enters, entry: authored::card_17299::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 2 }, rules: &authored::card_17299::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Snapping Sailback", oracle_id: Some("6f7b9ff4-fe79-4d21-9262-47bcd2411259"), mana_cost: "{4}{G}", type_line: "Creature — Dinosaur", oracle_keywords: &["Enrage", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17300::RULES.keywords, deck_limit: authored::card_17300::RULES.deck_limit }, effect: authored::card_17300::RULES.checked_effect(), triggers: authored::card_17300::RULES.triggers, activated: authored::card_17300::RULES.activated, enters: authored::card_17300::RULES.enters, entry: authored::card_17300::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_17300::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sun-Blessed Mount", oracle_id: Some("139b0fd5-8aa7-4b36-ab5d-cbf398381c6d"), mana_cost: "{3}{R}{W}", type_line: "Creature — Dinosaur", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17301::RULES.keywords, deck_limit: authored::card_17301::RULES.deck_limit }, effect: authored::card_17301::RULES.checked_effect(), triggers: authored::card_17301::RULES.triggers, activated: authored::card_17301::RULES.activated, enters: authored::card_17301::RULES.enters, entry: authored::card_17301::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_17301::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thundering Spineback", oracle_id: Some("c9db31d7-00cf-4200-a11f-74cc2d9e843e"), mana_cost: "{5}{G}{G}", type_line: "Creature — Dinosaur", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17302::RULES.keywords, deck_limit: authored::card_17302::RULES.deck_limit }, effect: authored::card_17302::RULES.checked_effect(), triggers: authored::card_17302::RULES.triggers, activated: authored::card_17302::RULES.activated, enters: authored::card_17302::RULES.enters, entry: authored::card_17302::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 5 }, rules: &authored::card_17302::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tishana, Voice of Thunder", oracle_id: Some("479dd04b-0048-446a-9202-a4dc9472e5c3"), mana_cost: "{5}{G}{U}", type_line: "Legendary Creature — Merfolk Shaman", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17303::RULES.keywords, deck_limit: authored::card_17303::RULES.deck_limit }, effect: authored::card_17303::RULES.checked_effect(), triggers: authored::card_17303::RULES.triggers, activated: authored::card_17303::RULES.activated, enters: authored::card_17303::RULES.enters, entry: authored::card_17303::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 5 }, rules: &authored::card_17303::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Verdant Rebirth", oracle_id: Some("c35540ad-9ab1-4be9-b97d-603813394a26"), mana_cost: "{1}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17304::RULES.keywords, deck_limit: authored::card_17304::RULES.deck_limit }, effect: authored::card_17304::RULES.checked_effect(), triggers: authored::card_17304::RULES.triggers, activated: authored::card_17304::RULES.activated, enters: authored::card_17304::RULES.enters, entry: authored::card_17304::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_17304::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Verdant Sun's Avatar", oracle_id: Some("6ee71432-a44d-495e-86ea-d495d891c331"), mana_cost: "{5}{G}{G}", type_line: "Creature — Dinosaur Avatar", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17305::RULES.keywords, deck_limit: authored::card_17305::RULES.deck_limit }, effect: authored::card_17305::RULES.checked_effect(), triggers: authored::card_17305::RULES.triggers, activated: authored::card_17305::RULES.activated, enters: authored::card_17305::RULES.enters, entry: authored::card_17305::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 5 }, rules: &authored::card_17305::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vineshaper Mystic", oracle_id: Some("ca514283-c58b-4108-82b2-3b6b15b467f4"), mana_cost: "{2}{G}", type_line: "Creature — Merfolk Shaman", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17306::RULES.keywords, deck_limit: authored::card_17306::RULES.deck_limit }, effect: authored::card_17306::RULES.checked_effect(), triggers: authored::card_17306::RULES.triggers, activated: authored::card_17306::RULES.activated, enters: authored::card_17306::RULES.enters, entry: authored::card_17306::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_17306::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vona, Butcher of Magan", oracle_id: Some("b1c56e23-eae6-47a1-a1cd-3a2d01621768"), mana_cost: "{3}{W}{B}", type_line: "Legendary Creature — Vampire Knight", oracle_keywords: &["Lifelink", "Vigilance"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17307::RULES.keywords, deck_limit: authored::card_17307::RULES.deck_limit }, effect: authored::card_17307::RULES.checked_effect(), triggers: authored::card_17307::RULES.triggers, activated: authored::card_17307::RULES.activated, enters: authored::card_17307::RULES.enters, entry: authored::card_17307::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_17307::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vraska, Relic Seeker", oracle_id: Some("3c037103-5af0-40a8-bbbe-7f3f5958b6e9"), mana_cost: "{4}{B}{G}", type_line: "Legendary Planeswalker — Vraska", oracle_keywords: &["Treasure"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17308::RULES.keywords, deck_limit: authored::card_17308::RULES.deck_limit }, effect: authored::card_17308::RULES.checked_effect(), triggers: authored::card_17308::RULES.triggers, activated: authored::card_17308::RULES.activated, enters: authored::card_17308::RULES.enters, entry: authored::card_17308::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 4 }, rules: &authored::card_17308::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Waker of the Wilds", oracle_id: Some("ebf6ef9f-97b2-48cf-855e-d68dc7b11de4"), mana_cost: "{2}{G}{G}", type_line: "Creature — Merfolk Shaman", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17309::RULES.keywords, deck_limit: authored::card_17309::RULES.deck_limit }, effect: authored::card_17309::RULES.checked_effect(), triggers: authored::card_17309::RULES.triggers, activated: authored::card_17309::RULES.activated, enters: authored::card_17309::RULES.enters, entry: authored::card_17309::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 2 }, rules: &authored::card_17309::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wildgrowth Walker", oracle_id: Some("d80562c2-cf90-43a4-9721-28da40fdfeed"), mana_cost: "{1}{G}", type_line: "Creature — Elemental", oracle_keywords: &["Explore"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17310::RULES.keywords, deck_limit: authored::card_17310::RULES.deck_limit }, effect: authored::card_17310::RULES.checked_effect(), triggers: authored::card_17310::RULES.triggers, activated: authored::card_17310::RULES.activated, enters: authored::card_17310::RULES.enters, entry: authored::card_17310::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_17310::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Adanto Vanguard", oracle_id: Some("91c380f6-2c41-48b7-9f07-104e8659e397"), mana_cost: "{1}{W}", type_line: "Creature — Vampire Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17311::RULES.keywords, deck_limit: authored::card_17311::RULES.deck_limit }, effect: authored::card_17311::RULES.checked_effect(), triggers: authored::card_17311::RULES.triggers, activated: authored::card_17311::RULES.activated, enters: authored::card_17311::RULES.enters, entry: authored::card_17311::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17311::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Arcane Adaptation", oracle_id: Some("2188c03f-11b6-4651-914a-b4fdd59127e3"), mana_cost: "{2}{U}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17312::RULES.keywords, deck_limit: authored::card_17312::RULES.deck_limit }, effect: authored::card_17312::RULES.checked_effect(), triggers: authored::card_17312::RULES.triggers, activated: authored::card_17312::RULES.activated, enters: authored::card_17312::RULES.enters, entry: authored::card_17312::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17312::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ashes of the Abhorrent", oracle_id: Some("a75d5b54-5cc9-49c4-8e8c-3bef22d4c01c"), mana_cost: "{1}{W}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17313::RULES.keywords, deck_limit: authored::card_17313::RULES.deck_limit }, effect: authored::card_17313::RULES.checked_effect(), triggers: authored::card_17313::RULES.triggers, activated: authored::card_17313::RULES.activated, enters: authored::card_17313::RULES.enters, entry: authored::card_17313::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17313::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Axis of Mortality", oracle_id: Some("158cb888-a115-4d50-a82f-746622f0578e"), mana_cost: "{4}{W}{W}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17314::RULES.keywords, deck_limit: authored::card_17314::RULES.deck_limit }, effect: authored::card_17314::RULES.checked_effect(), triggers: authored::card_17314::RULES.triggers, activated: authored::card_17314::RULES.activated, enters: authored::card_17314::RULES.enters, entry: authored::card_17314::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_17314::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bellowing Aegisaur", oracle_id: Some("7063abe1-87dd-4526-9867-f7ce255b2cf0"), mana_cost: "{5}{W}", type_line: "Creature — Dinosaur", oracle_keywords: &["Enrage"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17315::RULES.keywords, deck_limit: authored::card_17315::RULES.deck_limit }, effect: authored::card_17315::RULES.checked_effect(), triggers: authored::card_17315::RULES.triggers, activated: authored::card_17315::RULES.activated, enters: authored::card_17315::RULES.enters, entry: authored::card_17315::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_17315::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bishop of Rebirth", oracle_id: Some("05058594-608f-4046-bf44-b736a7072f0a"), mana_cost: "{3}{W}{W}", type_line: "Creature — Vampire Cleric", oracle_keywords: &["Vigilance"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17316::RULES.keywords, deck_limit: authored::card_17316::RULES.deck_limit }, effect: authored::card_17316::RULES.checked_effect(), triggers: authored::card_17316::RULES.triggers, activated: authored::card_17316::RULES.activated, enters: authored::card_17316::RULES.enters, entry: authored::card_17316::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17316::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bright Reprisal", oracle_id: Some("1de2c216-0921-45eb-9613-a68d18fbee77"), mana_cost: "{4}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17317::RULES.keywords, deck_limit: authored::card_17317::RULES.deck_limit }, effect: authored::card_17317::RULES.checked_effect(), triggers: authored::card_17317::RULES.triggers, activated: authored::card_17317::RULES.activated, enters: authored::card_17317::RULES.enters, entry: authored::card_17317::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_17317::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Daring Saboteur", oracle_id: Some("d36f64a0-53f7-4c56-9f40-a7927a5c2608"), mana_cost: "{1}{U}", type_line: "Creature — Human Pirate", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17318::RULES.keywords, deck_limit: authored::card_17318::RULES.deck_limit }, effect: authored::card_17318::RULES.checked_effect(), triggers: authored::card_17318::RULES.triggers, activated: authored::card_17318::RULES.activated, enters: authored::card_17318::RULES.enters, entry: authored::card_17318::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17318::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deadeye Quartermaster", oracle_id: Some("40abba38-533b-4f51-99e9-a2b337d65171"), mana_cost: "{3}{U}", type_line: "Creature — Human Pirate", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17319::RULES.keywords, deck_limit: authored::card_17319::RULES.deck_limit }, effect: authored::card_17319::RULES.checked_effect(), triggers: authored::card_17319::RULES.triggers, activated: authored::card_17319::RULES.activated, enters: authored::card_17319::RULES.enters, entry: authored::card_17319::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17319::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deeproot Waters", oracle_id: Some("8e7b31eb-7a91-4992-b24a-d81173e1dbc8"), mana_cost: "{2}{U}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17320::RULES.keywords, deck_limit: authored::card_17320::RULES.deck_limit }, effect: authored::card_17320::RULES.checked_effect(), triggers: authored::card_17320::RULES.triggers, activated: authored::card_17320::RULES.activated, enters: authored::card_17320::RULES.enters, entry: authored::card_17320::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17320::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dreamcaller Siren", oracle_id: Some("8ed7791d-6d75-4cd7-9428-c731f623b241"), mana_cost: "{2}{U}{U}", type_line: "Creature — Siren Pirate", oracle_keywords: &["Flying", "Flash"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17321::RULES.keywords, deck_limit: authored::card_17321::RULES.deck_limit }, effect: authored::card_17321::RULES.checked_effect(), triggers: authored::card_17321::RULES.triggers, activated: authored::card_17321::RULES.activated, enters: authored::card_17321::RULES.enters, entry: authored::card_17321::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17321::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Duskborne Skymarcher", oracle_id: Some("f7ff0046-8365-4ea4-9872-583d140f7b3f"), mana_cost: "{W}", type_line: "Creature — Vampire Cleric", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17322::RULES.keywords, deck_limit: authored::card_17322::RULES.deck_limit }, effect: authored::card_17322::RULES.checked_effect(), triggers: authored::card_17322::RULES.triggers, activated: authored::card_17322::RULES.activated, enters: authored::card_17322::RULES.enters, entry: authored::card_17322::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17322::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Emissary of Sunrise", oracle_id: Some("e2155e61-f389-4b1d-9598-9a79cbccaaa2"), mana_cost: "{2}{W}", type_line: "Creature — Human Cleric", oracle_keywords: &["First strike", "Explore"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17323::RULES.keywords, deck_limit: authored::card_17323::RULES.deck_limit }, effect: authored::card_17323::RULES.checked_effect(), triggers: authored::card_17323::RULES.triggers, activated: authored::card_17323::RULES.activated, enters: authored::card_17323::RULES.enters, entry: authored::card_17323::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17323::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Entrancing Melody", oracle_id: Some("f9f82958-a7c6-4161-b0d8-fdbf7a3dd911"), mana_cost: "{X}{U}{U}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17324::RULES.keywords, deck_limit: authored::card_17324::RULES.deck_limit }, effect: authored::card_17324::RULES.checked_effect(), triggers: authored::card_17324::RULES.triggers, activated: authored::card_17324::RULES.activated, enters: authored::card_17324::RULES.enters, entry: authored::card_17324::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17324::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Favorable Winds", oracle_id: Some("2361ca87-6352-4ba3-8d91-b3d71242914d"), mana_cost: "{1}{U}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17325::RULES.keywords, deck_limit: authored::card_17325::RULES.deck_limit }, effect: authored::card_17325::RULES.checked_effect(), triggers: authored::card_17325::RULES.triggers, activated: authored::card_17325::RULES.activated, enters: authored::card_17325::RULES.enters, entry: authored::card_17325::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17325::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fleet Swallower", oracle_id: Some("52d349e7-4bd2-468a-ab26-df8cd262f6f6"), mana_cost: "{5}{U}{U}", type_line: "Creature — Fish", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17326::RULES.keywords, deck_limit: authored::card_17326::RULES.deck_limit }, effect: authored::card_17326::RULES.checked_effect(), triggers: authored::card_17326::RULES.triggers, activated: authored::card_17326::RULES.activated, enters: authored::card_17326::RULES.enters, entry: authored::card_17326::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_17326::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Glorifier of Dusk", oracle_id: Some("6205c485-f46b-40af-8b73-03c668f9ea42"), mana_cost: "{3}{W}{W}", type_line: "Creature — Vampire Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17327::RULES.keywords, deck_limit: authored::card_17327::RULES.deck_limit }, effect: authored::card_17327::RULES.checked_effect(), triggers: authored::card_17327::RULES.triggers, activated: authored::card_17327::RULES.activated, enters: authored::card_17327::RULES.enters, entry: authored::card_17327::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17327::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Goring Ceratops", oracle_id: Some("34f5383b-21fe-45f5-9598-7382ee4c5b12"), mana_cost: "{5}{W}{W}", type_line: "Creature — Dinosaur", oracle_keywords: &["Double strike"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17328::RULES.keywords, deck_limit: authored::card_17328::RULES.deck_limit }, effect: authored::card_17328::RULES.checked_effect(), triggers: authored::card_17328::RULES.triggers, activated: authored::card_17328::RULES.activated, enters: authored::card_17328::RULES.enters, entry: authored::card_17328::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_17328::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Grasping Current", oracle_id: Some("a10a4bb2-c6fa-482b-9c8b-e64cbb8424ba"), mana_cost: "{4}{U}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17329::RULES.keywords, deck_limit: authored::card_17329::RULES.deck_limit }, effect: authored::card_17329::RULES.checked_effect(), triggers: authored::card_17329::RULES.triggers, activated: authored::card_17329::RULES.activated, enters: authored::card_17329::RULES.enters, entry: authored::card_17329::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_17329::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Herald of Secret Streams", oracle_id: Some("366a218e-84d3-4cf9-bbc8-f2f8ecce92a3"), mana_cost: "{3}{U}", type_line: "Creature — Merfolk Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17330::RULES.keywords, deck_limit: authored::card_17330::RULES.deck_limit }, effect: authored::card_17330::RULES.checked_effect(), triggers: authored::card_17330::RULES.triggers, activated: authored::card_17330::RULES.activated, enters: authored::card_17330::RULES.enters, entry: authored::card_17330::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17330::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Imperial Aerosaur", oracle_id: Some("6889a555-6fde-4728-9cf2-715f0730efb7"), mana_cost: "{3}{W}", type_line: "Creature — Dinosaur", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17331::RULES.keywords, deck_limit: authored::card_17331::RULES.deck_limit }, effect: authored::card_17331::RULES.checked_effect(), triggers: authored::card_17331::RULES.triggers, activated: authored::card_17331::RULES.activated, enters: authored::card_17331::RULES.enters, entry: authored::card_17331::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17331::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Imperial Lancer", oracle_id: Some("c0018eb9-6aae-4188-8f36-ab5fc69f5903"), mana_cost: "{W}", type_line: "Creature — Human Knight", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17332::RULES.keywords, deck_limit: authored::card_17332::RULES.deck_limit }, effect: authored::card_17332::RULES.checked_effect(), triggers: authored::card_17332::RULES.triggers, activated: authored::card_17332::RULES.activated, enters: authored::card_17332::RULES.enters, entry: authored::card_17332::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17332::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Inspiring Cleric", oracle_id: Some("65e19aec-e8ea-412f-a239-bd8d1b78249c"), mana_cost: "{2}{W}", type_line: "Creature — Vampire Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17333::RULES.keywords, deck_limit: authored::card_17333::RULES.deck_limit }, effect: authored::card_17333::RULES.checked_effect(), triggers: authored::card_17333::RULES.triggers, activated: authored::card_17333::RULES.activated, enters: authored::card_17333::RULES.enters, entry: authored::card_17333::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17333::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ixalan's Binding", oracle_id: Some("5a2d0df9-950e-4c3d-8a08-275f179e33c7"), mana_cost: "{3}{W}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17334::RULES.keywords, deck_limit: authored::card_17334::RULES.deck_limit }, effect: authored::card_17334::RULES.checked_effect(), triggers: authored::card_17334::RULES.triggers, activated: authored::card_17334::RULES.activated, enters: authored::card_17334::RULES.enters, entry: authored::card_17334::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17334::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Jace's Sentinel", oracle_id: Some("bfd2ef5d-618d-4062-9cb2-9dbef5432865"), mana_cost: "{1}{U}", type_line: "Creature — Merfolk Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17335::RULES.keywords, deck_limit: authored::card_17335::RULES.deck_limit }, effect: authored::card_17335::RULES.checked_effect(), triggers: authored::card_17335::RULES.triggers, activated: authored::card_17335::RULES.activated, enters: authored::card_17335::RULES.enters, entry: authored::card_17335::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17335::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Jace, Cunning Castaway", oracle_id: Some("d2341a16-ffde-42fa-9746-0d8888e812d4"), mana_cost: "{1}{U}{U}", type_line: "Legendary Planeswalker — Jace", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17336::RULES.keywords, deck_limit: authored::card_17336::RULES.deck_limit }, effect: authored::card_17336::RULES.checked_effect(), triggers: authored::card_17336::RULES.triggers, activated: authored::card_17336::RULES.activated, enters: authored::card_17336::RULES.enters, entry: authored::card_17336::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17336::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Jace, Ingenious Mind-Mage", oracle_id: Some("fe0fcb4e-92fd-4e64-99d1-043092ea21e3"), mana_cost: "{4}{U}{U}", type_line: "Legendary Planeswalker — Jace", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17337::RULES.keywords, deck_limit: authored::card_17337::RULES.deck_limit }, effect: authored::card_17337::RULES.checked_effect(), triggers: authored::card_17337::RULES.triggers, activated: authored::card_17337::RULES.activated, enters: authored::card_17337::RULES.enters, entry: authored::card_17337::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_17337::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kinjalli's Sunwing", oracle_id: Some("b9243163-b726-432e-830f-86132aa7f34a"), mana_cost: "{2}{W}", type_line: "Creature — Dinosaur", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17338::RULES.keywords, deck_limit: authored::card_17338::RULES.deck_limit }, effect: authored::card_17338::RULES.checked_effect(), triggers: authored::card_17338::RULES.triggers, activated: authored::card_17338::RULES.activated, enters: authored::card_17338::RULES.enters, entry: authored::card_17338::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17338::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kopala, Warden of Waves", oracle_id: Some("0237cccc-3161-4d91-8e69-e3d315dcb246"), mana_cost: "{1}{U}{U}", type_line: "Legendary Creature — Merfolk Wizard", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17339::RULES.keywords, deck_limit: authored::card_17339::RULES.deck_limit }, effect: authored::card_17339::RULES.checked_effect(), triggers: authored::card_17339::RULES.triggers, activated: authored::card_17339::RULES.activated, enters: authored::card_17339::RULES.enters, entry: authored::card_17339::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17339::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Legion's Landing", oracle_id: Some("f7d8b91b-6541-4d3e-af51-7e000eac69c1"), mana_cost: "{W}", type_line: "Legendary Enchantment", oracle_keywords: &["Transform"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17340::RULES.keywords, deck_limit: authored::card_17340::RULES.deck_limit }, effect: authored::card_17340::RULES.checked_effect(), triggers: authored::card_17340::RULES.triggers, activated: authored::card_17340::RULES.activated, enters: authored::card_17340::RULES.enters, entry: authored::card_17340::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17340::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Adanto, the First Fort", oracle_id: None, mana_cost: "", type_line: "Legendary Land", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17341::RULES.keywords, deck_limit: authored::card_17341::RULES.deck_limit }, effect: authored::card_17341::RULES.checked_effect(), triggers: authored::card_17341::RULES.triggers, activated: authored::card_17341::RULES.activated, enters: authored::card_17341::RULES.enters, entry: authored::card_17341::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17341::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lookout's Dispersal", oracle_id: Some("e2e44d46-9df4-46f8-acf7-5581b2257620"), mana_cost: "{2}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17342::RULES.keywords, deck_limit: authored::card_17342::RULES.deck_limit }, effect: authored::card_17342::RULES.checked_effect(), triggers: authored::card_17342::RULES.triggers, activated: authored::card_17342::RULES.activated, enters: authored::card_17342::RULES.enters, entry: authored::card_17342::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17342::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mavren Fein, Dusk Apostle", oracle_id: Some("1b94a11b-21b0-4465-a520-69608f022fb4"), mana_cost: "{2}{W}", type_line: "Legendary Creature — Vampire Cleric", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17343::RULES.keywords, deck_limit: authored::card_17343::RULES.deck_limit }, effect: authored::card_17343::RULES.checked_effect(), triggers: authored::card_17343::RULES.triggers, activated: authored::card_17343::RULES.activated, enters: authored::card_17343::RULES.enters, entry: authored::card_17343::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17343::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Navigator's Ruin", oracle_id: Some("cd830c46-3444-488d-ae5b-0a2533158a13"), mana_cost: "{2}{U}", type_line: "Enchantment", oracle_keywords: &["Raid", "Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17344::RULES.keywords, deck_limit: authored::card_17344::RULES.deck_limit }, effect: authored::card_17344::RULES.checked_effect(), triggers: authored::card_17344::RULES.triggers, activated: authored::card_17344::RULES.activated, enters: authored::card_17344::RULES.enters, entry: authored::card_17344::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17344::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Overflowing Insight", oracle_id: Some("ff03a063-9634-4746-a208-9dbcde5c6bdb"), mana_cost: "{4}{U}{U}{U}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17345::RULES.keywords, deck_limit: authored::card_17345::RULES.deck_limit }, effect: authored::card_17345::RULES.checked_effect(), triggers: authored::card_17345::RULES.triggers, activated: authored::card_17345::RULES.activated, enters: authored::card_17345::RULES.enters, entry: authored::card_17345::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 3, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_17345::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Perilous Voyage", oracle_id: Some("0ab090db-f8fc-42ff-95db-e9370796db97"), mana_cost: "{1}{U}", type_line: "Instant", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17346::RULES.keywords, deck_limit: authored::card_17346::RULES.deck_limit }, effect: authored::card_17346::RULES.checked_effect(), triggers: authored::card_17346::RULES.triggers, activated: authored::card_17346::RULES.activated, enters: authored::card_17346::RULES.enters, entry: authored::card_17346::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17346::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Priest of the Wakening Sun", oracle_id: Some("cc11efa2-27ca-4745-8178-31576539512a"), mana_cost: "{W}", type_line: "Creature — Human Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17347::RULES.keywords, deck_limit: authored::card_17347::RULES.deck_limit }, effect: authored::card_17347::RULES.checked_effect(), triggers: authored::card_17347::RULES.triggers, activated: authored::card_17347::RULES.activated, enters: authored::card_17347::RULES.enters, entry: authored::card_17347::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17347::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rallying Roar", oracle_id: Some("40ee79dd-cf53-415c-8e3c-d1a125a735db"), mana_cost: "{2}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17348::RULES.keywords, deck_limit: authored::card_17348::RULES.deck_limit }, effect: authored::card_17348::RULES.checked_effect(), triggers: authored::card_17348::RULES.triggers, activated: authored::card_17348::RULES.activated, enters: authored::card_17348::RULES.enters, entry: authored::card_17348::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17348::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "River Sneak", oracle_id: Some("678095cc-ec8f-471a-b675-e59905d65c33"), mana_cost: "{1}{U}", type_line: "Creature — Merfolk Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17349::RULES.keywords, deck_limit: authored::card_17349::RULES.deck_limit }, effect: authored::card_17349::RULES.checked_effect(), triggers: authored::card_17349::RULES.triggers, activated: authored::card_17349::RULES.activated, enters: authored::card_17349::RULES.enters, entry: authored::card_17349::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17349::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sanguine Sacrament", oracle_id: Some("851be993-35d7-4566-96a0-3fe84d17979e"), mana_cost: "{X}{W}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17350::RULES.keywords, deck_limit: authored::card_17350::RULES.deck_limit }, effect: authored::card_17350::RULES.checked_effect(), triggers: authored::card_17350::RULES.triggers, activated: authored::card_17350::RULES.activated, enters: authored::card_17350::RULES.enters, entry: authored::card_17350::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17350::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Search for Azcanta", oracle_id: Some("f74c4d96-bc4a-4d32-9519-a753d192144e"), mana_cost: "{1}{U}", type_line: "Legendary Enchantment", oracle_keywords: &["Surveil", "Transform"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17351::RULES.keywords, deck_limit: authored::card_17351::RULES.deck_limit }, effect: authored::card_17351::RULES.checked_effect(), triggers: authored::card_17351::RULES.triggers, activated: authored::card_17351::RULES.activated, enters: authored::card_17351::RULES.enters, entry: authored::card_17351::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17351::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Azcanta, the Sunken Ruin", oracle_id: None, mana_cost: "", type_line: "Legendary Land", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_17352::RULES.keywords, deck_limit: authored::card_17352::RULES.deck_limit }, effect: authored::card_17352::RULES.checked_effect(), triggers: authored::card_17352::RULES.triggers, activated: authored::card_17352::RULES.activated, enters: authored::card_17352::RULES.enters, entry: authored::card_17352::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17352::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sheltering Light", oracle_id: Some("551ac58e-3a27-4ee3-ac91-16873562c0bc"), mana_cost: "{W}", type_line: "Instant", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17353::RULES.keywords, deck_limit: authored::card_17353::RULES.deck_limit }, effect: authored::card_17353::RULES.checked_effect(), triggers: authored::card_17353::RULES.triggers, activated: authored::card_17353::RULES.activated, enters: authored::card_17353::RULES.enters, entry: authored::card_17353::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17353::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Siren Stormtamer", oracle_id: Some("59c7496b-19a2-478b-b28f-6f153c2458ae"), mana_cost: "{U}", type_line: "Creature — Siren Pirate Wizard", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17354::RULES.keywords, deck_limit: authored::card_17354::RULES.deck_limit }, effect: authored::card_17354::RULES.checked_effect(), triggers: authored::card_17354::RULES.triggers, activated: authored::card_17354::RULES.activated, enters: authored::card_17354::RULES.enters, entry: authored::card_17354::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_17354::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Siren's Ruse", oracle_id: Some("58a55d14-b03b-4648-b168-ad35ff088b19"), mana_cost: "{1}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17355::RULES.keywords, deck_limit: authored::card_17355::RULES.deck_limit }, effect: authored::card_17355::RULES.checked_effect(), triggers: authored::card_17355::RULES.triggers, activated: authored::card_17355::RULES.activated, enters: authored::card_17355::RULES.enters, entry: authored::card_17355::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17355::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spell Swindle", oracle_id: Some("81fa8e6a-5fb8-43de-802f-df5b985c6a7d"), mana_cost: "{3}{U}{U}", type_line: "Instant", oracle_keywords: &["Treasure"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17356::RULES.keywords, deck_limit: authored::card_17356::RULES.deck_limit }, effect: authored::card_17356::RULES.checked_effect(), triggers: authored::card_17356::RULES.triggers, activated: authored::card_17356::RULES.activated, enters: authored::card_17356::RULES.enters, entry: authored::card_17356::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17356::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Steadfast Armasaur", oracle_id: Some("dc0bd3a3-f34e-4d81-b9e8-b172b005d671"), mana_cost: "{3}{W}", type_line: "Creature — Dinosaur", oracle_keywords: &["Vigilance"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17357::RULES.keywords, deck_limit: authored::card_17357::RULES.deck_limit }, effect: authored::card_17357::RULES.checked_effect(), triggers: authored::card_17357::RULES.triggers, activated: authored::card_17357::RULES.activated, enters: authored::card_17357::RULES.enters, entry: authored::card_17357::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_17357::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Storm Fleet Aerialist", oracle_id: Some("b128d0cf-77d9-4751-99c6-0f3bc3660318"), mana_cost: "{1}{U}", type_line: "Creature — Human Pirate", oracle_keywords: &["Flying", "Raid"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17358::RULES.keywords, deck_limit: authored::card_17358::RULES.deck_limit }, effect: authored::card_17358::RULES.checked_effect(), triggers: authored::card_17358::RULES.triggers, activated: authored::card_17358::RULES.activated, enters: authored::card_17358::RULES.enters, entry: authored::card_17358::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17358::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tempest Caller", oracle_id: Some("b6ec5a5c-144d-4ac3-bd05-2dc360c670fd"), mana_cost: "{2}{U}{U}", type_line: "Creature — Merfolk Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17359::RULES.keywords, deck_limit: authored::card_17359::RULES.deck_limit }, effect: authored::card_17359::RULES.checked_effect(), triggers: authored::card_17359::RULES.triggers, activated: authored::card_17359::RULES.activated, enters: authored::card_17359::RULES.enters, entry: authored::card_17359::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_17359::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tocatli Honor Guard", oracle_id: Some("ac946047-4933-4b55-a4eb-85abde1839bb"), mana_cost: "{1}{W}", type_line: "Creature — Human Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17360::RULES.keywords, deck_limit: authored::card_17360::RULES.deck_limit }, effect: authored::card_17360::RULES.checked_effect(), triggers: authored::card_17360::RULES.triggers, activated: authored::card_17360::RULES.activated, enters: authored::card_17360::RULES.enters, entry: authored::card_17360::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_17360::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wakening Sun's Avatar", oracle_id: Some("3c2aec69-ffd9-4a34-888c-58adbbb99bb5"), mana_cost: "{5}{W}{W}{W}", type_line: "Creature — Dinosaur Avatar", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_17361::RULES.keywords, deck_limit: authored::card_17361::RULES.deck_limit }, effect: authored::card_17361::RULES.checked_effect(), triggers: authored::card_17361::RULES.triggers, activated: authored::card_17361::RULES.activated, enters: authored::card_17361::RULES.enters, entry: authored::card_17361::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [3, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_17361::RULES },
];
}
pub use cards::ENTRIES;
