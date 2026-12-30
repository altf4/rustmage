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
pub(super) mod card_8696 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/environmental_sciences.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8697 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/expanded_anatomy.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8698 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/introduction_to_annihilation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8699 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/introduction_to_prophecy.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8700 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/mascot_exhibition.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8701 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/wandering_archaic_explore_the_vastlands.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8702 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/explore_the_vastlands.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8703 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/academic_probation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8704 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/ageless_guardian.rs"));
const _: () = assert!(matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8705 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/beaming_defiance.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8706 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/clever_lumimancer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8707 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/combat_professor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8708 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/defend_the_campus.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8709 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/detention_vortex.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8710 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/devastating_mastery.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8711 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/dueling_coach.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8712 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/eager_first_year.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8713 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/elite_spellbinder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8714 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/expel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8715 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/guiding_voice.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8716 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/leonin_lightscribe.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8717 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/mavinda_students_advocate.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8718 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/pilgrim_of_the_ages.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8719 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/pillardrop_rescuer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8720 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/professor_of_symbology.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8721 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/reduce_to_memory.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8722 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/secret_rendezvous.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8723 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/semester_s_end.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8724 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/show_of_confidence.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8725 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/sparring_regimen.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8726 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/star_pupil.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8727 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/stonebinder_s_familiar.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8728 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/stonerise_spirit.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8729 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/strict_proctor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8730 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/study_break.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8731 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/thunderous_orator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8732 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/arcane_subtraction.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8733 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/archmage_emeritus.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8734 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/bury_in_books.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8735 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/divide_by_zero.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8736 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/dream_strix.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8737 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/frost_trickster.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8738 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/ingenious_mastery.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8739 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/kelpie_guide.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8740 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/mentor_s_guidance.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8741 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/mercurial_transformation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8742 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/multiple_choice.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8743 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/pop_quiz.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8744 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/reject.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8745 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/resculpt.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8746 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/serpentine_curve.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8747 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/snow_day.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8748 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/solve_the_equation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8749 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/soothsayer_adept.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8750 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/symmetry_sage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8751 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/teachings_of_the_archaics.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8752 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/tempted_by_the_oriq.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8753 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/test_of_talents.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8754 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/vortex_runner.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8755 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/waterfall_aerialist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8756 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/wormhole_serpent.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8757 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/arrogant_poet.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8758 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/baleful_mastery.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8759 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/brackish_trudge.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8760 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/callous_bloodmage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8761 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/confront_the_past.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8762 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/crushing_disappointment.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8763 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/essence_infusion.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8764 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/eyetwitch.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8765 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/flunk.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8766 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/go_blank.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8767 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/hunt_for_specimens.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8768 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/lash_of_malice.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8769 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/leech_fanatic.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8770 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/mage_hunter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8771 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/mage_hunters_onslaught.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8772 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/necrotic_fumes.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8773 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/novice_dissector.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8774 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/oriq_loremage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8775 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/plumb_the_forbidden.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8776 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/poet_s_quill.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8777 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/professor_onyx.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8778 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/professor_s_warning.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8779 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/promising_duskmage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8780 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/sedgemoor_witch.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8781 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/specter_of_the_fens.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8782 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/tenured_inkcaster.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8783 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/umbral_juke.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8784 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/unwilling_ingredient.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8785 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/academic_dispute.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8786 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/ardent_dustspeaker.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8787 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/blood_age_general.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8788 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/conspiracy_theorist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8789 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/crackle_with_power.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8790 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/draconic_intervention.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8791 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/dragon_s_approach.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8792 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/efreet_flamepainter.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8793 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/enthusiastic_study.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8794 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/explosive_welcome.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8795 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/fervent_mastery.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8796 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/first_day_of_class.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8797 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/fuming_effigy.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8798 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/grinning_ignus.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8799 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/hall_monitor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8800 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/heated_debate.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8801 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/igneous_inspiration.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8802 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/illuminate_history.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8803 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/illustrious_historian.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8804 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/mascot_interception.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8805 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/pigment_storm.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8806 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/pillardrop_warden.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8807 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/retriever_phoenix.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8808 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/start_from_scratch.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8809 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/storm_kiln_artist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8810 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/sudden_breakthrough.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8811 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/tome_shredder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8812 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/twinscroll_shaman.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8813 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/accomplished_alchemist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8814 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/basic_conjuration.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8815 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/bayou_groff.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8816 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/big_play.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8817 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/bookwurm.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8818 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/charge_through.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8819 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/containment_breach.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8820 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/devouring_tendrils.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8821 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/dragonsguard_elite.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8822 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/ecological_appreciation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8823 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/emergent_sequence.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8824 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/exponential_growth.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8825 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/field_trip.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8826 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/fortifying_draught.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8827 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/gnarled_professor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8828 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/honor_troll.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8829 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/karok_wrangler.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8830 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/leyline_invocation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8831 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/mage_duel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8832 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/master_symmetrist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8833 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/overgrown_arch.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8834 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/professor_of_zoomancy.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8835 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/reckless_amplimancer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8836 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/scurrid_colony.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8837 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/spined_karok.rs"));
const _: () = assert!(matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8838 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/springmane_cervin.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8839 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/tangletrap.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8840 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/verdant_mastery.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8841 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/augmenter_pugilist_echoing_equation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8842 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/echoing_equation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8843 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/blex_vexing_pest_search_for_blex.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8844 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/search_for_blex.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8845 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/extus_oriq_overlord_awaken_the_blood_avatar.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8846 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/awaken_the_blood_avatar.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8847 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/flamescroll_celebrant_revel_in_silence.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8848 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/revel_in_silence.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8849 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/jadzi_oracle_of_arcavios_journey_to_the_oracle.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8850 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/journey_to_the_oracle.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8851 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/kianne_dean_of_substance_imbraham_dean_of_theory.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8852 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/imbraham_dean_of_theory.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8853 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/mila_crafty_companion_lukka_wayward_bonder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8854 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/lukka_wayward_bonder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8855 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/pestilent_cauldron_restorative_burst.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8856 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/restorative_burst.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8857 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/plargg_dean_of_chaos_augusta_dean_of_order.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8858 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/augusta_dean_of_order.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8859 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/rowan_scholar_of_sparks_will_scholar_of_frost.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8860 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/will_scholar_of_frost.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8861 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/selfless_glyphweaver_deadly_vanity.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8862 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/deadly_vanity.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8863 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/shaile_dean_of_radiance_embrose_dean_of_shadow.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8864 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/embrose_dean_of_shadow.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8865 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/torrent_sculptor_flamethrower_sonata.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8866 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/flamethrower_sonata.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8867 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/uvilda_dean_of_perfection_nassari_dean_of_expression.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8868 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/nassari_dean_of_expression.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8869 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/valentin_dean_of_the_vein_lisette_dean_of_the_root.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
const _: () = assert!(!RULES.extras.transforming_double_face, "double-faced layout differs from provenance");
}
pub(super) mod card_8870 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/lisette_dean_of_the_root.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8871 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/aether_helix.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8872 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/beledros_witherbloom.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8873 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/biomathematician.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8874 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/blade_historian.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8875 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/blood_researcher.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8876 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/blot_out_the_sky.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8877 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/body_of_research.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8878 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/closing_statement.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8879 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/cram_session.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8880 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/creative_outburst.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8881 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/culling_ritual.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8882 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/culmination_of_studies.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8883 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/daemogoth_titan.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8884 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/daemogoth_woe_eater.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8885 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/decisive_denial.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8886 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/dina_soul_steeper.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8887 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/double_major.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8888 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/dramatic_finale.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8889 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/elemental_expressionist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8890 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/elemental_masterpiece.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8891 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/elemental_summoning.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8892 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/eureka_moment.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8893 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/exhilarating_elocution.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8894 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/expressive_iteration.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8895 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/fractal_summoning.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8896 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/fracture.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8897 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/galazeth_prismari.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8898 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/golden_ratio.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8899 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/harness_infinity.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8900 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/hofri_ghostforge.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8901 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/humiliate.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8902 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/infuse_with_vitality.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8903 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/inkling_summoning.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8904 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/kasmina_enigma_sage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8905 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/killian_ink_duelist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8906 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/lorehold_apprentice.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8907 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/lorehold_command.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8908 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/lorehold_excavation.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8909 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/lorehold_pledgemage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8910 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/maelstrom_muse.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8911 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/magma_opus.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8912 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/make_your_mark.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8913 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/manifestation_sage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8914 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/moldering_karok.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8915 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/mortality_spear.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8916 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/needlethorn_drake.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8917 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/oggyar_battle_seer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8918 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/owlin_shieldmage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8919 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/pest_summoning.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8920 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/practical_research.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8921 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/prismari_apprentice.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8922 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/prismari_command.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8923 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/prismari_pledgemage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8924 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/quandrix_apprentice.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8925 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/quandrix_command.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8926 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/quandrix_cultivator.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8927 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/quandrix_pledgemage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8928 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/quintorius_field_historian.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8929 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/radiant_scrollwielder.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8930 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/reconstruct_history.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8931 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/relic_sloth.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8932 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/returned_pastcaller.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8933 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/rip_apart.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8934 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/rise_of_extus.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8935 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/rootha_mercurial_artist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8936 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/rushed_rebirth.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8937 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/shadewing_laureate.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8938 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/shadrix_silverquill.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8939 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/silverquill_apprentice.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8940 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/silverquill_command.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8941 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/silverquill_pledgemage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8942 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/silverquill_silencer.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8943 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/spectacle_mage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8944 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/spirit_summoning.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8945 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/spiteful_squad.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8946 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/square_up.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8947 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/stonebound_mentor.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8948 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/tanazir_quandrix.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8949 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/tend_the_pests.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8950 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/thrilling_discovery.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8951 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/vanishing_verse.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8952 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/velomachus_lorehold.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8953 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/venerable_warsinger.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8954 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/witherbloom_apprentice.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8955 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/witherbloom_command.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8956 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/witherbloom_pledgemage.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8957 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/zimone_quandrix_prodigy.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8958 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/biblioplex_assistant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8959 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/codie_vociferous_codex.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8960 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/cogwork_archivist.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8961 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/excavated_wall.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8962 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/letter_of_acceptance.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8963 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/reflective_golem.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8964 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/spell_satchel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8965 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/strixhaven_stadium.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8966 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/team_pennant.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8967 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/zephyr_boots.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8968 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/access_tunnel.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8969 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/archway_commons.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8970 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/the_biblioplex.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8971 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/frostboil_snarl.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8972 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/furycalm_snarl.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8973 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/hall_of_oracles.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8974 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/lorehold_campus.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8975 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/necroblossom_snarl.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8976 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/prismari_campus.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8977 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/quandrix_campus.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8978 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/shineshadow_snarl.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8979 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/silverquill_campus.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8980 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/vineglimmer_snarl.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
pub(super) mod card_8981 {
use crate::cards::*;
use crate::cards::InitialCounters as Counters;
use super::{CardRules, CardExtras, generic, one, object};
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/stx/witherbloom_campus.rs"));
const _: () = assert!(!matches!(RULES.extras.has_rules_abilities, Some(false)), "authored ability-presence fact differs from provenance");
}
}
#[rustfmt::skip]
pub static ENTRIES: [CatalogueEntry; 286] = [
CatalogueEntry { definition: Definition { info: CardInfo { name: "Environmental Sciences", oracle_id: Some("2f889671-a1d6-4034-881b-58c93897d707"), mana_cost: "{2}", type_line: "Sorcery — Lesson", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8696::RULES.keywords, deck_limit: authored::card_8696::RULES.deck_limit }, effect: authored::card_8696::RULES.checked_effect(), triggers: authored::card_8696::RULES.triggers, activated: authored::card_8696::RULES.activated, enters: authored::card_8696::RULES.enters, entry: authored::card_8696::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8696::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Expanded Anatomy", oracle_id: Some("6bc5dfbb-98ec-4ff1-8ba2-e2594c53e6d9"), mana_cost: "{3}", type_line: "Sorcery — Lesson", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8697::RULES.keywords, deck_limit: authored::card_8697::RULES.deck_limit }, effect: authored::card_8697::RULES.checked_effect(), triggers: authored::card_8697::RULES.triggers, activated: authored::card_8697::RULES.activated, enters: authored::card_8697::RULES.enters, entry: authored::card_8697::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_8697::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Introduction to Annihilation", oracle_id: Some("60e36f86-e284-468e-8073-07f19a3ed65e"), mana_cost: "{5}", type_line: "Sorcery — Lesson", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8698::RULES.keywords, deck_limit: authored::card_8698::RULES.deck_limit }, effect: authored::card_8698::RULES.checked_effect(), triggers: authored::card_8698::RULES.triggers, activated: authored::card_8698::RULES.activated, enters: authored::card_8698::RULES.enters, entry: authored::card_8698::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_8698::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Introduction to Prophecy", oracle_id: Some("9ae1fded-2e77-498a-98e7-4a4908447175"), mana_cost: "{3}", type_line: "Sorcery — Lesson", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8699::RULES.keywords, deck_limit: authored::card_8699::RULES.deck_limit }, effect: authored::card_8699::RULES.checked_effect(), triggers: authored::card_8699::RULES.triggers, activated: authored::card_8699::RULES.activated, enters: authored::card_8699::RULES.enters, entry: authored::card_8699::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_8699::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mascot Exhibition", oracle_id: Some("a1ea2cba-f184-4a27-9971-3a56b0a0e390"), mana_cost: "{7}", type_line: "Sorcery — Lesson", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8700::RULES.keywords, deck_limit: authored::card_8700::RULES.deck_limit }, effect: authored::card_8700::RULES.checked_effect(), triggers: authored::card_8700::RULES.triggers, activated: authored::card_8700::RULES.activated, enters: authored::card_8700::RULES.enters, entry: authored::card_8700::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 7 }, rules: &authored::card_8700::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wandering Archaic", oracle_id: Some("6556c4c0-b10d-4208-821b-0c0a49abd188"), mana_cost: "{5}", type_line: "Creature — Avatar", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8701::RULES.keywords, deck_limit: authored::card_8701::RULES.deck_limit }, effect: authored::card_8701::RULES.checked_effect(), triggers: authored::card_8701::RULES.triggers, activated: authored::card_8701::RULES.activated, enters: authored::card_8701::RULES.enters, entry: authored::card_8701::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 5 }, rules: &authored::card_8701::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Explore the Vastlands", oracle_id: None, mana_cost: "{3}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8702::RULES.keywords, deck_limit: authored::card_8702::RULES.deck_limit }, effect: authored::card_8702::RULES.checked_effect(), triggers: authored::card_8702::RULES.triggers, activated: authored::card_8702::RULES.activated, enters: authored::card_8702::RULES.enters, entry: authored::card_8702::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_8702::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Academic Probation", oracle_id: Some("400b2e17-ee48-4e22-a8a6-a607c215d1a2"), mana_cost: "{1}{W}", type_line: "Sorcery — Lesson", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8703::RULES.keywords, deck_limit: authored::card_8703::RULES.deck_limit }, effect: authored::card_8703::RULES.checked_effect(), triggers: authored::card_8703::RULES.triggers, activated: authored::card_8703::RULES.activated, enters: authored::card_8703::RULES.enters, entry: authored::card_8703::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8703::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ageless Guardian", oracle_id: Some("468658bc-19d8-464a-ab8e-d36281680273"), mana_cost: "{1}{W}", type_line: "Creature — Spirit Soldier", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8704::RULES.keywords, deck_limit: authored::card_8704::RULES.deck_limit }, effect: authored::card_8704::RULES.checked_effect(), triggers: authored::card_8704::RULES.triggers, activated: authored::card_8704::RULES.activated, enters: authored::card_8704::RULES.enters, entry: authored::card_8704::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8704::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Beaming Defiance", oracle_id: Some("f88eeb04-4b8e-4c76-a8c6-90887b94d518"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8705::RULES.keywords, deck_limit: authored::card_8705::RULES.deck_limit }, effect: authored::card_8705::RULES.checked_effect(), triggers: authored::card_8705::RULES.triggers, activated: authored::card_8705::RULES.activated, enters: authored::card_8705::RULES.enters, entry: authored::card_8705::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8705::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Clever Lumimancer", oracle_id: Some("901eb916-f318-4a30-a43e-8e7f9eef358b"), mana_cost: "{W}", type_line: "Creature — Human Wizard", oracle_keywords: &["Magecraft"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8706::RULES.keywords, deck_limit: authored::card_8706::RULES.deck_limit }, effect: authored::card_8706::RULES.checked_effect(), triggers: authored::card_8706::RULES.triggers, activated: authored::card_8706::RULES.activated, enters: authored::card_8706::RULES.enters, entry: authored::card_8706::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8706::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Combat Professor", oracle_id: Some("1b59665f-23c7-4df9-8e71-f9b1a419063b"), mana_cost: "{3}{W}", type_line: "Creature — Bird Cleric", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8707::RULES.keywords, deck_limit: authored::card_8707::RULES.deck_limit }, effect: authored::card_8707::RULES.checked_effect(), triggers: authored::card_8707::RULES.triggers, activated: authored::card_8707::RULES.activated, enters: authored::card_8707::RULES.enters, entry: authored::card_8707::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_8707::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Defend the Campus", oracle_id: Some("274c2781-f40a-49b4-a039-669739beaab6"), mana_cost: "{3}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8708::RULES.keywords, deck_limit: authored::card_8708::RULES.deck_limit }, effect: authored::card_8708::RULES.checked_effect(), triggers: authored::card_8708::RULES.triggers, activated: authored::card_8708::RULES.activated, enters: authored::card_8708::RULES.enters, entry: authored::card_8708::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_8708::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Detention Vortex", oracle_id: Some("5383a1c1-662f-46fe-a0e5-0f38efe1a37a"), mana_cost: "{W}", type_line: "Enchantment — Aura", oracle_keywords: &["Enchant"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8709::RULES.keywords, deck_limit: authored::card_8709::RULES.deck_limit }, effect: authored::card_8709::RULES.checked_effect(), triggers: authored::card_8709::RULES.triggers, activated: authored::card_8709::RULES.activated, enters: authored::card_8709::RULES.enters, entry: authored::card_8709::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8709::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Devastating Mastery", oracle_id: Some("07bfb7d2-f171-4ce1-876a-f9fb5c7cd11a"), mana_cost: "{2}{W}{W}{W}{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8710::RULES.keywords, deck_limit: authored::card_8710::RULES.deck_limit }, effect: authored::card_8710::RULES.checked_effect(), triggers: authored::card_8710::RULES.triggers, activated: authored::card_8710::RULES.activated, enters: authored::card_8710::RULES.enters, entry: authored::card_8710::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [4, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8710::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dueling Coach", oracle_id: Some("aae4dd38-3b35-4c92-a0d4-5d37cfd93df8"), mana_cost: "{3}{W}", type_line: "Creature — Human Monk", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8711::RULES.keywords, deck_limit: authored::card_8711::RULES.deck_limit }, effect: authored::card_8711::RULES.checked_effect(), triggers: authored::card_8711::RULES.triggers, activated: authored::card_8711::RULES.activated, enters: authored::card_8711::RULES.enters, entry: authored::card_8711::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_8711::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Eager First-Year", oracle_id: Some("74788d52-dad7-4c10-8567-a2c86ed90a67"), mana_cost: "{1}{W}", type_line: "Creature — Human Wizard", oracle_keywords: &["Magecraft"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8712::RULES.keywords, deck_limit: authored::card_8712::RULES.deck_limit }, effect: authored::card_8712::RULES.checked_effect(), triggers: authored::card_8712::RULES.triggers, activated: authored::card_8712::RULES.activated, enters: authored::card_8712::RULES.enters, entry: authored::card_8712::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8712::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Elite Spellbinder", oracle_id: Some("8c4d7cbc-9cfc-4f0a-8844-e458ab806056"), mana_cost: "{2}{W}", type_line: "Creature — Human Cleric", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8713::RULES.keywords, deck_limit: authored::card_8713::RULES.deck_limit }, effect: authored::card_8713::RULES.checked_effect(), triggers: authored::card_8713::RULES.triggers, activated: authored::card_8713::RULES.activated, enters: authored::card_8713::RULES.enters, entry: authored::card_8713::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8713::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Expel", oracle_id: Some("58776b25-794e-4a87-bc71-a77c025b9b03"), mana_cost: "{2}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8714::RULES.keywords, deck_limit: authored::card_8714::RULES.deck_limit }, effect: authored::card_8714::RULES.checked_effect(), triggers: authored::card_8714::RULES.triggers, activated: authored::card_8714::RULES.activated, enters: authored::card_8714::RULES.enters, entry: authored::card_8714::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8714::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Guiding Voice", oracle_id: Some("5c7e7c9e-00d1-497e-bee7-278bbd82e234"), mana_cost: "{W}", type_line: "Sorcery", oracle_keywords: &["Learn"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8715::RULES.keywords, deck_limit: authored::card_8715::RULES.deck_limit }, effect: authored::card_8715::RULES.checked_effect(), triggers: authored::card_8715::RULES.triggers, activated: authored::card_8715::RULES.activated, enters: authored::card_8715::RULES.enters, entry: authored::card_8715::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8715::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Leonin Lightscribe", oracle_id: Some("14079b33-cf68-4d16-962c-5c40518c4163"), mana_cost: "{1}{W}", type_line: "Creature — Cat Cleric", oracle_keywords: &["Magecraft"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8716::RULES.keywords, deck_limit: authored::card_8716::RULES.deck_limit }, effect: authored::card_8716::RULES.checked_effect(), triggers: authored::card_8716::RULES.triggers, activated: authored::card_8716::RULES.activated, enters: authored::card_8716::RULES.enters, entry: authored::card_8716::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8716::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mavinda, Students' Advocate", oracle_id: Some("1c248187-0be3-4a03-a817-14f68f638ae7"), mana_cost: "{2}{W}", type_line: "Legendary Creature — Bird Advisor", oracle_keywords: &["Flying"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8717::RULES.keywords, deck_limit: authored::card_8717::RULES.deck_limit }, effect: authored::card_8717::RULES.checked_effect(), triggers: authored::card_8717::RULES.triggers, activated: authored::card_8717::RULES.activated, enters: authored::card_8717::RULES.enters, entry: authored::card_8717::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8717::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pilgrim of the Ages", oracle_id: Some("f67084bb-07f8-420a-ad6e-9ab9842d3ee6"), mana_cost: "{2}{W}", type_line: "Creature — Spirit", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8718::RULES.keywords, deck_limit: authored::card_8718::RULES.deck_limit }, effect: authored::card_8718::RULES.checked_effect(), triggers: authored::card_8718::RULES.triggers, activated: authored::card_8718::RULES.activated, enters: authored::card_8718::RULES.enters, entry: authored::card_8718::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8718::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pillardrop Rescuer", oracle_id: Some("5cf9002d-6c04-420b-8c3b-0a17f674bb09"), mana_cost: "{4}{W}", type_line: "Creature — Spirit Cleric", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8719::RULES.keywords, deck_limit: authored::card_8719::RULES.deck_limit }, effect: authored::card_8719::RULES.checked_effect(), triggers: authored::card_8719::RULES.triggers, activated: authored::card_8719::RULES.activated, enters: authored::card_8719::RULES.enters, entry: authored::card_8719::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_8719::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Professor of Symbology", oracle_id: Some("1a8ae444-6237-4591-97ab-f43e181b2f4f"), mana_cost: "{1}{W}", type_line: "Creature — Kor Cleric", oracle_keywords: &["Learn"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8720::RULES.keywords, deck_limit: authored::card_8720::RULES.deck_limit }, effect: authored::card_8720::RULES.checked_effect(), triggers: authored::card_8720::RULES.triggers, activated: authored::card_8720::RULES.activated, enters: authored::card_8720::RULES.enters, entry: authored::card_8720::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8720::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Reduce to Memory", oracle_id: Some("661736eb-97d7-4b3c-ab18-708479a5fb29"), mana_cost: "{1}{W}{W}", type_line: "Sorcery — Lesson", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8721::RULES.keywords, deck_limit: authored::card_8721::RULES.deck_limit }, effect: authored::card_8721::RULES.checked_effect(), triggers: authored::card_8721::RULES.triggers, activated: authored::card_8721::RULES.activated, enters: authored::card_8721::RULES.enters, entry: authored::card_8721::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8721::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Secret Rendezvous", oracle_id: Some("34b90d3e-f48c-41ff-b3e4-5cab7a9cd597"), mana_cost: "{1}{W}{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8722::RULES.keywords, deck_limit: authored::card_8722::RULES.deck_limit }, effect: authored::card_8722::RULES.checked_effect(), triggers: authored::card_8722::RULES.triggers, activated: authored::card_8722::RULES.activated, enters: authored::card_8722::RULES.enters, entry: authored::card_8722::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8722::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Semester's End", oracle_id: Some("3aeba3c2-5517-4870-8802-29b0fa70ffae"), mana_cost: "{3}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8723::RULES.keywords, deck_limit: authored::card_8723::RULES.deck_limit }, effect: authored::card_8723::RULES.checked_effect(), triggers: authored::card_8723::RULES.triggers, activated: authored::card_8723::RULES.activated, enters: authored::card_8723::RULES.enters, entry: authored::card_8723::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_8723::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Show of Confidence", oracle_id: Some("6f7c29ff-955c-496b-9300-2efb9e99ba2d"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8724::RULES.keywords, deck_limit: authored::card_8724::RULES.deck_limit }, effect: authored::card_8724::RULES.checked_effect(), triggers: authored::card_8724::RULES.triggers, activated: authored::card_8724::RULES.activated, enters: authored::card_8724::RULES.enters, entry: authored::card_8724::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8724::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sparring Regimen", oracle_id: Some("2aac3575-4a06-452c-bb0f-68dc34086226"), mana_cost: "{2}{W}", type_line: "Enchantment", oracle_keywords: &["Learn"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8725::RULES.keywords, deck_limit: authored::card_8725::RULES.deck_limit }, effect: authored::card_8725::RULES.checked_effect(), triggers: authored::card_8725::RULES.triggers, activated: authored::card_8725::RULES.activated, enters: authored::card_8725::RULES.enters, entry: authored::card_8725::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8725::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Star Pupil", oracle_id: Some("37fd3a9d-74fe-4180-805a-b865e7228a77"), mana_cost: "{W}", type_line: "Creature — Human Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8726::RULES.keywords, deck_limit: authored::card_8726::RULES.deck_limit }, effect: authored::card_8726::RULES.checked_effect(), triggers: authored::card_8726::RULES.triggers, activated: authored::card_8726::RULES.activated, enters: authored::card_8726::RULES.enters, entry: authored::card_8726::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8726::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stonebinder's Familiar", oracle_id: Some("87266dec-ac03-4f21-b235-67c14c3024db"), mana_cost: "{W}", type_line: "Creature — Spirit Dog", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8727::RULES.keywords, deck_limit: authored::card_8727::RULES.deck_limit }, effect: authored::card_8727::RULES.checked_effect(), triggers: authored::card_8727::RULES.triggers, activated: authored::card_8727::RULES.activated, enters: authored::card_8727::RULES.enters, entry: authored::card_8727::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8727::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stonerise Spirit", oracle_id: Some("9fbab5bc-c651-46dc-89b6-0bcfeadb3891"), mana_cost: "{1}{W}", type_line: "Creature — Spirit Bird", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8728::RULES.keywords, deck_limit: authored::card_8728::RULES.deck_limit }, effect: authored::card_8728::RULES.checked_effect(), triggers: authored::card_8728::RULES.triggers, activated: authored::card_8728::RULES.activated, enters: authored::card_8728::RULES.enters, entry: authored::card_8728::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8728::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Strict Proctor", oracle_id: Some("b967870d-9773-4ad5-bf06-c3be5465dab9"), mana_cost: "{1}{W}", type_line: "Creature — Spirit Cleric", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8729::RULES.keywords, deck_limit: authored::card_8729::RULES.deck_limit }, effect: authored::card_8729::RULES.checked_effect(), triggers: authored::card_8729::RULES.triggers, activated: authored::card_8729::RULES.activated, enters: authored::card_8729::RULES.enters, entry: authored::card_8729::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8729::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Study Break", oracle_id: Some("7aae7c7b-0b31-4b48-a8d3-81c913f604cf"), mana_cost: "{1}{W}", type_line: "Instant", oracle_keywords: &["Learn"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8730::RULES.keywords, deck_limit: authored::card_8730::RULES.deck_limit }, effect: authored::card_8730::RULES.checked_effect(), triggers: authored::card_8730::RULES.triggers, activated: authored::card_8730::RULES.activated, enters: authored::card_8730::RULES.enters, entry: authored::card_8730::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8730::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thunderous Orator", oracle_id: Some("7716ad72-9e96-4915-bc1e-e12b4d0f6f9c"), mana_cost: "{1}{W}", type_line: "Creature — Kor Wizard", oracle_keywords: &["Vigilance"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8731::RULES.keywords, deck_limit: authored::card_8731::RULES.deck_limit }, effect: authored::card_8731::RULES.checked_effect(), triggers: authored::card_8731::RULES.triggers, activated: authored::card_8731::RULES.activated, enters: authored::card_8731::RULES.enters, entry: authored::card_8731::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8731::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Arcane Subtraction", oracle_id: Some("4b5806fa-430f-4b78-b874-63d01a8a9de5"), mana_cost: "{1}{U}", type_line: "Instant", oracle_keywords: &["Learn"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8732::RULES.keywords, deck_limit: authored::card_8732::RULES.deck_limit }, effect: authored::card_8732::RULES.checked_effect(), triggers: authored::card_8732::RULES.triggers, activated: authored::card_8732::RULES.activated, enters: authored::card_8732::RULES.enters, entry: authored::card_8732::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8732::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Archmage Emeritus", oracle_id: Some("8305d576-21d8-4ce7-8eda-a7cd9793aca5"), mana_cost: "{2}{U}{U}", type_line: "Creature — Human Wizard", oracle_keywords: &["Magecraft"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8733::RULES.keywords, deck_limit: authored::card_8733::RULES.deck_limit }, effect: authored::card_8733::RULES.checked_effect(), triggers: authored::card_8733::RULES.triggers, activated: authored::card_8733::RULES.activated, enters: authored::card_8733::RULES.enters, entry: authored::card_8733::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8733::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bury in Books", oracle_id: Some("d5e67016-1740-42f8-8be2-9eb9d4adb142"), mana_cost: "{4}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8734::RULES.keywords, deck_limit: authored::card_8734::RULES.deck_limit }, effect: authored::card_8734::RULES.checked_effect(), triggers: authored::card_8734::RULES.triggers, activated: authored::card_8734::RULES.activated, enters: authored::card_8734::RULES.enters, entry: authored::card_8734::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_8734::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Divide by Zero", oracle_id: Some("7b1c1a0c-f443-4eb5-a430-9eea886361ca"), mana_cost: "{2}{U}", type_line: "Instant", oracle_keywords: &["Learn"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8735::RULES.keywords, deck_limit: authored::card_8735::RULES.deck_limit }, effect: authored::card_8735::RULES.checked_effect(), triggers: authored::card_8735::RULES.triggers, activated: authored::card_8735::RULES.activated, enters: authored::card_8735::RULES.enters, entry: authored::card_8735::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8735::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dream Strix", oracle_id: Some("bfd6a73e-d126-4afe-99db-98cf716a1772"), mana_cost: "{2}{U}", type_line: "Creature — Bird Illusion", oracle_keywords: &["Flying", "Learn"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8736::RULES.keywords, deck_limit: authored::card_8736::RULES.deck_limit }, effect: authored::card_8736::RULES.checked_effect(), triggers: authored::card_8736::RULES.triggers, activated: authored::card_8736::RULES.activated, enters: authored::card_8736::RULES.enters, entry: authored::card_8736::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8736::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Frost Trickster", oracle_id: Some("1663d54f-4f39-4a03-aac2-e2923cbb7de8"), mana_cost: "{2}{U}", type_line: "Creature — Bird Wizard", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8737::RULES.keywords, deck_limit: authored::card_8737::RULES.deck_limit }, effect: authored::card_8737::RULES.checked_effect(), triggers: authored::card_8737::RULES.triggers, activated: authored::card_8737::RULES.activated, enters: authored::card_8737::RULES.enters, entry: authored::card_8737::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8737::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ingenious Mastery", oracle_id: Some("dad43a2d-5b30-45f2-a34d-9e68d1fbb716"), mana_cost: "{X}{2}{U}", type_line: "Sorcery", oracle_keywords: &["Treasure", "Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8738::RULES.keywords, deck_limit: authored::card_8738::RULES.deck_limit }, effect: authored::card_8738::RULES.checked_effect(), triggers: authored::card_8738::RULES.triggers, activated: authored::card_8738::RULES.activated, enters: authored::card_8738::RULES.enters, entry: authored::card_8738::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8738::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kelpie Guide", oracle_id: Some("8fc1e8b1-3afc-4e9d-a3ae-7bd9bcdcb465"), mana_cost: "{2}{U}", type_line: "Creature — Beast", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8739::RULES.keywords, deck_limit: authored::card_8739::RULES.deck_limit }, effect: authored::card_8739::RULES.checked_effect(), triggers: authored::card_8739::RULES.triggers, activated: authored::card_8739::RULES.activated, enters: authored::card_8739::RULES.enters, entry: authored::card_8739::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8739::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mentor's Guidance", oracle_id: Some("ba961e01-315a-4195-a6d5-694a97a70b5a"), mana_cost: "{2}{U}", type_line: "Sorcery", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8740::RULES.keywords, deck_limit: authored::card_8740::RULES.deck_limit }, effect: authored::card_8740::RULES.checked_effect(), triggers: authored::card_8740::RULES.triggers, activated: authored::card_8740::RULES.activated, enters: authored::card_8740::RULES.enters, entry: authored::card_8740::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8740::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mercurial Transformation", oracle_id: Some("c7efe6c6-3da1-47a6-a8ad-30c36502a7ab"), mana_cost: "{1}{U}", type_line: "Sorcery — Lesson", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8741::RULES.keywords, deck_limit: authored::card_8741::RULES.deck_limit }, effect: authored::card_8741::RULES.checked_effect(), triggers: authored::card_8741::RULES.triggers, activated: authored::card_8741::RULES.activated, enters: authored::card_8741::RULES.enters, entry: authored::card_8741::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8741::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Multiple Choice", oracle_id: Some("b4d23acf-ff1f-4a6a-9ede-2667a99e9665"), mana_cost: "{X}{U}", type_line: "Sorcery", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8742::RULES.keywords, deck_limit: authored::card_8742::RULES.deck_limit }, effect: authored::card_8742::RULES.checked_effect(), triggers: authored::card_8742::RULES.triggers, activated: authored::card_8742::RULES.activated, enters: authored::card_8742::RULES.enters, entry: authored::card_8742::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8742::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pop Quiz", oracle_id: Some("dda9ac6c-1ab2-4f77-b499-f03d587163d8"), mana_cost: "{2}{U}", type_line: "Instant", oracle_keywords: &["Learn"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8743::RULES.keywords, deck_limit: authored::card_8743::RULES.deck_limit }, effect: authored::card_8743::RULES.checked_effect(), triggers: authored::card_8743::RULES.triggers, activated: authored::card_8743::RULES.activated, enters: authored::card_8743::RULES.enters, entry: authored::card_8743::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8743::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Reject", oracle_id: Some("198fed4c-297e-41c0-a172-e471c7401fbb"), mana_cost: "{1}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8744::RULES.keywords, deck_limit: authored::card_8744::RULES.deck_limit }, effect: authored::card_8744::RULES.checked_effect(), triggers: authored::card_8744::RULES.triggers, activated: authored::card_8744::RULES.activated, enters: authored::card_8744::RULES.enters, entry: authored::card_8744::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8744::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Resculpt", oracle_id: Some("814e321d-16fd-4f7b-a8d8-2b089be76f2c"), mana_cost: "{1}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8745::RULES.keywords, deck_limit: authored::card_8745::RULES.deck_limit }, effect: authored::card_8745::RULES.checked_effect(), triggers: authored::card_8745::RULES.triggers, activated: authored::card_8745::RULES.activated, enters: authored::card_8745::RULES.enters, entry: authored::card_8745::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8745::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Serpentine Curve", oracle_id: Some("e07ed462-17b8-46ec-8a3f-3f5c89f4bf78"), mana_cost: "{3}{U}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8746::RULES.keywords, deck_limit: authored::card_8746::RULES.deck_limit }, effect: authored::card_8746::RULES.checked_effect(), triggers: authored::card_8746::RULES.triggers, activated: authored::card_8746::RULES.activated, enters: authored::card_8746::RULES.enters, entry: authored::card_8746::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_8746::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Snow Day", oracle_id: Some("057729d0-f7ed-465b-91aa-fb2c6d6612b2"), mana_cost: "{4}{U}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8747::RULES.keywords, deck_limit: authored::card_8747::RULES.deck_limit }, effect: authored::card_8747::RULES.checked_effect(), triggers: authored::card_8747::RULES.triggers, activated: authored::card_8747::RULES.activated, enters: authored::card_8747::RULES.enters, entry: authored::card_8747::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_8747::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Solve the Equation", oracle_id: Some("f02682f0-26c0-4032-9df3-273b6a45d0a8"), mana_cost: "{2}{U}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8748::RULES.keywords, deck_limit: authored::card_8748::RULES.deck_limit }, effect: authored::card_8748::RULES.checked_effect(), triggers: authored::card_8748::RULES.triggers, activated: authored::card_8748::RULES.activated, enters: authored::card_8748::RULES.enters, entry: authored::card_8748::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8748::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Soothsayer Adept", oracle_id: Some("29723d39-aaca-48fd-ba4a-14931e4483e9"), mana_cost: "{1}{U}", type_line: "Creature — Merfolk Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8749::RULES.keywords, deck_limit: authored::card_8749::RULES.deck_limit }, effect: authored::card_8749::RULES.checked_effect(), triggers: authored::card_8749::RULES.triggers, activated: authored::card_8749::RULES.activated, enters: authored::card_8749::RULES.enters, entry: authored::card_8749::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8749::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Symmetry Sage", oracle_id: Some("16cb916d-bb19-42ec-9a01-969e9d067b40"), mana_cost: "{U}", type_line: "Creature — Human Wizard", oracle_keywords: &["Flying", "Magecraft"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8750::RULES.keywords, deck_limit: authored::card_8750::RULES.deck_limit }, effect: authored::card_8750::RULES.checked_effect(), triggers: authored::card_8750::RULES.triggers, activated: authored::card_8750::RULES.activated, enters: authored::card_8750::RULES.enters, entry: authored::card_8750::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8750::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Teachings of the Archaics", oracle_id: Some("6ac3abba-cf55-4d97-a253-bce45972b050"), mana_cost: "{2}{U}", type_line: "Sorcery — Lesson", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8751::RULES.keywords, deck_limit: authored::card_8751::RULES.deck_limit }, effect: authored::card_8751::RULES.checked_effect(), triggers: authored::card_8751::RULES.triggers, activated: authored::card_8751::RULES.activated, enters: authored::card_8751::RULES.enters, entry: authored::card_8751::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8751::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tempted by the Oriq", oracle_id: Some("304450b0-bde6-4d69-bcaf-fb9b9bae2e4b"), mana_cost: "{1}{U}{U}{U}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8752::RULES.keywords, deck_limit: authored::card_8752::RULES.deck_limit }, effect: authored::card_8752::RULES.checked_effect(), triggers: authored::card_8752::RULES.triggers, activated: authored::card_8752::RULES.activated, enters: authored::card_8752::RULES.enters, entry: authored::card_8752::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 3, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8752::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Test of Talents", oracle_id: Some("d808262d-43ca-46f8-ab8b-b584773f9c58"), mana_cost: "{1}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8753::RULES.keywords, deck_limit: authored::card_8753::RULES.deck_limit }, effect: authored::card_8753::RULES.checked_effect(), triggers: authored::card_8753::RULES.triggers, activated: authored::card_8753::RULES.activated, enters: authored::card_8753::RULES.enters, entry: authored::card_8753::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8753::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vortex Runner", oracle_id: Some("37cf4ee6-e146-4354-afc8-6b59b0700e87"), mana_cost: "{2}{U}", type_line: "Creature — Human Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8754::RULES.keywords, deck_limit: authored::card_8754::RULES.deck_limit }, effect: authored::card_8754::RULES.checked_effect(), triggers: authored::card_8754::RULES.triggers, activated: authored::card_8754::RULES.activated, enters: authored::card_8754::RULES.enters, entry: authored::card_8754::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8754::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Waterfall Aerialist", oracle_id: Some("736026b2-84d4-4452-ae0d-5d1b0af0a400"), mana_cost: "{3}{U}", type_line: "Creature — Djinn Wizard", oracle_keywords: &["Flying", "Ward"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8755::RULES.keywords, deck_limit: authored::card_8755::RULES.deck_limit }, effect: authored::card_8755::RULES.checked_effect(), triggers: authored::card_8755::RULES.triggers, activated: authored::card_8755::RULES.activated, enters: authored::card_8755::RULES.enters, entry: authored::card_8755::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_8755::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Wormhole Serpent", oracle_id: Some("6eb21aca-116e-427b-9e75-8adaee0cc62a"), mana_cost: "{4}{U}", type_line: "Creature — Serpent", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8756::RULES.keywords, deck_limit: authored::card_8756::RULES.deck_limit }, effect: authored::card_8756::RULES.checked_effect(), triggers: authored::card_8756::RULES.triggers, activated: authored::card_8756::RULES.activated, enters: authored::card_8756::RULES.enters, entry: authored::card_8756::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_8756::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Arrogant Poet", oracle_id: Some("0b2e9571-0c28-4a8f-9ba7-0147b40290a7"), mana_cost: "{1}{B}", type_line: "Creature — Human Warlock", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8757::RULES.keywords, deck_limit: authored::card_8757::RULES.deck_limit }, effect: authored::card_8757::RULES.checked_effect(), triggers: authored::card_8757::RULES.triggers, activated: authored::card_8757::RULES.activated, enters: authored::card_8757::RULES.enters, entry: authored::card_8757::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_8757::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Baleful Mastery", oracle_id: Some("adfcdadd-ddda-477b-8e72-0cae2430fb63"), mana_cost: "{3}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8758::RULES.keywords, deck_limit: authored::card_8758::RULES.deck_limit }, effect: authored::card_8758::RULES.checked_effect(), triggers: authored::card_8758::RULES.triggers, activated: authored::card_8758::RULES.activated, enters: authored::card_8758::RULES.enters, entry: authored::card_8758::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_8758::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Brackish Trudge", oracle_id: Some("c775d3ef-2184-4425-8c8e-2bbc49687f76"), mana_cost: "{2}{B}", type_line: "Creature — Fungus Beast", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8759::RULES.keywords, deck_limit: authored::card_8759::RULES.deck_limit }, effect: authored::card_8759::RULES.checked_effect(), triggers: authored::card_8759::RULES.triggers, activated: authored::card_8759::RULES.activated, enters: authored::card_8759::RULES.enters, entry: authored::card_8759::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_8759::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Callous Bloodmage", oracle_id: Some("96c12c12-140a-462d-bff0-0554d192b1f4"), mana_cost: "{2}{B}", type_line: "Creature — Vampire Warlock", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8760::RULES.keywords, deck_limit: authored::card_8760::RULES.deck_limit }, effect: authored::card_8760::RULES.checked_effect(), triggers: authored::card_8760::RULES.triggers, activated: authored::card_8760::RULES.activated, enters: authored::card_8760::RULES.enters, entry: authored::card_8760::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_8760::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Confront the Past", oracle_id: Some("a92c1ffe-88b0-467c-883c-6ca3564a39e3"), mana_cost: "{X}{B}", type_line: "Sorcery — Lesson", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8761::RULES.keywords, deck_limit: authored::card_8761::RULES.deck_limit }, effect: authored::card_8761::RULES.checked_effect(), triggers: authored::card_8761::RULES.triggers, activated: authored::card_8761::RULES.activated, enters: authored::card_8761::RULES.enters, entry: authored::card_8761::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_8761::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Crushing Disappointment", oracle_id: Some("77a1958e-ee24-4305-9dad-da8372803be8"), mana_cost: "{3}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8762::RULES.keywords, deck_limit: authored::card_8762::RULES.deck_limit }, effect: authored::card_8762::RULES.checked_effect(), triggers: authored::card_8762::RULES.triggers, activated: authored::card_8762::RULES.activated, enters: authored::card_8762::RULES.enters, entry: authored::card_8762::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_8762::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Essence Infusion", oracle_id: Some("60f412bb-27e9-4883-8862-96eae96dfee3"), mana_cost: "{1}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8763::RULES.keywords, deck_limit: authored::card_8763::RULES.deck_limit }, effect: authored::card_8763::RULES.checked_effect(), triggers: authored::card_8763::RULES.triggers, activated: authored::card_8763::RULES.activated, enters: authored::card_8763::RULES.enters, entry: authored::card_8763::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_8763::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Eyetwitch", oracle_id: Some("6a7a5e93-fea8-4aa0-a2b1-73d466220cfb"), mana_cost: "{B}", type_line: "Creature — Eye Bat", oracle_keywords: &["Flying", "Learn"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8764::RULES.keywords, deck_limit: authored::card_8764::RULES.deck_limit }, effect: authored::card_8764::RULES.checked_effect(), triggers: authored::card_8764::RULES.triggers, activated: authored::card_8764::RULES.activated, enters: authored::card_8764::RULES.enters, entry: authored::card_8764::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_8764::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Flunk", oracle_id: Some("5cd99378-e8e2-43fe-80fc-13d680746a4a"), mana_cost: "{1}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8765::RULES.keywords, deck_limit: authored::card_8765::RULES.deck_limit }, effect: authored::card_8765::RULES.checked_effect(), triggers: authored::card_8765::RULES.triggers, activated: authored::card_8765::RULES.activated, enters: authored::card_8765::RULES.enters, entry: authored::card_8765::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_8765::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Go Blank", oracle_id: Some("60186579-285b-4034-a782-431f79df5b07"), mana_cost: "{2}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8766::RULES.keywords, deck_limit: authored::card_8766::RULES.deck_limit }, effect: authored::card_8766::RULES.checked_effect(), triggers: authored::card_8766::RULES.triggers, activated: authored::card_8766::RULES.activated, enters: authored::card_8766::RULES.enters, entry: authored::card_8766::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_8766::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hunt for Specimens", oracle_id: Some("53f1bcff-55fb-4d38-b108-dcbed623f488"), mana_cost: "{1}{B}", type_line: "Sorcery", oracle_keywords: &["Learn"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8767::RULES.keywords, deck_limit: authored::card_8767::RULES.deck_limit }, effect: authored::card_8767::RULES.checked_effect(), triggers: authored::card_8767::RULES.triggers, activated: authored::card_8767::RULES.activated, enters: authored::card_8767::RULES.enters, entry: authored::card_8767::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_8767::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lash of Malice", oracle_id: Some("fc3d2a9c-08a5-4aea-9fb8-42466b9152a2"), mana_cost: "{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8768::RULES.keywords, deck_limit: authored::card_8768::RULES.deck_limit }, effect: authored::card_8768::RULES.checked_effect(), triggers: authored::card_8768::RULES.triggers, activated: authored::card_8768::RULES.activated, enters: authored::card_8768::RULES.enters, entry: authored::card_8768::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_8768::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Leech Fanatic", oracle_id: Some("17bcd92b-1826-4a36-9048-49e5e65a12fd"), mana_cost: "{1}{B}", type_line: "Creature — Human Warlock", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8769::RULES.keywords, deck_limit: authored::card_8769::RULES.deck_limit }, effect: authored::card_8769::RULES.checked_effect(), triggers: authored::card_8769::RULES.triggers, activated: authored::card_8769::RULES.activated, enters: authored::card_8769::RULES.enters, entry: authored::card_8769::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_8769::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mage Hunter", oracle_id: Some("e3d2df4d-8c79-4391-bc4e-69325958a5be"), mana_cost: "{3}{B}", type_line: "Creature — Horror", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8770::RULES.keywords, deck_limit: authored::card_8770::RULES.deck_limit }, effect: authored::card_8770::RULES.checked_effect(), triggers: authored::card_8770::RULES.triggers, activated: authored::card_8770::RULES.activated, enters: authored::card_8770::RULES.enters, entry: authored::card_8770::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_8770::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mage Hunters' Onslaught", oracle_id: Some("22195e0e-a426-48d6-b100-480c7e2bd5cc"), mana_cost: "{2}{B}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8771::RULES.keywords, deck_limit: authored::card_8771::RULES.deck_limit }, effect: authored::card_8771::RULES.checked_effect(), triggers: authored::card_8771::RULES.triggers, activated: authored::card_8771::RULES.activated, enters: authored::card_8771::RULES.enters, entry: authored::card_8771::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 2 }, rules: &authored::card_8771::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Necrotic Fumes", oracle_id: Some("784108b9-dc85-4344-8c71-d527c4f850c0"), mana_cost: "{1}{B}{B}", type_line: "Sorcery — Lesson", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8772::RULES.keywords, deck_limit: authored::card_8772::RULES.deck_limit }, effect: authored::card_8772::RULES.checked_effect(), triggers: authored::card_8772::RULES.triggers, activated: authored::card_8772::RULES.activated, enters: authored::card_8772::RULES.enters, entry: authored::card_8772::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 1 }, rules: &authored::card_8772::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Novice Dissector", oracle_id: Some("d5d6a41e-84bd-4b10-9734-50d91d523d2f"), mana_cost: "{3}{B}", type_line: "Creature — Troll Warlock", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8773::RULES.keywords, deck_limit: authored::card_8773::RULES.deck_limit }, effect: authored::card_8773::RULES.checked_effect(), triggers: authored::card_8773::RULES.triggers, activated: authored::card_8773::RULES.activated, enters: authored::card_8773::RULES.enters, entry: authored::card_8773::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_8773::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Oriq Loremage", oracle_id: Some("7d1dbe80-9ad0-41ad-8ba6-e1094f596eaf"), mana_cost: "{2}{B}{B}", type_line: "Creature — Human Warlock", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8774::RULES.keywords, deck_limit: authored::card_8774::RULES.deck_limit }, effect: authored::card_8774::RULES.checked_effect(), triggers: authored::card_8774::RULES.triggers, activated: authored::card_8774::RULES.activated, enters: authored::card_8774::RULES.enters, entry: authored::card_8774::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 2 }, rules: &authored::card_8774::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Plumb the Forbidden", oracle_id: Some("b099fc54-cdbc-46cb-b4e4-7c2ca77b115b"), mana_cost: "{1}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8775::RULES.keywords, deck_limit: authored::card_8775::RULES.deck_limit }, effect: authored::card_8775::RULES.checked_effect(), triggers: authored::card_8775::RULES.triggers, activated: authored::card_8775::RULES.activated, enters: authored::card_8775::RULES.enters, entry: authored::card_8775::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_8775::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Poet's Quill", oracle_id: Some("f474d421-5fd0-4d76-95cb-4824a2381a29"), mana_cost: "{1}{B}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip", "Learn"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8776::RULES.keywords, deck_limit: authored::card_8776::RULES.deck_limit }, effect: authored::card_8776::RULES.checked_effect(), triggers: authored::card_8776::RULES.triggers, activated: authored::card_8776::RULES.activated, enters: authored::card_8776::RULES.enters, entry: authored::card_8776::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 1 }, rules: &authored::card_8776::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Professor Onyx", oracle_id: Some("9df2e909-ed13-456a-9636-7398732009a9"), mana_cost: "{4}{B}{B}", type_line: "Legendary Planeswalker — Liliana", oracle_keywords: &["Magecraft"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8777::RULES.keywords, deck_limit: authored::card_8777::RULES.deck_limit }, effect: authored::card_8777::RULES.checked_effect(), triggers: authored::card_8777::RULES.triggers, activated: authored::card_8777::RULES.activated, enters: authored::card_8777::RULES.enters, entry: authored::card_8777::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 4 }, rules: &authored::card_8777::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Professor's Warning", oracle_id: Some("e3c8e552-d315-486d-a176-813b3a300174"), mana_cost: "{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8778::RULES.keywords, deck_limit: authored::card_8778::RULES.deck_limit }, effect: authored::card_8778::RULES.checked_effect(), triggers: authored::card_8778::RULES.triggers, activated: authored::card_8778::RULES.activated, enters: authored::card_8778::RULES.enters, entry: authored::card_8778::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_8778::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Promising Duskmage", oracle_id: Some("44958014-7e30-4e70-9aef-b148843f9c45"), mana_cost: "{2}{B}", type_line: "Creature — Human Warlock", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8779::RULES.keywords, deck_limit: authored::card_8779::RULES.deck_limit }, effect: authored::card_8779::RULES.checked_effect(), triggers: authored::card_8779::RULES.triggers, activated: authored::card_8779::RULES.activated, enters: authored::card_8779::RULES.enters, entry: authored::card_8779::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_8779::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sedgemoor Witch", oracle_id: Some("25dce517-ac0a-4577-89ed-04296c7c4069"), mana_cost: "{2}{B}", type_line: "Creature — Human Warlock", oracle_keywords: &["Magecraft", "Menace", "Ward"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8780::RULES.keywords, deck_limit: authored::card_8780::RULES.deck_limit }, effect: authored::card_8780::RULES.checked_effect(), triggers: authored::card_8780::RULES.triggers, activated: authored::card_8780::RULES.activated, enters: authored::card_8780::RULES.enters, entry: authored::card_8780::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_8780::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Specter of the Fens", oracle_id: Some("048925e1-3bd6-4caa-90b9-e75e890032a5"), mana_cost: "{3}{B}", type_line: "Creature — Specter", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8781::RULES.keywords, deck_limit: authored::card_8781::RULES.deck_limit }, effect: authored::card_8781::RULES.checked_effect(), triggers: authored::card_8781::RULES.triggers, activated: authored::card_8781::RULES.activated, enters: authored::card_8781::RULES.enters, entry: authored::card_8781::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_8781::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tenured Inkcaster", oracle_id: Some("780536da-2923-48e7-916a-61c701382d28"), mana_cost: "{4}{B}", type_line: "Creature — Vampire Warlock", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8782::RULES.keywords, deck_limit: authored::card_8782::RULES.deck_limit }, effect: authored::card_8782::RULES.checked_effect(), triggers: authored::card_8782::RULES.triggers, activated: authored::card_8782::RULES.activated, enters: authored::card_8782::RULES.enters, entry: authored::card_8782::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 4 }, rules: &authored::card_8782::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Umbral Juke", oracle_id: Some("d56afdf6-51e0-4151-a86c-4c4827a50a0e"), mana_cost: "{2}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8783::RULES.keywords, deck_limit: authored::card_8783::RULES.deck_limit }, effect: authored::card_8783::RULES.checked_effect(), triggers: authored::card_8783::RULES.triggers, activated: authored::card_8783::RULES.activated, enters: authored::card_8783::RULES.enters, entry: authored::card_8783::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_8783::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Unwilling Ingredient", oracle_id: Some("40d483fb-0dc7-413e-87f9-8d7cb7883fca"), mana_cost: "{B}", type_line: "Creature — Frog", oracle_keywords: &["Menace"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8784::RULES.keywords, deck_limit: authored::card_8784::RULES.deck_limit }, effect: authored::card_8784::RULES.checked_effect(), triggers: authored::card_8784::RULES.triggers, activated: authored::card_8784::RULES.activated, enters: authored::card_8784::RULES.enters, entry: authored::card_8784::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_8784::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Academic Dispute", oracle_id: Some("b22de128-6dad-4e15-a547-1c9ca08df5ff"), mana_cost: "{R}", type_line: "Instant", oracle_keywords: &["Learn"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8785::RULES.keywords, deck_limit: authored::card_8785::RULES.deck_limit }, effect: authored::card_8785::RULES.checked_effect(), triggers: authored::card_8785::RULES.triggers, activated: authored::card_8785::RULES.activated, enters: authored::card_8785::RULES.enters, entry: authored::card_8785::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_8785::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ardent Dustspeaker", oracle_id: Some("370974e7-d242-4f24-a031-cba71c935306"), mana_cost: "{4}{R}", type_line: "Creature — Minotaur Shaman", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8786::RULES.keywords, deck_limit: authored::card_8786::RULES.deck_limit }, effect: authored::card_8786::RULES.checked_effect(), triggers: authored::card_8786::RULES.triggers, activated: authored::card_8786::RULES.activated, enters: authored::card_8786::RULES.enters, entry: authored::card_8786::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 4 }, rules: &authored::card_8786::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Blood Age General", oracle_id: Some("10ea73c8-7cf8-4a48-a0cc-072bb541880f"), mana_cost: "{1}{R}", type_line: "Creature — Spirit Warrior", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8787::RULES.keywords, deck_limit: authored::card_8787::RULES.deck_limit }, effect: authored::card_8787::RULES.checked_effect(), triggers: authored::card_8787::RULES.triggers, activated: authored::card_8787::RULES.activated, enters: authored::card_8787::RULES.enters, entry: authored::card_8787::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_8787::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Conspiracy Theorist", oracle_id: Some("fa81e7ff-0f2c-40df-9169-c0a22f00cd76"), mana_cost: "{1}{R}", type_line: "Creature — Human Shaman", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8788::RULES.keywords, deck_limit: authored::card_8788::RULES.deck_limit }, effect: authored::card_8788::RULES.checked_effect(), triggers: authored::card_8788::RULES.triggers, activated: authored::card_8788::RULES.activated, enters: authored::card_8788::RULES.enters, entry: authored::card_8788::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_8788::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Crackle with Power", oracle_id: Some("273f5483-b67e-4dd6-bba8-c0a047fa34d7"), mana_cost: "{X}{X}{X}{R}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8789::RULES.keywords, deck_limit: authored::card_8789::RULES.deck_limit }, effect: authored::card_8789::RULES.checked_effect(), triggers: authored::card_8789::RULES.triggers, activated: authored::card_8789::RULES.activated, enters: authored::card_8789::RULES.enters, entry: authored::card_8789::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 0 }, rules: &authored::card_8789::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Draconic Intervention", oracle_id: Some("9fe75f56-c2e4-4c82-8113-039b8c486fae"), mana_cost: "{2}{R}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8790::RULES.keywords, deck_limit: authored::card_8790::RULES.deck_limit }, effect: authored::card_8790::RULES.checked_effect(), triggers: authored::card_8790::RULES.triggers, activated: authored::card_8790::RULES.activated, enters: authored::card_8790::RULES.enters, entry: authored::card_8790::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 2 }, rules: &authored::card_8790::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dragon's Approach", oracle_id: Some("47e191f7-6314-4875-b5ee-57e5daf089c4"), mana_cost: "{2}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8791::RULES.keywords, deck_limit: authored::card_8791::RULES.deck_limit }, effect: authored::card_8791::RULES.checked_effect(), triggers: authored::card_8791::RULES.triggers, activated: authored::card_8791::RULES.activated, enters: authored::card_8791::RULES.enters, entry: authored::card_8791::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_8791::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Efreet Flamepainter", oracle_id: Some("fb5e8b8c-bad2-45bb-abb4-2ed454525749"), mana_cost: "{3}{R}", type_line: "Creature — Efreet Shaman", oracle_keywords: &["Double strike"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8792::RULES.keywords, deck_limit: authored::card_8792::RULES.deck_limit }, effect: authored::card_8792::RULES.checked_effect(), triggers: authored::card_8792::RULES.triggers, activated: authored::card_8792::RULES.activated, enters: authored::card_8792::RULES.enters, entry: authored::card_8792::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_8792::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Enthusiastic Study", oracle_id: Some("4233334d-bb19-41e4-a203-2b7bb0c48f52"), mana_cost: "{2}{R}", type_line: "Instant", oracle_keywords: &["Learn"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8793::RULES.keywords, deck_limit: authored::card_8793::RULES.deck_limit }, effect: authored::card_8793::RULES.checked_effect(), triggers: authored::card_8793::RULES.triggers, activated: authored::card_8793::RULES.activated, enters: authored::card_8793::RULES.enters, entry: authored::card_8793::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_8793::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Explosive Welcome", oracle_id: Some("ac27ccb8-81e2-42e2-a340-0b0ce9609688"), mana_cost: "{7}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8794::RULES.keywords, deck_limit: authored::card_8794::RULES.deck_limit }, effect: authored::card_8794::RULES.checked_effect(), triggers: authored::card_8794::RULES.triggers, activated: authored::card_8794::RULES.activated, enters: authored::card_8794::RULES.enters, entry: authored::card_8794::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 7 }, rules: &authored::card_8794::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fervent Mastery", oracle_id: Some("cae6d903-3fd6-422d-b21b-92201b78fa1b"), mana_cost: "{3}{R}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8795::RULES.keywords, deck_limit: authored::card_8795::RULES.deck_limit }, effect: authored::card_8795::RULES.checked_effect(), triggers: authored::card_8795::RULES.triggers, activated: authored::card_8795::RULES.activated, enters: authored::card_8795::RULES.enters, entry: authored::card_8795::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_8795::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "First Day of Class", oracle_id: Some("e0b5c772-e029-4b8d-be67-b1584700e377"), mana_cost: "{1}{R}", type_line: "Instant", oracle_keywords: &["Learn"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8796::RULES.keywords, deck_limit: authored::card_8796::RULES.deck_limit }, effect: authored::card_8796::RULES.checked_effect(), triggers: authored::card_8796::RULES.triggers, activated: authored::card_8796::RULES.activated, enters: authored::card_8796::RULES.enters, entry: authored::card_8796::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_8796::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fuming Effigy", oracle_id: Some("37d48f9b-0286-4c5b-b549-baccb473aea3"), mana_cost: "{3}{R}", type_line: "Creature — Spirit", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8797::RULES.keywords, deck_limit: authored::card_8797::RULES.deck_limit }, effect: authored::card_8797::RULES.checked_effect(), triggers: authored::card_8797::RULES.triggers, activated: authored::card_8797::RULES.activated, enters: authored::card_8797::RULES.enters, entry: authored::card_8797::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_8797::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Grinning Ignus", oracle_id: Some("eca27964-accc-46cc-8aff-a06183e61e9c"), mana_cost: "{2}{R}", type_line: "Creature — Elemental", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8798::RULES.keywords, deck_limit: authored::card_8798::RULES.deck_limit }, effect: authored::card_8798::RULES.checked_effect(), triggers: authored::card_8798::RULES.triggers, activated: authored::card_8798::RULES.activated, enters: authored::card_8798::RULES.enters, entry: authored::card_8798::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_8798::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hall Monitor", oracle_id: Some("937a04c2-41be-4ff3-8992-6628a9ee9792"), mana_cost: "{R}", type_line: "Creature — Lizard Shaman", oracle_keywords: &["Haste"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8799::RULES.keywords, deck_limit: authored::card_8799::RULES.deck_limit }, effect: authored::card_8799::RULES.checked_effect(), triggers: authored::card_8799::RULES.triggers, activated: authored::card_8799::RULES.activated, enters: authored::card_8799::RULES.enters, entry: authored::card_8799::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_8799::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Heated Debate", oracle_id: Some("06c3e85c-17d8-44e1-a0f8-07ef3f1624cb"), mana_cost: "{2}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8800::RULES.keywords, deck_limit: authored::card_8800::RULES.deck_limit }, effect: authored::card_8800::RULES.checked_effect(), triggers: authored::card_8800::RULES.triggers, activated: authored::card_8800::RULES.activated, enters: authored::card_8800::RULES.enters, entry: authored::card_8800::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_8800::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Igneous Inspiration", oracle_id: Some("2e31af8f-5e94-4888-857d-911253eac2cd"), mana_cost: "{2}{R}", type_line: "Sorcery", oracle_keywords: &["Learn"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8801::RULES.keywords, deck_limit: authored::card_8801::RULES.deck_limit }, effect: authored::card_8801::RULES.checked_effect(), triggers: authored::card_8801::RULES.triggers, activated: authored::card_8801::RULES.activated, enters: authored::card_8801::RULES.enters, entry: authored::card_8801::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_8801::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Illuminate History", oracle_id: Some("c7c1e7cf-0be2-4129-9bdf-0862be2fba7f"), mana_cost: "{2}{R}{R}", type_line: "Sorcery — Lesson", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8802::RULES.keywords, deck_limit: authored::card_8802::RULES.deck_limit }, effect: authored::card_8802::RULES.checked_effect(), triggers: authored::card_8802::RULES.triggers, activated: authored::card_8802::RULES.activated, enters: authored::card_8802::RULES.enters, entry: authored::card_8802::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 2 }, rules: &authored::card_8802::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Illustrious Historian", oracle_id: Some("5a131407-c217-48fc-aa15-9e3392445768"), mana_cost: "{1}{R}", type_line: "Creature — Human Shaman", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8803::RULES.keywords, deck_limit: authored::card_8803::RULES.deck_limit }, effect: authored::card_8803::RULES.checked_effect(), triggers: authored::card_8803::RULES.triggers, activated: authored::card_8803::RULES.activated, enters: authored::card_8803::RULES.enters, entry: authored::card_8803::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_8803::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mascot Interception", oracle_id: Some("ae3da0be-2a3f-498a-8854-73d0a5526ec2"), mana_cost: "{3}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8804::RULES.keywords, deck_limit: authored::card_8804::RULES.deck_limit }, effect: authored::card_8804::RULES.checked_effect(), triggers: authored::card_8804::RULES.triggers, activated: authored::card_8804::RULES.activated, enters: authored::card_8804::RULES.enters, entry: authored::card_8804::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_8804::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pigment Storm", oracle_id: Some("89abdf4c-ba9d-4602-ae50-cf79c68ea08d"), mana_cost: "{3}{R}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8805::RULES.keywords, deck_limit: authored::card_8805::RULES.deck_limit }, effect: authored::card_8805::RULES.checked_effect(), triggers: authored::card_8805::RULES.triggers, activated: authored::card_8805::RULES.activated, enters: authored::card_8805::RULES.enters, entry: authored::card_8805::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_8805::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pillardrop Warden", oracle_id: Some("6ee2a7ba-a676-4d05-b214-7db52e41afe7"), mana_cost: "{3}{R}", type_line: "Creature — Spirit Dwarf", oracle_keywords: &["Reach"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8806::RULES.keywords, deck_limit: authored::card_8806::RULES.deck_limit }, effect: authored::card_8806::RULES.checked_effect(), triggers: authored::card_8806::RULES.triggers, activated: authored::card_8806::RULES.activated, enters: authored::card_8806::RULES.enters, entry: authored::card_8806::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_8806::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Retriever Phoenix", oracle_id: Some("279e573d-b7a3-4e62-a708-3ec992d97972"), mana_cost: "{3}{R}", type_line: "Creature — Phoenix", oracle_keywords: &["Flying", "Haste", "Learn"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8807::RULES.keywords, deck_limit: authored::card_8807::RULES.deck_limit }, effect: authored::card_8807::RULES.checked_effect(), triggers: authored::card_8807::RULES.triggers, activated: authored::card_8807::RULES.activated, enters: authored::card_8807::RULES.enters, entry: authored::card_8807::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_8807::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Start from Scratch", oracle_id: Some("d8e255ec-7d66-43f6-b5f0-712f5957687f"), mana_cost: "{2}{R}", type_line: "Sorcery — Lesson", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8808::RULES.keywords, deck_limit: authored::card_8808::RULES.deck_limit }, effect: authored::card_8808::RULES.checked_effect(), triggers: authored::card_8808::RULES.triggers, activated: authored::card_8808::RULES.activated, enters: authored::card_8808::RULES.enters, entry: authored::card_8808::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_8808::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Storm-Kiln Artist", oracle_id: Some("a145ff8c-5812-4bcb-bd16-9839dc25121d"), mana_cost: "{3}{R}", type_line: "Creature — Dwarf Shaman", oracle_keywords: &["Treasure", "Magecraft"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8809::RULES.keywords, deck_limit: authored::card_8809::RULES.deck_limit }, effect: authored::card_8809::RULES.checked_effect(), triggers: authored::card_8809::RULES.triggers, activated: authored::card_8809::RULES.activated, enters: authored::card_8809::RULES.enters, entry: authored::card_8809::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_8809::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Sudden Breakthrough", oracle_id: Some("f5576cd4-6b21-4b29-902c-9c1fbdd7b2be"), mana_cost: "{1}{R}", type_line: "Instant", oracle_keywords: &["Treasure"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8810::RULES.keywords, deck_limit: authored::card_8810::RULES.deck_limit }, effect: authored::card_8810::RULES.checked_effect(), triggers: authored::card_8810::RULES.triggers, activated: authored::card_8810::RULES.activated, enters: authored::card_8810::RULES.enters, entry: authored::card_8810::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_8810::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tome Shredder", oracle_id: Some("b145952b-52e3-4a66-b47e-f08a489f9443"), mana_cost: "{2}{R}", type_line: "Creature — Wolf", oracle_keywords: &["Haste"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8811::RULES.keywords, deck_limit: authored::card_8811::RULES.deck_limit }, effect: authored::card_8811::RULES.checked_effect(), triggers: authored::card_8811::RULES.triggers, activated: authored::card_8811::RULES.activated, enters: authored::card_8811::RULES.enters, entry: authored::card_8811::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_8811::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Twinscroll Shaman", oracle_id: Some("a2f867cd-410d-4524-8660-38ad142f6b1f"), mana_cost: "{2}{R}", type_line: "Creature — Dwarf Shaman", oracle_keywords: &["Double strike"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8812::RULES.keywords, deck_limit: authored::card_8812::RULES.deck_limit }, effect: authored::card_8812::RULES.checked_effect(), triggers: authored::card_8812::RULES.triggers, activated: authored::card_8812::RULES.activated, enters: authored::card_8812::RULES.enters, entry: authored::card_8812::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_8812::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Accomplished Alchemist", oracle_id: Some("97e18a8d-9068-4782-a744-280d28c68228"), mana_cost: "{3}{G}", type_line: "Creature — Elf Druid", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8813::RULES.keywords, deck_limit: authored::card_8813::RULES.deck_limit }, effect: authored::card_8813::RULES.checked_effect(), triggers: authored::card_8813::RULES.triggers, activated: authored::card_8813::RULES.activated, enters: authored::card_8813::RULES.enters, entry: authored::card_8813::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_8813::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Basic Conjuration", oracle_id: Some("547ab16c-b8d1-4357-9219-7cabde80f5ba"), mana_cost: "{1}{G}{G}", type_line: "Sorcery — Lesson", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8814::RULES.keywords, deck_limit: authored::card_8814::RULES.deck_limit }, effect: authored::card_8814::RULES.checked_effect(), triggers: authored::card_8814::RULES.triggers, activated: authored::card_8814::RULES.activated, enters: authored::card_8814::RULES.enters, entry: authored::card_8814::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 1 }, rules: &authored::card_8814::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bayou Groff", oracle_id: Some("e83b2790-3cec-429c-a65d-6f4c7d025d37"), mana_cost: "{1}{G}", type_line: "Creature — Plant Dog", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8815::RULES.keywords, deck_limit: authored::card_8815::RULES.deck_limit }, effect: authored::card_8815::RULES.checked_effect(), triggers: authored::card_8815::RULES.triggers, activated: authored::card_8815::RULES.activated, enters: authored::card_8815::RULES.enters, entry: authored::card_8815::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_8815::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Big Play", oracle_id: Some("607425ac-9e90-4c9e-88bf-72f8a76cce97"), mana_cost: "{1}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8816::RULES.keywords, deck_limit: authored::card_8816::RULES.deck_limit }, effect: authored::card_8816::RULES.checked_effect(), triggers: authored::card_8816::RULES.triggers, activated: authored::card_8816::RULES.activated, enters: authored::card_8816::RULES.enters, entry: authored::card_8816::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_8816::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Bookwurm", oracle_id: Some("ce77fff1-32f8-4a55-9124-b1dafe95840d"), mana_cost: "{7}{G}", type_line: "Creature — Wurm", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8817::RULES.keywords, deck_limit: authored::card_8817::RULES.deck_limit }, effect: authored::card_8817::RULES.checked_effect(), triggers: authored::card_8817::RULES.triggers, activated: authored::card_8817::RULES.activated, enters: authored::card_8817::RULES.enters, entry: authored::card_8817::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 7 }, rules: &authored::card_8817::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Charge Through", oracle_id: Some("7e24b4da-9728-43a0-8af4-f513a3e1104b"), mana_cost: "{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8818::RULES.keywords, deck_limit: authored::card_8818::RULES.deck_limit }, effect: authored::card_8818::RULES.checked_effect(), triggers: authored::card_8818::RULES.triggers, activated: authored::card_8818::RULES.activated, enters: authored::card_8818::RULES.enters, entry: authored::card_8818::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_8818::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Containment Breach", oracle_id: Some("043dd2e5-21e4-49b9-90b2-831e587b2238"), mana_cost: "{2}{G}", type_line: "Sorcery — Lesson", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8819::RULES.keywords, deck_limit: authored::card_8819::RULES.deck_limit }, effect: authored::card_8819::RULES.checked_effect(), triggers: authored::card_8819::RULES.triggers, activated: authored::card_8819::RULES.activated, enters: authored::card_8819::RULES.enters, entry: authored::card_8819::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_8819::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Devouring Tendrils", oracle_id: Some("c0112586-3826-452e-9e44-7e6edd197f78"), mana_cost: "{1}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8820::RULES.keywords, deck_limit: authored::card_8820::RULES.deck_limit }, effect: authored::card_8820::RULES.checked_effect(), triggers: authored::card_8820::RULES.triggers, activated: authored::card_8820::RULES.activated, enters: authored::card_8820::RULES.enters, entry: authored::card_8820::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_8820::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dragonsguard Elite", oracle_id: Some("9bc966b3-1b6e-4bea-ab1d-321bc03d2bc7"), mana_cost: "{1}{G}", type_line: "Creature — Human Druid", oracle_keywords: &["Magecraft", "Double"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8821::RULES.keywords, deck_limit: authored::card_8821::RULES.deck_limit }, effect: authored::card_8821::RULES.checked_effect(), triggers: authored::card_8821::RULES.triggers, activated: authored::card_8821::RULES.activated, enters: authored::card_8821::RULES.enters, entry: authored::card_8821::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_8821::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Ecological Appreciation", oracle_id: Some("0635ab65-fc1a-4e43-9e11-3a1ad3093830"), mana_cost: "{X}{2}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8822::RULES.keywords, deck_limit: authored::card_8822::RULES.deck_limit }, effect: authored::card_8822::RULES.checked_effect(), triggers: authored::card_8822::RULES.triggers, activated: authored::card_8822::RULES.activated, enters: authored::card_8822::RULES.enters, entry: authored::card_8822::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_8822::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Emergent Sequence", oracle_id: Some("dc859ce2-a267-481f-80d5-2cc38935baa0"), mana_cost: "{1}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8823::RULES.keywords, deck_limit: authored::card_8823::RULES.deck_limit }, effect: authored::card_8823::RULES.checked_effect(), triggers: authored::card_8823::RULES.triggers, activated: authored::card_8823::RULES.activated, enters: authored::card_8823::RULES.enters, entry: authored::card_8823::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_8823::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Exponential Growth", oracle_id: Some("18616f70-e30c-4ff7-b62a-55939a96ca1b"), mana_cost: "{X}{X}{G}{G}", type_line: "Sorcery", oracle_keywords: &["Double"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8824::RULES.keywords, deck_limit: authored::card_8824::RULES.deck_limit }, effect: authored::card_8824::RULES.checked_effect(), triggers: authored::card_8824::RULES.triggers, activated: authored::card_8824::RULES.activated, enters: authored::card_8824::RULES.enters, entry: authored::card_8824::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 0 }, rules: &authored::card_8824::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Field Trip", oracle_id: Some("29423b70-7cb7-4617-898c-78a38eb233ad"), mana_cost: "{2}{G}", type_line: "Sorcery", oracle_keywords: &["Learn"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8825::RULES.keywords, deck_limit: authored::card_8825::RULES.deck_limit }, effect: authored::card_8825::RULES.checked_effect(), triggers: authored::card_8825::RULES.triggers, activated: authored::card_8825::RULES.activated, enters: authored::card_8825::RULES.enters, entry: authored::card_8825::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_8825::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fortifying Draught", oracle_id: Some("a34c78c6-ffbc-4461-a66d-1253a7aa963b"), mana_cost: "{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8826::RULES.keywords, deck_limit: authored::card_8826::RULES.deck_limit }, effect: authored::card_8826::RULES.checked_effect(), triggers: authored::card_8826::RULES.triggers, activated: authored::card_8826::RULES.activated, enters: authored::card_8826::RULES.enters, entry: authored::card_8826::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_8826::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Gnarled Professor", oracle_id: Some("e66083f0-62a9-4ff7-8bb0-3eafc6d2e95d"), mana_cost: "{2}{G}{G}", type_line: "Creature — Treefolk Druid", oracle_keywords: &["Trample", "Learn"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8827::RULES.keywords, deck_limit: authored::card_8827::RULES.deck_limit }, effect: authored::card_8827::RULES.checked_effect(), triggers: authored::card_8827::RULES.triggers, activated: authored::card_8827::RULES.activated, enters: authored::card_8827::RULES.enters, entry: authored::card_8827::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 2 }, rules: &authored::card_8827::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Honor Troll", oracle_id: Some("98c059ed-d749-4f66-bda1-6352976198f0"), mana_cost: "{2}{G}", type_line: "Creature — Troll Druid", oracle_keywords: &["Vigilance"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8828::RULES.keywords, deck_limit: authored::card_8828::RULES.deck_limit }, effect: authored::card_8828::RULES.checked_effect(), triggers: authored::card_8828::RULES.triggers, activated: authored::card_8828::RULES.activated, enters: authored::card_8828::RULES.enters, entry: authored::card_8828::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_8828::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Karok Wrangler", oracle_id: Some("031f629f-7a9a-4143-9f5d-434ed1c23b7f"), mana_cost: "{4}{G}", type_line: "Creature — Elf Druid", oracle_keywords: &["Magecraft"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8829::RULES.keywords, deck_limit: authored::card_8829::RULES.deck_limit }, effect: authored::card_8829::RULES.checked_effect(), triggers: authored::card_8829::RULES.triggers, activated: authored::card_8829::RULES.activated, enters: authored::card_8829::RULES.enters, entry: authored::card_8829::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 4 }, rules: &authored::card_8829::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Leyline Invocation", oracle_id: Some("9f2e713f-c7d5-4c91-9934-9e36888244fd"), mana_cost: "{5}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8830::RULES.keywords, deck_limit: authored::card_8830::RULES.deck_limit }, effect: authored::card_8830::RULES.checked_effect(), triggers: authored::card_8830::RULES.triggers, activated: authored::card_8830::RULES.activated, enters: authored::card_8830::RULES.enters, entry: authored::card_8830::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 5 }, rules: &authored::card_8830::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mage Duel", oracle_id: Some("763882f9-a7ad-4fb1-bdf4-c9a158d4b68e"), mana_cost: "{2}{G}", type_line: "Sorcery", oracle_keywords: &["Fight"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8831::RULES.keywords, deck_limit: authored::card_8831::RULES.deck_limit }, effect: authored::card_8831::RULES.checked_effect(), triggers: authored::card_8831::RULES.triggers, activated: authored::card_8831::RULES.activated, enters: authored::card_8831::RULES.enters, entry: authored::card_8831::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_8831::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Master Symmetrist", oracle_id: Some("ffce416c-90c6-43ed-9019-e5a32accad6d"), mana_cost: "{2}{G}{G}", type_line: "Creature — Rhino Druid", oracle_keywords: &["Reach"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8832::RULES.keywords, deck_limit: authored::card_8832::RULES.deck_limit }, effect: authored::card_8832::RULES.checked_effect(), triggers: authored::card_8832::RULES.triggers, activated: authored::card_8832::RULES.activated, enters: authored::card_8832::RULES.enters, entry: authored::card_8832::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 2 }, rules: &authored::card_8832::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Overgrown Arch", oracle_id: Some("802f8bcd-9219-48cd-a4c5-d9ea9ef60c9e"), mana_cost: "{1}{G}", type_line: "Creature — Plant Wall", oracle_keywords: &["Learn", "Defender"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8833::RULES.keywords, deck_limit: authored::card_8833::RULES.deck_limit }, effect: authored::card_8833::RULES.checked_effect(), triggers: authored::card_8833::RULES.triggers, activated: authored::card_8833::RULES.activated, enters: authored::card_8833::RULES.enters, entry: authored::card_8833::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_8833::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Professor of Zoomancy", oracle_id: Some("a22b8220-b41d-4b58-aa68-2c65ce37c517"), mana_cost: "{3}{G}", type_line: "Creature — Bear Druid", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8834::RULES.keywords, deck_limit: authored::card_8834::RULES.deck_limit }, effect: authored::card_8834::RULES.checked_effect(), triggers: authored::card_8834::RULES.triggers, activated: authored::card_8834::RULES.activated, enters: authored::card_8834::RULES.enters, entry: authored::card_8834::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_8834::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Reckless Amplimancer", oracle_id: Some("1c264f6e-caa7-44cb-8719-86212292679c"), mana_cost: "{1}{G}", type_line: "Creature — Elf Druid", oracle_keywords: &["Double"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8835::RULES.keywords, deck_limit: authored::card_8835::RULES.deck_limit }, effect: authored::card_8835::RULES.checked_effect(), triggers: authored::card_8835::RULES.triggers, activated: authored::card_8835::RULES.activated, enters: authored::card_8835::RULES.enters, entry: authored::card_8835::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_8835::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Scurrid Colony", oracle_id: Some("7dd68fd9-f5a7-49ee-aa36-93d646254335"), mana_cost: "{1}{G}", type_line: "Creature — Squirrel", oracle_keywords: &["Reach"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8836::RULES.keywords, deck_limit: authored::card_8836::RULES.deck_limit }, effect: authored::card_8836::RULES.checked_effect(), triggers: authored::card_8836::RULES.triggers, activated: authored::card_8836::RULES.activated, enters: authored::card_8836::RULES.enters, entry: authored::card_8836::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_8836::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spined Karok", oracle_id: Some("7341a04a-b6d6-4106-b1c3-3483f9d37663"), mana_cost: "{2}{G}", type_line: "Creature — Crocodile", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8837::RULES.keywords, deck_limit: authored::card_8837::RULES.deck_limit }, effect: authored::card_8837::RULES.checked_effect(), triggers: authored::card_8837::RULES.triggers, activated: authored::card_8837::RULES.activated, enters: authored::card_8837::RULES.enters, entry: authored::card_8837::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_8837::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Springmane Cervin", oracle_id: Some("4e964f31-c764-4af5-8c27-a46fd721fab4"), mana_cost: "{2}{G}", type_line: "Creature — Elk", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8838::RULES.keywords, deck_limit: authored::card_8838::RULES.deck_limit }, effect: authored::card_8838::RULES.checked_effect(), triggers: authored::card_8838::RULES.triggers, activated: authored::card_8838::RULES.activated, enters: authored::card_8838::RULES.enters, entry: authored::card_8838::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_8838::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tangletrap", oracle_id: Some("75effdde-0427-4e5a-bd6d-c3118f301520"), mana_cost: "{1}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8839::RULES.keywords, deck_limit: authored::card_8839::RULES.deck_limit }, effect: authored::card_8839::RULES.checked_effect(), triggers: authored::card_8839::RULES.triggers, activated: authored::card_8839::RULES.activated, enters: authored::card_8839::RULES.enters, entry: authored::card_8839::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_8839::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Verdant Mastery", oracle_id: Some("b392fabc-51f2-4ae4-b21c-1c662e4c6953"), mana_cost: "{5}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8840::RULES.keywords, deck_limit: authored::card_8840::RULES.deck_limit }, effect: authored::card_8840::RULES.checked_effect(), triggers: authored::card_8840::RULES.triggers, activated: authored::card_8840::RULES.activated, enters: authored::card_8840::RULES.enters, entry: authored::card_8840::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 5 }, rules: &authored::card_8840::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Augmenter Pugilist", oracle_id: Some("9110339d-72ba-4132-801f-cd2fd738b71d"), mana_cost: "{1}{G}{G}", type_line: "Creature — Troll Druid", oracle_keywords: &["Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8841::RULES.keywords, deck_limit: authored::card_8841::RULES.deck_limit }, effect: authored::card_8841::RULES.checked_effect(), triggers: authored::card_8841::RULES.triggers, activated: authored::card_8841::RULES.activated, enters: authored::card_8841::RULES.enters, entry: authored::card_8841::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 1 }, rules: &authored::card_8841::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Echoing Equation", oracle_id: None, mana_cost: "{3}{U}{U}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8842::RULES.keywords, deck_limit: authored::card_8842::RULES.deck_limit }, effect: authored::card_8842::RULES.checked_effect(), triggers: authored::card_8842::RULES.triggers, activated: authored::card_8842::RULES.activated, enters: authored::card_8842::RULES.enters, entry: authored::card_8842::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_8842::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Blex, Vexing Pest", oracle_id: Some("b2c53124-e422-4786-8135-67c350d71a36"), mana_cost: "{2}{G}", type_line: "Legendary Creature — Pest", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8843::RULES.keywords, deck_limit: authored::card_8843::RULES.deck_limit }, effect: authored::card_8843::RULES.checked_effect(), triggers: authored::card_8843::RULES.triggers, activated: authored::card_8843::RULES.activated, enters: authored::card_8843::RULES.enters, entry: authored::card_8843::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_8843::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Search for Blex", oracle_id: None, mana_cost: "{2}{B}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8844::RULES.keywords, deck_limit: authored::card_8844::RULES.deck_limit }, effect: authored::card_8844::RULES.checked_effect(), triggers: authored::card_8844::RULES.triggers, activated: authored::card_8844::RULES.activated, enters: authored::card_8844::RULES.enters, entry: authored::card_8844::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 2 }, rules: &authored::card_8844::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Extus, Oriq Overlord", oracle_id: Some("0b299983-9f0f-404a-acd1-8f142572b1f1"), mana_cost: "{1}{W}{B}{B}", type_line: "Legendary Creature — Human Warlock", oracle_keywords: &["Magecraft", "Double strike"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8845::RULES.keywords, deck_limit: authored::card_8845::RULES.deck_limit }, effect: authored::card_8845::RULES.checked_effect(), triggers: authored::card_8845::RULES.triggers, activated: authored::card_8845::RULES.activated, enters: authored::card_8845::RULES.enters, entry: authored::card_8845::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 2, 0, 0, 0], generic: 1 }, rules: &authored::card_8845::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Awaken the Blood Avatar", oracle_id: None, mana_cost: "{6}{B}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8846::RULES.keywords, deck_limit: authored::card_8846::RULES.deck_limit }, effect: authored::card_8846::RULES.checked_effect(), triggers: authored::card_8846::RULES.triggers, activated: authored::card_8846::RULES.activated, enters: authored::card_8846::RULES.enters, entry: authored::card_8846::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 1, 0, 0], generic: 6 }, rules: &authored::card_8846::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Flamescroll Celebrant", oracle_id: Some("5f1d3d22-18f7-42b7-8039-ef7aa5d29856"), mana_cost: "{1}{R}", type_line: "Creature — Human Shaman", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8847::RULES.keywords, deck_limit: authored::card_8847::RULES.deck_limit }, effect: authored::card_8847::RULES.checked_effect(), triggers: authored::card_8847::RULES.triggers, activated: authored::card_8847::RULES.activated, enters: authored::card_8847::RULES.enters, entry: authored::card_8847::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_8847::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Revel in Silence", oracle_id: None, mana_cost: "{W}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8848::RULES.keywords, deck_limit: authored::card_8848::RULES.deck_limit }, effect: authored::card_8848::RULES.checked_effect(), triggers: authored::card_8848::RULES.triggers, activated: authored::card_8848::RULES.activated, enters: authored::card_8848::RULES.enters, entry: authored::card_8848::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8848::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Jadzi, Oracle of Arcavios", oracle_id: Some("ca79cd3f-13ba-4d11-b885-48a504ae69aa"), mana_cost: "{6}{U}{U}", type_line: "Legendary Creature — Human Wizard", oracle_keywords: &["Magecraft"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8849::RULES.keywords, deck_limit: authored::card_8849::RULES.deck_limit }, effect: authored::card_8849::RULES.checked_effect(), triggers: authored::card_8849::RULES.triggers, activated: authored::card_8849::RULES.activated, enters: authored::card_8849::RULES.enters, entry: authored::card_8849::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 6 }, rules: &authored::card_8849::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Journey to the Oracle", oracle_id: None, mana_cost: "{2}{G}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8850::RULES.keywords, deck_limit: authored::card_8850::RULES.deck_limit }, effect: authored::card_8850::RULES.checked_effect(), triggers: authored::card_8850::RULES.triggers, activated: authored::card_8850::RULES.activated, enters: authored::card_8850::RULES.enters, entry: authored::card_8850::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 2 }, rules: &authored::card_8850::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kianne, Dean of Substance", oracle_id: Some("9eab65ee-e8be-4fa6-9634-fb03582bd745"), mana_cost: "{2}{G}", type_line: "Legendary Creature — Elf Druid", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8851::RULES.keywords, deck_limit: authored::card_8851::RULES.deck_limit }, effect: authored::card_8851::RULES.checked_effect(), triggers: authored::card_8851::RULES.triggers, activated: authored::card_8851::RULES.activated, enters: authored::card_8851::RULES.enters, entry: authored::card_8851::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_8851::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Imbraham, Dean of Theory", oracle_id: None, mana_cost: "{2}{U}{U}", type_line: "Legendary Creature — Bird Wizard", oracle_keywords: &["Flying"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8852::RULES.keywords, deck_limit: authored::card_8852::RULES.deck_limit }, effect: authored::card_8852::RULES.checked_effect(), triggers: authored::card_8852::RULES.triggers, activated: authored::card_8852::RULES.activated, enters: authored::card_8852::RULES.enters, entry: authored::card_8852::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8852::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mila, Crafty Companion", oracle_id: Some("ee524e82-35c4-4cae-b65e-3e147eac2927"), mana_cost: "{1}{W}{W}", type_line: "Legendary Creature — Fox", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8853::RULES.keywords, deck_limit: authored::card_8853::RULES.deck_limit }, effect: authored::card_8853::RULES.checked_effect(), triggers: authored::card_8853::RULES.triggers, activated: authored::card_8853::RULES.activated, enters: authored::card_8853::RULES.enters, entry: authored::card_8853::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8853::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lukka, Wayward Bonder", oracle_id: None, mana_cost: "{4}{R}{R}", type_line: "Legendary Planeswalker — Lukka", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8854::RULES.keywords, deck_limit: authored::card_8854::RULES.deck_limit }, effect: authored::card_8854::RULES.checked_effect(), triggers: authored::card_8854::RULES.triggers, activated: authored::card_8854::RULES.activated, enters: authored::card_8854::RULES.enters, entry: authored::card_8854::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 4 }, rules: &authored::card_8854::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pestilent Cauldron", oracle_id: Some("78780f37-f215-4ae1-adce-6255b0146873"), mana_cost: "{2}{B}", type_line: "Artifact", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8855::RULES.keywords, deck_limit: authored::card_8855::RULES.deck_limit }, effect: authored::card_8855::RULES.checked_effect(), triggers: authored::card_8855::RULES.triggers, activated: authored::card_8855::RULES.activated, enters: authored::card_8855::RULES.enters, entry: authored::card_8855::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_8855::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Restorative Burst", oracle_id: None, mana_cost: "{3}{G}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8856::RULES.keywords, deck_limit: authored::card_8856::RULES.deck_limit }, effect: authored::card_8856::RULES.checked_effect(), triggers: authored::card_8856::RULES.triggers, activated: authored::card_8856::RULES.activated, enters: authored::card_8856::RULES.enters, entry: authored::card_8856::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 3 }, rules: &authored::card_8856::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Plargg, Dean of Chaos", oracle_id: Some("a0e85762-e433-4a23-bbee-69daeebb5898"), mana_cost: "{1}{R}", type_line: "Legendary Creature — Orc Shaman", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8857::RULES.keywords, deck_limit: authored::card_8857::RULES.deck_limit }, effect: authored::card_8857::RULES.checked_effect(), triggers: authored::card_8857::RULES.triggers, activated: authored::card_8857::RULES.activated, enters: authored::card_8857::RULES.enters, entry: authored::card_8857::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_8857::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Augusta, Dean of Order", oracle_id: None, mana_cost: "{2}{W}", type_line: "Legendary Creature — Human Cleric", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8858::RULES.keywords, deck_limit: authored::card_8858::RULES.deck_limit }, effect: authored::card_8858::RULES.checked_effect(), triggers: authored::card_8858::RULES.triggers, activated: authored::card_8858::RULES.activated, enters: authored::card_8858::RULES.enters, entry: authored::card_8858::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8858::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rowan, Scholar of Sparks", oracle_id: Some("dd06c11c-c4fd-414e-ac63-5556f31491f5"), mana_cost: "{2}{R}", type_line: "Legendary Planeswalker — Rowan", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8859::RULES.keywords, deck_limit: authored::card_8859::RULES.deck_limit }, effect: authored::card_8859::RULES.checked_effect(), triggers: authored::card_8859::RULES.triggers, activated: authored::card_8859::RULES.activated, enters: authored::card_8859::RULES.enters, entry: authored::card_8859::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_8859::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Will, Scholar of Frost", oracle_id: None, mana_cost: "{4}{U}", type_line: "Legendary Planeswalker — Will", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8860::RULES.keywords, deck_limit: authored::card_8860::RULES.deck_limit }, effect: authored::card_8860::RULES.checked_effect(), triggers: authored::card_8860::RULES.triggers, activated: authored::card_8860::RULES.activated, enters: authored::card_8860::RULES.enters, entry: authored::card_8860::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_8860::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Selfless Glyphweaver", oracle_id: Some("4507d35a-f7f3-4abe-b06b-90c5331b533a"), mana_cost: "{2}{W}", type_line: "Creature — Human Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8861::RULES.keywords, deck_limit: authored::card_8861::RULES.deck_limit }, effect: authored::card_8861::RULES.checked_effect(), triggers: authored::card_8861::RULES.triggers, activated: authored::card_8861::RULES.activated, enters: authored::card_8861::RULES.enters, entry: authored::card_8861::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8861::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Deadly Vanity", oracle_id: None, mana_cost: "{5}{B}{B}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8862::RULES.keywords, deck_limit: authored::card_8862::RULES.deck_limit }, effect: authored::card_8862::RULES.checked_effect(), triggers: authored::card_8862::RULES.triggers, activated: authored::card_8862::RULES.activated, enters: authored::card_8862::RULES.enters, entry: authored::card_8862::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 3, 0, 0, 0], generic: 5 }, rules: &authored::card_8862::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shaile, Dean of Radiance", oracle_id: Some("b0907441-30fe-436a-b29c-585b57eabfc3"), mana_cost: "{1}{W}", type_line: "Legendary Creature — Bird Cleric", oracle_keywords: &["Flying", "Vigilance"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8863::RULES.keywords, deck_limit: authored::card_8863::RULES.deck_limit }, effect: authored::card_8863::RULES.checked_effect(), triggers: authored::card_8863::RULES.triggers, activated: authored::card_8863::RULES.activated, enters: authored::card_8863::RULES.enters, entry: authored::card_8863::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8863::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Embrose, Dean of Shadow", oracle_id: None, mana_cost: "{2}{B}{B}", type_line: "Legendary Creature — Human Warlock", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8864::RULES.keywords, deck_limit: authored::card_8864::RULES.deck_limit }, effect: authored::card_8864::RULES.checked_effect(), triggers: authored::card_8864::RULES.triggers, activated: authored::card_8864::RULES.activated, enters: authored::card_8864::RULES.enters, entry: authored::card_8864::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 2 }, rules: &authored::card_8864::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Torrent Sculptor", oracle_id: Some("8a9fe2dd-50a7-4010-96ba-df4dec265e16"), mana_cost: "{2}{U}{U}", type_line: "Creature — Merfolk Wizard", oracle_keywords: &["Ward"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8865::RULES.keywords, deck_limit: authored::card_8865::RULES.deck_limit }, effect: authored::card_8865::RULES.checked_effect(), triggers: authored::card_8865::RULES.triggers, activated: authored::card_8865::RULES.activated, enters: authored::card_8865::RULES.enters, entry: authored::card_8865::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8865::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Flamethrower Sonata", oracle_id: None, mana_cost: "{1}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8866::RULES.keywords, deck_limit: authored::card_8866::RULES.deck_limit }, effect: authored::card_8866::RULES.checked_effect(), triggers: authored::card_8866::RULES.triggers, activated: authored::card_8866::RULES.activated, enters: authored::card_8866::RULES.enters, entry: authored::card_8866::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_8866::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Uvilda, Dean of Perfection", oracle_id: Some("63c4915f-5ad9-468f-95c5-d44f1b71631e"), mana_cost: "{2}{U}", type_line: "Legendary Creature — Djinn Wizard", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8867::RULES.keywords, deck_limit: authored::card_8867::RULES.deck_limit }, effect: authored::card_8867::RULES.checked_effect(), triggers: authored::card_8867::RULES.triggers, activated: authored::card_8867::RULES.activated, enters: authored::card_8867::RULES.enters, entry: authored::card_8867::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8867::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Nassari, Dean of Expression", oracle_id: None, mana_cost: "{3}{R}{R}", type_line: "Legendary Creature — Efreet Shaman", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8868::RULES.keywords, deck_limit: authored::card_8868::RULES.deck_limit }, effect: authored::card_8868::RULES.checked_effect(), triggers: authored::card_8868::RULES.triggers, activated: authored::card_8868::RULES.activated, enters: authored::card_8868::RULES.enters, entry: authored::card_8868::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_8868::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Valentin, Dean of the Vein", oracle_id: Some("6e1aa07a-5d9b-4daf-8dc4-c1717360855f"), mana_cost: "{B}", type_line: "Legendary Creature — Vampire Warlock", oracle_keywords: &["Lifelink", "Menace"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8869::RULES.keywords, deck_limit: authored::card_8869::RULES.deck_limit }, effect: authored::card_8869::RULES.checked_effect(), triggers: authored::card_8869::RULES.triggers, activated: authored::card_8869::RULES.activated, enters: authored::card_8869::RULES.enters, entry: authored::card_8869::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_8869::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lisette, Dean of the Root", oracle_id: None, mana_cost: "{2}{G}{G}", type_line: "Legendary Creature — Human Druid", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8870::RULES.keywords, deck_limit: authored::card_8870::RULES.deck_limit }, effect: authored::card_8870::RULES.checked_effect(), triggers: authored::card_8870::RULES.triggers, activated: authored::card_8870::RULES.activated, enters: authored::card_8870::RULES.enters, entry: authored::card_8870::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 2 }, rules: &authored::card_8870::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Aether Helix", oracle_id: Some("9c83979a-b354-4e20-9638-85e8f354da81"), mana_cost: "{3}{G}{U}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8871::RULES.keywords, deck_limit: authored::card_8871::RULES.deck_limit }, effect: authored::card_8871::RULES.checked_effect(), triggers: authored::card_8871::RULES.triggers, activated: authored::card_8871::RULES.activated, enters: authored::card_8871::RULES.enters, entry: authored::card_8871::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_8871::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Beledros Witherbloom", oracle_id: Some("90194ff1-db61-463f-b5a3-15cd85311d0e"), mana_cost: "{5}{B}{G}", type_line: "Legendary Creature — Elder Dragon", oracle_keywords: &["Flying"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8872::RULES.keywords, deck_limit: authored::card_8872::RULES.deck_limit }, effect: authored::card_8872::RULES.checked_effect(), triggers: authored::card_8872::RULES.triggers, activated: authored::card_8872::RULES.activated, enters: authored::card_8872::RULES.enters, entry: authored::card_8872::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 5 }, rules: &authored::card_8872::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Biomathematician", oracle_id: Some("70868667-a843-4954-863f-990854188c53"), mana_cost: "{1}{G}{U}", type_line: "Creature — Human Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8873::RULES.keywords, deck_limit: authored::card_8873::RULES.deck_limit }, effect: authored::card_8873::RULES.checked_effect(), triggers: authored::card_8873::RULES.triggers, activated: authored::card_8873::RULES.activated, enters: authored::card_8873::RULES.enters, entry: authored::card_8873::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_8873::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Blade Historian", oracle_id: Some("314f0a96-5e91-42a3-9d75-3f641f22a9ee"), mana_cost: "{R/W}{R/W}{R/W}{R/W}", type_line: "Creature — Human Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8874::RULES.keywords, deck_limit: authored::card_8874::RULES.deck_limit }, effect: authored::card_8874::RULES.checked_effect(), triggers: authored::card_8874::RULES.triggers, activated: authored::card_8874::RULES.activated, enters: authored::card_8874::RULES.enters, entry: authored::card_8874::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [4, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8874::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Blood Researcher", oracle_id: Some("a465ba74-615a-4261-b4a0-fcb0819f10b3"), mana_cost: "{1}{B}{G}", type_line: "Creature — Vampire Druid", oracle_keywords: &["Menace"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8875::RULES.keywords, deck_limit: authored::card_8875::RULES.deck_limit }, effect: authored::card_8875::RULES.checked_effect(), triggers: authored::card_8875::RULES.triggers, activated: authored::card_8875::RULES.activated, enters: authored::card_8875::RULES.enters, entry: authored::card_8875::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 1 }, rules: &authored::card_8875::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Blot Out the Sky", oracle_id: Some("ded78090-c6a1-4c9d-b7b9-b433b1d963b6"), mana_cost: "{X}{W}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8876::RULES.keywords, deck_limit: authored::card_8876::RULES.deck_limit }, effect: authored::card_8876::RULES.checked_effect(), triggers: authored::card_8876::RULES.triggers, activated: authored::card_8876::RULES.activated, enters: authored::card_8876::RULES.enters, entry: authored::card_8876::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_8876::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Body of Research", oracle_id: Some("e0c21b32-f672-4496-91ed-7b7f351eb539"), mana_cost: "{G}{G}{G}{U}{U}{U}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8877::RULES.keywords, deck_limit: authored::card_8877::RULES.deck_limit }, effect: authored::card_8877::RULES.checked_effect(), triggers: authored::card_8877::RULES.triggers, activated: authored::card_8877::RULES.activated, enters: authored::card_8877::RULES.enters, entry: authored::card_8877::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 3, 0, 0, 3, 0], generic: 0 }, rules: &authored::card_8877::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Closing Statement", oracle_id: Some("79ac7b6a-1c25-45f6-84b4-5c4a78d6fd6e"), mana_cost: "{3}{W}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8878::RULES.keywords, deck_limit: authored::card_8878::RULES.deck_limit }, effect: authored::card_8878::RULES.checked_effect(), triggers: authored::card_8878::RULES.triggers, activated: authored::card_8878::RULES.activated, enters: authored::card_8878::RULES.enters, entry: authored::card_8878::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_8878::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cram Session", oracle_id: Some("6e5b8bb2-9dd8-4986-9d0a-659114be5a2a"), mana_cost: "{1}{B/G}", type_line: "Sorcery", oracle_keywords: &["Learn"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8879::RULES.keywords, deck_limit: authored::card_8879::RULES.deck_limit }, effect: authored::card_8879::RULES.checked_effect(), triggers: authored::card_8879::RULES.triggers, activated: authored::card_8879::RULES.activated, enters: authored::card_8879::RULES.enters, entry: authored::card_8879::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_8879::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Creative Outburst", oracle_id: Some("ffc79d71-5a1f-40a8-80af-84c85e12ba6e"), mana_cost: "{3}{U}{U}{R}{R}", type_line: "Instant", oracle_keywords: &["Treasure"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8880::RULES.keywords, deck_limit: authored::card_8880::RULES.deck_limit }, effect: authored::card_8880::RULES.checked_effect(), triggers: authored::card_8880::RULES.triggers, activated: authored::card_8880::RULES.activated, enters: authored::card_8880::RULES.enters, entry: authored::card_8880::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 2, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_8880::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Culling Ritual", oracle_id: Some("15e5136e-ed15-49a8-b027-e09436673fb4"), mana_cost: "{2}{B}{G}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8881::RULES.keywords, deck_limit: authored::card_8881::RULES.deck_limit }, effect: authored::card_8881::RULES.checked_effect(), triggers: authored::card_8881::RULES.triggers, activated: authored::card_8881::RULES.activated, enters: authored::card_8881::RULES.enters, entry: authored::card_8881::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 2 }, rules: &authored::card_8881::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Culmination of Studies", oracle_id: Some("d4e124af-d335-4c42-b60a-fe578f69f7ed"), mana_cost: "{X}{U}{R}", type_line: "Sorcery", oracle_keywords: &["Treasure"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8882::RULES.keywords, deck_limit: authored::card_8882::RULES.deck_limit }, effect: authored::card_8882::RULES.checked_effect(), triggers: authored::card_8882::RULES.triggers, activated: authored::card_8882::RULES.activated, enters: authored::card_8882::RULES.enters, entry: authored::card_8882::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_8882::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Daemogoth Titan", oracle_id: Some("a52e73bb-47cb-4912-9b81-4ae40641eabb"), mana_cost: "{B/G}{B/G}{B/G}{B/G}", type_line: "Creature — Demon", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8883::RULES.keywords, deck_limit: authored::card_8883::RULES.deck_limit }, effect: authored::card_8883::RULES.checked_effect(), triggers: authored::card_8883::RULES.triggers, activated: authored::card_8883::RULES.activated, enters: authored::card_8883::RULES.enters, entry: authored::card_8883::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 4, 0], generic: 0 }, rules: &authored::card_8883::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Daemogoth Woe-Eater", oracle_id: Some("290323d7-d8cb-4706-87d9-b920a4e2f680"), mana_cost: "{1}{B}{B/G}{G}", type_line: "Creature — Demon", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8884::RULES.keywords, deck_limit: authored::card_8884::RULES.deck_limit }, effect: authored::card_8884::RULES.checked_effect(), triggers: authored::card_8884::RULES.triggers, activated: authored::card_8884::RULES.activated, enters: authored::card_8884::RULES.enters, entry: authored::card_8884::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 2, 0], generic: 1 }, rules: &authored::card_8884::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Decisive Denial", oracle_id: Some("2d0bd780-b754-44a3-894c-a9c8aa711f05"), mana_cost: "{G}{U}", type_line: "Instant", oracle_keywords: &["Fight"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8885::RULES.keywords, deck_limit: authored::card_8885::RULES.deck_limit }, effect: authored::card_8885::RULES.checked_effect(), triggers: authored::card_8885::RULES.triggers, activated: authored::card_8885::RULES.activated, enters: authored::card_8885::RULES.enters, entry: authored::card_8885::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_8885::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dina, Soul Steeper", oracle_id: Some("2121bcb4-f5fe-447f-9112-c7e5b5c45baf"), mana_cost: "{B}{G}", type_line: "Legendary Creature — Dryad Druid", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8886::RULES.keywords, deck_limit: authored::card_8886::RULES.deck_limit }, effect: authored::card_8886::RULES.checked_effect(), triggers: authored::card_8886::RULES.triggers, activated: authored::card_8886::RULES.activated, enters: authored::card_8886::RULES.enters, entry: authored::card_8886::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 0 }, rules: &authored::card_8886::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Double Major", oracle_id: Some("ece44a82-dcf0-4439-bdd9-a09c99a6f159"), mana_cost: "{G}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8887::RULES.keywords, deck_limit: authored::card_8887::RULES.deck_limit }, effect: authored::card_8887::RULES.checked_effect(), triggers: authored::card_8887::RULES.triggers, activated: authored::card_8887::RULES.activated, enters: authored::card_8887::RULES.enters, entry: authored::card_8887::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_8887::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Dramatic Finale", oracle_id: Some("e0155236-13c5-4e01-b4de-b8fa4af846d8"), mana_cost: "{W/B}{W/B}{W/B}{W/B}", type_line: "Enchantment", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8888::RULES.keywords, deck_limit: authored::card_8888::RULES.deck_limit }, effect: authored::card_8888::RULES.checked_effect(), triggers: authored::card_8888::RULES.triggers, activated: authored::card_8888::RULES.activated, enters: authored::card_8888::RULES.enters, entry: authored::card_8888::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [0, 0, 4, 0, 0, 0], generic: 0 }, rules: &authored::card_8888::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Elemental Expressionist", oracle_id: Some("dfc45c58-821c-42f3-ab48-05b912748bdf"), mana_cost: "{U/R}{U/R}{U/R}{U/R}", type_line: "Creature — Orc Wizard", oracle_keywords: &["Magecraft"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8889::RULES.keywords, deck_limit: authored::card_8889::RULES.deck_limit }, effect: authored::card_8889::RULES.checked_effect(), triggers: authored::card_8889::RULES.triggers, activated: authored::card_8889::RULES.activated, enters: authored::card_8889::RULES.enters, entry: authored::card_8889::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 4, 0, 0], generic: 0 }, rules: &authored::card_8889::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Elemental Masterpiece", oracle_id: Some("e9f5f87d-a485-4e69-9beb-49a51230bd53"), mana_cost: "{5}{U}{R}", type_line: "Sorcery", oracle_keywords: &["Treasure"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8890::RULES.keywords, deck_limit: authored::card_8890::RULES.deck_limit }, effect: authored::card_8890::RULES.checked_effect(), triggers: authored::card_8890::RULES.triggers, activated: authored::card_8890::RULES.activated, enters: authored::card_8890::RULES.enters, entry: authored::card_8890::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 5 }, rules: &authored::card_8890::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Elemental Summoning", oracle_id: Some("f9e668f9-21af-4fd8-9a37-6505ab2234e3"), mana_cost: "{3}{U/R}{U/R}", type_line: "Sorcery — Lesson", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8891::RULES.keywords, deck_limit: authored::card_8891::RULES.deck_limit }, effect: authored::card_8891::RULES.checked_effect(), triggers: authored::card_8891::RULES.triggers, activated: authored::card_8891::RULES.activated, enters: authored::card_8891::RULES.enters, entry: authored::card_8891::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 3 }, rules: &authored::card_8891::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Eureka Moment", oracle_id: Some("0e2c11b2-d95f-4402-9a4a-afd3f7ffb8be"), mana_cost: "{2}{G}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8892::RULES.keywords, deck_limit: authored::card_8892::RULES.deck_limit }, effect: authored::card_8892::RULES.checked_effect(), triggers: authored::card_8892::RULES.triggers, activated: authored::card_8892::RULES.activated, enters: authored::card_8892::RULES.enters, entry: authored::card_8892::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 2 }, rules: &authored::card_8892::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Exhilarating Elocution", oracle_id: Some("58acd10d-d81e-49ae-9e08-cff4c6f0c6a1"), mana_cost: "{2}{W}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8893::RULES.keywords, deck_limit: authored::card_8893::RULES.deck_limit }, effect: authored::card_8893::RULES.checked_effect(), triggers: authored::card_8893::RULES.triggers, activated: authored::card_8893::RULES.activated, enters: authored::card_8893::RULES.enters, entry: authored::card_8893::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_8893::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Expressive Iteration", oracle_id: Some("c7aecca5-2f67-4245-ab2d-e723d8b23a67"), mana_cost: "{U}{R}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8894::RULES.keywords, deck_limit: authored::card_8894::RULES.deck_limit }, effect: authored::card_8894::RULES.checked_effect(), triggers: authored::card_8894::RULES.triggers, activated: authored::card_8894::RULES.activated, enters: authored::card_8894::RULES.enters, entry: authored::card_8894::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_8894::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fractal Summoning", oracle_id: Some("ce690421-db1d-4177-a2db-338f29aab623"), mana_cost: "{X}{G/U}{G/U}", type_line: "Sorcery — Lesson", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8895::RULES.keywords, deck_limit: authored::card_8895::RULES.deck_limit }, effect: authored::card_8895::RULES.checked_effect(), triggers: authored::card_8895::RULES.triggers, activated: authored::card_8895::RULES.activated, enters: authored::card_8895::RULES.enters, entry: authored::card_8895::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8895::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Fracture", oracle_id: Some("f21d0319-0509-4ac1-b6e3-10955a26fd7a"), mana_cost: "{W}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8896::RULES.keywords, deck_limit: authored::card_8896::RULES.deck_limit }, effect: authored::card_8896::RULES.checked_effect(), triggers: authored::card_8896::RULES.triggers, activated: authored::card_8896::RULES.activated, enters: authored::card_8896::RULES.enters, entry: authored::card_8896::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_8896::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Galazeth Prismari", oracle_id: Some("f9217532-f7cf-4436-b476-72d97a3147dc"), mana_cost: "{2}{U}{R}", type_line: "Legendary Creature — Elder Dragon", oracle_keywords: &["Flying", "Treasure"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8897::RULES.keywords, deck_limit: authored::card_8897::RULES.deck_limit }, effect: authored::card_8897::RULES.checked_effect(), triggers: authored::card_8897::RULES.triggers, activated: authored::card_8897::RULES.activated, enters: authored::card_8897::RULES.enters, entry: authored::card_8897::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_8897::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Golden Ratio", oracle_id: Some("724700ad-1e4e-4cbc-af7f-0b3b87ed4bc8"), mana_cost: "{1}{G}{U}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8898::RULES.keywords, deck_limit: authored::card_8898::RULES.deck_limit }, effect: authored::card_8898::RULES.checked_effect(), triggers: authored::card_8898::RULES.triggers, activated: authored::card_8898::RULES.activated, enters: authored::card_8898::RULES.enters, entry: authored::card_8898::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_8898::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Harness Infinity", oracle_id: Some("efd31076-2bbe-4c65-9166-19ec0e832b57"), mana_cost: "{1}{B}{B}{B}{G}{G}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8899::RULES.keywords, deck_limit: authored::card_8899::RULES.deck_limit }, effect: authored::card_8899::RULES.checked_effect(), triggers: authored::card_8899::RULES.triggers, activated: authored::card_8899::RULES.activated, enters: authored::card_8899::RULES.enters, entry: authored::card_8899::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 3, 0, 3, 0], generic: 1 }, rules: &authored::card_8899::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hofri Ghostforge", oracle_id: Some("663d451b-f848-41cc-b541-0c6fe37d3d54"), mana_cost: "{3}{R}{W}", type_line: "Legendary Creature — Dwarf Cleric", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8900::RULES.keywords, deck_limit: authored::card_8900::RULES.deck_limit }, effect: authored::card_8900::RULES.checked_effect(), triggers: authored::card_8900::RULES.triggers, activated: authored::card_8900::RULES.activated, enters: authored::card_8900::RULES.enters, entry: authored::card_8900::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_8900::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Humiliate", oracle_id: Some("cf18a1ca-1fb5-4c90-b20a-6ae2fb54a9bb"), mana_cost: "{W}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8901::RULES.keywords, deck_limit: authored::card_8901::RULES.deck_limit }, effect: authored::card_8901::RULES.checked_effect(), triggers: authored::card_8901::RULES.triggers, activated: authored::card_8901::RULES.activated, enters: authored::card_8901::RULES.enters, entry: authored::card_8901::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_8901::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Infuse with Vitality", oracle_id: Some("6799217a-030c-4c1b-9de3-99725c6ef4cf"), mana_cost: "{B}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8902::RULES.keywords, deck_limit: authored::card_8902::RULES.deck_limit }, effect: authored::card_8902::RULES.checked_effect(), triggers: authored::card_8902::RULES.triggers, activated: authored::card_8902::RULES.activated, enters: authored::card_8902::RULES.enters, entry: authored::card_8902::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 0 }, rules: &authored::card_8902::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Inkling Summoning", oracle_id: Some("999a9310-d145-4c1a-8518-9d96602ca672"), mana_cost: "{1}{W/B}{W/B}", type_line: "Sorcery — Lesson", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8903::RULES.keywords, deck_limit: authored::card_8903::RULES.deck_limit }, effect: authored::card_8903::RULES.checked_effect(), triggers: authored::card_8903::RULES.triggers, activated: authored::card_8903::RULES.activated, enters: authored::card_8903::RULES.enters, entry: authored::card_8903::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 1 }, rules: &authored::card_8903::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Kasmina, Enigma Sage", oracle_id: Some("06425cb9-d157-4155-a727-78656df12458"), mana_cost: "{1}{G}{U}", type_line: "Legendary Planeswalker — Kasmina", oracle_keywords: &["Scry"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8904::RULES.keywords, deck_limit: authored::card_8904::RULES.deck_limit }, effect: authored::card_8904::RULES.checked_effect(), triggers: authored::card_8904::RULES.triggers, activated: authored::card_8904::RULES.activated, enters: authored::card_8904::RULES.enters, entry: authored::card_8904::RULES.entry, kind: 64, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_8904::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Killian, Ink Duelist", oracle_id: Some("e233cb5b-7237-4271-8157-9179cc897b6c"), mana_cost: "{W}{B}", type_line: "Legendary Creature — Human Warlock", oracle_keywords: &["Lifelink", "Menace"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8905::RULES.keywords, deck_limit: authored::card_8905::RULES.deck_limit }, effect: authored::card_8905::RULES.checked_effect(), triggers: authored::card_8905::RULES.triggers, activated: authored::card_8905::RULES.activated, enters: authored::card_8905::RULES.enters, entry: authored::card_8905::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_8905::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lorehold Apprentice", oracle_id: Some("3858a2ff-cdc9-4e40-bc2c-42ed691aae08"), mana_cost: "{R}{W}", type_line: "Creature — Human Cleric", oracle_keywords: &["Magecraft"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8906::RULES.keywords, deck_limit: authored::card_8906::RULES.deck_limit }, effect: authored::card_8906::RULES.checked_effect(), triggers: authored::card_8906::RULES.triggers, activated: authored::card_8906::RULES.activated, enters: authored::card_8906::RULES.enters, entry: authored::card_8906::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_8906::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lorehold Command", oracle_id: Some("107becb1-f8a3-4777-b39f-a0456c2d580e"), mana_cost: "{3}{R}{W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8907::RULES.keywords, deck_limit: authored::card_8907::RULES.deck_limit }, effect: authored::card_8907::RULES.checked_effect(), triggers: authored::card_8907::RULES.triggers, activated: authored::card_8907::RULES.activated, enters: authored::card_8907::RULES.enters, entry: authored::card_8907::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_8907::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lorehold Excavation", oracle_id: Some("0ed2a07c-a7a5-4910-a63c-e72803947afb"), mana_cost: "{R}{W}", type_line: "Enchantment", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8908::RULES.keywords, deck_limit: authored::card_8908::RULES.deck_limit }, effect: authored::card_8908::RULES.checked_effect(), triggers: authored::card_8908::RULES.triggers, activated: authored::card_8908::RULES.activated, enters: authored::card_8908::RULES.enters, entry: authored::card_8908::RULES.entry, kind: 32, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_8908::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lorehold Pledgemage", oracle_id: Some("2c18d692-612c-4d43-b5dd-bd2bff37bbcb"), mana_cost: "{1}{R/W}{R/W}", type_line: "Creature — Kor Shaman", oracle_keywords: &["First strike", "Magecraft"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8909::RULES.keywords, deck_limit: authored::card_8909::RULES.deck_limit }, effect: authored::card_8909::RULES.checked_effect(), triggers: authored::card_8909::RULES.triggers, activated: authored::card_8909::RULES.activated, enters: authored::card_8909::RULES.enters, entry: authored::card_8909::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8909::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Maelstrom Muse", oracle_id: Some("30b03dda-409f-4615-b392-477d66eb49f4"), mana_cost: "{1}{U}{U/R}{R}", type_line: "Creature — Djinn Wizard", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8910::RULES.keywords, deck_limit: authored::card_8910::RULES.deck_limit }, effect: authored::card_8910::RULES.checked_effect(), triggers: authored::card_8910::RULES.triggers, activated: authored::card_8910::RULES.activated, enters: authored::card_8910::RULES.enters, entry: authored::card_8910::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 2, 0, 0], generic: 1 }, rules: &authored::card_8910::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Magma Opus", oracle_id: Some("985f9dd7-e693-48ff-9dd6-a1a3cbaa236b"), mana_cost: "{6}{U}{R}", type_line: "Instant", oracle_keywords: &["Treasure"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8911::RULES.keywords, deck_limit: authored::card_8911::RULES.deck_limit }, effect: authored::card_8911::RULES.checked_effect(), triggers: authored::card_8911::RULES.triggers, activated: authored::card_8911::RULES.activated, enters: authored::card_8911::RULES.enters, entry: authored::card_8911::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 6 }, rules: &authored::card_8911::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Make Your Mark", oracle_id: Some("1c7ca399-7d85-452b-97c0-5d7f6c0eeb12"), mana_cost: "{R/W}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8912::RULES.keywords, deck_limit: authored::card_8912::RULES.deck_limit }, effect: authored::card_8912::RULES.checked_effect(), triggers: authored::card_8912::RULES.triggers, activated: authored::card_8912::RULES.activated, enters: authored::card_8912::RULES.enters, entry: authored::card_8912::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8912::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Manifestation Sage", oracle_id: Some("d8bcd896-cae9-4733-a437-165644b8b0e8"), mana_cost: "{G/U}{G/U}{G/U}{G/U}", type_line: "Creature — Human Wizard", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8913::RULES.keywords, deck_limit: authored::card_8913::RULES.deck_limit }, effect: authored::card_8913::RULES.checked_effect(), triggers: authored::card_8913::RULES.triggers, activated: authored::card_8913::RULES.activated, enters: authored::card_8913::RULES.enters, entry: authored::card_8913::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 4, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8913::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Moldering Karok", oracle_id: Some("5d95db27-53bb-4a20-9fb8-24998b03e767"), mana_cost: "{2}{B}{G}", type_line: "Creature — Zombie Crocodile", oracle_keywords: &["Lifelink", "Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8914::RULES.keywords, deck_limit: authored::card_8914::RULES.deck_limit }, effect: authored::card_8914::RULES.checked_effect(), triggers: authored::card_8914::RULES.triggers, activated: authored::card_8914::RULES.activated, enters: authored::card_8914::RULES.enters, entry: authored::card_8914::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 2 }, rules: &authored::card_8914::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Mortality Spear", oracle_id: Some("544acde0-850d-4c4f-8389-e22930d87345"), mana_cost: "{2}{B}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8915::RULES.keywords, deck_limit: authored::card_8915::RULES.deck_limit }, effect: authored::card_8915::RULES.checked_effect(), triggers: authored::card_8915::RULES.triggers, activated: authored::card_8915::RULES.activated, enters: authored::card_8915::RULES.enters, entry: authored::card_8915::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 2 }, rules: &authored::card_8915::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Needlethorn Drake", oracle_id: Some("6edacc06-9523-4ccf-a4c2-2ac4af386b8a"), mana_cost: "{G}{U}", type_line: "Creature — Drake", oracle_keywords: &["Deathtouch", "Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8916::RULES.keywords, deck_limit: authored::card_8916::RULES.deck_limit }, effect: authored::card_8916::RULES.checked_effect(), triggers: authored::card_8916::RULES.triggers, activated: authored::card_8916::RULES.activated, enters: authored::card_8916::RULES.enters, entry: authored::card_8916::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_8916::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Oggyar Battle-Seer", oracle_id: Some("645005dd-3438-4b88-bb19-561f9679a022"), mana_cost: "{3}{U}{R}", type_line: "Creature — Ogre Shaman", oracle_keywords: &["Haste", "Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8917::RULES.keywords, deck_limit: authored::card_8917::RULES.deck_limit }, effect: authored::card_8917::RULES.checked_effect(), triggers: authored::card_8917::RULES.triggers, activated: authored::card_8917::RULES.activated, enters: authored::card_8917::RULES.enters, entry: authored::card_8917::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_8917::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Owlin Shieldmage", oracle_id: Some("50c477c1-8457-40f6-bba9-1a4ba0862178"), mana_cost: "{3}{W}{B}", type_line: "Creature — Bird Warlock", oracle_keywords: &["Flying", "Ward"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8918::RULES.keywords, deck_limit: authored::card_8918::RULES.deck_limit }, effect: authored::card_8918::RULES.checked_effect(), triggers: authored::card_8918::RULES.triggers, activated: authored::card_8918::RULES.activated, enters: authored::card_8918::RULES.enters, entry: authored::card_8918::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_8918::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Pest Summoning", oracle_id: Some("f6e0cb77-4115-4948-8e1e-fdb774b1b254"), mana_cost: "{1}{B/G}{B/G}", type_line: "Sorcery — Lesson", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8919::RULES.keywords, deck_limit: authored::card_8919::RULES.deck_limit }, effect: authored::card_8919::RULES.checked_effect(), triggers: authored::card_8919::RULES.triggers, activated: authored::card_8919::RULES.activated, enters: authored::card_8919::RULES.enters, entry: authored::card_8919::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 1 }, rules: &authored::card_8919::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Practical Research", oracle_id: Some("9110480b-a5d6-4cf8-a72c-dc1a50f11fac"), mana_cost: "{3}{U}{R}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8920::RULES.keywords, deck_limit: authored::card_8920::RULES.deck_limit }, effect: authored::card_8920::RULES.checked_effect(), triggers: authored::card_8920::RULES.triggers, activated: authored::card_8920::RULES.activated, enters: authored::card_8920::RULES.enters, entry: authored::card_8920::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_8920::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Prismari Apprentice", oracle_id: Some("0d60ffba-9904-442e-8d4a-a6b1b50a38eb"), mana_cost: "{U}{R}", type_line: "Creature — Human Shaman", oracle_keywords: &["Magecraft"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8921::RULES.keywords, deck_limit: authored::card_8921::RULES.deck_limit }, effect: authored::card_8921::RULES.checked_effect(), triggers: authored::card_8921::RULES.triggers, activated: authored::card_8921::RULES.activated, enters: authored::card_8921::RULES.enters, entry: authored::card_8921::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_8921::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Prismari Command", oracle_id: Some("fa3e28b1-131c-4223-81e0-18dfbab22c26"), mana_cost: "{1}{U}{R}", type_line: "Instant", oracle_keywords: &["Treasure"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8922::RULES.keywords, deck_limit: authored::card_8922::RULES.deck_limit }, effect: authored::card_8922::RULES.checked_effect(), triggers: authored::card_8922::RULES.triggers, activated: authored::card_8922::RULES.activated, enters: authored::card_8922::RULES.enters, entry: authored::card_8922::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_8922::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Prismari Pledgemage", oracle_id: Some("47ecedec-7bf7-4a3b-ac33-2bf203fa50d9"), mana_cost: "{U/R}{U/R}", type_line: "Creature — Orc Wizard", oracle_keywords: &["Magecraft", "Defender"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8923::RULES.keywords, deck_limit: authored::card_8923::RULES.deck_limit }, effect: authored::card_8923::RULES.checked_effect(), triggers: authored::card_8923::RULES.triggers, activated: authored::card_8923::RULES.activated, enters: authored::card_8923::RULES.enters, entry: authored::card_8923::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 2, 0, 0], generic: 0 }, rules: &authored::card_8923::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Quandrix Apprentice", oracle_id: Some("92116bbd-c7ad-4033-8d98-3ea09fea8ae7"), mana_cost: "{G}{U}", type_line: "Creature — Human Wizard", oracle_keywords: &["Magecraft"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8924::RULES.keywords, deck_limit: authored::card_8924::RULES.deck_limit }, effect: authored::card_8924::RULES.checked_effect(), triggers: authored::card_8924::RULES.triggers, activated: authored::card_8924::RULES.activated, enters: authored::card_8924::RULES.enters, entry: authored::card_8924::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_8924::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Quandrix Command", oracle_id: Some("9c0f7cdc-9095-40ae-bf83-75a5ffda72b9"), mana_cost: "{1}{G}{U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8925::RULES.keywords, deck_limit: authored::card_8925::RULES.deck_limit }, effect: authored::card_8925::RULES.checked_effect(), triggers: authored::card_8925::RULES.triggers, activated: authored::card_8925::RULES.activated, enters: authored::card_8925::RULES.enters, entry: authored::card_8925::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_8925::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Quandrix Cultivator", oracle_id: Some("73a63c92-6dce-4804-bcd4-3fcc942cf270"), mana_cost: "{1}{G}{G/U}{U}", type_line: "Creature — Turtle Druid", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8926::RULES.keywords, deck_limit: authored::card_8926::RULES.deck_limit }, effect: authored::card_8926::RULES.checked_effect(), triggers: authored::card_8926::RULES.triggers, activated: authored::card_8926::RULES.activated, enters: authored::card_8926::RULES.enters, entry: authored::card_8926::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 1, 0], generic: 1 }, rules: &authored::card_8926::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Quandrix Pledgemage", oracle_id: Some("8a39809e-219e-4f59-a233-ea28d05c30ef"), mana_cost: "{1}{G/U}{G/U}", type_line: "Creature — Merfolk Druid", oracle_keywords: &["Magecraft"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8927::RULES.keywords, deck_limit: authored::card_8927::RULES.deck_limit }, effect: authored::card_8927::RULES.checked_effect(), triggers: authored::card_8927::RULES.triggers, activated: authored::card_8927::RULES.activated, enters: authored::card_8927::RULES.enters, entry: authored::card_8927::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 2, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8927::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Quintorius, Field Historian", oracle_id: Some("28b64167-b7ea-4b4f-8434-061298050366"), mana_cost: "{3}{R}{W}", type_line: "Legendary Creature — Elephant Cleric", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8928::RULES.keywords, deck_limit: authored::card_8928::RULES.deck_limit }, effect: authored::card_8928::RULES.checked_effect(), triggers: authored::card_8928::RULES.triggers, activated: authored::card_8928::RULES.activated, enters: authored::card_8928::RULES.enters, entry: authored::card_8928::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_8928::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Radiant Scrollwielder", oracle_id: Some("8f5ef838-839a-4eb0-8d65-c8c8def0a233"), mana_cost: "{2}{R}{W}", type_line: "Creature — Dwarf Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8929::RULES.keywords, deck_limit: authored::card_8929::RULES.deck_limit }, effect: authored::card_8929::RULES.checked_effect(), triggers: authored::card_8929::RULES.triggers, activated: authored::card_8929::RULES.activated, enters: authored::card_8929::RULES.enters, entry: authored::card_8929::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_8929::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Reconstruct History", oracle_id: Some("97fad58a-8ee4-4f01-a47a-5ddc9ed845af"), mana_cost: "{2}{R}{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8930::RULES.keywords, deck_limit: authored::card_8930::RULES.deck_limit }, effect: authored::card_8930::RULES.checked_effect(), triggers: authored::card_8930::RULES.triggers, activated: authored::card_8930::RULES.activated, enters: authored::card_8930::RULES.enters, entry: authored::card_8930::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 2 }, rules: &authored::card_8930::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Relic Sloth", oracle_id: Some("eb9b0655-3ca3-4d12-8665-54ef0c2c4de2"), mana_cost: "{3}{R}{W}", type_line: "Creature — Sloth Beast", oracle_keywords: &["Vigilance", "Menace"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8931::RULES.keywords, deck_limit: authored::card_8931::RULES.deck_limit }, effect: authored::card_8931::RULES.checked_effect(), triggers: authored::card_8931::RULES.triggers, activated: authored::card_8931::RULES.activated, enters: authored::card_8931::RULES.enters, entry: authored::card_8931::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_8931::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Returned Pastcaller", oracle_id: Some("58b9f933-7b13-4335-996c-4722ab9e08b2"), mana_cost: "{3}{R}{R/W}{W}", type_line: "Creature — Spirit Cleric", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8932::RULES.keywords, deck_limit: authored::card_8932::RULES.deck_limit }, effect: authored::card_8932::RULES.checked_effect(), triggers: authored::card_8932::RULES.triggers, activated: authored::card_8932::RULES.activated, enters: authored::card_8932::RULES.enters, entry: authored::card_8932::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [2, 0, 0, 1, 0, 0], generic: 3 }, rules: &authored::card_8932::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rip Apart", oracle_id: Some("cbdbf18f-0180-4ade-a79e-1e644dd42d6f"), mana_cost: "{R}{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8933::RULES.keywords, deck_limit: authored::card_8933::RULES.deck_limit }, effect: authored::card_8933::RULES.checked_effect(), triggers: authored::card_8933::RULES.triggers, activated: authored::card_8933::RULES.activated, enters: authored::card_8933::RULES.enters, entry: authored::card_8933::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_8933::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rise of Extus", oracle_id: Some("810f2b50-59c7-490a-8e6a-00f982cd16a0"), mana_cost: "{4}{W/B}{W/B}", type_line: "Sorcery", oracle_keywords: &["Learn"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8934::RULES.keywords, deck_limit: authored::card_8934::RULES.deck_limit }, effect: authored::card_8934::RULES.checked_effect(), triggers: authored::card_8934::RULES.triggers, activated: authored::card_8934::RULES.activated, enters: authored::card_8934::RULES.enters, entry: authored::card_8934::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 4 }, rules: &authored::card_8934::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rootha, Mercurial Artist", oracle_id: Some("3735559f-efe5-43ad-9b3e-3ef127c0ceda"), mana_cost: "{1}{U}{R}", type_line: "Legendary Creature — Orc Shaman", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8935::RULES.keywords, deck_limit: authored::card_8935::RULES.deck_limit }, effect: authored::card_8935::RULES.checked_effect(), triggers: authored::card_8935::RULES.triggers, activated: authored::card_8935::RULES.activated, enters: authored::card_8935::RULES.enters, entry: authored::card_8935::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_8935::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Rushed Rebirth", oracle_id: Some("8ee64f9d-54c4-4a75-a8ac-6bb0a060b960"), mana_cost: "{B}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8936::RULES.keywords, deck_limit: authored::card_8936::RULES.deck_limit }, effect: authored::card_8936::RULES.checked_effect(), triggers: authored::card_8936::RULES.triggers, activated: authored::card_8936::RULES.activated, enters: authored::card_8936::RULES.enters, entry: authored::card_8936::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 0 }, rules: &authored::card_8936::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shadewing Laureate", oracle_id: Some("53a17d4f-cdbc-4669-a30e-5d5a334cc3c0"), mana_cost: "{W}{W/B}{B}", type_line: "Creature — Human Warlock", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8937::RULES.keywords, deck_limit: authored::card_8937::RULES.deck_limit }, effect: authored::card_8937::RULES.checked_effect(), triggers: authored::card_8937::RULES.triggers, activated: authored::card_8937::RULES.activated, enters: authored::card_8937::RULES.enters, entry: authored::card_8937::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 2, 0, 0, 0], generic: 0 }, rules: &authored::card_8937::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shadrix Silverquill", oracle_id: Some("2143f413-7baa-4fd6-a7ca-32f52bfa553f"), mana_cost: "{3}{W}{B}", type_line: "Legendary Creature — Elder Dragon", oracle_keywords: &["Flying", "Double strike"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8938::RULES.keywords, deck_limit: authored::card_8938::RULES.deck_limit }, effect: authored::card_8938::RULES.checked_effect(), triggers: authored::card_8938::RULES.triggers, activated: authored::card_8938::RULES.activated, enters: authored::card_8938::RULES.enters, entry: authored::card_8938::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 3 }, rules: &authored::card_8938::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Silverquill Apprentice", oracle_id: Some("5ab91144-5eb3-491b-a8be-7e1139d0d6c8"), mana_cost: "{W}{B}", type_line: "Creature — Human Warlock", oracle_keywords: &["Magecraft"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8939::RULES.keywords, deck_limit: authored::card_8939::RULES.deck_limit }, effect: authored::card_8939::RULES.checked_effect(), triggers: authored::card_8939::RULES.triggers, activated: authored::card_8939::RULES.activated, enters: authored::card_8939::RULES.enters, entry: authored::card_8939::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_8939::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Silverquill Command", oracle_id: Some("6075b999-75c5-41c8-898d-ee612ba79a92"), mana_cost: "{2}{W}{B}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8940::RULES.keywords, deck_limit: authored::card_8940::RULES.deck_limit }, effect: authored::card_8940::RULES.checked_effect(), triggers: authored::card_8940::RULES.triggers, activated: authored::card_8940::RULES.activated, enters: authored::card_8940::RULES.enters, entry: authored::card_8940::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_8940::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Silverquill Pledgemage", oracle_id: Some("ff72b900-ce3c-4cc4-a50e-e501e17631ca"), mana_cost: "{1}{W/B}{W/B}", type_line: "Creature — Vampire Cleric", oracle_keywords: &["Magecraft"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8941::RULES.keywords, deck_limit: authored::card_8941::RULES.deck_limit }, effect: authored::card_8941::RULES.checked_effect(), triggers: authored::card_8941::RULES.triggers, activated: authored::card_8941::RULES.activated, enters: authored::card_8941::RULES.enters, entry: authored::card_8941::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 2, 0, 0, 0], generic: 1 }, rules: &authored::card_8941::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Silverquill Silencer", oracle_id: Some("df9ab83c-850a-4be7-89cd-5122353081f6"), mana_cost: "{W}{B}", type_line: "Creature — Human Cleric", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8942::RULES.keywords, deck_limit: authored::card_8942::RULES.deck_limit }, effect: authored::card_8942::RULES.checked_effect(), triggers: authored::card_8942::RULES.triggers, activated: authored::card_8942::RULES.activated, enters: authored::card_8942::RULES.enters, entry: authored::card_8942::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_8942::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spectacle Mage", oracle_id: Some("71920c05-7061-4ba5-8903-cffd3d2f85f4"), mana_cost: "{1}{U}{R}", type_line: "Creature — Bird Shaman", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8943::RULES.keywords, deck_limit: authored::card_8943::RULES.deck_limit }, effect: authored::card_8943::RULES.checked_effect(), triggers: authored::card_8943::RULES.triggers, activated: authored::card_8943::RULES.activated, enters: authored::card_8943::RULES.enters, entry: authored::card_8943::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_8943::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spirit Summoning", oracle_id: Some("a4825093-ea29-47d9-b52c-1c7735f1909e"), mana_cost: "{1}{R/W}{R/W}", type_line: "Sorcery — Lesson", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8944::RULES.keywords, deck_limit: authored::card_8944::RULES.deck_limit }, effect: authored::card_8944::RULES.checked_effect(), triggers: authored::card_8944::RULES.triggers, activated: authored::card_8944::RULES.activated, enters: authored::card_8944::RULES.enters, entry: authored::card_8944::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [2, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8944::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spiteful Squad", oracle_id: Some("41ee78ce-a5ef-4f88-b479-2eb6651123f7"), mana_cost: "{2}{W}{B}", type_line: "Creature — Human Warlock", oracle_keywords: &["Deathtouch"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8945::RULES.keywords, deck_limit: authored::card_8945::RULES.deck_limit }, effect: authored::card_8945::RULES.checked_effect(), triggers: authored::card_8945::RULES.triggers, activated: authored::card_8945::RULES.activated, enters: authored::card_8945::RULES.enters, entry: authored::card_8945::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 2 }, rules: &authored::card_8945::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Square Up", oracle_id: Some("013a465b-7034-45fe-bf62-c3d273131ec5"), mana_cost: "{1}{G/U}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8946::RULES.keywords, deck_limit: authored::card_8946::RULES.deck_limit }, effect: authored::card_8946::RULES.checked_effect(), triggers: authored::card_8946::RULES.triggers, activated: authored::card_8946::RULES.activated, enters: authored::card_8946::RULES.enters, entry: authored::card_8946::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 1, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8946::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Stonebound Mentor", oracle_id: Some("7c4b4dd4-4a80-436a-8526-5c58c1751ccd"), mana_cost: "{1}{R}{W}", type_line: "Creature — Spirit Advisor", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8947::RULES.keywords, deck_limit: authored::card_8947::RULES.deck_limit }, effect: authored::card_8947::RULES.checked_effect(), triggers: authored::card_8947::RULES.triggers, activated: authored::card_8947::RULES.activated, enters: authored::card_8947::RULES.enters, entry: authored::card_8947::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_8947::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tanazir Quandrix", oracle_id: Some("73c44cf5-a601-4625-9550-e722fba2ec0b"), mana_cost: "{3}{G}{U}", type_line: "Legendary Creature — Elder Dragon", oracle_keywords: &["Flying", "Trample", "Double"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8948::RULES.keywords, deck_limit: authored::card_8948::RULES.deck_limit }, effect: authored::card_8948::RULES.checked_effect(), triggers: authored::card_8948::RULES.triggers, activated: authored::card_8948::RULES.activated, enters: authored::card_8948::RULES.enters, entry: authored::card_8948::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 3 }, rules: &authored::card_8948::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Tend the Pests", oracle_id: Some("9ffce1d5-e29c-4dab-8b97-6b32655785d4"), mana_cost: "{B}{G}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8949::RULES.keywords, deck_limit: authored::card_8949::RULES.deck_limit }, effect: authored::card_8949::RULES.checked_effect(), triggers: authored::card_8949::RULES.triggers, activated: authored::card_8949::RULES.activated, enters: authored::card_8949::RULES.enters, entry: authored::card_8949::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 0 }, rules: &authored::card_8949::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Thrilling Discovery", oracle_id: Some("c5f5a234-c751-4976-a3e1-fbd52b3255c9"), mana_cost: "{R}{W}", type_line: "Sorcery", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8950::RULES.keywords, deck_limit: authored::card_8950::RULES.deck_limit }, effect: authored::card_8950::RULES.checked_effect(), triggers: authored::card_8950::RULES.triggers, activated: authored::card_8950::RULES.activated, enters: authored::card_8950::RULES.enters, entry: authored::card_8950::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 0 }, rules: &authored::card_8950::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vanishing Verse", oracle_id: Some("5b8f0cdf-572d-4025-b930-79291f7c35be"), mana_cost: "{W}{B}", type_line: "Instant", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8951::RULES.keywords, deck_limit: authored::card_8951::RULES.deck_limit }, effect: authored::card_8951::RULES.checked_effect(), triggers: authored::card_8951::RULES.triggers, activated: authored::card_8951::RULES.activated, enters: authored::card_8951::RULES.enters, entry: authored::card_8951::RULES.entry, kind: 8, basic: false, mana_color: None, colored: [1, 0, 1, 0, 0, 0], generic: 0 }, rules: &authored::card_8951::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Velomachus Lorehold", oracle_id: Some("43832745-5d7d-4957-8e30-2072ad012564"), mana_cost: "{5}{R}{W}", type_line: "Legendary Creature — Elder Dragon", oracle_keywords: &["Flying", "Vigilance", "Haste"], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8952::RULES.keywords, deck_limit: authored::card_8952::RULES.deck_limit }, effect: authored::card_8952::RULES.checked_effect(), triggers: authored::card_8952::RULES.triggers, activated: authored::card_8952::RULES.activated, enters: authored::card_8952::RULES.enters, entry: authored::card_8952::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 5 }, rules: &authored::card_8952::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Venerable Warsinger", oracle_id: Some("e286d1aa-bb74-4568-98b5-a693ac7a369d"), mana_cost: "{1}{R}{W}", type_line: "Creature — Spirit Cleric", oracle_keywords: &["Vigilance", "Trample"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8953::RULES.keywords, deck_limit: authored::card_8953::RULES.deck_limit }, effect: authored::card_8953::RULES.checked_effect(), triggers: authored::card_8953::RULES.triggers, activated: authored::card_8953::RULES.activated, enters: authored::card_8953::RULES.enters, entry: authored::card_8953::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [1, 0, 0, 1, 0, 0], generic: 1 }, rules: &authored::card_8953::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Witherbloom Apprentice", oracle_id: Some("696f554d-0485-48a5-9273-3f6fb7d16a5d"), mana_cost: "{B}{G}", type_line: "Creature — Human Druid", oracle_keywords: &["Magecraft"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8954::RULES.keywords, deck_limit: authored::card_8954::RULES.deck_limit }, effect: authored::card_8954::RULES.checked_effect(), triggers: authored::card_8954::RULES.triggers, activated: authored::card_8954::RULES.activated, enters: authored::card_8954::RULES.enters, entry: authored::card_8954::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 0 }, rules: &authored::card_8954::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Witherbloom Command", oracle_id: Some("7cc81fb3-495c-47cd-8c56-96197d87e9e0"), mana_cost: "{B}{G}", type_line: "Sorcery", oracle_keywords: &["Mill"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8955::RULES.keywords, deck_limit: authored::card_8955::RULES.deck_limit }, effect: authored::card_8955::RULES.checked_effect(), triggers: authored::card_8955::RULES.triggers, activated: authored::card_8955::RULES.activated, enters: authored::card_8955::RULES.enters, entry: authored::card_8955::RULES.entry, kind: 4, basic: false, mana_color: None, colored: [0, 0, 1, 0, 1, 0], generic: 0 }, rules: &authored::card_8955::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Witherbloom Pledgemage", oracle_id: Some("f10039ae-2695-4b0a-82b2-82ee79a992c7"), mana_cost: "{3}{B/G}{B/G}", type_line: "Creature — Treefolk Warlock", oracle_keywords: &["Magecraft"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8956::RULES.keywords, deck_limit: authored::card_8956::RULES.deck_limit }, effect: authored::card_8956::RULES.checked_effect(), triggers: authored::card_8956::RULES.triggers, activated: authored::card_8956::RULES.activated, enters: authored::card_8956::RULES.enters, entry: authored::card_8956::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 0, 0, 0, 2, 0], generic: 3 }, rules: &authored::card_8956::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Zimone, Quandrix Prodigy", oracle_id: Some("ee2ef1e0-6803-4eb5-8664-605438c67505"), mana_cost: "{G}{U}", type_line: "Legendary Creature — Human Wizard", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8957::RULES.keywords, deck_limit: authored::card_8957::RULES.deck_limit }, effect: authored::card_8957::RULES.checked_effect(), triggers: authored::card_8957::RULES.triggers, activated: authored::card_8957::RULES.activated, enters: authored::card_8957::RULES.enters, entry: authored::card_8957::RULES.entry, kind: 1, basic: false, mana_color: None, colored: [0, 1, 0, 0, 1, 0], generic: 0 }, rules: &authored::card_8957::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Biblioplex Assistant", oracle_id: Some("3dadb654-6191-4ad3-8315-46f5613fbc01"), mana_cost: "{4}", type_line: "Artifact Creature — Gargoyle", oracle_keywords: &["Flying"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8958::RULES.keywords, deck_limit: authored::card_8958::RULES.deck_limit }, effect: authored::card_8958::RULES.checked_effect(), triggers: authored::card_8958::RULES.triggers, activated: authored::card_8958::RULES.activated, enters: authored::card_8958::RULES.enters, entry: authored::card_8958::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 4 }, rules: &authored::card_8958::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Codie, Vociferous Codex", oracle_id: Some("67a9357c-4713-4e01-a60d-532bf0dd80b6"), mana_cost: "{3}", type_line: "Legendary Artifact Creature — Book Construct", oracle_keywords: &[], standard_legal: false, legendary: true, implemented: true, keywords: authored::card_8959::RULES.keywords, deck_limit: authored::card_8959::RULES.deck_limit }, effect: authored::card_8959::RULES.checked_effect(), triggers: authored::card_8959::RULES.triggers, activated: authored::card_8959::RULES.activated, enters: authored::card_8959::RULES.enters, entry: authored::card_8959::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_8959::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Cogwork Archivist", oracle_id: Some("60674ef7-f8e2-41e8-bab3-0100cfc9fbe9"), mana_cost: "{6}", type_line: "Artifact Creature — Construct", oracle_keywords: &["Reach"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8960::RULES.keywords, deck_limit: authored::card_8960::RULES.deck_limit }, effect: authored::card_8960::RULES.checked_effect(), triggers: authored::card_8960::RULES.triggers, activated: authored::card_8960::RULES.activated, enters: authored::card_8960::RULES.enters, entry: authored::card_8960::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 6 }, rules: &authored::card_8960::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Excavated Wall", oracle_id: Some("16e48b95-f030-400c-a2b7-c3f3111cc165"), mana_cost: "{1}", type_line: "Artifact Creature — Wall", oracle_keywords: &["Mill", "Defender"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8961::RULES.keywords, deck_limit: authored::card_8961::RULES.deck_limit }, effect: authored::card_8961::RULES.checked_effect(), triggers: authored::card_8961::RULES.triggers, activated: authored::card_8961::RULES.activated, enters: authored::card_8961::RULES.enters, entry: authored::card_8961::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8961::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Letter of Acceptance", oracle_id: Some("e0cb503e-9814-4280-9c29-4eff3379bc24"), mana_cost: "{3}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8962::RULES.keywords, deck_limit: authored::card_8962::RULES.deck_limit }, effect: authored::card_8962::RULES.checked_effect(), triggers: authored::card_8962::RULES.triggers, activated: authored::card_8962::RULES.activated, enters: authored::card_8962::RULES.enters, entry: authored::card_8962::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_8962::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Reflective Golem", oracle_id: Some("3c067dbb-934b-4ebb-a656-8541349a4b2a"), mana_cost: "{3}", type_line: "Artifact Creature — Golem", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8963::RULES.keywords, deck_limit: authored::card_8963::RULES.deck_limit }, effect: authored::card_8963::RULES.checked_effect(), triggers: authored::card_8963::RULES.triggers, activated: authored::card_8963::RULES.activated, enters: authored::card_8963::RULES.enters, entry: authored::card_8963::RULES.entry, kind: 17, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_8963::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Spell Satchel", oracle_id: Some("912c5e71-554c-4e31-8831-018760752eb1"), mana_cost: "{2}", type_line: "Artifact", oracle_keywords: &["Magecraft"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8964::RULES.keywords, deck_limit: authored::card_8964::RULES.deck_limit }, effect: authored::card_8964::RULES.checked_effect(), triggers: authored::card_8964::RULES.triggers, activated: authored::card_8964::RULES.activated, enters: authored::card_8964::RULES.enters, entry: authored::card_8964::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 2 }, rules: &authored::card_8964::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Strixhaven Stadium", oracle_id: Some("2ed0c6fc-b8b4-47da-a04b-1d995bdeecb0"), mana_cost: "{3}", type_line: "Artifact", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8965::RULES.keywords, deck_limit: authored::card_8965::RULES.deck_limit }, effect: authored::card_8965::RULES.checked_effect(), triggers: authored::card_8965::RULES.triggers, activated: authored::card_8965::RULES.activated, enters: authored::card_8965::RULES.enters, entry: authored::card_8965::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 3 }, rules: &authored::card_8965::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Team Pennant", oracle_id: Some("0fa51915-7c0b-4018-802a-90fd431f0036"), mana_cost: "{1}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8966::RULES.keywords, deck_limit: authored::card_8966::RULES.deck_limit }, effect: authored::card_8966::RULES.checked_effect(), triggers: authored::card_8966::RULES.triggers, activated: authored::card_8966::RULES.activated, enters: authored::card_8966::RULES.enters, entry: authored::card_8966::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8966::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Zephyr Boots", oracle_id: Some("02f3b9c3-f611-4f05-ab3e-b296916efdad"), mana_cost: "{1}", type_line: "Artifact — Equipment", oracle_keywords: &["Equip"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8967::RULES.keywords, deck_limit: authored::card_8967::RULES.deck_limit }, effect: authored::card_8967::RULES.checked_effect(), triggers: authored::card_8967::RULES.triggers, activated: authored::card_8967::RULES.activated, enters: authored::card_8967::RULES.enters, entry: authored::card_8967::RULES.entry, kind: 16, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 1 }, rules: &authored::card_8967::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Access Tunnel", oracle_id: Some("ed9cc560-f30b-4b60-a094-ccf93ed656a7"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8968::RULES.keywords, deck_limit: authored::card_8968::RULES.deck_limit }, effect: authored::card_8968::RULES.checked_effect(), triggers: authored::card_8968::RULES.triggers, activated: authored::card_8968::RULES.activated, enters: authored::card_8968::RULES.enters, entry: authored::card_8968::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8968::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Archway Commons", oracle_id: Some("69c63055-ed44-4b32-b591-f3c6c2f3e7d1"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8969::RULES.keywords, deck_limit: authored::card_8969::RULES.deck_limit }, effect: authored::card_8969::RULES.checked_effect(), triggers: authored::card_8969::RULES.triggers, activated: authored::card_8969::RULES.activated, enters: authored::card_8969::RULES.enters, entry: authored::card_8969::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8969::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "The Biblioplex", oracle_id: Some("86ed6073-c35c-4d29-9911-5fe191dd875f"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8970::RULES.keywords, deck_limit: authored::card_8970::RULES.deck_limit }, effect: authored::card_8970::RULES.checked_effect(), triggers: authored::card_8970::RULES.triggers, activated: authored::card_8970::RULES.activated, enters: authored::card_8970::RULES.enters, entry: authored::card_8970::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8970::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Frostboil Snarl", oracle_id: Some("7137aae6-260d-41de-8b4e-42a8cf752697"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8971::RULES.keywords, deck_limit: authored::card_8971::RULES.deck_limit }, effect: authored::card_8971::RULES.checked_effect(), triggers: authored::card_8971::RULES.triggers, activated: authored::card_8971::RULES.activated, enters: authored::card_8971::RULES.enters, entry: authored::card_8971::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8971::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Furycalm Snarl", oracle_id: Some("651dea9c-2375-4e44-8e65-ba8e40f0c0ef"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8972::RULES.keywords, deck_limit: authored::card_8972::RULES.deck_limit }, effect: authored::card_8972::RULES.checked_effect(), triggers: authored::card_8972::RULES.triggers, activated: authored::card_8972::RULES.activated, enters: authored::card_8972::RULES.enters, entry: authored::card_8972::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8972::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Hall of Oracles", oracle_id: Some("0bb896ba-e15e-43a9-9120-e674d7ba003c"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8973::RULES.keywords, deck_limit: authored::card_8973::RULES.deck_limit }, effect: authored::card_8973::RULES.checked_effect(), triggers: authored::card_8973::RULES.triggers, activated: authored::card_8973::RULES.activated, enters: authored::card_8973::RULES.enters, entry: authored::card_8973::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8973::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Lorehold Campus", oracle_id: Some("45773715-3f46-4671-b633-bf087e892e26"), mana_cost: "", type_line: "Land", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8974::RULES.keywords, deck_limit: authored::card_8974::RULES.deck_limit }, effect: authored::card_8974::RULES.checked_effect(), triggers: authored::card_8974::RULES.triggers, activated: authored::card_8974::RULES.activated, enters: authored::card_8974::RULES.enters, entry: authored::card_8974::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8974::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Necroblossom Snarl", oracle_id: Some("761ee6f9-b0fa-43c9-8d1f-9591ea18e52d"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8975::RULES.keywords, deck_limit: authored::card_8975::RULES.deck_limit }, effect: authored::card_8975::RULES.checked_effect(), triggers: authored::card_8975::RULES.triggers, activated: authored::card_8975::RULES.activated, enters: authored::card_8975::RULES.enters, entry: authored::card_8975::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8975::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Prismari Campus", oracle_id: Some("3a3a1b35-ae4d-49d5-ae09-5a1693ad53ce"), mana_cost: "", type_line: "Land", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8976::RULES.keywords, deck_limit: authored::card_8976::RULES.deck_limit }, effect: authored::card_8976::RULES.checked_effect(), triggers: authored::card_8976::RULES.triggers, activated: authored::card_8976::RULES.activated, enters: authored::card_8976::RULES.enters, entry: authored::card_8976::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8976::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Quandrix Campus", oracle_id: Some("172f86b6-9580-4eb2-b7dc-2a44277d978b"), mana_cost: "", type_line: "Land", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8977::RULES.keywords, deck_limit: authored::card_8977::RULES.deck_limit }, effect: authored::card_8977::RULES.checked_effect(), triggers: authored::card_8977::RULES.triggers, activated: authored::card_8977::RULES.activated, enters: authored::card_8977::RULES.enters, entry: authored::card_8977::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8977::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Shineshadow Snarl", oracle_id: Some("c9fc13d6-bd10-47bc-b2b6-7f67a1f3371e"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8978::RULES.keywords, deck_limit: authored::card_8978::RULES.deck_limit }, effect: authored::card_8978::RULES.checked_effect(), triggers: authored::card_8978::RULES.triggers, activated: authored::card_8978::RULES.activated, enters: authored::card_8978::RULES.enters, entry: authored::card_8978::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8978::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Silverquill Campus", oracle_id: Some("2b65eb80-6fb7-429f-81f2-2fe125eba634"), mana_cost: "", type_line: "Land", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8979::RULES.keywords, deck_limit: authored::card_8979::RULES.deck_limit }, effect: authored::card_8979::RULES.checked_effect(), triggers: authored::card_8979::RULES.triggers, activated: authored::card_8979::RULES.activated, enters: authored::card_8979::RULES.enters, entry: authored::card_8979::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8979::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Vineglimmer Snarl", oracle_id: Some("33f52df8-4b44-4422-8b0a-37fead9c894b"), mana_cost: "", type_line: "Land", oracle_keywords: &[], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8980::RULES.keywords, deck_limit: authored::card_8980::RULES.deck_limit }, effect: authored::card_8980::RULES.checked_effect(), triggers: authored::card_8980::RULES.triggers, activated: authored::card_8980::RULES.activated, enters: authored::card_8980::RULES.enters, entry: authored::card_8980::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8980::RULES },
CatalogueEntry { definition: Definition { info: CardInfo { name: "Witherbloom Campus", oracle_id: Some("6cd58a88-6434-4c55-bf93-a739b5ed9bc1"), mana_cost: "", type_line: "Land", oracle_keywords: &["Scry"], standard_legal: false, legendary: false, implemented: true, keywords: authored::card_8981::RULES.keywords, deck_limit: authored::card_8981::RULES.deck_limit }, effect: authored::card_8981::RULES.checked_effect(), triggers: authored::card_8981::RULES.triggers, activated: authored::card_8981::RULES.activated, enters: authored::card_8981::RULES.enters, entry: authored::card_8981::RULES.entry, kind: 2, basic: false, mana_color: None, colored: [0, 0, 0, 0, 0, 0], generic: 0 }, rules: &authored::card_8981::RULES },
];
}
pub use cards::ENTRIES;
