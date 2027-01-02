//! Layer three of the continuous effect system (CR 612, 613.1c).
//!
//! The rules definition, its name, its mana symbols and its copy recipe never
//! change. Apply a substitution only when reading a word on the permanent.
//! A new copy reads the original recipe and uses its own substitutions.
use super::*;
use crate::cards::{
    BasicLandType, ChoiceColor, CountFilter, MilledFilter, SearchFilter, StatValue,
};

/// Five three-bit outputs in WUBRG order. All supported text effects expire
/// together, so we can compose each new substitution into the previous map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct WordMap(u16);

impl Default for WordMap {
    fn default() -> Self {
        Self(0b100_011_010_001_000)
    }
}

impl WordMap {
    fn get(self, index: usize) -> usize {
        usize::from((self.0 >> (index * 3)) & 7)
    }

    fn replace(&mut self, from: usize, to: usize) {
        for i in 0..5 {
            if self.get(i) == from {
                let shift = i * 3;
                self.0 = (self.0 & !(7 << shift)) | ((to as u16) << shift);
            }
        }
    }

    fn mask(self, bits: u8) -> u8 {
        if self == Self::default() || bits == 0 {
            return bits;
        }
        let mut result = bits & !31;
        for i in 0..5 {
            if bits & (1 << i) != 0 {
                result |= 1 << self.get(i);
            }
        }
        result
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TextChanges {
    colors: WordMap,
    lands: WordMap,
}

impl Serialize for TextChanges {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut fields = serializer.serialize_struct("TextChanges", 2)?;
        fields.serialize_field("colors", &ChoiceColor::ALL.map(|color| self.color(color)))?;
        fields.serialize_field(
            "lands",
            &BasicLandType::ALL.map(|kind| self.land_type(kind)),
        )?;
        fields.end()
    }
}

impl TextChanges {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    pub fn color(self, word: ChoiceColor) -> ChoiceColor {
        ChoiceColor::ALL[self.colors.get(word.index())]
    }

    pub fn land_type(self, word: BasicLandType) -> BasicLandType {
        BasicLandType::ALL[self.lands.get(word.index())]
    }

    pub(super) fn land_types(self, mask: u8) -> u8 {
        self.lands.mask(mask)
    }

    pub(super) fn colors(self, mask: u8) -> u8 {
        self.colors.mask(mask)
    }

    pub(super) fn changes_lands(self) -> bool {
        self.lands != WordMap::default()
    }

    /// The caller supplies an already typed subtype field, never a card name.
    pub(super) fn subtype(self, subtype: &'static str) -> &'static str {
        if self.changes_lands()
            && let Some(kind) = BasicLandType::ALL.into_iter().find(|k| k.name() == subtype)
        {
            return self.land_type(kind).name();
        }
        subtype
    }

    pub(super) fn sacrifice_filter(self, mut filter: SacrificeFilter) -> SacrificeFilter {
        filter.subtype = filter.subtype.map(|kind| self.subtype(kind));
        filter.additional_subtype = filter.additional_subtype.map(|kind| self.subtype(kind));
        filter.keywords = self.keywords(filter.keywords);
        filter
    }

    /// Bind these words when reading the activated template. Funding, the choice
    /// and payment must all use the same color, even for a borrowed ability.
    /// The cards being exiled keep their actual printed mana symbols.
    pub(super) fn activation_additional_cost(self, mut cost: AdditionalCost) -> AdditionalCost {
        if !self.is_empty() {
            cost.filter = self.sacrifice_filter(cost.filter);
            if let EffectChoiceKind::ExileGraveyardSymbols { color, .. } = &mut cost.kind {
                *color = self.color(*color);
            }
        }
        cost
    }

    pub(super) fn milled_filter(self, filter: MilledFilter) -> MilledFilter {
        match filter {
            MilledFilter::SubtypeOrKindsAtMost {
                subtype,
                kinds,
                maximum,
            } => MilledFilter::SubtypeOrKindsAtMost {
                subtype: self.subtype(subtype),
                kinds,
                maximum,
            },
            MilledFilter::KindsOrSubtype { kinds, subtype } => MilledFilter::KindsOrSubtype {
                kinds,
                subtype: self.subtype(subtype),
            },
            other => other,
        }
    }

    pub(super) fn search_leaf(self, filter: SearchFilter) -> SearchFilter {
        use SearchFilter::*;
        match filter {
            Colors(mask) => Colors(self.colors(mask)),
            ColorsAtMostManaValue { colors, maximum } => ColorsAtMostManaValue {
                colors: self.colors(colors),
                maximum,
            },
            KindsSharingColors { kinds, colors } => KindsSharingColors {
                kinds,
                colors: self.colors(colors),
            },
            Keyword(bits) => Keyword(self.keywords(bits)),
            Subtype(kind) => Subtype(self.subtype(kind)),
            NonSubtype(kind) => NonSubtype(self.subtype(kind)),
            other => other,
        }
    }

    pub(super) fn count_filter(self, mut filter: CountFilter) -> CountFilter {
        filter.subtype = filter.subtype.map(|kind| self.subtype(kind));
        filter
    }

    /// Map single leaves after the expression walker has handled composition.
    /// Slice operands (union filters and lists of types) are mapped as read.
    pub(super) fn stat_leaf(self, value: StatValue) -> StatValue {
        if self.is_empty() {
            return value;
        }
        use StatValue::*;
        match value {
            Devotion(color) => Devotion(self.color(color)),
            AttachedPermanentHasColor(color) => AttachedPermanentHasColor(self.color(color)),
            NoncombatDamageDealtByColorThisTurn(color) => {
                NoncombatDamageDealtByColorThisTurn(self.color(color))
            }
            ControlledCreatureKeywordCount(bits) => {
                ControlledCreatureKeywordCount(self.keywords(bits))
            }
            OtherControlledCreatureKeywordCount(bits) => {
                OtherControlledCreatureKeywordCount(self.keywords(bits))
            }
            ControlsSnowLandSubtype(kind) => ControlsSnowLandSubtype(self.subtype(kind)),
            AttachedPermanentHasSubtype(kind) => AttachedPermanentHasSubtype(self.subtype(kind)),
            OtherAttackingSubtypeCount(kind) => OtherAttackingSubtypeCount(self.subtype(kind)),
            OtherSubtypeEnteredThisTurn(kind) => OtherSubtypeEnteredThisTurn(self.subtype(kind)),
            DeclaredSubtypeAttackersThisTurn(kind) => {
                DeclaredSubtypeAttackersThisTurn(self.subtype(kind))
            }
            ControlledSuspectedSubtype(kind) => ControlledSuspectedSubtype(self.subtype(kind)),
            AttachedToPlayerWithSubtype(kind) => AttachedToPlayerWithSubtype(self.subtype(kind)),
            AttackingSubtype(kind) => AttackingSubtype(self.subtype(kind)),
            AllAttackingSubtype(kind) => AllAttackingSubtype(self.subtype(kind)),
            OwnedGraveyardOrFaceUpExileNameOrSubtype { name, subtype } => {
                OwnedGraveyardOrFaceUpExileNameOrSubtype {
                    name,
                    subtype: self.subtype(subtype),
                }
            }
            HasColor { filter, color } => HasColor {
                filter: self.count_filter(filter),
                color: self.color(color),
            },
            CountWithColors { filter, mask } => CountWithColors {
                filter: self.count_filter(filter),
                mask: self.colors(mask),
            },
            OwnTurnCountAtLeast { filter, minimum } => OwnTurnCountAtLeast {
                filter: self.count_filter(filter),
                minimum,
            },
            NamedCount { filter, name } => NamedCount {
                filter: self.count_filter(filter),
                name,
            },
            DistinctManaValuesWithCounter { filter, counter } => DistinctManaValuesWithCounter {
                filter: self.count_filter(filter),
                counter,
            },
            Count(f) => Count(self.count_filter(f)),
            TappedCount(f) => TappedCount(self.count_filter(f)),
            UntappedCount(f) => UntappedCount(self.count_filter(f)),
            Tokens(f) => Tokens(self.count_filter(f)),
            CountAllKinds(f) => CountAllKinds(self.count_filter(f)),
            GreatestManaValue(f) => GreatestManaValue(self.count_filter(f)),
            TotalManaValue(f) => TotalManaValue(self.count_filter(f)),
            DistinctManaValues(f) => DistinctManaValues(self.count_filter(f)),
            DistinctNames(f) => DistinctNames(self.count_filter(f)),
            Colors(f) => Colors(self.count_filter(f)),
            CardTypes(f) => CardTypes(self.count_filter(f)),
            other => other,
        }
    }

    pub(super) fn addition(
        self,
        mut addition: crate::cards::CharacteristicAddition,
    ) -> crate::cards::CharacteristicAddition {
        addition.colors = self.colors(addition.colors);
        addition
    }

    pub(super) fn token_recipe(self, token: Card) -> Option<CopyRecipe> {
        if self.colors == WordMap::default() {
            return None;
        }
        let original = token.colors();
        let colors = self.colors(original);
        (colors != original).then(|| {
            let mut recipe = CopyRecipe::new(token);
            recipe.color_override = Some(colors);
            recipe
        })
    }

    pub(super) fn keywords(self, original: Keywords) -> Keywords {
        if self.colors == WordMap::default() {
            return original;
        }
        let mut result = original;
        let mut insert = Keywords::NONE;
        for color in ChoiceColor::ALL {
            let replacement = self.color(color);
            if color != replacement {
                let protection = Keywords::protection_from_color(color);
                let hexproof = Keywords::hexproof_from_color(color);
                if original.contains(protection) {
                    insert = insert.union(Keywords::protection_from_color(replacement));
                }
                if original.contains(hexproof) {
                    insert = insert.union(Keywords::hexproof_from_color(replacement));
                }
                result = result.without(protection.union(hexproof));
            }
        }
        result.union(insert)
    }
}

/// The domain does not depend on whether any word will actually change.
/// In particular this choice cannot be used to probe face-down objects.
pub(super) fn visit_substitutions(emit: &mut dyn FnMut(Action) -> bool) -> bool {
    for from in ChoiceColor::ALL {
        for to in ChoiceColor::ALL {
            if from != to && emit(Action::ReplaceColorWord { from, to }) {
                return true;
            }
        }
    }
    for from in BasicLandType::ALL {
        for to in BasicLandType::ALL {
            if from != to && emit(Action::ReplaceLandWord { from, to }) {
                return true;
            }
        }
    }
    false
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn text_at(&self, object: ObjectRef) -> TextChanges {
        self.state
            .objects
            .get(object.card as usize)
            .filter(|current| current.generation == object.generation)
            .map_or_else(TextChanges::default, |current| current.text_changes)
    }

    pub(super) fn apply_text_change(&mut self, action: Action) -> Result<(), Error> {
        let Pending::ResolutionTextChange { recipient, .. } = self.state.pending else {
            return Err(Error::InvalidState("text change choice"));
        };
        if !self.on_battlefield(recipient.card) || self.object_ref(recipient.card) != recipient {
            return Err(Error::InvalidState("text change recipient"));
        }
        let words = &mut self.state.objects[recipient.card as usize].text_changes;
        match action {
            Action::ReplaceColorWord { from, to } if from != to => {
                words.colors.replace(from.index(), to.index());
            }
            Action::ReplaceLandWord { from, to } if from != to => {
                words.lands.replace(from.index(), to.index());
            }
            _ => return Err(Error::InvalidState("text change words")),
        }
        self.refresh_copy_grant_availability();
        Ok(())
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SpellView {
    pub(super) fn words(&self) -> TextChanges {
        self.source
            .map_or_else(TextChanges::default, |source| source.text_changes)
    }

    /// Explicitly described tokens can take additional copiable values
    /// such as a size sampled during resolution. Keyword tokens use their
    /// fixed recipe and copies start from the actual model instead.
    pub(super) fn described_token(&self, token: Card) -> CopyRecipe {
        self.words()
            .token_recipe(token)
            .unwrap_or_else(|| CopyRecipe::new(token))
    }
}
