//! Layer-four creature subtype overlays. Objects retain only their printed identity;
//! captured views carry a compact value, and speculative resource queries borrow
//! the same exact attachment test over their own object overlay.
use super::*;
use crate::cards::StaticAbilityFragment;
use serde::ser::{SerializeSeq, SerializeStruct};

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) const LAND_TYPES: [&str; 17] = [
    "Cave",
    "Desert",
    "Forest",
    "Gate",
    "Island",
    "Lair",
    "Locus",
    "Mine",
    "Mountain",
    "Plains",
    "Power-Plant",
    "Sphere",
    "Swamp",
    "Tower",
    "Town",
    "Planet",
    "Urza's",
];
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
const JOB_TYPES: [&str; 17] = [
    "Artificer",
    "Bard",
    "Cleric",
    "Knight",
    "Monk",
    "Ninja",
    "Rogue",
    "Samurai",
    "Shaman",
    "Warrior",
    "Wizard",
    "Angel",
    "Demon",
    "Nightmare",
    "Golem",
    "Fractal",
    "Hero",
];
// Named grants and projection flags share the same fixed-width mask.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
const CREATURE_OR_KINDRED: u16 = 1 | 128;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
const JOB_MASK: u32 = (1 << JOB_TYPES.len()) - 1;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
const SUPPRESS_PRINTED: u32 = 1 << JOB_TYPES.len();
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
const LAND_ONLY: u32 = SUPPRESS_PRINTED << 1;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
const ALL_CREATURE_TYPES: u32 = LAND_ONLY << 1;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
const FLAGS_MASK: u32 =
    SUPPRESS_PRINTED | LAND_ONLY | ALL_CREATURE_TYPES | SUPPRESS_PRINTED_ARTIFACT;
// Preserve all existing bit positions. Copy exceptions use previously unused
// high bits, keeping the common borrowed subtype value at its original size.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
const COPY_HUMAN: u32 = ALL_CREATURE_TYPES << 1;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
const COPY_VILLAIN: u32 = COPY_HUMAN << 1;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
const COPY_MERCENARY: u32 = COPY_VILLAIN << 1;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
const ADDED_SOLDIER: u32 = COPY_MERCENARY << 1;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
const ADDED_GOBLIN: u32 = ADDED_SOLDIER << 1;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
const ADDED_BEAR: u32 = ADDED_GOBLIN << 1;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
const ADDED_FOOD: u32 = ADDED_BEAR << 1;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
const ADDED_SPIRIT: u32 = ADDED_FOOD << 1;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
const ADDED_CONSTRUCT: u32 = ADDED_SPIRIT << 1;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
const ADDED_EQUIPMENT: u32 = ADDED_CONSTRUCT << 1;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
const SUPPRESS_PRINTED_ARTIFACT: u32 = ADDED_EQUIPMENT << 1;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
const ADDED_TREASURE: u32 = SUPPRESS_PRINTED_ARTIFACT << 1;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
const ADDED_ARTIFACT_SUBTYPES: u32 = ADDED_FOOD | ADDED_EQUIPMENT | ADDED_TREASURE;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
const ADDED_MASK: u32 = JOB_MASK
    | COPY_HUMAN
    | COPY_VILLAIN
    | COPY_MERCENARY
    | ADDED_SOLDIER
    | ADDED_GOBLIN
    | ADDED_BEAR
    | ADDED_SPIRIT
    | ADDED_CONSTRUCT
    | ADDED_ARTIFACT_SUBTYPES;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
const _: () = assert!(JOB_TYPES.len() + 15 <= u32::BITS as usize);
// Only query values and frozen views carry this fixed taxonomy mask. Hot Object
// storage is unchanged; inherited sparse grants retain their original wire form.
const CREATURE_TYPE_WORDS: usize = crate::cards::CREATURE_TYPES.len().div_ceil(64);
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) struct CreatureTypeSet([u64; CREATURE_TYPE_WORDS]);
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CreatureTypeSet {
    pub(super) fn is_empty(self) -> bool {
        self.0 == [0; CREATURE_TYPE_WORDS]
    }
    pub(super) fn count(self) -> u32 {
        self.0.into_iter().map(u64::count_ones).sum()
    }
    pub(super) fn add_printed(&mut self, card: Card) {
        if let Some((_, types)) = card.info().type_line.split_once(" — ") {
            let mut words = types.split_whitespace().peekable();
            while let Some(mut word) = words.next() {
                if word == "Time" && words.next_if_eq(&"Lord").is_some() {
                    word = "Time Lord";
                }
                if let Some(typ) = crate::cards::CreatureType::from_name(word) {
                    self.insert(typ);
                }
            }
        }
    }
    fn insert(&mut self, typ: crate::cards::CreatureType) {
        self.insert_index(typ.index());
    }
    fn insert_index(&mut self, index: usize) {
        self.0[index / 64] |= 1 << (index % 64);
    }
    pub(super) fn union(&mut self, other: Self) {
        for (word, extra) in self.0.iter_mut().zip(other.0) {
            *word |= extra;
        }
    }
    pub(super) fn intersects(self, other: Self) -> bool {
        self.0.into_iter().zip(other.0).any(|(a, b)| a & b != 0)
    }
    pub(super) fn indices(self) -> impl Iterator<Item = usize> {
        self.0
            .into_iter()
            .enumerate()
            .flat_map(|(block, mut word)| {
                std::iter::from_fn(move || {
                    if word == 0 {
                        return None;
                    }
                    let offset = word.trailing_zeros() as usize;
                    word &= word - 1;
                    Some(block * u64::BITS as usize + offset)
                })
            })
    }
    pub(super) fn contains(self, name: &str) -> bool {
        !self.is_empty()
            && crate::cards::CreatureType::from_name(name)
                .is_some_and(|kind| self.contains_type(kind))
    }
    pub(super) fn contains_type(self, kind: crate::cards::CreatureType) -> bool {
        let index = kind.index();
        self.0[index / 64] & (1 << (index % 64)) != 0
    }
}
impl Serialize for CreatureTypeSet {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut out = serializer.serialize_seq(Some(self.count() as usize))?;
        for (index, name) in crate::cards::CREATURE_TYPES.iter().enumerate() {
            if self.0[index / 64] & (1 << (index % 64)) != 0 {
                out.serialize_element(name)?;
            }
        }
        out.end()
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GrantedSubtypes {
    added: u32,
    chosen: Option<crate::cards::CreatureType>,
    additional_creature_types: CreatureTypeSet,
    /// A layer-four effect replaces all previously held land subtypes.
    basic_land: Option<crate::cards::BasicLandType>,
    added_basic_lands: u8,
    added_cave: bool,
    added_vehicle: bool,
    added_aura: bool,
    effective_basic_lands: Option<u8>,
    suppress_printed_land: bool,
    suppress_printed_equipment: bool,
    /// None retains printed types (including changeling); Some replaces only
    /// creature types, preserving e.g. Equipment, Aura, Forest and Lesson.
    creature_types: Option<&'static [&'static str]>,
    /// Opt-in correlation after a card-type-setting effect; final layer-four types.
    card_types: Option<u16>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl GrantedSubtypes {
    fn apply_battlefield_subtype_change(
        &mut self,
        change: characteristic_layers::SubtypeChange,
        target_kinds: u16,
        card: Card,
    ) {
        match change {
            characteristic_layers::SubtypeChange::Add(types) => {
                if target_kinds & CREATURE_OR_KINDRED != 0 {
                    for typ in types {
                        self.insert(typ);
                    }
                }
            }
            characteristic_layers::SubtypeChange::RemoveCreatureTypes => {
                self.replace_creature_types(&[]);
                self.set_flag(ALL_CREATURE_TYPES, false);
            }
            characteristic_layers::SubtypeChange::FilterByEffectiveCardTypes => {
                self.card_types = Some(target_kinds);
            }
            characteristic_layers::SubtypeChange::Chosen(typ) => {
                self.chosen = Some(typ);
            }
            characteristic_layers::SubtypeChange::Granted(typ, required_subtype) => {
                if required_subtype.is_none_or(|subtype| self.has(card, subtype)) {
                    self.additional_creature_types.insert(typ);
                }
            }
            characteristic_layers::SubtypeChange::BasicLand(kind) => {
                self.basic_land = Some(kind);
                self.added_basic_lands = 0;
            }
            characteristic_layers::SubtypeChange::AddBasicLand(kind) => {
                if target_kinds & 2 != 0 {
                    self.added_basic_lands |= 1 << kind.index();
                }
            }
            characteristic_layers::SubtypeChange::AuraOnly => {
                *self = Self::aura_only();
            }
            characteristic_layers::SubtypeChange::FoodOnly => {
                *self = Self::food_only();
            }
            characteristic_layers::SubtypeChange::FoodArtifact => {
                self.replace_creature_types(&[]);
                self.set_flag(ALL_CREATURE_TYPES | LAND_ONLY, false);
                self.card_types = Some(target_kinds);
                self.set_flag(ADDED_FOOD, true);
            }
            characteristic_layers::SubtypeChange::AddFood => {
                self.set_flag(ADDED_FOOD, true);
            }
            characteristic_layers::SubtypeChange::TreasureOnly => {
                *self = Self::treasure_only();
            }
            characteristic_layers::SubtypeChange::EquipmentOnly => {
                self.set_flag(ADDED_ARTIFACT_SUBTYPES, false);
                self.added_vehicle = false;
                self.set_flag(ADDED_EQUIPMENT, true);
                self.set_flag(SUPPRESS_PRINTED_ARTIFACT, true);
            }
            characteristic_layers::SubtypeChange::RemoveEquipment => {
                self.set_flag(ADDED_EQUIPMENT, false);
                self.suppress_printed_equipment = true;
            }
            characteristic_layers::SubtypeChange::LandOnly => {
                self.added_vehicle = false;
                self.set_flag(ADDED_FOOD | ADDED_TREASURE, false);
                self.replace_creature_types(&[]);
                self.set_flag(ALL_CREATURE_TYPES, false);
                self.set_flag(LAND_ONLY, true);
            }
            characteristic_layers::SubtypeChange::All => {
                self.replace_creature_types(&[]);
                self.set_flag(ALL_CREATURE_TYPES, true);
            }
            characteristic_layers::SubtypeChange::Named(types, all) => {
                self.replace_creature_types(types);
                self.set_flag(ALL_CREATURE_TYPES, false);
                if all {
                    self.set_flag(ADDED_ARTIFACT_SUBTYPES, false);
                    self.added_vehicle = false;
                    self.added_cave = false;
                    self.set_flag(SUPPRESS_PRINTED, true);
                    self.set_flag(LAND_ONLY, false);
                }
            }
        }
    }

    pub(super) fn aura_only() -> Self {
        Self {
            added_aura: true,
            added: SUPPRESS_PRINTED,
            creature_types: Some(&[]),
            ..Self::default()
        }
    }
    pub(super) fn food_only() -> Self {
        Self::only_artifact_subtype(ADDED_FOOD)
    }
    pub(super) fn treasure_only() -> Self {
        Self::only_artifact_subtype(ADDED_TREASURE)
    }
    fn only_artifact_subtype(subtype: u32) -> Self {
        Self {
            added: SUPPRESS_PRINTED | subtype,
            chosen: None,
            additional_creature_types: CreatureTypeSet::default(),
            basic_land: None,
            added_basic_lands: 0,
            added_cave: false,
            added_vehicle: false,
            added_aura: false,
            effective_basic_lands: None,
            suppress_printed_land: false,
            suppress_printed_equipment: false,
            creature_types: Some(&[]),
            card_types: None,
        }
    }
    fn flag(self, bit: u32) -> bool {
        self.added & bit != 0
    }
    fn set_flag(&mut self, bit: u32, value: bool) {
        if value {
            self.added |= bit;
        } else {
            self.added &= !bit;
        }
    }
    /// Membership supplied by this overlay, excluding retained printed types.
    /// Use ObjectView::has_subtype for the full effective characteristic.
    pub fn contains(self, subtype: &str) -> bool {
        if self
            .card_types
            .is_some_and(|kinds| kinds & subtype_card_types(subtype) == 0)
        {
            return false;
        }
        (self.added_aura && subtype == "Aura")
            || (self.added_cave && subtype == "Cave")
            || (self.added_vehicle && subtype == "Vehicle")
            || self.basic_land.is_some_and(|kind| kind.name() == subtype)
            || (self.added_basic_lands != 0
                && crate::cards::BasicLandType::ALL.iter().any(|kind| {
                    kind.name() == subtype && self.added_basic_lands & (1 << kind.index()) != 0
                }))
            || (self.added & Self::copy_type_bit(subtype) != 0)
            || (self.flag(ALL_CREATURE_TYPES) && crate::cards::is_creature_type(subtype))
            || self.chosen.is_some_and(|t| t.name() == subtype)
            || self.additional_creature_types.contains(subtype)
            || self
                .creature_types
                .is_some_and(|types| types.contains(&subtype))
            || JOB_TYPES
                .iter()
                .position(|s| *s == subtype)
                .is_some_and(|i| self.added & (1 << i) != 0)
    }
    pub(crate) fn has(self, card: Card, subtype: &str) -> bool {
        if self
            .card_types
            .is_some_and(|kinds| kinds & subtype_card_types(subtype) == 0)
        {
            return false;
        }
        if let Some(bits) = self.effective_basic_lands
            && let Some(kind) = crate::cards::BasicLandType::ALL
                .into_iter()
                .find(|kind| kind.name() == subtype)
        {
            return bits & (1 << kind.index()) != 0;
        }
        if self.suppress_printed_land && LAND_TYPES.contains(&subtype) {
            return self.contains(subtype);
        }
        if (self.suppress_printed_equipment && subtype == "Equipment")
            || (self.flag(SUPPRESS_PRINTED_ARTIFACT) && subtype_card_types(subtype) == 16)
        {
            return self.contains(subtype);
        }
        if LAND_TYPES.contains(&subtype)
            && let Some(basic) = self.basic_land
        {
            return basic.name() == subtype || self.contains(subtype);
        }
        // Preserve the ordinary-card hot path: no taxonomy lookup, and printed
        // membership short-circuits the additional-type mask as before.
        if self.flag(LAND_ONLY) {
            return self.contains(subtype)
                || (!self.flag(SUPPRESS_PRINTED)
                    && LAND_TYPES.contains(&subtype)
                    && card.has_subtype(subtype));
        }
        if self.flag(SUPPRESS_PRINTED)
            || (self.creature_types.is_some() && crate::cards::is_creature_type(subtype))
        {
            self.contains(subtype)
        } else {
            card.has_subtype(subtype) || self.contains(subtype)
        }
    }
    /// Iterate the basic land types of this one layer-four result in mana order.
    pub(super) fn basic_land_colors(&self, card: Card) -> impl Iterator<Item = usize> {
        let printed_only = *self == Self::default();
        crate::cards::BasicLandType::ALL
            .into_iter()
            .filter(move |kind| {
                if printed_only {
                    card.has_subtype(kind.name())
                } else {
                    self.has(card, kind.name())
                }
            })
            .map(crate::cards::BasicLandType::index)
    }
    pub(super) fn creature_type_set(self, card: Card) -> CreatureTypeSet {
        let mut result = CreatureTypeSet::default();
        if self == Self::default() && !card.keywords().contains(Keywords::CHANGELING) {
            result.add_printed(card);
            for subtype in card.intrinsic_creature_subtype_bundles().flatten() {
                result.insert(
                    crate::cards::CreatureType::from_name(subtype)
                        .or_rollback("authenticated intrinsic creature subtype"),
                );
            }
            return result;
        }
        for (index, subtype) in crate::cards::CREATURE_TYPES.iter().enumerate() {
            if self.has(card, subtype) {
                result.insert_index(index);
            }
        }
        result
    }

    fn replace_creature_types(&mut self, types: &'static [&'static str]) {
        self.added &= FLAGS_MASK | ADDED_ARTIFACT_SUBTYPES;
        self.chosen = None;
        self.additional_creature_types = CreatureTypeSet::default();
        self.creature_types = Some(types);
    }
    fn apply_copy_subtypes(&mut self, recipe: Option<CopyRecipe>) {
        if let Some(recipe) = recipe {
            let types = recipe.copy_types();
            if let Some(top) = recipe.merged_top {
                self.set_flag(SUPPRESS_PRINTED, true);
                self.additional_creature_types = Self::default().creature_type_set(top);
                // A merge changes the printed subtypes but preserves the
                // lower component's subtype ability. A later copy exception
                // that sets the types still clears both sets below.
                if !recipe.lower_subtype_cda_excluded && recipe.kinds() & CREATURE_OR_KINDRED != 0 {
                    for types in recipe.definition.intrinsic_creature_subtype_bundles() {
                        self.add_creature_types(types);
                    }
                }
            }
            if types.replace {
                *self = Self::default();
                self.set_flag(SUPPRESS_PRINTED, true);
            } else if recipe.replacement_subtype.is_some() {
                self.replace_creature_types(&[]);
            }
            self.apply_intrinsic_creature_subtypes(recipe.top(), recipe.kinds());
            if types.human_villain {
                self.insert("Human");
                self.insert("Villain");
            }
            if types.mercenary {
                self.insert("Mercenary");
            }
            if types.nightmare {
                self.insert("Nightmare");
            }
            if types.golem {
                self.insert("Golem");
            }
            if types.fractal {
                self.insert("Fractal");
            }
            if types.zombie {
                self.insert("Zombie");
            }
            if types.mutant {
                self.insert("Mutant");
            }
            if recipe.exceptions.reflection {
                self.insert("Reflection");
            }
            if recipe.exceptions.balloon && recipe.kinds() & CREATURE_OR_KINDRED != 0 {
                self.insert("Balloon");
            }
            self.added_vehicle = recipe.exceptions.vehicle && recipe.kinds() & 16 != 0;
            if recipe.exceptions.cave && recipe.kinds() & 2 != 0 {
                self.added_cave = true;
            }
            if recipe.exceptions.spider_human_hero {
                self.insert("Spider");
                self.insert("Human");
                self.insert("Hero");
            }
            if recipe.kinds() & CREATURE_OR_KINDRED != 0 {
                if recipe.exceptions.add_hero_subtype {
                    self.insert("Hero");
                }
                if recipe.exceptions.add_coward_subtype {
                    self.insert("Coward");
                }
                if recipe.exceptions.add_soldier_subtype {
                    self.insert("Soldier");
                }
                if recipe.exceptions.add_construct_subtype {
                    self.insert("Construct");
                }
                if recipe.exceptions.add_spirit_subtype {
                    self.insert("Spirit");
                }
            }
            if recipe.exceptions.shapeshifter_rogue {
                self.insert("Shapeshifter");
                self.insert("Rogue");
            }
            if recipe.exceptions.bird && recipe.kinds() & CREATURE_OR_KINDRED != 0 {
                self.insert("Bird");
            }
            if let Some(subtype) = recipe.replacement_subtype {
                self.insert(subtype.name());
            }
        }
    }
    fn copy_type_bit(subtype: &str) -> u32 {
        match subtype {
            "Human" => COPY_HUMAN,
            "Villain" => COPY_VILLAIN,
            "Mercenary" => COPY_MERCENARY,
            "Soldier" => ADDED_SOLDIER,
            "Goblin" => ADDED_GOBLIN,
            "Bear" => ADDED_BEAR,
            "Food" => ADDED_FOOD,
            "Spirit" => ADDED_SPIRIT,
            "Construct" => ADDED_CONSTRUCT,
            "Equipment" => ADDED_EQUIPMENT,
            "Treasure" => ADDED_TREASURE,
            _ => 0,
        }
    }
    pub(super) fn add_creature_types(&mut self, types: &'static [&'static str]) {
        for subtype in types {
            self.insert(subtype);
        }
    }
    fn apply_intrinsic_creature_subtypes(&mut self, definition: Card, kinds: u16) {
        // A copy effect that sets creature subtypes excludes the copied CDA (CR 707.9d).
        if kinds & CREATURE_OR_KINDRED != 0
            && !self.flag(SUPPRESS_PRINTED)
            && self.creature_types.is_none()
        {
            for types in definition.intrinsic_creature_subtype_bundles() {
                self.add_creature_types(types);
            }
        }
    }
    fn insert(&mut self, subtype: &str) {
        let copy = Self::copy_type_bit(subtype);
        if copy != 0 {
            self.added |= copy;
            return;
        }
        if let Some(i) = JOB_TYPES.iter().position(|s| *s == subtype) {
            self.added |= 1 << i;
        } else {
            self.additional_creature_types.insert(
                crate::cards::CreatureType::from_name(subtype)
                    .or_rollback("authenticated immutable creature subtype grant"),
            );
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Serialize for GrantedSubtypes {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        struct Added {
            bits: u32,
            cave: bool,
            vehicle: bool,
            aura: bool,
        }
        impl Serialize for Added {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                let mut out = serializer.serialize_seq(Some(
                    self.bits.count_ones() as usize
                        + usize::from(self.cave)
                        + usize::from(self.vehicle)
                        + usize::from(self.aura),
                ))?;
                for (i, subtype) in JOB_TYPES.iter().enumerate() {
                    if self.bits & (1 << i) != 0 {
                        out.serialize_element(subtype)?;
                    }
                }
                for (bit, subtype) in [
                    (COPY_HUMAN, "Human"),
                    (COPY_VILLAIN, "Villain"),
                    (COPY_MERCENARY, "Mercenary"),
                    (ADDED_SOLDIER, "Soldier"),
                    (ADDED_GOBLIN, "Goblin"),
                    (ADDED_BEAR, "Bear"),
                    (ADDED_FOOD, "Food"),
                    (ADDED_SPIRIT, "Spirit"),
                    (ADDED_CONSTRUCT, "Construct"),
                    (ADDED_EQUIPMENT, "Equipment"),
                    (ADDED_TREASURE, "Treasure"),
                ] {
                    if self.bits & bit != 0 {
                        out.serialize_element(subtype)?;
                    }
                }
                if self.aura {
                    out.serialize_element("Aura")?;
                }
                if self.cave {
                    out.serialize_element("Cave")?;
                }
                if self.vehicle {
                    out.serialize_element("Vehicle")?;
                }
                out.end()
            }
        }
        let mut out = serializer.serialize_struct(
            "GrantedSubtypes",
            6 + usize::from(self.card_types.is_some())
                + usize::from(self.basic_land.is_some())
                + usize::from(self.added_basic_lands != 0)
                + usize::from(self.effective_basic_lands.is_some())
                + usize::from(self.suppress_printed_land)
                + usize::from(self.suppress_printed_equipment)
                + usize::from(self.flag(SUPPRESS_PRINTED_ARTIFACT))
                + usize::from(!self.additional_creature_types.is_empty()),
        )?;
        out.serialize_field("suppress_printed", &self.flag(SUPPRESS_PRINTED))?;
        out.serialize_field("land_only", &self.flag(LAND_ONLY))?;
        out.serialize_field("all_creature_types", &self.flag(ALL_CREATURE_TYPES))?;
        out.serialize_field("chosen", &self.chosen)?;
        out.serialize_field(
            "added",
            &Added {
                bits: self.added & ADDED_MASK,
                cave: self.added_cave,
                vehicle: self.added_vehicle,
                aura: self.added_aura,
            },
        )?;
        out.serialize_field("creature_types", &self.creature_types)?;
        if !self.additional_creature_types.is_empty() {
            out.serialize_field("additional_creature_types", &self.additional_creature_types)?;
        }
        if let Some(bits) = self.effective_basic_lands {
            let kinds: Vec<_> = crate::cards::BasicLandType::ALL
                .into_iter()
                .filter(|kind| bits & (1 << kind.index()) != 0)
                .collect();
            out.serialize_field("effective_basic_lands", &kinds)?;
        }
        if self.suppress_printed_land {
            out.serialize_field("suppress_printed_land", &true)?;
        }
        if self.suppress_printed_equipment {
            out.serialize_field("suppress_printed_equipment", &true)?;
        }
        if self.flag(SUPPRESS_PRINTED_ARTIFACT) {
            out.serialize_field("suppress_printed_artifact", &true)?;
        }
        if self.added_basic_lands != 0 {
            let kinds: Vec<_> = crate::cards::BasicLandType::ALL
                .into_iter()
                .filter(|kind| self.added_basic_lands & (1 << kind.index()) != 0)
                .collect();
            out.serialize_field("added_basic_lands", &kinds)?;
        }
        if let Some(kind) = self.basic_land {
            out.serialize_field("basic_land", &kind)?;
        }
        if let Some(kinds) = self.card_types {
            out.serialize_field("card_types", &kinds)?;
        }
        out.end()
    }
}

pub use rustmage_card_types::engine::PLANESWALKER_TYPES;

impl rustmage_card_types::engine::SubtypeQuery for GrantedSubtypes {
    #[inline]
    fn has(self, card: Card, name: &str) -> bool {
        GrantedSubtypes::has(self, card, name)
    }
}

// CR205.3g-k,m,q. Creature names come from the pinned complete type inventory.
// Any remaining printed subtype in this permanent pool is a planeswalker type.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn subtype_card_types(subtype: &str) -> u16 {
    if crate::cards::is_creature_type(subtype) {
        return 1 | 128;
    }
    if LAND_TYPES.contains(&subtype) {
        return 2;
    }
    if [
        "Attraction",
        "Blood",
        "Bobblehead",
        "Book",
        "Clue",
        "Contraption",
        "Equipment",
        "Food",
        "Fortification",
        "Gold",
        "Heartwood",
        "Incubator",
        "Infinity",
        "Junk",
        "Lander",
        "Map",
        "Mutagen",
        "Powerstone",
        "Spacecraft",
        "Stone",
        "Treasure",
        "Vehicle",
        "Vibranium",
    ]
    .contains(&subtype)
    {
        return 16;
    }
    if [
        "Aura",
        "Background",
        "Cartouche",
        "Case",
        "Class",
        "Curse",
        "Plan",
        "Role",
        "Room",
        "Rune",
        "Saga",
        "Shard",
        "Shrine",
    ]
    .contains(&subtype)
    {
        return 32;
    }
    if ["Adventure", "Arcane", "Lesson", "Omen", "Trap"].contains(&subtype) {
        return 4 | 8;
    }
    if subtype == "Siege" {
        return 256;
    }
    64
}

/// A resolution-created replacement, lasting for this exact incarnation only.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct CreatureTypesEffectView {
    pub recipient: ObjectRef,
    pub source: ObjectRef,
    pub types: &'static [&'static str],
    pub additional: bool,
    pub until_cleanup: bool,
    pub timestamp: u64,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn cast_added_types(state: Option<&roles::RoleState>, spell: ObjectRef) -> &'static [&'static str] {
    state
        .and_then(|roles| {
            roles
                .creature_types
                .iter()
                .find(|row| row.recipient == spell && row.additional)
        })
        .map_or(&[], |row| row.types)
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SpellView {
    pub(super) fn add_cast_creature_types(&mut self, types: &'static [&'static str]) {
        self.source
            .as_mut()
            .or_rollback("typed spell")
            .facts
            .granted_subtypes
            .add_creature_types(types);
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn continue_cast_type_effects(
    state: &mut roles::RoleState,
    spell: ObjectRef,
    after: ObjectRef,
    destination: Zone,
) {
    state.creature_types.retain_mut(|row| {
        if row.recipient != spell {
            return true;
        }
        if destination != Zone::Battlefield {
            return false;
        }
        row.recipient = after;
        true
    });
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn cast_added_creature_types(&self, spell: ObjectRef) -> &'static [&'static str] {
        cast_added_types(self.state.roles.as_deref(), spell)
    }
    pub(super) fn apply_paid_graveyard_spell_types(
        &mut self,
        item: &mut SpellView,
        permission: PaidGraveyardCastPermission,
    ) {
        if permission.additional_types.is_empty() {
            return;
        }
        item.add_cast_creature_types(permission.additional_types);
        let timestamp = self.next_role_timestamp();
        self.state
            .roles
            .as_mut()
            .or_rollback("active roles")
            .creature_types
            .push(CreatureTypesEffectView {
                recipient: item.source.or_rollback("typed spell").object,
                source: permission.source,
                types: permission.additional_types,
                additional: true,
                until_cleanup: false,
                timestamp,
            });
    }
    pub(super) fn continue_cast_creature_types(
        &mut self,
        spell: ObjectRef,
        after: ObjectRef,
        destination: Zone,
    ) {
        if let Some(state) = &mut self.state.roles {
            continue_cast_type_effects(state, spell, after, destination);
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ObjectView {
    pub fn has_subtype(&self, subtype: &str) -> bool {
        self.granted_subtypes.has(self.card, subtype)
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl DamageFacts {
    pub fn has_subtype(self, subtype: &str) -> bool {
        self.granted_subtypes.has(self.card, subtype)
    }
}
/// An exact-incarnation, resolution-created basic land type effect.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct BasicLandTypesEffectView {
    pub recipient: ObjectRef,
    pub source: ObjectRef,
    pub kind: crate::cards::BasicLandType,
    /// A type-setting effect removes rules-text and older intrinsic land abilities.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub replace: bool,
    pub timestamp: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub while_counter: Option<CounterKind>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub until_cleanup: bool,
}

impl BasicLandTypesEffectView {
    pub(super) fn replaces_printed<W: ability_world::CharacteristicWorld + ?Sized>(
        self,
        world: &W,
    ) -> bool {
        let id = self.recipient.card;
        self.replace
            && world.object(id).zone == Zone::Battlefield
            && world.reference(id) == self.recipient
            && world.kinds(id) & 2 != 0
    }

    pub(super) fn expires_with(self, object: ObjectRef, counters: &Counters) -> bool {
        self.recipient == object
            && self
                .while_counter
                .is_some_and(|kind| counters.get(kind) == 0)
    }
}

/// Add the live layer-four grant to an actual or proposed creature spell.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn spell_subtypes<W: super::ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    controller: Player,
    definition: Card,
    mut subtypes: GrantedSubtypes,
) -> GrantedSubtypes {
    subtypes.apply_intrinsic_creature_subtypes(definition, definition.kind_mask());
    if definition.is_creature() {
        add_cross_zone_creature_subtypes(world, controller, &mut subtypes);
    }
    subtypes
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn add_cross_zone_creature_subtypes<W: super::ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    mask: &mut GrantedSubtypes,
) {
    let (all, added) = ability_evaluation::cross_zone_creature_subtypes(world, player, || {
        collect_cross_zone_creature_subtypes(world, player)
    });
    if all {
        mask.set_flag(ALL_CREATURE_TYPES, true);
    }
    mask.additional_creature_types.union(added);
}

fn collect_cross_zone_creature_subtypes<W: super::ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
) -> (bool, CreatureTypeSet) {
    // These layer-four grants depend only on the immutable projected world
    // and the spell controller, so one visit can share them across all spells.
    let all = world.roles().is_some_and(|roles| {
        legality_work::relation_reads(roles.ability_timestamps.len());
        legality_work::rows(&roles.ability_timestamps)
            .iter()
            .any(|row| {
                let source = row.source.card;
                let permanent = world.object(source);
                permanent.zone == Zone::Battlefield
                    && permanent.controller == player
                    && world.reference(source) == row.source
                    && permanent.card.static_ability_groups().iter().any(|group| {
                        group.fragments.iter().any(|fragment| {
                            matches!(
                                fragment,
                                crate::cards::StaticAbilityFragment::AllCreatureSubtypesAcrossZones
                            )
                        }) && entry_modes::group_enabled(world, row.source, group)
                    })
            })
    });
    let mut chosen = CreatureTypeSet::default();
    let entries = world.entry_values();
    legality_work::relation_reads(entries.len());
    for row in legality_work::rows(entries) {
        let EntryChoiceValue::CreatureType(typ) = row.value else {
            continue;
        };
        let source = row.object.card;
        let provider = world.object(source);
        if provider.zone == Zone::Battlefield
            && provider.controller == player
            && world.reference(source) == row.object
            && world.ability_origin(source) == row.origin
            && provider.card.static_ability_groups().iter().any(|group| {
                group.fragments.iter().any(|fragment| {
                    matches!(
                        fragment,
                        crate::cards::StaticAbilityFragment::ChosenCreatureSubtypeAcrossZones
                    )
                }) && entry_modes::group_enabled(world, row.object, group)
            })
        {
            // Layer-six ability removal follows this type-changing effect.
            chosen.insert(typ);
        }
    }
    (all, chosen)
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// Subtypes of the chosen face, including copiable exceptions and current spell grants.
    pub(super) fn proposed_spell_has_subtype(
        &self,
        player: Player,
        object: ObjectRef,
        face: Card,
        subtype: &str,
    ) -> bool {
        let mut types = GrantedSubtypes::default();
        let kinds = if let Some(mut recipe) = self.copy_recipe(object) {
            recipe.definition = face;
            types.apply_copy_subtypes(Some(recipe));
            let kinds = recipe.kinds();
            if kinds & CREATURE_OR_KINDRED != 0 && recipe.has_copied_changeling() {
                types.set_flag(ALL_CREATURE_TYPES, true);
            }
            kinds
        } else {
            face.kind_mask()
        };
        types.card_types = Some(kinds);
        if types.has(face, subtype) {
            return true;
        }
        if kinds & 1 == 0 || !crate::cards::is_creature_type(subtype) {
            return false;
        }
        add_cross_zone_creature_subtypes(self, player, &mut types);
        types.contains(subtype)
    }
}

/// Subtypes of a copy token before any continuous battlefield effects apply.
pub(super) fn token_recipe_has_subtype(recipe: CopyRecipe, subtype: &str) -> bool {
    let kinds = recipe.kinds();
    let mut types = GrantedSubtypes::default();
    types.apply_copy_subtypes(Some(recipe));
    types.card_types = Some(kinds);
    if kinds & CREATURE_OR_KINDRED != 0 && recipe.has_copied_changeling() {
        types.set_flag(ALL_CREATURE_TYPES, true);
    }
    types.has(recipe.definition, subtype)
}

/// Copy and cast-receipt subtypes, before live layer-four grants.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn initial_subtypes<W: super::ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> GrantedSubtypes {
    let mut mask = GrantedSubtypes::default();
    let recipe = world.recipe(id);
    mask.apply_copy_subtypes(Some(recipe));
    if recipe.has_copied_changeling() && world.kinds(id) & CREATURE_OR_KINDRED != 0 {
        // A noncreature, nonkindred copy cannot have creature subtypes (CR205.3d).
        mask.set_flag(ALL_CREATURE_TYPES, true);
    }
    if world.object(id).zone == Zone::Stack {
        mask.add_creature_types(cast_added_types(world.roles(), world.reference(id)));
    }
    mask
}

/// The start of the remaining Vehicle subtype, before evaluating effects that
/// depend on the recipient becoming a creature. Artifact-type support is a
/// separate part of the same layer-four dependency.
pub(super) fn vehicle_subtype_since(
    recipe: CopyRecipe,
    mut changes: Vec<(u64, characteristic_layers::SubtypeChange)>,
) -> Option<u64> {
    let mut subtypes = GrantedSubtypes::default();
    subtypes.apply_copy_subtypes(Some(recipe));
    let mut present = subtypes.has(recipe.definition, "Vehicle");
    let mut since = 0;
    linear::order(&mut changes, |row| u128::from(row.0));
    for (time, change) in legality_work::rows(&changes).iter().copied() {
        subtypes.apply_battlefield_subtype_change(change, 16, recipe.definition);
        let now = subtypes.has(recipe.definition, "Vehicle");
        if now && !present {
            since = time;
        }
        present = now;
    }
    present.then_some(since)
}

/// Earlier subtype layers over actual or projected source registries.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn in_world<W: super::ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> GrantedSubtypes {
    in_world_with_types(world, id, true)
}

/// Earlier creature subtype layers without unrelated land/artifact projections.
pub(super) fn battlefield_creature_types<W: super::ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> CreatureTypeSet {
    let object = world.object(id);
    // Lifecraft Engine's Vehicle requirement and other noncreature
    // subtype tests must still see their correlated card-type changes.
    let all_types = ability_evaluation::creature_subtypes_need_full_types(world, object.controller);
    in_world_with_types(world, id, all_types).creature_type_set(object.card)
}

fn in_world_with_types<W: super::ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
    all_types: bool,
) -> GrantedSubtypes {
    let target = world.object(id);
    if target.zone == Zone::Exile && world.game().exiled_face_down(world.reference(id)) {
        return GrantedSubtypes {
            added: SUPPRESS_PRINTED,
            ..GrantedSubtypes::default()
        };
    }
    let mut mask = initial_subtypes(world, id);
    if target.zone != Zone::Battlefield {
        let player = match target.zone {
            Zone::Stack => Some(target.controller),
            Zone::Outside | Zone::PhasedOut => None,
            _ => target.is_card().then_some(target.owner),
        };
        if let Some(player) = player
            && (world.roles().is_some() || !world.entry_values().is_empty())
            && world.kinds(id) & 1 != 0
        {
            add_cross_zone_creature_subtypes(world, player, &mut mask);
        }
        return mask;
    }
    let counter_count = |source, kind| world.counter_count(source, kind);
    let mut changes = characteristic_layers::subtype_changes(world, id, all_types);
    let reference = world.reference(id);
    changes.extend(
        ability_evaluation::creature_type_rows(world, reference).map(|row| {
            (
                row.timestamp,
                if row.additional {
                    characteristic_layers::SubtypeChange::Add(row.types)
                } else {
                    characteristic_layers::SubtypeChange::Named(row.types, false)
                },
            )
        }),
    );
    if all_types && let Some(state) = world.roles() {
        changes.extend(
            state
                .basic_land_types
                .iter()
                .filter(|row| row.recipient == reference && !row.replace)
                .map(|row| {
                    (
                        row.timestamp,
                        characteristic_layers::SubtypeChange::AddBasicLand(row.kind),
                    )
                }),
        );
    }
    // All changes below contribute to a local subtype mask. The target's
    // card types in this borrowed world are fixed for the entire query.
    let target_kinds = if all_types {
        world.kinds(id)
    } else {
        characteristic_layers::creature_related_kinds(world, id)
    };
    // This battlefield-only conditional effect starts in layer four. It is
    // neither a changeling CDA nor a layer-six ability grant; later removal of
    // its printed ability does not undo a type effect that already started.
    if target_kinds & CREATURE_OR_KINDRED != 0 {
        for group in target.card.static_ability_groups() {
            for fragment in group.fragments {
                if let crate::cards::StaticAbilityFragment::SourceGraveyardAllTypes {
                    kind,
                    minimum,
                } = *fragment
                    && activations::graveyard_cards_at_least(
                        world,
                        target.controller,
                        kind,
                        minimum,
                    )
                {
                    let timestamp = ability_evaluation::provider_time(world, reference)
                        .or_rollback("registered conditional type source");
                    changes.push((timestamp, characteristic_layers::SubtypeChange::All));
                }
            }
        }
    }
    // The chosen type starts in layer four and retains the source's timestamp.
    if target_kinds & 2 != 0
        && let Some(additive) = chosen_basic_land_type_additive(target.card)
        && let Some(EntryChoiceValue::BasicLandType(kind)) = world.entry_value(reference)
    {
        let timestamp = ability_evaluation::provider_time(world, reference)
            .or_rollback("registered type source timestamp");
        let change = if additive {
            characteristic_layers::SubtypeChange::AddBasicLand(kind)
        } else {
            characteristic_layers::SubtypeChange::BasicLand(kind)
        };
        changes.push((timestamp, change));
    }
    let source_time = |source: ObjectRef| {
        ability_evaluation::provider_time(world, source)
            .or_rollback("registered layer-four provider timestamp")
    };
    if target_kinds & CREATURE_OR_KINDRED != 0 && world.has_attachment_sources() {
        for source in ability_evaluation::attached_objects(world, reference) {
            let origin = world.reference(source);
            // An Aura's enchant restriction can query these same subtypes.
            // Check attachment legality only for sources that grant all types.
            if world.attachment_link(origin, reference)
                && world
                    .object(source)
                    .card
                    .static_ability_groups()
                    .iter()
                    .any(|group| {
                        group.fragments.iter().any(|fragment| {
                            matches!(
                                fragment,
                                crate::cards::StaticAbilityFragment::AttachedAllCreatureTypes
                            )
                        })
                    })
                && world.attached(origin, id)
            {
                changes.push((
                    source_time(origin),
                    characteristic_layers::SubtypeChange::All,
                ));
            }
        }
    }
    if target_kinds & 1 != 0 {
        let dependency_time = std::cell::LazyCell::new(|| {
            characteristic_layers::creature_addition_timestamp(world, id).unwrap_or(0)
        });
        if target.card.static_ability_groups().iter().any(|g| {
            g.fragments
                .iter()
                .any(|f| matches!(f, crate::cards::StaticAbilityFragment::ChosenCreatureType))
        }) && let Some(EntryChoiceValue::CreatureType(typ)) = world.entry_value(reference)
        {
            changes.push((
                source_time(reference).max(*dependency_time),
                characteristic_layers::SubtypeChange::Chosen(typ),
            ));
        }
        for entry in ability_evaluation::creature_subtype_sources(world, target.controller, || {
            *dependency_time
        }) {
            let source = entry.card;
            let provider = world.object(source);
            let origin = world.reference(source);
            for (group_index, group) in provider.card.static_ability_groups().iter().enumerate() {
                if !entry_modes::group_enabled(world, origin, group) {
                    continue;
                }
                for (fragment_index, fragment) in group.fragments.iter().enumerate() {
                    use crate::cards::{CreatureSubtypeGrant, StaticAbilityFragment};
                    let (grant, required_subtype) = match *fragment {
                        StaticAbilityFragment::ControlledCreatureSubtype {
                            grant,
                            required_subtype,
                        } => (grant, required_subtype),
                        StaticAbilityFragment::ControlledCreatureWithCounterSubtype {
                            counter,
                            subtype,
                        } if world.counter_count(id, counter) != 0 => {
                            (CreatureSubtypeGrant::Named(subtype), None)
                        }
                        StaticAbilityFragment::AllCreatureSubtypesAcrossZones
                            if entry.universal == Some((group_index, fragment_index)) =>
                        {
                            let timestamp = source_time(origin).max(*dependency_time);
                            changes.push((timestamp, characteristic_layers::SubtypeChange::All));
                            continue;
                        }
                        StaticAbilityFragment::ChosenCreatureSubtypeAcrossZones => {
                            (CreatureSubtypeGrant::Chosen, None)
                        }
                        StaticAbilityFragment::ControlledForeignOwnedCreatureSubtype(subtype)
                            if target.owner != target.controller =>
                        {
                            (CreatureSubtypeGrant::Named(subtype), None)
                        }
                        _ => continue,
                    };
                    let typ = match grant {
                        CreatureSubtypeGrant::OtherNamed(_) if source == id => None,
                        CreatureSubtypeGrant::Named(name)
                        | CreatureSubtypeGrant::OtherNamed(name) => Some(
                            crate::cards::CreatureType::from_name(name)
                                .or_rollback("authenticated immutable creature subtype grant"),
                        ),
                        CreatureSubtypeGrant::Chosen => match world.entry_value(origin) {
                            Some(EntryChoiceValue::CreatureType(typ)) => Some(typ),
                            _ => None,
                        },
                    };
                    if let Some(typ) = typ {
                        changes.push((
                            source_time(origin).max(*dependency_time),
                            characteristic_layers::SubtypeChange::Granted(typ, required_subtype),
                        ));
                    }
                }
            }
        }
    }
    linear::order(&mut changes, |r| u128::from(r.0));
    let replacement_time = changes
        .iter()
        .rev()
        .find(|(_, change)| {
            !matches!(
                change,
                characteristic_layers::SubtypeChange::Add(_)
                    | characteristic_layers::SubtypeChange::Chosen(_)
                    | characteristic_layers::SubtypeChange::Granted(..)
                    | characteristic_layers::SubtypeChange::BasicLand(_)
                    | characteristic_layers::SubtypeChange::AddBasicLand(_)
                    | characteristic_layers::SubtypeChange::EquipmentOnly
                    | characteristic_layers::SubtypeChange::RemoveEquipment
                    | characteristic_layers::SubtypeChange::AddFood
                    | characteristic_layers::SubtypeChange::FilterByEffectiveCardTypes
            )
        })
        .map(|row| row.0);
    for (_, change) in changes {
        mask.apply_battlefield_subtype_change(change, target_kinds, target.card);
    }
    let land_timeline = all_types.then(|| basic_land_timeline(world, id));
    if let Some(land_timeline) = land_timeline.filter(|timeline| timeline.has_events) {
        mask.effective_basic_lands = Some(land_timeline.final_types);
        mask.suppress_printed_land = land_timeline.lost_original_types;
        mask.added_basic_lands &= land_timeline.final_types;
        mask.added_cave &= !land_timeline.lost_original_types;
        if mask
            .basic_land
            .is_some_and(|kind| land_timeline.final_types & (1 << kind.index()) == 0)
        {
            mask.basic_land = None;
        }
    }
    // CR 205.1a: a card-type replacement suppresses correlated subtypes
    // only while the corresponding card type is absent.
    if characteristic_layers::loyalty_creature_applications(world, id)
        .next()
        .is_some()
        || ability_evaluation::animation_rows(world, reference)
            .any(|row| row.creature_only || row.artifact_noncreature || row.enchantment_noncreature)
    {
        mask.card_types = Some(target_kinds);
    }
    if mask.added_cave && target_kinds & 2 == 0 {
        mask.added_cave = false;
    }
    if target_kinds & 16 == 0 {
        mask.set_flag(ADDED_ARTIFACT_SUBTYPES, false);
        mask.added_vehicle = false;
    } else if all_types
        && world.roles().is_some_and(|roles| {
            roles.characteristic_sources.iter().any(|&source| {
                let provider = world.object(source.card);
                provider.zone == Zone::Battlefield
                    && world.reference(source.card) == source
                    && provider.controller == target.controller
                    && provider.card.static_ability_groups().iter().any(|group| {
                        entry_modes::group_enabled(world, source, group)
                            && group.fragments.iter().any(|fragment| {
                                matches!(fragment, StaticAbilityFragment::ControlledArtifactFood(_))
                            })
                    })
            })
        })
    {
        // The subtype effect depends on the earlier-layer artifact set. Losing
        // printed abilities in layer six does not undo its layer-four work.
        mask.set_flag(ADDED_FOOD, true);
    }
    if target_kinds & 1 == 0 {
        return mask;
    }
    let newer = |source| replacement_time.is_none_or(|time| source_time(source) > time);
    for group in target.card.static_ability_groups() {
        for fragment in group.fragments {
            if let crate::cards::StaticAbilityFragment::SourceCounterSubtype {
                kind,
                minimum,
                subtype,
                ..
            } = *fragment
                && counter_count(id, kind) >= minimum
                && newer(reference)
            {
                // The effect starts in layer four, before ability removal.
                mask.insert(subtype);
            }
        }
    }
    if !world.has_attachment_sources() {
        return mask;
    }
    for source in ability_evaluation::attached_objects(world, reference) {
        let o = world.object(source);
        if let Some(subtype) = o.card.attached_subtype()
            && !characteristic_layers::creature_kind(world, source)
            && newer(ObjectRef {
                card: source,
                generation: o.generation,
            })
        {
            mask.insert(subtype);
        }
    }
    mask
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn granted_subtypes(&self, id: CardId) -> GrantedSubtypes {
        self.state
            .objects
            .get(id as usize)
            .map_or_else(GrantedSubtypes::default, |_| {
                super::ability_world::CharacteristicWorld::subtypes(self, id)
            })
    }
    pub(super) fn has_subtype(&self, id: CardId, subtype: &str) -> bool {
        self.state.objects.get(id as usize).is_some_and(|o| {
            let card = if o.zone == Zone::Stack {
                self.effective_spell_card(id)
            } else {
                o.card
            };
            self.granted_subtypes(id).has(card, subtype)
        })
    }
}

/// Layer-one land types, before later type-setting and additive effects.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn native_basic_lands<W: super::ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> u8 {
    let mut mask = GrantedSubtypes::default();
    mask.apply_copy_subtypes(Some(world.recipe(id)));
    mask.basic_land_colors(world.definition(id))
        .fold(0, |bits, color| bits | (1 << color))
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BasicLandAbilityChange {
    Remove,
    Add(crate::cards::BasicLandType),
    Set(crate::cards::BasicLandType),
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Default)]
pub(super) struct BasicLandTimeline {
    pub initial_types: u8,
    pub final_types: u8,
    pub lost_original_types: bool,
    pub has_events: bool,
    pub ability_changes: Vec<(u64, BasicLandAbilityChange)>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn nonbasic_land_type_setters<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
) -> impl Iterator<Item = (u64, crate::cards::BasicLandType)> {
    let mut candidates = world.roles().into_iter().flat_map(move |roles| {
        roles
            .characteristic_sources
            .iter()
            .filter_map(move |&source| {
                let object = world.object(source.card);
                if object.zone != Zone::Battlefield || world.reference(source.card) != source {
                    return None;
                }
                let kind = object
                    .card
                    .static_ability_groups()
                    .iter()
                    .filter(|group| entry_modes::group_enabled(world, source, group))
                    .flat_map(|group| group.fragments)
                    .find_map(|fragment| match *fragment {
                        StaticAbilityFragment::NonbasicLandTypeWhileCounter { kind, counter }
                            if world.counter_count(source.card, counter) != 0 =>
                        {
                            Some(kind)
                        }
                        _ => None,
                    })?;
                let timestamp = ability_evaluation::provider_time(world, source)?;
                Some((source, timestamp, kind))
            })
    });
    let mut first = candidates.next();
    let mut retained = Vec::new();
    if let Some(second) = candidates.next() {
        retained.push(first.take().or_rollback("first setter candidate"));
        retained.push(second);
        retained.extend(candidates);
        let oldest = *retained
            .iter()
            .min_by_key(|&&(source, timestamp, _)| (timestamp, source))
            .or_rollback("multiple setter candidates");
        // A setter whose own source is a nonbasic land depends on the other
        // setters. In a mutual dependency loop, the oldest sets the land
        // types first and removes the other printed setters.
        retained.retain(|&(source, _, _)| !is_nonbasic_land(world, source.card));
        if retained.is_empty() {
            retained.push(oldest);
        }
    }
    first
        .into_iter()
        .chain(retained)
        .map(|(_, timestamp, kind)| (timestamp, kind))
}

/// Chosen names come from the fixed card-name catalogue. Lookup depth is
/// bounded by that catalogue, independent of the number of objects in play.
#[derive(Default)]
pub(super) struct NamedLandEffects {
    clear_times: [std::collections::BTreeMap<&'static str, Vec<u64>>; 2],
    other_removers: Vec<ObjectRef>,
    enchanted_player_creature_removals: u8,
    uncontested_enchanted_player_removals: u8,
    land_nonmana_candidates: bool,
    active_land_nonmana_removal: std::cell::OnceCell<bool>,
}

impl NamedLandEffects {
    pub(super) fn collect<W: ability_world::CharacteristicWorld + ?Sized>(world: &W) -> Self {
        let mut found = Self::default();
        let Some(roles) = world.roles() else {
            return found;
        };
        let mut noncreature_providers = 0;
        for &source in &roles.ability_removal_sources {
            characteristic_layers::type_reads(1);
            let object = world.object(source.card);
            if object.zone != Zone::Battlefield || world.reference(source.card) != source {
                continue;
            }
            let mut named = false;
            let mut other = false;
            for group in world.definition(source.card).static_ability_groups() {
                for fragment in group.fragments {
                    match fragment {
                        StaticAbilityFragment::BlankOpposingNamedLands => {
                            named |= entry_modes::group_enabled(world, source, group);
                        }
                        StaticAbilityFragment::LandsLoseNonmanaAbilities => {
                            found.land_nonmana_candidates |=
                                entry_modes::group_enabled(world, source, group);
                        }
                        StaticAbilityFragment::RemoveLiveAbilities(effect)
                            if effect.recipients
                                == crate::cards::LiveStatRecipients::EnchantedPlayerCreatures
                                && effect.condition.is_none() =>
                        {
                            if let Some(player) = object.attached_to_player
                                && entry_modes::group_enabled(world, source, group)
                            {
                                found.enchanted_player_creature_removals |= 1 << player.index();
                                if world.recipe(source.card).kinds() & 1 == 0 {
                                    noncreature_providers |= 1 << player.index();
                                }
                            }
                        }
                        StaticAbilityFragment::RemoveAttachedAbilities
                        | StaticAbilityFragment::RemoveLiveAbilities(_)
                        | StaticAbilityFragment::LoyaltyPlaneswalkerCreature => other = true,
                        _ => {}
                    }
                }
            }
            if other {
                found.other_removers.push(source);
            }
            if named
                && let Some(EntryChoiceValue::CardName(name)) = world.entry_value(source)
                && let Some(time) = ability_evaluation::provider_time(world, source)
            {
                let names = &mut found.clear_times[object.controller.other().index()];
                for key in linear::name_keys(name.as_str()) {
                    names.entry(key).or_default().push(time);
                }
            }
        }
        if noncreature_providers != 0
            && found.other_removers.is_empty()
            && !found.land_nonmana_candidates
            && found.clear_times.iter().all(|names| names.is_empty())
            && roles.animations.is_empty()
            && roles.basic_land_types.is_empty()
            && roles.resolved_ability_modifications.is_empty()
            && !roles
                .source_linked_effects
                .iter()
                .any(|row| row.kind.removes_abilities())
            // Adding artifact does not move any removal provider into the
            // creature-only cohort. Other characteristic effects use a preview.
            && roles.characteristic_sources.iter().all(|source| {
                characteristic_layers::type_reads(1);
                let groups = world.definition(source.card).static_ability_groups();
                legality_work::charge(groups.len());
                groups.iter().all(|group| {
                    legality_work::charge(group.fragments.len());
                    group.fragments.iter().all(|fragment| {
                        matches!(
                            fragment,
                            StaticAbilityFragment::ControlledNonlandPermanentsAreArtifacts
                        )
                    })
                })
            })
        {
            // The shared creature-only effects cannot remove these exact
            // noncreature providers, and no other effect can change that
            // inventory merely because another ordinary creature arrives.
            found.uncontested_enchanted_player_removals = noncreature_providers;
        }
        found
    }

    pub(super) fn has_names(&self, controller: Player) -> bool {
        !self.clear_times[controller.index()].is_empty()
    }

    pub(super) fn matches(&self, controller: Player, name: &'static str) -> bool {
        linear::name_keys(name).any(|key| self.clear_times[controller.index()].contains_key(key))
    }

    pub(super) fn any_removal(&self) -> bool {
        self.land_nonmana_candidates
            || self.enchanted_player_creature_removals != 0
            || !self.other_removers.is_empty()
            || self.clear_times.iter().any(|names| !names.is_empty())
    }

    pub(super) fn removes_enchanted_player_creatures(&self, controller: Player) -> bool {
        self.enchanted_player_creature_removals & (1 << controller.index()) != 0
    }

    pub(super) fn uncontested_enchanted_player_removal(&self, controller: Player) -> bool {
        self.uncontested_enchanted_player_removals & (1 << controller.index()) != 0
    }

    pub(super) fn has_land_nonmana_candidate(&self) -> bool {
        self.land_nonmana_candidates
    }

    pub(super) fn lands_lose_nonmana_abilities<W: ability_world::CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
    ) -> bool {
        self.land_nonmana_candidates
            && *self.active_land_nonmana_removal.get_or_init(|| {
                ability_evaluation::during_visit(world, || {
                    ability_evaluation::evaluate_abilities(world).lands_lose_nonmana_abilities
                })
            })
    }

    pub(super) fn other_removers(&self) -> &[ObjectRef] {
        legality_work::rows(&self.other_removers)
    }

    fn clear_times(&self, controller: Player, name: &'static str) -> Vec<u64> {
        let names = &self.clear_times[controller.index()];
        let mut times: Vec<_> = linear::name_keys(name)
            .filter_map(|key| names.get(key))
            .flat_map(|times| legality_work::rows(times).iter().copied())
            .collect();
        // A combined current name can match two entries for the same source.
        linear::order(&mut times, |&time| u128::from(time));
        times.dedup();
        times
    }
}

#[derive(Default)]
pub(super) struct NamedLandRecipients {
    by_name: [std::collections::BTreeMap<&'static str, Vec<CardId>>; 2],
}

impl NamedLandRecipients {
    pub(super) fn collect<W: ability_world::CharacteristicWorld + ?Sized>(world: &W) -> Self {
        let mut found = Self::default();
        let effects = ability_evaluation::named_land_effects(world);
        if effects.clear_times.iter().all(|names| names.is_empty()) {
            return found;
        }
        let count = world.game().state.objects.len();
        legality_work::charge(count);
        characteristic_layers::type_reads(count);
        for id in (0..count).map(|index| index as CardId) {
            let object = world.object(id);
            if object.zone != Zone::Battlefield || !effects.has_names(object.controller) {
                continue;
            }
            let names = &effects.clear_times[object.controller.index()];
            let keys = linear::name_keys(world.name(id)).filter(|key| names.contains_key(key));
            let mut matching = keys.peekable();
            if matching.peek().is_some() && world.kinds(id) & 2 != 0 {
                for key in matching {
                    found.by_name[object.controller.index()]
                        .entry(key)
                        .or_default()
                        .push(id);
                }
            }
        }
        found
    }

    pub(super) fn for_source<W: ability_world::CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        source: ObjectRef,
    ) -> Vec<CardId> {
        let Some(EntryChoiceValue::CardName(chosen)) = world.entry_value(source) else {
            return Vec::new();
        };
        let names = &self.by_name[world.object(source.card).controller.other().index()];
        let mut recipients = linear::name_keys(chosen.as_str())
            .filter_map(|key| names.get(key))
            .flat_map(|ids| legality_work::rows(ids).iter().copied())
            .collect::<Vec<_>>();
        linear::order(&mut recipients, |&id| u128::from(id));
        recipients.dedup();
        recipients
    }
}

pub(super) fn is_nonbasic_land<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> bool {
    !world.object(id).card.is_basic_land() && world.kinds(id) & 2 != 0
}

/// Whether the card adds its chosen type or sets its basic land types.
fn chosen_basic_land_type_additive(card: Card) -> Option<bool> {
    card.static_ability_groups()
        .iter()
        .flat_map(|group| group.fragments)
        .find_map(|fragment| match fragment {
            StaticAbilityFragment::ChosenBasicLandType => Some(false),
            StaticAbilityFragment::ChosenBasicLandTypeInAddition => Some(true),
            _ => None,
        })
}

/// Run all supported layer-four card-type and basic-land-type changes in
/// timestamp order, recording precisely when intrinsic mana is lost or gained.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn basic_land_timeline<W: super::ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> BasicLandTimeline {
    // A basic-type event needs a continuous provider, a local type
    // change or an attachment. Crew alone cannot add or remove Land.
    if world.roles().is_none() && !world.has_attachment_sources() {
        return BasicLandTimeline::default();
    }
    #[derive(Clone, Copy)]
    enum Event {
        Land(bool),
        Add(crate::cards::BasicLandType),
        AddAll,
        Set(crate::cards::BasicLandType),
        Clear,
    }
    let object = world.object(id);
    let reference = world.reference(id);
    let printed_land = || world.recipe(id).kinds() & 2 != 0;
    use characteristic_layers::LandKindEvent;

    let kind_events = characteristic_layers::land_kind_events(world, id);
    let land_since = kind_events
        .iter()
        .rev()
        .find_map(|&(time, event)| match event {
            LandKindEvent::Presence(land) => Some((time, land)),
            LandKindEvent::AddSubtype(_) => None,
        })
        .map_or_else(
            || printed_land().then_some(0),
            |(time, land)| land.then_some(time),
        );
    let mut land_setters = nonbasic_land_type_setters(world).peekable();
    let has_land_setters = land_since.is_some() && land_setters.peek().is_some();
    let removes_printed = has_land_setters && !object.card.is_basic_land();
    // A dependent effect must wait for land status. Effects waiting on the
    // same transition still order among themselves by their own timestamps.
    let land_effect_order = |time: u64| (time.max(land_since.unwrap_or(0)), time);
    let mut events: Vec<((u64, u64), Event)> = kind_events
        .iter()
        .map(|&(time, event)| match event {
            LandKindEvent::Presence(land) => ((time, 0), Event::Land(land)),
            LandKindEvent::AddSubtype(kind) => {
                // The effect giving Land and this subtype precedes effects
                // which depend on the new land, regardless of their timestamps.
                let order = if land_since == Some(time) { 0 } else { time };
                ((time, order), Event::Add(kind))
            }
        })
        .collect();
    let exact_rows = world
        .roles()
        .into_iter()
        .flat_map(|state| &state.basic_land_types)
        .filter(|row| row.recipient == reference);
    let local_setter = land_since.is_some() && exact_rows.clone().any(|row| row.replace);
    events.extend(exact_rows.map(|row| {
        let event = if row.replace {
            Event::Set(row.kind)
        } else {
            Event::Add(row.kind)
        };
        (land_effect_order(row.timestamp), event)
    }));
    events.extend(
        world
            .roles()
            .into_iter()
            .flat_map(|state| &state.source_linked_effects)
            .filter(|row| {
                row.recipient == reference
                    && row.kind == SourceLinkedEffectKind::BlankLandWhileBlighted
                    && source_linked_effects::active(world, row)
            })
            .map(|row| ((row.timestamp, row.timestamp), Event::Clear)),
    );
    if land_since.is_some() {
        if object.zone == Zone::Battlefield
            && world
                .roles()
                .is_some_and(|roles| !roles.ability_removal_sources.is_empty())
        {
            let named = ability_evaluation::named_land_effects(world);
            if named.has_names(object.controller) {
                events.extend(
                    named
                        .clear_times(object.controller, world.name(id))
                        .into_iter()
                        .map(|time| (land_effect_order(time), Event::Clear)),
                );
            }
        }
        let clears_land_subtypes = |fragment: &StaticAbilityFragment| {
            matches!(fragment, StaticAbilityFragment::ClearAttachedLandSubtypes)
        };
        events.extend(world.attachment_sources().iter().filter_map(|&id| {
            let source = world.reference(id);
            (world.attachment_link(source, reference)
                && world
                    .definition(id)
                    .static_ability_groups()
                    .iter()
                    .any(|group| {
                        group.fragments.iter().any(clears_land_subtypes)
                            && entry_modes::group_enabled(world, source, group)
                    }))
            .then(|| {
                let time = ability_evaluation::timestamp(world, source);
                (land_effect_order(time), Event::Clear)
            })
        }));
    }
    // A basic-type setter removes this printed ability before it can apply.
    // Keep the stored choice for when the setter leaves.
    if !removes_printed
        && !local_setter
        && let Some(additive) = chosen_basic_land_type_additive(object.card)
        && let Some(EntryChoiceValue::BasicLandType(kind)) = world.entry_value(reference)
        && let Some(time) = ability_evaluation::provider_time(world, reference)
    {
        let event = if additive {
            Event::Add(kind)
        } else {
            Event::Set(kind)
        };
        events.push((land_effect_order(time), event));
    }
    if land_since.is_some() {
        events.extend(
            characteristic_layers::controlled_characteristic_sources(world, id, |fragment| {
                matches!(
                    fragment,
                    StaticAbilityFragment::ControlledLandsAllBasicTypes
                )
            })
            .filter(|(source, _)| !has_land_setters || !is_nonbasic_land(world, source.card))
            .map(|(_, time)| (land_effect_order(time), Event::AddAll)),
        );
        if removes_printed {
            events.extend(
                land_setters.map(|(time, kind)| (land_effect_order(time), Event::Set(kind))),
            );
        }
    }
    if events.is_empty() {
        return BasicLandTimeline::default();
    }
    linear::order(&mut events, |&((start, time), _)| {
        (u128::from(start) << 64) | u128::from(time)
    });
    let mut is_land = printed_land();
    let relevant = is_land
        || events
            .iter()
            .any(|(_, event)| !matches!(event, Event::Land(false)));
    let initial_types = if is_land {
        native_basic_lands(world, id)
    } else {
        0
    };
    let mut present = initial_types;
    let mut lost_original_types = !is_land;
    let mut ability_changes = Vec::new();
    for ((time, _), event) in &events {
        match *event {
            Event::Land(false) => {
                if is_land {
                    present = 0;
                    is_land = false;
                    lost_original_types = true;
                    ability_changes.push((*time, BasicLandAbilityChange::Remove));
                }
            }
            Event::Land(true) => {
                is_land = true;
            }
            Event::Add(kind) if is_land => {
                let bit = 1 << kind.index();
                if present & bit == 0 {
                    present |= bit;
                    ability_changes.push((*time, BasicLandAbilityChange::Add(kind)));
                }
            }
            Event::AddAll if is_land => {
                for kind in crate::cards::BasicLandType::ALL {
                    let bit = 1 << kind.index();
                    if present & bit == 0 {
                        present |= bit;
                        ability_changes.push((*time, BasicLandAbilityChange::Add(kind)));
                    }
                }
            }
            Event::Set(kind) if is_land => {
                present = 1 << kind.index();
                lost_original_types = true;
                ability_changes.push((*time, BasicLandAbilityChange::Set(kind)));
            }
            Event::Clear => {
                present = 0;
                lost_original_types = true;
                // The same timestamp's layer-six removal clears every ability.
            }
            Event::Add(_) | Event::AddAll | Event::Set(_) => {}
        }
    }
    BasicLandTimeline {
        initial_types,
        final_types: present,
        lost_original_types,
        has_events: relevant && !events.is_empty(),
        ability_changes,
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn add_creature_types(
        &mut self,
        item: &SpellView,
        subject: Subject,
        types: &'static [&'static str],
    ) {
        let recipients: Vec<_> = self
            .keyword_subjects(item, subject)
            .into_iter()
            .filter(|&id| self.on_battlefield(id) && self.is_creature(id))
            .map(|id| self.object_ref(id))
            .collect();
        self.add_permanent_creature_types(item, recipients, types);
    }

    pub(super) fn add_controlled_creature_types(
        &mut self,
        item: &SpellView,
        types: &'static [&'static str],
    ) {
        let recipients = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, object)| {
                let id = id as CardId;
                (object.zone == Zone::Battlefield
                    && object.controller == item.controller
                    && self.is_creature(id))
                .then(|| self.object_ref(id))
            })
            .collect();
        self.add_permanent_creature_types(item, recipients, types);
    }

    fn add_permanent_creature_types(
        &mut self,
        item: &SpellView,
        recipients: Vec<ObjectRef>,
        types: &'static [&'static str],
    ) {
        let Some(source) = item.source else {
            return;
        };
        assert!(types.iter().all(|t| crate::cards::is_creature_type(t)));
        if recipients.is_empty() {
            return;
        }
        let timestamp = self.next_role_timestamp();
        for recipient in recipients {
            self.state
                .roles
                .get_or_insert_with(Default::default)
                .creature_types
                .push(CreatureTypesEffectView {
                    recipient,
                    source: source.object,
                    types,
                    additional: true,
                    until_cleanup: false,
                    timestamp,
                });
        }
    }
    pub(super) fn add_basic_land_type(
        &mut self,
        item: &SpellView,
        subject: Subject,
        kind: crate::cards::BasicLandType,
        while_counter: Option<CounterKind>,
    ) {
        let Some(source) = item.source else {
            return;
        };
        let recipients: Vec<_> = self
            .keyword_subjects(item, subject)
            .into_iter()
            .filter(|&id| {
                self.on_battlefield(id)
                    && self.current_kinds(id) & 2 != 0
                    && while_counter.is_none_or(|kind| self.counter_count(id, kind) > 0)
            })
            .map(|id| self.object_ref(id))
            .collect();
        self.record_basic_land_types(
            source.object,
            &recipients,
            &[kind],
            while_counter,
            false,
            false,
        );
    }

    pub(super) fn grant_all_basic_land_types_until_cleanup(&mut self, item: &SpellView) {
        let Some(source) = item.source else { return };
        let recipients: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, object)| {
                let id = id as CardId;
                (object.zone == Zone::Battlefield
                    && object.controller == item.controller
                    && self.current_kinds(id) & 2 != 0)
                    .then(|| self.object_ref(id))
            })
            .collect();
        self.record_basic_land_types(
            source.object,
            &recipients,
            &crate::cards::BasicLandType::ALL,
            None,
            true,
            false,
        );
    }

    pub(super) fn choose_target_basic_land_type_until_cleanup(
        &mut self,
        kind: crate::cards::BasicLandType,
        replace: bool,
    ) {
        self.apply_target_basic_land_type(kind, replace, true);
    }

    pub(super) fn apply_target_basic_land_type(
        &mut self,
        kind: crate::cards::BasicLandType,
        replace: bool,
        until_cleanup: bool,
    ) {
        let item = &self.state.active_resolution().item;
        let Some(source) = item.source else {
            return;
        };
        let recipients: Vec<_> = self
            .keyword_subjects(item, Subject::Targets)
            .into_iter()
            .filter(|&id| self.on_battlefield(id) && self.current_kinds(id) & 2 != 0)
            .map(|id| self.object_ref(id))
            .collect();
        self.record_basic_land_types(
            source.object,
            &recipients,
            &[kind],
            None,
            until_cleanup,
            replace,
        );
        self.refresh_copy_grant_availability();
    }

    fn record_basic_land_types(
        &mut self,
        source: ObjectRef,
        recipients: &[ObjectRef],
        kinds: &[crate::cards::BasicLandType],
        while_counter: Option<CounterKind>,
        until_cleanup: bool,
        replace: bool,
    ) {
        if recipients.is_empty() {
            return;
        }
        let timestamp = self.next_role_timestamp();
        let effects = &mut self
            .state
            .roles
            .get_or_insert_with(Default::default)
            .basic_land_types;
        for &recipient in recipients {
            effects.extend(kinds.iter().map(|&kind| BasicLandTypesEffectView {
                recipient,
                source,
                kind,
                replace,
                timestamp,
                while_counter,
                until_cleanup,
            }));
        }
    }

    pub(super) fn expire_basic_land_types(&mut self) -> bool {
        self.state.roles.as_mut().is_some_and(|roles| {
            let count = roles.basic_land_types.len();
            roles.basic_land_types.retain(|row| !row.until_cleanup);
            count != roles.basic_land_types.len()
        })
    }

    pub(super) fn expire_temporary_creature_types(&mut self) -> bool {
        self.state.roles.as_mut().is_some_and(|roles| {
            let count = roles.creature_types.len();
            roles.creature_types.retain(|row| !row.until_cleanup);
            count != roles.creature_types.len()
        })
    }

    pub(super) fn change_creature_types_until_end_turn(
        &mut self,
        item: &SpellView,
        subject: Subject,
        types: &'static [&'static str],
        additional: bool,
    ) {
        let Some(source) = item.source else {
            return;
        };
        assert!(types.iter().all(|t| crate::cards::is_creature_type(t)));
        let recipients: Vec<_> = self
            .keyword_subjects(item, subject)
            .into_iter()
            .filter(|&id| self.on_battlefield(id) && self.is_creature(id))
            .map(|id| self.object_ref(id))
            .collect();
        if recipients.is_empty() {
            return;
        }
        let timestamp = self.next_role_timestamp();
        let roles = self.state.roles.get_or_insert_with(Default::default);
        for recipient in recipients {
            roles.creature_types.push(CreatureTypesEffectView {
                recipient,
                source: source.object,
                types,
                additional,
                until_cleanup: true,
                timestamp,
            });
        }
    }

    pub(super) fn set_creature_types(
        &mut self,
        item: &SpellView,
        subject: Subject,
        types: &'static [&'static str],
    ) {
        let Some(source) = item.source else {
            return;
        };
        assert!(
            types
                .iter()
                .all(|subtype| crate::cards::is_creature_type(subtype)),
            "typed creature type replacement"
        );
        let recipients: Vec<_> = self
            .keyword_subjects(item, subject)
            .into_iter()
            .filter(|&id| self.on_battlefield(id) && self.is_creature(id))
            .collect();
        if recipients.is_empty() {
            return;
        }
        let timestamp = self.next_role_timestamp();
        for id in recipients {
            let recipient = self.object_ref(id);
            let state = self.state.roles.get_or_insert_with(Default::default);
            // A replacement supersedes older replacements for this recipient.
            state
                .creature_types
                .retain(|row| row.recipient != recipient);
            state.creature_types.push(CreatureTypesEffectView {
                recipient,
                source: source.object,
                types,
                additional: false,
                until_cleanup: false,
                timestamp,
            });
        }
    }
    pub(super) fn forget_creature_types(&mut self, recipient: ObjectRef) {
        if let Some(state) = &mut self.state.roles {
            state
                .creature_types
                .retain(|row| row.recipient != recipient);
            state
                .basic_land_types
                .retain(|row| row.recipient != recipient);
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn entry_choice_subtypes(m: &entries::EntryMove) -> GrantedSubtypes {
        Self::entry_subtypes(m, true)
    }

    /// CR 614.12: only return effects that apply as the permanent enters are present.
    pub(super) fn entry_replacement_subtypes(m: &entries::EntryMove) -> GrantedSubtypes {
        Self::entry_subtypes(m, false)
    }

    fn entry_subtypes(m: &entries::EntryMove, include_return_effect: bool) -> GrantedSubtypes {
        if m.returned_aura.is_some() {
            return GrantedSubtypes::aura_only();
        }
        if m.food_return.is_some() {
            return GrantedSubtypes::food_only();
        }
        if m.as_entry_treasure_source().is_some() {
            return GrantedSubtypes::treasure_only();
        }
        let mut result = GrantedSubtypes::default();
        result.apply_copy_subtypes(m.before.copy_recipe);
        if m.before
            .copy_recipe
            .is_some_and(CopyRecipe::has_copied_changeling)
            && m.entry_kinds() & CREATURE_OR_KINDRED != 0
        {
            result.set_flag(ALL_CREATURE_TYPES, true);
        }
        if let Some(additive) = chosen_basic_land_type_additive(m.before.card)
            && let Some(EntryChoiceValue::BasicLandType(kind)) = m.choice
            && m.entry_kinds() & 2 != 0
        {
            if additive {
                result.added_basic_lands |= 1 << kind.index();
            } else {
                result.basic_land = Some(kind);
                result.added_cave = false;
                result.added_vehicle = false;
            }
        }
        if m.before.card.static_ability_groups().iter().any(|g| {
            g.fragments
                .iter()
                .any(|f| matches!(f, crate::cards::StaticAbilityFragment::ChosenCreatureType))
        }) && let Some(EntryChoiceValue::CreatureType(typ)) = m.choice
        {
            result.chosen = Some(typ);
        }
        if m.ghost_vacuum_after.is_some() && m.before.kinds & CREATURE_OR_KINDRED != 0 {
            result.insert("Spirit");
        }
        if m.as_entry_skeleton_source().is_some() && m.before.kinds & CREATURE_OR_KINDRED != 0 {
            result.insert("Skeleton");
        }
        if (include_return_effect || m.entry_characteristic_addition().is_some())
            && m.entry_kinds() & CREATURE_OR_KINDRED != 0
            && let Some((types, _)) = m
                .return_modification
                .and_then(|(kind, _)| return_links::modification(kind))
        {
            result.add_creature_types(types);
        }
        if m.entry_kinds() & CREATURE_OR_KINDRED != 0 {
            result.add_creature_types(m.cast_added_creature_types);
        }
        if m.artifact_return || m.enchantment_return {
            result.card_types = Some(m.entry_kinds());
        }
        result
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn grant_amass_subtype(
        &mut self,
        source: ObjectRef,
        recipient: ObjectRef,
        subtype: &'static [&'static str; 1],
    ) {
        if self.object_ref(recipient.card) != recipient || !self.on_battlefield(recipient.card) {
            return;
        }
        if !self.has_subtype(recipient.card, subtype[0]) {
            let timestamp = self.next_role_timestamp();
            self.state
                .roles
                .get_or_insert_with(Default::default)
                .creature_types
                .push(CreatureTypesEffectView {
                    recipient,
                    source,
                    types: subtype,
                    additional: true,
                    until_cleanup: false,
                    timestamp,
                });
        }
    }
}
