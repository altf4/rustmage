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
pub(super) mod card_0040 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/abuelo_s_awakening.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0041 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/abuelo_ancestral_echo.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0042 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/abyssal_gorestalker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0048 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/aclazotz_deepest_betrayal_temple_of_the_dead.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_0049 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/acolyte_of_aclazotz.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0056 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/adaptive_gemguard.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0118 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/akal_pakal_first_among_equals.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0119 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/akawalli_the_seething_tower.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0142 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/amalia_benavides_aguirre.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0155 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/ancestors_aid.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0157 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/ancestral_reminiscence.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0167 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/anim_pakal_thousandth_moon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0172 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/another_chance.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0227 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/armored_kincaller.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0258 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/attentive_sunscribe.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0340 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/bartolome_del_presidio.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0346 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/basking_capybara.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0348 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/bat_colony.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0370 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/bedrock_tortoise.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0378 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/belligerent_yearling.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0457 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/bloodletter_of_aclazotz.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0461 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/bloodthorn_flail.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0497 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/bonehoard_dracosaur.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0520 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/brackish_blunder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0521 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/braided_net_braided_quipu.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_0528 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/brass_s_tunnel_grinder_tecutlan_the_searing_rift.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_0532 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/brazen_blademaster.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0541 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/breeches_eager_pillager.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0556 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/bringer_of_the_last_gift.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0569 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/broodrage_mycoid.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0588 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/buried_treasure.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0593 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/burning_sun_cavalry.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0616 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/calamitous_cave_in.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0634 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/canonized_in_blood.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0639 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/caparocti_sunborn.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0648 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/captain_storm_cosmium_raider.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0649 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/captivating_cave.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0651 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/careening_mine_cart.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0659 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/cartographer_s_companion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0689 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/cavern_stomper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0690 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/cavern_of_souls.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0691 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/cavernous_maw.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0698 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/cenote_scout.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0736 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/child_of_the_volcano.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0750 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/chupacabra_echo.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0767 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/clay_fired_bricks_cosmium_kiln.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_0786 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/coati_scavenger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0791 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/cogwork_wrestler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0801 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/colossadactyl.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0818 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/compass_gnome.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0829 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/confounding_riddle.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0840 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/contested_game_ball.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0853 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/corpses_of_the_lost.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0861 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/cosmium_blast.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0862 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/cosmium_confluence.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0867 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/council_of_echoes.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0928 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/curator_of_sun_s_creation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0959 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/daring_discovery.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0975 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/dauntless_dismantler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_0992 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/dead_weight.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1006 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/deathcap_marionette.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1014 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/deconstruction_hammer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1019 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/deep_goblin_skulltaker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1020 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/deep_cavern_bat.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1022 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/deepfathom_echo.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1024 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/deeproot_pilgrimage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1031 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/defossilize.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1069 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/diamond_pick_axe.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1073 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/didact_echo.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1075 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/digsite_conservator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1082 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/dinotomaton.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1086 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/dire_flail_dire_blunderbuss.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_1097 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/disruptor_wanderglyph.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1102 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/disturbed_slumber.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1145 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/dowsing_device_geode_grotto.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_1176 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/dreadmaw_s_ire.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1205 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/dusk_rose_reliquary.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1245 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/earthshaker_dreadmaw.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1249 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/echo_of_dusk.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1252 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/echoing_deeps.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1346 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/enterprising_scallywag.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1351 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/envoy_of_okinec_ahau.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1376 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/etali_s_favor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1405 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/explorer_s_cache.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1422 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/fabrication_foundry.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1435 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/family_reunion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1439 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/fanatical_offering.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1594 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/forgotten_monument.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1627 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/frilled_cave_wurm.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1651 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/fungal_fortitude.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1681 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/gargantuan_leech.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1712 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/geological_appraiser.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1718 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/get_lost.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1729 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/ghalta_stampede_tyrant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1758 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/gishath_sun_s_avatar.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1782 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/glimpse_the_core.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1788 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/glorifier_of_suffering.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1791 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/glowcap_lantern.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1811 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/goblin_tomb_raider.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1821 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/goldfury_strider.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1850 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/grasping_shadows_shadows_lair.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_1869 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/greedy_freebooter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_1890 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/growing_rites_of_itlimoc_itlimoc_cradle_of_the_sun.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_1900 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/guardian_of_the_great_door.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2003 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/helping_hand.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2013 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/hermitic_nautilus.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2025 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/hidden_cataract.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2026 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/hidden_courtyard.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2029 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/hidden_necropolis.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2030 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/hidden_nursery.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2031 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/hidden_volcano.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2049 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/hit_the_mother_lode.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2078 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/hotfoot_gnome.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2084 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/hoverstone_pilgrim.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2089 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/huatli_s_final_strike.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2090 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/huatli_poet_of_unity_roar_of_the_fifth_people.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_2093 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/hulking_raptor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2105 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/hunter_s_blowgun.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2107 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/hurl_into_history.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2130 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/idol_of_the_deep_king_sovereign_s_macuahuitl.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_2155 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/in_the_presence_of_ages.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2197 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/inti_seneschal_of_the_sun.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2203 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/intrepid_paleontologist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2215 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/inverted_iceberg_iceberg_titan.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_2236 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/ironpaw_aspirant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2242 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/itzquinth_firstborn_of_gishath.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2243 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/ixalli_s_lorekeeper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2252 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/jade_seedstones_jadeheart_attendant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_2255 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/jadelight_spelunker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2284 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/join_the_dead.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2321 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/kaslem_s_stonetree_kaslem_s_strider.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_2339 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/kellan_daring_traveler_journey_on.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2363 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/kinjalli_s_dawnrunner.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2375 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/kitesail_larcenist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2423 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/kutzil_s_flanker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2424 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/kutzil_malamet_exemplar.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2536 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/lodestone_needle_guidestone_compass.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_2623 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/magmatic_galleon.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2636 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/malamet_battle_glyph.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2637 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/malamet_brawler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2638 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/malamet_scythe.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2639 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/malamet_veteran.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2640 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/malamet_war_scribe.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2642 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/malcolm_alluring_scoundrel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2646 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/malicious_eclipse.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2656 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/marauding_brinefang.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2666 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/market_gnome.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2683 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/master_s_guide_mural_master_s_manufactory.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_2688 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/matzalantli_the_great_door_the_core.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_2721 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/mephitic_draught.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2724 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/merfolk_cave_diver.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2750 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/might_of_the_ancestors.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2774 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/miner_s_guidewing.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2775 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/mineshaft_spider.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2814 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/molten_collapse.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2931 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/nicanzil_current_conductor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2978 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/nurturing_bristleback.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2981 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/oaken_siren.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_2996 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/ojer_axonil_deepest_might_temple_of_power.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_2997 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/ojer_kaslem_deepest_growth_temple_of_cultivation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_2998 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/ojer_pakpatiq_deepest_epoch_temple_of_cyclical_time.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_2999 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/ojer_taq_deepest_foundation_temple_of_civilization.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_3009 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/oltec_archaeologists.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3010 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/oltec_cloud_guard.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3031 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/orazca_puzzle_door.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3052 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/oteclan_landmark_oteclan_levitator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_3057 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/out_of_air.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3065 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/over_the_edge.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3094 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/palani_s_hatcher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3095 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/panicked_altisaur.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3111 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/pathfinding_axejaw.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3145 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/petrify.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3170 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/pirate_hat.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3174 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/pit_of_offerings.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3189 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/plundering_pirate.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3191 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/poetic_ingenuity.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3194 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/poison_dart_frog.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3218 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/preacher_of_the_schism.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3236 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/primordial_gnawer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3257 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/promising_vein.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3274 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/pugnacious_hammerskull.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3309 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/queen_s_bay_paladin.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3314 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/quicksand_whirlpool.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3321 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/quintorius_kand.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3363 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/rampaging_ceratops.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3365 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/rampaging_spiketail.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3403 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/ray_of_ruin.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3451 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/relic_s_roar.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3481 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/resplendent_angel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3487 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/restless_prairie.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3488 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/restless_reef.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3489 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/restless_ridgeline.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3491 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/restless_vents.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3548 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/river_herald_guide.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3549 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/river_herald_scout.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3561 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/roaming_throne.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3612 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/ruin_lurker_bat.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3616 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/rumbling_rockslide.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3620 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/runaway_boulder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3646 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/sage_of_days.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3653 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/saheeli_s_lattice_mastercraft_raptor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_3656 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/saheeli_the_sun_s_brilliance.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3683 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/sanguine_evangelist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3710 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/scampering_surveyor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3740 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/screaming_phantom.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3745 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/scytheclaw_raptor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3768 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/seeker_of_sunlight.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3771 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/seismic_monstrosaur.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3788 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/sentinel_of_the_nameless_city.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3837 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/shipwreck_sentry.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3885 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/sinuous_benthisaur.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3895 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/skullcap_snail.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3949 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/soaring_sandwing.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3965 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/song_of_stupefaction.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3978 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/soulcoil_viper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3979 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/souls_of_the_lost.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_3987 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/sovereign_okinec_ahau.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4012 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/spelunking.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4072 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/spring_loaded_sawblades_bladewheel_chariot.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_4076 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/spyglass_siren.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4081 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/squirming_emergence.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4087 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/staggering_size.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4089 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/stalactite_stalker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4115 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/starving_revenant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4121 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/staunch_crewmate.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4147 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/stinging_cave_crawler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4198 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/subterranean_schooner.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4236 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/sunbird_standard_sunbird_effigy.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_4241 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/sunfire_torch.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4242 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/sunken_citadel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4246 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/sunshot_militia.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4288 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/swashbuckler_s_whip.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4302 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/synapse_necromage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4340 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/tarrian_s_journal_the_tomb_of_aclazotz.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_4341 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/tarrian_s_soulcleaver.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4354 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/tectonic_hazard.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4382 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/tendril_of_the_mycotyrant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4398 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/terror_tide.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4418 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/the_ancient_one.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4422 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/the_belligerent.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4443 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/the_enigma_jewel_locus_of_enlightenment.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_4445 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/the_everflowing_well_the_myriad_pools.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_4476 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/the_millennium_calendar.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4481 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/the_mycotyrant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4499 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/the_skullspore_nexus.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4553 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/thousand_moons_crackshot.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4554 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/thousand_moons_infantry.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4555 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/thousand_moons_smithy_barracks_of_the_thousand.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_4573 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/throne_of_the_grim_captain_the_grim_captain.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_4605 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/tinker_s_tote.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4610 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/tishana_s_tidebinder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4615 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/tithing_blade_consuming_sepulcher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_4671 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/treasure_map_treasure_cove.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_4685 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/triumphant_chomp.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4693 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/trumpeting_carnosaur.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4729 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/twists_and_turns_mycoid_maze.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_4737 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/uchbenbak_the_great_mistake.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4790 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/unlucky_drop.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4800 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/unstable_glyphbridge_sandswirl_wanderglyph.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_4845 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/vanguard_of_the_rose.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4914 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/visage_of_dread_dread_osseosaur.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_4919 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/vito_s_inquisitor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4920 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/vito_fanatic_of_aclazotz.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4931 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/volatile_fault.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4932 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/volatile_wanderglyph.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4952 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/wail_of_the_forgotten.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4955 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/walk_with_the_ancestors.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_4975 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/warden_of_the_inner_sky.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5000 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/waterlogged_hulk_watertight_gondola.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_5002 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/waterwind_scout.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5017 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/waylaying_pirates.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5167 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/zoetic_glyph.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5173 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/zoyowa_lava_tongue.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5174 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/zoyowa_s_justice.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5480 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/bladewheel_chariot.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5481 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/braided_quipu.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5484 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/locus_of_enlightenment.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5579 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/temple_of_the_dead.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5580 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/tecutlan_the_searing_rift.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5581 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/cosmium_kiln.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5582 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/dire_blunderbuss.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5583 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/geode_grotto.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5584 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/shadows_lair.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5585 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/itlimoc_cradle_of_the_sun.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5586 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/roar_of_the_fifth_people.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5587 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/sovereign_s_macuahuitl.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5588 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/iceberg_titan.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5589 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/jadeheart_attendant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5590 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/kaslem_s_strider.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5591 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/journey_on.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5592 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/guidestone_compass.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5593 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/master_s_manufactory.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5594 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/the_core.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5595 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/temple_of_power.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5596 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/temple_of_cultivation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5597 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/temple_of_cyclical_time.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5598 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/temple_of_civilization.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5599 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/oteclan_levitator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5600 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/mastercraft_raptor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5601 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/sunbird_effigy.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5602 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/the_tomb_of_aclazotz.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5603 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/the_myriad_pools.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5604 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/barracks_of_the_thousand.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5605 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/the_grim_captain.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5606 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/consuming_sepulcher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5607 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/treasure_cove.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5608 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/mycoid_maze.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5609 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/sandswirl_wanderglyph.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5610 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/dread_osseosaur.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_5611 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/lci/watertight_gondola.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
}
#[rustfmt::skip]
pub static ENTRIES: [CatalogueEntry; 310] = [
CatalogueEntry { definition: Definition { info: CardInfo { name: "Abuelo's Awakening", oracle_id: Some("2b22cf44-7b03-4919-9812-6796bf193484"), mana_cost: "{X}{3}{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_0040::RULES.keywords, deck_limit: authored::card_0040::RULES.deck_limit }, effect: authored::card_0040::RULES.checked_effect(), triggers: authored::card_0040::RULES.triggers, activated: authored::card_0040::RULES.activated, enters: authored::card_0040::RULES.enters, entry: authored::card_0040::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_0040::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Abuelo, Ancestral Echo", oracle_id: Some("eaa9baac-72f2-4bde-9146-860878d9860b"), mana_cost: "{1}{W}{U}", type_line: "Legendary Creature — Spirit", oracle_keywords: &["Flying", "Ward"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_0041::RULES.keywords, deck_limit: authored::card_0041::RULES.deck_limit }, effect: authored::card_0041::RULES.checked_effect(), triggers: authored::card_0041::RULES.triggers, activated: authored::card_0041::RULES.activated, enters: authored::card_0041::RULES.enters, entry: authored::card_0041::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_0041::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Abyssal Gorestalker", oracle_id: Some("465cda20-c8f3-4a7c-a250-875877bce21d"), mana_cost: "{4}{B}{B}", type_line: "Creature — Horror", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0042::RULES.keywords, deck_limit: authored::card_0042::RULES.deck_limit }, effect: authored::card_0042::RULES.checked_effect(), triggers: authored::card_0042::RULES.triggers, activated: authored::card_0042::RULES.activated, enters: authored::card_0042::RULES.enters, entry: authored::card_0042::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 4 }, rules: &authored::card_0042::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aclazotz, Deepest Betrayal", oracle_id: Some("fcdfe9d5-2743-4d3e-ab57-bf0f96beaa15"), mana_cost: "{3}{B}{B}", type_line: "Legendary Creature — Bat God", oracle_keywords: &["Flying", "Lifelink", "Transform"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_0048::RULES.keywords, deck_limit: authored::card_0048::RULES.deck_limit }, effect: authored::card_0048::RULES.checked_effect(), triggers: authored::card_0048::RULES.triggers, activated: authored::card_0048::RULES.activated, enters: authored::card_0048::RULES.enters, entry: authored::card_0048::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 3 }, rules: &authored::card_0048::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Acolyte of Aclazotz", oracle_id: Some("324d2aa8-6dea-4b0d-898d-1e52ed187565"), mana_cost: "{2}{B}", type_line: "Creature — Vampire Cleric", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0049::RULES.keywords, deck_limit: authored::card_0049::RULES.deck_limit }, effect: authored::card_0049::RULES.checked_effect(), triggers: authored::card_0049::RULES.triggers, activated: authored::card_0049::RULES.activated, enters: authored::card_0049::RULES.enters, entry: authored::card_0049::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_0049::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Adaptive Gemguard", oracle_id: Some("2fdc0d15-ecb4-4a6d-be77-7a3fca188c9c"), mana_cost: "{3}{W}", type_line: "Artifact Creature — Gnome", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0056::RULES.keywords, deck_limit: authored::card_0056::RULES.deck_limit }, effect: authored::card_0056::RULES.checked_effect(), triggers: authored::card_0056::RULES.triggers, activated: authored::card_0056::RULES.activated, enters: authored::card_0056::RULES.enters, entry: authored::card_0056::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_0056::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Akal Pakal, First Among Equals", oracle_id: Some("53bfe54e-9b97-4113-97d9-3c5dbc85e7cf"), mana_cost: "{2}{U}", type_line: "Legendary Creature — Human Advisor", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_0118::RULES.keywords, deck_limit: authored::card_0118::RULES.deck_limit }, effect: authored::card_0118::RULES.checked_effect(), triggers: authored::card_0118::RULES.triggers, activated: authored::card_0118::RULES.activated, enters: authored::card_0118::RULES.enters, entry: authored::card_0118::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_0118::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Akawalli, the Seething Tower", oracle_id: Some("0679dcef-e1c3-4739-a769-18a4ffdcfde7"), mana_cost: "{1}{B}{G}", type_line: "Legendary Creature — Fungus", oracle_keywords: &["Descend"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_0119::RULES.keywords, deck_limit: authored::card_0119::RULES.deck_limit }, effect: authored::card_0119::RULES.checked_effect(), triggers: authored::card_0119::RULES.triggers, activated: authored::card_0119::RULES.activated, enters: authored::card_0119::RULES.enters, entry: authored::card_0119::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 1 }, rules: &authored::card_0119::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Amalia Benavides Aguirre", oracle_id: Some("85eefda9-4aab-467d-a08c-be026cb8ff42"), mana_cost: "{W}{B}", type_line: "Legendary Creature — Vampire Scout", oracle_keywords: &["Explore", "Ward"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_0142::RULES.keywords, deck_limit: authored::card_0142::RULES.deck_limit }, effect: authored::card_0142::RULES.checked_effect(), triggers: authored::card_0142::RULES.triggers, activated: authored::card_0142::RULES.activated, enters: authored::card_0142::RULES.enters, entry: authored::card_0142::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_0142::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ancestors' Aid", oracle_id: Some("a95a0b13-d50f-41cf-8668-de60d445e7b0"), mana_cost: "{1}{R}", type_line: "Instant", oracle_keywords: &["Treasure"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0155::RULES.keywords, deck_limit: authored::card_0155::RULES.deck_limit }, effect: authored::card_0155::RULES.checked_effect(), triggers: authored::card_0155::RULES.triggers, activated: authored::card_0155::RULES.activated, enters: authored::card_0155::RULES.enters, entry: authored::card_0155::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_0155::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ancestral Reminiscence", oracle_id: Some("dbfa2743-34ff-40e3-81f7-740fc08cd18a"), mana_cost: "{3}{U}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0157::RULES.keywords, deck_limit: authored::card_0157::RULES.deck_limit }, effect: authored::card_0157::RULES.checked_effect(), triggers: authored::card_0157::RULES.triggers, activated: authored::card_0157::RULES.activated, enters: authored::card_0157::RULES.enters, entry: authored::card_0157::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_0157::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Anim Pakal, Thousandth Moon", oracle_id: Some("05551d91-50c6-46d1-86a4-cd3d177d0923"), mana_cost: "{1}{R}{W}", type_line: "Legendary Creature — Human Soldier", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_0167::RULES.keywords, deck_limit: authored::card_0167::RULES.deck_limit }, effect: authored::card_0167::RULES.checked_effect(), triggers: authored::card_0167::RULES.triggers, activated: authored::card_0167::RULES.activated, enters: authored::card_0167::RULES.enters, entry: authored::card_0167::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_0167::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Another Chance", oracle_id: Some("df9cdc11-cb92-46ce-a83d-eb26e3cd004a"), mana_cost: "{2}{B}", type_line: "Instant", oracle_keywords: &["Mill"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0172::RULES.keywords, deck_limit: authored::card_0172::RULES.deck_limit }, effect: authored::card_0172::RULES.checked_effect(), triggers: authored::card_0172::RULES.triggers, activated: authored::card_0172::RULES.activated, enters: authored::card_0172::RULES.enters, entry: authored::card_0172::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_0172::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Armored Kincaller", oracle_id: Some("6aad6906-96ec-4994-bfc3-9a76f893bc8c"), mana_cost: "{2}{G}", type_line: "Creature — Dinosaur", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0227::RULES.keywords, deck_limit: authored::card_0227::RULES.deck_limit }, effect: authored::card_0227::RULES.checked_effect(), triggers: authored::card_0227::RULES.triggers, activated: authored::card_0227::RULES.activated, enters: authored::card_0227::RULES.enters, entry: authored::card_0227::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_0227::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Attentive Sunscribe", oracle_id: Some("0f85714b-e731-45a3-aa65-8cd59cd48280"), mana_cost: "{1}{W}", type_line: "Artifact Creature — Gnome", oracle_keywords: &["Scry"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0258::RULES.keywords, deck_limit: authored::card_0258::RULES.deck_limit }, effect: authored::card_0258::RULES.checked_effect(), triggers: authored::card_0258::RULES.triggers, activated: authored::card_0258::RULES.activated, enters: authored::card_0258::RULES.enters, entry: authored::card_0258::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_0258::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bartolomé del Presidio", oracle_id: Some("f47e4c56-0a0b-422d-bf3d-7a20ee289f15"), mana_cost: "{W}{B}", type_line: "Legendary Creature — Vampire Knight", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_0340::RULES.keywords, deck_limit: authored::card_0340::RULES.deck_limit }, effect: authored::card_0340::RULES.checked_effect(), triggers: authored::card_0340::RULES.triggers, activated: authored::card_0340::RULES.activated, enters: authored::card_0340::RULES.enters, entry: authored::card_0340::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_0340::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Basking Capybara", oracle_id: Some("0ce678fa-6495-4857-b178-231c283b4514"), mana_cost: "{1}{G}", type_line: "Creature — Capybara", oracle_keywords: &["Descend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0346::RULES.keywords, deck_limit: authored::card_0346::RULES.deck_limit }, effect: authored::card_0346::RULES.checked_effect(), triggers: authored::card_0346::RULES.triggers, activated: authored::card_0346::RULES.activated, enters: authored::card_0346::RULES.enters, entry: authored::card_0346::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_0346::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bat Colony", oracle_id: Some("c2022f95-2c26-4a2a-b83b-60efa937cdde"), mana_cost: "{2}{W}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0348::RULES.keywords, deck_limit: authored::card_0348::RULES.deck_limit }, effect: authored::card_0348::RULES.checked_effect(), triggers: authored::card_0348::RULES.triggers, activated: authored::card_0348::RULES.activated, enters: authored::card_0348::RULES.enters, entry: authored::card_0348::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_0348::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bedrock Tortoise", oracle_id: Some("d9c2e674-11a9-47f0-8790-a53b62c43fe6"), mana_cost: "{3}{G}", type_line: "Creature — Turtle", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0370::RULES.keywords, deck_limit: authored::card_0370::RULES.deck_limit }, effect: authored::card_0370::RULES.checked_effect(), triggers: authored::card_0370::RULES.triggers, activated: authored::card_0370::RULES.activated, enters: authored::card_0370::RULES.enters, entry: authored::card_0370::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_0370::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Belligerent Yearling", oracle_id: Some("2d785e3e-8e19-4eea-b09f-9a30c792dba1"), mana_cost: "{1}{R}", type_line: "Creature — Dinosaur", oracle_keywords: &["Trample"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0378::RULES.keywords, deck_limit: authored::card_0378::RULES.deck_limit }, effect: authored::card_0378::RULES.checked_effect(), triggers: authored::card_0378::RULES.triggers, activated: authored::card_0378::RULES.activated, enters: authored::card_0378::RULES.enters, entry: authored::card_0378::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_0378::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bloodletter of Aclazotz", oracle_id: Some("469956a2-7cd4-4695-b8f4-c841526f160d"), mana_cost: "{1}{B}{B}{B}", type_line: "Creature — Vampire Demon", oracle_keywords: &["Flying"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0457::RULES.keywords, deck_limit: authored::card_0457::RULES.deck_limit }, effect: authored::card_0457::RULES.checked_effect(), triggers: authored::card_0457::RULES.triggers, activated: authored::card_0457::RULES.activated, enters: authored::card_0457::RULES.enters, entry: authored::card_0457::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 3, 0, 0, 0], generic: 1 }, rules: &authored::card_0457::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bloodthorn Flail", oracle_id: Some("01ab7724-1967-4da6-aebd-3729983d6a0e"), mana_cost: "{B}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0461::RULES.keywords, deck_limit: authored::card_0461::RULES.deck_limit }, effect: authored::card_0461::RULES.checked_effect(), triggers: authored::card_0461::RULES.triggers, activated: authored::card_0461::RULES.activated, enters: authored::card_0461::RULES.enters, entry: authored::card_0461::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_0461::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bonehoard Dracosaur", oracle_id: Some("7ba550a5-81fc-42c2-8df8-ad455d938605"), mana_cost: "{3}{R}{R}", type_line: "Creature — Dinosaur Dragon", oracle_keywords: &["Flying", "First strike", "Treasure"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0497::RULES.keywords, deck_limit: authored::card_0497::RULES.deck_limit }, effect: authored::card_0497::RULES.checked_effect(), triggers: authored::card_0497::RULES.triggers, activated: authored::card_0497::RULES.activated, enters: authored::card_0497::RULES.enters, entry: authored::card_0497::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_0497::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Brackish Blunder", oracle_id: Some("4ad34f85-a185-458a-a7a1-eb60f7efce5b"), mana_cost: "{1}{U}", type_line: "Instant", oracle_keywords: &["Explore"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0520::RULES.keywords, deck_limit: authored::card_0520::RULES.deck_limit }, effect: authored::card_0520::RULES.checked_effect(), triggers: authored::card_0520::RULES.triggers, activated: authored::card_0520::RULES.activated, enters: authored::card_0520::RULES.enters, entry: authored::card_0520::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_0520::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Braided Net", oracle_id: Some("86ef06b3-2049-494d-9ecb-ca14766d3b68"), mana_cost: "{2}{U}", type_line: "Artifact", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0521::RULES.keywords, deck_limit: authored::card_0521::RULES.deck_limit }, effect: authored::card_0521::RULES.checked_effect(), triggers: authored::card_0521::RULES.triggers, activated: authored::card_0521::RULES.activated, enters: authored::card_0521::RULES.enters, entry: authored::card_0521::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_0521::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Brass's Tunnel-Grinder", oracle_id: Some("af1553eb-4f9f-4335-9078-56649bd8d8fc"), mana_cost: "{2}{R}", type_line: "Legendary Artifact", oracle_keywords: &["Transform"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_0528::RULES.keywords, deck_limit: authored::card_0528::RULES.deck_limit }, effect: authored::card_0528::RULES.checked_effect(), triggers: authored::card_0528::RULES.triggers, activated: authored::card_0528::RULES.activated, enters: authored::card_0528::RULES.enters, entry: authored::card_0528::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_0528::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Brazen Blademaster", oracle_id: Some("43c92618-0aae-41f8-aa39-393e5d6b5ff7"), mana_cost: "{2}{R}", type_line: "Creature — Orc Pirate", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0532::RULES.keywords, deck_limit: authored::card_0532::RULES.deck_limit }, effect: authored::card_0532::RULES.checked_effect(), triggers: authored::card_0532::RULES.triggers, activated: authored::card_0532::RULES.activated, enters: authored::card_0532::RULES.enters, entry: authored::card_0532::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_0532::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Breeches, Eager Pillager", oracle_id: Some("15361770-c6dc-4db7-b745-aa03e4b866ea"), mana_cost: "{2}{R}", type_line: "Legendary Creature — Goblin Pirate", oracle_keywords: &["First strike", "Treasure"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_0541::RULES.keywords, deck_limit: authored::card_0541::RULES.deck_limit }, effect: authored::card_0541::RULES.checked_effect(), triggers: authored::card_0541::RULES.triggers, activated: authored::card_0541::RULES.activated, enters: authored::card_0541::RULES.enters, entry: authored::card_0541::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_0541::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bringer of the Last Gift", oracle_id: Some("0fb9a8a2-4331-4259-9460-a37397554962"), mana_cost: "{6}{B}{B}", type_line: "Creature — Vampire Demon", oracle_keywords: &["Flying"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0556::RULES.keywords, deck_limit: authored::card_0556::RULES.deck_limit }, effect: authored::card_0556::RULES.checked_effect(), triggers: authored::card_0556::RULES.triggers, activated: authored::card_0556::RULES.activated, enters: authored::card_0556::RULES.enters, entry: authored::card_0556::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 6 }, rules: &authored::card_0556::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Broodrage Mycoid", oracle_id: Some("eeba4706-b4f2-48f9-bcb1-e42a5fc68c40"), mana_cost: "{3}{B}", type_line: "Creature — Fungus", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0569::RULES.keywords, deck_limit: authored::card_0569::RULES.deck_limit }, effect: authored::card_0569::RULES.checked_effect(), triggers: authored::card_0569::RULES.triggers, activated: authored::card_0569::RULES.activated, enters: authored::card_0569::RULES.enters, entry: authored::card_0569::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_0569::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Buried Treasure", oracle_id: Some("56f5ed8d-ef53-4766-9ef3-1e24a10e267b"), mana_cost: "{2}", type_line: "Artifact — Treasure", oracle_keywords: &["Discover"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0588::RULES.keywords, deck_limit: authored::card_0588::RULES.deck_limit }, effect: authored::card_0588::RULES.checked_effect(), triggers: authored::card_0588::RULES.triggers, activated: authored::card_0588::RULES.activated, enters: authored::card_0588::RULES.enters, entry: authored::card_0588::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_0588::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Burning Sun Cavalry", oracle_id: Some("9da7e8b5-887d-4174-b7aa-982fd052fcd1"), mana_cost: "{1}{R}", type_line: "Creature — Human Knight", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0593::RULES.keywords, deck_limit: authored::card_0593::RULES.deck_limit }, effect: authored::card_0593::RULES.checked_effect(), triggers: authored::card_0593::RULES.triggers, activated: authored::card_0593::RULES.activated, enters: authored::card_0593::RULES.enters, entry: authored::card_0593::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_0593::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Calamitous Cave-In", oracle_id: Some("558135b3-babc-40b6-9d9d-57ab0965ee3d"), mana_cost: "{3}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0616::RULES.keywords, deck_limit: authored::card_0616::RULES.deck_limit }, effect: authored::card_0616::RULES.checked_effect(), triggers: authored::card_0616::RULES.triggers, activated: authored::card_0616::RULES.activated, enters: authored::card_0616::RULES.enters, entry: authored::card_0616::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_0616::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Canonized in Blood", oracle_id: Some("d491995f-e9b2-4187-852c-8a4c2495eaca"), mana_cost: "{1}{B}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0634::RULES.keywords, deck_limit: authored::card_0634::RULES.deck_limit }, effect: authored::card_0634::RULES.checked_effect(), triggers: authored::card_0634::RULES.triggers, activated: authored::card_0634::RULES.activated, enters: authored::card_0634::RULES.enters, entry: authored::card_0634::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_0634::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Caparocti Sunborn", oracle_id: Some("7f87a770-af47-4345-8dc1-0a1e8bae75c5"), mana_cost: "{2}{R}{W}", type_line: "Legendary Creature — Human Soldier", oracle_keywords: &["Discover"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_0639::RULES.keywords, deck_limit: authored::card_0639::RULES.deck_limit }, effect: authored::card_0639::RULES.checked_effect(), triggers: authored::card_0639::RULES.triggers, activated: authored::card_0639::RULES.activated, enters: authored::card_0639::RULES.enters, entry: authored::card_0639::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_0639::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Captain Storm, Cosmium Raider", oracle_id: Some("431e85e3-15e6-471b-ba71-6058394c9a96"), mana_cost: "{U}{R}", type_line: "Legendary Creature — Human Pirate", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_0648::RULES.keywords, deck_limit: authored::card_0648::RULES.deck_limit }, effect: authored::card_0648::RULES.checked_effect(), triggers: authored::card_0648::RULES.triggers, activated: authored::card_0648::RULES.activated, enters: authored::card_0648::RULES.enters, entry: authored::card_0648::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_0648::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Captivating Cave", oracle_id: Some("4c77767a-8133-43bc-b7a5-09a73259d354"), mana_cost: "", type_line: "Land — Cave", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0649::RULES.keywords, deck_limit: authored::card_0649::RULES.deck_limit }, effect: authored::card_0649::RULES.checked_effect(), triggers: authored::card_0649::RULES.triggers, activated: authored::card_0649::RULES.activated, enters: authored::card_0649::RULES.enters, entry: authored::card_0649::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_0649::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Careening Mine Cart", oracle_id: Some("c3775748-ff62-469f-916b-8e551ccce23c"), mana_cost: "{3}", type_line: "Artifact — Vehicle", oracle_keywords: &["Treasure", "Crew"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0651::RULES.keywords, deck_limit: authored::card_0651::RULES.deck_limit }, effect: authored::card_0651::RULES.checked_effect(), triggers: authored::card_0651::RULES.triggers, activated: authored::card_0651::RULES.activated, enters: authored::card_0651::RULES.enters, entry: authored::card_0651::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_0651::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cartographer's Companion", oracle_id: Some("460c0f0b-bbf4-4307-9b44-350175d83bfe"), mana_cost: "{3}", type_line: "Artifact Creature — Gnome", oracle_keywords: &["Explore"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0659::RULES.keywords, deck_limit: authored::card_0659::RULES.deck_limit }, effect: authored::card_0659::RULES.checked_effect(), triggers: authored::card_0659::RULES.triggers, activated: authored::card_0659::RULES.activated, enters: authored::card_0659::RULES.enters, entry: authored::card_0659::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_0659::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cavern Stomper", oracle_id: Some("94657522-9977-4d2b-8eb6-f1e64e82cd0f"), mana_cost: "{4}{G}{G}", type_line: "Creature — Dinosaur", oracle_keywords: &["Scry"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0689::RULES.keywords, deck_limit: authored::card_0689::RULES.deck_limit }, effect: authored::card_0689::RULES.checked_effect(), triggers: authored::card_0689::RULES.triggers, activated: authored::card_0689::RULES.activated, enters: authored::card_0689::RULES.enters, entry: authored::card_0689::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 4 }, rules: &authored::card_0689::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cavern of Souls", oracle_id: Some("89ca686a-7c72-4d8f-9290-e89635624a83"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0690::RULES.keywords, deck_limit: authored::card_0690::RULES.deck_limit }, effect: authored::card_0690::RULES.checked_effect(), triggers: authored::card_0690::RULES.triggers, activated: authored::card_0690::RULES.activated, enters: authored::card_0690::RULES.enters, entry: authored::card_0690::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_0690::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cavernous Maw", oracle_id: Some("952ab8fe-f7d3-4673-89de-8c6d3f8a081f"), mana_cost: "", type_line: "Land — Cave", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0691::RULES.keywords, deck_limit: authored::card_0691::RULES.deck_limit }, effect: authored::card_0691::RULES.checked_effect(), triggers: authored::card_0691::RULES.triggers, activated: authored::card_0691::RULES.activated, enters: authored::card_0691::RULES.enters, entry: authored::card_0691::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_0691::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cenote Scout", oracle_id: Some("ec3911c0-686f-4c78-838d-a683eed6c01c"), mana_cost: "{G}", type_line: "Creature — Merfolk Scout", oracle_keywords: &["Explore"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0698::RULES.keywords, deck_limit: authored::card_0698::RULES.deck_limit }, effect: authored::card_0698::RULES.checked_effect(), triggers: authored::card_0698::RULES.triggers, activated: authored::card_0698::RULES.activated, enters: authored::card_0698::RULES.enters, entry: authored::card_0698::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_0698::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Child of the Volcano", oracle_id: Some("701c8624-70d8-49df-84b1-d7b2a8e83552"), mana_cost: "{3}{R}", type_line: "Creature — Elemental", oracle_keywords: &["Trample"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0736::RULES.keywords, deck_limit: authored::card_0736::RULES.deck_limit }, effect: authored::card_0736::RULES.checked_effect(), triggers: authored::card_0736::RULES.triggers, activated: authored::card_0736::RULES.activated, enters: authored::card_0736::RULES.enters, entry: authored::card_0736::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_0736::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Chupacabra Echo", oracle_id: Some("68c56db4-c97a-4c1b-a6f6-096392488e21"), mana_cost: "{2}{B}{B}", type_line: "Creature — Beast Horror Spirit", oracle_keywords: &["Fathomless descent"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0750::RULES.keywords, deck_limit: authored::card_0750::RULES.deck_limit }, effect: authored::card_0750::RULES.checked_effect(), triggers: authored::card_0750::RULES.triggers, activated: authored::card_0750::RULES.activated, enters: authored::card_0750::RULES.enters, entry: authored::card_0750::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 2 }, rules: &authored::card_0750::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Clay-Fired Bricks", oracle_id: Some("90e1bcef-53af-4c08-b713-bf10dfcbd577"), mana_cost: "{1}{W}", type_line: "Artifact", oracle_keywords: &["Craft", "Transform"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0767::RULES.keywords, deck_limit: authored::card_0767::RULES.deck_limit }, effect: authored::card_0767::RULES.checked_effect(), triggers: authored::card_0767::RULES.triggers, activated: authored::card_0767::RULES.activated, enters: authored::card_0767::RULES.enters, entry: authored::card_0767::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_0767::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Coati Scavenger", oracle_id: Some("535f9bc6-9a07-4850-91eb-c00d06633e7e"), mana_cost: "{2}{G}", type_line: "Creature — Raccoon", oracle_keywords: &["Descend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0786::RULES.keywords, deck_limit: authored::card_0786::RULES.deck_limit }, effect: authored::card_0786::RULES.checked_effect(), triggers: authored::card_0786::RULES.triggers, activated: authored::card_0786::RULES.activated, enters: authored::card_0786::RULES.enters, entry: authored::card_0786::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_0786::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cogwork Wrestler", oracle_id: Some("db27e3f0-5750-4c4b-9da9-70c3ab627f9c"), mana_cost: "{U}", type_line: "Artifact Creature — Gnome", oracle_keywords: &["Flash"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0791::RULES.keywords, deck_limit: authored::card_0791::RULES.deck_limit }, effect: authored::card_0791::RULES.checked_effect(), triggers: authored::card_0791::RULES.triggers, activated: authored::card_0791::RULES.activated, enters: authored::card_0791::RULES.enters, entry: authored::card_0791::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_0791::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Colossadactyl", oracle_id: Some("34ff281a-f294-4351-9665-863a5b2e882b"), mana_cost: "{2}{G}{G}", type_line: "Creature — Dinosaur", oracle_keywords: &["Reach", "Trample"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0801::RULES.keywords, deck_limit: authored::card_0801::RULES.deck_limit }, effect: authored::card_0801::RULES.checked_effect(), triggers: authored::card_0801::RULES.triggers, activated: authored::card_0801::RULES.activated, enters: authored::card_0801::RULES.enters, entry: authored::card_0801::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 2 }, rules: &authored::card_0801::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Compass Gnome", oracle_id: Some("b64051c0-e791-4fcb-b79f-4287e1b06468"), mana_cost: "{2}", type_line: "Artifact Creature — Gnome", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0818::RULES.keywords, deck_limit: authored::card_0818::RULES.deck_limit }, effect: authored::card_0818::RULES.checked_effect(), triggers: authored::card_0818::RULES.triggers, activated: authored::card_0818::RULES.activated, enters: authored::card_0818::RULES.enters, entry: authored::card_0818::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_0818::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Confounding Riddle", oracle_id: Some("3df49c4d-a285-4826-824e-b742b0deed3a"), mana_cost: "{2}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0829::RULES.keywords, deck_limit: authored::card_0829::RULES.deck_limit }, effect: authored::card_0829::RULES.checked_effect(), triggers: authored::card_0829::RULES.triggers, activated: authored::card_0829::RULES.activated, enters: authored::card_0829::RULES.enters, entry: authored::card_0829::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_0829::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Contested Game Ball", oracle_id: Some("876c9620-216c-45dd-b8a6-b9e0cba63e3d"), mana_cost: "{2}", type_line: "Artifact", oracle_keywords: &["Treasure"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0840::RULES.keywords, deck_limit: authored::card_0840::RULES.deck_limit }, effect: authored::card_0840::RULES.checked_effect(), triggers: authored::card_0840::RULES.triggers, activated: authored::card_0840::RULES.activated, enters: authored::card_0840::RULES.enters, entry: authored::card_0840::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_0840::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Corpses of the Lost", oracle_id: Some("78bac92f-333f-4c43-bccf-03c3772ee99b"), mana_cost: "{2}{B}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0853::RULES.keywords, deck_limit: authored::card_0853::RULES.deck_limit }, effect: authored::card_0853::RULES.checked_effect(), triggers: authored::card_0853::RULES.triggers, activated: authored::card_0853::RULES.activated, enters: authored::card_0853::RULES.enters, entry: authored::card_0853::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_0853::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cosmium Blast", oracle_id: Some("52c96b5a-ce47-4bde-b530-0033b9bfd808"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0861::RULES.keywords, deck_limit: authored::card_0861::RULES.deck_limit }, effect: authored::card_0861::RULES.checked_effect(), triggers: authored::card_0861::RULES.triggers, activated: authored::card_0861::RULES.activated, enters: authored::card_0861::RULES.enters, entry: authored::card_0861::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_0861::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cosmium Confluence", oracle_id: Some("798aaf78-16d9-474b-a963-f5e9c39aae6e"), mana_cost: "{4}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0862::RULES.keywords, deck_limit: authored::card_0862::RULES.deck_limit }, effect: authored::card_0862::RULES.checked_effect(), triggers: authored::card_0862::RULES.triggers, activated: authored::card_0862::RULES.activated, enters: authored::card_0862::RULES.enters, entry: authored::card_0862::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_0862::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Council of Echoes", oracle_id: Some("7b513bd0-27df-45f3-a85f-1f0aba3cae48"), mana_cost: "{4}{U}{U}", type_line: "Creature — Spirit Advisor", oracle_keywords: &["Flying", "Descend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0867::RULES.keywords, deck_limit: authored::card_0867::RULES.deck_limit }, effect: authored::card_0867::RULES.checked_effect(), triggers: authored::card_0867::RULES.triggers, activated: authored::card_0867::RULES.activated, enters: authored::card_0867::RULES.enters, entry: authored::card_0867::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_0867::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Curator of Sun's Creation", oracle_id: Some("0e636c98-67c7-4f02-b909-5d43e276fa41"), mana_cost: "{3}{R}", type_line: "Creature — Human Artificer", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0928::RULES.keywords, deck_limit: authored::card_0928::RULES.deck_limit }, effect: authored::card_0928::RULES.checked_effect(), triggers: authored::card_0928::RULES.triggers, activated: authored::card_0928::RULES.activated, enters: authored::card_0928::RULES.enters, entry: authored::card_0928::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_0928::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Daring Discovery", oracle_id: Some("a9564593-b5a6-4a83-be1e-2af8caf647d7"), mana_cost: "{4}{R}", type_line: "Sorcery", oracle_keywords: &["Discover"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0959::RULES.keywords, deck_limit: authored::card_0959::RULES.deck_limit }, effect: authored::card_0959::RULES.checked_effect(), triggers: authored::card_0959::RULES.triggers, activated: authored::card_0959::RULES.activated, enters: authored::card_0959::RULES.enters, entry: authored::card_0959::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 4 }, rules: &authored::card_0959::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dauntless Dismantler", oracle_id: Some("7129bdec-83e0-4c1e-a87b-ac0da1a714b3"), mana_cost: "{1}{W}", type_line: "Creature — Human Artificer", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0975::RULES.keywords, deck_limit: authored::card_0975::RULES.deck_limit }, effect: authored::card_0975::RULES.checked_effect(), triggers: authored::card_0975::RULES.triggers, activated: authored::card_0975::RULES.activated, enters: authored::card_0975::RULES.enters, entry: authored::card_0975::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_0975::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dead Weight", oracle_id: Some("b1804304-fac1-4b19-a48d-6ade9407972a"), mana_cost: "{B}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_0992::RULES.keywords, deck_limit: authored::card_0992::RULES.deck_limit }, effect: authored::card_0992::RULES.checked_effect(), triggers: authored::card_0992::RULES.triggers, activated: authored::card_0992::RULES.activated, enters: authored::card_0992::RULES.enters, entry: authored::card_0992::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_0992::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deathcap Marionette", oracle_id: Some("6c4247d0-6dc8-4139-bbf5-c83dfdc7be1f"), mana_cost: "{1}{B}", type_line: "Creature — Fungus", oracle_keywords: &["Mill", "Deathtouch"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1006::RULES.keywords, deck_limit: authored::card_1006::RULES.deck_limit }, effect: authored::card_1006::RULES.checked_effect(), triggers: authored::card_1006::RULES.triggers, activated: authored::card_1006::RULES.activated, enters: authored::card_1006::RULES.enters, entry: authored::card_1006::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_1006::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deconstruction Hammer", oracle_id: Some("ccc2eb6d-21cf-45cf-b4e4-4b2a2517136a"), mana_cost: "{W}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1014::RULES.keywords, deck_limit: authored::card_1014::RULES.deck_limit }, effect: authored::card_1014::RULES.checked_effect(), triggers: authored::card_1014::RULES.triggers, activated: authored::card_1014::RULES.activated, enters: authored::card_1014::RULES.enters, entry: authored::card_1014::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_1014::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deep Goblin Skulltaker", oracle_id: Some("b7f56bbb-961a-4641-9446-7292ef188b1d"), mana_cost: "{2}{B}", type_line: "Creature — Goblin Warrior", oracle_keywords: &["Menace"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1019::RULES.keywords, deck_limit: authored::card_1019::RULES.deck_limit }, effect: authored::card_1019::RULES.checked_effect(), triggers: authored::card_1019::RULES.triggers, activated: authored::card_1019::RULES.activated, enters: authored::card_1019::RULES.enters, entry: authored::card_1019::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_1019::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deep-Cavern Bat", oracle_id: Some("e46f6644-6bf1-47b1-817c-906bd3eca99f"), mana_cost: "{1}{B}", type_line: "Creature — Bat", oracle_keywords: &["Flying", "Lifelink"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1020::RULES.keywords, deck_limit: authored::card_1020::RULES.deck_limit }, effect: authored::card_1020::RULES.checked_effect(), triggers: authored::card_1020::RULES.triggers, activated: authored::card_1020::RULES.activated, enters: authored::card_1020::RULES.enters, entry: authored::card_1020::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_1020::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deepfathom Echo", oracle_id: Some("0c0d6c7e-a7cc-49e0-bf84-3fc33dd10b90"), mana_cost: "{2}{G}{U}", type_line: "Creature — Merfolk Spirit", oracle_keywords: &["Explore"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1022::RULES.keywords, deck_limit: authored::card_1022::RULES.deck_limit }, effect: authored::card_1022::RULES.checked_effect(), triggers: authored::card_1022::RULES.triggers, activated: authored::card_1022::RULES.activated, enters: authored::card_1022::RULES.enters, entry: authored::card_1022::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_1022::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deeproot Pilgrimage", oracle_id: Some("188656d8-4ea8-4e58-88da-b010a16eb6f2"), mana_cost: "{1}{U}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1024::RULES.keywords, deck_limit: authored::card_1024::RULES.deck_limit }, effect: authored::card_1024::RULES.checked_effect(), triggers: authored::card_1024::RULES.triggers, activated: authored::card_1024::RULES.activated, enters: authored::card_1024::RULES.enters, entry: authored::card_1024::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_1024::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Defossilize", oracle_id: Some("d620de15-8141-4877-9330-8328a3fa85e1"), mana_cost: "{4}{B}", type_line: "Sorcery", oracle_keywords: &["Explore"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1031::RULES.keywords, deck_limit: authored::card_1031::RULES.deck_limit }, effect: authored::card_1031::RULES.checked_effect(), triggers: authored::card_1031::RULES.triggers, activated: authored::card_1031::RULES.activated, enters: authored::card_1031::RULES.enters, entry: authored::card_1031::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_1031::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Diamond Pick-Axe", oracle_id: Some("542e7d60-3fc8-46e2-8786-f7c8b3d4c979"), mana_cost: "{R}", type_line: "Artifact — Equipment", oracle_keywords: &["Indestructible", "Treasure", "Equip"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1069::RULES.keywords, deck_limit: authored::card_1069::RULES.deck_limit }, effect: authored::card_1069::RULES.checked_effect(), triggers: authored::card_1069::RULES.triggers, activated: authored::card_1069::RULES.activated, enters: authored::card_1069::RULES.enters, entry: authored::card_1069::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_1069::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Didact Echo", oracle_id: Some("8151668c-6459-41b5-9e57-bb47c3876b81"), mana_cost: "{4}{U}", type_line: "Creature — Spirit Cleric", oracle_keywords: &["Descend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1073::RULES.keywords, deck_limit: authored::card_1073::RULES.deck_limit }, effect: authored::card_1073::RULES.checked_effect(), triggers: authored::card_1073::RULES.triggers, activated: authored::card_1073::RULES.activated, enters: authored::card_1073::RULES.enters, entry: authored::card_1073::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_1073::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Digsite Conservator", oracle_id: Some("ced2ae56-988a-4c60-93d0-85a2261be72c"), mana_cost: "{2}", type_line: "Artifact Creature — Gnome", oracle_keywords: &["Discover"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1075::RULES.keywords, deck_limit: authored::card_1075::RULES.deck_limit }, effect: authored::card_1075::RULES.checked_effect(), triggers: authored::card_1075::RULES.triggers, activated: authored::card_1075::RULES.activated, enters: authored::card_1075::RULES.enters, entry: authored::card_1075::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_1075::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dinotomaton", oracle_id: Some("443f2272-6475-4966-8ca2-717d4cf208ee"), mana_cost: "{3}{R}", type_line: "Artifact Creature — Dinosaur Gnome", oracle_keywords: &["Menace"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1082::RULES.keywords, deck_limit: authored::card_1082::RULES.deck_limit }, effect: authored::card_1082::RULES.checked_effect(), triggers: authored::card_1082::RULES.triggers, activated: authored::card_1082::RULES.activated, enters: authored::card_1082::RULES.enters, entry: authored::card_1082::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_1082::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dire Flail", oracle_id: Some("5a043512-fa56-4361-bb92-0a0f229f34d3"), mana_cost: "{R}", type_line: "Artifact — Equipment", oracle_keywords: &["Craft", "Transform", "Equip"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1086::RULES.keywords, deck_limit: authored::card_1086::RULES.deck_limit }, effect: authored::card_1086::RULES.checked_effect(), triggers: authored::card_1086::RULES.triggers, activated: authored::card_1086::RULES.activated, enters: authored::card_1086::RULES.enters, entry: authored::card_1086::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_1086::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Disruptor Wanderglyph", oracle_id: Some("81dda1a8-72ac-4e69-8367-4f72c445197c"), mana_cost: "{4}", type_line: "Artifact Creature — Golem", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1097::RULES.keywords, deck_limit: authored::card_1097::RULES.deck_limit }, effect: authored::card_1097::RULES.checked_effect(), triggers: authored::card_1097::RULES.triggers, activated: authored::card_1097::RULES.activated, enters: authored::card_1097::RULES.enters, entry: authored::card_1097::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_1097::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Disturbed Slumber", oracle_id: Some("6a381297-ebce-403c-b1dc-b7405fa6902c"), mana_cost: "{1}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1102::RULES.keywords, deck_limit: authored::card_1102::RULES.deck_limit }, effect: authored::card_1102::RULES.checked_effect(), triggers: authored::card_1102::RULES.triggers, activated: authored::card_1102::RULES.activated, enters: authored::card_1102::RULES.enters, entry: authored::card_1102::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_1102::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dowsing Device", oracle_id: Some("2f4374f6-c695-4a5d-a6d6-0e41eaa587ca"), mana_cost: "{1}{R}", type_line: "Artifact", oracle_keywords: &["Transform"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1145::RULES.keywords, deck_limit: authored::card_1145::RULES.deck_limit }, effect: authored::card_1145::RULES.checked_effect(), triggers: authored::card_1145::RULES.triggers, activated: authored::card_1145::RULES.activated, enters: authored::card_1145::RULES.enters, entry: authored::card_1145::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_1145::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dreadmaw's Ire", oracle_id: Some("781d6981-d389-4677-9eaf-9c46c9192ed6"), mana_cost: "{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1176::RULES.keywords, deck_limit: authored::card_1176::RULES.deck_limit }, effect: authored::card_1176::RULES.checked_effect(), triggers: authored::card_1176::RULES.triggers, activated: authored::card_1176::RULES.activated, enters: authored::card_1176::RULES.enters, entry: authored::card_1176::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_1176::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dusk Rose Reliquary", oracle_id: Some("dca7102e-c020-4fdc-9b59-f186e3e615a5"), mana_cost: "{W}", type_line: "Artifact", oracle_keywords: &["Ward"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1205::RULES.keywords, deck_limit: authored::card_1205::RULES.deck_limit }, effect: authored::card_1205::RULES.checked_effect(), triggers: authored::card_1205::RULES.triggers, activated: authored::card_1205::RULES.activated, enters: authored::card_1205::RULES.enters, entry: authored::card_1205::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_1205::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Earthshaker Dreadmaw", oracle_id: Some("454cbc6a-b7f0-445e-842c-5db267917a18"), mana_cost: "{4}{G}{G}", type_line: "Creature — Dinosaur", oracle_keywords: &["Trample"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1245::RULES.keywords, deck_limit: authored::card_1245::RULES.deck_limit }, effect: authored::card_1245::RULES.checked_effect(), triggers: authored::card_1245::RULES.triggers, activated: authored::card_1245::RULES.activated, enters: authored::card_1245::RULES.enters, entry: authored::card_1245::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 4 }, rules: &authored::card_1245::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Echo of Dusk", oracle_id: Some("fd0980ae-eabf-45da-98e7-23d81bfa185a"), mana_cost: "{1}{B}", type_line: "Creature — Vampire Spirit", oracle_keywords: &["Descend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1249::RULES.keywords, deck_limit: authored::card_1249::RULES.deck_limit }, effect: authored::card_1249::RULES.checked_effect(), triggers: authored::card_1249::RULES.triggers, activated: authored::card_1249::RULES.activated, enters: authored::card_1249::RULES.enters, entry: authored::card_1249::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_1249::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Echoing Deeps", oracle_id: Some("2ef88214-f46d-473e-a55b-795a647e2f03"), mana_cost: "", type_line: "Land — Cave", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1252::RULES.keywords, deck_limit: authored::card_1252::RULES.deck_limit }, effect: authored::card_1252::RULES.checked_effect(), triggers: authored::card_1252::RULES.triggers, activated: authored::card_1252::RULES.activated, enters: authored::card_1252::RULES.enters, entry: authored::card_1252::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_1252::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Enterprising Scallywag", oracle_id: Some("97607bf5-ca7b-4b1b-963e-390faf6e413e"), mana_cost: "{1}{R}", type_line: "Creature — Goblin Pirate", oracle_keywords: &["Treasure"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1346::RULES.keywords, deck_limit: authored::card_1346::RULES.deck_limit }, effect: authored::card_1346::RULES.checked_effect(), triggers: authored::card_1346::RULES.triggers, activated: authored::card_1346::RULES.activated, enters: authored::card_1346::RULES.enters, entry: authored::card_1346::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_1346::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Envoy of Okinec Ahau", oracle_id: Some("ebc70734-bf1a-4754-8094-bcbb4db91f30"), mana_cost: "{2}{W}", type_line: "Creature — Cat Advisor", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1351::RULES.keywords, deck_limit: authored::card_1351::RULES.deck_limit }, effect: authored::card_1351::RULES.checked_effect(), triggers: authored::card_1351::RULES.triggers, activated: authored::card_1351::RULES.activated, enters: authored::card_1351::RULES.enters, entry: authored::card_1351::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_1351::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Etali's Favor", oracle_id: Some("df98b93b-0aa6-4bea-9d8d-798ebc795b0b"), mana_cost: "{2}{R}", type_line: "Enchantment — Aura", oracle_keywords: &["Discover", "Enchant"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1376::RULES.keywords, deck_limit: authored::card_1376::RULES.deck_limit }, effect: authored::card_1376::RULES.checked_effect(), triggers: authored::card_1376::RULES.triggers, activated: authored::card_1376::RULES.activated, enters: authored::card_1376::RULES.enters, entry: authored::card_1376::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_1376::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Explorer's Cache", oracle_id: Some("9fa0c9d1-2a63-41a8-8733-39bfaee4eb0a"), mana_cost: "{1}{G}", type_line: "Artifact", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1405::RULES.keywords, deck_limit: authored::card_1405::RULES.deck_limit }, effect: authored::card_1405::RULES.checked_effect(), triggers: authored::card_1405::RULES.triggers, activated: authored::card_1405::RULES.activated, enters: authored::card_1405::RULES.enters, entry: authored::card_1405::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_1405::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fabrication Foundry", oracle_id: Some("0bb20c36-689f-4a7c-80b5-a12bda821847"), mana_cost: "{1}{W}", type_line: "Artifact", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1422::RULES.keywords, deck_limit: authored::card_1422::RULES.deck_limit }, effect: authored::card_1422::RULES.checked_effect(), triggers: authored::card_1422::RULES.triggers, activated: authored::card_1422::RULES.activated, enters: authored::card_1422::RULES.enters, entry: authored::card_1422::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_1422::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Family Reunion", oracle_id: Some("8972de18-2c49-4162-a285-264a44c0e675"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1435::RULES.keywords, deck_limit: authored::card_1435::RULES.deck_limit }, effect: authored::card_1435::RULES.checked_effect(), triggers: authored::card_1435::RULES.triggers, activated: authored::card_1435::RULES.activated, enters: authored::card_1435::RULES.enters, entry: authored::card_1435::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_1435::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fanatical Offering", oracle_id: Some("3e5402bf-ce7b-4c23-9333-0acdcf349caf"), mana_cost: "{1}{B}", type_line: "Instant", oracle_keywords: &["Explore"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1439::RULES.keywords, deck_limit: authored::card_1439::RULES.deck_limit }, effect: authored::card_1439::RULES.checked_effect(), triggers: authored::card_1439::RULES.triggers, activated: authored::card_1439::RULES.activated, enters: authored::card_1439::RULES.enters, entry: authored::card_1439::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_1439::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Forgotten Monument", oracle_id: Some("71393988-ad6f-43fd-9978-c0de15ae8e87"), mana_cost: "", type_line: "Land — Cave", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1594::RULES.keywords, deck_limit: authored::card_1594::RULES.deck_limit }, effect: authored::card_1594::RULES.checked_effect(), triggers: authored::card_1594::RULES.triggers, activated: authored::card_1594::RULES.activated, enters: authored::card_1594::RULES.enters, entry: authored::card_1594::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_1594::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Frilled Cave-Wurm", oracle_id: Some("ac5294c6-bc79-4a0f-b8b3-52b554561e38"), mana_cost: "{3}{U}", type_line: "Creature — Salamander Wurm", oracle_keywords: &["Descend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1627::RULES.keywords, deck_limit: authored::card_1627::RULES.deck_limit }, effect: authored::card_1627::RULES.checked_effect(), triggers: authored::card_1627::RULES.triggers, activated: authored::card_1627::RULES.activated, enters: authored::card_1627::RULES.enters, entry: authored::card_1627::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_1627::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fungal Fortitude", oracle_id: Some("cf73d2e7-584f-41d0-8fc7-50d886dcf9fe"), mana_cost: "{1}{B}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant", "Flash"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1651::RULES.keywords, deck_limit: authored::card_1651::RULES.deck_limit }, effect: authored::card_1651::RULES.checked_effect(), triggers: authored::card_1651::RULES.triggers, activated: authored::card_1651::RULES.activated, enters: authored::card_1651::RULES.enters, entry: authored::card_1651::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_1651::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gargantuan Leech", oracle_id: Some("073f12d1-eaa1-4d08-bc1d-b216a3dc0c67"), mana_cost: "{7}{B}", type_line: "Creature — Leech", oracle_keywords: &["Lifelink"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1681::RULES.keywords, deck_limit: authored::card_1681::RULES.deck_limit }, effect: authored::card_1681::RULES.checked_effect(), triggers: authored::card_1681::RULES.triggers, activated: authored::card_1681::RULES.activated, enters: authored::card_1681::RULES.enters, entry: authored::card_1681::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 7 }, rules: &authored::card_1681::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Geological Appraiser", oracle_id: Some("a0a1cd2b-ed7c-4cce-8497-4873e1e5e3df"), mana_cost: "{2}{R}{R}", type_line: "Creature — Human Artificer", oracle_keywords: &["Discover"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1712::RULES.keywords, deck_limit: authored::card_1712::RULES.deck_limit }, effect: authored::card_1712::RULES.checked_effect(), triggers: authored::card_1712::RULES.triggers, activated: authored::card_1712::RULES.activated, enters: authored::card_1712::RULES.enters, entry: authored::card_1712::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 2 }, rules: &authored::card_1712::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Get Lost", oracle_id: Some("522dd417-364b-44ab-8ca9-fb55db5f26a6"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &["Explore"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1718::RULES.keywords, deck_limit: authored::card_1718::RULES.deck_limit }, effect: authored::card_1718::RULES.checked_effect(), triggers: authored::card_1718::RULES.triggers, activated: authored::card_1718::RULES.activated, enters: authored::card_1718::RULES.enters, entry: authored::card_1718::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_1718::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ghalta, Stampede Tyrant", oracle_id: Some("b8f16311-be5a-4648-b024-849a61dff0bc"), mana_cost: "{5}{G}{G}{G}", type_line: "Legendary Creature — Elder Dinosaur", oracle_keywords: &["Trample"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_1729::RULES.keywords, deck_limit: authored::card_1729::RULES.deck_limit }, effect: authored::card_1729::RULES.checked_effect(), triggers: authored::card_1729::RULES.triggers, activated: authored::card_1729::RULES.activated, enters: authored::card_1729::RULES.enters, entry: authored::card_1729::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 3, 0], generic: 5 }, rules: &authored::card_1729::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gishath, Sun's Avatar", oracle_id: Some("a311daab-40dc-4433-9ed8-feab7c558bbf"), mana_cost: "{5}{R}{G}{W}", type_line: "Legendary Creature — Dinosaur Avatar", oracle_keywords: &["Vigilance", "Haste", "Trample"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_1758::RULES.keywords, deck_limit: authored::card_1758::RULES.deck_limit }, effect: authored::card_1758::RULES.checked_effect(), triggers: authored::card_1758::RULES.triggers, activated: authored::card_1758::RULES.activated, enters: authored::card_1758::RULES.enters, entry: authored::card_1758::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 1, 0], generic: 5 }, rules: &authored::card_1758::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Glimpse the Core", oracle_id: Some("fa44fa48-d270-4f0f-b672-d63e1c1942ce"), mana_cost: "{1}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1782::RULES.keywords, deck_limit: authored::card_1782::RULES.deck_limit }, effect: authored::card_1782::RULES.checked_effect(), triggers: authored::card_1782::RULES.triggers, activated: authored::card_1782::RULES.activated, enters: authored::card_1782::RULES.enters, entry: authored::card_1782::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_1782::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Glorifier of Suffering", oracle_id: Some("07a8ca73-9890-4c87-8b39-fd9eaea5ef45"), mana_cost: "{2}{W}", type_line: "Creature — Vampire Soldier", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1788::RULES.keywords, deck_limit: authored::card_1788::RULES.deck_limit }, effect: authored::card_1788::RULES.checked_effect(), triggers: authored::card_1788::RULES.triggers, activated: authored::card_1788::RULES.activated, enters: authored::card_1788::RULES.enters, entry: authored::card_1788::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_1788::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Glowcap Lantern", oracle_id: Some("2034d41b-5e77-49a6-884e-d3a6017f84d0"), mana_cost: "{G}", type_line: "Artifact — Equipment", oracle_keywords: &["Explore", "Equip"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1791::RULES.keywords, deck_limit: authored::card_1791::RULES.deck_limit }, effect: authored::card_1791::RULES.checked_effect(), triggers: authored::card_1791::RULES.triggers, activated: authored::card_1791::RULES.activated, enters: authored::card_1791::RULES.enters, entry: authored::card_1791::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_1791::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Goblin Tomb Raider", oracle_id: Some("37ce95bb-8ff5-47b9-85e4-21be7a794940"), mana_cost: "{R}", type_line: "Creature — Goblin Pirate", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1811::RULES.keywords, deck_limit: authored::card_1811::RULES.deck_limit }, effect: authored::card_1811::RULES.checked_effect(), triggers: authored::card_1811::RULES.triggers, activated: authored::card_1811::RULES.activated, enters: authored::card_1811::RULES.enters, entry: authored::card_1811::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_1811::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Goldfury Strider", oracle_id: Some("7534d0b3-4211-4add-8e8d-370c033518d3"), mana_cost: "{4}{R}", type_line: "Artifact Creature — Golem", oracle_keywords: &["Trample"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1821::RULES.keywords, deck_limit: authored::card_1821::RULES.deck_limit }, effect: authored::card_1821::RULES.checked_effect(), triggers: authored::card_1821::RULES.triggers, activated: authored::card_1821::RULES.activated, enters: authored::card_1821::RULES.enters, entry: authored::card_1821::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 4 }, rules: &authored::card_1821::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Grasping Shadows", oracle_id: Some("522a4b02-24c7-45d2-9097-2803cc9fffad"), mana_cost: "{3}{B}", type_line: "Enchantment", oracle_keywords: &["Transform"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1850::RULES.keywords, deck_limit: authored::card_1850::RULES.deck_limit }, effect: authored::card_1850::RULES.checked_effect(), triggers: authored::card_1850::RULES.triggers, activated: authored::card_1850::RULES.activated, enters: authored::card_1850::RULES.enters, entry: authored::card_1850::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_1850::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Greedy Freebooter", oracle_id: Some("d4a9d63a-5a8a-4f51-9e49-43d6dc3234b1"), mana_cost: "{B}", type_line: "Creature — Human Pirate", oracle_keywords: &["Treasure", "Scry"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1869::RULES.keywords, deck_limit: authored::card_1869::RULES.deck_limit }, effect: authored::card_1869::RULES.checked_effect(), triggers: authored::card_1869::RULES.triggers, activated: authored::card_1869::RULES.activated, enters: authored::card_1869::RULES.enters, entry: authored::card_1869::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_1869::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Growing Rites of Itlimoc", oracle_id: Some("ea9c459a-6047-43aa-968f-a582be4000e8"), mana_cost: "{2}{G}", type_line: "Legendary Enchantment", oracle_keywords: &["Transform"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_1890::RULES.keywords, deck_limit: authored::card_1890::RULES.deck_limit }, effect: authored::card_1890::RULES.checked_effect(), triggers: authored::card_1890::RULES.triggers, activated: authored::card_1890::RULES.activated, enters: authored::card_1890::RULES.enters, entry: authored::card_1890::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_1890::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Guardian of the Great Door", oracle_id: Some("18ba355d-a25f-4a5d-b734-11739b0b86af"), mana_cost: "{W}{W}", type_line: "Creature — Angel", oracle_keywords: &["Flying"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_1900::RULES.keywords, deck_limit: authored::card_1900::RULES.deck_limit }, effect: authored::card_1900::RULES.checked_effect(), triggers: authored::card_1900::RULES.triggers, activated: authored::card_1900::RULES.activated, enters: authored::card_1900::RULES.enters, entry: authored::card_1900::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_1900::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Helping Hand", oracle_id: Some("170a5dbc-6a43-4715-9501-178b1eb7b08c"), mana_cost: "{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2003::RULES.keywords, deck_limit: authored::card_2003::RULES.deck_limit }, effect: authored::card_2003::RULES.checked_effect(), triggers: authored::card_2003::RULES.triggers, activated: authored::card_2003::RULES.activated, enters: authored::card_2003::RULES.enters, entry: authored::card_2003::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_2003::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hermitic Nautilus", oracle_id: Some("6bda307b-1508-4582-952b-c690db85e045"), mana_cost: "{1}{U}", type_line: "Artifact Creature — Nautilus", oracle_keywords: &["Vigilance"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2013::RULES.keywords, deck_limit: authored::card_2013::RULES.deck_limit }, effect: authored::card_2013::RULES.checked_effect(), triggers: authored::card_2013::RULES.triggers, activated: authored::card_2013::RULES.activated, enters: authored::card_2013::RULES.enters, entry: authored::card_2013::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_2013::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hidden Cataract", oracle_id: Some("927979d7-9b5c-4448-aef0-baf2907a89f1"), mana_cost: "", type_line: "Land — Cave", oracle_keywords: &["Discover"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2025::RULES.keywords, deck_limit: authored::card_2025::RULES.deck_limit }, effect: authored::card_2025::RULES.checked_effect(), triggers: authored::card_2025::RULES.triggers, activated: authored::card_2025::RULES.activated, enters: authored::card_2025::RULES.enters, entry: authored::card_2025::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_2025::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hidden Courtyard", oracle_id: Some("e19d5071-4ea1-4883-b067-a21e553f96e0"), mana_cost: "", type_line: "Land — Cave", oracle_keywords: &["Discover"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2026::RULES.keywords, deck_limit: authored::card_2026::RULES.deck_limit }, effect: authored::card_2026::RULES.checked_effect(), triggers: authored::card_2026::RULES.triggers, activated: authored::card_2026::RULES.activated, enters: authored::card_2026::RULES.enters, entry: authored::card_2026::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_2026::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hidden Necropolis", oracle_id: Some("f780ee53-62b0-4c32-b5b7-047651f48e5f"), mana_cost: "", type_line: "Land — Cave", oracle_keywords: &["Discover"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2029::RULES.keywords, deck_limit: authored::card_2029::RULES.deck_limit }, effect: authored::card_2029::RULES.checked_effect(), triggers: authored::card_2029::RULES.triggers, activated: authored::card_2029::RULES.activated, enters: authored::card_2029::RULES.enters, entry: authored::card_2029::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_2029::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hidden Nursery", oracle_id: Some("1a26e2d6-6bfc-4cdc-9bd6-8b37a9be2961"), mana_cost: "", type_line: "Land — Cave", oracle_keywords: &["Discover"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2030::RULES.keywords, deck_limit: authored::card_2030::RULES.deck_limit }, effect: authored::card_2030::RULES.checked_effect(), triggers: authored::card_2030::RULES.triggers, activated: authored::card_2030::RULES.activated, enters: authored::card_2030::RULES.enters, entry: authored::card_2030::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_2030::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hidden Volcano", oracle_id: Some("a1c7cd7a-0795-4135-b787-effeb981d95b"), mana_cost: "", type_line: "Land — Cave", oracle_keywords: &["Discover"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2031::RULES.keywords, deck_limit: authored::card_2031::RULES.deck_limit }, effect: authored::card_2031::RULES.checked_effect(), triggers: authored::card_2031::RULES.triggers, activated: authored::card_2031::RULES.activated, enters: authored::card_2031::RULES.enters, entry: authored::card_2031::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_2031::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hit the Mother Lode", oracle_id: Some("a49900b3-cc34-428f-806d-71861dc8059d"), mana_cost: "{4}{R}{R}{R}", type_line: "Sorcery", oracle_keywords: &["Treasure", "Discover"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2049::RULES.keywords, deck_limit: authored::card_2049::RULES.deck_limit }, effect: authored::card_2049::RULES.checked_effect(), triggers: authored::card_2049::RULES.triggers, activated: authored::card_2049::RULES.activated, enters: authored::card_2049::RULES.enters, entry: authored::card_2049::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 3, 0, 0], generic: 4 }, rules: &authored::card_2049::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hotfoot Gnome", oracle_id: Some("3efb64a4-04f6-4b78-be1c-5b6320c02a71"), mana_cost: "{2}{R}", type_line: "Artifact Creature — Gnome", oracle_keywords: &["Haste"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2078::RULES.keywords, deck_limit: authored::card_2078::RULES.deck_limit }, effect: authored::card_2078::RULES.checked_effect(), triggers: authored::card_2078::RULES.triggers, activated: authored::card_2078::RULES.activated, enters: authored::card_2078::RULES.enters, entry: authored::card_2078::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_2078::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hoverstone Pilgrim", oracle_id: Some("64399663-2c1e-447e-a3ed-c49ebd9f2231"), mana_cost: "{5}", type_line: "Artifact Creature — Golem", oracle_keywords: &["Flying", "Ward"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2084::RULES.keywords, deck_limit: authored::card_2084::RULES.deck_limit }, effect: authored::card_2084::RULES.checked_effect(), triggers: authored::card_2084::RULES.triggers, activated: authored::card_2084::RULES.activated, enters: authored::card_2084::RULES.enters, entry: authored::card_2084::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_2084::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Huatli's Final Strike", oracle_id: Some("20acb8df-2ea0-48b0-8dcf-54dd0e1f8db8"), mana_cost: "{2}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2089::RULES.keywords, deck_limit: authored::card_2089::RULES.deck_limit }, effect: authored::card_2089::RULES.checked_effect(), triggers: authored::card_2089::RULES.triggers, activated: authored::card_2089::RULES.activated, enters: authored::card_2089::RULES.enters, entry: authored::card_2089::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_2089::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Huatli, Poet of Unity", oracle_id: Some("2e6ed3e6-d2b8-4b75-b7e1-0773da4987a1"), mana_cost: "{2}{G}", type_line: "Legendary Creature — Human Warrior Bard", oracle_keywords: &["Transform"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2090::RULES.keywords, deck_limit: authored::card_2090::RULES.deck_limit }, effect: authored::card_2090::RULES.checked_effect(), triggers: authored::card_2090::RULES.triggers, activated: authored::card_2090::RULES.activated, enters: authored::card_2090::RULES.enters, entry: authored::card_2090::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_2090::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hulking Raptor", oracle_id: Some("9f2e7533-cfc1-4dd8-a9b8-09cdc712ef2f"), mana_cost: "{2}{G}{G}", type_line: "Creature — Dinosaur", oracle_keywords: &["Ward"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2093::RULES.keywords, deck_limit: authored::card_2093::RULES.deck_limit }, effect: authored::card_2093::RULES.checked_effect(), triggers: authored::card_2093::RULES.triggers, activated: authored::card_2093::RULES.activated, enters: authored::card_2093::RULES.enters, entry: authored::card_2093::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 2 }, rules: &authored::card_2093::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hunter's Blowgun", oracle_id: Some("a0292e0b-7bb3-46d3-a29f-b54bce5b20f0"), mana_cost: "{1}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2105::RULES.keywords, deck_limit: authored::card_2105::RULES.deck_limit }, effect: authored::card_2105::RULES.checked_effect(), triggers: authored::card_2105::RULES.triggers, activated: authored::card_2105::RULES.activated, enters: authored::card_2105::RULES.enters, entry: authored::card_2105::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_2105::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hurl into History", oracle_id: Some("016718df-2eb5-499f-adea-18231c0375b3"), mana_cost: "{3}{U}{U}", type_line: "Instant", oracle_keywords: &["Discover"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2107::RULES.keywords, deck_limit: authored::card_2107::RULES.deck_limit }, effect: authored::card_2107::RULES.checked_effect(), triggers: authored::card_2107::RULES.triggers, activated: authored::card_2107::RULES.activated, enters: authored::card_2107::RULES.enters, entry: authored::card_2107::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_2107::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Idol of the Deep King", oracle_id: Some("e7ba349e-b9c1-4373-b79f-755688138b7c"), mana_cost: "{2}{R}", type_line: "Artifact", oracle_keywords: &["Craft", "Transform", "Flash"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2130::RULES.keywords, deck_limit: authored::card_2130::RULES.deck_limit }, effect: authored::card_2130::RULES.checked_effect(), triggers: authored::card_2130::RULES.triggers, activated: authored::card_2130::RULES.activated, enters: authored::card_2130::RULES.enters, entry: authored::card_2130::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_2130::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "In the Presence of Ages", oracle_id: Some("142a960c-4d8e-4b3b-a0db-435c22df8f92"), mana_cost: "{2}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2155::RULES.keywords, deck_limit: authored::card_2155::RULES.deck_limit }, effect: authored::card_2155::RULES.checked_effect(), triggers: authored::card_2155::RULES.triggers, activated: authored::card_2155::RULES.activated, enters: authored::card_2155::RULES.enters, entry: authored::card_2155::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_2155::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Inti, Seneschal of the Sun", oracle_id: Some("176f5ba8-6e7b-4234-a298-b6164f51656f"), mana_cost: "{1}{R}", type_line: "Legendary Creature — Human Knight", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2197::RULES.keywords, deck_limit: authored::card_2197::RULES.deck_limit }, effect: authored::card_2197::RULES.checked_effect(), triggers: authored::card_2197::RULES.triggers, activated: authored::card_2197::RULES.activated, enters: authored::card_2197::RULES.enters, entry: authored::card_2197::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_2197::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Intrepid Paleontologist", oracle_id: Some("d6026309-aae9-43e7-938b-69db7af7139c"), mana_cost: "{1}{G}", type_line: "Creature — Human Druid", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2203::RULES.keywords, deck_limit: authored::card_2203::RULES.deck_limit }, effect: authored::card_2203::RULES.checked_effect(), triggers: authored::card_2203::RULES.triggers, activated: authored::card_2203::RULES.activated, enters: authored::card_2203::RULES.enters, entry: authored::card_2203::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_2203::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Inverted Iceberg", oracle_id: Some("3feedc63-173e-4713-8e96-8f1c9576055f"), mana_cost: "{1}{U}", type_line: "Artifact", oracle_keywords: &["Craft", "Transform", "Mill"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2215::RULES.keywords, deck_limit: authored::card_2215::RULES.deck_limit }, effect: authored::card_2215::RULES.checked_effect(), triggers: authored::card_2215::RULES.triggers, activated: authored::card_2215::RULES.activated, enters: authored::card_2215::RULES.enters, entry: authored::card_2215::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_2215::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ironpaw Aspirant", oracle_id: Some("fab5f694-4a9c-4e72-b164-f236e8212ff7"), mana_cost: "{1}{W}", type_line: "Creature — Cat Warrior", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2236::RULES.keywords, deck_limit: authored::card_2236::RULES.deck_limit }, effect: authored::card_2236::RULES.checked_effect(), triggers: authored::card_2236::RULES.triggers, activated: authored::card_2236::RULES.activated, enters: authored::card_2236::RULES.enters, entry: authored::card_2236::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_2236::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Itzquinth, Firstborn of Gishath", oracle_id: Some("f976a244-1240-4430-9182-bb8d6d932ea0"), mana_cost: "{R}{G}", type_line: "Legendary Creature — Dinosaur", oracle_keywords: &["Haste"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2242::RULES.keywords, deck_limit: authored::card_2242::RULES.deck_limit }, effect: authored::card_2242::RULES.checked_effect(), triggers: authored::card_2242::RULES.triggers, activated: authored::card_2242::RULES.activated, enters: authored::card_2242::RULES.enters, entry: authored::card_2242::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 0 }, rules: &authored::card_2242::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ixalli's Lorekeeper", oracle_id: Some("a3ce0fa9-8742-4e2c-a8a0-00fc009f998a"), mana_cost: "{G}", type_line: "Creature — Human Druid", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2243::RULES.keywords, deck_limit: authored::card_2243::RULES.deck_limit }, effect: authored::card_2243::RULES.checked_effect(), triggers: authored::card_2243::RULES.triggers, activated: authored::card_2243::RULES.activated, enters: authored::card_2243::RULES.enters, entry: authored::card_2243::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_2243::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Jade Seedstones", oracle_id: Some("fa2c984a-6bc1-4ec8-93d7-87f9f06b841e"), mana_cost: "{3}{G}", type_line: "Artifact", oracle_keywords: &["Craft", "Transform"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2252::RULES.keywords, deck_limit: authored::card_2252::RULES.deck_limit }, effect: authored::card_2252::RULES.checked_effect(), triggers: authored::card_2252::RULES.triggers, activated: authored::card_2252::RULES.activated, enters: authored::card_2252::RULES.enters, entry: authored::card_2252::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_2252::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Jadelight Spelunker", oracle_id: Some("0a72d6cd-b4a7-4c42-90ba-a14f1733d00e"), mana_cost: "{X}{G}", type_line: "Creature — Merfolk Scout", oracle_keywords: &["Explore"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2255::RULES.keywords, deck_limit: authored::card_2255::RULES.deck_limit }, effect: authored::card_2255::RULES.checked_effect(), triggers: authored::card_2255::RULES.triggers, activated: authored::card_2255::RULES.activated, enters: authored::card_2255::RULES.enters, entry: authored::card_2255::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_2255::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Join the Dead", oracle_id: Some("b153fc70-0312-4856-befd-bb6b9a04a26e"), mana_cost: "{1}{B}{B}", type_line: "Instant", oracle_keywords: &["Descend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2284::RULES.keywords, deck_limit: authored::card_2284::RULES.deck_limit }, effect: authored::card_2284::RULES.checked_effect(), triggers: authored::card_2284::RULES.triggers, activated: authored::card_2284::RULES.activated, enters: authored::card_2284::RULES.enters, entry: authored::card_2284::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 1 }, rules: &authored::card_2284::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kaslem's Stonetree", oracle_id: Some("1ac3e4bc-1678-4280-a071-3dbc8ef4a2bf"), mana_cost: "{2}{G}", type_line: "Artifact", oracle_keywords: &["Craft", "Transform"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2321::RULES.keywords, deck_limit: authored::card_2321::RULES.deck_limit }, effect: authored::card_2321::RULES.checked_effect(), triggers: authored::card_2321::RULES.triggers, activated: authored::card_2321::RULES.activated, enters: authored::card_2321::RULES.enters, entry: authored::card_2321::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_2321::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kellan, Daring Traveler", oracle_id: Some("7af69a44-e958-42e5-9d65-75e53a601e96"), mana_cost: "{1}{W}", type_line: "Legendary Creature — Human Faerie Scout", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2339::RULES.keywords, deck_limit: authored::card_2339::RULES.deck_limit }, effect: authored::card_2339::RULES.checked_effect(), triggers: authored::card_2339::RULES.triggers, activated: authored::card_2339::RULES.activated, enters: authored::card_2339::RULES.enters, entry: authored::card_2339::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_2339::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kinjalli's Dawnrunner", oracle_id: Some("b6565da9-773c-49b1-85f5-e34f07ba84cb"), mana_cost: "{2}{W}", type_line: "Creature — Human Scout", oracle_keywords: &["Explore", "Double strike"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2363::RULES.keywords, deck_limit: authored::card_2363::RULES.deck_limit }, effect: authored::card_2363::RULES.checked_effect(), triggers: authored::card_2363::RULES.triggers, activated: authored::card_2363::RULES.activated, enters: authored::card_2363::RULES.enters, entry: authored::card_2363::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_2363::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kitesail Larcenist", oracle_id: Some("2452be47-cc23-47f7-a3a1-fec900bb0119"), mana_cost: "{2}{U}", type_line: "Creature — Human Pirate", oracle_keywords: &["Flying", "Ward"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2375::RULES.keywords, deck_limit: authored::card_2375::RULES.deck_limit }, effect: authored::card_2375::RULES.checked_effect(), triggers: authored::card_2375::RULES.triggers, activated: authored::card_2375::RULES.activated, enters: authored::card_2375::RULES.enters, entry: authored::card_2375::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_2375::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kutzil's Flanker", oracle_id: Some("ba557e19-a409-4c02-a9ac-a8fb77762e43"), mana_cost: "{2}{W}", type_line: "Creature — Cat Warrior", oracle_keywords: &["Flash", "Scry"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2423::RULES.keywords, deck_limit: authored::card_2423::RULES.deck_limit }, effect: authored::card_2423::RULES.checked_effect(), triggers: authored::card_2423::RULES.triggers, activated: authored::card_2423::RULES.activated, enters: authored::card_2423::RULES.enters, entry: authored::card_2423::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_2423::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kutzil, Malamet Exemplar", oracle_id: Some("3233af43-7826-4895-b67e-03c6102c2cd5"), mana_cost: "{1}{G}{W}", type_line: "Legendary Creature — Cat Warrior", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2424::RULES.keywords, deck_limit: authored::card_2424::RULES.deck_limit }, effect: authored::card_2424::RULES.checked_effect(), triggers: authored::card_2424::RULES.triggers, activated: authored::card_2424::RULES.activated, enters: authored::card_2424::RULES.enters, entry: authored::card_2424::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_2424::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lodestone Needle", oracle_id: Some("f429ca15-c578-4c1d-a604-fd5509c92dba"), mana_cost: "{1}{U}", type_line: "Artifact", oracle_keywords: &["Craft", "Transform", "Flash"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2536::RULES.keywords, deck_limit: authored::card_2536::RULES.deck_limit }, effect: authored::card_2536::RULES.checked_effect(), triggers: authored::card_2536::RULES.triggers, activated: authored::card_2536::RULES.activated, enters: authored::card_2536::RULES.enters, entry: authored::card_2536::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_2536::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Magmatic Galleon", oracle_id: Some("59322432-591a-4e8d-aff5-12ca1feb1028"), mana_cost: "{3}{R}{R}", type_line: "Artifact — Vehicle", oracle_keywords: &["Treasure", "Crew"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2623::RULES.keywords, deck_limit: authored::card_2623::RULES.deck_limit }, effect: authored::card_2623::RULES.checked_effect(), triggers: authored::card_2623::RULES.triggers, activated: authored::card_2623::RULES.activated, enters: authored::card_2623::RULES.enters, entry: authored::card_2623::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_2623::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Malamet Battle Glyph", oracle_id: Some("483a0caa-e912-41e9-aaa3-bcea9369ec06"), mana_cost: "{G}", type_line: "Sorcery", oracle_keywords: &["Fight"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2636::RULES.keywords, deck_limit: authored::card_2636::RULES.deck_limit }, effect: authored::card_2636::RULES.checked_effect(), triggers: authored::card_2636::RULES.triggers, activated: authored::card_2636::RULES.activated, enters: authored::card_2636::RULES.enters, entry: authored::card_2636::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_2636::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Malamet Brawler", oracle_id: Some("06905dfb-b2df-4849-8848-fd3c964aa8c9"), mana_cost: "{1}{G}", type_line: "Creature — Cat Warrior", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2637::RULES.keywords, deck_limit: authored::card_2637::RULES.deck_limit }, effect: authored::card_2637::RULES.checked_effect(), triggers: authored::card_2637::RULES.triggers, activated: authored::card_2637::RULES.activated, enters: authored::card_2637::RULES.enters, entry: authored::card_2637::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_2637::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Malamet Scythe", oracle_id: Some("99c5630e-cc04-4203-9006-3bc6a6807762"), mana_cost: "{2}{G}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip", "Flash"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2638::RULES.keywords, deck_limit: authored::card_2638::RULES.deck_limit }, effect: authored::card_2638::RULES.checked_effect(), triggers: authored::card_2638::RULES.triggers, activated: authored::card_2638::RULES.activated, enters: authored::card_2638::RULES.enters, entry: authored::card_2638::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_2638::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Malamet Veteran", oracle_id: Some("25a9c864-59c6-4230-a234-bf78bf1ef24c"), mana_cost: "{4}{G}", type_line: "Creature — Cat Warrior", oracle_keywords: &["Descend", "Trample"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2639::RULES.keywords, deck_limit: authored::card_2639::RULES.deck_limit }, effect: authored::card_2639::RULES.checked_effect(), triggers: authored::card_2639::RULES.triggers, activated: authored::card_2639::RULES.activated, enters: authored::card_2639::RULES.enters, entry: authored::card_2639::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_2639::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Malamet War Scribe", oracle_id: Some("8978a30a-7918-4851-92ef-f40fdf90c379"), mana_cost: "{3}{W}{W}", type_line: "Creature — Cat Warrior", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2640::RULES.keywords, deck_limit: authored::card_2640::RULES.deck_limit }, effect: authored::card_2640::RULES.checked_effect(), triggers: authored::card_2640::RULES.triggers, activated: authored::card_2640::RULES.activated, enters: authored::card_2640::RULES.enters, entry: authored::card_2640::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_2640::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Malcolm, Alluring Scoundrel", oracle_id: Some("3bba3b36-f8d7-4fd6-892a-797226210b6e"), mana_cost: "{1}{U}", type_line: "Legendary Creature — Siren Pirate", oracle_keywords: &["Flying", "Flash"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2642::RULES.keywords, deck_limit: authored::card_2642::RULES.deck_limit }, effect: authored::card_2642::RULES.checked_effect(), triggers: authored::card_2642::RULES.triggers, activated: authored::card_2642::RULES.activated, enters: authored::card_2642::RULES.enters, entry: authored::card_2642::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_2642::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Malicious Eclipse", oracle_id: Some("5beb8d6e-d3c1-46a5-8516-d6bf66413cff"), mana_cost: "{1}{B}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2646::RULES.keywords, deck_limit: authored::card_2646::RULES.deck_limit }, effect: authored::card_2646::RULES.checked_effect(), triggers: authored::card_2646::RULES.triggers, activated: authored::card_2646::RULES.activated, enters: authored::card_2646::RULES.enters, entry: authored::card_2646::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 1 }, rules: &authored::card_2646::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Marauding Brinefang", oracle_id: Some("cbbd507e-06da-4b47-befc-61db8c92539e"), mana_cost: "{5}{U}{U}", type_line: "Creature — Dinosaur", oracle_keywords: &["Islandcycling", "Landcycling", "Ward", "Typecycling", "Cycling"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2656::RULES.keywords, deck_limit: authored::card_2656::RULES.deck_limit }, effect: authored::card_2656::RULES.checked_effect(), triggers: authored::card_2656::RULES.triggers, activated: authored::card_2656::RULES.activated, enters: authored::card_2656::RULES.enters, entry: authored::card_2656::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_2656::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Market Gnome", oracle_id: Some("12fa17b2-158e-4d53-897f-81111f912b00"), mana_cost: "{W}", type_line: "Artifact Creature — Gnome", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2666::RULES.keywords, deck_limit: authored::card_2666::RULES.deck_limit }, effect: authored::card_2666::RULES.checked_effect(), triggers: authored::card_2666::RULES.triggers, activated: authored::card_2666::RULES.activated, enters: authored::card_2666::RULES.enters, entry: authored::card_2666::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_2666::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Master's Guide-Mural", oracle_id: Some("2dfdd358-e3cd-4bf5-871b-37689b7951e9"), mana_cost: "{3}{W}{U}", type_line: "Artifact", oracle_keywords: &["Craft", "Transform"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2683::RULES.keywords, deck_limit: authored::card_2683::RULES.deck_limit }, effect: authored::card_2683::RULES.checked_effect(), triggers: authored::card_2683::RULES.triggers, activated: authored::card_2683::RULES.activated, enters: authored::card_2683::RULES.enters, entry: authored::card_2683::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [1, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_2683::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Matzalantli, the Great Door", oracle_id: Some("16182e01-22ff-4786-985d-919b47c4aa4d"), mana_cost: "{3}", type_line: "Legendary Artifact", oracle_keywords: &["Transform"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2688::RULES.keywords, deck_limit: authored::card_2688::RULES.deck_limit }, effect: authored::card_2688::RULES.checked_effect(), triggers: authored::card_2688::RULES.triggers, activated: authored::card_2688::RULES.activated, enters: authored::card_2688::RULES.enters, entry: authored::card_2688::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_2688::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mephitic Draught", oracle_id: Some("05da6b06-fb5f-41e8-b0a2-d949646e36d9"), mana_cost: "{1}{B}", type_line: "Artifact", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2721::RULES.keywords, deck_limit: authored::card_2721::RULES.deck_limit }, effect: authored::card_2721::RULES.checked_effect(), triggers: authored::card_2721::RULES.triggers, activated: authored::card_2721::RULES.activated, enters: authored::card_2721::RULES.enters, entry: authored::card_2721::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_2721::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Merfolk Cave-Diver", oracle_id: Some("2f1019df-3e76-446c-ba33-f9dfe56b10bf"), mana_cost: "{2}{U}", type_line: "Creature — Merfolk Scout", oracle_keywords: &["Explore"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2724::RULES.keywords, deck_limit: authored::card_2724::RULES.deck_limit }, effect: authored::card_2724::RULES.checked_effect(), triggers: authored::card_2724::RULES.triggers, activated: authored::card_2724::RULES.activated, enters: authored::card_2724::RULES.enters, entry: authored::card_2724::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_2724::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Might of the Ancestors", oracle_id: Some("5e4107ce-8450-4501-9cb3-a6344ef320f1"), mana_cost: "{2}{W}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2750::RULES.keywords, deck_limit: authored::card_2750::RULES.deck_limit }, effect: authored::card_2750::RULES.checked_effect(), triggers: authored::card_2750::RULES.triggers, activated: authored::card_2750::RULES.activated, enters: authored::card_2750::RULES.enters, entry: authored::card_2750::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_2750::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Miner's Guidewing", oracle_id: Some("eb161d0b-e534-463c-b1d1-7210bfba5d28"), mana_cost: "{W}", type_line: "Creature — Bird", oracle_keywords: &["Flying", "Vigilance", "Explore"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2774::RULES.keywords, deck_limit: authored::card_2774::RULES.deck_limit }, effect: authored::card_2774::RULES.checked_effect(), triggers: authored::card_2774::RULES.triggers, activated: authored::card_2774::RULES.activated, enters: authored::card_2774::RULES.enters, entry: authored::card_2774::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_2774::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mineshaft Spider", oracle_id: Some("e5aa32b6-2eaf-4b48-81cc-cd3db976513d"), mana_cost: "{3}{G}", type_line: "Creature — Spider", oracle_keywords: &["Reach", "Mill"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2775::RULES.keywords, deck_limit: authored::card_2775::RULES.deck_limit }, effect: authored::card_2775::RULES.checked_effect(), triggers: authored::card_2775::RULES.triggers, activated: authored::card_2775::RULES.activated, enters: authored::card_2775::RULES.enters, entry: authored::card_2775::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_2775::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Molten Collapse", oracle_id: Some("f0d1636e-6f80-44fe-869a-1749ab249815"), mana_cost: "{B}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2814::RULES.keywords, deck_limit: authored::card_2814::RULES.deck_limit }, effect: authored::card_2814::RULES.checked_effect(), triggers: authored::card_2814::RULES.triggers, activated: authored::card_2814::RULES.activated, enters: authored::card_2814::RULES.enters, entry: authored::card_2814::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 0 }, rules: &authored::card_2814::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nicanzil, Current Conductor", oracle_id: Some("4cb86fb6-3e06-4c67-aee0-d5952178f664"), mana_cost: "{G}{U}", type_line: "Legendary Creature — Merfolk Scout", oracle_keywords: &["Explore"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2931::RULES.keywords, deck_limit: authored::card_2931::RULES.deck_limit }, effect: authored::card_2931::RULES.checked_effect(), triggers: authored::card_2931::RULES.triggers, activated: authored::card_2931::RULES.activated, enters: authored::card_2931::RULES.enters, entry: authored::card_2931::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_2931::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nurturing Bristleback", oracle_id: Some("d33509d6-9d0c-4248-bb6d-0a9b7712f3a0"), mana_cost: "{5}{G}{G}", type_line: "Creature — Dinosaur", oracle_keywords: &["Landcycling", "Forestcycling", "Typecycling", "Cycling"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2978::RULES.keywords, deck_limit: authored::card_2978::RULES.deck_limit }, effect: authored::card_2978::RULES.checked_effect(), triggers: authored::card_2978::RULES.triggers, activated: authored::card_2978::RULES.activated, enters: authored::card_2978::RULES.enters, entry: authored::card_2978::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 5 }, rules: &authored::card_2978::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Oaken Siren", oracle_id: Some("a06a35a9-a23e-4a0a-90bc-84e7a52d2cef"), mana_cost: "{1}{U}", type_line: "Artifact Creature — Siren Pirate", oracle_keywords: &["Flying", "Vigilance"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_2981::RULES.keywords, deck_limit: authored::card_2981::RULES.deck_limit }, effect: authored::card_2981::RULES.checked_effect(), triggers: authored::card_2981::RULES.triggers, activated: authored::card_2981::RULES.activated, enters: authored::card_2981::RULES.enters, entry: authored::card_2981::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_2981::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ojer Axonil, Deepest Might", oracle_id: Some("d3b7b541-6f05-46c1-8031-c848c4bd4635"), mana_cost: "{2}{R}{R}", type_line: "Legendary Creature — God", oracle_keywords: &["Transform", "Trample"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2996::RULES.keywords, deck_limit: authored::card_2996::RULES.deck_limit }, effect: authored::card_2996::RULES.checked_effect(), triggers: authored::card_2996::RULES.triggers, activated: authored::card_2996::RULES.activated, enters: authored::card_2996::RULES.enters, entry: authored::card_2996::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 2 }, rules: &authored::card_2996::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ojer Kaslem, Deepest Growth", oracle_id: Some("eda11077-b2ce-408b-b982-def2da8fe599"), mana_cost: "{3}{G}{G}", type_line: "Legendary Creature — God", oracle_keywords: &["Transform", "Trample"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2997::RULES.keywords, deck_limit: authored::card_2997::RULES.deck_limit }, effect: authored::card_2997::RULES.checked_effect(), triggers: authored::card_2997::RULES.triggers, activated: authored::card_2997::RULES.activated, enters: authored::card_2997::RULES.enters, entry: authored::card_2997::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 3 }, rules: &authored::card_2997::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ojer Pakpatiq, Deepest Epoch", oracle_id: Some("34ef174e-1b3d-43d5-9f72-3d35befbdd7f"), mana_cost: "{2}{U}{U}", type_line: "Legendary Creature — God", oracle_keywords: &["Flying", "Transform"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2998::RULES.keywords, deck_limit: authored::card_2998::RULES.deck_limit }, effect: authored::card_2998::RULES.checked_effect(), triggers: authored::card_2998::RULES.triggers, activated: authored::card_2998::RULES.activated, enters: authored::card_2998::RULES.enters, entry: authored::card_2998::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_2998::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ojer Taq, Deepest Foundation", oracle_id: Some("486bb9a5-73f1-4cec-b097-fb07ac80b72e"), mana_cost: "{4}{W}{W}", type_line: "Legendary Creature — God", oracle_keywords: &["Vigilance", "Transform"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_2999::RULES.keywords, deck_limit: authored::card_2999::RULES.deck_limit }, effect: authored::card_2999::RULES.checked_effect(), triggers: authored::card_2999::RULES.triggers, activated: authored::card_2999::RULES.activated, enters: authored::card_2999::RULES.enters, entry: authored::card_2999::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_2999::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Oltec Archaeologists", oracle_id: Some("b19c4bbf-258f-4436-8ef9-fc905c283776"), mana_cost: "{4}{W}", type_line: "Creature — Human Artificer Scout", oracle_keywords: &["Scry"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3009::RULES.keywords, deck_limit: authored::card_3009::RULES.deck_limit }, effect: authored::card_3009::RULES.checked_effect(), triggers: authored::card_3009::RULES.triggers, activated: authored::card_3009::RULES.activated, enters: authored::card_3009::RULES.enters, entry: authored::card_3009::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_3009::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Oltec Cloud Guard", oracle_id: Some("922a8e27-a367-40c6-84df-86ed32f71c7c"), mana_cost: "{3}{W}", type_line: "Creature — Human Soldier", oracle_keywords: &["Flying"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3010::RULES.keywords, deck_limit: authored::card_3010::RULES.deck_limit }, effect: authored::card_3010::RULES.checked_effect(), triggers: authored::card_3010::RULES.triggers, activated: authored::card_3010::RULES.activated, enters: authored::card_3010::RULES.enters, entry: authored::card_3010::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_3010::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Orazca Puzzle-Door", oracle_id: Some("6bcf21ef-6641-4752-a0da-937a9277c812"), mana_cost: "{U}", type_line: "Artifact", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3031::RULES.keywords, deck_limit: authored::card_3031::RULES.deck_limit }, effect: authored::card_3031::RULES.checked_effect(), triggers: authored::card_3031::RULES.triggers, activated: authored::card_3031::RULES.activated, enters: authored::card_3031::RULES.enters, entry: authored::card_3031::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_3031::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Oteclan Landmark", oracle_id: Some("2420828e-b886-42d3-81ba-8ee81b6e1eb8"), mana_cost: "{W}", type_line: "Artifact", oracle_keywords: &["Scry", "Craft", "Transform"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3052::RULES.keywords, deck_limit: authored::card_3052::RULES.deck_limit }, effect: authored::card_3052::RULES.checked_effect(), triggers: authored::card_3052::RULES.triggers, activated: authored::card_3052::RULES.activated, enters: authored::card_3052::RULES.enters, entry: authored::card_3052::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_3052::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Out of Air", oracle_id: Some("fcea912b-58b1-4068-ac4d-1bc89aa7f33c"), mana_cost: "{2}{U}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3057::RULES.keywords, deck_limit: authored::card_3057::RULES.deck_limit }, effect: authored::card_3057::RULES.checked_effect(), triggers: authored::card_3057::RULES.triggers, activated: authored::card_3057::RULES.activated, enters: authored::card_3057::RULES.enters, entry: authored::card_3057::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_3057::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Over the Edge", oracle_id: Some("26b441b9-fdfb-43e2-bc02-b358653eadf4"), mana_cost: "{1}{G}", type_line: "Sorcery", oracle_keywords: &["Explore"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3065::RULES.keywords, deck_limit: authored::card_3065::RULES.deck_limit }, effect: authored::card_3065::RULES.checked_effect(), triggers: authored::card_3065::RULES.triggers, activated: authored::card_3065::RULES.activated, enters: authored::card_3065::RULES.enters, entry: authored::card_3065::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_3065::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Palani's Hatcher", oracle_id: Some("ce6b6869-e4d7-4156-b66d-57fc224e4b20"), mana_cost: "{3}{R}{G}", type_line: "Creature — Dinosaur", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3094::RULES.keywords, deck_limit: authored::card_3094::RULES.deck_limit }, effect: authored::card_3094::RULES.checked_effect(), triggers: authored::card_3094::RULES.triggers, activated: authored::card_3094::RULES.activated, enters: authored::card_3094::RULES.enters, entry: authored::card_3094::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 1, 0], generic: 3 }, rules: &authored::card_3094::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Panicked Altisaur", oracle_id: Some("6de64e59-0a47-46c4-90bf-c56e63266f19"), mana_cost: "{4}{R}", type_line: "Creature — Dinosaur", oracle_keywords: &["Reach"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3095::RULES.keywords, deck_limit: authored::card_3095::RULES.deck_limit }, effect: authored::card_3095::RULES.checked_effect(), triggers: authored::card_3095::RULES.triggers, activated: authored::card_3095::RULES.activated, enters: authored::card_3095::RULES.enters, entry: authored::card_3095::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 4 }, rules: &authored::card_3095::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pathfinding Axejaw", oracle_id: Some("54452df0-560c-4561-9dd2-3903ae49c91b"), mana_cost: "{3}{G}", type_line: "Creature — Dinosaur", oracle_keywords: &["Explore"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3111::RULES.keywords, deck_limit: authored::card_3111::RULES.deck_limit }, effect: authored::card_3111::RULES.checked_effect(), triggers: authored::card_3111::RULES.triggers, activated: authored::card_3111::RULES.activated, enters: authored::card_3111::RULES.enters, entry: authored::card_3111::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_3111::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Petrify", oracle_id: Some("ebec110e-aff3-48aa-abf6-309dd2ffb478"), mana_cost: "{1}{W}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3145::RULES.keywords, deck_limit: authored::card_3145::RULES.deck_limit }, effect: authored::card_3145::RULES.checked_effect(), triggers: authored::card_3145::RULES.triggers, activated: authored::card_3145::RULES.activated, enters: authored::card_3145::RULES.enters, entry: authored::card_3145::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_3145::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pirate Hat", oracle_id: Some("b9080653-87cb-4443-a4a3-36637d5ad165"), mana_cost: "{1}{U}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3170::RULES.keywords, deck_limit: authored::card_3170::RULES.deck_limit }, effect: authored::card_3170::RULES.checked_effect(), triggers: authored::card_3170::RULES.triggers, activated: authored::card_3170::RULES.activated, enters: authored::card_3170::RULES.enters, entry: authored::card_3170::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_3170::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pit of Offerings", oracle_id: Some("044d2788-6daa-4849-a813-1f577eef9295"), mana_cost: "", type_line: "Land — Cave", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3174::RULES.keywords, deck_limit: authored::card_3174::RULES.deck_limit }, effect: authored::card_3174::RULES.checked_effect(), triggers: authored::card_3174::RULES.triggers, activated: authored::card_3174::RULES.activated, enters: authored::card_3174::RULES.enters, entry: authored::card_3174::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_3174::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Plundering Pirate", oracle_id: Some("3ab13412-1eaf-40c0-905d-8a3ca0c51be5"), mana_cost: "{2}{R}", type_line: "Creature — Orc Pirate", oracle_keywords: &["Treasure"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3189::RULES.keywords, deck_limit: authored::card_3189::RULES.deck_limit }, effect: authored::card_3189::RULES.checked_effect(), triggers: authored::card_3189::RULES.triggers, activated: authored::card_3189::RULES.activated, enters: authored::card_3189::RULES.enters, entry: authored::card_3189::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_3189::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Poetic Ingenuity", oracle_id: Some("9780d975-acbe-40c6-b444-1e1e6b772788"), mana_cost: "{2}{R}", type_line: "Enchantment", oracle_keywords: &["Treasure"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3191::RULES.keywords, deck_limit: authored::card_3191::RULES.deck_limit }, effect: authored::card_3191::RULES.checked_effect(), triggers: authored::card_3191::RULES.triggers, activated: authored::card_3191::RULES.activated, enters: authored::card_3191::RULES.enters, entry: authored::card_3191::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_3191::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Poison Dart Frog", oracle_id: Some("e88a2b71-c90d-4e16-99a3-93d11fe7a968"), mana_cost: "{1}{G}", type_line: "Creature — Frog", oracle_keywords: &["Reach"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3194::RULES.keywords, deck_limit: authored::card_3194::RULES.deck_limit }, effect: authored::card_3194::RULES.checked_effect(), triggers: authored::card_3194::RULES.triggers, activated: authored::card_3194::RULES.activated, enters: authored::card_3194::RULES.enters, entry: authored::card_3194::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_3194::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Preacher of the Schism", oracle_id: Some("74947e47-c4ff-4f47-9845-befa7403cbde"), mana_cost: "{2}{B}", type_line: "Creature — Vampire Cleric", oracle_keywords: &["Deathtouch"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3218::RULES.keywords, deck_limit: authored::card_3218::RULES.deck_limit }, effect: authored::card_3218::RULES.checked_effect(), triggers: authored::card_3218::RULES.triggers, activated: authored::card_3218::RULES.activated, enters: authored::card_3218::RULES.enters, entry: authored::card_3218::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_3218::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Primordial Gnawer", oracle_id: Some("80ca6596-9763-4310-b30b-7153ade9f567"), mana_cost: "{4}{B}", type_line: "Creature — Insect Horror", oracle_keywords: &["Discover"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3236::RULES.keywords, deck_limit: authored::card_3236::RULES.deck_limit }, effect: authored::card_3236::RULES.checked_effect(), triggers: authored::card_3236::RULES.triggers, activated: authored::card_3236::RULES.activated, enters: authored::card_3236::RULES.enters, entry: authored::card_3236::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_3236::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Promising Vein", oracle_id: Some("861eb7d7-7616-4620-a4fd-4b8c3bf00dd1"), mana_cost: "", type_line: "Land — Cave", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3257::RULES.keywords, deck_limit: authored::card_3257::RULES.deck_limit }, effect: authored::card_3257::RULES.checked_effect(), triggers: authored::card_3257::RULES.triggers, activated: authored::card_3257::RULES.activated, enters: authored::card_3257::RULES.enters, entry: authored::card_3257::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_3257::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pugnacious Hammerskull", oracle_id: Some("da989677-3647-46b8-aa56-b2cfb60f7a2a"), mana_cost: "{2}{G}", type_line: "Creature — Dinosaur", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3274::RULES.keywords, deck_limit: authored::card_3274::RULES.deck_limit }, effect: authored::card_3274::RULES.checked_effect(), triggers: authored::card_3274::RULES.triggers, activated: authored::card_3274::RULES.activated, enters: authored::card_3274::RULES.enters, entry: authored::card_3274::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_3274::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Queen's Bay Paladin", oracle_id: Some("60b18d94-8ae5-4508-b4db-18f92c2d39fd"), mana_cost: "{3}{B}{B}", type_line: "Creature — Vampire Knight", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3309::RULES.keywords, deck_limit: authored::card_3309::RULES.deck_limit }, effect: authored::card_3309::RULES.checked_effect(), triggers: authored::card_3309::RULES.triggers, activated: authored::card_3309::RULES.activated, enters: authored::card_3309::RULES.enters, entry: authored::card_3309::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 3 }, rules: &authored::card_3309::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Quicksand Whirlpool", oracle_id: Some("43fb0f35-8eea-4344-9415-6ecb8aa46491"), mana_cost: "{5}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3314::RULES.keywords, deck_limit: authored::card_3314::RULES.deck_limit }, effect: authored::card_3314::RULES.checked_effect(), triggers: authored::card_3314::RULES.triggers, activated: authored::card_3314::RULES.activated, enters: authored::card_3314::RULES.enters, entry: authored::card_3314::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_3314::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Quintorius Kand", oracle_id: Some("91babc5f-ebeb-4894-8c35-b0f60249cb80"), mana_cost: "{3}{R}{W}", type_line: "Legendary Planeswalker — Quintorius", oracle_keywords: &["Discover"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_3321::RULES.keywords, deck_limit: authored::card_3321::RULES.deck_limit }, effect: authored::card_3321::RULES.checked_effect(), triggers: authored::card_3321::RULES.triggers, activated: authored::card_3321::RULES.activated, enters: authored::card_3321::RULES.enters, entry: authored::card_3321::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_3321::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rampaging Ceratops", oracle_id: Some("91d01119-9b3e-4629-8cf0-bbca2c19a7cc"), mana_cost: "{4}{R}", type_line: "Creature — Dinosaur", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3363::RULES.keywords, deck_limit: authored::card_3363::RULES.deck_limit }, effect: authored::card_3363::RULES.checked_effect(), triggers: authored::card_3363::RULES.triggers, activated: authored::card_3363::RULES.activated, enters: authored::card_3363::RULES.enters, entry: authored::card_3363::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 4 }, rules: &authored::card_3363::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rampaging Spiketail", oracle_id: Some("41f6d6d9-3fe5-44b0-904d-1cb90d36f2b6"), mana_cost: "{4}{B}{B}", type_line: "Creature — Dinosaur", oracle_keywords: &["Landcycling", "Typecycling", "Cycling", "Swampcycling"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3365::RULES.keywords, deck_limit: authored::card_3365::RULES.deck_limit }, effect: authored::card_3365::RULES.checked_effect(), triggers: authored::card_3365::RULES.triggers, activated: authored::card_3365::RULES.activated, enters: authored::card_3365::RULES.enters, entry: authored::card_3365::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 4 }, rules: &authored::card_3365::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ray of Ruin", oracle_id: Some("e36b78ed-4e3e-406d-85b3-fe0deb493418"), mana_cost: "{4}{B}", type_line: "Sorcery", oracle_keywords: &["Scry"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3403::RULES.keywords, deck_limit: authored::card_3403::RULES.deck_limit }, effect: authored::card_3403::RULES.checked_effect(), triggers: authored::card_3403::RULES.triggers, activated: authored::card_3403::RULES.activated, enters: authored::card_3403::RULES.enters, entry: authored::card_3403::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_3403::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Relic's Roar", oracle_id: Some("7887f060-3024-4dc4-aeb5-fb5546db6b48"), mana_cost: "{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3451::RULES.keywords, deck_limit: authored::card_3451::RULES.deck_limit }, effect: authored::card_3451::RULES.checked_effect(), triggers: authored::card_3451::RULES.triggers, activated: authored::card_3451::RULES.activated, enters: authored::card_3451::RULES.enters, entry: authored::card_3451::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_3451::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Resplendent Angel", oracle_id: Some("2ac93092-1a57-4cf7-8f03-1dca86d5c476"), mana_cost: "{1}{W}{W}", type_line: "Creature — Angel", oracle_keywords: &["Flying"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3481::RULES.keywords, deck_limit: authored::card_3481::RULES.deck_limit }, effect: authored::card_3481::RULES.checked_effect(), triggers: authored::card_3481::RULES.triggers, activated: authored::card_3481::RULES.activated, enters: authored::card_3481::RULES.enters, entry: authored::card_3481::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_3481::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Restless Prairie", oracle_id: Some("c071257a-63e7-48d0-a677-0b396a09b624"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3487::RULES.keywords, deck_limit: authored::card_3487::RULES.deck_limit }, effect: authored::card_3487::RULES.checked_effect(), triggers: authored::card_3487::RULES.triggers, activated: authored::card_3487::RULES.activated, enters: authored::card_3487::RULES.enters, entry: authored::card_3487::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_3487::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Restless Reef", oracle_id: Some("df20f85b-5f81-4ee4-8487-55d90109ac36"), mana_cost: "", type_line: "Land", oracle_keywords: &["Mill"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3488::RULES.keywords, deck_limit: authored::card_3488::RULES.deck_limit }, effect: authored::card_3488::RULES.checked_effect(), triggers: authored::card_3488::RULES.triggers, activated: authored::card_3488::RULES.activated, enters: authored::card_3488::RULES.enters, entry: authored::card_3488::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_3488::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Restless Ridgeline", oracle_id: Some("4c0f4a63-586a-4dde-9621-b0dd9118b2e5"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3489::RULES.keywords, deck_limit: authored::card_3489::RULES.deck_limit }, effect: authored::card_3489::RULES.checked_effect(), triggers: authored::card_3489::RULES.triggers, activated: authored::card_3489::RULES.activated, enters: authored::card_3489::RULES.enters, entry: authored::card_3489::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_3489::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Restless Vents", oracle_id: Some("696e7ddb-bdc7-40ee-bc5c-59e98f4a7401"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3491::RULES.keywords, deck_limit: authored::card_3491::RULES.deck_limit }, effect: authored::card_3491::RULES.checked_effect(), triggers: authored::card_3491::RULES.triggers, activated: authored::card_3491::RULES.activated, enters: authored::card_3491::RULES.enters, entry: authored::card_3491::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_3491::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "River Herald Guide", oracle_id: Some("b9687fef-4cb2-4bf1-91ad-49dada07f4d6"), mana_cost: "{2}{G}", type_line: "Creature — Merfolk Scout", oracle_keywords: &["Vigilance", "Explore"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3548::RULES.keywords, deck_limit: authored::card_3548::RULES.deck_limit }, effect: authored::card_3548::RULES.checked_effect(), triggers: authored::card_3548::RULES.triggers, activated: authored::card_3548::RULES.activated, enters: authored::card_3548::RULES.enters, entry: authored::card_3548::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_3548::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "River Herald Scout", oracle_id: Some("021428b1-005c-40ed-9d47-fb5aa970598b"), mana_cost: "{1}{U}", type_line: "Creature — Merfolk Scout", oracle_keywords: &["Explore"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3549::RULES.keywords, deck_limit: authored::card_3549::RULES.deck_limit }, effect: authored::card_3549::RULES.checked_effect(), triggers: authored::card_3549::RULES.triggers, activated: authored::card_3549::RULES.activated, enters: authored::card_3549::RULES.enters, entry: authored::card_3549::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_3549::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Roaming Throne", oracle_id: Some("3640c29b-1534-4952-b297-619ade948431"), mana_cost: "{4}", type_line: "Artifact Creature — Golem", oracle_keywords: &["Ward"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3561::RULES.keywords, deck_limit: authored::card_3561::RULES.deck_limit }, effect: authored::card_3561::RULES.checked_effect(), triggers: authored::card_3561::RULES.triggers, activated: authored::card_3561::RULES.activated, enters: authored::card_3561::RULES.enters, entry: authored::card_3561::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_3561::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ruin-Lurker Bat", oracle_id: Some("e6f379ad-96b1-46c3-bbc6-a8cb57156a7f"), mana_cost: "{W}", type_line: "Creature — Bat", oracle_keywords: &["Scry", "Flying", "Lifelink"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3612::RULES.keywords, deck_limit: authored::card_3612::RULES.deck_limit }, effect: authored::card_3612::RULES.checked_effect(), triggers: authored::card_3612::RULES.triggers, activated: authored::card_3612::RULES.activated, enters: authored::card_3612::RULES.enters, entry: authored::card_3612::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_3612::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rumbling Rockslide", oracle_id: Some("0909cbce-b4a0-42bb-8a97-47eeb99606c0"), mana_cost: "{3}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3616::RULES.keywords, deck_limit: authored::card_3616::RULES.deck_limit }, effect: authored::card_3616::RULES.checked_effect(), triggers: authored::card_3616::RULES.triggers, activated: authored::card_3616::RULES.activated, enters: authored::card_3616::RULES.enters, entry: authored::card_3616::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_3616::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Runaway Boulder", oracle_id: Some("57f15861-82cf-4faf-827c-9bc7f4844d2a"), mana_cost: "{6}", type_line: "Artifact", oracle_keywords: &["Flash", "Cycling"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3620::RULES.keywords, deck_limit: authored::card_3620::RULES.deck_limit }, effect: authored::card_3620::RULES.checked_effect(), triggers: authored::card_3620::RULES.triggers, activated: authored::card_3620::RULES.activated, enters: authored::card_3620::RULES.enters, entry: authored::card_3620::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 6 }, rules: &authored::card_3620::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sage of Days", oracle_id: Some("656fc672-efa5-484a-b5e8-eac262331439"), mana_cost: "{2}{U}", type_line: "Creature — Human Wizard", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3646::RULES.keywords, deck_limit: authored::card_3646::RULES.deck_limit }, effect: authored::card_3646::RULES.checked_effect(), triggers: authored::card_3646::RULES.triggers, activated: authored::card_3646::RULES.activated, enters: authored::card_3646::RULES.enters, entry: authored::card_3646::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_3646::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Saheeli's Lattice", oracle_id: Some("ef8df503-6160-4e40-a689-49e97fd56cd0"), mana_cost: "{1}{R}", type_line: "Artifact", oracle_keywords: &["Craft", "Transform"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3653::RULES.keywords, deck_limit: authored::card_3653::RULES.deck_limit }, effect: authored::card_3653::RULES.checked_effect(), triggers: authored::card_3653::RULES.triggers, activated: authored::card_3653::RULES.activated, enters: authored::card_3653::RULES.enters, entry: authored::card_3653::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_3653::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Saheeli, the Sun's Brilliance", oracle_id: Some("5aa76c5d-8046-42ce-b61d-cc9b4806c11a"), mana_cost: "{U}{R}", type_line: "Legendary Creature — Human Artificer", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_3656::RULES.keywords, deck_limit: authored::card_3656::RULES.deck_limit }, effect: authored::card_3656::RULES.checked_effect(), triggers: authored::card_3656::RULES.triggers, activated: authored::card_3656::RULES.activated, enters: authored::card_3656::RULES.enters, entry: authored::card_3656::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_3656::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sanguine Evangelist", oracle_id: Some("a70d9645-7c25-4fcb-9d16-fb73ce8b55e2"), mana_cost: "{2}{W}", type_line: "Creature — Vampire Cleric", oracle_keywords: &["Battle Cry"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3683::RULES.keywords, deck_limit: authored::card_3683::RULES.deck_limit }, effect: authored::card_3683::RULES.checked_effect(), triggers: authored::card_3683::RULES.triggers, activated: authored::card_3683::RULES.activated, enters: authored::card_3683::RULES.enters, entry: authored::card_3683::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_3683::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Scampering Surveyor", oracle_id: Some("63c8f510-eba8-4f00-9f80-fbbc74801a4a"), mana_cost: "{4}", type_line: "Artifact Creature — Gnome", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3710::RULES.keywords, deck_limit: authored::card_3710::RULES.deck_limit }, effect: authored::card_3710::RULES.checked_effect(), triggers: authored::card_3710::RULES.triggers, activated: authored::card_3710::RULES.activated, enters: authored::card_3710::RULES.enters, entry: authored::card_3710::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_3710::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Screaming Phantom", oracle_id: Some("d32f570a-3738-4a9d-845f-6c7892b69991"), mana_cost: "{2}{B}", type_line: "Creature — Spirit", oracle_keywords: &["Flying", "Mill"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3740::RULES.keywords, deck_limit: authored::card_3740::RULES.deck_limit }, effect: authored::card_3740::RULES.checked_effect(), triggers: authored::card_3740::RULES.triggers, activated: authored::card_3740::RULES.activated, enters: authored::card_3740::RULES.enters, entry: authored::card_3740::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_3740::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Scytheclaw Raptor", oracle_id: Some("8c653a0d-e35a-4596-bed6-b5156192955b"), mana_cost: "{2}{R}", type_line: "Creature — Dinosaur", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3745::RULES.keywords, deck_limit: authored::card_3745::RULES.deck_limit }, effect: authored::card_3745::RULES.checked_effect(), triggers: authored::card_3745::RULES.triggers, activated: authored::card_3745::RULES.activated, enters: authored::card_3745::RULES.enters, entry: authored::card_3745::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_3745::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Seeker of Sunlight", oracle_id: Some("cba9d6a2-1772-42dc-9bfb-c933a092be19"), mana_cost: "{G}", type_line: "Creature — Merfolk Scout", oracle_keywords: &["Explore"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3768::RULES.keywords, deck_limit: authored::card_3768::RULES.deck_limit }, effect: authored::card_3768::RULES.checked_effect(), triggers: authored::card_3768::RULES.triggers, activated: authored::card_3768::RULES.activated, enters: authored::card_3768::RULES.enters, entry: authored::card_3768::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_3768::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Seismic Monstrosaur", oracle_id: Some("3b66d2c2-be7a-4296-9888-f0cfb2975e89"), mana_cost: "{4}{R}{R}", type_line: "Creature — Dinosaur", oracle_keywords: &["Mountaincycling", "Landcycling", "Trample", "Typecycling", "Cycling"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3771::RULES.keywords, deck_limit: authored::card_3771::RULES.deck_limit }, effect: authored::card_3771::RULES.checked_effect(), triggers: authored::card_3771::RULES.triggers, activated: authored::card_3771::RULES.activated, enters: authored::card_3771::RULES.enters, entry: authored::card_3771::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 4 }, rules: &authored::card_3771::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sentinel of the Nameless City", oracle_id: Some("a5bbfe32-2fb9-48a0-bc8a-e9899aac1fda"), mana_cost: "{2}{G}", type_line: "Creature — Merfolk Warrior Scout", oracle_keywords: &["Vigilance", "Explore"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3788::RULES.keywords, deck_limit: authored::card_3788::RULES.deck_limit }, effect: authored::card_3788::RULES.checked_effect(), triggers: authored::card_3788::RULES.triggers, activated: authored::card_3788::RULES.activated, enters: authored::card_3788::RULES.enters, entry: authored::card_3788::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_3788::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shipwreck Sentry", oracle_id: Some("f05575f8-4961-4780-83fc-3584d9146a14"), mana_cost: "{1}{U}", type_line: "Creature — Human Pirate", oracle_keywords: &["Defender"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3837::RULES.keywords, deck_limit: authored::card_3837::RULES.deck_limit }, effect: authored::card_3837::RULES.checked_effect(), triggers: authored::card_3837::RULES.triggers, activated: authored::card_3837::RULES.activated, enters: authored::card_3837::RULES.enters, entry: authored::card_3837::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_3837::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sinuous Benthisaur", oracle_id: Some("d3cad867-142c-4e9d-bcd8-0e7ed1fd2f77"), mana_cost: "{5}{U}", type_line: "Creature — Dinosaur", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3885::RULES.keywords, deck_limit: authored::card_3885::RULES.deck_limit }, effect: authored::card_3885::RULES.checked_effect(), triggers: authored::card_3885::RULES.triggers, activated: authored::card_3885::RULES.activated, enters: authored::card_3885::RULES.enters, entry: authored::card_3885::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_3885::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Skullcap Snail", oracle_id: Some("6420e8a0-3ef4-4f95-bb6a-12409eef4d48"), mana_cost: "{1}{B}", type_line: "Creature — Fungus Snail", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3895::RULES.keywords, deck_limit: authored::card_3895::RULES.deck_limit }, effect: authored::card_3895::RULES.checked_effect(), triggers: authored::card_3895::RULES.triggers, activated: authored::card_3895::RULES.activated, enters: authored::card_3895::RULES.enters, entry: authored::card_3895::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_3895::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Soaring Sandwing", oracle_id: Some("5d840e49-3ca5-4e4f-9152-a365ad2b1773"), mana_cost: "{4}{W}{W}", type_line: "Creature — Dinosaur", oracle_keywords: &["Flying", "Plainscycling", "Landcycling", "Typecycling", "Cycling"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3949::RULES.keywords, deck_limit: authored::card_3949::RULES.deck_limit }, effect: authored::card_3949::RULES.checked_effect(), triggers: authored::card_3949::RULES.triggers, activated: authored::card_3949::RULES.activated, enters: authored::card_3949::RULES.enters, entry: authored::card_3949::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_3949::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Song of Stupefaction", oracle_id: Some("87300967-1a59-4dce-8876-f008ff3bfb0b"), mana_cost: "{1}{U}", type_line: "Enchantment — Aura", oracle_keywords: &["Fathomless descent", "Enchant", "Mill"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3965::RULES.keywords, deck_limit: authored::card_3965::RULES.deck_limit }, effect: authored::card_3965::RULES.checked_effect(), triggers: authored::card_3965::RULES.triggers, activated: authored::card_3965::RULES.activated, enters: authored::card_3965::RULES.enters, entry: authored::card_3965::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_3965::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Soulcoil Viper", oracle_id: Some("24c3c505-ddaa-4adb-983e-7c78d9933cc7"), mana_cost: "{2}{B}", type_line: "Creature — Snake", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3978::RULES.keywords, deck_limit: authored::card_3978::RULES.deck_limit }, effect: authored::card_3978::RULES.checked_effect(), triggers: authored::card_3978::RULES.triggers, activated: authored::card_3978::RULES.activated, enters: authored::card_3978::RULES.enters, entry: authored::card_3978::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_3978::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Souls of the Lost", oracle_id: Some("c05d5a51-8e39-4475-9743-1adc60283c5a"), mana_cost: "{1}{B}", type_line: "Creature — Spirit", oracle_keywords: &["Fathomless descent"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_3979::RULES.keywords, deck_limit: authored::card_3979::RULES.deck_limit }, effect: authored::card_3979::RULES.checked_effect(), triggers: authored::card_3979::RULES.triggers, activated: authored::card_3979::RULES.activated, enters: authored::card_3979::RULES.enters, entry: authored::card_3979::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_3979::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sovereign Okinec Ahau", oracle_id: Some("087b2490-e415-44e2-a674-3b5619a0fad5"), mana_cost: "{2}{G}{W}", type_line: "Legendary Creature — Cat Noble", oracle_keywords: &["Ward"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_3987::RULES.keywords, deck_limit: authored::card_3987::RULES.deck_limit }, effect: authored::card_3987::RULES.checked_effect(), triggers: authored::card_3987::RULES.triggers, activated: authored::card_3987::RULES.activated, enters: authored::card_3987::RULES.enters, entry: authored::card_3987::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_3987::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spelunking", oracle_id: Some("2962fe4c-bf48-454b-8a6b-0f8253352ae8"), mana_cost: "{2}{G}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4012::RULES.keywords, deck_limit: authored::card_4012::RULES.deck_limit }, effect: authored::card_4012::RULES.checked_effect(), triggers: authored::card_4012::RULES.triggers, activated: authored::card_4012::RULES.activated, enters: authored::card_4012::RULES.enters, entry: authored::card_4012::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_4012::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spring-Loaded Sawblades", oracle_id: Some("fa1ed9fa-5f77-4f7d-bab0-47c719cdc5bc"), mana_cost: "{1}{W}", type_line: "Artifact", oracle_keywords: &["Flash"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4072::RULES.keywords, deck_limit: authored::card_4072::RULES.deck_limit }, effect: authored::card_4072::RULES.checked_effect(), triggers: authored::card_4072::RULES.triggers, activated: authored::card_4072::RULES.activated, enters: authored::card_4072::RULES.enters, entry: authored::card_4072::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_4072::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spyglass Siren", oracle_id: Some("4ec9d9eb-14e2-47ea-88a2-d2394e363784"), mana_cost: "{U}", type_line: "Creature — Siren Pirate", oracle_keywords: &["Flying", "Explore"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4076::RULES.keywords, deck_limit: authored::card_4076::RULES.deck_limit }, effect: authored::card_4076::RULES.checked_effect(), triggers: authored::card_4076::RULES.triggers, activated: authored::card_4076::RULES.activated, enters: authored::card_4076::RULES.enters, entry: authored::card_4076::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_4076::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Squirming Emergence", oracle_id: Some("e468f1fe-d99c-4034-a94f-91c41a129092"), mana_cost: "{1}{B}{G}", type_line: "Sorcery", oracle_keywords: &["Fathomless descent"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4081::RULES.keywords, deck_limit: authored::card_4081::RULES.deck_limit }, effect: authored::card_4081::RULES.checked_effect(), triggers: authored::card_4081::RULES.triggers, activated: authored::card_4081::RULES.activated, enters: authored::card_4081::RULES.enters, entry: authored::card_4081::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 1 }, rules: &authored::card_4081::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Staggering Size", oracle_id: Some("57bda813-ad4b-40ab-aa35-3f8343ff8668"), mana_cost: "{1}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4087::RULES.keywords, deck_limit: authored::card_4087::RULES.deck_limit }, effect: authored::card_4087::RULES.checked_effect(), triggers: authored::card_4087::RULES.triggers, activated: authored::card_4087::RULES.activated, enters: authored::card_4087::RULES.enters, entry: authored::card_4087::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_4087::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stalactite Stalker", oracle_id: Some("c8c28807-8abf-4f91-81f3-1d7d9e856c25"), mana_cost: "{B}", type_line: "Creature — Goblin Rogue", oracle_keywords: &["Menace"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4089::RULES.keywords, deck_limit: authored::card_4089::RULES.deck_limit }, effect: authored::card_4089::RULES.checked_effect(), triggers: authored::card_4089::RULES.triggers, activated: authored::card_4089::RULES.activated, enters: authored::card_4089::RULES.enters, entry: authored::card_4089::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_4089::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Starving Revenant", oracle_id: Some("2ca969eb-3d79-4d1f-8d9d-7b8204ad166a"), mana_cost: "{2}{B}{B}", type_line: "Creature — Spirit Horror", oracle_keywords: &["Surveil", "Descend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4115::RULES.keywords, deck_limit: authored::card_4115::RULES.deck_limit }, effect: authored::card_4115::RULES.checked_effect(), triggers: authored::card_4115::RULES.triggers, activated: authored::card_4115::RULES.activated, enters: authored::card_4115::RULES.enters, entry: authored::card_4115::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 2 }, rules: &authored::card_4115::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Staunch Crewmate", oracle_id: Some("8ab49974-3f06-4b6b-a416-d6f872b3887f"), mana_cost: "{1}{U}", type_line: "Creature — Human Pirate", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4121::RULES.keywords, deck_limit: authored::card_4121::RULES.deck_limit }, effect: authored::card_4121::RULES.checked_effect(), triggers: authored::card_4121::RULES.triggers, activated: authored::card_4121::RULES.activated, enters: authored::card_4121::RULES.enters, entry: authored::card_4121::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_4121::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stinging Cave Crawler", oracle_id: Some("a9a35c77-637f-4d56-afa2-6c8a4ded4838"), mana_cost: "{2}{B}", type_line: "Creature — Insect Horror", oracle_keywords: &["Descend", "Deathtouch"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4147::RULES.keywords, deck_limit: authored::card_4147::RULES.deck_limit }, effect: authored::card_4147::RULES.checked_effect(), triggers: authored::card_4147::RULES.triggers, activated: authored::card_4147::RULES.activated, enters: authored::card_4147::RULES.enters, entry: authored::card_4147::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_4147::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Subterranean Schooner", oracle_id: Some("7f82bae3-feaa-4967-a843-32a4f72806d5"), mana_cost: "{1}{U}", type_line: "Artifact — Vehicle", oracle_keywords: &["Crew", "Explore"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4198::RULES.keywords, deck_limit: authored::card_4198::RULES.deck_limit }, effect: authored::card_4198::RULES.checked_effect(), triggers: authored::card_4198::RULES.triggers, activated: authored::card_4198::RULES.activated, enters: authored::card_4198::RULES.enters, entry: authored::card_4198::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_4198::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sunbird Standard", oracle_id: Some("c69742bf-f0f5-4216-a602-c21f9c5a6501"), mana_cost: "{3}", type_line: "Artifact", oracle_keywords: &["Craft", "Transform"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4236::RULES.keywords, deck_limit: authored::card_4236::RULES.deck_limit }, effect: authored::card_4236::RULES.checked_effect(), triggers: authored::card_4236::RULES.triggers, activated: authored::card_4236::RULES.activated, enters: authored::card_4236::RULES.enters, entry: authored::card_4236::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_4236::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sunfire Torch", oracle_id: Some("d2da26d6-b0f7-4af0-9ce8-fb8d82fe2d85"), mana_cost: "{R}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4241::RULES.keywords, deck_limit: authored::card_4241::RULES.deck_limit }, effect: authored::card_4241::RULES.checked_effect(), triggers: authored::card_4241::RULES.triggers, activated: authored::card_4241::RULES.activated, enters: authored::card_4241::RULES.enters, entry: authored::card_4241::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_4241::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sunken Citadel", oracle_id: Some("508189e1-9cef-4f9c-8ff1-078c99a0f603"), mana_cost: "", type_line: "Land — Cave", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4242::RULES.keywords, deck_limit: authored::card_4242::RULES.deck_limit }, effect: authored::card_4242::RULES.checked_effect(), triggers: authored::card_4242::RULES.triggers, activated: authored::card_4242::RULES.activated, enters: authored::card_4242::RULES.enters, entry: authored::card_4242::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_4242::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sunshot Militia", oracle_id: Some("19afaf35-b420-49e0-bddf-3180bf1dc30f"), mana_cost: "{1}{R}", type_line: "Creature — Human Soldier", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4246::RULES.keywords, deck_limit: authored::card_4246::RULES.deck_limit }, effect: authored::card_4246::RULES.checked_effect(), triggers: authored::card_4246::RULES.triggers, activated: authored::card_4246::RULES.activated, enters: authored::card_4246::RULES.enters, entry: authored::card_4246::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_4246::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Swashbuckler's Whip", oracle_id: Some("5cdb69e5-9395-4ef6-be18-71e3dd70df66"), mana_cost: "{1}", type_line: "Artifact — Equipment", oracle_keywords: &["Discover", "Equip"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4288::RULES.keywords, deck_limit: authored::card_4288::RULES.deck_limit }, effect: authored::card_4288::RULES.checked_effect(), triggers: authored::card_4288::RULES.triggers, activated: authored::card_4288::RULES.activated, enters: authored::card_4288::RULES.enters, entry: authored::card_4288::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_4288::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Synapse Necromage", oracle_id: Some("f5eace41-0f53-4084-8bec-1e079c04287b"), mana_cost: "{2}{B}", type_line: "Creature — Fungus Wizard", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4302::RULES.keywords, deck_limit: authored::card_4302::RULES.deck_limit }, effect: authored::card_4302::RULES.checked_effect(), triggers: authored::card_4302::RULES.triggers, activated: authored::card_4302::RULES.activated, enters: authored::card_4302::RULES.enters, entry: authored::card_4302::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_4302::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tarrian's Journal", oracle_id: Some("a75b02ba-b0c8-47e3-a05c-e9ba221a7578"), mana_cost: "{1}{B}", type_line: "Legendary Artifact — Book", oracle_keywords: &["Transform"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4340::RULES.keywords, deck_limit: authored::card_4340::RULES.deck_limit }, effect: authored::card_4340::RULES.checked_effect(), triggers: authored::card_4340::RULES.triggers, activated: authored::card_4340::RULES.activated, enters: authored::card_4340::RULES.enters, entry: authored::card_4340::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_4340::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tarrian's Soulcleaver", oracle_id: Some("2ffb38ec-5852-4e91-85a5-cfccd1f23556"), mana_cost: "{1}", type_line: "Legendary Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4341::RULES.keywords, deck_limit: authored::card_4341::RULES.deck_limit }, effect: authored::card_4341::RULES.checked_effect(), triggers: authored::card_4341::RULES.triggers, activated: authored::card_4341::RULES.activated, enters: authored::card_4341::RULES.enters, entry: authored::card_4341::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_4341::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tectonic Hazard", oracle_id: Some("9097243a-39fa-4e18-8316-c0e57699c783"), mana_cost: "{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4354::RULES.keywords, deck_limit: authored::card_4354::RULES.deck_limit }, effect: authored::card_4354::RULES.checked_effect(), triggers: authored::card_4354::RULES.triggers, activated: authored::card_4354::RULES.activated, enters: authored::card_4354::RULES.enters, entry: authored::card_4354::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_4354::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tendril of the Mycotyrant", oracle_id: Some("d2824464-963b-48db-a482-cc08a0a97332"), mana_cost: "{1}{G}", type_line: "Creature — Fungus Wizard", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4382::RULES.keywords, deck_limit: authored::card_4382::RULES.deck_limit }, effect: authored::card_4382::RULES.checked_effect(), triggers: authored::card_4382::RULES.triggers, activated: authored::card_4382::RULES.activated, enters: authored::card_4382::RULES.enters, entry: authored::card_4382::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_4382::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Terror Tide", oracle_id: Some("12be58f4-1c12-4bca-8069-1f049cd8a90c"), mana_cost: "{2}{B}{B}", type_line: "Sorcery", oracle_keywords: &["Fathomless descent"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4398::RULES.keywords, deck_limit: authored::card_4398::RULES.deck_limit }, effect: authored::card_4398::RULES.checked_effect(), triggers: authored::card_4398::RULES.triggers, activated: authored::card_4398::RULES.activated, enters: authored::card_4398::RULES.enters, entry: authored::card_4398::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 2 }, rules: &authored::card_4398::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Ancient One", oracle_id: Some("6615f881-960c-4216-a32a-63856bc3afd0"), mana_cost: "{U}{B}", type_line: "Legendary Creature — Spirit God", oracle_keywords: &["Descend", "Mill"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4418::RULES.keywords, deck_limit: authored::card_4418::RULES.deck_limit }, effect: authored::card_4418::RULES.checked_effect(), triggers: authored::card_4418::RULES.triggers, activated: authored::card_4418::RULES.activated, enters: authored::card_4418::RULES.enters, entry: authored::card_4418::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_4418::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Belligerent", oracle_id: Some("9a0c9023-9431-4f98-b167-ab4c7215319c"), mana_cost: "{2}{U}{R}", type_line: "Legendary Artifact — Vehicle", oracle_keywords: &["Treasure", "Crew"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4422::RULES.keywords, deck_limit: authored::card_4422::RULES.deck_limit }, effect: authored::card_4422::RULES.checked_effect(), triggers: authored::card_4422::RULES.triggers, activated: authored::card_4422::RULES.activated, enters: authored::card_4422::RULES.enters, entry: authored::card_4422::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_4422::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Enigma Jewel", oracle_id: Some("c0d2bdd9-1e68-4d3a-83f8-ec2ba440a494"), mana_cost: "{U}", type_line: "Legendary Artifact", oracle_keywords: &[], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4443::RULES.keywords, deck_limit: authored::card_4443::RULES.deck_limit }, effect: authored::card_4443::RULES.checked_effect(), triggers: authored::card_4443::RULES.triggers, activated: authored::card_4443::RULES.activated, enters: authored::card_4443::RULES.enters, entry: authored::card_4443::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_4443::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Everflowing Well", oracle_id: Some("1f57a9f1-6b95-4395-bdf0-c5289b786ab1"), mana_cost: "{2}{U}", type_line: "Legendary Artifact", oracle_keywords: &["Transform", "Descend", "Mill"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4445::RULES.keywords, deck_limit: authored::card_4445::RULES.deck_limit }, effect: authored::card_4445::RULES.checked_effect(), triggers: authored::card_4445::RULES.triggers, activated: authored::card_4445::RULES.activated, enters: authored::card_4445::RULES.enters, entry: authored::card_4445::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_4445::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Millennium Calendar", oracle_id: Some("1f250443-8d5e-46c9-920e-8e9373780e32"), mana_cost: "{1}", type_line: "Legendary Artifact", oracle_keywords: &["Double"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4476::RULES.keywords, deck_limit: authored::card_4476::RULES.deck_limit }, effect: authored::card_4476::RULES.checked_effect(), triggers: authored::card_4476::RULES.triggers, activated: authored::card_4476::RULES.activated, enters: authored::card_4476::RULES.enters, entry: authored::card_4476::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_4476::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Mycotyrant", oracle_id: Some("b69bbb8d-7f8c-45d6-983a-759b5fce6ebd"), mana_cost: "{1}{B}{G}", type_line: "Legendary Creature — Elder Fungus", oracle_keywords: &["Trample"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4481::RULES.keywords, deck_limit: authored::card_4481::RULES.deck_limit }, effect: authored::card_4481::RULES.checked_effect(), triggers: authored::card_4481::RULES.triggers, activated: authored::card_4481::RULES.activated, enters: authored::card_4481::RULES.enters, entry: authored::card_4481::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 1 }, rules: &authored::card_4481::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Skullspore Nexus", oracle_id: Some("ba26ff0a-e714-44f2-95cf-1a5a6088edf9"), mana_cost: "{6}{G}{G}", type_line: "Legendary Artifact", oracle_keywords: &["Double"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4499::RULES.keywords, deck_limit: authored::card_4499::RULES.deck_limit }, effect: authored::card_4499::RULES.checked_effect(), triggers: authored::card_4499::RULES.triggers, activated: authored::card_4499::RULES.activated, enters: authored::card_4499::RULES.enters, entry: authored::card_4499::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 6 }, rules: &authored::card_4499::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thousand Moons Crackshot", oracle_id: Some("b1ce2971-fffa-40b3-9bfd-29afdb929e74"), mana_cost: "{1}{W}", type_line: "Creature — Human Soldier", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4553::RULES.keywords, deck_limit: authored::card_4553::RULES.deck_limit }, effect: authored::card_4553::RULES.checked_effect(), triggers: authored::card_4553::RULES.triggers, activated: authored::card_4553::RULES.activated, enters: authored::card_4553::RULES.enters, entry: authored::card_4553::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_4553::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thousand Moons Infantry", oracle_id: Some("f064a39e-ebb3-47b5-bd06-f39b02b95eaf"), mana_cost: "{2}{W}", type_line: "Creature — Human Soldier", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4554::RULES.keywords, deck_limit: authored::card_4554::RULES.deck_limit }, effect: authored::card_4554::RULES.checked_effect(), triggers: authored::card_4554::RULES.triggers, activated: authored::card_4554::RULES.activated, enters: authored::card_4554::RULES.enters, entry: authored::card_4554::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_4554::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thousand Moons Smithy", oracle_id: Some("32af5f7b-a970-484a-9aff-226749551d32"), mana_cost: "{2}{W}{W}", type_line: "Legendary Artifact", oracle_keywords: &["Transform"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4555::RULES.keywords, deck_limit: authored::card_4555::RULES.deck_limit }, effect: authored::card_4555::RULES.checked_effect(), triggers: authored::card_4555::RULES.triggers, activated: authored::card_4555::RULES.activated, enters: authored::card_4555::RULES.enters, entry: authored::card_4555::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_4555::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Throne of the Grim Captain", oracle_id: Some("a7c96442-706b-4fd8-9b38-052872dafe58"), mana_cost: "{2}", type_line: "Legendary Artifact", oracle_keywords: &["Craft", "Transform", "Mill"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4573::RULES.keywords, deck_limit: authored::card_4573::RULES.deck_limit }, effect: authored::card_4573::RULES.checked_effect(), triggers: authored::card_4573::RULES.triggers, activated: authored::card_4573::RULES.activated, enters: authored::card_4573::RULES.enters, entry: authored::card_4573::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_4573::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tinker's Tote", oracle_id: Some("cd1e6225-31b7-4a70-81ab-681abe860328"), mana_cost: "{2}{W}", type_line: "Artifact", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4605::RULES.keywords, deck_limit: authored::card_4605::RULES.deck_limit }, effect: authored::card_4605::RULES.checked_effect(), triggers: authored::card_4605::RULES.triggers, activated: authored::card_4605::RULES.activated, enters: authored::card_4605::RULES.enters, entry: authored::card_4605::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_4605::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tishana's Tidebinder", oracle_id: Some("2993dc7d-723d-4a9b-94bd-4bb02a9f7243"), mana_cost: "{2}{U}", type_line: "Creature — Merfolk Wizard", oracle_keywords: &["Flash"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4610::RULES.keywords, deck_limit: authored::card_4610::RULES.deck_limit }, effect: authored::card_4610::RULES.checked_effect(), triggers: authored::card_4610::RULES.triggers, activated: authored::card_4610::RULES.activated, enters: authored::card_4610::RULES.enters, entry: authored::card_4610::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_4610::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tithing Blade", oracle_id: Some("883a4180-9ede-4249-a4b8-3a29c998fb63"), mana_cost: "{1}{B}", type_line: "Artifact", oracle_keywords: &["Craft", "Transform"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4615::RULES.keywords, deck_limit: authored::card_4615::RULES.deck_limit }, effect: authored::card_4615::RULES.checked_effect(), triggers: authored::card_4615::RULES.triggers, activated: authored::card_4615::RULES.activated, enters: authored::card_4615::RULES.enters, entry: authored::card_4615::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_4615::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Treasure Map", oracle_id: Some("0b55eac6-a745-4bf4-8926-5ce83bc38d7d"), mana_cost: "{2}", type_line: "Artifact", oracle_keywords: &["Transform", "Treasure", "Scry"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4671::RULES.keywords, deck_limit: authored::card_4671::RULES.deck_limit }, effect: authored::card_4671::RULES.checked_effect(), triggers: authored::card_4671::RULES.triggers, activated: authored::card_4671::RULES.activated, enters: authored::card_4671::RULES.enters, entry: authored::card_4671::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_4671::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Triumphant Chomp", oracle_id: Some("d417f574-38a4-405c-83bb-49c5cf542648"), mana_cost: "{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4685::RULES.keywords, deck_limit: authored::card_4685::RULES.deck_limit }, effect: authored::card_4685::RULES.checked_effect(), triggers: authored::card_4685::RULES.triggers, activated: authored::card_4685::RULES.activated, enters: authored::card_4685::RULES.enters, entry: authored::card_4685::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_4685::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Trumpeting Carnosaur", oracle_id: Some("f2ef8bda-373d-4387-900d-0f1b6ccf72e9"), mana_cost: "{4}{R}{R}", type_line: "Creature — Dinosaur", oracle_keywords: &["Discover", "Trample"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4693::RULES.keywords, deck_limit: authored::card_4693::RULES.deck_limit }, effect: authored::card_4693::RULES.checked_effect(), triggers: authored::card_4693::RULES.triggers, activated: authored::card_4693::RULES.activated, enters: authored::card_4693::RULES.enters, entry: authored::card_4693::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 4 }, rules: &authored::card_4693::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Twists and Turns", oracle_id: Some("740aa9d9-91a9-431e-8bf9-1344e5273e27"), mana_cost: "{G}", type_line: "Enchantment", oracle_keywords: &["Transform", "Explore", "Scry"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4729::RULES.keywords, deck_limit: authored::card_4729::RULES.deck_limit }, effect: authored::card_4729::RULES.checked_effect(), triggers: authored::card_4729::RULES.triggers, activated: authored::card_4729::RULES.activated, enters: authored::card_4729::RULES.enters, entry: authored::card_4729::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_4729::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Uchbenbak, the Great Mistake", oracle_id: Some("36bfcc4a-7f66-4649-ab6b-18d360299d46"), mana_cost: "{3}{U}{B}", type_line: "Legendary Creature — Skeleton Horror", oracle_keywords: &["Vigilance", "Descend", "Menace"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4737::RULES.keywords, deck_limit: authored::card_4737::RULES.deck_limit }, effect: authored::card_4737::RULES.checked_effect(), triggers: authored::card_4737::RULES.triggers, activated: authored::card_4737::RULES.activated, enters: authored::card_4737::RULES.enters, entry: authored::card_4737::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_4737::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Unlucky Drop", oracle_id: Some("98ebde8c-b47d-440b-93cb-a1407b807074"), mana_cost: "{3}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4790::RULES.keywords, deck_limit: authored::card_4790::RULES.deck_limit }, effect: authored::card_4790::RULES.checked_effect(), triggers: authored::card_4790::RULES.triggers, activated: authored::card_4790::RULES.activated, enters: authored::card_4790::RULES.enters, entry: authored::card_4790::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_4790::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Unstable Glyphbridge", oracle_id: Some("fcd54631-ea47-49a7-ad5f-9a9a51a815ba"), mana_cost: "{3}{W}{W}", type_line: "Artifact", oracle_keywords: &["Craft", "Transform"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4800::RULES.keywords, deck_limit: authored::card_4800::RULES.deck_limit }, effect: authored::card_4800::RULES.checked_effect(), triggers: authored::card_4800::RULES.triggers, activated: authored::card_4800::RULES.activated, enters: authored::card_4800::RULES.enters, entry: authored::card_4800::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_4800::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vanguard of the Rose", oracle_id: Some("de4678f8-a441-4e4a-a339-9b62ebfb0100"), mana_cost: "{1}{W}", type_line: "Creature — Vampire Knight", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4845::RULES.keywords, deck_limit: authored::card_4845::RULES.deck_limit }, effect: authored::card_4845::RULES.checked_effect(), triggers: authored::card_4845::RULES.triggers, activated: authored::card_4845::RULES.activated, enters: authored::card_4845::RULES.enters, entry: authored::card_4845::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_4845::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Visage of Dread", oracle_id: Some("7cad43df-31c9-47b5-bc05-4a0f6544b396"), mana_cost: "{1}{B}", type_line: "Artifact", oracle_keywords: &["Craft", "Transform"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4914::RULES.keywords, deck_limit: authored::card_4914::RULES.deck_limit }, effect: authored::card_4914::RULES.checked_effect(), triggers: authored::card_4914::RULES.triggers, activated: authored::card_4914::RULES.activated, enters: authored::card_4914::RULES.enters, entry: authored::card_4914::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_4914::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vito's Inquisitor", oracle_id: Some("03ee49c9-95a3-44f1-b010-f7c4b2f86a7c"), mana_cost: "{3}{B}", type_line: "Creature — Vampire Knight", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4919::RULES.keywords, deck_limit: authored::card_4919::RULES.deck_limit }, effect: authored::card_4919::RULES.checked_effect(), triggers: authored::card_4919::RULES.triggers, activated: authored::card_4919::RULES.activated, enters: authored::card_4919::RULES.enters, entry: authored::card_4919::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_4919::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vito, Fanatic of Aclazotz", oracle_id: Some("9768d43b-8b3f-4d03-ac1b-e603af832875"), mana_cost: "{2}{W}{B}", type_line: "Legendary Creature — Vampire Demon", oracle_keywords: &["Flying"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_4920::RULES.keywords, deck_limit: authored::card_4920::RULES.deck_limit }, effect: authored::card_4920::RULES.checked_effect(), triggers: authored::card_4920::RULES.triggers, activated: authored::card_4920::RULES.activated, enters: authored::card_4920::RULES.enters, entry: authored::card_4920::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_4920::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Volatile Fault", oracle_id: Some("95c44f28-f7fa-4785-83b9-0d81be0db0c8"), mana_cost: "", type_line: "Land — Cave", oracle_keywords: &["Treasure"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4931::RULES.keywords, deck_limit: authored::card_4931::RULES.deck_limit }, effect: authored::card_4931::RULES.checked_effect(), triggers: authored::card_4931::RULES.triggers, activated: authored::card_4931::RULES.activated, enters: authored::card_4931::RULES.enters, entry: authored::card_4931::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_4931::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Volatile Wanderglyph", oracle_id: Some("ebc3ca0f-35eb-4606-90ab-eb64556f81fe"), mana_cost: "{1}{R}", type_line: "Artifact Creature — Golem", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4932::RULES.keywords, deck_limit: authored::card_4932::RULES.deck_limit }, effect: authored::card_4932::RULES.checked_effect(), triggers: authored::card_4932::RULES.triggers, activated: authored::card_4932::RULES.activated, enters: authored::card_4932::RULES.enters, entry: authored::card_4932::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_4932::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wail of the Forgotten", oracle_id: Some("030b5408-f216-43e4-8593-f78d22821876"), mana_cost: "{U}{B}", type_line: "Sorcery", oracle_keywords: &["Descend"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4952::RULES.keywords, deck_limit: authored::card_4952::RULES.deck_limit }, effect: authored::card_4952::RULES.checked_effect(), triggers: authored::card_4952::RULES.triggers, activated: authored::card_4952::RULES.activated, enters: authored::card_4952::RULES.enters, entry: authored::card_4952::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_4952::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Walk with the Ancestors", oracle_id: Some("ce657a2e-461b-45fd-ab98-35b5c8512777"), mana_cost: "{4}{G}", type_line: "Sorcery", oracle_keywords: &["Discover"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4955::RULES.keywords, deck_limit: authored::card_4955::RULES.deck_limit }, effect: authored::card_4955::RULES.checked_effect(), triggers: authored::card_4955::RULES.triggers, activated: authored::card_4955::RULES.activated, enters: authored::card_4955::RULES.enters, entry: authored::card_4955::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_4955::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Warden of the Inner Sky", oracle_id: Some("5268f772-5b42-4b5b-9e57-c32c662a42f3"), mana_cost: "{W}", type_line: "Creature — Human Soldier", oracle_keywords: &["Scry"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_4975::RULES.keywords, deck_limit: authored::card_4975::RULES.deck_limit }, effect: authored::card_4975::RULES.checked_effect(), triggers: authored::card_4975::RULES.triggers, activated: authored::card_4975::RULES.activated, enters: authored::card_4975::RULES.enters, entry: authored::card_4975::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_4975::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Waterlogged Hulk", oracle_id: Some("30820f71-9fd4-453c-b377-c2e0b01c07a7"), mana_cost: "{U}", type_line: "Artifact", oracle_keywords: &["Craft", "Transform", "Mill"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_5000::RULES.keywords, deck_limit: authored::card_5000::RULES.deck_limit }, effect: authored::card_5000::RULES.checked_effect(), triggers: authored::card_5000::RULES.triggers, activated: authored::card_5000::RULES.activated, enters: authored::card_5000::RULES.enters, entry: authored::card_5000::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5000::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Waterwind Scout", oracle_id: Some("db65f874-6bf3-4fdb-a977-10b01b7ee2e9"), mana_cost: "{2}{U}", type_line: "Creature — Merfolk Scout", oracle_keywords: &["Flying", "Explore"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_5002::RULES.keywords, deck_limit: authored::card_5002::RULES.deck_limit }, effect: authored::card_5002::RULES.checked_effect(), triggers: authored::card_5002::RULES.triggers, activated: authored::card_5002::RULES.activated, enters: authored::card_5002::RULES.enters, entry: authored::card_5002::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_5002::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Waylaying Pirates", oracle_id: Some("5453e4fa-49ea-43fc-8de5-6873d29ef627"), mana_cost: "{3}{U}", type_line: "Creature — Human Pirate", oracle_keywords: &[], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_5017::RULES.keywords, deck_limit: authored::card_5017::RULES.deck_limit }, effect: authored::card_5017::RULES.checked_effect(), triggers: authored::card_5017::RULES.triggers, activated: authored::card_5017::RULES.activated, enters: authored::card_5017::RULES.enters, entry: authored::card_5017::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_5017::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Zoetic Glyph", oracle_id: Some("1c21efcf-1007-45bb-ba21-ac33c2a8d751"), mana_cost: "{2}{U}", type_line: "Enchantment — Aura", oracle_keywords: &["Discover", "Enchant"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_5167::RULES.keywords, deck_limit: authored::card_5167::RULES.deck_limit }, effect: authored::card_5167::RULES.checked_effect(), triggers: authored::card_5167::RULES.triggers, activated: authored::card_5167::RULES.activated, enters: authored::card_5167::RULES.enters, entry: authored::card_5167::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_5167::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Zoyowa Lava-Tongue", oracle_id: Some("e90f298f-c54b-4fe8-82db-5b9153a57712"), mana_cost: "{B}{R}", type_line: "Legendary Creature — Goblin Warlock", oracle_keywords: &["Deathtouch"], standard_legal: true, legendary: true, implemented: true, keywords: authored::card_5173::RULES.keywords, deck_limit: authored::card_5173::RULES.deck_limit }, effect: authored::card_5173::RULES.checked_effect(), triggers: authored::card_5173::RULES.triggers, activated: authored::card_5173::RULES.activated, enters: authored::card_5173::RULES.enters, entry: authored::card_5173::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 0 }, rules: &authored::card_5173::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Zoyowa's Justice", oracle_id: Some("17e11f0c-4ac7-4060-9e0b-27cd5c151e50"), mana_cost: "{1}{R}", type_line: "Instant", oracle_keywords: &["Discover"], standard_legal: true, legendary: false, implemented: true, keywords: authored::card_5174::RULES.keywords, deck_limit: authored::card_5174::RULES.deck_limit }, effect: authored::card_5174::RULES.checked_effect(), triggers: authored::card_5174::RULES.triggers, activated: authored::card_5174::RULES.activated, enters: authored::card_5174::RULES.enters, entry: authored::card_5174::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_5174::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bladewheel Chariot", oracle_id: None, mana_cost: "", type_line: "Artifact — Vehicle", oracle_keywords: &["Crew"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5480::RULES.keywords, deck_limit: authored::card_5480::RULES.deck_limit }, effect: authored::card_5480::RULES.checked_effect(), triggers: authored::card_5480::RULES.triggers, activated: authored::card_5480::RULES.activated, enters: authored::card_5480::RULES.enters, entry: authored::card_5480::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5480::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Braided Quipu", oracle_id: None, mana_cost: "", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5481::RULES.keywords, deck_limit: authored::card_5481::RULES.deck_limit }, effect: authored::card_5481::RULES.checked_effect(), triggers: authored::card_5481::RULES.triggers, activated: authored::card_5481::RULES.activated, enters: authored::card_5481::RULES.enters, entry: authored::card_5481::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5481::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Locus of Enlightenment", oracle_id: None, mana_cost: "", type_line: "Legendary Artifact", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_5484::RULES.keywords, deck_limit: authored::card_5484::RULES.deck_limit }, effect: authored::card_5484::RULES.checked_effect(), triggers: authored::card_5484::RULES.triggers, activated: authored::card_5484::RULES.activated, enters: authored::card_5484::RULES.enters, entry: authored::card_5484::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5484::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Temple of the Dead", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5579::RULES.keywords, deck_limit: authored::card_5579::RULES.deck_limit }, effect: authored::card_5579::RULES.checked_effect(), triggers: authored::card_5579::RULES.triggers, activated: authored::card_5579::RULES.activated, enters: authored::card_5579::RULES.enters, entry: authored::card_5579::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5579::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tecutlan, the Searing Rift", oracle_id: None, mana_cost: "", type_line: "Legendary Land — Cave", oracle_keywords: &["Discover"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_5580::RULES.keywords, deck_limit: authored::card_5580::RULES.deck_limit }, effect: authored::card_5580::RULES.checked_effect(), triggers: authored::card_5580::RULES.triggers, activated: authored::card_5580::RULES.activated, enters: authored::card_5580::RULES.enters, entry: authored::card_5580::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5580::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cosmium Kiln", oracle_id: None, mana_cost: "", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5581::RULES.keywords, deck_limit: authored::card_5581::RULES.deck_limit }, effect: authored::card_5581::RULES.checked_effect(), triggers: authored::card_5581::RULES.triggers, activated: authored::card_5581::RULES.activated, enters: authored::card_5581::RULES.enters, entry: authored::card_5581::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5581::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dire Blunderbuss", oracle_id: None, mana_cost: "", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5582::RULES.keywords, deck_limit: authored::card_5582::RULES.deck_limit }, effect: authored::card_5582::RULES.checked_effect(), triggers: authored::card_5582::RULES.triggers, activated: authored::card_5582::RULES.activated, enters: authored::card_5582::RULES.enters, entry: authored::card_5582::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5582::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Geode Grotto", oracle_id: None, mana_cost: "", type_line: "Land — Cave", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5583::RULES.keywords, deck_limit: authored::card_5583::RULES.deck_limit }, effect: authored::card_5583::RULES.checked_effect(), triggers: authored::card_5583::RULES.triggers, activated: authored::card_5583::RULES.activated, enters: authored::card_5583::RULES.enters, entry: authored::card_5583::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5583::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shadows' Lair", oracle_id: None, mana_cost: "", type_line: "Land — Cave", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5584::RULES.keywords, deck_limit: authored::card_5584::RULES.deck_limit }, effect: authored::card_5584::RULES.checked_effect(), triggers: authored::card_5584::RULES.triggers, activated: authored::card_5584::RULES.activated, enters: authored::card_5584::RULES.enters, entry: authored::card_5584::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5584::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Itlimoc, Cradle of the Sun", oracle_id: None, mana_cost: "", type_line: "Legendary Land", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_5585::RULES.keywords, deck_limit: authored::card_5585::RULES.deck_limit }, effect: authored::card_5585::RULES.checked_effect(), triggers: authored::card_5585::RULES.triggers, activated: authored::card_5585::RULES.activated, enters: authored::card_5585::RULES.enters, entry: authored::card_5585::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5585::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Roar of the Fifth People", oracle_id: None, mana_cost: "", type_line: "Enchantment — Saga", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5586::RULES.keywords, deck_limit: authored::card_5586::RULES.deck_limit }, effect: authored::card_5586::RULES.checked_effect(), triggers: authored::card_5586::RULES.triggers, activated: authored::card_5586::RULES.activated, enters: authored::card_5586::RULES.enters, entry: authored::card_5586::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5586::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sovereign's Macuahuitl", oracle_id: None, mana_cost: "", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5587::RULES.keywords, deck_limit: authored::card_5587::RULES.deck_limit }, effect: authored::card_5587::RULES.checked_effect(), triggers: authored::card_5587::RULES.triggers, activated: authored::card_5587::RULES.activated, enters: authored::card_5587::RULES.enters, entry: authored::card_5587::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5587::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Iceberg Titan", oracle_id: None, mana_cost: "", type_line: "Artifact Creature — Golem", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5588::RULES.keywords, deck_limit: authored::card_5588::RULES.deck_limit }, effect: authored::card_5588::RULES.checked_effect(), triggers: authored::card_5588::RULES.triggers, activated: authored::card_5588::RULES.activated, enters: authored::card_5588::RULES.enters, entry: authored::card_5588::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5588::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Jadeheart Attendant", oracle_id: None, mana_cost: "", type_line: "Artifact Creature — Golem", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5589::RULES.keywords, deck_limit: authored::card_5589::RULES.deck_limit }, effect: authored::card_5589::RULES.checked_effect(), triggers: authored::card_5589::RULES.triggers, activated: authored::card_5589::RULES.activated, enters: authored::card_5589::RULES.enters, entry: authored::card_5589::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5589::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kaslem's Strider", oracle_id: None, mana_cost: "", type_line: "Artifact Creature — Golem", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5590::RULES.keywords, deck_limit: authored::card_5590::RULES.deck_limit }, effect: authored::card_5590::RULES.checked_effect(), triggers: authored::card_5590::RULES.triggers, activated: authored::card_5590::RULES.activated, enters: authored::card_5590::RULES.enters, entry: authored::card_5590::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5590::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Journey On", oracle_id: Some("7af69a44-e958-42e5-9d65-75e53a601e96"), mana_cost: "{G}", type_line: "Sorcery — Adventure", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5591::RULES.keywords, deck_limit: authored::card_5591::RULES.deck_limit }, effect: authored::card_5591::RULES.checked_effect(), triggers: authored::card_5591::RULES.triggers, activated: authored::card_5591::RULES.activated, enters: authored::card_5591::RULES.enters, entry: authored::card_5591::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_5591::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Guidestone Compass", oracle_id: None, mana_cost: "", type_line: "Artifact", oracle_keywords: &["Explore"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5592::RULES.keywords, deck_limit: authored::card_5592::RULES.deck_limit }, effect: authored::card_5592::RULES.checked_effect(), triggers: authored::card_5592::RULES.triggers, activated: authored::card_5592::RULES.activated, enters: authored::card_5592::RULES.enters, entry: authored::card_5592::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5592::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Master's Manufactory", oracle_id: None, mana_cost: "", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5593::RULES.keywords, deck_limit: authored::card_5593::RULES.deck_limit }, effect: authored::card_5593::RULES.checked_effect(), triggers: authored::card_5593::RULES.triggers, activated: authored::card_5593::RULES.activated, enters: authored::card_5593::RULES.enters, entry: authored::card_5593::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5593::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Core", oracle_id: None, mana_cost: "", type_line: "Legendary Land", oracle_keywords: &["Fathomless descent"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_5594::RULES.keywords, deck_limit: authored::card_5594::RULES.deck_limit }, effect: authored::card_5594::RULES.checked_effect(), triggers: authored::card_5594::RULES.triggers, activated: authored::card_5594::RULES.activated, enters: authored::card_5594::RULES.enters, entry: authored::card_5594::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5594::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Temple of Power", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5595::RULES.keywords, deck_limit: authored::card_5595::RULES.deck_limit }, effect: authored::card_5595::RULES.checked_effect(), triggers: authored::card_5595::RULES.triggers, activated: authored::card_5595::RULES.activated, enters: authored::card_5595::RULES.enters, entry: authored::card_5595::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5595::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Temple of Cultivation", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5596::RULES.keywords, deck_limit: authored::card_5596::RULES.deck_limit }, effect: authored::card_5596::RULES.checked_effect(), triggers: authored::card_5596::RULES.triggers, activated: authored::card_5596::RULES.activated, enters: authored::card_5596::RULES.enters, entry: authored::card_5596::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5596::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Temple of Cyclical Time", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5597::RULES.keywords, deck_limit: authored::card_5597::RULES.deck_limit }, effect: authored::card_5597::RULES.checked_effect(), triggers: authored::card_5597::RULES.triggers, activated: authored::card_5597::RULES.activated, enters: authored::card_5597::RULES.enters, entry: authored::card_5597::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5597::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Temple of Civilization", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &["Transform"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5598::RULES.keywords, deck_limit: authored::card_5598::RULES.deck_limit }, effect: authored::card_5598::RULES.checked_effect(), triggers: authored::card_5598::RULES.triggers, activated: authored::card_5598::RULES.activated, enters: authored::card_5598::RULES.enters, entry: authored::card_5598::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5598::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Oteclan Levitator", oracle_id: None, mana_cost: "", type_line: "Artifact Creature — Golem", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5599::RULES.keywords, deck_limit: authored::card_5599::RULES.deck_limit }, effect: authored::card_5599::RULES.checked_effect(), triggers: authored::card_5599::RULES.triggers, activated: authored::card_5599::RULES.activated, enters: authored::card_5599::RULES.enters, entry: authored::card_5599::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5599::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mastercraft Raptor", oracle_id: None, mana_cost: "", type_line: "Artifact Creature — Dinosaur", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5600::RULES.keywords, deck_limit: authored::card_5600::RULES.deck_limit }, effect: authored::card_5600::RULES.checked_effect(), triggers: authored::card_5600::RULES.triggers, activated: authored::card_5600::RULES.activated, enters: authored::card_5600::RULES.enters, entry: authored::card_5600::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5600::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sunbird Effigy", oracle_id: None, mana_cost: "", type_line: "Artifact Creature — Bird Construct", oracle_keywords: &["Flying", "Vigilance", "Haste"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5601::RULES.keywords, deck_limit: authored::card_5601::RULES.deck_limit }, effect: authored::card_5601::RULES.checked_effect(), triggers: authored::card_5601::RULES.triggers, activated: authored::card_5601::RULES.activated, enters: authored::card_5601::RULES.enters, entry: authored::card_5601::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5601::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Tomb of Aclazotz", oracle_id: None, mana_cost: "", type_line: "Legendary Land — Cave", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_5602::RULES.keywords, deck_limit: authored::card_5602::RULES.deck_limit }, effect: authored::card_5602::RULES.checked_effect(), triggers: authored::card_5602::RULES.triggers, activated: authored::card_5602::RULES.activated, enters: authored::card_5602::RULES.enters, entry: authored::card_5602::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5602::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Myriad Pools", oracle_id: None, mana_cost: "", type_line: "Legendary Artifact Land", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_5603::RULES.keywords, deck_limit: authored::card_5603::RULES.deck_limit }, effect: authored::card_5603::RULES.checked_effect(), triggers: authored::card_5603::RULES.triggers, activated: authored::card_5603::RULES.activated, enters: authored::card_5603::RULES.enters, entry: authored::card_5603::RULES.entry, kind: 18, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5603::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Barracks of the Thousand", oracle_id: None, mana_cost: "", type_line: "Legendary Artifact Land", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_5604::RULES.keywords, deck_limit: authored::card_5604::RULES.deck_limit }, effect: authored::card_5604::RULES.checked_effect(), triggers: authored::card_5604::RULES.triggers, activated: authored::card_5604::RULES.activated, enters: authored::card_5604::RULES.enters, entry: authored::card_5604::RULES.entry, kind: 18, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5604::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Grim Captain", oracle_id: None, mana_cost: "", type_line: "Legendary Creature — Skeleton Spirit Pirate", oracle_keywords: &["Lifelink", "Hexproof", "Trample", "Menace"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_5605::RULES.keywords, deck_limit: authored::card_5605::RULES.deck_limit }, effect: authored::card_5605::RULES.checked_effect(), triggers: authored::card_5605::RULES.triggers, activated: authored::card_5605::RULES.activated, enters: authored::card_5605::RULES.enters, entry: authored::card_5605::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5605::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Consuming Sepulcher", oracle_id: None, mana_cost: "", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5606::RULES.keywords, deck_limit: authored::card_5606::RULES.deck_limit }, effect: authored::card_5606::RULES.checked_effect(), triggers: authored::card_5606::RULES.triggers, activated: authored::card_5606::RULES.activated, enters: authored::card_5606::RULES.enters, entry: authored::card_5606::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5606::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Treasure Cove", oracle_id: None, mana_cost: "", type_line: "Land", oracle_keywords: &["Treasure"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5607::RULES.keywords, deck_limit: authored::card_5607::RULES.deck_limit }, effect: authored::card_5607::RULES.checked_effect(), triggers: authored::card_5607::RULES.triggers, activated: authored::card_5607::RULES.activated, enters: authored::card_5607::RULES.enters, entry: authored::card_5607::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5607::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mycoid Maze", oracle_id: None, mana_cost: "", type_line: "Land — Cave", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5608::RULES.keywords, deck_limit: authored::card_5608::RULES.deck_limit }, effect: authored::card_5608::RULES.checked_effect(), triggers: authored::card_5608::RULES.triggers, activated: authored::card_5608::RULES.activated, enters: authored::card_5608::RULES.enters, entry: authored::card_5608::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5608::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sandswirl Wanderglyph", oracle_id: None, mana_cost: "", type_line: "Artifact Creature — Golem", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5609::RULES.keywords, deck_limit: authored::card_5609::RULES.deck_limit }, effect: authored::card_5609::RULES.checked_effect(), triggers: authored::card_5609::RULES.triggers, activated: authored::card_5609::RULES.activated, enters: authored::card_5609::RULES.enters, entry: authored::card_5609::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5609::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dread Osseosaur", oracle_id: None, mana_cost: "", type_line: "Creature — Dinosaur Skeleton Horror", oracle_keywords: &["Menace", "Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5610::RULES.keywords, deck_limit: authored::card_5610::RULES.deck_limit }, effect: authored::card_5610::RULES.checked_effect(), triggers: authored::card_5610::RULES.triggers, activated: authored::card_5610::RULES.activated, enters: authored::card_5610::RULES.enters, entry: authored::card_5610::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5610::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Watertight Gondola", oracle_id: None, mana_cost: "", type_line: "Artifact — Vehicle", oracle_keywords: &["Vigilance", "Descend", "Crew"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_5611::RULES.keywords, deck_limit: authored::card_5611::RULES.deck_limit }, effect: authored::card_5611::RULES.checked_effect(), triggers: authored::card_5611::RULES.triggers, activated: authored::card_5611::RULES.activated, enters: authored::card_5611::RULES.enters, entry: authored::card_5611::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_5611::RULES },
];
}
pub use cards::ENTRIES;
