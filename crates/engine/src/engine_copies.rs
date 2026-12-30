//! Runtime-created token recipes. Immutable definitions stay shared; copying a copy
//! flattens to its existing recipe, never to a pointer into another game object.
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct CopyRecipe {
    /// Copiable base power and toughness sampled during creation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) sampled_size: Option<SampledTokenSize>,
    /// The complete immutable copiable definition, including fixed token exceptions.
    pub definition: Card,
    /// A merge keeps the original permanent's ability definitions and
    /// independently takes its characteristics from the component on top.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merged_top: Option<Card>,
    /// A subtype-setting copy exception already excluded the original CDA
    /// before the next merge replaced its layer-one characteristics.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(super) lower_subtype_cda_excluded: bool,
    /// A fixed copy base previously excluded the lower card's power and
    /// toughness ability, even after a merge changes that base again.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(super) lower_stat_cda_excluded: bool,
    /// Immutable activation donors. The referenced row belongs to this game.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) merge_activations: Option<std::num::NonZeroU32>,
    pub exceptions: CopyExceptions,
    /// Index of the immutable trigger templates installed by the creation effect.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub copied_trigger_group: Option<std::num::NonZeroU32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overrides: Option<CopyOverrides>,
    /// Copiable starting loyalty, independent of the original's current counters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub starting_loyalty: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) color_override: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) replacement_subtype: Option<crate::cards::CreatureType>,
    // Physical token face structure is independent of the active copiable
    // definition (CR707.8a). Ordinary recipes derive it from their definition.
    #[serde(skip)]
    pub(super) faces: Option<CopyFaces>,
}
/// Signed sampled base power and toughness. Keep an option niche and use
/// whole words so a second full-width statistic needs no extra heap storage.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SampledTokenSize {
    upper: std::num::NonZeroU64,
    lower: u64,
    negative: bool,
    toughness_bits: [u64; 2],
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SampledTokenSize {
    pub(super) fn new(size: u128) -> Self {
        Self::signed(i128::try_from(size).capacity("token base size exhausted"))
    }
    pub(super) fn signed(size: i128) -> Self {
        let magnitude = size.unsigned_abs();
        Self {
            upper: std::num::NonZeroU64::MIN.saturating_add((magnitude >> 64) as u64),
            lower: magnitude as u64,
            negative: size < 0,
            toughness_bits: Self::encode_toughness(size),
        }
    }
    fn encode_toughness(toughness: i128) -> [u64; 2] {
        let bits = toughness as u128;
        [(bits >> 64) as u64, bits as u64]
    }
    pub(super) fn with_toughness(mut self, toughness: i128) -> Self {
        self.toughness_bits = Self::encode_toughness(toughness);
        self
    }
    pub fn value(self) -> i128 {
        let magnitude = (u128::from(self.upper.get() - 1) << 64) | u128::from(self.lower);
        // signed() stores an i128 magnitude. Wrapping negation also restores
        // i128::MIN, whose unsigned magnitude is one past i128::MAX.
        if self.negative {
            (magnitude as i128).wrapping_neg()
        } else {
            magnitude as i128
        }
    }
    pub(super) fn base(self) -> Stats {
        let [high, low] = self.toughness_bits;
        Stats {
            power: self.value(),
            toughness: ((u128::from(high) << 64) | u128::from(low)) as i128,
        }
    }
}
impl Serialize for SampledTokenSize {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let stats = self.base();
        if stats.power != stats.toughness {
            use serde::ser::SerializeStruct;
            let mut base = serializer.serialize_struct("SampledTokenSize", 2)?;
            base.serialize_field("power", &stats.power)?;
            base.serialize_field("toughness", &stats.toughness)?;
            base.end()
        } else {
            serializer.serialize_i128(stats.power)
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CopyFaces {
    Single,
    Double {
        physical_front: Card,
        front: Card,
        back: Card,
        back_up: bool,
    },
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CopyFaces {
    fn for_definition(definition: Card) -> Self {
        match definition.other_face() {
            Some(_) => Self::Double {
                physical_front: definition.front_face(),
                front: definition.front_face(),
                back: definition
                    .front_face()
                    .other_face()
                    .or_rollback("other face"),
                back_up: definition.face_parent().is_some(),
            },
            None => Self::Single,
        }
    }
    pub(super) fn turned(self) -> Option<(Self, Card)> {
        match self {
            Self::Single => None,
            Self::Double {
                physical_front,
                front,
                back,
                back_up,
            } => Some((
                Self::Double {
                    physical_front,
                    front,
                    back,
                    back_up: !back_up,
                },
                if back_up { front } else { back },
            )),
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CopyRecipe {
    pub(super) fn top(self) -> Card {
        self.merged_top.unwrap_or(self.definition)
    }
    pub(super) fn face_structure(self) -> CopyFaces {
        self.faces
            .unwrap_or_else(|| CopyFaces::for_definition(self.definition))
    }
    pub(super) fn with_faces(mut self, faces: CopyFaces) -> Self {
        self.faces = (faces != CopyFaces::for_definition(self.definition)).then_some(faces);
        self
    }
    pub(super) fn with_copy_effect_faces(self, mut faces: CopyFaces) -> Self {
        if let CopyFaces::Double { front, back, .. } = &mut faces {
            // A copy effect applies to the permanent, including both faces.
            *front = self.definition;
            *back = self.definition;
        }
        self.with_faces(faces)
    }
    pub(super) fn turn_face(&mut self) -> Option<Card> {
        let (faces, definition) = self.face_structure().turned()?;
        self.definition = definition;
        *self = self.with_faces(faces);
        Some(definition)
    }
    /// CR707.9d: a replacement subtype set excludes the copied subtype CDA.
    /// Later copied exceptions and external keyword grants are separate effects.
    pub(super) fn intrinsic_keywords(self) -> Keywords {
        let copied = self.definition.keywords();
        let copied = if self.lower_subtype_cda_excluded
            || self.copy_types().replace
            || self.replacement_subtype.is_some()
        {
            copied.without(Keywords::CHANGELING)
        } else {
            copied
        };
        copied.union(self.exceptions.add_keywords)
    }
    /// Changeling copied as an exception is also a layer-one characteristic.
    pub(super) fn has_copied_changeling(self) -> bool {
        self.intrinsic_keywords().contains(Keywords::CHANGELING)
            || self
                .overrides
                .is_some_and(|overrides| overrides.keywords.contains(Keywords::CHANGELING))
    }
    pub(super) fn kinds(self) -> u16 {
        let mut kinds = self.top().kind_mask() | self.exceptions.add_card_types;
        if self.exceptions.artifact {
            kinds |= 16;
        }
        if self.exceptions.golem {
            kinds |= 17;
        }
        if self.exceptions.fractal {
            kinds |= 1;
        }
        self.overrides
            .and_then(|value| value.kinds)
            .unwrap_or(kinds)
    }
    /// CR111.5: an instant/sorcery copy cannot be created as a token.
    /// Use the selected copiable definition, including its type exceptions.
    pub(super) fn can_create_token(self) -> bool {
        self.kinds() & (4 | 8) == 0
    }
    pub(super) fn copy_types(self) -> CopyTypes {
        self.overrides
            .and_then(|value| value.types)
            .unwrap_or(CopyTypes {
                nightmare: self.exceptions.nightmare,
                golem: self.exceptions.golem,
                fractal: self.exceptions.fractal,
                zombie: self.exceptions.embalm || self.exceptions.add_zombie_subtype,
                ..CopyTypes::default()
            })
    }
    /// CR 205.1a and 707.9d: replacing creature types preserves the permanent’s
    /// other subtype classes and removes earlier creature-type CDAs and exceptions.
    pub(super) fn with_creature_form(
        mut self,
        subtype: &'static str,
        colors: u8,
        base: (i16, i16),
    ) -> Self {
        let previous = self.copy_types();
        let overrides = self.overrides.get_or_insert(CopyOverrides::NONE);
        overrides.types = Some(CopyTypes {
            replace: previous.replace,
            ..CopyTypes::default()
        });
        overrides.keywords = overrides.keywords.without(Keywords::CHANGELING);
        self.exceptions.add_keywords = self.exceptions.add_keywords.without(Keywords::CHANGELING);
        self.clear_added_creature_types();
        self.replacement_subtype = Some(
            crate::cards::CreatureType::from_name(subtype)
                .or_rollback("valid copy creature subtype"),
        );
        self.color_override = Some(colors);
        self.exceptions.add_colors = 0;
        self.with_exceptions(CopyExceptions {
            base: Some(base),
            ..CopyExceptions::NONE
        })
    }

    pub(super) fn black_zombie_from_card(definition: Card) -> Self {
        Self::new(definition.front_face()).with_creature_form(
            "Zombie",
            1 << crate::cards::ChoiceColor::Black.index(),
            (4, 4),
        )
    }

    pub(super) fn clear_added_creature_types(&mut self) {
        self.exceptions.add_construct_subtype = false;
        self.exceptions.add_coward_subtype = false;
        self.exceptions.add_hero_subtype = false;
        self.exceptions.add_soldier_subtype = false;
        self.exceptions.add_spirit_subtype = false;
        self.exceptions.spider_human_hero = false;
        self.exceptions.shapeshifter_rogue = false;
        self.exceptions.bird = false;
        self.exceptions.reflection = false;
        self.exceptions.balloon = false;
    }
    /// A later copy exception is applied after the already flattened blueprint.
    /// Keep ordinary preexisting recipes in their original representation.
    pub(super) fn with_exceptions(mut self, exceptions: CopyExceptions) -> Self {
        if exceptions.remove_legendary || exceptions.add_legendary {
            self.overrides.get_or_insert(CopyOverrides::NONE).legendary =
                Some(exceptions.add_legendary);
        }
        if let Some(overrides) = &mut self.overrides {
            if let Some(kinds) = &mut overrides.kinds {
                *kinds |= exceptions.add_card_types;
                if exceptions.artifact {
                    *kinds |= 16;
                }
                if exceptions.golem {
                    *kinds |= 17;
                }
                if exceptions.fractal {
                    *kinds |= 1;
                }
            }
            if let Some(types) = &mut overrides.types {
                types.nightmare |= exceptions.nightmare;
                types.golem |= exceptions.golem;
                types.fractal |= exceptions.fractal;
                types.zombie |= exceptions.embalm || exceptions.add_zombie_subtype;
            }
        }
        if exceptions.base.is_some() {
            self.sampled_size = None;
        }
        if exceptions.embalm {
            self.color_override = None;
            self.exceptions.add_colors = 0;
        }
        self.exceptions = self.exceptions.union(exceptions);
        if self.exceptions.shapeshifter_rogue && self.kinds() & 1 == 0 {
            // The copy does not retain the animation that made its original eligible.
            self.exceptions.shapeshifter_rogue = false;
        }
        self
    }
    pub(super) fn with_sampled_size(mut self, size: SampledTokenSize) -> Self {
        self.sampled_size = Some(size);
        self.exceptions.base = None;
        self
    }
    pub(super) fn copiable_colors(self) -> u8 {
        self.copiable_colors_with_printed(self.definition.colors())
    }
    pub(super) fn copiable_colors_with_printed(self, printed: u8) -> u8 {
        let printed = self.merged_top.map_or(printed, Card::colors);
        let base = self
            .color_override
            .unwrap_or(if self.exceptions.embalm { 1 } else { printed });
        base | self.exceptions.add_colors
    }
    pub(super) fn copiable_base(self) -> Option<Stats> {
        self.sampled_size.map(SampledTokenSize::base).or_else(|| {
            self.exceptions.base.map(|(power, toughness)| Stats {
                power: i128::from(power),
                toughness: i128::from(toughness),
            })
        })
    }
    /// Preserve every nondefault copiable field for an ability's source LKI.
    /// Comparing with the constructor includes future recipe extensions too.
    pub(super) fn needs_source_snapshot(self) -> bool {
        self != Self::new(self.definition)
    }
    pub const fn new(definition: Card) -> Self {
        Self {
            definition,
            merged_top: None,
            lower_subtype_cda_excluded: false,
            lower_stat_cda_excluded: false,
            merge_activations: None,
            sampled_size: None,
            exceptions: CopyExceptions::NONE,
            copied_trigger_group: None,
            overrides: None,
            starting_loyalty: None,
            color_override: None,
            replacement_subtype: None,
            faces: None,
        }
    }

    /// Own mana cost is copiable; no-cost copies never receive a power-up reduction.
    pub(super) fn power_up_mana_reductions(self) -> Vec<ManaCost> {
        if self.exceptions.has_no_mana_cost() {
            return vec![ManaCost {
                colored: [0; 6],
                generic: 0,
            }];
        }
        let (colored, generic) = self.top().cost();
        std::iter::once(ManaCost { colored, generic })
            .chain(self.top().power_up_mana_cost_alternatives().iter().copied())
            .collect()
    }
    pub const fn factory_identity(self) -> &'static str {
        "Copy"
    }
    pub(super) fn token_info(self) -> TokenInfo {
        let card = self.top();
        TokenInfo {
            factory_identity: self.factory_identity(),
            name: self
                .overrides
                .and_then(|v| v.name)
                .unwrap_or_else(|| card.name()),
            subtypes: self.replacement_subtype.map_or_else(
                || {
                    card.info()
                        .type_line
                        .split_once('—')
                        .map_or("", |(_, types)| types.trim())
                },
                crate::cards::CreatureType::name,
            ),
            colors: self.copiable_colors(),
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct CopyRow {
    pub object: ObjectRef,
    pub recipe: CopyRecipe,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) type Rows = Option<SharedVec<CopyRow>>;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn owned_bytes(rows: &Rows) -> usize {
    rows.as_ref().map_or(0, |rows| {
        std::mem::size_of::<Vec<CopyRow>>() + rows.len() * std::mem::size_of::<CopyRow>()
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    fn copy_recipe_index(&self, object: ObjectRef) -> Option<usize> {
        let rows = self.state.copy_recipes.as_ref()?;
        let index = rows
            .binary_search_by_key(&object.card, |row| row.object.card)
            .ok()?;
        (rows[index].object == object).then_some(index)
    }
    pub(super) fn copy_recipe(&self, object: ObjectRef) -> Option<CopyRecipe> {
        ability_evaluation::copy_recipe_row(self, object)
    }
    pub(super) fn set_copy_recipe(&mut self, object: ObjectRef, recipe: CopyRecipe) {
        assert_eq!(self.object_ref(object.card), object);
        self.clear_copy_recipe(object);
        let rows = self.state.copy_recipes.get_or_insert_default();
        rows.try_reserve(1)
            .capacity("copy recipe allocation exhausted");
        let index = rows.partition_point(|row| row.object.card < object.card);
        rows.insert(index, CopyRow { object, recipe });
    }
    pub(super) fn clear_copy_recipe(&mut self, object: ObjectRef) {
        let Some(index) = self.copy_recipe_index(object) else {
            return;
        };
        let rows = self.state.copy_recipes.as_mut().or_rollback("copy recipes");
        rows.remove(index);
        if rows.is_empty() {
            self.state.copy_recipes = None;
        }
    }
    pub(super) fn advance_copy_recipe(&mut self, before: ObjectRef, after: ObjectRef) {
        let Some(index) = self.copy_recipe_index(before) else {
            return;
        };
        assert_eq!(before.card, after.card);
        self.state.copy_recipes.as_mut().or_rollback("copy recipes")[index].object = after;
    }
    pub(super) fn release_unentered_copy(&mut self, object: ObjectRef) {
        self.clear_copy_recipe(object);
        let slot = &mut self.state.objects[object.card as usize];
        assert_eq!(slot.zone, Zone::Outside);
        slot.generation = slot
            .generation
            .checked_add(1)
            .capacity("object generation exhausted");
        self.state.free_tokens.push(object.card);
    }
    pub(super) fn allocate_copy_group_entries(
        &mut self,
        player: Player,
        groups: &[TokenGroupView],
        recipes: &[Option<CopyRecipe>],
    ) -> Vec<entries::EntryMove> {
        self.allocate_copy_group_entries_with_instructions(player, groups, recipes, None)
    }
    fn allocate_copy_group_entries_with_instructions(
        &mut self,
        player: Player,
        groups: &[TokenGroupView],
        recipes: &[Option<CopyRecipe>],
        instructions: Option<&temporary_tokens::TokenInstructions>,
    ) -> Vec<entries::EntryMove> {
        assert_eq!(groups.len(), recipes.len());
        let total = groups
            .iter()
            .try_fold(0u128, |total, g| total.checked_add(g.amount))
            .capacity("token quantity exhausted");
        let amount = usize::try_from(total).capacity("token count representation exhausted");
        let fresh = amount.saturating_sub(self.state.free_tokens.len());
        (self.state.objects.len() as u128)
            .checked_add(fresh as u128)
            .filter(|&end| end <= u128::from(CardId::MAX) + 1)
            .capacity("object slots exhausted");
        self.state
            .objects
            .try_reserve(fresh)
            .capacity("object allocation exhausted");
        let mut moves = Vec::new();
        moves
            .try_reserve_exact(amount)
            .capacity("token batch allocation exhausted");
        for (group, recipe) in groups.iter().zip(recipes) {
            assert!(recipe.is_some() || group.token.is_token());
            for _ in 0..group.amount {
                let (id, generation) = if let Some(slot) = self.replay_frozen_mana_copy_slot() {
                    slot
                } else if let Some(id) = self.state.free_tokens.pop() {
                    let old = &self.state.objects[id as usize];
                    assert!((old.is_token() || old.is_spell_copy()) && old.zone == Zone::Outside);
                    (id, old.generation)
                } else {
                    (
                        CardId::try_from(self.state.objects.len())
                            .capacity("object slots exhausted"),
                        0,
                    )
                };
                self.record_cast_mana_allocation(id, generation);
                let object = Object {
                    card: group.token,
                    copy_kind: if recipe.is_some() {
                        CopyKind::Token
                    } else {
                        CopyKind::None
                    },
                    owner: player,
                    controller: player,
                    zone: Zone::Outside,
                    generation,
                    phased_out_under: None,
                    phased_out_indirectly: false,
                    tapped: false,
                    summoning_sick: false,
                    flashback: false,
                    entered_from_cast_spell: false,
                    entered_kicked: false,
                    cast_marker: None,
                    damage: 0,
                    damaged_this_turn: false,
                    dealt_damage_this_turn: false,
                    dealt_combat_damage_to_creature_this_turn: false,
                    targeted_this_turn_by: 0,
                    exerted_this_turn: false,
                    dealt_damage_this_incarnation: false,
                    dealt_combat_damage_this_incarnation: false,
                    deathtouch_since_sba: false,
                    growth: Stats::default(),
                    gained_keywords: Keywords::NONE,
                    counters: InitialCounters::default(),
                    used_abilities: 0,
                    loyalty_usage: LoyaltyUsage::UNUSED,
                    class_level: 1,
                    attached_to: None,
                    attached_to_player: None,
                };
                if id as usize == self.state.objects.len() {
                    self.state.objects.push(object);
                } else {
                    self.state.objects[id as usize] = object;
                }
                if let Some(recipe) = recipe {
                    let reference = self.object_ref(id);
                    let rows = self.state.copy_recipes.get_or_insert_with(Default::default);
                    rows.try_reserve(1)
                        .capacity("copy recipe allocation exhausted");
                    let index = rows.partition_point(|row| row.object.card < id);
                    rows.insert(
                        index,
                        CopyRow {
                            object: reference,
                            recipe: *recipe,
                        },
                    );
                }
                let mut movement = self.entry_move(id, Zone::Battlefield, group.tapped);
                movement.token_creation = true;
                if let Some(context) = instructions {
                    match context.attack {
                        temporary_tokens::TokenAttack::None => (),
                        temporary_tokens::TokenAttack::DefendingPlayer
                            if self.attacking_return_combat(player) =>
                        {
                            movement.attacking = Some(CombatDefender::Player(player.other()));
                        }
                        temporary_tokens::TokenAttack::DefendingPlayer => (),
                        temporary_tokens::TokenAttack::ChooseDefender => {
                            movement.choose_attacking_defender =
                                self.attacking_return_combat(player);
                        }
                    }
                    if context.keywords != Keywords::NONE {
                        movement.keywords_after = context
                            .item
                            .source
                            .map(|source| (source.object, context.keywords));
                        movement.keywords_after_permanent = context.permanent_keywords;
                    }
                }
                moves.push(movement);
            }
        }
        moves
    }
    pub(super) fn create_copy_groups_inner(
        &mut self,
        player: Player,
        groups: &[TokenGroupView],
        recipes: &[Option<CopyRecipe>],
        temporary: Option<&SpellView>,
    ) -> Vec<ObjectRef> {
        self.create_copy_groups_with_instructions(player, groups, recipes, temporary, None)
    }
    pub(super) fn create_copy_groups_with_instructions(
        &mut self,
        player: Player,
        groups: &[TokenGroupView],
        recipes: &[Option<CopyRecipe>],
        temporary: Option<&SpellView>,
        instructions: Option<&temporary_tokens::TokenInstructions>,
    ) -> Vec<ObjectRef> {
        let moves = self.allocate_copy_group_entries_with_instructions(
            player,
            groups,
            recipes,
            instructions,
        );
        let created = moves
            .iter()
            .map(|m| ObjectRef {
                card: m.before.id,
                generation: m
                    .before
                    .reference
                    .generation
                    .checked_add(1)
                    .capacity("object generation exhausted"),
            })
            .collect();
        if !moves.is_empty() {
            self.track_nightmare_copy_entries(&moves);
            if let Some(context) = instructions {
                self.stage_entries_with_cleanup(
                    moves,
                    &context.item,
                    entries::EntryCleanup::Token {
                        cleanup: context.cleanup,
                        death_trigger: context.death_trigger,
                    },
                );
            } else if let Some(item) = temporary {
                self.stage_temporary_copy_entries(moves, item);
            } else {
                self.stage_entries(moves, None);
            }
        }
        created
    }
}
