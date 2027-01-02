/// Choices which affect a booster before construction. They do not trigger
/// on entering the battlefield or drawing the card during a match.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DraftAbility {
    TradeForExtra,
    RevealAndWatchPack,
    WatchNextPlayerPick,
    ExtraThenSkip,
    InspectPack,
}

#[doc(hidden)]
#[path = "ability_layers.rs"]
pub mod ability_layers;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub use ability_layers::{
    AbilityLayer, ActivationReductionAmount, AdditionalTriggerScope, AnimationCreatureTypes,
    AnimationDuration, AnimationSpec, AnimationTypeMode, AttachedCharacteristics,
    CharacteristicAddition, CreatureSubtypeGrant, ManaRecipients, PermanentForm,
    SourceCreatureForm, StaticAbilityFragment, StaticAbilityGroup, UntapRestriction,
};

#[doc(hidden)]
#[cfg(feature = "test-support")]
#[path = "cards_test_counter_providers.rs"]
pub mod test_counter_providers;

#[doc(hidden)]
#[cfg(feature = "test-support")]
#[path = "cards_fixture_rules.rs"]
pub mod fixture_rules;

#[doc(hidden)]
#[path = "card_mana_symbols.rs"]
pub mod mana_symbols;

#[doc(hidden)]
#[path = "card_activation_slots.rs"]
pub mod activation_slots;

use crate::PermanentType;
use crate::capacity::CapacityExt;
use crate::engine::{ObjectRef, Player, SubtypeQuery, Zone};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// An immutable activated template retained as a copiable layer-one exception.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct RetainedCopyActivation {
    pub definition: Card,
    pub ability: u16,
}

/// Immutable additions made as part of a copy effect (CR707.9).
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct CopyExceptions {
    pub sacrifice_abilities: u16,
    /// Copiable beginning-of-end-step sacrifices without a haste grant.
    #[serde(skip_serializing_if = "copy_exception_zero")]
    pub sacrifice_only_abilities: u16,
    /// Copiable intervening-if sacrifice triggers granted with haste.
    pub conditional_sacrifice_abilities: u16,
    /// Copiable static ability reducing only this object's equip costs.
    #[serde(skip_serializing_if = "copy_equip_reduction_zero")]
    pub equip_generic_reduction: u32,
    pub nightmare: bool,
    pub artifact: bool,
    pub golem: bool,
    pub fractal: bool,
    pub base: Option<(i16, i16)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retained_activation: Option<RetainedCopyActivation>,
    /// A repeatable activation added as part of an entry copy, independent of
    /// any linked ability the blueprint previously retained.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub added_activation: Option<(RetainedCopyActivation, u16)>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub embalm: bool,
    /// The copiable values do not include a mana cost.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub without_mana_cost: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub spider_human_hero: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub add_hero_subtype: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub add_coward_subtype: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub add_zombie_subtype: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub add_spirit_subtype: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub add_construct_subtype: bool,
    /// Copiable static abilities that grant +1/+1 for each Construct the bearer controls.
    #[serde(skip_serializing_if = "copy_exception_zero")]
    pub construct_bonuses: u16,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub add_soldier_subtype: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub remove_legendary: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub add_legendary: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub add_snow: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub shapeshifter_rogue: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub bird: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub reflection: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub cave: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub vehicle: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub balloon: bool,
    #[serde(skip_serializing_if = "copy_exception_zero")]
    pub add_card_types: u16,
    #[serde(skip_serializing_if = "copy_color_additions_empty")]
    pub add_colors: u8,
    #[serde(skip_serializing_if = "copy_equip_reduction_zero")]
    pub add_toxic: u32,
    #[serde(skip_serializing_if = "copy_keyword_additions_empty")]
    pub add_keywords: Keywords,
}
/// A layer-one copy between independently selected exact objects. Group absence
/// at resolution is intentional: losing either required group prevents the copy.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InPlaceCopySpec {
    /// None copies the ability source; Some selects this target group.
    pub recipient_group: Option<u16>,
    pub blueprint_group: u16,
    pub overrides: crate::engine::CopyOverrides,
    pub add_kinds: u16,
    pub base: Option<(i16, i16)>,
    pub next_turn: bool,
}
impl Default for CopyExceptions {
    fn default() -> Self {
        Self::NONE
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CopyExceptions {
    pub const NONE: Self = Self {
        sacrifice_abilities: 0,
        sacrifice_only_abilities: 0,
        conditional_sacrifice_abilities: 0,
        equip_generic_reduction: 0,
        nightmare: false,
        artifact: false,
        golem: false,
        fractal: false,
        base: None,
        retained_activation: None,
        added_activation: None,
        embalm: false,
        without_mana_cost: false,
        spider_human_hero: false,
        add_hero_subtype: false,
        add_coward_subtype: false,
        add_zombie_subtype: false,
        add_spirit_subtype: false,
        add_construct_subtype: false,
        construct_bonuses: 0,
        add_soldier_subtype: false,
        remove_legendary: false,
        add_legendary: false,
        add_snow: false,
        shapeshifter_rogue: false,
        bird: false,
        reflection: false,
        cave: false,
        vehicle: false,
        balloon: false,
        add_card_types: 0,
        add_colors: 0,
        add_toxic: 0,
        add_keywords: Keywords::NONE,
    };
    pub const HASTE_AND_SACRIFICE: Self = Self {
        sacrifice_abilities: 1,
        ..Self::NONE
    };
    pub const SACRIFICE_ONLY: Self = Self {
        sacrifice_only_abilities: 1,
        ..Self::NONE
    };
    pub const NIGHTMARE: Self = Self {
        nightmare: true,
        ..Self::NONE
    };
    pub const ARTIFACT: Self = Self {
        artifact: true,
        ..Self::NONE
    };
    pub const GOLEM: Self = Self {
        artifact: true,
        golem: true,
        base: Some((3, 3)),
        ..Self::NONE
    };
    pub const FRACTAL: Self = Self {
        fractal: true,
        base: Some((0, 0)),
        ..Self::NONE
    };
    pub const CAVE: Self = Self {
        cave: true,
        ..Self::NONE
    };
    pub const BALLOON: Self = Self {
        balloon: true,
        base: Some((1, 1)),
        add_card_types: CREATURE_KIND,
        add_colors: 1 << ChoiceColor::Red.index(),
        add_keywords: Keywords::FLYING.union(Keywords::HASTE),
        ..Self::NONE
    };
    pub const SHAPESHIFTER_ROGUE: Self = Self {
        shapeshifter_rogue: true,
        ..Self::NONE
    };
    pub const fn has_no_mana_cost(self) -> bool {
        self.embalm || self.without_mana_cost
    }
    pub fn union(self, other: Self) -> Self {
        Self {
            sacrifice_abilities: self
                .sacrifice_abilities
                .checked_add(other.sacrifice_abilities)
                .capacity("copy sacrifice abilities"),
            sacrifice_only_abilities: self
                .sacrifice_only_abilities
                .checked_add(other.sacrifice_only_abilities)
                .capacity("copy sacrifice-only abilities"),
            conditional_sacrifice_abilities: self
                .conditional_sacrifice_abilities
                .checked_add(other.conditional_sacrifice_abilities)
                .capacity("copy conditional sacrifice abilities"),
            equip_generic_reduction: self
                .equip_generic_reduction
                .saturating_add(other.equip_generic_reduction),
            nightmare: self.nightmare || other.nightmare,
            artifact: self.artifact || other.artifact,
            golem: self.golem || other.golem,
            fractal: self.fractal || other.fractal,
            base: other.base.or(self.base),
            retained_activation: other.retained_activation.or(self.retained_activation),
            added_activation: match (self.added_activation, other.added_activation) {
                (Some((template, n)), Some((addition, count))) => {
                    assert_eq!(template, addition, "one added entry template per recipe");
                    Some((
                        template,
                        n.checked_add(count)
                            .capacity("entry activation copies exhausted"),
                    ))
                }
                (old, new) => old.or(new),
            },
            embalm: self.embalm || other.embalm,
            without_mana_cost: self.without_mana_cost || other.without_mana_cost,
            spider_human_hero: self.spider_human_hero || other.spider_human_hero,
            add_hero_subtype: self.add_hero_subtype || other.add_hero_subtype,
            add_coward_subtype: self.add_coward_subtype || other.add_coward_subtype,
            add_zombie_subtype: self.add_zombie_subtype || other.add_zombie_subtype,
            add_spirit_subtype: self.add_spirit_subtype || other.add_spirit_subtype,
            add_construct_subtype: self.add_construct_subtype || other.add_construct_subtype,
            construct_bonuses: self
                .construct_bonuses
                .checked_add(other.construct_bonuses)
                .capacity("copiable Construct bonuses exhausted"),
            add_soldier_subtype: self.add_soldier_subtype || other.add_soldier_subtype,
            remove_legendary: other.remove_legendary
                || self.remove_legendary && !other.add_legendary,
            add_legendary: other.add_legendary || self.add_legendary && !other.remove_legendary,
            add_snow: self.add_snow || other.add_snow,
            shapeshifter_rogue: self.shapeshifter_rogue || other.shapeshifter_rogue,
            bird: self.bird || other.bird,
            reflection: self.reflection || other.reflection,
            cave: self.cave || other.cave,
            vehicle: self.vehicle || other.vehicle,
            balloon: self.balloon || other.balloon,
            add_card_types: self.add_card_types | other.add_card_types,
            add_colors: self.add_colors | other.add_colors,
            add_toxic: self
                .add_toxic
                .checked_add(other.add_toxic)
                .capacity("copiable toxic value exhausted"),
            add_keywords: self.add_keywords.union(other.add_keywords),
        }
    }
}

fn copy_exception_zero(value: &u16) -> bool {
    *value == 0
}

fn copy_color_additions_empty(value: &u8) -> bool {
    *value == 0
}

fn copy_keyword_additions_empty(value: &Keywords) -> bool {
    *value == Keywords::NONE
}

fn copy_equip_reduction_zero(value: &u32) -> bool {
    *value == 0
}

/// A temporary permission on one graveyard incarnation, independent of its grantor.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum GraveyardCastKind {
    /// Play this exact card normally, including a land, through the deadline.
    Play,
    Cast,
    /// Ordinary paid casting of the exact source card, visible to the permitted player.
    SelfCast,
    /// Cast only this exact physical card's Adventure spell.
    Adventure,
    /// This exact card gains flashback for its printed mana cost until cleanup.
    Flashback,
    /// This exact card gains flashback for {0} until cleanup.
    FlashbackZero,
    /// This exact card gains harmonize with its printed mana cost until cleanup.
    Harmonize,
}

/// Compact catalogue identity. The immutable definitions are shared across all
/// games; no card strings, JSON, or rule objects are cloned into game states.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Card(u16);

/// The game's public day/night designation and the corresponding bound face.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize)]
pub enum DayNight {
    Day,
    Night,
}

/// An ability of the resulting face applied during the transform event.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AsTransformEffect {
    CreateEmblem(Card),
    ChooseOpponent,
    AttachToPlayer,
    /// Copy one creature card linked to the resulting face, keep its printed
    /// name as an exception, then place a counter per linked creature card.
    CopyLinkedCreatureWithFaceName {
        exceptions: CopyExceptions,
        legendary: bool,
        counter: CounterKind,
    },
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RoomDoor {
    Left,
    Right,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl RoomDoor {
    #[doc(hidden)]
    pub const ALL: [Self; 2] = [Self::Left, Self::Right];

    #[doc(hidden)]
    pub const fn index(self) -> usize {
        match self {
            Self::Left => 0,
            Self::Right => 1,
        }
    }
}

/// Which half or halves of a split card are cast (CR 709.3).
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SplitHalf {
    Left,
    Right,
    /// Both halves as one fused spell from the caster's hand.
    Both,
}

/// The two spell definitions of one permanent split card. The root's printed
/// trigger slots and static groups remain stable as its doors change.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoomSpec {
    pub halves: [Card; 2],
    pub triggers: &'static [(u16, RoomDoor)],
    pub static_groups: &'static [(u16, RoomDoor)],
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    Creature(i32, i32),
    Spell(TargetPlan, &'static [Instruction]),
    Modal(&'static [SpellMode]),
    Land,
    Permanent,
    Emblem,
    Dungeon,
    Aura(TargetPlan),
    Unsupported,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpellMode {
    pub text: &'static str,
    pub targets: TargetPlan,
    pub program: &'static [Instruction],
}

impl SpellMode {
    pub const fn untargeted(text: &'static str, program: &'static [Instruction]) -> Self {
        Self {
            text,
            targets: TargetPlan::NONE,
            program,
        }
    }

    /// A zero-mode combination. The selection rule determines whether it is legal.
    pub const fn no_modes(text: &'static str) -> Self {
        Self::untargeted(text, &[])
    }
}

/// A command-zone dungeon room. Its printed triggered ability has the same
/// ordinal in CardRules::triggers. Arrows refer to ordinals in this dungeon.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DungeonRoom {
    pub name: &'static str,
    pub exits: &'static [u16],
}

/// The four complete Gift payloads present in the pinned Standard catalogue.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum GiftKind {
    Card,
    Food,
    Treasure,
    TappedFish,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GiftSpec {
    pub kind: GiftKind,
    pub token: Option<Card>,
    pub promised_targets: TargetPlan,
}

/// A relationship between bindings within or across occurrences of target.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetGroupConstraint {
    SameGraveyard,
    /// Creature cards in graveyards with pairwise distinct rules names.
    DistinctNames,
    /// Each of the targeted cards must have a different mana value.
    DistinctManaValues,
    /// Each distinct target must fit a distinct card-type slot.
    DistinctCardTypeSlots,
    /// Each distinct target must fit a distinct color slot.
    DistinctColorSlots,
    /// Pair shares at least one current card type, not a subtype or supertype.
    SharedCardType,
    /// The second of two mandatory singleton permanent targets must share
    /// a card type with the first. Their base restrictions can differ.
    SharesCardTypeWithGroup(u16),
    /// Pair shares at least one current permanent type.
    SharedPermanentType,
    /// Two cards or permanents in the same zone that share a creature subtype.
    SharedCreatureType,
    /// Controlled by the player chosen in a distinct target group, or by
    /// the controller of the permanent chosen there.
    ControllerOfPlayerGroup(u16),
    /// Graveyard card owned by the player selected in another target group.
    GraveyardOwnerOfPlayerGroup(u16),
    /// Attached to the exact object selected in another target group.
    AttachedToGroup(u16),
    DifferentControllers,
    SameController,
    OtherThanGroup(u16),
    /// An optional occurrence whose targets must differ from every earlier occurrence.
    OptionalOtherThanEarlierGroups,
    /// All fixed-size target groups in this plan share one rule and exclude one another.
    DistinctOccurrences,
    TotalManaValueAtMost(u64),
    /// Signed current power, including negative and characteristic-defined values.
    TotalPowerAtMost(u16),
    /// Bind the sole target group's combined mana-value budget to the packet's X.
    TotalManaValueAtMostX,
}

impl TargetGroupConstraint {
    #[doc(hidden)]
    pub const fn shared_type_mask(self) -> Option<u16> {
        match self {
            Self::SharedCardType => Some(u16::MAX),
            Self::SharedPermanentType => Some(PERMANENT_KINDS),
            _ => None,
        }
    }
}

/// Controller on the battlefield or owner in a graveyard. The last two
/// relations use the player captured by the attack or damage event.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetRelation {
    Any,
    You,
    Opponent,
    /// The player whose turn it is, independent of who controls a copy.
    ActivePlayer,
    DefendingPlayer,
    DamagedPlayer,
}

/// Zero kinds accepts any card in the zone. Otherwise any listed type
/// qualifies, including Battle. Individual predicates can narrow the result.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObjectTarget {
    pub zone: TargetZone,
    pub kinds: u16,
    pub relation: TargetRelation,
    pub other: bool,
    pub nonland: bool,
    pub tapped: bool,
    pub min_mana: u32,
    pub max_mana: u32,
}

impl ObjectTarget {
    pub const ANY: Self = Self {
        zone: TargetZone::Battlefield,
        kinds: 0,
        relation: TargetRelation::Any,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    };
    pub const YOURS: Self = Self {
        relation: TargetRelation::You,
        ..Self::ANY
    };
    pub const OPPONENTS: Self = Self {
        relation: TargetRelation::Opponent,
        ..Self::ANY
    };
    pub const GRAVEYARD: Self = Self {
        zone: TargetZone::Graveyard,
        ..Self::ANY
    };
    pub const YOUR_GRAVEYARD: Self = Self {
        relation: TargetRelation::You,
        ..Self::GRAVEYARD
    };
    pub const OPPOSING_GRAVEYARD: Self = Self {
        relation: TargetRelation::Opponent,
        ..Self::GRAVEYARD
    };
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetRule {
    /// A target different from the exact object that caused the trigger.
    OtherThanEventObject {
        base: &'static TargetRule,
        excluded: Option<crate::engine::ObjectRef>,
    },
    ManaValueExactly {
        base: &'static TargetRule,
        amount: AmountValue,
        value: Option<u64>,
    },
    ManaValueAtMost {
        base: &'static TargetRule,
        amount: AmountValue,
        maximum: Option<u64>,
    },
    /// The target object's mana value must be strictly below the packet's announced X.
    ManaValueLessThanX {
        base: &'static TargetRule,
        x: Option<u32>,
    },
    /// The target object's current signed power must not exceed the packet's X.
    PowerAtMostX {
        base: &'static TargetRule,
        x: Option<u32>,
    },
    /// The target object's current signed toughness must not exceed the packet's X.
    ToughnessAtMostX {
        base: &'static TargetRule,
        x: Option<u32>,
    },
    Grouped {
        base: &'static TargetRule,
        constraint: TargetGroupConstraint,
    },
    None,
    Union(&'static [TargetRule]),
    Filtered {
        base: &'static TargetRule,
        predicate: &'static TargetPredicate,
    },
    /// Linked exact exile cards. Some(None) binds the original printed acquisition.
    LinkedExileCreature {
        ability_origin: Option<Option<u64>>,
    },
    /// A card exiled by the exact linked ability, including noncreatures.
    LinkedExileCard {
        ability_origin: Option<Option<u64>>,
    },
    /// A creature card held by this source's exact exile-until-leaves ability.
    CreatureExiledUntilSourceLeaves,
    /// A physical face-up card in exile with the specified ownership relation.
    FaceUpExiledCard {
        owner: CastRelation,
    },
    /// A face-up exiled card owned by the choosing player with printed flashback.
    OwnedExileWithFlashback,
    /// A public exiled card with the printed warp ability.
    ExileWithWarp,
    GraveCreatureEnteredThisTurn,
    GraveCreatureSourcePower {
        maximum: Option<i128>,
    },
    GraveCreaturePower {
        excluded_subtype: &'static str,
        maximum: Option<i128>,
    },
    Object(ObjectTarget),
    /// A planeswalker the damaged player controls or a Battle that player protects.
    DamagedPlayerPlaneswalkerOrProtectedBattle,
    CreatureOrVehicle(CastRelation),
    Any,
    Spell {
        controller: CastRelation,
        kinds: u16,
        excluded: u16,
    },
    /// A spell on the stack under your control that was never cast.
    YourUncastSpell,
    /// A spell cast outside hand, or a spell copy placed directly on the stack.
    SpellNotCastFromHand,
    /// Shares a name with a face-up card exiled by this linked ability pair.
    SpellNamedByLinkedExile,
    SingleTargetStackObject,
    /// Inherent game rules are triggered abilities even when they have no source.
    Ability {
        controller: CastRelation,
        triggered_only: bool,
    },
    /// An independent stack ability, qualified by its actual source or exact LKI.
    YourAbilityFromSourceKinds {
        kinds: u16,
    },
    /// A legendary spell, using its chosen face and copiable supertypes.
    LegendarySpell,
    /// A spell that is a creature or legendary.
    CreatureOrLegendarySpell,
    SpellTargetsPlayer(CastRelation),
    /// Match the effective spell face and one of its bound player targets.
    SpellOfKindsTargetsPlayer {
        kinds: u16,
        relation: CastRelation,
    },
    SpellTargetsPermanent {
        controller: CastRelation,
        kinds: u16,
    },
    /// A spell or ability targeting the chooser or a live creature they control.
    SpellOrAbilityTargetsYouOrControlledCreature,
    /// Match a spell by a union of kinds and subtypes, with optional exclusions
    /// and a live target binding to a permanent controlled by the chooser.
    SpellTypes {
        kinds: u16,
        subtypes: &'static [&'static str],
        excluded_subtypes: &'static [&'static str],
        targets_controlled_permanent: bool,
    },
    /// A spell with no colors in its effective stack characteristics.
    ColorlessSpell,
    MulticoloredSpell,
    /// Recount all controlled permanents of this subtype at targeting and resolution.
    SpellManaValueAtMostControlledSubtype(&'static str),
    SpellCharacteristics {
        colors: u8,
        min_mana: u64,
        max_mana: u64,
    },
    Player {
        opponent_only: bool,
    },
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl TargetRule {
    /// Group relationships still apply when an outer rule narrows each individual target.
    #[doc(hidden)]
    pub fn group_constraint(self) -> Option<TargetGroupConstraint> {
        let mut rule = self;
        loop {
            match rule {
                Self::Grouped { constraint, .. } => return Some(constraint),
                Self::Filtered { base, .. }
                | Self::OtherThanEventObject { base, .. }
                | Self::ManaValueExactly { base, .. }
                | Self::ManaValueAtMost { base, .. }
                | Self::PowerAtMostX { base, .. }
                | Self::ToughnessAtMostX { base, .. }
                | Self::ManaValueLessThanX { base, .. } => rule = *base,
                _ => return None,
            }
        }
    }

    pub const PLAYER: Self = Self::Player {
        opponent_only: false,
    };
    pub const OPPONENT: Self = Self::Player {
        opponent_only: true,
    };

    pub const SPELL: Self = Self::spell(0);
    pub const YOUR_SPELL: Self = Self::your_spell(0);
    pub const ABILITY: Self = Self::Ability {
        controller: CastRelation::Any,
        triggered_only: false,
    };
    pub const YOUR_ABILITY: Self = Self::Ability {
        controller: CastRelation::You,
        triggered_only: false,
    };

    pub const fn spell(kinds: u16) -> Self {
        Self::Spell {
            kinds,
            excluded: 0,
            controller: CastRelation::Any,
        }
    }
    pub const fn your_spell(kinds: u16) -> Self {
        Self::Spell {
            kinds,
            excluded: 0,
            controller: CastRelation::You,
        }
    }

    pub const PERMANENT: Self = Self::permanent(0, TargetRelation::Any);
    pub const LAND: Self = Self::permanent(LAND_KIND, TargetRelation::Any);
    pub const ARTIFACT: Self = Self::permanent(ARTIFACT_KIND, TargetRelation::Any);
    pub const ENCHANTMENT: Self = Self::permanent(ENCHANTMENT_KIND, TargetRelation::Any);
    pub const PLANESWALKER: Self = Self::permanent(PLANESWALKER_KIND, TargetRelation::Any);
    pub const BATTLE: Self = Self::permanent(BATTLE_KIND, TargetRelation::Any);
    pub const ARTIFACT_OR_CREATURE: Self =
        Self::permanent(CREATURE_KIND | ARTIFACT_KIND, TargetRelation::Any);
    pub const ARTIFACT_OR_ENCHANTMENT: Self =
        Self::permanent(ARTIFACT_KIND | ENCHANTMENT_KIND, TargetRelation::Any);
    pub const CREATURE_OR_PLANESWALKER: Self =
        Self::permanent(CREATURE_KIND | PLANESWALKER_KIND, TargetRelation::Any);
    pub const CREATURE: Self = Self::permanent(CREATURE_KIND, TargetRelation::Any);
    pub const YOUR_CREATURE: Self = Self::your_permanent(CREATURE_KIND);
    pub const OPPOSING_CREATURE: Self = Self::opposing_permanent(CREATURE_KIND);
    pub const DEFENDING_CREATURE: Self =
        Self::permanent(CREATURE_KIND, TargetRelation::DefendingPlayer);
    pub const OTHER_CREATURE: Self = Self::Object(ObjectTarget {
        kinds: CREATURE_KIND,
        other: true,
        ..ObjectTarget::ANY
    });
    pub const OTHER_CREATURE_YOU_CONTROL: Self = Self::Object(ObjectTarget {
        kinds: CREATURE_KIND,
        other: true,
        ..ObjectTarget::YOURS
    });
    pub const NONLAND_PERMANENT: Self = Self::Object(ObjectTarget {
        nonland: true,
        ..ObjectTarget::ANY
    });
    pub const OTHER_NONLAND_PERMANENT_YOU_CONTROL: Self = Self::Object(ObjectTarget {
        other: true,
        nonland: true,
        ..ObjectTarget::YOURS
    });

    pub const fn permanent(kinds: u16, relation: TargetRelation) -> Self {
        Self::Object(ObjectTarget {
            kinds,
            relation,
            ..ObjectTarget::ANY
        })
    }
    pub const fn your_permanent(kinds: u16) -> Self {
        Self::permanent(kinds, TargetRelation::You)
    }
    pub const fn opposing_permanent(kinds: u16) -> Self {
        Self::permanent(kinds, TargetRelation::Opponent)
    }
    pub const fn graveyard(kinds: u16, relation: TargetRelation) -> Self {
        Self::Object(ObjectTarget {
            kinds,
            relation,
            ..ObjectTarget::GRAVEYARD
        })
    }
    pub const fn in_your_graveyard(kinds: u16) -> Self {
        Self::graveyard(kinds, TargetRelation::You)
    }
    pub const SNOW_PERMANENT_IN_YOUR_GRAVEYARD: Self = Self::Filtered {
        base: &Self::in_your_graveyard(PERMANENT_KINDS),
        predicate: &TargetPredicate::Snow,
    };
    pub const fn other_in_your_graveyard(kinds: u16) -> Self {
        Self::Object(ObjectTarget {
            kinds,
            other: true,
            ..ObjectTarget::YOUR_GRAVEYARD
        })
    }
}

/// Color cardinality, independent of which colors are present.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub enum ColorCount {
    Exactly(u8),
    OtherThan(u8),
    AtLeast(u8),
}

/// Choose whether the color condition applies once to the exiled card or to each proposed spell.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExileCastColor {
    ExiledCard(ChoiceColor),
    Spell(ChoiceColor),
    SpellColorCount(ColorCount),
}

/// A numerical roll before applying roll replacements (CR 706).
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DiceRollSpec {
    pub count: std::num::NonZeroU16,
    pub sides: std::num::NonZeroU16,
    pub subtract_hand_size: bool,
}
/// A printed integer that must be positive. The const block rejects zero
/// while compiling the definition, so there is no runtime error path.
#[macro_export]
macro_rules! printed_nonzero {
    ($value:literal) => {
        const {
            match ::std::num::NonZero::new($value) {
                Some(value) => value,
                None => panic!("a printed quantity must be positive"),
            }
        }
    };
}
pub use crate::printed_nonzero;
impl DiceRollSpec {
    pub const D20: Self = Self {
        count: std::num::NonZeroU16::MIN,
        sides: printed_nonzero!(20),
        subtract_hand_size: false,
    };
}

/// A condition on the actual mana spent to activate a resolving ability.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivationManaCondition {
    Treasure,
    Colors(ColorCount),
}

/// A characteristic of a surviving battlefield target checked during resolution.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiveTargetPredicate {
    /// Condition sampled when the instruction runs, after targets were rechecked.
    EnchantedOrEnchantment,
    Attacking,
    Blocking,
    /// This exact permanent was declared as an attacker or blocker during this turn.
    AttackedOrBlockedThisTurn,
    PowerAtMost(AmountValue),
    PowerLessThanSourcePower,
    ToughnessAtLeast(i32),
    ToughnessAtMost(AmountValue),
    /// The permanent has at least one of these live card types.
    Kinds(u16),
    /// The permanent is legendary or has at least one of these card types.
    KindsOrLegendary(u16),
    /// This live permanent has a listed card type and the specified subtype.
    KindsWithSubtype {
        kinds: u16,
        subtype: &'static str,
    },
    /// At least one color in the given mask is present.
    Colors(u8),
    /// At least one counter of any kind remains on the permanent.
    HasCounters,
    /// An opponent of the resolving spell or ability's controller protects the Battle.
    BattleProtectedByOpponent,
}

impl ColorCount {
    #[doc(hidden)]
    pub fn matches(self, colors: u8) -> bool {
        match self {
            Self::Exactly(count) => colors.count_ones() == u32::from(count),
            Self::OtherThan(count) => colors.count_ones() != u32::from(count),
            Self::AtLeast(count) => colors.count_ones() >= u32::from(count),
        }
    }
}

/// Immutable live constraints; indirection keeps target plans compact in checkpoints.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetPredicate {
    /// Current blocked status persists after the blocker leaves combat.
    Blocked,
    /// A physical card with available Adventure characteristics (CR 715.2a).
    HasAdventure,
    /// The card currently has foretell.
    HasForetell,
    /// Current rules text contains the disturb ability.
    HasDisturb,
    /// The card has a kicker ability, independent of any casting choice.
    HasKicker,
    /// The card has an awaken ability, independent of any casting choice.
    HasAwaken,
    /// A cycling ability, including any typecycling variant.
    HasCycling,
    /// A live activated ability other than a mana ability, regardless of playability.
    HasNonmanaActivatedAbility,
    /// Creature type declared by this exact spell before choosing targets.
    CastChosenCreatureType,
    SourceChosenCreatureType,
    OwnedByController,
    /// Compare the owners of spell and target independently of their controllers.
    SameOwnerAsSource,
    /// Count physical cards in the current controller's graveyard.
    ControllerGraveyardCardsAtLeast(u16),
    /// Compare the target spell or permanent's mana value to the number of
    /// physical cards in its current controller's graveyard.
    ManaValueAtMostControllerGraveyardCards,
    EnteredGraveyardThisTurn,
    /// Match a graveyard card whose current incarnation predates this combat.
    NotPutInGraveyardThisCombat,
    /// The current graveyard incarnation came from the battlefield this turn.
    EnteredGraveyardFromBattlefieldThisTurn,
    /// This exact battlefield incarnation entered during the current turn.
    EnteredBattlefieldThisTurn,
    /// The exact permanent entered under this player's control, even if control changed.
    EnteredUnderYourControlThisTurn,
    Basic,
    Snow,
    Nonsnow,
    CrewedSourceThisTurn,
    SaddledSourceThisTurn,
    ManaValueAtMostLifeGained,
    /// Compare against the exact ability source's live or last-known battlefield power.
    ManaValueLessThanSourcePower,
    ManaValueAtMostSourcePower,
    /// Strict signed comparison against the source's live or last-known power.
    PowerLessThanSourcePower,
    PowerAtMostSourcePower,
    /// Strict signed comparison against the exact source's live or last-known toughness.
    ToughnessLessThanSourceToughness,
    /// Compare against the exact source's live or last-known counter count.
    ManaValueLessThanSourceCounter(CounterKind),
    /// Compare with the exact entering or departing object named by the trigger.
    /// When required, exclude the same physical card even after its zone change.
    ManaValueLessThanEvent {
        other: bool,
    },
    OtherThanSource,
    /// Compare the effective rules name, including interchangeable names.
    WithoutName(&'static str),
    /// Match a present object's effective rules name.
    Name(&'static str),
    /// Share a rules name with the spell face that caused the cast trigger.
    SharesNameWithCastSpell,
    /// Exclude the source's physical card even after it changes zones.
    OtherThanPhysicalSource,
    OtherThanSourceAttachment,
    /// Exclude the exact recipient recorded when the attachment happened.
    OtherThanAttachmentEventRecipient,
    /// May also target a player. Compare against the Aura's current or last attachment.
    OtherThanAuraAttachment,
    OtherThanEventPlayer,
    /// A player dealt actual combat damage by the exact source this turn.
    PlayerCombatDamagedBySource,
    /// The target's current controller received combat damage from at least three Pirates this turn.
    ControllerCombatDamagedByThreePirates,
    Blocking,
    /// The target creature is blocking this exact attacking ability source.
    BlockingSource,
    /// A blocker directly blocking the source, or the attacker directly
    /// blocked by the source, using the source's last battlefield relationship.
    CombatOpponentOfSource,
    /// The source is still blocking this exact attacker.
    BlockedBySource,
    Nontoken,
    Historic,
    /// A live Equipment is attached to this exact battlefield object.
    Equipped,
    /// The target is Equipment attached to the exact source of the ability.
    EquipmentAttachedToSource,
    /// A live Aura, regardless of its controller, is attached to this object.
    Enchanted,
    /// The battlefield permanent has an Aura attached or is itself an enchantment.
    EnchantedOrEnchantment,
    /// This Aura or Equipment is attached to a creature the ability's controller controls.
    AuraOrEquipmentAttachedToControlledCreature,
    AuraAttachedToCreature,
    /// Exclude a target sharing a rules name with another controlled permanent.
    NoOtherControlledSameName {
        tokens_only: bool,
    },
    /// The current creature has a counter, Equipment, or its controller's Aura.
    Modified,
    Attacking,
    /// An attacking creature after blockers are declared that has not been blocked.
    UnblockedAttacker,
    /// This exact permanent was declared as an attacker earlier this turn.
    AttackedThisTurn,
    /// This exact permanent was declared as a blocker earlier this turn.
    BlockedThisTurn,
    /// This exact creature blocked or was blocked by a creature that was a Zombie then.
    BlockedOrWasBlockedByZombieThisTurn,
    /// This exact permanent was the source of a committed activated ability this turn.
    ActivatedThisTurn,
    Nonattacking,
    /// The sole creature currently attacking, irrespective of its defender.
    AttackingAlone,
    AttackingOrBlocking,
    Untapped,
    /// Require a tapped permanent only for its initial spell target selection.
    TappedAsCastTarget,
    FaceDown,
    FaceUp,
    /// The exact battlefield object has the suspected designation.
    Suspected,
    Damaged,
    DealtDamage,
    /// This exact permanent dealt positive damage to the spell or ability controller this turn.
    DealtDamageToControllerThisTurn,
    HasCounter(CounterKind),
    WithoutCounter(CounterKind),
    HasAnyCounter,
    NoCounters,
    PowerAtLeast(i32),
    PowerAtMost(i32),
    PowerAtMostStat(StatValue),
    PowerAtLeastStat(StatValue),
    /// A creature you control tied for the greatest current signed power among your creatures.
    GreatestPowerYouControl,
    ToughnessAtLeast(i32),
    ToughnessAtMost(i32),
    ToughnessAtMostStat(StatValue),
    PowerOrToughnessAtLeast(i32),
    PowerPlusToughnessAtMost(i32),
    UnequalPowerAndToughness,
    Colors(u8),
    WithoutColors(u8),
    ColorCount(ColorCount),
    Keyword(Keywords),
    /// At least one live keyword in this mask.
    AnyKeyword(Keywords),
    WithoutKeyword(Keywords),
    /// The exact battlefield object has a positive effective toxic value.
    HasToxic,
    Kinds(u16),
    WithoutKinds(u16),
    WithoutSubtype(&'static str),
    Token,
    Subtype(&'static str),
    Nonbasic,
    NoAbilities,
    Legendary,
    Nonlegendary,
    Outlaw,
    NonOutlaw,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GraveyardActivationScope {
    OwnedSubtype(&'static str),
    AllLands,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl GraveyardActivationScope {
    #[doc(hidden)]
    pub fn from_fragment(fragment: StaticAbilityFragment) -> Option<Self> {
        match fragment {
            StaticAbilityFragment::BorrowGraveyardActivations(subtype) => {
                Some(Self::OwnedSubtype(subtype))
            }
            StaticAbilityFragment::BorrowAllGraveyardLandActivations => Some(Self::AllLands),
            _ => None,
        }
    }
}

pub const OUTLAW_SUBTYPES: &[&str] = &["Assassin", "Mercenary", "Pirate", "Rogue", "Warlock"];

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetZone {
    Battlefield,
    Graveyard,
}

/// One homogeneous occurrence of "target"; distinct choices, incremental bounds.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TargetSpec {
    pub rule: TargetRule,
    pub min: u16,
    /// usize::MAX denotes any number; only arena/address-space limits apply.
    pub max: usize,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl TargetSpec {
    pub const fn between(min: u16, max: usize, rule: TargetRule) -> Self {
        assert!(min as usize <= max);
        Self { rule, min, max }
    }
    pub const fn exactly(count: u16, rule: TargetRule) -> Self {
        Self::between(count, count as usize, rule)
    }
    pub const fn one(rule: TargetRule) -> Self {
        Self::exactly(1, rule)
    }
    pub const fn up_to(max: usize, rule: TargetRule) -> Self {
        Self::between(0, max, rule)
    }
    pub const NONE: Self = Self {
        rule: TargetRule::None,
        min: 0,
        max: 0,
    };
}

/// Independent occurrences of target. Cross-occurrence relationships are gated.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetPlan {
    Single(TargetSpec),
    /// A mandatory single target selected uniformly at announcement.
    /// Copies inherit the resulting ordinary public binding.
    Random(TargetRule),
    Groups(&'static [TargetSpec]),
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl TargetPlan {
    #[doc(hidden)]
    pub fn reads_source_creature_type(self) -> bool {
        self.visit_target_predicates(|predicate| {
            predicate == TargetPredicate::SourceChosenCreatureType
        })
    }
    #[doc(hidden)]
    pub fn reads_event_mana_value(self) -> bool {
        self.visit_target_predicates(|predicate| {
            matches!(predicate, TargetPredicate::ManaValueLessThanEvent { .. })
        })
    }
    #[doc(hidden)]
    pub fn reads_source_power(self) -> bool {
        self.visit_target_predicates(|predicate| {
            matches!(
                predicate,
                TargetPredicate::ManaValueLessThanSourcePower
                    | TargetPredicate::ManaValueAtMostSourcePower
                    | TargetPredicate::PowerLessThanSourcePower
                    | TargetPredicate::PowerAtMostSourcePower
            )
        })
    }
    #[doc(hidden)]
    pub fn reads_source_toughness(self) -> bool {
        self.visit_target_predicates(|predicate| {
            predicate == TargetPredicate::ToughnessLessThanSourceToughness
        })
    }
    #[doc(hidden)]
    pub fn visit_target_predicates(self, mut visit: impl FnMut(TargetPredicate) -> bool) -> bool {
        fn reads(mut rule: TargetRule, visit: &mut impl FnMut(TargetPredicate) -> bool) -> bool {
            let mut others = Vec::new();
            loop {
                rule = match rule {
                    TargetRule::Filtered { base, predicate } => {
                        if visit(*predicate) {
                            return true;
                        }
                        *base
                    }
                    TargetRule::Grouped { base, .. }
                    | TargetRule::OtherThanEventObject { base, .. }
                    | TargetRule::ManaValueExactly { base, .. }
                    | TargetRule::ManaValueAtMost { base, .. }
                    | TargetRule::PowerAtMostX { base, .. }
                    | TargetRule::ToughnessAtMostX { base, .. }
                    | TargetRule::ManaValueLessThanX { base, .. } => *base,
                    TargetRule::Union([first, rest @ ..]) => {
                        others.extend(rest.iter().rev().copied());
                        *first
                    }
                    _ => match others.pop() {
                        Some(next) => next,
                        None => return false,
                    },
                }
            }
        }
        match self {
            Self::Single(spec) => reads(spec.rule, &mut visit),
            Self::Random(rule) => reads(rule, &mut visit),
            Self::Groups(groups) => groups.iter().any(|spec| reads(spec.rule, &mut visit)),
        }
    }
    pub const NONE: Self = Self::Single(TargetSpec::NONE);
    pub const fn between(min: u16, max: usize, rule: TargetRule) -> Self {
        Self::Single(TargetSpec::between(min, max, rule))
    }
    pub const fn exactly(count: u16, rule: TargetRule) -> Self {
        Self::Single(TargetSpec::exactly(count, rule))
    }
    pub const fn up_to(max: usize, rule: TargetRule) -> Self {
        Self::Single(TargetSpec::up_to(max, rule))
    }
    pub fn group(self, index: u16) -> Option<TargetSpec> {
        match self {
            Self::Single(spec) => (index == 0).then_some(spec),
            Self::Random(rule) => (index == 0).then(|| TargetSpec::one(rule)),
            Self::Groups(groups) => groups.get(usize::from(index)).copied(),
        }
    }
    pub fn single(self) -> Option<TargetSpec> {
        match self {
            Self::Single(spec) => Some(spec),
            Self::Random(rule) => Some(TargetSpec::one(rule)),
            _ => None,
        }
    }
    pub fn has_targets(self) -> bool {
        match self {
            Self::Single(spec) => spec.max > 0,
            Self::Random(_) => true,
            Self::Groups(groups) => groups.iter().any(|spec| spec.max > 0),
        }
    }

    #[doc(hidden)]
    pub fn chosen_x_exact_mana_value(self) -> Option<(TargetSpec, &'static TargetRule)> {
        let spec = self.single()?;
        match spec.rule {
            TargetRule::ManaValueExactly {
                base,
                amount: AmountValue::ChosenX,
                ..
            } => Some((spec, base)),
            _ => None,
        }
    }

    #[doc(hidden)]
    pub fn has_chosen_x_target_value(self) -> bool {
        self.chosen_x_target_ceiling().is_some() || self.chosen_x_exact_mana_value().is_some()
    }

    #[doc(hidden)]
    pub fn bind_chosen_x_target_value(self, x: u32) -> Self {
        if let Some((mut spec, base)) = self.chosen_x_exact_mana_value() {
            spec.rule = TargetRule::ManaValueExactly {
                base,
                amount: AmountValue::ChosenX,
                value: Some(u64::from(x)),
            };
            Self::Single(spec)
        } else {
            self.bind_chosen_x_target_ceiling(x)
        }
    }

    #[doc(hidden)]
    pub fn chosen_x_target_ceiling(self) -> Option<(TargetSpec, &'static TargetRule)> {
        let spec = self.single()?;
        match spec.rule {
            TargetRule::ManaValueAtMost {
                base,
                amount: AmountValue::ChosenX,
                ..
            }
            | TargetRule::PowerAtMostX { base, .. }
            | TargetRule::ToughnessAtMostX { base, .. }
            | TargetRule::ManaValueLessThanX { base, .. } => Some((spec, base)),
            _ => None,
        }
    }

    #[doc(hidden)]
    pub fn bind_chosen_x_target_ceiling(self, value: u32) -> Self {
        let Some((mut spec, base)) = self.chosen_x_target_ceiling() else {
            return self;
        };
        spec.rule = match spec.rule {
            TargetRule::PowerAtMostX { .. } => TargetRule::PowerAtMostX {
                base,
                x: Some(value),
            },
            TargetRule::ToughnessAtMostX { .. } => TargetRule::ToughnessAtMostX {
                base,
                x: Some(value),
            },
            TargetRule::ManaValueLessThanX { .. } => TargetRule::ManaValueLessThanX {
                base,
                x: Some(value),
            },
            _ => TargetRule::ManaValueAtMost {
                base,
                amount: AmountValue::ChosenX,
                maximum: Some(u64::from(value)),
            },
        };
        Self::Single(spec)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerSet {
    /// The immutable owner of the exact source card, independent of controller.
    SourceOwner,
    /// Players this exact source was declared attacking this turn.
    PlayersAttackedBySource,
    /// The enchanted player, using the Aura’s last attachment if it has left the battlefield.
    EnchantedPlayer,
    /// Current or last known controller of the first legal card, spell, or
    /// ability in the selected target group.
    TargetController,
    /// A single targeted player or the controller of the targeted object at
    /// resolution. Keep that player through mana abilities and later choices.
    TargetOrController,
    /// Each player for whom a prior instruction remembered a positive count.
    RememberedControllers,
    /// Players who took positive damage in the recorded damage batch.
    RecordedDamagePlayers,
    CastingPlayer,
    OtherThanCastingPlayer,
    /// Untargeted player frozen when the triggering event occurred.
    EventPlayer,
    /// Current or last-known controller of the exact untargeted event object.
    EventObjectController,
    /// Immutable owner captured in the exact permanent departure event.
    DepartureOwner,
    /// Current or last controller of the spell or ability that caused this trigger.
    RelatedStackController,
    DrawingPlayer,
    Active,
    DamagedPlayer,
    Controller,
    Opponent,
    /// Opponents who control no battlefield permanent matching any clause.
    OpponentsWithoutControlledPermanents(&'static [ControlledPermanentFilter]),
    /// The opponent, only while their poison counter count meets the threshold.
    OpponentPoisonAtLeast(u64),
    Each,
    /// Each player who controls a permanent with any of the specified effective card types.
    ControllingAnyKind(u16),
    /// Each player who currently controls a creature with two or more colors.
    ControllingMulticoloredCreature,
    /// Each qualifying player once, in active-player order.
    ControllingCreaturePowerAtLeast(i32),
    /// Each player tied for the greatest number of currently controlled creatures.
    MostCreatures,
    /// Each player whose own persistent speed is strictly below this threshold.
    SpeedBelow(u8),
    /// Each player with exactly this much life as the instruction resolves.
    LifeEquals(i32),
    Targeted,
}

/// Source qualities used by protection abilities independent of the named subtype masks.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProtectionQuality {
    Artifacts,
    Enchantments,
    Monocolored,
    OpposingCreatures,
    NonHumanCreatures,
    Instants,
    Creatures,
}

/// A color choice excludes colorless (CR105.2).
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ChoiceColor {
    White,
    Blue,
    Black,
    Red,
    Green,
}

/// One printed Phyrexian symbol. The primary color supplies the canonical mana base.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhyrexianSymbol {
    Mono(ChoiceColor),
    Hybrid {
        primary: ChoiceColor,
        secondary: ChoiceColor,
    },
}

impl PhyrexianSymbol {
    #[doc(hidden)]
    pub const fn colors(self) -> (ChoiceColor, Option<ChoiceColor>) {
        match self {
            Self::Mono(color) => (color, None),
            Self::Hybrid { primary, secondary } => (primary, Some(secondary)),
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ChoiceColor {
    pub const ALL: [Self; 5] = [Self::White, Self::Blue, Self::Black, Self::Red, Self::Green];
    #[doc(hidden)]
    pub const fn index(self) -> usize {
        self as usize
    }
}
/// Color masks for costs, effects and filters. Colorless is not a color.
pub mod colors {
    use super::ChoiceColor;

    pub const WHITE: u8 = 1 << ChoiceColor::White.index();
    pub const BLUE: u8 = 1 << ChoiceColor::Blue.index();
    pub const BLACK: u8 = 1 << ChoiceColor::Black.index();
    pub const RED: u8 = 1 << ChoiceColor::Red.index();
    pub const GREEN: u8 = 1 << ChoiceColor::Green.index();
    pub const ALL: u8 = WHITE | BLUE | BLACK | RED | GREEN;
}

/// Validated index into the pinned complete creature-type taxonomy; wire values
/// remain readable names and no owned String is stored in a game branch.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CreatureType(u16);
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CreatureType {
    /// An authored printed name, checked when used in a constant definition.
    pub const fn printed(name: &str) -> Self {
        let name = name.as_bytes();
        let mut index = 0;
        while index < CREATURE_TYPES.len() {
            let candidate = CREATURE_TYPES[index].as_bytes();
            if candidate.len() == name.len() {
                let mut offset = 0;
                while offset < name.len() && candidate[offset] == name[offset] {
                    offset += 1;
                }
                if offset == candidate.len() {
                    assert!(index <= u16::MAX as usize);
                    return Self(index as u16);
                }
            }
            index += 1;
        }
        panic!("unknown printed creature type")
    }

    pub fn from_name(name: &str) -> Option<Self> {
        CREATURE_TYPES
            .binary_search(&name)
            .ok()
            .and_then(|i| u16::try_from(i).ok())
            .map(Self)
    }
    pub fn name(self) -> &'static str {
        CREATURE_TYPES[self.index()]
    }
    #[doc(hidden)]
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Serialize for CreatureType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.name())
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl<'de> Deserialize<'de> for CreatureType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let name = String::deserialize(d)?;
        Self::from_name(&name).ok_or_else(|| serde::de::Error::custom("not a legal creature type"))
    }
}
/// Validated index into the complete planeswalker subtype taxonomy.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PlaneswalkerType(u16);
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl PlaneswalkerType {
    pub fn all() -> impl Iterator<Item = Self> {
        const COUNT: usize = crate::engine::PLANESWALKER_TYPES.len();
        const { assert!(COUNT <= u16::MAX as usize) }
        (0..COUNT as u16).map(Self)
    }
    pub fn from_name(name: &str) -> Option<Self> {
        Self::all().find(|kind| kind.name() == name)
    }
    pub fn name(self) -> &'static str {
        crate::engine::PLANESWALKER_TYPES[usize::from(self.0)]
    }
}
impl Serialize for PlaneswalkerType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.name())
    }
}
impl<'de> Deserialize<'de> for PlaneswalkerType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let name = String::deserialize(deserializer)?;
        Self::from_name(&name).ok_or_else(|| serde::de::Error::custom("not a planeswalker type"))
    }
}
/// A basic land type chosen as an object enters, in WUBRG order.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum BasicLandType {
    Plains,
    Island,
    Swamp,
    Mountain,
    Forest,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl BasicLandType {
    pub const ALL: [Self; 5] = [
        Self::Plains,
        Self::Island,
        Self::Swamp,
        Self::Mountain,
        Self::Forest,
    ];
    #[doc(hidden)]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Plains => "Plains",
            Self::Island => "Island",
            Self::Swamp => "Swamp",
            Self::Mountain => "Mountain",
            Self::Forest => "Forest",
        }
    }
    #[doc(hidden)]
    pub const fn index(self) -> usize {
        self as usize
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EntryChoiceValue {
    /// Zero-based selection from this definition's bounded named entry choices.
    NamedMode(u16),
    Number(u16),
    CardName(crate::CardName),
    CardType(NoncreatureCardType),
    AnyCardType(CardTypeChoice),
    Color(ChoiceColor),
    BasicLandType(BasicLandType),
    CreatureType(CreatureType),
    ManaValueParity(crate::engine::ManaValueParity),
    PlaneswalkerType(PlaneswalkerType),
    Object(crate::engine::ObjectRef),
    Declined,
}

impl EntryChoiceValue {
    #[doc(hidden)]
    pub fn chosen_spell_type_matches(self, kinds: u16, definition: Card) -> bool {
        match self {
            Self::CardType(kind) => kind.spell_mask() & kinds != 0,
            Self::AnyCardType(kind) => kind.matches(kinds, definition),
            _ => false,
        }
    }
}
/// A card type other than creature (CR 205.2a), including types that are never cast.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NoncreatureCardType {
    Artifact,
    Battle,
    Conspiracy,
    Dungeon,
    Enchantment,
    Instant,
    Kindred,
    Land,
    Phenomenon,
    Plane,
    Planeswalker,
    Scheme,
    Sorcery,
    Vanguard,
}

/// A card type chosen independently of a particular battlefield object.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CardTypeChoice {
    Creature,
    Noncreature(NoncreatureCardType),
}

impl CardTypeChoice {
    #[doc(hidden)]
    pub fn all() -> impl Iterator<Item = Self> {
        std::iter::once(Self::Creature)
            .chain(NoncreatureCardType::ALL.into_iter().map(Self::Noncreature))
    }

    #[doc(hidden)]
    pub fn matches(self, kinds: u16, card: Card) -> bool {
        match self {
            Self::Creature => kinds & CREATURE_KIND != 0,
            Self::Noncreature(NoncreatureCardType::Land) => kinds & LAND_KIND != 0,
            Self::Noncreature(NoncreatureCardType::Dungeon) => card.is_dungeon(),
            Self::Noncreature(kind) => kinds & kind.spell_mask() != 0,
        }
    }
}

impl NoncreatureCardType {
    pub const ALL: [Self; 14] = [
        Self::Artifact,
        Self::Battle,
        Self::Conspiracy,
        Self::Dungeon,
        Self::Enchantment,
        Self::Instant,
        Self::Kindred,
        Self::Land,
        Self::Phenomenon,
        Self::Plane,
        Self::Planeswalker,
        Self::Scheme,
        Self::Sorcery,
        Self::Vanguard,
    ];

    #[doc(hidden)]
    pub const fn spell_mask(self) -> u16 {
        match self {
            Self::Artifact => ARTIFACT_KIND,
            Self::Battle => BATTLE_KIND,
            Self::Enchantment => ENCHANTMENT_KIND,
            Self::Instant => 8,
            Self::Kindred => 128,
            Self::Planeswalker => PLANESWALKER_KIND,
            Self::Sorcery => 4,
            Self::Conspiracy
            | Self::Dungeon
            | Self::Land
            | Self::Phenomenon
            | Self::Plane
            | Self::Scheme
            | Self::Vanguard => 0,
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum EntryChoiceKind {
    /// Printed names, in stable source-local order; no text is interpreted.
    NamedModes(&'static [&'static str]),
    NumberRange {
        minimum: u16,
        maximum: u16,
    },
    /// A single public seeded sample made as this object enters, with no player decision.
    RandomNumberRange {
        minimum: u16,
        maximum: u16,
    },
    CardName,
    NonlandCardName,
    NonartifactNonlandCardName,
    NoncreatureNonlandCardName,
    ArtifactCardName,
    CreatureCardName,
    NonbasicCardName,
    NonbasicLandCardName,
    CardNameAfterOpponentHand,
    /// Publicly reveal the opposing hand and choose a nonland name found there.
    NonlandNameFromRevealedOpponentHand,
    NoncreatureCardTypeAfterOpponentHand,
    NonlandNoncreatureCardType,
    AnyCardType,
    ManaValueParity,
    LandCardName,
    Color,
    ColorExcept(ChoiceColor),
    BasicLandType,
    CreatureType,
    CreatureTypes(&'static [&'static str]),
    PlaneswalkerType,
    OtherControlledCreature,
    /// Choose a creature whose copiable values apply to this Aura’s recipient.
    CopyCreatureForAttachment,
    OptionalNonlandPermanent,
    /// As the source enters, optionally return a controlled nonland permanent for one counter.
    ReturnControlledNonlandForCounter(CounterKind),
    /// As this enters, choose one existing controlled permanent and put a counter on it.
    PutCounterOnControlledPermanent {
        kinds: u16,
        counter: CounterKind,
    },
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl EntryChoiceKind {
    #[doc(hidden)]
    pub const fn looks_at_opponent_hand(self) -> bool {
        matches!(
            self,
            Self::CardNameAfterOpponentHand | Self::NoncreatureCardTypeAfterOpponentHand
        )
    }

    #[doc(hidden)]
    pub fn card_type_choices(self) -> impl Iterator<Item = NoncreatureCardType> {
        NoncreatureCardType::ALL
            .into_iter()
            .filter(move |&kind| self.matches(EntryChoiceValue::CardType(kind)))
    }

    #[doc(hidden)]
    pub const fn creature_type_names(self) -> Option<&'static [&'static str]> {
        match self {
            Self::CreatureType => Some(crate::CREATURE_TYPES),
            Self::CreatureTypes(names) => Some(names),
            _ => None,
        }
    }

    #[doc(hidden)]
    pub fn matches(self, value: EntryChoiceValue) -> bool {
        if let Self::NamedModes(names) = self {
            return matches!(value, EntryChoiceValue::NamedMode(index) if usize::from(index) < names.len());
        }
        if let Self::NumberRange { minimum, maximum }
        | Self::RandomNumberRange { minimum, maximum } = self
        {
            return matches!(value, EntryChoiceValue::Number(number) if (minimum..=maximum).contains(&number));
        }
        if let Self::ColorExcept(excluded) = self {
            return matches!(value, EntryChoiceValue::Color(color) if color != excluded);
        }
        if let Self::CreatureTypes(names) = self {
            return matches!(value, EntryChoiceValue::CreatureType(kind) if names.contains(&kind.name()));
        }
        if self == Self::NonlandNoncreatureCardType {
            return matches!(value, EntryChoiceValue::CardType(kind) if kind != NoncreatureCardType::Land);
        }
        if self == Self::ArtifactCardName {
            return matches!(value, EntryChoiceValue::CardName(name) if name.is_artifact());
        }
        if self == Self::CreatureCardName {
            return matches!(value, EntryChoiceValue::CardName(name) if name.is_creature());
        }
        if self == Self::NoncreatureNonlandCardName {
            return matches!(value, EntryChoiceValue::CardName(name) if !name.is_creature() && !name.is_land());
        }
        if self == Self::NonartifactNonlandCardName {
            return matches!(value, EntryChoiceValue::CardName(name) if !name.is_artifact() && !name.is_land());
        }
        if matches!(
            self,
            Self::NonlandCardName | Self::NonlandNameFromRevealedOpponentHand
        ) {
            return matches!(value, EntryChoiceValue::CardName(name) if !name.is_land());
        }
        if self == Self::NonbasicCardName {
            return matches!(value, EntryChoiceValue::CardName(name) if !name.is_basic_land());
        }
        if self == Self::NonbasicLandCardName {
            return matches!(value, EntryChoiceValue::CardName(name) if name.is_land() && !name.is_basic_land());
        }
        if self == Self::LandCardName {
            return matches!(value, EntryChoiceValue::CardName(name) if name.is_land());
        }
        matches!(
            (self, value),
            (
                Self::CardNameAfterOpponentHand | Self::CardName,
                EntryChoiceValue::CardName(_)
            ) | (
                Self::NoncreatureCardTypeAfterOpponentHand,
                EntryChoiceValue::CardType(_)
            ) | (Self::ManaValueParity, EntryChoiceValue::ManaValueParity(_))
                | (Self::AnyCardType, EntryChoiceValue::AnyCardType(_))
                | (Self::Color, EntryChoiceValue::Color(_))
                | (Self::BasicLandType, EntryChoiceValue::BasicLandType(_))
                | (Self::CreatureType, EntryChoiceValue::CreatureType(_))
                | (
                    Self::OtherControlledCreature | Self::CopyCreatureForAttachment,
                    EntryChoiceValue::Object(_)
                )
                | (
                    Self::PutCounterOnControlledPermanent { .. },
                    EntryChoiceValue::Object(_)
                )
                | (
                    Self::OptionalNonlandPermanent | Self::ReturnControlledNonlandForCounter(_),
                    EntryChoiceValue::Object(_) | EntryChoiceValue::Declined
                )
                | (
                    Self::PlaneswalkerType,
                    EntryChoiceValue::PlaneswalkerType(_)
                )
        )
    }
}
/// Layer-seven own-creature bonus using one source's entry choice. The optional
/// counter factor borrows the same sparse counter world as mana planning.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChosenModifier {
    pub kind: EntryChoiceKind,
    pub other: bool,
    pub stats: Stats,
    pub source_counter: Option<CounterKind>,
}
/// Rules attached to produced mana, captured independently of its producer.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManaRestriction {
    /// The spell must actually have devoid, independent of its current color.
    DevoidSpell,
    /// A colorless spell, an activation of a colorless permanent, or a cost including {C}.
    ColorlessSpellOrPermanentActivationOrColorlessCost,
    /// Only the nongeneric portion of any mana payment, including special actions.
    Nongeneric,
    SpellManaValueAtLeast(u64),
    /// Only spells whose selected face has the specified number of colors.
    SpellColorCount(ColorCount),
    /// Colored spell whose selected face has no X symbol in its mana cost.
    ColoredSpellWithoutX,
    /// Cast a spell of this mana value or a spell with X in its actual mana cost.
    SpellManaValueAtLeastOrX(u64),
    /// A creature spell with this mana value or X in its selected face's mana cost.
    CreatureSpellManaValueAtLeastOrX(u64),
    ChosenSubtypeSpellOrActivation,
    /// Any cost except casting a spell from a hand.
    ExceptCastFromHand,
    /// Only the costs of casting a spell from outside its caster's hand.
    CastFromNonhand,
    /// Only spells cast from exile.
    CastFromExile,
    /// Only the costs of casting a legendary spell, using the selected spell face.
    LegendarySpell,
    /// Only the costs of casting a spell with the artifact card type.
    ArtifactSpell,
    /// Only the costs of activating an ability whose source is an artifact.
    ArtifactActivation,
    /// Only artifact spell casts or activated-ability costs; never unrelated payments.
    ArtifactSpellOrActivation,
    /// Cast an artifact spell or activate an ability of an artifact source in any zone.
    ArtifactSpellOrArtifactActivation,
    /// Cast an artifact spell or activate an ability of an artifact permanent.
    ArtifactSpellOrBattlefieldArtifactActivation,
    /// Any cost except casting a spell without the artifact card type.
    ExceptNonArtifactSpells,
    /// Spells or activated abilities of any source with this subtype.
    SubtypeSpellOrActivation(&'static str),
    /// Cast a spell of this subtype or activate an ability of a permanent of this subtype.
    SubtypeSpellOrBattlefieldActivation(&'static str),
    /// A spell, or an activation from the battlefield, with any of these subtypes.
    AnySubtypeSpellOrBattlefieldActivation(&'static [&'static str]),
    InstantSorcery,
    /// Cast an instant, sorcery, or spell with at least one declared kicker cost.
    InstantSorceryOrKickedSpell,
    /// Any part of the cost of a spell cast with at least one kicker cost.
    KickedSpell,
    /// Only an instant, sorcery, or spell cast using its disturb cost.
    InstantSorceryOrDisturb,
    /// Cast an instant or sorcery spell, or activate a Class level bar (CR 716.2c).
    InstantSorceryOrClassLevel,
    ForetellOrInstantSorcery,
    ForetellOrSpellWithForetell,
    /// Only a spell cast from the caster’s own graveyard.
    CastFromOwnGraveyard,
    /// Only the cost of casting a noncreature spell.
    NoncreatureSpell,
    /// Only creature spells, using the face actually cast.
    CreatureSpells,
    /// Only spells with any of these card types on the face actually cast.
    SpellKinds(u16),
    /// Only creature spells of this creature type, using the face actually cast.
    CreatureSpellSubtype(&'static str),
    /// Only spells with at least one of these subtypes on the face actually cast.
    SpellSubtypeAny(&'static [&'static str]),
    /// Only the cost of casting a planeswalker spell.
    PlaneswalkerSpell,
    RoomSpellOrUnlockDoor,
    EnchantmentSpellOrUnlockDoorOrFaceUp,
    Unrestricted,
    SpellSubtype(&'static str),
    ChosenCreatureSpellOrActivation,
    ChosenCreatureSpell,
    /// Only creature spells that are legendary or have the type chosen for the source.
    ChosenTypeOrLegendaryCreatureSpell,
    EquipmentSpellOrEquip,
    CreatureActivation,
    CreatureSpellsOrActivations,
    /// Only abilities of creature permanents on the battlefield.
    BattlefieldCreatureActivation,
    /// Only costs of activating an ability whose source is a land.
    LandActivation,
    /// Only costs of activating abilities, including mana abilities.
    AbilityActivation,
    /// Only the special action of turning a permanent face up.
    TurnFaceUp,
    /// Cast a face-down spell or pay to turn a face-down creature face up.
    FaceDownSpellOrTurnCreatureFaceUp,
    /// Cast a face-down creature spell, turn a manifested creature up for its
    /// mana cost, or turn a creature up for its morph or megamorph cost.
    FaceDownSpellOrManifestOrMorph,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManaSpellBonus {
    None,
    DragonCreatureHaste,
    Uncounterable,
    CopyRedInstantSorcery,
    CopyInstantSorcery,
    /// Each unit spent to cast a creature spell grants that spell one Riot.
    CreatureSpellRiot,
    /// Each unit paid toward a multicolored creature spell adds one entry counter.
    MulticoloredCreaturePlusOneCounter,
    /// A creature spell paid with any of this mana gains haste until end of turn.
    CreatureHaste,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize)]
pub enum ManaRetention {
    #[default]
    Step,
    Combat,
    Turn,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ManaQuality {
    pub restriction: ManaRestriction,
    pub spell_bonus: ManaSpellBonus,
    pub retention: ManaRetention,
}
impl ManaQuality {
    pub const ORDINARY: Self = Self::restricted(ManaRestriction::Unrestricted);
    pub const THROUGH_TURN: Self = Self {
        retention: ManaRetention::Turn,
        ..Self::ORDINARY
    };

    pub const fn restricted(restriction: ManaRestriction) -> Self {
        Self {
            restriction,
            spell_bonus: ManaSpellBonus::None,
            retention: ManaRetention::Step,
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManaUnit {
    Colorless,
    Colored(ChoiceColor),
    /// Choose one color for the entire amount, shared by all recipients.
    AnyColor,
    /// Divide the amount in any combination of the five colors.
    Combination,
    /// Divide the amount in any proportion between these two colors.
    Split(ChoiceColor, ChoiceColor),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ManaUnit {
    /// Preserve the full two-pool range when dividing a large amount.
    #[doc(hidden)]
    pub fn production(self, amount: u128) -> Option<ManaProduction> {
        let single = || u32::try_from(amount).capacity("mana representation exhausted");
        Some(match self {
            Self::Colorless => ManaProduction::colorless(single()),
            Self::Colored(color) => ManaProduction::colored(color, single()),
            Self::AnyColor => ManaProduction::any_color(single()),
            Self::Combination => ManaProduction::Combination {
                mask: colors::ALL,
                amount: u64::try_from(amount).capacity("split mana quantity exhausted"),
            },
            Self::Split(..) if amount == 0 => return None,
            Self::Split(first, second) => ManaProduction::Split(ManaSplit {
                first,
                second,
                total: u64::try_from(amount).capacity("split mana quantity exhausted"),
            }),
        })
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManaProduction {
    Tagged {
        production: &'static ManaProduction,
        quality: &'static ManaQuality,
    },
    /// Produce this amount of the color chosen as the source entered.
    ChosenColor(u32),
    AnyColorChangingSource(u32),
    ColorsAmongControlledPermanents,
    /// One mana of a color among cards in the controller's graveyard.
    GraveyardCardColors,
    /// One mana of a type a controlled land could produce. The optional
    /// alternate amount applies while the ability source has a +1/+1 counter.
    ControlledLandManaTypes {
        gates_only: bool,
        with_plus_one: Option<u16>,
    },
    /// One color the specified player's lands could produce, excluding colorless.
    LandManaColors {
        opponent: bool,
    },
    /// One color a basic land the controller controls could produce.
    BasicLandManaColors,
    /// One color from the controller's commander identity, or no mana.
    CommanderIdentity,
    /// Add one mana of a color among controlled legendary permanents after tapping the source.
    TapLegendaryPermanentColor,
    /// One color among the controller's legendary creatures and planeswalkers after tapping.
    TapLegendaryCreatureOrPlaneswalkerColor,
    /// Tap mana of one of the recipient's colors, usable only while it has a
    /// different activated ability. The ability itself is still granted.
    SourceColorsWithOtherActivation,
    /// Add one mana of any of the mana ability source’s current colors.
    SourceColors,
    ChoiceStat {
        colors: u8,
        amount: &'static StatValue,
    },
    SourcePower {
        color: u8,
    },
    /// Produce one color equal to the mana value of the one additional sacrifice.
    SacrificeManaValue(ChoiceColor),
    /// Divide the source's nonnegative power between two mana colors.
    SourcePowerSplit {
        first: ChoiceColor,
        second: ChoiceColor,
    },
    /// A resolved two-color split can exceed one mana pool component.
    Split(ManaSplit),
    /// All source-power mana has one selected color, never a split.
    TapSourcePowerChoice {
        mask: u8,
    },
    /// Choose one color and add mana equal to the greatest controlled creature power after the tap.
    TapGreatestControlledCreaturePower {
        colors: u8,
    },
    /// Choose one color, testing the power threshold after tapping the source.
    TapChoiceAtCreaturePowerThreshold {
        colors: u8,
        power: i16,
        below: u16,
        at_least: u16,
    },
    /// Produce the higher fixed amount if a controlled creature has the minimum power after the tap.
    TapManaAtCreaturePowerThreshold {
        color: u8,
        power: i16,
        below: u16,
        at_least: u16,
    },
    MonocoloredPermanentColors,
    /// One mana of each color among the cards still exiled by this Craft.
    CraftMaterialColors,
    /// Choose one color of the cards still in this source’s linked exile.
    LinkedExileCardColor,
    /// Choose one color and produce one mana per distinct controlled creature power.
    DistinctCreaturePowers,
    /// Choose one color and add that controller's devotion to the color.
    Devotion,
    /// A resolved one-color choice, with a separate output for each WUBRG color.
    ColorAmounts([u32; 5]),
    Fixed(Mana),
    CountSubtype {
        color: u8,
        subtype: &'static str,
    },
    /// Split an exact amount among allowed mana colors, including repetitions.
    /// The total can exceed the capacity of any single column.
    Combination {
        mask: u8,
        amount: u64,
    },
    /// Add this much mana of each of two different colors.
    DistinctColorPair {
        amount: u32,
    },
    Choice {
        mask: u8,
        amount: u32,
    },
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ManaSplit {
    pub first: ChoiceColor,
    pub second: ChoiceColor,
    pub total: u64,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ManaSplit {
    #[doc(hidden)]
    pub fn bounds(self, available: Mana) -> Option<(u32, u32)> {
        let maximum = self.total.min(u64::from(available[self.first.index()])) as u32;
        let minimum = self
            .total
            .saturating_sub(u64::from(available[self.second.index()]));
        (minimum <= u64::from(maximum)).then_some((minimum as u32, maximum))
    }

    #[doc(hidden)]
    pub fn contains(self, production: Mana) -> bool {
        let first = self.first.index();
        let second = self.second.index();
        first != second
            && u64::from(production[first]) + u64::from(production[second]) == self.total
            && production
                .into_iter()
                .enumerate()
                .all(|(index, amount)| index == first || index == second || amount == 0)
    }

    #[doc(hidden)]
    pub fn production(self, first_amount: u32) -> Mana {
        let mut production = [0; 6];
        production[self.first.index()] = first_amount;
        production[self.second.index()] = u32::try_from(self.total - u64::from(first_amount))
            .capacity("mana representation exhausted");
        production
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ManaProduction {
    #[doc(hidden)]
    pub fn quality(self) -> ManaQuality {
        match self {
            Self::Tagged { quality, .. } => *quality,
            _ => ManaQuality::ORDINARY,
        }
    }

    /// The sixth mana component is available to mana production but not color choices.
    pub const COLORLESS_MASK: u8 = 1 << 5;

    pub const fn colored(color: ChoiceColor, amount: u32) -> Self {
        let mut mana = [0; 6];
        mana[color.index()] = amount;
        Self::Fixed(mana)
    }

    pub const fn colorless(amount: u32) -> Self {
        Self::Fixed([0, 0, 0, 0, 0, amount])
    }

    pub const fn any_color(amount: u32) -> Self {
        Self::Choice {
            mask: colors::ALL,
            amount,
        }
    }
    #[doc(hidden)]
    pub fn base(self) -> Self {
        let mut base = self;
        while let Self::Tagged { production, .. } = base {
            base = *production;
        }
        base
    }
    #[doc(hidden)]
    pub fn split_for_power(first: ChoiceColor, second: ChoiceColor, power: i128) -> Self {
        let total = u64::try_from(power.max(0)).unwrap_or(u64::MAX);
        if total == 0 {
            return Self::Fixed([0; 6]);
        }
        if first == second {
            let mut mana = [0; 6];
            mana[first.index()] = u32::try_from(total).capacity("mana representation exhausted");
            return Self::Fixed(mana);
        }
        Self::Split(ManaSplit {
            first,
            second,
            total,
        })
    }

    #[doc(hidden)]
    pub fn visit(self, mut emit: impl FnMut(Mana) -> bool) -> bool {
        let base = match self.base() {
            Self::AnyColorChangingSource(amount) => Self::any_color(amount),
            other => other,
        };
        match base {
            Self::Tagged { .. } | Self::AnyColorChangingSource(_) => {
                unreachable!("normalized mana recipe")
            }
            Self::ChosenColor(_)
            | Self::ColorsAmongControlledPermanents
            | Self::GraveyardCardColors
            | Self::ControlledLandManaTypes { .. }
            | Self::LandManaColors { .. }
            | Self::BasicLandManaColors
            | Self::CommanderIdentity
            | Self::TapLegendaryPermanentColor
            | Self::TapLegendaryCreatureOrPlaneswalkerColor
            | Self::SourceColorsWithOtherActivation
            | Self::SourceColors
            | Self::ChoiceStat { .. }
            | Self::SourcePower { .. }
            | Self::SacrificeManaValue(_)
            | Self::SourcePowerSplit { .. }
            | Self::TapSourcePowerChoice { .. }
            | Self::TapGreatestControlledCreaturePower { .. }
            | Self::TapManaAtCreaturePowerThreshold { .. }
            | Self::TapChoiceAtCreaturePowerThreshold { .. }
            | Self::Devotion
            | Self::MonocoloredPermanentColors
            | Self::CraftMaterialColors
            | Self::LinkedExileCardColor
            | Self::DistinctCreaturePowers
            | Self::CountSubtype { .. } => {
                panic!("dynamic mana requires a characteristic world")
            }
            Self::Fixed(mana) => emit(mana),
            Self::ColorAmounts(amounts) => {
                // Distinct zero-output colors have the same unobserved result.
                let mut offered_zero = false;
                for (color, amount) in amounts.into_iter().enumerate() {
                    if amount == 0 && std::mem::replace(&mut offered_zero, true) {
                        continue;
                    }
                    let mut mana = [0; 6];
                    mana[color] = amount;
                    if emit(mana) {
                        return true;
                    }
                }
                false
            }
            Self::DistinctColorPair { amount } => {
                if amount == 0 {
                    return emit([0; 6]);
                }
                for first in 0..5 {
                    for second in first + 1..5 {
                        let mut mana = [0; 6];
                        mana[first] = amount;
                        mana[second] = amount;
                        if emit(mana) {
                            return true;
                        }
                    }
                }
                false
            }
            Self::Split(split) => split
                .bounds([u32::MAX; 6])
                .is_some_and(|(min, max)| (min..=max).any(|amount| emit(split.production(amount)))),
            Self::Combination { mask, amount } => {
                let capacity = std::array::from_fn(|i| {
                    if mask & (1 << i) != 0 {
                        amount.min(u64::from(u32::MAX))
                    } else {
                        0
                    }
                });
                visit_mana_splits(capacity, amount, |mana| emit(mana.map(|n| n as u32)))
            }
            Self::Choice { mask, amount } => {
                for index in 0..6 {
                    if mask & (1 << index) != 0 {
                        let mut mana = [0; 6];
                        mana[index] = amount;
                        if emit(mana) {
                            return true;
                        }
                    }
                }
                false
            }
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibraryRemainder {
    /// After the hand pick from the looked group of up to three, put one
    /// remaining card into the graveyard and the last on the bottom.
    OneToGraveyardThenLastToBottom,
    /// Divide up to three looked cards among hand, bottom and face-up playable exile.
    OneToBottomThenExileLastToPlay,
    /// Exile the remaining looked cards face up, each with a counter.
    ExileWithCounter(CounterKind),
    OptionalGraveyard,
    OptionalBottom,
    /// Leave every unselected looked card in its existing position.
    Keep,
    /// Shuffle the entire library after selected entries finish.
    Shuffle,
    Graveyard,
    Hand,
    /// Move only the unselected cards to hand alongside the selected battlefield entries.
    /// A card that cannot enter stays in the library unless an effect moves it elsewhere.
    HandWithBattlefieldEntries,
    BottomAny,
    BottomRandom,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibrarySelectionFilter {
    ResolutionChosenCardType,
    SourceChosenCreatureType,
    Legendary,
    Historic,
    Snow,
    Nonlegendary,
    /// The physical card has a second full face, including a modal double-faced card.
    DoubleFaced,
    HasX,
    HasKicker,
    Any,
    /// Any permanent card, including lands.
    Permanent,
    /// A permanent card without the land type, even if it has another permanent type.
    NonlandPermanent,
    BasicLand,
    ManaValueAtMost(u64),
    ManaValueAtLeast(u64),
    Kinds(u16),
    ExcludingKinds(u16),
    Subtype(&'static str),
    /// Shares at least one effective creature type with the resolving source.
    SharesSourceCreatureType,
    NonSubtype(&'static str),
    Keyword(Keywords),
    ColorCount(ColorCount),
    /// A card's current colors include this color.
    Color(ChoiceColor),
    AnyOf(&'static [LibrarySelectionFilter]),
    AllOf(&'static [LibrarySelectionFilter]),
    CreaturePowerAtMost(i32),
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibrarySelectionCount {
    ControlledColors,
    /// At most one distinct card per enabled type. One card can fill only one slot.
    DistinctCardTypes(u16),
    /// Up to one distinct card per listed creature type. One card can fill only one slot.
    DistinctCreatureTypes(&'static [&'static str]),
    /// One card for each of two groups. Multiple types within a group share its slot.
    OnePerKindGroup([u16; 2]),
    DistinctNoncreatureSpellTypesThisTurn,
    /// Choose up to one card of each effective power in the looked group.
    DistinctPower,
    /// One card for each represented pair of exactly two colors.
    DistinctTwoColorPairs,
    /// Choose at most this many cards within their combined mana-value budget.
    ManaValueBudget {
        maximum_cards: u16,
        maximum_total: u16,
    },
    Fixed(u16),
    /// This spell's declared X, limited to the eligible looked cards.
    ChosenX,
    /// Any number of the eligible cards in the looked group.
    All,
    /// One uniformly random eligible card, without a player selection.
    RandomOne,
    Lessons,
    InstantAndSorcery,
    GainedLife,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LibrarySelectionSpec {
    pub count: LibrarySelectionCount,
    pub filter: LibrarySelectionFilter,
    pub optional: bool,
    pub reveal: bool,
    pub remainder: LibraryRemainder,
}

/// Explicit destinations for cards looked at without changing zones first.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibraryPickDestination {
    ExileCastThisTurn,
    /// Exile face up with ordinary spell and land play permission this turn.
    ExilePlayThisTurn,
    /// Exile face up with a free cast permission, subject to ordinary timing this turn.
    ExileCastFreeThisTurn,
    /// Exile the selected physical card face up and mark the actual exile plotted.
    ExilePlotted,
    /// The selector may look at each remembered face-down card, optionally marked with a counter.
    ExileFaceDownRemember {
        counter: Option<CounterKind>,
    },
    /// The selector can look at and play each exact face-down exile result.
    ExileFaceDownPlay {
        spend_any_mana: bool,
    },
    /// Privately exile the selected card, then authorize paid spells of these
    /// kinds for as long as that exact card remains exiled.
    ExileFaceDownCastByKind(u16),
    /// Privately exile the selection with an exact, paid spell-only permission.
    ExileFaceDownCast {
        spend_any_mana: bool,
    },
    /// A single forced candidate; evaluate the threshold before any entry choices.
    BattlefieldIfManaValueAtMostElseHand(AmountValue),
    /// Reveal one selected card, then offer battlefield entry on the chooser's turn.
    /// If the exact card remains in the library, put it in hand.
    MayEnterBattlefieldOnOwnTurn,
    /// Reveal one selected card and offer entry if its mana value is low enough.
    /// Grant the successful entrant these keywords until end of turn. Put the
    /// selected card into hand if it can still be found and did not enter.
    MayEnterBattlefield {
        maximum_mana_value: u64,
        keywords: Keywords,
    },
    /// Choose one common destination for the selected group at the threshold.
    HandOrBattlefieldAtAmount {
        value: AmountValue,
        minimum: u128,
    },
    BattlefieldTapped,
    BattlefieldTappedAttacking,
    /// The selected permanents receive these counters as they enter.
    BattlefieldWithCounters(&'static [(CounterKind, u64)]),
    /// The selected permanents enter either way. Measure eligibility for counters in the library.
    BattlefieldWithCountersAtMost {
        maximum_mana_value: u64,
        counters: &'static [(CounterKind, u64)],
    },
    Cloak,
    /// Manifest the private selection before placing any optional bottom remainder.
    Manifest,
    LandsTappedRestHand,
    Graveyard,
    Hideaway,
    Exile,
    Hand,
    Battlefield,
    Bottom,
    Top,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibraryLook {
    UntilCount {
        kinds: u16,
        amount: AmountValue,
    },
    UntilNonlandCount(AmountValue),
    Amount(AmountValue),
    Fixed(u16),
    ChosenX,
    UntilKinds(u16),
    /// Include the first matching card in the looked group or the entire library on a miss.
    UntilMatch(LibrarySelectionFilter),
    /// Stop at the first matching card with mana value strictly below the sampled bound.
    UntilMatchBelowManaValue {
        filter: LibrarySelectionFilter,
        bound: AmountValue,
    },
    /// Stop at the first matching card strictly above the sampled mana value.
    UntilMatchAboveManaValue {
        filter: LibrarySelectionFilter,
        bound: AmountValue,
    },
    UntilKindsCount {
        kinds: u16,
        count: u16,
    },
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LibrarySelectionEffect {
    pub spec: LibrarySelectionSpec,
    pub look: LibraryLook,
    pub destination: LibraryPickDestination,
    pub public: bool,
    pub maximum_mana_value: Option<AmountValue>,
}

impl LibrarySelectionEffect {
    /// Look privately and take the selected cards into hand. The selection
    /// spec determines whether the chosen cards must be revealed.
    pub const fn to_hand(look: LibraryLook, spec: LibrarySelectionSpec) -> Self {
        Self {
            spec,
            look,
            destination: LibraryPickDestination::Hand,
            public: false,
            maximum_mana_value: None,
        }
    }

    #[doc(hidden)]
    pub fn sampled_amounts(self) -> impl Iterator<Item = AmountValue> {
        let look = match self.look {
            LibraryLook::Amount(amount)
            | LibraryLook::UntilNonlandCount(amount)
            | LibraryLook::UntilCount { amount, .. }
            | LibraryLook::UntilMatchBelowManaValue { bound: amount, .. }
            | LibraryLook::UntilMatchAboveManaValue { bound: amount, .. } => Some(amount),
            _ => None,
        };
        let destination = match self.destination {
            LibraryPickDestination::BattlefieldIfManaValueAtMostElseHand(amount)
            | LibraryPickDestination::HandOrBattlefieldAtAmount { value: amount, .. } => {
                Some(amount)
            }
            _ => None,
        };
        [look, destination, self.maximum_mana_value]
            .into_iter()
            .flatten()
    }
}

/// Fixed qualities admitted by library-search instructions.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum SearchFilter {
    /// Either statistic of a creature card in the relevant zone can meet the threshold.
    CreaturePowerOrToughnessAtLeast(i32),
    Any,
    Snow,
    HasDisturb,
    HasFlashback,
    /// Room sharing no effective name with any Room controlled by the searcher.
    RoomWithoutSharedName,
    BasicLandWithoutControlledLandType,
    /// An Aura sharing no name with the searcher's controlled Auras.
    AuraWithoutSharedNameAtMost(u64),
    NoAbilities,
    HasManaAbility,
    Colorless,
    InstantOrSorceryNameInOwnGraveyard,
    /// A card sharing a rules name with another creature the searcher controls.
    NameOfOtherControlledCreature,
    /// A creature card whose printed abilities include embalm or eternalize.
    EmbalmOrEternalizeCreature,
    /// Compare the number of colors without restricting the card type.
    ColorCount(ColorCount),
    /// Cards containing at least one requested WUBRG color.
    Colors(u8),
    ColorsAtMostManaValue {
        colors: u8,
        maximum: u64,
    },
    KindsSharingColors {
        kinds: u16,
        colors: u8,
    },
    /// The colors here are observed characteristics, never printed words.
    KindsSharingSourceColors {
        kinds: u16,
        colors: u8,
    },
    /// A reference to the category does not name any individual subtype.
    LandWithBasicLandType,
    Nonland,
    ManaValue {
        minimum: u64,
        maximum: u64,
    },
    KindsManaValue {
        kinds: u16,
        minimum: u64,
        maximum: u64,
    },
    /// A creature with this mana value sharing a type with the paid sacrifice.
    SharesSacrificedCreatureTypeAtManaValue(u64),
    AnyOf(&'static [SearchFilter]),
    AllOf(&'static [SearchFilter]),
    Name(&'static str),
    /// Share at least one rules name with this physical card outside the stack or battlefield.
    NameOfCard(Card),
    NotNamed(&'static str),
    KindsWithName {
        kinds: u16,
        name: &'static str,
    },
    Kinds(u16),
    Keyword(Keywords),
    BasicLand,
    Land,
    Creature,
    /// A creature card with precisely this many colors.
    CreatureColorCount(u8),
    Historic,
    Legendary,
    Nonlegendary,
    Artifact,
    Enchantment,
    Subtype(&'static str),
    NonSubtype(&'static str),
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
/// Shared traversal of immutable card clauses. Engine code supplies live
/// characteristics, while printed checks can use the same evaluator.
#[doc(hidden)]
pub mod predicates {
    pub enum Term<T: 'static> {
        Leaf,
        Require(bool, T),
        Refine(T),
        Any(&'static [T]),
        All(&'static [T]),
    }

    /// Evaluate an authored expression on one object. Frames contain only the
    /// remaining clauses of that expression. Every clause is read at most once,
    /// preserving short-circuit order and checking a base before its refinement.
    pub fn evaluate<T: Copy + 'static>(
        mut term: T,
        children: impl Fn(T) -> Term<T>,
        test: impl Fn(T) -> bool,
    ) -> bool {
        let mut pending = Vec::new();
        loop {
            let mut value = match children(term) {
                Term::Leaf => test(term),
                Term::Require(false, _) => false,
                Term::Require(true, child) => {
                    term = child;
                    continue;
                }
                Term::Refine(base) => {
                    pending.push(Term::Refine(term));
                    term = base;
                    continue;
                }
                Term::Any(terms) => {
                    pending.push(Term::Any(terms));
                    false
                }
                Term::All(terms) => {
                    pending.push(Term::All(terms));
                    true
                }
            };
            loop {
                match pending.pop() {
                    None => return value,
                    Some(Term::Refine(next)) if value => value = test(next),
                    Some(Term::Any([first, rest @ ..])) if !value => {
                        pending.push(Term::Any(rest));
                        term = *first;
                        break;
                    }
                    Some(Term::All([first, rest @ ..])) if value => {
                        pending.push(Term::All(rest));
                        term = *first;
                        break;
                    }
                    _ => (),
                }
            }
        }
    }
}

impl SearchFilter {
    #[doc(hidden)]
    pub fn matches(self, card: Card) -> bool {
        self.matches_with_kinds(card, || card.kind_mask())
    }

    #[doc(hidden)]
    pub fn matches_with_kinds(self, card: Card, kinds: impl Fn() -> u16 + Copy) -> bool {
        predicates::evaluate(
            self,
            |filter| match filter {
                Self::AnyOf(rows) => predicates::Term::Any(rows),
                Self::AllOf(rows) => predicates::Term::All(rows),
                _ => predicates::Term::Leaf,
            },
            |filter| match filter {
                Self::Any => true,
                Self::Snow => card.is_snow(),
                Self::HasDisturb => card.disturb_cost().is_some(),
                Self::HasFlashback => card.flashback_cost().is_some(),
                Self::NoAbilities => !card.has_rules_abilities(),
                Self::HasManaAbility => card.has_printed_mana_ability(),
                Self::Colorless => card.colors() == 0,
                Self::InstantOrSorceryNameInOwnGraveyard | Self::NameOfOtherControlledCreature => {
                    false
                }
                Self::ColorCount(count) => count.matches(card.colors()),
                Self::KindsSharingColors {
                    kinds: allowed,
                    colors,
                }
                | Self::KindsSharingSourceColors {
                    kinds: allowed,
                    colors,
                } => kinds() & allowed != 0 && card.colors() & colors != 0,
                Self::LandWithBasicLandType => {
                    kinds() & LAND_KIND != 0
                        && BasicLandType::ALL
                            .iter()
                            .any(|ty| card.has_subtype(ty.name()))
                }
                Self::Colors(colors) => card.colors() & colors != 0,
                Self::ColorsAtMostManaValue { colors, maximum } => {
                    card.fixed_mana_value() <= maximum && card.colors() & colors != 0
                }
                Self::Nonland => kinds() & LAND_KIND == 0,
                Self::ManaValue { minimum, maximum } => {
                    (minimum..=maximum).contains(&card.fixed_mana_value())
                }
                Self::KindsManaValue {
                    kinds: allowed,
                    minimum,
                    maximum,
                } => {
                    kinds() & allowed != 0 && (minimum..=maximum).contains(&card.fixed_mana_value())
                }
                Self::SharesSacrificedCreatureTypeAtManaValue(_) => false,
                Self::AnyOf(_) | Self::AllOf(_) => unreachable!(),
                Self::Name(name) => crate::card_names::same_name(card.name(), name),
                Self::NameOfCard(source) => {
                    use crate::engine::outside_names;
                    let source_display = [source.name()];
                    let candidate_display = [card.name()];
                    let source_names = outside_names::names(source)
                        .map_or(source_display.as_slice(), |names| names);
                    let candidate_names = outside_names::names(card)
                        .map_or(candidate_display.as_slice(), |names| names);
                    source_names.iter().any(|source| {
                        candidate_names
                            .iter()
                            .any(|candidate| crate::card_names::same_name(source, candidate))
                    })
                }
                Self::NotNamed(name) => crate::engine::outside_names::names(card).map_or_else(
                    || !crate::card_names::same_name(card.name(), name),
                    |names| {
                        !names
                            .iter()
                            .any(|other| crate::card_names::same_name(other, name))
                    },
                ),
                Self::KindsWithName {
                    kinds: allowed,
                    name,
                } => kinds() & allowed != 0 && crate::card_names::same_name(card.name(), name),
                Self::Kinds(allowed) => kinds() & allowed != 0,
                // Card characteristics in the library; flashback is not flash.
                // Dynamic outside-battlefield ability grants remain gated.
                Self::Keyword(keyword) => card.keywords().contains(keyword),
                Self::BasicLandWithoutControlledLandType => card.is_basic_land(),
                Self::RoomWithoutSharedName => card.has_subtype("Room"),
                Self::AuraWithoutSharedNameAtMost(maximum) => {
                    card.has_subtype("Aura") && card.fixed_mana_value() <= maximum
                }
                Self::BasicLand => kinds() & LAND_KIND != 0 && card.is_basic_land(),
                Self::Land => kinds() & LAND_KIND != 0,
                Self::Creature => kinds() & CREATURE_KIND != 0,
                Self::EmbalmOrEternalizeCreature => {
                    kinds() & CREATURE_KIND != 0
                        && card
                            .activations()
                            .iter()
                            .enumerate()
                            .any(|(index, ability)| {
                                ability.is_embalm_or_eternalize()
                                    && !card.activation_is_template(index as u16)
                            })
                }
                Self::CreaturePowerOrToughnessAtLeast(minimum) => {
                    kinds() & CREATURE_KIND != 0
                        && matches!(card.effect(), Effect::Creature(power, toughness)
                    if power.max(toughness) >= minimum)
                }
                Self::CreatureColorCount(count) => {
                    kinds() & CREATURE_KIND != 0 && card.colors().count_ones() == u32::from(count)
                }
                Self::Legendary => card.is_legendary(),
                Self::Nonlegendary => !card.is_legendary(),
                Self::Historic => {
                    historic(kinds(), || card.is_legendary(), |t| card.has_subtype(t))
                }
                Self::Artifact => kinds() & ARTIFACT_KIND != 0,
                Self::Enchantment => kinds() & ENCHANTMENT_KIND != 0,
                Self::Subtype(subtype) => card.has_subtype(subtype),
                Self::NonSubtype(subtype) => !card.has_subtype(subtype),
            },
        )
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SearchDestination {
    /// Reveal the selected cards, then choose one destination for the selection.
    HandOrGraveyard,
    /// Private, unrestricted search: the chosen artifact may enter, otherwise it goes to hand.
    HandOrBattlefieldIfArtifact,
    /// Reveal the selected card. A land with this name under the searcher's control
    /// lets that player choose the battlefield instead of their hand.
    HandOrBattlefieldIfControlledLandNamed(Card),
    BeheldCreatureType,
    /// Face-up exile linked to this exact source incarnation, without an automatic return.
    LinkedExile,
    /// Face-up exile without a linked ability or automatic permission.
    Exile,
    /// Face-up exile, remembering only the exact cards that reached exile.
    ExileAndRemember,
    /// Exile the found cards and allow their controller to cast them free this turn.
    ExileFreeThisTurn,
    /// Exile the found cards face down with private look access for the searcher.
    ExileFaceDown,
    Graveyard,
    /// Shuffle, then put the selected cards on top (last selected uppermost).
    Top,
    Hand,
    Battlefield,
    /// Save the exact entrants for later instructions in this resolution.
    BattlefieldAndRemember,
    BattlefieldThenHand {
        battlefield: u16,
    },
    /// The searcher's opponent chooses this many revealed cards for the graveyard.
    /// The remaining cards enter together.
    BattlefieldAndOpponentChosenGraveyard {
        graveyard: u16,
    },
    /// The searcher's opponent assigns this many revealed cards to the shuffle.
    /// The remaining found cards go to hand after the shuffle.
    OpponentChosenShuffleRestHand {
        shuffle: u16,
    },
    /// The opponent assigns one revealed card to hand. Put the others in the graveyard, then shuffle.
    OpponentChosenHandRestGraveyard,
    /// Privately assign one found card to hand and put the other results in the graveyard.
    ControllerChosenHandRestGraveyard,
    /// The opponent chooses cards to shuffle. The other revealed cards enter together.
    OpponentChosenShuffleRestBattlefield {
        shuffle: u16,
    },
    /// Keep the revealed search results in their current zone for following instructions.
    RememberRevealed,
    BattlefieldIfManaValueAtMostElseHand(u64),
    BattlefieldIfLandElseHand,
    /// An Aura may enter only attached to the effect's exact source.
    BattlefieldAttachedToSource,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct SearchSpec {
    pub filter: SearchFilter,
    pub maximum: u64,
    pub destination: SearchDestination,
    pub tapped: bool,
    pub reveal: bool,
}

impl SearchSpec {
    pub const fn reveal_to_hand(filter: SearchFilter, maximum: u64) -> Self {
        Self {
            filter,
            maximum,
            destination: SearchDestination::Hand,
            tapped: false,
            reveal: true,
        }
    }

    pub const fn to_battlefield(filter: SearchFilter, maximum: u64, tapped: bool) -> Self {
        Self {
            filter,
            maximum,
            destination: SearchDestination::Battlefield,
            tapped,
            reveal: false,
        }
    }
}

/// An immutable disjunction over the selected cost object's live characteristics.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum CostMatch {
    /// Match the object's current name, including copy and face-down effects.
    Name(&'static str),
    Kinds(u16),
    /// Require every listed live card-type bit on one cost object.
    AllKinds(u16),
    /// Any listed current card type, excluding the exact paying source.
    OtherKinds(u16),
    /// A live color, including when the cost object is multicolored.
    Color(ChoiceColor),
    ColorCount(ColorCount),
    WithoutSubtype(&'static str),
    Token,
    TokenWithSubtype(&'static str),
    Subtype(&'static str),
    Legendary,
    Historic,
    Suspected,
    DealtDamageThisTurn,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum CostAction {
    Sacrifice,
    SacrificePermanents(u16),
    Discard,
    ReturnToHand,
    TapPermanents(u16),
    SacrificeRange { minimum: u16 },
    ExileGraveyardRange { minimum: u16 },
    ExileGraveyardCards(u16),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum DelayedTargetEvent {
    DiesOnce,
    /// An exact battlefield incarnation leaves, with no turn deadline.
    LeavesBattlefieldOnce,
    /// One delayed ability, consumed when any exact entrant leaves for the first time.
    FirstRememberedEntrantLeaves,
    /// This exact card returns through its source's until-leaves exile effect.
    LinkedExileReturnUnderController,
    /// Exact watched permanent enters a graveyard under this packet's controller.
    GraveyardUnderControllerOnce,
    CombatDamageToPlayer,
    /// One event per exact dealer, regardless of which recipients it damages.
    CombatDamage,
    /// Combat damage by the exact dealer, until the ability controller's next turn.
    CombatDamageUntilControllerNextTurn,
    /// Each loss this turn, if the subject is attached to a creature you control.
    ControlLostWhileAttached,
    /// Each batch in which this exact permanent actually deals positive damage.
    DealsDamage,
    /// Each positive damage batch to the exact subject, retaining its actual total.
    ReceivesDamage,
    /// This turn, a creature that took actual damage from the watched exact dealer dies.
    CreatureDamagedBySubjectDies,
}

/// Physical fronts and the single combined face for a meld instruction.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct MeldPair {
    pub source: Card,
    pub partner: Card,
    pub combined: Card,
}

/// Conditions printed on a meld ability that checks both permanents during resolution.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum MeldCondition {
    OwnedPair(PermanentType),
    /// Both permanents must be attacking, and their combined face enters tapped and attacking.
    AttackingPair,
}

/// Operations on exact creatures that paid this mount's Saddle cost this turn.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum SaddleRiderEffect {
    ReturnAnyToHand,
    BlinkSourceAndUpToOne,
    CopyNonlegendaryAttacking,
    SacrificeOneForPower,
}

/// Which controlled lands can pay a land-return cost.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LandReturnFilter {
    Any,
    Snow,
    Basic,
}

/// A resolution choice; discard here is a cost, not a forced discard effect.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum EffectChoiceKind {
    /// Choose the non-targeted recipient of the resolving spell's cipher ability.
    Cipher {
        ability: u16,
    },
    /// Give the equipped creature or one controlled creature with this name +X/+X for hand size.
    GrowEquippedOrControlledNamedByHand(&'static str),
    /// Choose an Equipment attached to a controlled creature, then unattach it,
    /// tap its bearer, and grant the bearer these keywords until cleanup.
    UnattachEquipmentTapBearer(Keywords),
    /// Choose one controlled creature and draw equal to its effective toxic total.
    DrawChosenCreatureToxic,
    /// Choose two controlled creatures, or as many as possible.
    PowerDifferenceBoost,
    /// Assign one counter per choice to an eligible permanent, allowing repeat assignments.
    CounterDistribution {
        kind: CounterKind,
        filter: BattlefieldFilter,
    },
    /// The chooser allocates among filters evaluated relative to another player.
    CounterDistributionForPlayer {
        kind: CounterKind,
        player: crate::engine::Player,
        filters: &'static [BattlefieldFilter],
    },
    SaddleRider(SaddleRiderEffect),
    BlinkControlledCreatures,
    /// Select an increasing sequence of distinct mana values among captured discards.
    ReturnDiscardedByManaValue {
        kinds: u16,
        minimum: u16,
        maximum: u16,
    },
    /// Exile any number of matching controlled permanents in one batch and retain its exact results.
    ExileControlledPermanentsRemember,
    /// Retain only physical cards exiled from among permanents the chooser owns and controls.
    ExileOwnedControlledPermanentsRemember,
    /// Return a chosen subset of the controller's graveyard permanents together.
    ReturnDifferentNamedPermanents,
    /// Choose any number of cards in your graveyard with pairwise different mana values.
    ReturnDistinctManaValuesToHand,
    /// Return one card per type, as far as possible, in a single movement.
    /// A card with multiple types can fill only one slot.
    ReturnGraveyardTypesToHand(u16),
    /// Choose one instant or sorcery card in the chooser’s graveyard.
    GrantChosenGraveyardSpellCast,
    /// Copy a chosen subset of matching controlled permanents with different names in one batch.
    CopyDifferentNamedPermanents,
    /// Select any number of qualifying permanents until the exact ability source leaves.
    ExileControlledUntilSourceLeaves {
        excluded_subtype: Option<&'static str>,
    },
    TransformAnyControlledWithSubtypes(&'static [&'static str]),
    CloakFromHand,
    TurnControlledCreatureFaceUp,
    /// Choose how to return the exact resolving source from its owner's graveyard.
    ReturnGraveyardSourceFaceUpOrDown,
    TransformPermanent(TransformationFilter),
    AttemptTransformPermanent(TransformationFilter),
    OrderTransformations(TransformationFilter),
    OrderExiledTypeReplacements,
    HandCreatures {
        maximum: u16,
    },
    /// Optional nontargeting deployment. Hand candidates are private.
    DeployFromHandOrGraveyard {
        filter: SearchFilter,
        counter: CounterKind,
    },
    /// Optional nontargeting deployment with a frozen resolution-time ceiling.
    DeployFromHandOrGraveyardAtMost {
        filter: SearchFilter,
        maximum_mana_value: u64,
        counters: (CounterKind, u64),
    },
    /// An optional exact Aura or Equipment in the trigger controller's hand or graveyard.
    DeployAttachmentToSource,
    /// Count actual moves of another permanent with this effective subtype.
    ReturnToHandCountingOtherSubtype(&'static str),
    /// Count exact chosen permanents that actually move to their owner's hand.
    ReturnToHandCounting,
    ReturnCombatDamageContributor,
    MoveFaceUpExileToGraveyard {
        owner: Player,
    },
    /// Move one opposing card from exile to its owner's graveyard as a cost.
    ProcessExiled,
    MoveExiledAdventureToGraveyard {
        owner: Player,
    },
    /// Choose the top card first. The order remains private to its owner.
    OrderOwnGraveyardTargetsOnTop,
    /// Order the bottom segment privately, choosing its first draw first.
    OrderOwnGraveyardTargetsOnBottom,
    /// Keep the chosen legal targets in the graveyard and return the others to hand.
    ReturnUnchosenGraveyardTargetsToHand {
        group: u16,
    },
    /// Choose an owned exile with this public counter, independently of who exiled it.
    ReturnOwnedCounteredExileToHand(CounterKind),
    KeepSharedCreatureTypes,
    /// The ability controller saves one qualifying creature per controlling player.
    KeepCreaturesByPowerForEachPlayer(i128),
    /// The ability controller saves one creature per player, then the rest are sacrificed.
    KeepOneCreatureForEachPlayerThenSacrifice,
    /// Each choosing player keeps these exact cards in their graveyard; exile the remainder.
    KeepGraveyardCardsThenExileOthers,
    /// Each choosing player chooses a creature for the resolving player to control.
    ChooseCreatureForOpponentToControl,
    /// Each player keeps one permanent with any of these types before sacrificing the rest.
    KeepOneOfKindsThenSacrificeOthers(u16),
    /// Eligible types for each seat, in artifact, creature, enchantment, planeswalker order.
    KeepNonlandTypesThenSacrifice {
        by_controller: bool,
        available: [u16; 2],
    },
    KeepNonlandThenReturnOthers,
    /// Each player saves any number of their creatures within this signed power budget.
    KeepCreaturesWithinTotalPower(i128),
    /// Preserve the affected seats even after a player elects to keep none.
    KeepUpToCreaturesThenSacrificeOthers {
        affected: [bool; 2],
    },
    /// Each player chooses an opposing permanent relative to the resolving controller.
    ExileOpposingPermanentsByEachPlayer(u64),
    /// Choose up to one nonbasic land per controller for a simultaneous destruction.
    DestroyNonbasicLandsForEachPlayer,
    PhaseOutControlledPermanents {
        kinds: u16,
        maximum: u32,
    },
    /// Choose one legal controlled creature for the resolving Equipment source.
    EquipmentRecipient,
    /// Select an eligible controlled creature for this exact graveyard attachment.
    ReturnAttachmentRecipient {
        attachment: ObjectRef,
    },
    /// Choose a controlled creature for one Equipment from the exact reflexive event.
    ReflexiveEquipmentRecipient {
        subtype: &'static str,
    },
    /// Choose a controlled permanent of this subtype for a nontargeted Equipment batch.
    ControlledAttachmentRecipient(&'static str),
    /// Choose one exact remembered entrant for a single controlled Equipment.
    RememberedEquipmentRecipient,
    /// Choose one actual entrant that this event's Aura can legally enchant.
    EnteringAuraRecipient {
        aura: ObjectRef,
    },
    /// Choose up to one Equipment currently attached to the announced recipient.
    AttachedEquipmentToDestroy {
        recipient: u16,
    },
    /// Choose a creature an opponent controls, linked to a departure trigger.
    LinkedCreature {
        other_power: i32,
        other_toughness: i32,
    },
    /// One mandatory-if-possible nontarget recipient for the current color.
    ColorCounter {
        color: ChoiceColor,
        subtype: &'static str,
    },
    /// Put all these counters on one chosen controlled permanent.
    CountersOnChosenPermanent {
        kind: CounterKind,
        amount: u64,
    },
    /// Put counters on chosen surviving permanents from an announced target group.
    CountersOnTarget {
        group: u16,
        kind: CounterKind,
        amount: u32,
    },
    /// Choose any number of controlled Sagas and remove one lore counter from each.
    /// Use a controller choice with amount zero and no skip. Each removal earns a source counter.
    RemoveLoreForSourceCounters(CounterKind),
    /// Choose one owned and controlled creature by name for this meld effect.
    MeldPartner(MeldPair),
    OwnedMeldPartner(MeldPair, MeldCondition),
    /// Apply one ordinary payment operation with an additional typed OR filter.
    FilteredCost {
        action: CostAction,
        any: &'static [CostMatch],
    },
    /// Place minus counters as an effect; a prohibited recipient remains eligible.
    Blight(u32),
    /// Place minus counters as a cost; positive amounts require a legal placement.
    BlightCost(u32),
    /// Declaration-bound nonmana X, limited by greatest controlled toughness.
    BlightXCost,
    /// Choose a controlled permanent or reveal a matching card in hand.
    Behold,
    BeholdMany(u16),
    OptionalBeholdType(u16),
    BeholdAndExile,
    /// Choose a controlled creature or an owned creature card with an exact Warp exile record.
    ChooseControlledOrWarpedCreature,
    /// Choose a controlled creature or reveal a creature card from your hand.
    ChooseControlledOrRevealCreature,
    /// Reveal an owned creature card in hand. This never permits a permanent.
    RevealCreatureCard,
    /// Reveal an owned creature card in hand that meets the color-count restriction.
    RevealCreatureCardWithColors(ColorCount),
    /// Non-targeted Army selection during amass.
    AmassArmy {
        amount: u64,
        subtype: &'static [&'static str; 1],
        remember: bool,
    },
    EmpowerJace(u64),
    ExileGreatestManaValue,
    /// Return a nonland tied for the greatest mana value among all of the chooser's permanents.
    ReturnGreatestManaValueNonlandToHand,
    /// Sacrifice one controlled permanent sharing any of these live card types.
    SacrificeMatchingCardTypes(u16),
    /// Choose as many distinct permanents as possible, assigning a different
    /// allowed card type to each one before sacrificing the group.
    SacrificeDistinctCardTypes(u16),
    /// Choose one controlled creature per available artifact/nonartifact group,
    /// then sacrifice all chosen creatures together.
    SacrificeArtifactAndNonartifactCreatures,
    /// APNAP sacrifices followed by simultaneous life loss for nonpayers.
    SacrificeUnlessLoseLife {
        affected: [bool; 2],
        life: u16,
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        required: bool,
    },
    RememberedEntrantCounter(CounterKind),
    /// Assign a revealed library search result to the indicated battlefield controller.
    DeployRevealedSearchResult {
        to_opponent: bool,
        tapped: bool,
    },
    /// Sacrifice one controlled permanent of greatest mana value among matching kinds.
    SacrificeGreatestManaValue,
    ExileGraveyard,
    /// Exile a qualifying card from the payer's graveyard as a resolution cost.
    /// MovedCount records the number paid, including replaced moves.
    ExileGraveyardAsCostMatching(SearchFilter),
    /// Exile an owned creature card as a resolution cost and remember its black Zombie recipe.
    ExileGraveyardCreatureForZombieCopy,
    /// Exile one graveyard card as a cost and retain its mana value on the spell or ability.
    ExileGraveyardRememberManaValue,
    /// Optionally exile any positive number of your creature cards as one resolution cost.
    ExileGraveyardCreaturesReflexive {
        ability: u16,
    },
    /// Craft material: an artifact you control or an artifact card in your graveyard.
    ExileControlledOrGraveyard,
    /// Craft with at least this many nonlands that have activated abilities.
    ExileCraftNonlands(u16),
    /// A bounded mixed-zone material group, optionally filling distinct subtype slots.
    ExileCraftMaterials(CraftMaterials),
    /// Internal projected route for a controlled battlefield material.
    ExileControlled,
    /// Pay by exiling a controlled permanent and link its cards to the resulting permanent.
    ExileControlledForLinkedReturn,
    /// Exile a nonempty group of controlled permanents. Their live mana values
    /// set X and must cover the announced target's mana value.
    ExilePermanentsForTargetManaValue {
        minimum: Option<u64>,
    },
    /// Non-targeted selection of controlled permanents for the resolving source's linked exile.
    ExileControlledLinked,
    /// Exile one exact opponent from the equipped creature's blocking event.
    /// Retain a face-up card only for this ability's linked effects.
    ExileBlockingOpponentLinked(u16),
    ExileGraveyardLinked,
    /// Internal reservation for the exact permanent that granted an ability.
    ExileGrantingAttachment,
    /// Reserve the exact granting Equipment on the activating creature until costs are paid.
    UnattachGrantingEquipment,
    /// During resolution, choose a card from either graveyard without targeting.
    ExileCardFromAnyGraveyard,
    /// Choose without targeting, and retain only cards actually moved to exile.
    ExileCardFromAnyGraveyardRemember,
    /// Choose up to one matching card per graveyard, then exile and link the group.
    ExileOnePerGraveyardLinked {
        kinds: u16,
    },
    /// The resolving controller chooses the required number of cards from each graveyard.
    ShuffleFromEachGraveyard,
    /// Select one owned graveyard card of a matching kind. Exile remembers the actual arrival.
    MoveOwnedGraveyardCard {
        kinds: u16,
        to_bottom: bool,
    },
    /// Choose an owned graveyard card of a matching kind and put it on top of its owner's library.
    PutOwnedGraveyardCardOnTop {
        kinds: u16,
    },
    /// Choose exactly one eligible arrival from this discard event for an ordinary spell-only cast.
    ExileDiscardBatchForCast,
    ExileNoncreatureNonlandFromGraveyard {
        owner: Player,
    },
    /// Targeted player chooses a creature to exile with their graveyard.
    ExileCreatureAndGraveyard,
    CoverUpGraveyardCard,
    /// Select up to the stated number of nonlands from a publicly revealed hand.
    ExileRevealedNonlands {
        owner: Player,
    },
    /// Optional combined search of an opponent's graveyard, hand and library.
    NamedSearch {
        owner: Player,
        name: crate::CardName,
        /// A physical split card can supply two independent registered names.
        #[serde(skip_serializing_if = "Option::is_none")]
        other_name: Option<crate::CardName>,
        #[serde(skip_serializing_if = "Option::is_none")]
        maximum: Option<u16>,
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        draw_for_hand: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        hand_exile_token: Option<Card>,
    },
    CoverUpSearch {
        owner: Player,
        name: &'static str,
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        remember_exiles: bool,
        #[serde(skip)]
        draw_for_hand: bool,
    },
    /// Optionally choose a creature card captured by an exile-batch trigger.
    CopyExiledTriggerCreature,
    /// Choose one still-present, other controlled permanent among the causing spell's targets.
    CopyOtherControlledCastTarget,
    /// Choose an exact eligible creature for every target of the copied spell.
    CopyCastSpellToOtherCreature,
    CopyCastSpellToEachOtherCreature,
    CopyControlledNonlegendaryPermanent {
        kinds: u16,
    },
    /// Return one card of a remembered face-up exile batch to its owner's library.
    /// The instruction following the choice performs any required shuffle.
    ReturnRememberedExileToLibrary,
    /// Optionally deploy one exact remembered face-up exiled card under the chooser.
    DeployRememberedExileUnderChooser,
    /// Choose any subset of face-up permanent cards matching at least one
    /// specified kind in this resolution's exile batch. They enter together.
    DeployAnyRememberedExiles {
        kinds: u16,
    },
    /// Exclude a nonland card from this resolution's exact free-cast offer.
    ExcludeExiledCardFromCast {
        maximum_casts: u16,
    },
    /// Choose an exact face-up card from the resolution's remembered exiles.
    CopyRememberedExileCastFree {
        excluded_kinds: u16,
    },
    /// Choose one exact remembered face-up exile matching any specified type,
    /// then offer the indicated number of free card-copy casts.
    CopyRememberedExileCastFreeRepeated {
        kinds: u16,
        copies: u16,
    },
    /// Optionally suspect a creature named by the entry batch and clear this source's designation.
    TransferSuspectToEventCreature,
    /// Select any number of face-up controlled creatures with disguise to exile face down.
    ExileFaceUpDisguiseCreatures,
    SacrificeDifferentNames(u16),
    SacrificePermanents(u32),
    ReturnSnowLands(u32),
    /// Return exactly this many controlled basic lands to their owners as a cost.
    ReturnBasicLands(u32),
    /// Return exactly this many controlled lands to their owners as a cost.
    ReturnLands(u32),
    /// Declare how many permanents to sacrifice. Each reduces the generic spell cost by one.
    SacrificeForGenericReduction,
    /// Each declared sacrifice reduces this spell's generic cost by the chosen rate.
    SacrificeForGenericReductionBy(u32),
    /// Declare how many untapped permanents to tap. Each reduces the generic spell cost by one.
    TapForGenericReduction,
    /// Declare how many cards of this color to exile from hand for {2} each.
    ExileHandForGenericReduction(ChoiceColor),
    /// Exact, privately selected payment group after the declaration.
    ExileHandCardsOfColor {
        color: ChoiceColor,
        count: u32,
    },
    /// Incremental non-target selection; the group is explicitly finished before payment.
    SacrificeRange {
        minimum: u16,
    },
    ExileGraveyardRange {
        minimum: u16,
    },
    /// Choose distinct untapped permanents as a non-targeting activation cost.
    TapPermanents(u32),
    /// Choose distinct tapped creatures after mana and source tap costs.
    UntapCreatures(std::num::NonZeroU16),
    /// Choose any number of untapped permanents to tap in one resolution event.
    TapAnyUntappedPermanents,
    /// Declare X, then choose exactly X distinct untapped permanents to tap.
    TapXPermanents,
    ExileGraveyardCards(u32),
    /// Nonmana spell X. Bind to an exact filtered group at declaration.
    ExileXGraveyardCards,
    /// Nonmana spell X. Declare the count, then sacrifice that many
    /// distinct permanents matching the additional cost's filter.
    SacrificeXPermanents,
    /// Exile exactly the announced positive X and link successful exile objects to the paying ability.
    ExileGraveyardLinkedPositiveX(Option<std::num::NonZeroU32>),
    /// Exile the ability's graveyard source or the resolving spell and the
    /// indicated number of other cards with this name from your graveyard.
    ExileSourceAndNamed {
        name: &'static str,
        amount: u16,
    },
    /// Exile this permanent with a fixed number of other controlled permanents
    /// that have all required card types or the specified subtype.
    ExileSourceAndOtherPermanents {
        count: u16,
        all_kinds: u16,
        or_subtype: &'static str,
    },
    /// Exile this permanent and one other controlled artifact for each of two distinct names.
    ExileSourceAndNamedArtifacts([&'static str; 2]),
    /// Non-targeted graveyard cards of this color, with this printed-symbol sum.
    ExileGraveyardSymbols {
        color: ChoiceColor,
        minimum: u16,
    },
    HandToTop,
    BottomHand,
    /// Privately bottom any number of hand cards and remember the actual moves.
    BottomHandRememberCount,
    RemoveCreatureCounters(u16),
    RemoveCreatureCounter(CounterKind),
    /// Choose one counter of any kind from a permanent with a matching type.
    RemoveOnePermanentCounter {
        bearer_kinds: u16,
    },
    /// Remove exactly this many counters of one kind from controlled permanents
    /// matching any bit in the live bearer-kind mask (zero means any kind).
    RemoveChosenXPermanentCounters {
        /// None before declaring X. Flashback requires a positive X. An
        /// activation that permits zero omits this cost entirely at zero.
        amount: Option<std::num::NonZeroU32>,
        kind: CounterKind,
        bearer_kinds: u16,
    },
    RemovePermanentCounters {
        amount: std::num::NonZeroU16,
        kind: CounterKind,
        bearer_kinds: u16,
    },
    /// Remove exactly this many counters of any kinds from other controlled
    /// permanents matching any bit in the live bearer-kind mask.
    RemoveOtherPermanentCounters {
        amount: std::num::NonZeroU16,
        bearer_kinds: u16,
    },
    UntapLands {
        maximum: u16,
        controlled_only: bool,
    },
    /// Public exact targeted graveyard return; only the independent defender is chosen.
    TargetAttackingReturn {
        counter: CounterKind,
    },
    HandCreature,
    HandCreatureAttacking {
        maximum: u32,
    },
    HandCreatureHasteSacrifice {
        maximum_total_stats: u64,
    },
    ExileFromHand,
    /// Exile one card from the chooser's hand or one permanent they control.
    ExileFromHandOrControlledPermanent,
    /// Exact mandatory, sequential exile choices across the chooser's three zones.
    ExileFromHandGraveyardOrControlledPermanent,
    /// Exile a chosen card from hand and link the actual exile object to the
    /// resolving source for a later ability of that same permanent.
    ExileFromHandLinked,
    ExileFromHandLinkedFaceDownLook,
    /// Exile a card from the choosing player's hand with an independent play
    /// permission that adds generic mana to spells and taps land entries.
    ExileFromHandWithPlaySurcharge(std::num::NonZeroU32),
    HandCreatureAndLand,
    HandPermanent {
        maximum: u64,
        tapped: bool,
    },
    HandExileCopy,
    /// Exile a nonland card in hand and mark the resulting exile object plotted.
    HandPlot {
        maximum: u32,
    },
    HandLand {
        tapped: bool,
    },
    /// Exact public cards from the current simultaneous discard batch.
    DiscardedLand {
        tapped: bool,
    },
    /// Non-targeted graveyard return. Optional choices use a shared mana-value budget.
    GraveyardCreatures {
        kinds: u16,
        maximum: u32,
        total_mana_value: u64,
        #[serde(skip_serializing_if = "Option::is_none")]
        filter: Option<&'static SearchFilter>,
    },
    /// Choose one of the legal targeted cards in the controller's graveyard for their hand.
    GraveyardTargetForHand,
    /// One mandatory choice for each eligible mana value, in ascending order.
    GraveyardCreaturesOnePerManaValue {
        values: &'static [u64],
        current: Option<u64>,
    },
    /// The selected player chooses from the resolving controller's public graveyard.
    ControllerGraveyardNonlegendaryCreature {
        types: &'static [&'static str],
        counter: CounterKind,
    },
    /// Choose up to one of this effect's targeted permanent cards to put onto the battlefield.
    TargetGraveyardPermanentToBattlefield {
        maximum_mana_value: u64,
    },
    GraveyardPermanentFromEachPlayer {
        kinds: u16,
    },
    /// Each chooser selects up to the declared quota as far as able from their
    /// own graveyard. All selected lands enter under their owners together.
    ReturnOwnGraveyardLands,
    /// Choose a creature card from the exact graveyard receipts of this program's destruction.
    ReturnRememberedCreature,
    /// Optionally choose one still-exiled creature card used to craft this source.
    ReturnCraftedCreatureAttacking,
    /// Select exact controlled permanents without targeting and save the group.
    RememberPermanents {
        require_battlefield_source: bool,
    },
    /// Remember controlled permanents matching any of the listed live conditions.
    RememberPermanentsMatching(&'static [CostMatch]),
    /// The resolving controller chooses opposing permanents with none of these types.
    RememberOpposingPermanentsWithoutKinds(u16),
    /// Select matching permanents under any player’s control without targeting.
    RememberAnyPermanents,
    LandCards {
        maximum: u32,
        tapped: bool,
    },
    CollectEvidence(u64),
    /// Collect evidence equal to the total mana value of the announced targets.
    CollectEvidenceForTargetManaValue,
    Forage,
    ForageOrBlack,
    Sacrifice,
    /// Exclude the exact permanent that was attached to the source when it attacked.
    SacrificeExceptAttackingAttachment,
    /// Exclude the source's live attachment or its attachment as it left.
    SacrificeExceptSourceAttachment,
    /// Pay a fixed, nonempty sacrifice cost during resolution, optionally declining
    /// when the instruction allows it.
    /// MovedCount records the number paid, including replacement-modified payments.
    SacrificeAsCost,
    /// Pay during resolution, optionally declining when the instruction allows it.
    /// The number of sacrifices actually paid is available as MovedCount.
    SacrificeCreatureCost {
        except_subtype: Option<&'static str>,
    },
    /// Optionally pay by sacrificing the exact creature that dealt the trigger's combat damage.
    SacrificeCombatDamageDealer,
    /// The defending player chooses among creatures still blocking the event attacker.
    SacrificeBlockingEventAttacker,
    /// Sacrifice from the choosing player's permanents declared attacking or blocking this turn.
    SacrificeDeclaredCombatants,
    /// Only those creatures still attacking or blocking when the effect resolves.
    SacrificeCurrentCombatant,
    /// Only creatures still attacking when the effect resolves.
    SacrificeCurrentAttacker,
    /// An unbounded resolution selection followed by one sacrifice batch.
    SacrificeSelection,
    /// A mandatory sacrifice batch that remembers how many events actually succeeded.
    SacrificeAndCount,
    /// Sacrifice permanents intersecting this color mask and count actual sacrifices.
    SacrificeColorsAndCount(u8),
    /// Resolve simultaneous mandatory sacrifices, followed by the unable players' discards.
    SacrificeElseDiscard,
    /// An unbounded selection whose actual sacrifices supply their total power.
    SacrificeSelectionForPower,
    /// A creature sacrifice selection that excludes one effective creature subtype.
    SacrificeCreaturesExceptSubtype(&'static str),
    /// Sacrifice one controlled land with the snow supertype.
    SacrificeSnowLand,
    /// A declaration-bound sacrifice cost. None is the immutable X placeholder.
    SacrificeManaValue {
        value: Option<u64>,
    },
    /// Discard one card whose mana value equals the activation's declared X.
    DiscardManaValue {
        value: Option<u64>,
    },
    /// One controlled Equipment attached to this exact activated source.
    SacrificeAttachedEquipment,
    /// One controlled permanent attached to this exact source and matching the cost filter.
    SacrificeAttachedPermanent,
    /// Non-targeted return payment for Sneak, after blockers are declared.
    ReturnUnblockedAttacker,
    /// Return a tapped creature you control to its owner's hand.
    ReturnTappedCreature,
    /// Choose a tapped permanent matching the resolution filter to return to its owner's hand.
    ReturnTappedPermanentToHand,
    /// The caster chooses among creatures controlled by the surviving player target.
    ReturnTargetPlayersCreatures,
    /// The resolving ability's controller chooses among the targeted player's strongest creatures.
    ExileTargetPlayersGreatestPowerCreature,
    ReturnToHand,
    /// Return any number of the matching controlled permanents up to the choice limit.
    ReturnUpToPermanentsToHand {
        maximum: u16,
    },
    /// Non-targeted return of a physical card from the choosing player's graveyard.
    /// A zero kind mask allows any card.
    ReturnGraveyardToHand {
        kinds: u16,
    },
    /// Return a card from the choosing player's graveyard, excluding a previous choice.
    ReturnGraveyardToHandExcept {
        kinds: u16,
        excluded: ObjectRef,
    },
    /// One still-exact graveyard result of the manifest event on this trigger.
    ReturnManifestGraveyardToHand,
    /// Return any number up to the chosen effect's limit.
    ReturnUpToGraveyardToHand {
        kinds: u16,
    },
    ReturnGraveyardToHandOrSubtype {
        kinds: u16,
        subtype: &'static str,
    },
    ReturnGraveyardToHandMatching(SearchFilter),
    /// Count each payable return as a resolution cost, even when its destination is replaced.
    ReturnGraveyardToHandAsCost(SearchFilter),
    /// The chosen player returns a matching card from the ability controller’s graveyard.
    /// Save its mana value for the rest of this resolution.
    ReturnControllerGraveyardToHandRememberManaValue(SearchFilter),
    /// The chooser picks one surviving exact target of this group to take the damage.
    DamageAmongTargetGroup {
        group: u16,
        amount: i32,
    },
    /// Apply the ordinary permanent filter without targeting the chosen object.
    DamageChosenPermanent(i32),
    /// Choose which surviving exact target of this group to sacrifice.
    SacrificeAmongTargetGroup(u16),
    /// Two independently ordered activation costs: sacrifice a permanent matching
    /// the specified filter and discard an unrestricted card from hand.
    SacrificeAndDiscardCard,
    /// Ordered activation cost. The discard is chosen only when its clause
    /// is paid, so a preceding mill can inform that choice.
    MillAndDiscard(u16),
    /// Pay a mill cost as a separate ordered clause, with no chosen object.
    MillCards(u16),
    /// Discard the named card and simultaneously sacrifice a matching group.
    /// The controller chooses which of these two costs to pay first.
    SacrificePermanentsAndDiscardNamed {
        count: u32,
        name: &'static str,
    },
    Discard,
    /// Discard exactly this many distinct cards as one additional cost.
    DiscardCards(std::num::NonZeroU16),
    /// A simultaneous pair. Either card may satisfy the required subtype.
    DiscardTwoIncludingSubtype(&'static str),
    /// Discard a declared number of distinct cards as one spell or activation cost.
    /// Authored with no amount, then bound during the announcement.
    DiscardXCards(Option<std::num::NonZeroU32>),
    /// Resolution only: decline the filtered single discard to discard any cards.
    DiscardOneMatchingOr {
        filter: SearchFilter,
        otherwise: u16,
    },
    /// Discard the payer's entire current hand as one ordinary activation cost.
    /// Empty hands are payable; no object selection is made.
    DiscardHand,
    /// Discard one random card at payment, after the mana window. No selection.
    DiscardRandomCard,
    /// Choose one card to discard or pay the specified life.
    DiscardOrLife(u32),
    /// Sacrifice one controlled permanent matching the filter or pay this life.
    SacrificeOrLife(u32),
    /// Sacrifice a permanent matching the cost filter, discard any card, or pay life.
    SacrificeDiscardOrLife(u32),
    PayLife(u32),
    DiscardNamed(&'static str),
    /// Discard a legendary card sharing a name with a controlled legendary permanent.
    DiscardMatchingLegendary,
    /// Discard any legendary card from the payer’s hand.
    DiscardLegendary,
    /// One controlled permanent matching the sacrifice filter, or one private hand card.
    /// The flag restricts the discard route, not the permanent, for resolution or activation costs.
    SacrificeOrDiscard {
        nonland: bool,
    },
    /// During resolution, sacrifice a permanent matching the filter or discard a creature card.
    SacrificeOrDiscardCreature,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CounterCostRequirement {
    pub amount: u32,
    pub kind: Option<CounterKind>,
    pub bearer_kinds: u16,
    pub excluded_source: Option<ObjectRef>,
}

/// The material cardinality printed by a craft ability. All objects are distinct.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum CraftMaterials {
    Count {
        minimum: u16,
        maximum: Option<u16>,
    },
    /// Each chosen object fills one different slot, including objects with several matching subtypes.
    DistinctSubtypes(&'static [&'static str]),
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CraftMaterials {
    #[doc(hidden)]
    pub fn minimum(self) -> usize {
        match self {
            Self::Count { minimum, .. } => usize::from(minimum),
            Self::DistinctSubtypes(slots) => slots.len(),
        }
    }
    #[doc(hidden)]
    pub fn maximum(self) -> Option<usize> {
        match self {
            Self::Count { maximum, .. } => maximum.map(usize::from),
            Self::DistinctSubtypes(slots) => Some(slots.len()),
        }
    }
    #[doc(hidden)]
    pub fn accepts(self, count: usize) -> bool {
        count >= self.minimum() && self.maximum().is_none_or(|maximum| count <= maximum)
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl EffectChoiceKind {
    #[doc(hidden)]
    pub fn chooses_cost_creature(self) -> bool {
        matches!(
            self.payment_kind(),
            Self::ChooseControlledOrWarpedCreature
                | Self::ChooseControlledOrRevealCreature
                | Self::RevealCreatureCard
        )
    }
    #[doc(hidden)]
    pub fn craft_materials(self) -> Option<CraftMaterials> {
        match self {
            Self::ExileControlledOrGraveyard => Some(CraftMaterials::Count {
                minimum: 1,
                maximum: Some(1),
            }),
            Self::ExileCraftNonlands(minimum) => Some(CraftMaterials::Count {
                minimum,
                maximum: None,
            }),
            Self::ExileCraftMaterials(materials) => Some(materials),
            _ => None,
        }
    }
    #[doc(hidden)]
    pub fn is_attached_sacrifice(self) -> bool {
        matches!(
            self,
            Self::SacrificeAttachedEquipment | Self::SacrificeAttachedPermanent
        )
    }

    #[doc(hidden)]
    pub fn ordered_permanent_choice(self) -> bool {
        matches!(
            self,
            Self::KeepCreaturesWithinTotalPower(_)
                | Self::KeepUpToCreaturesThenSacrificeOthers { .. }
                | Self::ExileOpposingPermanentsByEachPlayer(_)
        )
    }

    #[doc(hidden)]
    pub fn chooses_one_creature_per_controller(self) -> bool {
        matches!(
            self,
            Self::KeepCreaturesByPowerForEachPlayer(_)
                | Self::KeepOneCreatureForEachPlayerThenSacrifice
        )
    }

    #[doc(hidden)]
    pub fn hand_or_graveyard_deployment(
        self,
    ) -> Option<(SearchFilter, Option<u64>, (CounterKind, u64))> {
        match self {
            Self::DeployFromHandOrGraveyard { filter, counter } => {
                Some((filter, None, (counter, 1)))
            }
            Self::DeployFromHandOrGraveyardAtMost {
                filter,
                maximum_mana_value,
                counters,
            } => Some((filter, Some(maximum_mana_value), counters)),
            _ => None,
        }
    }

    #[doc(hidden)]
    pub fn any_number_selection(self) -> bool {
        matches!(
            self,
            Self::RemoveLoreForSourceCounters(_)
                | Self::SacrificeSelection
                | Self::SacrificeSelectionForPower
                | Self::TapAnyUntappedPermanents
                | Self::DeployAnyRememberedExiles { .. }
                | Self::ReturnUpToPermanentsToHand { .. }
                | Self::BottomHandRememberCount
                | Self::ExileRevealedNonlands { .. }
                | Self::ExileGraveyardCreaturesReflexive { .. }
                | Self::ExileOnePerGraveyardLinked { .. }
                | Self::SaddleRider(SaddleRiderEffect::ReturnAnyToHand)
                | Self::ReturnDiscardedByManaValue { .. }
                | Self::BlinkControlledCreatures
                | Self::TransformAnyControlledWithSubtypes(_)
                | Self::ExileControlledPermanentsRemember
                | Self::ExileOwnedControlledPermanentsRemember
                | Self::ReturnDifferentNamedPermanents
                | Self::ReturnDistinctManaValuesToHand
                | Self::CopyDifferentNamedPermanents
                | Self::ExileControlledUntilSourceLeaves { .. }
                | Self::ExileFaceUpDisguiseCreatures
                | Self::DestroyNonbasicLandsForEachPlayer
                | Self::PhaseOutControlledPermanents { .. }
        )
    }
    #[doc(hidden)]
    pub fn counter_requirement(self, source: Option<ObjectRef>) -> Option<CounterCostRequirement> {
        let (amount, kind, bearer_kinds, excluded_source) = match self {
            Self::RemoveCreatureCounters(amount) => (u32::from(amount), None, 1, None),
            Self::RemoveCreatureCounter(kind) => (1, Some(kind), 1, None),
            Self::RemoveOnePermanentCounter { bearer_kinds } => (1, None, bearer_kinds, None),
            Self::RemovePermanentCounters {
                amount,
                kind,
                bearer_kinds,
            } => (u32::from(amount.get()), Some(kind), bearer_kinds, None),
            Self::RemoveChosenXPermanentCounters {
                amount,
                kind,
                bearer_kinds,
            } => (amount?.get(), Some(kind), bearer_kinds, None),
            Self::RemoveOtherPermanentCounters {
                amount,
                bearer_kinds,
            } => (u32::from(amount.get()), None, bearer_kinds, source),
            _ => return None,
        };
        Some(CounterCostRequirement {
            amount,
            kind,
            bearer_kinds,
            excluded_source,
        })
    }
    #[doc(hidden)]
    pub fn additional_life_payment(self) -> Option<u32> {
        match self {
            Self::DiscardOrLife(amount)
            | Self::SacrificeOrLife(amount)
            | Self::SacrificeDiscardOrLife(amount)
            | Self::PayLife(amount) => Some(amount),
            _ => None,
        }
    }

    #[doc(hidden)]
    pub fn alternative_object_payment(self) -> Option<Self> {
        match self {
            Self::DiscardOrLife(_) => Some(Self::Discard),
            Self::SacrificeOrLife(_) => Some(Self::Sacrifice),
            Self::SacrificeDiscardOrLife(_) => Some(Self::SacrificeOrDiscard { nonland: false }),
            _ => None,
        }
    }

    #[doc(hidden)]
    pub fn resolution_counter_kinds(self) -> Option<u16> {
        match self {
            Self::RemoveCreatureCounters(1) => Some(1),
            Self::RemoveOnePermanentCounter { bearer_kinds } => Some(bearer_kinds),
            _ => None,
        }
    }

    #[doc(hidden)]
    pub fn generic_reduction_per_card(self) -> Option<u32> {
        match self {
            Self::SacrificeForGenericReduction | Self::TapForGenericReduction => Some(1),
            Self::SacrificeForGenericReductionBy(amount) => Some(amount),
            Self::ExileHandForGenericReduction(_) => Some(2),
            _ => None,
        }
    }

    #[doc(hidden)]
    pub fn declared_discount_cost(self, count: u32) -> Option<Self> {
        if count == 0 {
            return None;
        }
        match self {
            Self::SacrificeForGenericReduction | Self::SacrificeForGenericReductionBy(_) => {
                Some(Self::SacrificePermanents(count))
            }
            Self::TapForGenericReduction => Some(Self::TapPermanents(count)),
            Self::ExileHandForGenericReduction(color) => {
                Some(Self::ExileHandCardsOfColor { color, count })
            }
            _ => None,
        }
    }

    #[doc(hidden)]
    pub fn discard_group_size(self) -> Option<usize> {
        match self {
            Self::DiscardTwoIncludingSubtype(_) => Some(2),
            Self::DiscardCards(n) => Some(usize::from(n.get())),
            Self::DiscardXCards(Some(n)) => Some(n.get() as usize),
            _ => None,
        }
    }
    #[doc(hidden)]
    pub fn return_land_group(self) -> Option<(u32, LandReturnFilter)> {
        match self.payment_kind() {
            Self::ReturnSnowLands(count) => Some((count, LandReturnFilter::Snow)),
            Self::ReturnBasicLands(count) => Some((count, LandReturnFilter::Basic)),
            Self::ReturnLands(count) => Some((count, LandReturnFilter::Any)),
            _ => None,
        }
    }

    #[doc(hidden)]
    pub fn counts_sacrifices(self) -> bool {
        matches!(
            self,
            Self::SacrificeAndCount | Self::SacrificeColorsAndCount(_)
        )
    }

    #[doc(hidden)]
    pub fn sacrifices_permanent_as_cost(self) -> bool {
        matches!(
            self.payment_kind(),
            Self::Sacrifice
                | Self::SacrificeRange { .. }
                | Self::SacrificeDifferentNames(_)
                | Self::SacrificePermanents(_)
                | Self::SacrificeAttachedEquipment
                | Self::SacrificeAttachedPermanent
        )
    }

    #[doc(hidden)]
    pub fn payment_kind(self) -> Self {
        match self {
            Self::BlightXCost => Self::BlightCost(0),
            Self::RevealCreatureCardWithColors(_) => Self::RevealCreatureCard,
            Self::DiscardTwoIncludingSubtype(_) => {
                Self::DiscardCards(std::num::NonZeroU16::MIN.saturating_add(1))
            }
            Self::SacrificeAndDiscardCard => Self::Sacrifice,
            Self::MillAndDiscard(_) => Self::Discard,
            Self::SacrificePermanentsAndDiscardNamed { count, .. } => {
                Self::SacrificePermanents(count)
            }
            Self::SacrificeOrDiscardCreature => Self::SacrificeOrDiscard { nonland: false },
            Self::ExileFromHandWithPlaySurcharge(_) => Self::ExileFromHand,
            Self::ExileFromHandLinked | Self::ExileFromHandLinkedFaceDownLook => {
                Self::ExileFromHand
            }
            Self::DiscardOneMatchingOr { .. }
            | Self::DiscardRandomCard
            | Self::DiscardManaValue { .. } => Self::Discard,
            Self::BottomHandRememberCount => Self::BottomHand,
            Self::ExileSourceAndNamedArtifacts(_) => Self::ExileSourceAndOtherPermanents {
                count: 2,
                all_kinds: ARTIFACT_KIND,
                or_subtype: "",
            },
            Self::ExileSourceAndNamed { amount, .. } => {
                Self::ExileGraveyardCards(u32::from(amount))
            }
            Self::ExileGraveyardLinkedPositiveX(bound) => {
                Self::ExileGraveyardCards(bound.map_or(1, |x| x.get()))
            }
            Self::ExileControlledForLinkedReturn => Self::ExileControlled,
            Self::ExileTargetPlayersGreatestPowerCreature => Self::ExileControlled,
            Self::ExileGraveyardLinked
            | Self::ExileGraveyardRememberManaValue
            | Self::ExileGraveyardAsCostMatching(_)
            | Self::ExileGraveyardCreatureForZombieCopy => Self::ExileGraveyard,
            Self::ExileCardFromAnyGraveyardRemember
            | Self::ExileOnePerGraveyardLinked { .. }
            | Self::ExileNoncreatureNonlandFromGraveyard { .. } => Self::ExileCardFromAnyGraveyard,
            Self::SacrificeAsCost
            | Self::SacrificeCreatureCost { .. }
            | Self::SacrificeCombatDamageDealer
            | Self::SacrificeBlockingEventAttacker
            | Self::SacrificeDeclaredCombatants
            | Self::SacrificeCurrentCombatant
            | Self::SacrificeCurrentAttacker
            | Self::SacrificeMatchingCardTypes(_)
            | Self::SacrificeDistinctCardTypes(_)
            | Self::SacrificeArtifactAndNonartifactCreatures
            | Self::SacrificeUnlessLoseLife { .. }
            | Self::SacrificeAmongTargetGroup(_)
            | Self::SacrificeSelection
            | Self::SacrificeAndCount
            | Self::SacrificeColorsAndCount(_)
            | Self::SacrificeElseDiscard
            | Self::SacrificeSelectionForPower
            | Self::SacrificeExceptAttackingAttachment
            | Self::SacrificeExceptSourceAttachment => Self::Sacrifice,
            Self::ReturnTappedCreature
            | Self::ReturnTappedPermanentToHand
            | Self::ReturnTargetPlayersCreatures
            | Self::ReturnGreatestManaValueNonlandToHand
            | Self::ReturnUpToPermanentsToHand { .. } => Self::ReturnToHand,
            Self::ReturnGraveyardToHandOrSubtype { kinds, .. }
            | Self::ReturnGraveyardToHandExcept { kinds, .. }
            | Self::ReturnUpToGraveyardToHand { kinds } => Self::ReturnGraveyardToHand { kinds },
            Self::ReturnGraveyardToHandMatching(_)
            | Self::ReturnGraveyardToHandAsCost(_)
            | Self::ReturnControllerGraveyardToHandRememberManaValue(_) => {
                Self::ReturnGraveyardToHand { kinds: 0 }
            }
            Self::ReturnManifestGraveyardToHand
            | Self::ReturnDistinctManaValuesToHand
            | Self::ReturnGraveyardTypesToHand(_) => Self::ReturnGraveyardToHand { kinds: 0 },
            Self::FilteredCost {
                action: CostAction::Sacrifice,
                ..
            } => Self::Sacrifice,
            Self::FilteredCost {
                action: CostAction::SacrificePermanents(count),
                ..
            } => Self::SacrificePermanents(u32::from(count)),
            Self::FilteredCost {
                action: CostAction::Discard,
                ..
            } => Self::Discard,
            Self::FilteredCost {
                action: CostAction::ReturnToHand,
                ..
            } => Self::ReturnToHand,
            Self::SacrificeManaValue { .. }
            | Self::SacrificeSnowLand
            | Self::SacrificeCreaturesExceptSubtype(_) => Self::Sacrifice,
            Self::FilteredCost {
                action: CostAction::TapPermanents(n),
                ..
            } => Self::TapPermanents(u32::from(n)),
            Self::FilteredCost {
                action: CostAction::SacrificeRange { minimum },
                ..
            } => Self::SacrificeRange { minimum },
            Self::FilteredCost {
                action: CostAction::ExileGraveyardRange { minimum },
                ..
            } => Self::ExileGraveyardRange { minimum },
            Self::FilteredCost {
                action: CostAction::ExileGraveyardCards(count),
                ..
            } => Self::ExileGraveyardCards(u32::from(count)),
            other => other,
        }
    }
    #[doc(hidden)]
    pub fn variable_cost_minimum(self) -> Option<u16> {
        match self.payment_kind() {
            Self::SacrificeRange { minimum } | Self::ExileGraveyardRange { minimum } => {
                Some(minimum)
            }
            Self::ExilePermanentsForTargetManaValue { .. } => Some(1),
            _ => None,
        }
    }
    #[doc(hidden)]
    pub fn uses_target_mana_value(self) -> bool {
        matches!(self, Self::ExilePermanentsForTargetManaValue { .. })
    }
    #[allow(clippy::too_many_arguments)]
    #[doc(hidden)]
    pub fn cost_matches_any<'a>(
        self,
        card: Card,
        kinds: u16,
        subtypes: impl SubtypeQuery,
        token: bool,
        is_source: bool,
        dealt_damage_this_turn: bool,
        name: impl Fn() -> &'a str,
        colors: impl Fn() -> u8,
        legendary: impl Fn() -> bool,
        suspected: impl Fn() -> bool,
        color_words: impl Fn(u8) -> u8,
        subtype_word: impl Fn(&'static str) -> &'static str,
    ) -> bool {
        match self {
            Self::SacrificeCreatureCost { except_subtype } => {
                kinds & CREATURE_KIND != 0
                    && except_subtype.is_none_or(|name| !subtypes.has(card, subtype_word(name)))
            }
            Self::SacrificeColorsAndCount(mask) => colors() & color_words(mask) != 0,
            Self::SacrificeCreaturesExceptSubtype(subtype) => {
                kinds & CREATURE_KIND != 0 && !subtypes.has(card, subtype_word(subtype))
            }
            Self::FilteredCost { any, .. } | Self::RememberPermanentsMatching(any) => {
                any.iter().any(|predicate| match predicate {
                    CostMatch::Name(required) => crate::card_names::same_name(name(), required),
                    CostMatch::Kinds(mask) => kinds & mask != 0,
                    CostMatch::AllKinds(mask) => kinds & mask == *mask,
                    CostMatch::OtherKinds(mask) => !is_source && kinds & mask != 0,
                    CostMatch::Color(color) => colors() & color_words(1 << color.index()) != 0,
                    CostMatch::ColorCount(count) => count.matches(colors()),
                    CostMatch::WithoutSubtype(name) => !subtypes.has(card, subtype_word(name)),
                    CostMatch::Token => token,
                    CostMatch::TokenWithSubtype(name) => {
                        token && subtypes.has(card, subtype_word(name))
                    }
                    CostMatch::Subtype(name) => subtypes.has(card, subtype_word(name)),
                    CostMatch::Legendary => legendary(),
                    CostMatch::Historic => historic(kinds, &legendary, |t| subtypes.has(card, t)),
                    CostMatch::Suspected => suspected(),
                    CostMatch::DealtDamageThisTurn => dealt_damage_this_turn,
                })
            }
            _ => true,
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct SacrificeFilter {
    pub keywords: Keywords,
    pub source_only: bool,
    pub kinds: u16,
    pub nonland: bool,
    pub other: bool,
    pub tokens: Option<bool>,
    /// Whether an artifact, enchantment, or token is required.
    pub artifact_enchantment_or_token: bool,
    pub subtype: Option<&'static str>,
    /// A second subtype which the same object must also have.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_subtype: Option<&'static str>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SacrificeFilter {
    pub const ANY: Self = Self {
        keywords: Keywords::NONE,
        source_only: false,
        kinds: 0,
        nonland: false,
        other: false,
        tokens: None,
        artifact_enchantment_or_token: false,
        subtype: None,
        additional_subtype: None,
    };
    pub const SOURCE: Self = Self {
        source_only: true,
        ..Self::ANY
    };
    pub const FOOD: Self = Self {
        subtype: Some("Food"),
        ..Self::ANY
    };
    pub const CREATURE: Self = Self {
        kinds: CREATURE_KIND,
        ..Self::ANY
    };
    pub const OTHER_CREATURE: Self = Self {
        other: true,
        ..Self::CREATURE
    };
    pub const LAND: Self = Self {
        kinds: LAND_KIND,
        ..Self::ANY
    };
    pub const ARTIFACT: Self = Self {
        kinds: ARTIFACT_KIND,
        ..Self::ANY
    };
    pub const ARTIFACT_OR_CREATURE: Self = Self {
        kinds: CREATURE_KIND | ARTIFACT_KIND,
        ..Self::ANY
    };

    #[doc(hidden)]
    pub const fn has_subtype_requirements(self) -> bool {
        self.subtype.is_some() || self.additional_subtype.is_some()
    }

    #[doc(hidden)]
    pub fn matches_subtypes(self, mut has: impl FnMut(&str) -> bool) -> bool {
        self.subtype.is_none_or(&mut has) && self.additional_subtype.is_none_or(has)
    }

    #[doc(hidden)]
    pub fn matches_kinds_and_token(self, kinds: u16, token: bool) -> bool {
        (!self.artifact_enchantment_or_token
            || kinds & (ARTIFACT_KIND | ENCHANTMENT_KIND) != 0
            || token)
            && (self.kinds == 0 || kinds & self.kinds != 0)
            && (!self.nonland || kinds & LAND_KIND == 0)
            && self.tokens.is_none_or(|required| token == required)
    }
}

/// A spell's own casualty instance and its optional copy exceptions.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CasualtySpec {
    Fixed(u16),
    /// Declare a power threshold X. The copy is nonlegendary and has starting loyalty X.
    VariableNonlegendaryLoyalty,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct AdditionalCost {
    pub kind: EffectChoiceKind,
    pub filter: SacrificeFilter,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl AdditionalCost {
    pub const PROCESS_EXILED: Self = Self {
        kind: EffectChoiceKind::ProcessExiled,
        filter: SacrificeFilter::ANY,
    };
    pub const DISCARD: Self = Self {
        kind: EffectChoiceKind::Discard,
        filter: SacrificeFilter::ANY,
    };

    pub const fn mill(cards: u16) -> Self {
        Self {
            kind: EffectChoiceKind::MillCards(cards),
            filter: SacrificeFilter::ANY,
        }
    }

    /// Mill this many cards and discard one. Life and sacrifice of the
    /// activated source, if printed, are independent payment clauses too.
    pub const fn mill_and_discard(cards: u16) -> Self {
        Self {
            kind: EffectChoiceKind::MillAndDiscard(cards),
            ..Self::DISCARD
        }
    }

    pub const fn sacrifice(filter: SacrificeFilter) -> Self {
        Self {
            kind: EffectChoiceKind::Sacrifice,
            filter,
        }
    }

    #[doc(hidden)]
    pub const DISCARD_RANDOM_CARD: Self = Self {
        kind: EffectChoiceKind::DiscardRandomCard,
        filter: SacrificeFilter::ANY,
    };

    #[doc(hidden)]
    pub const RETURN_UNBLOCKED_ATTACKER: Self = Self {
        kind: EffectChoiceKind::ReturnUnblockedAttacker,
        filter: SacrificeFilter::CREATURE,
    };

    /// A union cost selects exactly one route using the selected object's zone.
    /// The hand route has its own printed restriction; the permanent filter
    /// applies only to the sacrifice route.
    #[doc(hidden)]
    pub fn in_zone(mut self, zone: Zone) -> Self {
        if self.kind.craft_materials().is_some() {
            match zone {
                Zone::Battlefield => self.kind = EffectChoiceKind::ExileControlled,
                Zone::Graveyard => self.kind = EffectChoiceKind::ExileGraveyard,
                _ => {}
            }
        }
        if self.kind.is_attached_sacrifice() && zone == Zone::Battlefield {
            self.kind = EffectChoiceKind::Sacrifice;
        }
        if matches!(self.kind, EffectChoiceKind::SacrificeOrLife(_)) && zone == Zone::Battlefield {
            self.kind = EffectChoiceKind::Sacrifice;
        }
        if matches!(self.kind, EffectChoiceKind::DiscardOrLife(_)) && zone == Zone::Hand {
            self.kind = EffectChoiceKind::Discard;
        }
        if let EffectChoiceKind::SacrificeOrDiscard { nonland } =
            self.kind.alternative_object_payment().unwrap_or(self.kind)
        {
            match zone {
                Zone::Hand => {
                    self.kind = EffectChoiceKind::Discard;
                    self.filter = SacrificeFilter {
                        nonland,
                        ..SacrificeFilter::ANY
                    };
                }
                Zone::Battlefield => self.kind = EffectChoiceKind::Sacrifice,
                _ => {}
            }
        }
        self
    }
}

/// Public qualities for a non-targeted choice from one exact milling event.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum MilledFilter {
    Any,
    Permanent,
    Land,
    /// Match any kind in a mask that can include Battles.
    Kinds(u16),
    ExcludingKinds(u16),
    SubtypeOrKindsAtMost {
        subtype: &'static str,
        kinds: u16,
        maximum: u64,
    },
    KindsOrSubtype {
        kinds: u16,
        subtype: &'static str,
    },
    KindsOrLegendary(u16),
    Adventure,
    CreatureWithNonmanaActivation,
    /// The chooser can select across owners, including public replacement destinations.
    CreatureOfParityAnyOwner(crate::engine::ManaValueParity),
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum MilledDestination {
    /// First selected card is uppermost; the choice/order stays private.
    LibraryTop,
    PlayPermission {
        next_turn: bool,
    },
    /// Ordinary play of the selected exact exile card for as long as it stays exiled.
    PlayPermissionWhileExiled,
    /// Ordinary play with mana of any color through the end of the chooser's next turn.
    AnyColorPlayThroughNextTurn,
    Hand,
    /// Record how many selected cards actually entered their owner's hand.
    HandAndCount,
    /// Record how many cards of this subtype actually entered their owner's hand.
    HandAndCountSubtype(&'static str),
    Battlefield,
    /// Grant lasting haste to actual entrants and schedule one exact return group.
    BattlefieldWithHasteAndReturn {
        ability: u16,
    },
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MilledCount {
    Range { minimum: u16, maximum: u16 },
    AnyNumber,
    All,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MilledSelectionSpec {
    pub filter: MilledFilter,
    pub count: MilledCount,
    pub destination: MilledDestination,
}

/// Public name used by the one-card recovery view.
pub use MilledFilter as RecoveryFilter;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MillAmount {
    HalfLibraryRoundedUp,
    HalfLibraryRoundedDown,
    RecipientGraveyard,
    /// Sample one ordinary nonnegative resolving quantity before the mill batch.
    Amount(AmountValue),
}

/// A fixed mana payment, independent of casting or activation costs.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManaCost {
    pub colored: Mana,
    pub generic: u32,
}

/// The fixed mana cost and initial time counters for a printed suspend ability.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SuspendCost {
    pub time: u16,
    pub cost: ManaCost,
}

/// Mana paid to turn a permanent face up using morph or megamorph.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MorphSpec {
    pub mana: ManaCost,
    pub megamorph: bool,
}

/// The cost of turning the prospective permanent face up using morph.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MorphCost {
    Mana(MorphSpec),
    Reveal(ChoiceColor),
}

/// Mana paid for the disguise special action, independently of casting face down.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DisguiseSpec {
    pub mana: ManaCost,
    pub alternatives: &'static [ManaCost],
    pub modifier: DisguiseCostModifier,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl DisguiseSpec {
    pub const fn fixed(mana: ManaCost) -> Self {
        Self {
            mana,
            alternatives: &[],
            modifier: DisguiseCostModifier::None,
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisguiseCostModifier {
    None,
    X(std::num::NonZeroU8),
    GenericReduction(StatValue),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ManaCost {
    /// The cost of one printed mana symbol.
    pub const WHITE: Self = Self::with_symbols(0, &[ChoiceColor::White]);
    pub const BLUE: Self = Self::with_symbols(0, &[ChoiceColor::Blue]);
    pub const BLACK: Self = Self::with_symbols(0, &[ChoiceColor::Black]);
    pub const RED: Self = Self::with_symbols(0, &[ChoiceColor::Red]);
    pub const GREEN: Self = Self::with_symbols(0, &[ChoiceColor::Green]);

    /// A generic amount followed by the printed colored symbols. Repeat
    /// a color for each symbol of that color in the cost.
    pub const fn with_symbols(generic: u32, symbols: &[ChoiceColor]) -> Self {
        let mut cost = Self {
            generic,
            ..Self::ZERO
        };
        let mut i = 0;
        while i < symbols.len() {
            cost.colored[symbols[i].index()] += 1;
            i += 1;
        }
        cost
    }

    /// Alternatives exist only for a declared price. A missing price must not
    /// introduce a free route or promote an alternative to the primary price.
    #[doc(hidden)]
    pub fn options(base: Option<Self>, alternatives: &'static [Self]) -> ManaCostOptions {
        let alternatives = if base.is_some() { alternatives } else { &[] };
        base.into_iter().chain(alternatives.iter().copied())
    }

    pub const ZERO: Self = Self {
        colored: [0; 6],
        generic: 0,
    };
}

/// A card can use its own graveyard casting price while the controller's condition holds.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuardedGraveyardAlternative {
    pub mana: ManaCost,
    pub condition: StatValue,
    /// Mark only a spell cast through this route for its proposed stack-to-graveyard move.
    pub exile_on_graveyard: bool,
}

/// The fixed alternative mana cost, additional life and origin permission for Blitz.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlitzSpec {
    pub mana: ManaCost,
    pub life: u32,
    pub from_graveyard: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl BlitzSpec {
    pub const fn fixed(mana: ManaCost) -> Self {
        Self {
            mana,
            life: 0,
            from_graveyard: false,
        }
    }
}

/// CR 702.96. An overloaded spell has no targets. Its program applies
/// the printed instructions to each matching object on resolution.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OverloadSpec {
    pub mana: ManaCost,
    pub program: &'static [Instruction],
}

/// Casting this spell for its cleave cost removes its bracketed text on the stack.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CleaveSpec {
    pub mana: ManaCost,
    pub x_symbols: u8,
    pub targets: TargetPlan,
    pub program: &'static [Instruction],
}

/// CR 702.113. The printed alternative adds a separate controlled-land target
/// and performs the awaken instructions after the spell's other effects.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AwakenSpec {
    pub mana: ManaCost,
    pub targets: TargetPlan,
    pub program: &'static [Instruction],
}

impl AwakenSpec {
    pub const LAND_TARGET: TargetSpec = TargetSpec::one(TargetRule::your_permanent(LAND_KIND));
    pub const LAND_FORM: AnimationSpec = AnimationSpec {
        creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
        base: Some((0, 0)),
        keywords: Keywords::HASTE,
        ..AnimationSpec::PERMANENT
    };
}

/// CR 702.140. Each way to pay the hybrid symbols is specific to the mutate cost.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MutateSpec {
    pub costs: &'static [ManaCost],
    pub from_graveyard: bool,
}

/// The declared alternative cost and authorized origins of a printed warp ability.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WarpSpec {
    pub mana: ManaCost,
    pub alternatives: &'static [ManaCost],
    pub x_symbols: u8,
    pub life: u32,
    pub from_graveyard: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl WarpSpec {
    pub const fn fixed(mana: ManaCost) -> Self {
        Self {
            mana,
            alternatives: &[],
            x_symbols: 0,
            life: 0,
            from_graveyard: false,
        }
    }
}

/// The alternative mana cost and entry counters of a printed impending ability.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImpendingSpec {
    pub cost: ManaCost,
    pub time_counters: u64,
}

impl ImpendingSpec {
    pub const END_STEP: TriggeredAbility = TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::ImpendingHasTimeCounters,
            event: &TriggerCondition::YOUR_END_STEP,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::RemoveSourceCounterIfAny {
            kind: CounterKind::Time,
            skip: 0,
        }],
    };
}

/// A fixed number of distinct objects, selected by the player paying a cost.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ResolutionObjectCost {
    pub cost: AdditionalCost,
    pub count: u16,
}

/// One way to pay a cost asked for by a resolving spell or ability.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResolutionCost {
    pub mana: ManaCost,
    pub extra_generic: Option<AmountValue>,
    pub life: Option<AmountValue>,
    pub objects: Option<ResolutionObjectCost>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ResolutionCost {
    pub const fn mana(mana: ManaCost) -> Self {
        Self { mana, ..Self::FREE }
    }

    pub const fn generic(amount: AmountValue) -> Self {
        match amount {
            AmountValue::Fixed(n) => Self {
                mana: ManaCost {
                    generic: n as u32,
                    ..ManaCost::ZERO
                },
                ..Self::FREE
            },
            value => Self {
                extra_generic: Some(value),
                ..Self::FREE
            },
        }
    }

    pub const fn life(amount: AmountValue) -> Self {
        Self {
            life: Some(amount),
            ..Self::FREE
        }
    }

    pub const FREE: Self = Self {
        mana: ManaCost::ZERO,
        extra_generic: None,
        life: None,
        objects: None,
    };
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TargetActivationReduction {
    pub rule: TargetRule,
    pub generic: u32,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TargetSpellReduction {
    pub rule: TargetRule,
    pub discount: ManaCost,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TargetSpellIncrease {
    pub rule: TargetRule,
    pub generic: u32,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RevealHandSubtypeCost {
    pub subtype: &'static str,
    pub fallback_generic: u32,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BeholdCastSpec {
    pub subtype: &'static str,
    /// Generic mana paid if the caster declines to behold; zero is optional.
    pub decline_generic: u32,
    /// Casting outside ordinary timing requires actually paying the behold cost.
    pub grants_flash: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub type ManaCostOptions = std::iter::Chain<
    std::option::IntoIter<ManaCost>,
    std::iter::Copied<std::slice::Iter<'static, ManaCost>>,
>;

/// Counter options and fixed amounts for a single simultaneous placement.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CounterPlacementChoice {
    pub options: &'static [CounterKind],
    pub fixed: &'static [(CounterKind, u64)],
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LifePayer {
    Controller,
    EventPlayer,
    /// Save the damage dealer's live or last-known controller as EventPlayer.
    DamageDealer,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrainGain {
    /// “Each opponent loses X life and you gain X life.” Sample X only once.
    SameAmount,
    /// “You gain life equal to the life lost this way.” Include replacements.
    LifeLost,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CounterSubject {
    Targets,
    Related,
    /// The associated spell or ability's current controller, or its last known controller.
    RelatedAbilityController,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaterbendAdditional {
    Required(u32),
    RequiredX,
    Optional(u32),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DamageActor {
    /// The exact permanent or spell from the event packet deals this amount.
    Event(AmountValue),
    /// That object deals damage equal to its own power.
    EventPower,
    /// Use the permanent the source enchants or last enchanted.
    AttachedPower,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiscardAmount {
    Cards(AmountValue),
    /// Each affected player's entire hand, including an empty hand.
    Hand,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiscardResult {
    Count,
    Kinds,
    /// Card types shared by at least two known cards in the committed discard batch.
    SharedKinds,
    /// Sum of known mana values of cards actually discarded.
    ManaValue,
    /// Total and exact public arrivals for Queen Kayla and similar effects.
    Cards,
    /// Count completed discards separately for each player.
    PerPlayer,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DamageExile {
    Creatures,
    Permanents,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DamageMode {
    Normal,
    Unpreventable,
    UnpreventableAtX(u32),
    /// Save actual recipients after prevention and redirection.
    Record(DamageRecord),
    /// Exile qualifying damaged objects if they would die this turn.
    ExileIfDies(DamageExile),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DamageRecord {
    Players,
    Creatures,
    ColorlessCreatures,
    Permanents,
    PermanentSubtype(&'static str),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreaturePowerDamageRecipients {
    /// The ability's original source, only if the same permanent can still be dealt damage.
    AbilitySource,
    OtherCreatures,
    OtherCreaturesAndOpponents,
    TargetGroup(u16),
    /// The source creature is hit even if every target in this group is illegal.
    TargetGroupAndSelf(u16),
}

/// A predicate and one counter quantity in a simultaneous controlled permanent batch.
pub type ControlledPermanentCounterClause = (ControlledPermanentFilter, CounterKind, u32);

/// One clause of a battlefield union. A zero kind mask matches every permanent.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct BattlefieldFilter {
    pub kinds: u16,
    pub relation: CastRelation,
    pub nonland: bool,
    pub tapped: Option<bool>,
    pub without: Keywords,
    pub subtype: Option<&'static str>,
    pub max_mana: u32,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl BattlefieldFilter {
    pub const ANY: Self = Self {
        kinds: 0,
        relation: CastRelation::Any,
        nonland: false,
        tapped: None,
        without: Keywords::NONE,
        subtype: None,
        max_mana: u32::MAX,
    };
    pub const YOURS: Self = Self {
        relation: CastRelation::You,
        ..Self::ANY
    };
    pub const OPPONENTS: Self = Self {
        relation: CastRelation::Opponent,
        ..Self::ANY
    };
    pub const NONLAND: Self = Self {
        nonland: true,
        ..Self::ANY
    };
    pub const CREATURE: Self = Self {
        kinds: CREATURE_KIND,
        ..Self::ANY
    };
    pub const YOUR_CREATURE: Self = Self {
        relation: CastRelation::You,
        ..Self::CREATURE
    };
    pub const OPPOSING_CREATURE: Self = Self {
        relation: CastRelation::Opponent,
        ..Self::CREATURE
    };
    pub const ARTIFACT: Self = Self {
        kinds: ARTIFACT_KIND,
        ..Self::ANY
    };
    pub const ENCHANTMENT: Self = Self {
        kinds: ENCHANTMENT_KIND,
        ..Self::ANY
    };
    pub const LAND: Self = Self {
        kinds: LAND_KIND,
        ..Self::ANY
    };
    pub const CREATURE_OR_PLANESWALKER: Self = Self {
        kinds: CREATURE_KIND | PLANESWALKER_KIND,
        ..Self::ANY
    };
}

/// Select battlefield permanents for an untargeted transformation effect.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct TransformationFilter {
    pub permanents: BattlefieldFilter,
    pub tokens_only: bool,
}

/// One clause of a controlled permanent group. Every listed quality must match.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ControlledPermanentFilter {
    pub all_kinds: u16,
    pub legendary: bool,
    pub subtype: Option<&'static str>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ControlledPermanentFilter {
    pub const ANY: Self = Self {
        all_kinds: 0,
        legendary: false,
        subtype: None,
    };
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BattlefieldGroup {
    /// Match at least one clause, once per permanent, in battlefield order.
    Matching(&'static [BattlefieldFilter]),
    Creatures(&'static [CreatureFilter]),
    /// All creatures and all permanents attached to a creature, as one set.
    CreaturesAndTheirAttachments,
    /// Each clause tests all its kinds, e.g. artifact creatures or Vehicles.
    ControlledPermanents(&'static [ControlledPermanentFilter]),
    /// The player set can depend on a target or event. Zero means all kinds.
    ControlledBy {
        players: PlayerSet,
        kinds: u16,
    },
    /// Exclude only the exact legal targets of the selected group.
    YourCreaturesExceptTargets,
    ControlledCreaturesWithoutKeyword {
        players: PlayerSet,
        keyword: Keywords,
    },
}

impl BattlefieldGroup {
    pub const ARTIFACTS: Self = Self::ControlledBy {
        players: PlayerSet::Each,
        kinds: ARTIFACT_KIND,
    };
    pub const ENCHANTMENTS: Self = Self::ControlledBy {
        players: PlayerSet::Each,
        kinds: ENCHANTMENT_KIND,
    };
    pub const YOUR_LANDS: Self = Self::ControlledBy {
        players: PlayerSet::Controller,
        kinds: LAND_KIND,
    };
    pub const YOUR_PLANESWALKERS: Self = Self::ControlledBy {
        players: PlayerSet::Controller,
        kinds: PLANESWALKER_KIND,
    };
    pub const CREATURES_OR_PLANESWALKERS: Self = Self::ControlledBy {
        players: PlayerSet::Each,
        kinds: CREATURE_KIND | PLANESWALKER_KIND,
    };
    pub const OPPOSING_CREATURES_OR_PLANESWALKERS: Self = Self::ControlledBy {
        players: PlayerSet::Opponent,
        kinds: CREATURE_KIND | PLANESWALKER_KIND,
    };
    pub const OPPOSING_PLANESWALKERS: Self = Self::ControlledBy {
        players: PlayerSet::Opponent,
        kinds: PLANESWALKER_KIND,
    };
    pub const TARGET_PLAYERS_CREATURES: Self = Self::ControlledBy {
        players: PlayerSet::Targeted,
        kinds: CREATURE_KIND,
    };
    pub const NONLAND_PERMANENTS: Self = Self::Matching(&[BattlefieldFilter::NONLAND]);
    pub const CREATURES_WITHOUT_FLYING: Self = Self::Matching(&[BattlefieldFilter {
        without: Keywords::FLYING,
        ..BattlefieldFilter::CREATURE
    }]);
    pub const ATTACKERS: Self = Self::Creatures(&[CreatureFilter {
        attacking: true,
        ..CreatureFilter::ANY
    }]);
    pub const YOUR_ATTACKERS: Self = Self::Creatures(&[CreatureFilter {
        attacking: true,
        ..CreatureFilter::YOURS
    }]);
    pub const OTHER_CREATURES: Self = Self::Creatures(&[CreatureFilter {
        other: true,
        ..CreatureFilter::ANY
    }]);
    pub const OTHER_ATTACKERS: Self = Self::Creatures(&[CreatureFilter {
        other: true,
        attacking: true,
        ..CreatureFilter::ANY
    }]);
    pub const YOUR_CREATURE_TOKENS: Self = Self::Creatures(&[CreatureFilter {
        tokens: Some(true),
        ..CreatureFilter::YOURS
    }]);
    pub const CREATURES: Self = Self::ControlledBy {
        players: PlayerSet::Each,
        kinds: CREATURE_KIND,
    };
    pub const YOUR_CREATURES: Self = Self::ControlledBy {
        players: PlayerSet::Controller,
        kinds: CREATURE_KIND,
    };
    pub const OPPOSING_CREATURES: Self = Self::ControlledBy {
        players: PlayerSet::Opponent,
        kinds: CREATURE_KIND,
    };
    pub const YOUR_OTHER_CREATURES: Self = Self::Creatures(&[CreatureFilter::OTHER_YOURS]);
    pub const YOUR_PERMANENTS: Self = Self::ControlledBy {
        players: PlayerSet::Controller,
        kinds: 0,
    };
}

/// A simultaneous damage batch has a stable traversal order for replacement choices.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupDamagePlayers {
    None,
    BeforePermanents(PlayerSet),
    AfterPermanents(PlayerSet),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BattlefieldGroupEffect {
    /// Sample the stat multiplier once, then apply both changes and the keyword
    /// grant through cleanup. `SourcePower` preserves its sign for this modifier.
    Modify {
        power: i32,
        toughness: i32,
        amount: AmountValue,
        keywords: Keywords,
    },
    Grant(Keywords),
    /// Grant protection from the color chosen earlier in this resolution.
    GrantChosenColorProtection,
    GrantForIncarnation(Keywords),
    GrantUntilNextTurn(Keywords),
    /// These are removable abilities even for flags that normally change the combat rules.
    GrantAbilities(Keywords),
    GrantAndRemember(Keywords),
    GrantTrigger {
        stats: Stats,
        keywords: Keywords,
        ability: u16,
    },
    RemoveKeywords(Keywords),
    RemoveCounters {
        kind: CounterKind,
        amount: u16,
    },
    Tap,
    TapAndSkipNextUntap,
    /// Apply the temporary modifier before attempting to untap this same group.
    ModifyThenUntap {
        stats: Stats,
        keywords: Keywords,
    },
    /// Any follow-up uses the same recipients, even when untapping changes their characteristics.
    Untap {
        power: i32,
        toughness: i32,
        keywords: Keywords,
    },
    /// Each qualifying permanent deals its own power to the selected target.
    DealPowerDamageToTarget,
    /// Each permanent and listed player takes one hit. Damage to a target
    /// already in that group is added to the same hit before prevention.
    Damage {
        amount: AmountValue,
        players: GroupDamagePlayers,
        target_amount: i32,
        exile_if_dies: Option<DamageExile>,
    },
    AddCounters {
        kind: CounterKind,
        amount: AmountValue,
        remember: bool,
    },
    DoubleEachCounter,
    DoubleCounters(CounterKind),
    Regenerate,
    Destroy,
    Exile,
    /// Save the actual exiled card incarnations for ScheduleStepWithExiledResult.
    ExileAndRemember,
    ReturnToHand,
    /// Return only group members whose live toughness is strictly below the
    /// toughness recorded before the actual sacrifice.
    ReturnToHandBelowSacrificedToughness,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl BattlefieldGroupEffect {
    /// Give each current recipient its own instance of a triggered ability through cleanup.
    pub const fn grant_trigger(ability: u16) -> Self {
        Self::GrantTrigger {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
            ability,
        }
    }

    pub const UNTAP: Self = Self::Untap {
        power: 0,
        toughness: 0,
        keywords: Keywords::NONE,
    };
}

/// Exile up to the entrant's chosen X own graveyard cards before its entry counters.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntryExileCountersSpec {
    pub filter: SearchFilter,
    pub kind: CounterKind,
    pub per_card: u16,
}

/// Optional processor payment as this enters, followed by fixed entry counters.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntryProcessorSpec {
    pub amount: u16,
    pub kind: CounterKind,
    pub counters: u16,
}

/// CR702.82: sacrifice any number of controlled permanents of these kinds as this enters.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DevourSpec {
    pub kinds: u16,
    pub counters_per_permanent: u16,
}

/// Non-targeted copiable blueprint selection before an entrant’s other entry replacements.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntryCopySpec {
    /// Used only when selecting a battlefield blueprint.
    pub filters: &'static [BattlefieldFilter],
    pub optional: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryCopySource {
    Battlefield,
    /// Add the specified copiable trigger template to the selected blueprint.
    BattlefieldWithTrigger {
        ability: u16,
    },
    /// A battlefield copy keeps the embalm exceptions only for an actual embalmed entrant.
    BattlefieldWithEmbalmExceptions,
    /// Optional copy of a battlefield blueprint if the entrant's controller attacked this turn.
    BattlefieldAfterAttacking,
    /// Copy a battlefield blueprint and also freeze that donor's current
    /// counters as additional, noncopiable counters for the entrant.
    BattlefieldWithCounters,
    /// Capture the entrant's chosen X as additional, noncopiable counters
    /// before applying the donor's own entry abilities with their separate X.
    BattlefieldWithXCounters(CounterKind),
    /// Grant copiable keywords and noncopiable counters if the resulting entrant is a creature.
    BattlefieldWithCreatureCopyBonus {
        keywords: Keywords,
        plus_one_counters: u16,
    },
    /// Copy a battlefield blueprint and add one noncopiable entry counter if
    /// the entrant and the chosen permanent have the same controller.
    BattlefieldWithControlledCounter(CounterKind),
    /// Extra noncopiable counters from independent tests of the prospective entrant.
    BattlefieldWithTypeCounters(&'static [TypeEntryCounter]),
    /// Filter the live battlefield blueprint by the entrant's actual cast
    /// payment. An uncast entrant or spell copy has zero mana spent.
    BattlefieldAtMostManaSpent,
    /// Select a creature card in any graveyard, then use the linked trigger template.
    GraveyardCreature {
        exile_trigger: u16,
    },
    /// Select a creature card in either graveyard and leave it there.
    GraveyardCreatureUnlinked,
    /// Select a land card from either graveyard without moving it.
    GraveyardLand {
        tapped: bool,
    },
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntryCopyOptions {
    pub source: EntryCopySource,
    pub name: Option<&'static str>,
    pub exceptions: CopyExceptions,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl EntryCopyOptions {
    pub const DEFAULT: Self = Self {
        source: EntryCopySource::Battlefield,
        name: None,
        exceptions: CopyExceptions::NONE,
    };
}

/// Events watched by source-independent, turn-duration delayed abilities.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum TurnCallbackEvent {
    Attack,
    /// One event for a declaration with nontoken attackers, retaining those exact attackers.
    NontokenAttackDeclaration,
    /// One event per creature declared attacking by either player.
    AnyCreatureAttacks,
    /// One event for each creature actually declared as a blocker.
    AnyCreatureBlocks,
    SpellCast,
    /// The controller's committed spells with this effective subtype through the current turn.
    SpellCastSubtypeThisTurn(&'static str),
    /// The controller's committed instant and sorcery casts through the current turn.
    InstantSorceryCastThisTurn,
    SpellCastManaValueAtLeast(u64),
    /// The first cast this turn matching any name remembered by the linked ability.
    FirstCastWithLinkedName,
    NoncreatureCast,
    CreatureEntry,
    /// A separate delayed trigger for every creature entering under either player.
    AnyCreatureEntry,
    /// Each permanent of any listed kind entering under this delayed ability’s controller.
    ControlledPermanentEntry(u16),
    /// One event for each actual creature death, including simultaneous deaths.
    AnyCreatureDeath,
    ControlledCreatureDeath,
    ControlledNontokenCreatureDeath,
    OpponentCreatureDealtDamage,
    ControlledCreatureCombatDamagePlayerOrPlaneswalker,
    /// Once per damaged player and simultaneous batch of controlled creatures with these keywords.
    ControlledCreatureCombatDamagePlayerCohort(Keywords),
    NamedCreatureCombatDamagePlayer(crate::CardName),
    /// Each controlled creature dealing positive combat damage to any actual player.
    ControlledCreatureCombatDamageAnyPlayer,
    ControlledCreatureCombatDamagePlayer(crate::engine::Player),
    /// Each positive combat hit on a player by a controlled creature at or below this power.
    ControlledCreatureCombatDamagePlayerPowerAtMost(i32),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Quantity frozen at the triggering cast, independently of later spells/copies.
pub enum SpellCopyCount {
    Fixed(u16),
    /// Storm counts spells cast by every player before this one.
    EarlierSpellsThisTurn,
    /// Only the caster's earlier instants and sorceries, sampled at cast time.
    EarlierInstantsAndSorceries,
    ChosenX,
    RangedSacrifices,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CapturedSpellModification {
    None,
    /// Add a copiable card type on the stack and the resulting permanent.
    AddType(PermanentType),
    OriginalAndCopies(Keywords),
    Nonlegendary,
    NonlegendaryWithStartingLoyalty(u64),
    PermanentHaste,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorValue {
    Fixed(u8),
    Chosen,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CombatRequirement {
    Attack,
    Block,
    AttackOrBlock,
    BlockEventAttacker,
    /// Block the exact source creature in this combat if able.
    BlockSource,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CombatRequirementDuration {
    ThisTurn,
    ThisCombat,
}

/// References to the printed abilities below one instance of Backup.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BackupGrants {
    pub keywords: Keywords,
    pub triggers: &'static [u16],
    pub activations: &'static [u16],
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl BackupGrants {
    pub const NONE: Self = Self {
        keywords: Keywords::NONE,
        triggers: &[],
        activations: &[],
    };
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiscardCount {
    /// The player chooses any number, including zero.
    Any,
    /// The player chooses zero through the resolved maximum.
    UpTo(AmountValue),
}

/// A single optional sacrifice can supply a value from the permanent
/// just before it left. A following reflexive trigger receives its own copy.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SacrificeValue {
    None,
    ManaValue,
    CardTypes,
    Power { double_for: Option<&'static str> },
}

/// Decides whether an optional block can be offered as it starts resolving.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionalCondition {
    /// A normal "may" checks the first substantive action, including any draw.
    FirstInstruction,
    /// The optional action includes a draw preceded by another instruction.
    CanDraw,
    LibraryNotEmpty,
    TargetGroupsPresent(&'static [u16]),
    TargetIsEquipped(u16),
    ExchangePlayerLifeTotals(u16),
    SourceCanExchangeWithCastSpell,
    /// Offer a life gain as a cost (CR 118.12 and 119.7).
    CanGainLife,
    SourceInZone(TargetZone),
    DepartedSourceInGraveyardOrExile,
    SourceCanFightEventCreature,
    TransformableSource,
    TransformableEnteringPermanent,
    EventPermanentOnBattlefield,
    EventCardCanReturnFromGraveyard,
    EventEquipmentCanAttach,
    EnteringEquipmentCanAttachToTarget,
    AttachmentEventLive,
    CombatDamageDealerOnBattlefield,
    RememberedExiledCreature,
    CopyRelatedTriggeredAbility,
}

/// Who may use an exiled card. Each player's own card and the controller's
/// permission to play someone else's card are independent of the library chosen.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExileRecipient {
    Owner,
    Player(PlayerSet),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExileAccess {
    Play,
    Lands,
    Cast,
    CastMatching(ExileCastColor),
}

/// Any color still requires colorless mana for a colorless symbol.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExilePayment {
    Normal,
    AnyColor,
    AnyType,
    LifeInsteadOfMana,
    FreeForSubtype(&'static str),
}

/// A relative deadline is bound to the turn and controller at resolution.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExileWindow {
    ThisTurn,
    ThroughNextTurn,
    UntilNextEndStep,
    WhileExiled,
    AfterCastingSpell,
    AfterAttackingWith(&'static str),
    WhileControlling(&'static str),
    WhileSourceControlled,
    UntilSourceExilesAnother,
    SourceLoreTurns,
}

/// Permission for each exact exile. Limited shared allowances and casting
/// during resolution have separate rules.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExileGrant {
    pub recipient: ExileRecipient,
    pub access: ExileAccess,
    pub payment: ExilePayment,
    pub window: ExileWindow,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ExileGrant {
    pub const fn play(window: ExileWindow) -> Self {
        Self {
            recipient: ExileRecipient::Player(PlayerSet::Controller),
            access: ExileAccess::Play,
            payment: ExilePayment::Normal,
            window,
        }
    }

    pub const fn cast(window: ExileWindow) -> Self {
        Self {
            access: ExileAccess::Cast,
            ..Self::play(window)
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibraryExile {
    Only,
    Remember,
    Append,
    /// Also record successful exiles against this exact source and ability.
    Link,
    Grant(ExileGrant),
    /// The controller may play each card this turn without paying its mana cost.
    PlayFreeThisTurn,
    /// Cast only noncreature spells this turn without paying their mana costs.
    CastNoncreatureFreeThisTurn,
}

/// Optional bookkeeping for a single exile-until-leaves transaction.
/// The normal return always belongs to the exact source and ability origin.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExileFollowUp {
    None,
    /// Record every physical card that actually arrived in exile.
    RememberResult,
    /// Register the arrivals for a linked ability pair.
    Link(u16),
    /// Watch for an actual return under the specified controller.
    ReturnTrigger(u16),
    /// Remember this ability's older exiles only if this event exiled a creature.
    RememberPrior,
    /// Count exiled creatures by their last power on the battlefield.
    CountPowerAtMost(i32),
}

/// A named player shuffles even if no cards move. Owners are determined
/// from the exact legal cards selected for the move.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShuffleLibrary {
    Controller,
    Target(u16),
    Owners,
}

/// One simultaneous move of the exact surviving targets. Destruction
/// follows its own replacement rules, including regeneration and shields.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetMove {
    Destroy {
        regenerate: bool,
    },
    Exile,
    ExileLinked,
    /// "If it was" checks the target. "Exiled this way" checks the outcome.
    ExileCounting {
        kinds: u16,
        require_exile: bool,
    },
    Hand,
    /// Count physical cards that reach the resolving object's controller's hand.
    HandCountedForController,
    /// Record the first surviving card target's mana value as MovedCount
    /// before trying to return it to hand, even if the move is replaced.
    HandRememberTargetManaValue,
    /// Also bar each owner's spells sharing the target's battlefield name
    /// until the resolving controller's next turn.
    HandProhibitNameUntilNextTurn,
    Battlefield(ReturnSpec),
}

/// How an ability selects an entry in its printed list of legal mode combinations.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModeSelection {
    Choose,
    /// Entry zero declines the trigger. No ability remains on the stack.
    MayDecline,
    /// Roll uniformly among legal choices before targets. Copies keep the result.
    Random,
    Once,
    OncePerTurn,
    /// Counts are the number of printed modes selected by each combination.
    UpToX(&'static [u8]),
    /// Capture the limit as the ability triggers, independently of the spell's X.
    UpToStat {
        counts: &'static [u8],
        maximum: StatValue,
    },
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibraryPosition {
    /// One-based position. A short library receives the card on the bottom.
    FromTop(u16),
    Bottom,
}

impl LibraryPosition {
    pub const TOP: Self = Self::FromTop(1);
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnerLibraryChoice {
    /// The target's owner chooses the position in their library.
    TopOrBottom,
    /// The resolving spell or ability's controller chooses the position in the target's owner's library.
    ControllerChoosesTopOrBottom,
    SecondOrBottom,
    /// Deal damage to the owner only if they put the card on top.
    TopOrBottomWithDamage(u16),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LibraryArrangement {
    #[default]
    Scry,
    Surveil,
    /// Count the surveilled cards left on top.
    RememberSurveilKept,
    ReturnSurveilledByLifeGained,
    ReturnSurveilledNoncreatureNonland,
}

/// A printed equip ability. Other attachment effects use AttachSource and
/// do not qualify for equip costs, restricted mana, or first-equip tracking.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EquipMode {
    Standard,
    /// Treat the targeted planeswalker as a creature for this attachment.
    Planeswalker,
    /// A card may be discarded instead of paying the printed mana cost.
    DiscardAlternative,
    /// Pay life equal to the number of cards in the activating player's hand.
    LifeForHand,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Instruction {
    /// Put this many +1/+1 counters on the exact source if it has none.
    Adapt(u16),
    /// The next Adapt of the legal target this turn ignores its +1/+1 counters.
    GrantNextAdaptIgnoringCounters,
    /// Roll a simultaneous numerical group using owned game randomness.
    RollDice(DiceRollSpec),
    /// Branch on the highest retained, modified result of the current roll or its trigger.
    IfDieResult {
        minimum: i64,
        maximum: i64,
        skip: usize,
    },
    /// Repeat the most recent roll instruction in this resolution if its controller chooses.
    MayRollAgain,
    CounterOpponentsCounted,
    /// The opponent first selects stack items, then pays the total cost.
    /// Counter the unpaid spells and abilities as a single event.
    /// Exile all other spells and counter the counterable abilities on the stack.
    ExileSpellsAndCounterAbilities,
    CounterOpponentsUnlessPayEach(u32),
    /// This source deals the targeted spell's current mana value to that spell's controller.
    DamageTargetSpellControllerItsManaValue,
    ReturnToHandCounted,
    DrawChosenCreatureType,
    GrantChosenCreatureTypeKeywords {
        other: bool,
        keywords: Keywords,
    },
    RemoveAbilities {
        subject: Subject,
        duration: AnimationDuration,
    },
    /// Remove abilities from surviving targets and set base stats only on those currently creatures.
    RemoveAbilitiesAndSetCreatureBaseUntilNextTurn {
        power: i128,
        toughness: i128,
    },
    /// Remove the abilities of the selected players' exact current creatures.
    RemovePlayerCreatureAbilities {
        players: PlayerSet,
        duration: AnimationDuration,
    },
    /// Apply one form to the selected players' creatures as they exist at resolution.
    ChangePlayerCreatureForm {
        players: PlayerSet,
        spec: &'static AnimationSpec,
        colors: Option<u8>,
        remove_abilities: bool,
    },
    SetPlayerCreatureCharacteristics {
        players: PlayerSet,
        additional_types: &'static [&'static str],
        power: i32,
        toughness: i32,
        remove_abilities: bool,
    },
    /// Grow the exact current attack/block event creature by its absolute stat difference.
    GrowEventPowerToughnessDifference,
    ChooseColor,
    ChooseCardType,
    /// Choose among these types on resolution, before looking at any cards.
    ChooseCardTypeFrom(&'static [CardTypeChoice]),
    /// Choose a permanent type on resolution, then destroy that entire group at once.
    DestroyAllOfChosenPermanentType(&'static [PermanentType]),
    /// Choose a number on resolution, then simultaneously destroy creatures with at least that power.
    ChooseNumberDestroyPowerAtLeast {
        minimum: u16,
        maximum: u16,
    },
    /// Each player chooses and simultaneously sacrifices this many creatures, if able.
    ChooseNumberEachPlayerSacrificesCreatures {
        minimum: u16,
        maximum: u16,
    },
    /// Each player sacrifices one matching permanent. Players unable to do so then discard.
    EachPlayerSacrificesOneOfKindsElseDiscards(u16),
    /// Require exactly this many graveyard exiles and skip the failure instructions on payment.
    ExileGraveyardCardsThenSkip {
        amount: u16,
        skip: usize,
    },
    /// Require exactly this many exiles of own graveyard cards of the specified kinds.
    ExileGraveyardCardsOfKindsThenSkip {
        kinds: u16,
        amount: u16,
        skip: usize,
    },
    DestroyCreaturesWithPowerAtLeast(u16),
    DestroyCreaturesWithToughnessAtLeast(i32),
    DestroyCreaturesWithPowerAtMost(i32),
    /// Apply an exact layer-seven switch through cleanup.
    SwitchPowerToughnessUntilEndOfTurn(Subject),
    SetColors {
        subject: Subject,
        colors: ColorValue,
        duration: AnimationDuration,
    },
    /// Give the exact subjects one additional instance of toxic.
    GrantToxic {
        subject: Subject,
        amount: u32,
        duration: AnimationDuration,
    },
    /// Sample other controlled creatures with toxic, then give that cohort more toxic.
    GrantToxicToOtherControlledToxicCreatures {
        amount: u32,
        duration: AnimationDuration,
    },
    /// Grant hexproof from the chosen color to the exact subjects until cleanup.
    GrantChosenColorHexproof(Subject),
    /// This turn the exact subjects cannot be blocked by creatures of the chosen color.
    CannotBeBlockedByChosenColor(Subject),
    OnlyBlockedBySubtypeThisTurn {
        subject: Subject,
        subtype: &'static str,
    },
    /// A live blocker restriction for creatures controlled by these players until cleanup.
    ControlledCreaturesCannotBeBlockedThisTurn(PlayerSet),
    /// This turn creatures with this subtype cannot block the exact subjects.
    CannotBeBlockedBySubtype {
        subject: Subject,
        subtype: &'static str,
    },
    /// Continue only while the surviving target creature has a positive toxic value.
    IfTargetHasToxic {
        skip: usize,
    },
    /// Each leading marker makes one printed colored symbol payable with two life.
    PhyrexianActivationCost(ChoiceColor),
    /// Marks the printed waterbend component of an activation cost.
    WaterbendCost(u16),
    /// A variable generic activation cost paid by waterbending.
    WaterbendXCost {
        minimum: u32,
    },
    IfWaterbendPaid {
        skip: usize,
    },
    MayPayWaterbend {
        amount: u32,
        unpaid_skip: usize,
    },
    CounterRelatedUnlessWaterbend(u32),
    /// Exile one noncreature, nonland card from the selected player's graveyard.
    ExileTargetGraveyardForWaterbend,
    /// Each generic mana of this ability’s adjusted activation cost can be paid
    /// by tapping an untapped creature the activating player controls.
    TapCreaturesForActivationMana,
    /// Definition-only header: the activating player pays these counters.
    ActivationPlayerCounterCost(PlayerCounterCost),
    /// Definition-only marker: exert the exact permanent as an activation cost.
    ExertCost,
    ResolveEnlistBonus,
    /// Increase the exact source permanent to this Class level.
    GainClassLevel(u8),
    /// Create a Jace token if none is controlled; replacements finish before empower.
    EnsureJaceToken,
    /// Put loyalty counters on a chosen controlled Jace planeswalker token.
    EmpowerJace(AmountValue),
    /// First half of amass: create an Army only if none is controlled.
    EnsureArmy {
        player: PlayerSet,
        token: Card,
    },
    /// Choose the Army after token creation, put counters on it, and add the subtype.
    /// `remember` saves the exact Army even if it receives no counters.
    Amass {
        player: PlayerSet,
        amount: AmountValue,
        subtype: &'static [&'static str; 1],
        remember: bool,
    },
    /// The Army remembered by amass deals its power as damage to each non-Army creature.
    DamageNonArmiesFromAmassedArmy,
    DrawIfTargetController,
    DrawChosenCreatureToxic,
    /// End a spell's effects by offering to encode its physical card on a controlled creature.
    Cipher {
        ability: u16,
    },
    /// Cast a copy of the exact card that granted this combat damage trigger.
    CastEncodedCopy,
    /// Draw for the target's controller if it was not attacking at resolution.
    DrawTargetControllerIfNotAttacking,
    /// Use the target controller and damage history captured at resolution start.
    DrawTargetControllerIfUndamaged(u16),
    /// Draw if the target was legendary and had any of the given kinds at resolution.
    DrawIfTargetLegendaryKind(u16),
    /// Real nonmana variable activation cost; amount is declared before payment.
    /// The exact activating card must remain available to reveal from its owner's hand.
    RevealHandSourceCost,
    SourceCounterCost {
        kind: CounterKind,
    },
    /// Remove every counter of this kind from the exact source when paying the activation.
    AllSourceCounterCost {
        kind: CounterKind,
    },
    /// Mandatory untargeted resolution payment, then draw only if paid.
    RemoveCreatureCounterThenDraw,
    /// Optionally pay one counter of any kind from a controlled permanent.
    /// Declining or having no eligible counter skips the unpaid branch.
    MayRemoveCounterFromControlledPermanent {
        bearer_kinds: u16,
        skip: usize,
    },
    /// One simultaneous creation event, with all original recipes frozen first.
    CopyControlledNontokenCreaturesNonlegendary,
    /// Simultaneously copy each other controlled nonland permanent.
    CopyOtherControlledNonlands,
    /// Simultaneously create one copy per token the controller has on the battlefield.
    CopyControlledTokens,
    /// A nonlegendary copy of the equipped creature gains independent permanent keywords.
    CreateNonlegendaryEquippedCopyWithKeywords(Keywords),
    CopyTargetPlayersCreaturesWithConditionalSacrifice,
    /// Freeze all creatures controlled by the one targeted player, then create
    /// a simultaneous token copy of each with the same copiable exceptions.
    CopyTargetPlayersCreaturesWithExceptions(CopyExceptions),
    /// Create one nonlegendary copy and remember whether any actual result is an Aura.
    CreateNonlegendaryCopyRecordAura(Subject),
    /// Create one nonlegendary Reflection copy with copiable haste.
    CreateReflectionCopy(Subject),
    /// Sacrifice all controlled permanents with this live subtype in one event.
    SacrificeControlledSubtype(&'static str),
    RevealTopDrawIfArtifact,
    /// Reveal exactly these top cards, putting matches for the chosen name into hand.
    RevealNamedTopToHandOthersToGraveyard(u16),
    /// Reveal the full prefix. Move all matches to hand and the rest to the graveyard.
    RevealTopToHandOthersToGraveyard {
        amount: u16,
        filter: LibrarySelectionFilter,
    },
    RevealTopDrawIf(LibrarySelectionFilter),
    /// Reveal the top card to everyone, then skip on an empty library or a name mismatch.
    RevealTopIfChosenName {
        skip: usize,
    },
    /// Reveal the top card in place and transform the exact source when it qualifies.
    RevealTopTransformSourceIf(LibrarySelectionFilter),
    RevealTopMoveIfPermanent,
    /// Reveal the exact top card. Put a land onto the battlefield, or put another card into hand.
    RevealTopLandToBattlefieldElseHand,
    /// Reveal the exact top card and capture its characteristics if it is a creature.
    RevealTopRememberCreatureStats,
    /// Reveal in place and save the card's mana value as MovedCount, or zero if empty.
    RevealTopRememberManaValue,
    /// Publicly reveal and remember each player's current library top in APNAP order.
    RevealEachLibraryTop,
    /// Move the exact revealed cards still in their libraries as a single batch.
    PutRememberedLibraryCardsIntoGraveyards,
    /// Publicly reveal the top card and move it to hand if it matches.
    RevealTopMoveIf(LibrarySelectionFilter),
    /// Publicly reveal the top card. Put a match into hand; otherwise offer to bottom it.
    RevealTopMoveIfElseMayBottom(LibrarySelectionFilter),
    /// Each player reveals one card per nonland permanent they control. Deploy
    /// the revealed permanents together, then move the remainder to the graveyard.
    RevealEachTopForNonlandPermanents,
    /// Reveal a library prefix, put all lands in tapped, then bottom the nonlands in random order.
    RevealTopLandsToBattlefieldTapped(AmountValue),
    /// Untap the exact live permanents put onto the battlefield by the remembered zone move.
    UntapRememberedMovedPermanents,
    /// Privately look at the exact top card. An eligible reveal supplies mana
    /// in its colors before putting that card into hand.
    LookTopMayRevealForManaThenHand {
        minimum_colored_symbols: u16,
        amount: u32,
    },
    /// Reveal the controller’s top card. The indicated player loses life.
    RevealTopToHandLoseManaValue(PlayerSet),
    /// Reveal the controller's current top in place and gain life equal to its mana value.
    RevealTopGainManaValue,
    /// Sample the revealed card's mana value for both the opponent's loss and your gain.
    RevealTopToHandDrainManaValue,
    /// Both legal targets reveal their top cards, lose life from the other
    /// reveal, and take the exact revealed cards into their hands.
    RevealTargetTopsToHandLoseOtherManaValue,
    ExileSourceReturnTransformed {
        counter: CounterKind,
    },
    /// Exile the exact battlefield source, then return that physical card if the
    /// exile actually occurred. The resolving player is the default controller.
    ExileBattlefieldSourceReturn {
        transformed: bool,
        under_owner: bool,
    },
    /// Return the exact exiled source to its owner with the specified entry status.
    ExileBattlefieldSourceReturnToOwner(SourceReturnState),
    /// Exile the exact battlefield source and return it under the ability controller's opponent.
    ExileBattlefieldSourceReturnToOpponent,
    /// Return the exact physical source from its owner's graveyard back face up.
    ReturnGraveyardSourceTransformed,
    /// Return the exact death receipt transformed under its owner’s control.
    ReturnDepartedSourceTransformed,
    /// Return the source from its exact public departure transformed under the resolving controller.
    ReturnDepartedSourceTransformedUnderControl,
    /// Return the exact card that left the battlefield for a graveyard,
    /// tapped and back face up under its owner's control.
    ReturnDepartedSourceTransformedTapped {
        counters: &'static [(CounterKind, u64)],
    },
    /// Return the exact source incarnation exiled as an activation cost, transformed.
    ReturnCraftedSourceTransformed,
    /// Privately exile top cards; paid play remains conditional on a current subtype.
    ExileOpponentTopFaceDownPlayX,
    /// Independent, permanent exact-exile play permission for captured players.
    ExileLibraryTopFaceDownPlay {
        library: PlayerSet,
        beneficiary: PlayerSet,
        amount: u16,
        spend_any_mana: bool,
    },
    /// Exile every card above the retained bottom of each library in one face-down event.
    ExileEachLibraryExceptBottomFaceDown(u16),
    /// Move these libraries to one opaque exile batch without a look permission.
    ExileLibrariesFaceDown(PlayerSet),
    ExileTopFaceDownPlay {
        amount: u16,
        subtype: &'static str,
    },
    ExileTopPlayBoostSourceIfSubtype {
        subtype: &'static str,
        power: i32,
        toughness: i32,
    },
    /// First program header: a homogeneous optional target bound from the packet.
    UpToTargets(AmountValue),
    OfferMiracleCast(ManaCost),
    CopyRevealedDrawMayCast {
        generic_reduction: u32,
    },
    /// Offer the exact card exiled by the discard replacement for this cost.
    OfferMadnessCast(ManaCost),
    /// Offer that exact card for its alternate cost with one generic X.
    OfferMadnessCastWithX(ManaCost),
    /// Resolve the receipt of a selected granted Madness replacement.
    OfferGrantedMadnessCast,
    Cascade,
    /// Exile the exact triggering spell if present. Its caster exiles through a
    /// shared card type, may cast that hit free, and randomly bottoms the rest.
    ExileCastSpellThenCastSharedType,
    /// Exile to a legendary nonland below the triggering spell's mana value.
    ExileUntilLesserLegendaryCastFree,
    /// Use the triggering spell's stack mana value. Grant the exact exiled hit until cleanup.
    ExileUntilLesserInstantSorceryCastFreeThisTurn,
    /// Exile until a nonland card at or below this value; cast it or take it.
    Discover(AmountValue),
    /// Use the target spell's stack mana value, even if the counter is prohibited.
    CounterTargetThenDiscover,
    /// The targeted spell's controller mills one to three at random, then may cast
    /// the first differently named nonland from their library without paying its mana cost.
    CounterTargetThenMillAndCastDifferentName,
    /// Its owner discovers using the target's battlefield mana value before shuffling it in.
    ShuffleTargetThenDiscover,
    Paradigm {
        ability: u16,
    },
    CastParadigmCopy,
    /// Lose the frozen mana value of the originally legal target card, after movement.
    LoseLifeTargetCardManaValue(PlayerSet),
    LoseLifeTargetController(u16),
    DamageTargetController(u16),
    /// Each permanent of the specified subtype controlled by the resolving player
    /// deals the amount to the exact permanent captured by the event.
    ControlledSubtypeDealsDamageToEventObject {
        subtype: &'static str,
        amount: u16,
    },
    ExileUntilManaValueCastFree(u16),
    PrepareSource,
    PrepareControlledCreatures,
    ChooseLandCardName,
    ChooseCardName {
        nonland: bool,
    },
    ChooseNonbasicCardName,
    ChooseArtifactCardName,
    ChooseCreatureCardName,
    ChooseNonartifactNonlandCardName,
    ExileTargetNamedCards {
        maximum: u16,
    },
    /// Uncapped named search.
    ExileAnyNumberTargetNamedCards,
    /// Same uncapped search, drawing for each actual hand exile.
    ExileAnyNumberTargetNamedCardsAndReplaceHand,
    ExileTargetNamedCardsAndReplaceHand {
        maximum: u16,
    },
    /// Uncapped named search; the searched player creates one token per actual hand exile.
    ExileTargetNamedCardsCreateHandExileTokens(Card),
    /// Exile the exact target, then search its controller's zones by its prior rules name.
    ExileTargetAndSearchItsController {
        draw_for_hand: bool,
    },
    /// Exile the permanent, then search its former controller's zones by the
    /// exiled card's name only if that card has the given subtype in exile.
    ExileTargetAndSearchControllerIfExiledSubtype(&'static str),
    /// Optionally move exactly this many opposing cards from exile to their owners' graveyards.
    MayProcessExiled {
        amount: u16,
        skip: usize,
    },
    /// Counter the target spell, then search its controller's zones using its stack name.
    /// The player draws for the cards actually exiled from their hand.
    CounterSpellThenSearchItsController,
    /// Capture the actual spell name and controller, then check the caster's
    /// graveyard card types after attempting the counter.
    CounterSpellThenSearchItsControllerIfGraveyardTypes(u8),
    /// Search the selected target player's zones for either name of the exact
    /// card successfully exiled by a preceding instruction.
    SearchTargetPlayerForRememberedExileName,
    /// Exile an opponent's graveyard target, then optionally exile other cards with that name.
    ExileGraveTargetAndRememberSameNameSearch,
    /// Exile the exact graveyard target, then find any number sharing a name in the controller's library.
    ExileGraveTargetAndSearchOwnLibraryForSameName,
    /// Share a single play, with any color of mana, until the controller loses the source.
    GrantRememberedPlayWhileSourceControlled,
    Prepare {
        subject: Subject,
    },
    Unprepare {
        subject: Subject,
    },
    CreateTokenChoice(&'static [Card]),
    /// Choose a keyword during resolution for the current exact subjects.
    ChooseGrantKeywords {
        subject: Subject,
        choices: &'static [Keywords],
    },
    ChooseGrantKeywordsToSourceAndTargets(&'static [Keywords]),
    ChooseSourceCounterKind(&'static [CounterKind]),
    /// Add one chosen counter and all fixed counters to the surviving target in one event.
    ChooseTargetCounterKindToPut(&'static CounterPlacementChoice),
    /// Assign one counter of each kind among your creatures to the exact remembered entrants.
    DistributeCreatureCounterKindsToRememberedEntrants,
    ChooseCounterKindForEachRememberedEntrant(&'static [CounterKind]),
    /// Resolve a single mandatory placement on one actual entrant from the captured batch.
    ChooseEntryResultCounter(CounterKind),
    /// Choose one counter kind to put on the exact successful entrant.
    ChooseCounterKindForEntryResult(&'static [CounterKind]),
    /// Choose one kind already on an exact surviving permanent target, then add one.
    ChooseTargetExistingCounterKindToPut,
    /// Choose separately for each kind already on the target whether to add or remove one.
    AdjustEachTargetCounterKind,
    /// Set the source's color and grant it hexproof from the chosen color this turn.
    ChooseSourceColorAndHexproof,
    /// Choose one or more colors. The surviving targets become those colors through cleanup.
    ChooseTargetColorsUntilEndTurn,
    PlayHideawayIfCoven,
    /// Play an exact linked Hideaway card while this instruction is resolving.
    PlayHideaway,
    ExileHandCardCopy,
    /// Exile the current hand and draw its frozen size, retaining exact exile results.
    ExileHandDraw,
    /// A later instruction grants permission for the remembered, still-exiled cards.
    GrantExiled(ExileGrant),
    /// Use this ability's exact, still-exiled source cohort as the next exile result.
    RememberSourceLinkedExiles,
    /// Allow a single ordinary instant or sorcery cast from the exact remembered
    /// exiles through the end of the controller's next turn.
    GrantRememberedExileSpellAllowance,
    /// One exact remembered creature spell without its mana cost this turn.
    GrantRememberedExileFreeCreatureAllowance,
    /// One creature spell from this source ability's current linked exiles, free this turn.
    GrantLinkedExileFreeCreatureAllowance,
    /// Cast one of the remembered cards this turn with a graveyard replacement on that chosen route.
    GrantRememberedExileCastThenExile,
    /// One exact remembered cast this turn, with any type of mana and graveyard redirection.
    GrantRememberedExileAnyTypeCastThenExile,
    /// Allow one ordinary play from the remembered exile batch until your next end step.
    GrantRememberedExilePlayAllowanceUntilNextEndStep,
    /// Share a finite number of plays among the exact exiles of this resolution.
    GrantLimitedExilePlays {
        limit: u16,
        next_turn: bool,
        life_instead_of_mana: bool,
    },
    /// Each affected player's next draw this turn exiles their top card with play permission.
    ReplaceNextDrawWithTopExilePlay(PlayerSet),
    ExileEachTopWithCollectionCounter,
    /// Exile one batch from the indicated libraries. Only successful exiles
    /// can become remembered results, linked cards or play permissions.
    ExileTopLibrary {
        players: PlayerSet,
        amount: AmountValue,
        result: LibraryExile,
    },
    /// Branch on an actual land or nonland exile in the remembered library batch.
    IfExiledLibraryCard {
        land: bool,
        skip: usize,
    },
    /// Put counters on the physical cards still in the exact exile batch remembered by this effect.
    PutCountersOnRememberedExiles {
        kind: CounterKind,
        amount: u16,
    },
    /// Optionally move one owned card in exile with this counter to hand.
    MayReturnOwnedCounteredExileToHand(CounterKind),
    ReturnOwnedCounteredExileToHand(CounterKind),
    /// Reveal the top two, then an opponent chooses which enters the hand.
    OpponentChoosesRevealedTopTwo(CounterKind),
    /// Choose one of these public exiles to play with color flexibility through the end of your next turn.
    ChooseExileForAnyColorPlayThroughNextTurn {
        owner: PlayerSet,
    },
    /// Branch on the first exact remembered exile's card types in exile.
    IfRememberedExileCardKind {
        kinds: u16,
        skip: usize,
    },
    /// Test the first actual, still-present exiled card using its current characteristics.
    IfRememberedExileMatches {
        filter: LibrarySelectionFilter,
        skip: usize,
    },
    /// Exile each library's top card and offer free plays of the controller's
    /// own result and the strictly lower mana-value results through cleanup.
    ExileEachTopPlayOwnAndLesserFree,
    SearchDifferentNames(SearchSpec),
    /// Defer the shuffle until further instructions finish assigning the search results.
    SearchDifferentNamesWithoutShuffle(SearchSpec),
    /// Privately select cards with pairwise different effective powers.
    SearchDistinctPowers(SearchSpec),
    /// One search for up to one card in each of two roles; reveal both into hand.
    SearchTwoQualitiesToHand(&'static [SearchFilter; 2]),
    /// Distinct-name search capped by the triggering entry's chosen X.
    SearchDifferentNamesChosenX(SearchSpec),
    /// Search for up to chosen X differently named creature cards of exactly that mana value.
    SearchDifferentNamesCreaturesAtChosenX(SearchSpec),
    /// Search both zones for differently named cards, finding eligible public cards when possible.
    SearchLibraryGraveyardDifferentNames(SearchSpec),
    /// Search library and graveyard for differently named creatures with mana value at most X.
    SearchLibraryGraveyardCreaturesDifferentNamesUpToX(SearchSpec),
    PutRemainingRevealedSearchInHand,
    /// One private search whose selected cards must fill distinct color roles.
    SearchDistinctColors {
        spec: SearchSpec,
        colors: u8,
    },
    /// Freeze chosen spell X as a creature-card mana-value bound, independent
    /// of the SearchSpec's cardinality bound.
    SearchCreaturesUpToChosenX(SearchSpec),
    /// Search for a card matching a `Kinds` filter and the announced X ceiling.
    SearchKindsUpToChosenX(SearchSpec),
    RandomLinkedExileToBattlefield,
    PartitionLibraryPiles(u16),
    /// Exile two successive face-down piles of this size. Their controller reveals
    /// one, then an opponent chooses which goes into the controller's hand.
    ExileTopInTwoPiles(u16),
    /// Reveal both piles and remember the number of cards actually moved to the graveyard.
    PartitionRevealedLibraryPiles(AmountValue),
    /// Reveal this many of the controller's top cards. Their opponent splits
    /// them between two piles, then the controller chooses the hand pile.
    OpponentPartitionsRevealedLibraryPiles(AmountValue),
    /// The targeted opponent privately divides the top cards of your library
    /// into face-up and face-down piles. You choose which goes into your hand.
    OpponentPartitionsHiddenLibraryPiles(u16),
    /// Split the targeted player's permanents into public piles. They sacrifice their chosen pile.
    PartitionTargetPlayersPermanents,
    /// Each player partitions their own permanents, beginning with the spell's controller.
    SeparatePermanentsIntoThreePilesAndSacrificeAtRandom,
    KeepOneOfEachPermanentType,
    KeepSharedCreatureTypes,
    RememberOwnSacrifice,
    RecoverAnotherPermanent,
    ReturnLinkedExileToHand,
    /// The owner of the card linked to this ability may cast it immediately for free.
    CastLinkedExileFreeByOwner,
    /// Move the exact still-exiled cohort linked to this ability to its owners’ graveyards.
    ReturnLinkedExileToGraveyard,
    /// Move the linked cohort and record actual graveyard arrivals.
    ReturnLinkedExileToGraveyardRememberCount,
    /// Return the linked cards and record actual hand arrivals for the following instruction.
    ReturnLinkedExileToHandRememberCount,
    /// Return the exact other cards exiled as this activation's cost, tapped to their owners.
    ReturnPaidExiledPermanentsTapped,
    /// Create one delayed trigger watching the first departure among all remembered entrants.
    DelayRememberedEntrantsLeaving {
        ability: u16,
    },
    /// Return every exact still-exiled permanent card under its owner's control.
    ReturnLinkedExileToBattlefield,
    /// Return the physical creature cards within the existing exact exile link.
    ReturnLinkedExiledCreaturesToBattlefield,
    /// Return the same cohort under the resolving ability's controller.
    ReturnLinkedExileUnderControl,
    /// Skip the following instructions unless all exact cards still exiled
    /// with this source share at least one current card type. An empty set passes.
    IfLinkedExileSharesCardType {
        skip: usize,
    },
    /// Count distinct mana values of exact cards still exiled with this ability.
    IfLinkedExileDistinctManaValues {
        minimum: u16,
        skip: usize,
    },
    ReturnOneLinkedExileToHand,
    /// Attribute physical exiles to one printed linked ability pair.
    ExileTargetsLinkedToAbility(u16),
    /// Count live physical exile arrivals for this exact source and printed ability pair.
    IfAbilityLinkedExileCountAtLeast {
        link: u16,
        minimum: u16,
        skip: usize,
    },
    /// Exile surviving targets with the source and remember the greatest mana
    /// value among the actual exiles as MovedCount (zero on no exile).
    ExileTargetsLinkedRememberGreatestManaValue,
    ExileTargetLibraryLinked(u16),
    /// Link the opposing player's hand and graveyard in a single public exile event.
    ExileOpposingHandAndGraveyardLinked,
    /// Exile the targeted player's hand with this source; nobody may look.
    /// Remember the number of physical cards that actually arrived in exile.
    ExileTargetHandFaceDownLinked,
    ExileControllerLibraryTopLinked(u16),
    ExileLibraryBottomForScryLinked,
    /// The same exact linked cohort, with no player granted look or play access.
    ExileControllerLibraryTopLinkedFaceDown(u16),
    ExileControllerLibraryTopLinkedFaceDownLook(u16),
    /// Keep the identities hidden even from the ability controller.
    ExileLibraryTopLinkedFaceDown {
        player: PlayerSet,
        amount: u16,
    },
    /// Turn every surviving linked card face up before any entry attempt.
    RevealLinkedExile,
    /// Exile and look at one top card, then create a token cohort whose first
    /// departure triggers the exact card's return to hand.
    ExileTopFaceDownCreateToken {
        token: Card,
        departure: u16,
    },
    /// Link the selected libraries' top cards face down; this ability's controller keeps access.
    ExileLibraryTopLinkedFaceDownLook {
        player: PlayerSet,
        amount: u16,
    },
    GrantLinkedExilePlay,
    /// Permit the exact exiled target to be cast for free this turn, replacing
    /// that spell's move to a graveyard with a move to its owner's library bottom.
    GrantExiledTargetFreeCastWithBottomReplacement,
    ChooseLinkedCreatureReturn,
    ChooseAbilityLinkedCreatureReturn(u16),
    ChooseLinkedCreatureReturnWithCounters(u64),
    /// Choose a face-up creature with mana value equal to the loyalty paid.
    /// Its new battlefield incarnation gains the additional types indefinitely.
    ReturnLinkedCreatureAtLoyaltyX(&'static [&'static str]),
    /// Choose one face-up creature card linked to this exact source ability.
    ChooseLinkedCreatureAbilities,
    ReturnOtherLinkedExileToHand,
    ExileGraveyardCaptureMutantCopy,
    CreateCapturedCopy,
    CopyLinkedExiledAsMutant,
    MayCopyLinkedExiledCreatureUntilEndOfTurn,
    /// Choose a matching face-up creature card linked to this ability as it resolves.
    CopyLinkedExiledCreatureAtChosenX,
    /// Copy one creature card exiled by the attached source's linked ability
    /// for the remainder of the attachment that caused this trigger.
    CopyUntilDetachedFromLinkedExile,
    ExileOpponentUntilNonlandLinked,
    CastOneLinkedDuringResolution,
    /// Offer a normally paid cast of one eligible owned card from the exact linked exile.
    CastOneOwnedLinkedPaid(CastFilter),
    ReturnGraveyardNameTapped,
    /// Trigger once per declaration attacking the resolving controller's opponent,
    /// through (but not including) the beginning of that controller's next turn.
    ScheduleOpponentAttackUntilNextTurn {
        ability: u16,
    },
    /// Apply one temporary bonus to the exact attackers captured by that event.
    /// Snapshot the current creatures blocking the exact source and modify them until cleanup.
    GrowCreaturesBlockingSource {
        power: i32,
        toughness: i32,
    },
    GrowDeclaredAttackers {
        power: i32,
        toughness: i32,
        keywords: Keywords,
    },
    WeakenDeclaredAttacker(i32),
    /// Put counters on the still-present exact attackers captured by the triggering declaration.
    PutCountersOnDeclaredAttackers {
        kind: CounterKind,
        amount: u64,
    },
    ExileOpponentLibrariesExceptBottom,
    /// Exile every card above the bottom of the selected libraries face up.
    ExileLibrariesExceptBottom(PlayerSet),
    /// Create a source-independent delayed ability for each exact legal target.
    DelayTargetEvent {
        event: DelayedTargetEvent,
        ability: u16,
    },
    /// Trigger once if this exact battlefield source dies this turn.
    DelaySourceDiesThisTurn {
        ability: u16,
    },
    Meld(MeldPair),
    /// If both permanents meet the condition now, exile the pair and attempt to meld them.
    MeldIfOwned(MeldPair, MeldCondition),
    ScheduleTurnTrigger {
        event: TurnCallbackEvent,
        ability: u16,
        once: bool,
    },
    /// Queue the indexed delayed ability whenever you cast through the end of your next turn.
    ScheduleCastTriggerUntilEndOfNextTurn {
        ability: u16,
    },
    /// Retain the resolution's chosen name for this exact source and ability origin.
    LinkChosenCardName,
    ScheduleNamedCombatDamageTrigger {
        ability: u16,
    },
    /// This turn, queue one delayed trigger per controlled creature that
    /// actually deals combat damage to the legal player in the current group.
    ScheduleTargetPlayerCombatDamageTrigger {
        ability: u16,
    },
    AttackWithoutDefenderThisTurn,
    TargetsAttackWithoutDefenderThisTurn,
    /// Until cleanup, surviving targets assign combat damage using toughness.
    TargetsAssignCombatDamageByToughness,
    CombatAndMainAfterCurrentMain(u16),
    ScheduleAttackTriggerThisTurn {
        ability: u16,
    },
    /// Bind an untargeted callback to the resolving target's incarnation for
    /// each nonempty attack by this ability's controller this turn.
    ScheduleAttackTriggerWithTargetThisTurn {
        ability: u16,
    },
    DelayCreatureAttacksAlone {
        ability: u16,
    },
    BlinkFollowingPublicMove {
        all_groups: bool,
    },
    /// Blink to the owner's control, counting actual exiles whose departing
    /// object had this creature type (even if it cannot return).
    BlinkFollowingPublicMoveRememberExiledSubtype(CreatureType),
    BlinkImmediately {
        counter: Option<(CounterKind, u64)>,
        tapped: bool,
    },
    /// Exile the exact targets, then return the public results under your control.
    BlinkImmediatelyUnderController {
        tapped: bool,
    },
    BlinkControlledCreaturesRepeated,
    /// Exile the exact combat-damage dealer and return it under its owner's control.
    BlinkCombatDamageDealer,
    /// Exact historical cast origin; copied spells were not cast.
    IfCastFromGraveyard {
        skip: usize,
    },
    /// Skip unless the caster controlled a permanent of this face's declared subtype
    /// when the spell became cast. An uncast copy has no such cast history.
    IfCastWithControlledSubtype {
        skip: usize,
    },
    /// Require the declared cast subtype or a reveal paid as an additional cost.
    IfCastWithRevealedOrControlledSubtype {
        skip: usize,
    },
    /// Compare the selected alternative cost, including for a copied spell.
    IfMayhemPaid {
        paid: bool,
        skip: usize,
    },
    /// Test the original casting choice, including on a spell copy.
    IfPrintedManaAlternative {
        cost: ManaCost,
        paid: bool,
        skip: usize,
    },
    /// Copies and spells not cast from a hand take the non-hand branch.
    IfNotCastFromHand {
        skip: usize,
    },
    /// Require the resolving controller to have actually cast this spell from their own hand.
    IfCastFromOwnHand {
        skip: usize,
    },
    /// Require an actual cast from your own hand and another committed cast of Approach.
    IfRepeatedApproachFromOwnHand {
        skip: usize,
    },
    /// Test whether the resolving spell was actually cast in its caster's own main phase.
    IfCastDuringYourMainPhase {
        skip: usize,
    },
    IfSpellWasForetold {
        skip: usize,
    },
    IfCastFromNonHand {
        skip: usize,
    },
    /// Exile a target; return small physical cards tapped under your control,
    /// then exile the returned incarnation at the next end step.
    ExileSmallReturnUntilEndStep,
    BlinkAttacking,
    BlinkGroupTappedUntilEndStep,
    /// Return only cards that actually entered exile, under their owners' control.
    BlinkExiledTargetsUntilEndStep,
    /// Exile the target and copy its battlefield values onto controlled permanents
    /// of the named subtype until the next end step. Then return the exact exiled
    /// object under its owner's control with a delayed trigger.
    /// Exile the target and copy its copiable values onto the exact source through cleanup.
    ExileTargetCopyOntoSourceUntilCleanup,
    ExileTargetAndCopyToSubtypeUntilEndStep {
        subtype: &'static str,
    },
    /// Remember the target's battlefield copiable values before returning it to hand.
    ReturnTargetToHandRememberCopy,
    /// Copy the returned target onto each currently controlled permanent of this subtype.
    CopyReturnedTargetToControlledSubtypeUntilEndOfTurn(&'static str),
    PreventPlayerDamageUntilNextTurn,
    PlayerProtectionUntilNextTurn,
    /// Prevent damage to this packet's controller until the current turn's cleanup.
    DamageLifeFloorThisTurn,
    PreventPlayerDamageThisTurn,
    /// Prevent damage to this exact source until cleanup, independent of control.
    PreventDamageToSourceThisTurn,
    /// Prevent only damage from the targeted permanents to this exact source until cleanup.
    PreventDamageToSourceFromTargetsThisTurn,
    /// Prevent damage to creatures the resolving effect's controller controls this turn.
    PreventControlledCreatureDamageThisTurn,
    /// Prevent combat damage this turn to permanents of this subtype under the resolving controller.
    PreventCombatDamageToControlledSubtypeThisTurn(&'static str),
    /// Prevent combat damage dealt by creatures at or below this power until cleanup.
    PreventCombatDamageFromPowerAtMostThisTurn(i128),
    /// Prevent combat damage dealt by creatures the selected players control.
    PreventCombatDamageFromCreaturesControlledByThisTurn(PlayerSet),
    /// Exempt enchanted creatures and enchantment creatures at combat damage time.
    PreventCombatDamageExceptEnchantedOrEnchantmentCreaturesThisTurn,
    /// Apply to the creatures that are artifacts at the moment of damage.
    PreventDamageToArtifactCreaturesThisTurn,
    /// Exempt this exact source, even if it changes controller.
    PreventCombatDamageFromOtherCreaturesThisTurn,
    /// Prevent damage from sources of any listed color to currently controlled creatures.
    PreventControlledCreatureDamageFromColorsThisTurn(u8),
    /// Prevent creature damage to the controller and their current creatures this turn.
    PreventCreatureDamageToControllerAndCreaturesThisTurn,
    /// Prevent opposing damage to the controller and their permanents this turn.
    /// For each event, this spell may deal the prevented amount to its exact target.
    PreventOpposingDamageAndMayDealToTargetThisTurn,
    /// Prevent damage from opposing creatures, regardless of recipient or combat status.
    PreventOpposingCreatureDamageThisTurn,
    /// Until your next turn, double damage to the damaged player or their permanents.
    DoubleDamageToDamagedPlayerUntilNextTurn,
    /// Replace damage to the controller's current creatures until their next turn,
    /// using the exact permanent selected by a preceding resolution choice.
    RedirectControlledCreatureDamageToRememberedUntilNextTurn,
    RedirectPlayerAndControlledPermanentDamageToRememberedThisTurn,
    RedirectPlayerAndControlledPermanentDamageToEnchantedCreatureThisTurn,
    /// Prevent damage by each exact targeted permanent until the controller's next turn.
    PreventDamageFromTargetsUntilNextTurn,
    PreventDamageFromAndToTargetsUntilNextTurn,
    DoubleControlledTokenCreationThisTurn,
    /// The effect's controller receives tokens opponents would create this turn.
    RedirectOpponentsTokenCreationThisTurn,
    /// Until cleanup, increase the controller's noncombat damage by the paid X.
    IncreaseControlledNoncombatDamageThisTurn,
    /// Double damage from the controller's sources through cleanup.
    DoubleControlledDamageThisTurn,
    /// Increase damage from the controller's matching sources through cleanup.
    IncreaseControlledColorDamageThisTurn {
        color: ChoiceColor,
        amount: u16,
    },
    IncreaseDamageToPlayersOrBattlesThisTurn(u16),
    /// Add to each positive placement of this kind by the controller on their own creatures.
    IncreaseOwnCreatureCountersThisTurn {
        kind: CounterKind,
        amount: u32,
    },
    /// This turn, add to every positive counter kind placed on a permanent
    /// controlled by the resolving ability's controller, regardless of placer.
    IncreaseControlledPermanentCountersThisTurn {
        amount: u32,
    },
    BlinkUntilEndStep {
        under_owner: bool,
    },
    /// Exile the exact source and return the card under its owner at the next end step.
    BlinkSourceUntilEndStep,
    BlinkSourceTappedUntilEndStep,
    /// Exile the exact surviving creatures that crewed the source this turn and return them tapped.
    BlinkCrewContributorsUntilEndStep,
    /// Exile one targeted permanent and return it under its owner on that owner's next end step.
    BlinkUntilOwnersEndStep,
    /// Schedule an owner-controlled return with one entry counter for each
    /// resulting card. A chosen permanent can leave an empty delayed return.
    BlinkUntilEndStepWithCounter {
        counter: CounterKind,
        actual_exile_only: bool,
    },
    ReturnDeathCard(ReturnKind),
    /// Use the captured death link, or the event's exact graveyard arrival.
    ReturnFromDeath(ReturnSpec),
    /// A delayed death trigger remembers its exact graveyard arrival and creates
    /// an owner-controlled return at the beginning of the next end step.
    ScheduleDelayedDeathReturnWithCounter(CounterKind),
    ResolveDelayedReturn,
    CaptureDelayedReturnTarget,
    /// Return the delayed packet's exact, still-present battlefield group.
    ReturnDelayedBattlefieldObjectsToHand,
    /// Schedule an untargeted end-of-combat packet retaining exact legal targets.
    ScheduleEndCombatWithTargets {
        ability: u16,
        include_source: bool,
    },
    /// Expire if this turn has no further end-of-combat step.
    ScheduleEndCombatThisTurnWithTargets {
        ability: u16,
    },
    /// Tap distinct surviving creatures blocked by the captured objects this turn.
    /// Each skips its controller's next untap step.
    TapCreaturesBlockedByDelayedObjectsThisTurn,
    DestroyDelayedBattlefieldObjects,
    ScheduleNextEndStepWithTargets {
        ability: u16,
    },
    /// Remember legal target objects and the public card arrivals of the
    /// additional sacrifice cost together for one delayed trigger.
    ScheduleStepWithTargetsAndSacrifices {
        step: TriggerStep,
        relation: CastRelation,
        ability: u16,
    },
    /// Sacrifice exact delayed battlefield objects you still control, testing mana value now.
    SacrificeDelayedBattlefieldObjectsAtMostManaValue(u64),
    ScheduleNextEndStepWithDeathCards {
        ability: u16,
    },
    /// Track this death's graveyard objects until the owner's next upkeep.
    ScheduleDeathCardsAtOwnersNextUpkeep {
        ability: u16,
    },
    /// Move the exact surviving delayed graveyard objects into their owners’ hands.
    ReturnDelayedGraveyardObjectsToHand,
    /// Return the exact delayed graveyard cards under the resolving ability controller.
    ReturnDelayedGraveyardObjectsUnderControl,
    /// Return surviving delayed cards tapped under their owners' control.
    ReturnDelayedGraveyardObjectsTappedToOwners,
    /// Remove one counter from the exact exiled source. Return it under its owner if that was the last.
    RemoveExileSourceCounterThenReturn(CounterKind),
    /// Exile this source. Link its actual arrivals to the declare attackers
    /// step of the ability controller's next turn.
    ExileSourceUntilNextTurnAttackers {
        ability: u16,
    },
    /// Return the linked exiles under your control tapped and attacking.
    ReturnDelayedExilesAttacking,
    ReturnDelayedExiledObjectsToHand,
    /// Return the still-exiled cards from this delayed cohort to their owners’ graveyards.
    ReturnDelayedExiledCardsToGraveyards,
    /// Return the delayed packet's exact, still-exiled permanent cards under their owners' control.
    ReturnDelayedExiledPermanentsToOwners,
    /// Also remember the actual entrants for subsequent effects in this resolution.
    ReturnDelayedExiledPermanentsToOwnersRemember,
    /// Each returned card enters with the counters for all its matching prospective types.
    ReturnDelayedExiledPermanentsToOwnersWithTypeCounters(&'static [TypeEntryCounter]),
    /// Return linked graveyard or exile objects transformed under their owners’ control.
    ReturnDelayedObjectsTransformed,
    /// Return surviving public graveyard and exile cards together under your control.
    ReturnDelayedObjectsUnderControl,
    /// Link the exact public-zone results of the movement that triggered this source ability.
    ScheduleNextEndStepWithDepartedSource {
        ability: u16,
    },
    /// Pair the actual battlefield result of CaptureEntryResult with this source's
    /// own departure, including an Aura put into the graveyard by a state-based action.
    ScheduleNextEndStepWithEntryAndDepartedSource {
        ability: u16,
    },
    /// Return that exact graveyard source attached to the remembered entrant.
    ReturnDelayedSourceAttachedToEntry,
    RemoveDelayedObjectCounters {
        kind: CounterKind,
        amount: u32,
    },
    /// Place counters on the exact delayed objects still on the battlefield.
    PutDelayedObjectCounters {
        kind: CounterKind,
        amount: u32,
    },
    /// Schedule one independent triggered program for the next matching step.
    ScheduleStepForTargetPlayer {
        step: TriggerStep,
        ability: u16,
    },
    /// Trigger once, at the next matching step within the given time limit.
    ScheduleStep {
        step: TriggerStep,
        relation: CastRelation,
        ability: u16,
        this_turn_only: bool,
    },
    /// Pass this resolution's remembered count to the next matching step.
    ScheduleStepWithCount {
        step: TriggerStep,
        relation: CastRelation,
        ability: u16,
    },
    /// Schedule a step trigger for the exact permanent that actually entered.
    ScheduleStepWithEntryResult {
        step: TriggerStep,
        relation: CastRelation,
        ability: u16,
    },
    /// Schedule a step trigger owning this resolution's exact remembered exile batch.
    ScheduleStepWithExiledResult {
        step: TriggerStep,
        relation: CastRelation,
        ability: u16,
    },
    /// Capture an exact target now; the next matching step this turn has an
    /// untargeted delayed trigger that follows only that incarnation.
    ScheduleStepWithTargetThisTurn {
        step: TriggerStep,
        relation: CastRelation,
        ability: u16,
    },
    /// Retain the event object's exact incarnation for the next matching step.
    ScheduleStepWithEventObject {
        step: TriggerStep,
        ability: u16,
    },
    /// Destroy all Auras still attached to the exact event object.
    DestroyAurasOnEventPermanent,
    /// Follow the exact Equipment-bearing event object into a one-shot step trigger.
    ScheduleStepWithEventEquipmentThisTurn {
        step: TriggerStep,
        ability: u16,
    },
    /// Destroy live attachments or the captured Equipment from the bearer's departure.
    DestroyEventEquipment,
    /// Follow the Aura's current or last attachment to the Equipment's live creature.
    DestroyEnchantedEquipmentBearer,
    /// Gain control of a delayed exact battlefield cohort, untap it, and
    /// grant haste until cleanup.
    TakeDelayedBattlefieldObjectsUntilEndTurn,
    /// Register a one-shot callback for the next matching spell this turn.
    CopyNextSpell {
        ability: u16,
    },
    /// Register a trigger for the next creature spell you cast this turn.
    DelayNextCreatureSpell {
        ability: u16,
    },
    /// Register a trigger for the next instant or sorcery you cast from your hand this turn.
    DelayNextInstantSorceryFromOwnHand {
        ability: u16,
    },
    CopyNextInstantSorcery {
        ability: u16,
    },
    /// Register one callback shared by the next instant, sorcery or loyalty activation this turn.
    CopyNextInstantSorceryOrLoyalty {
        ability: u16,
    },
    /// Register a source-independent next nonmana exhaust-activation callback.
    CopyNextExhaustAbility {
        ability: u16,
    },
    /// Create a source-independent delayed trigger for every spell cast this turn.
    CopySpellsThisTurn {
        ability: u16,
    },
    ScheduleSacrificedArtifactCopy {
        ability: u16,
    },
    CreateCapturedArtifactCopy,
    /// Copy one current/latest-departure entrant, then animate its actual results after entry.
    CopyEnteringPermanentThenAnimate(AnimationSpec),
    /// The next simultaneous entry of these kinds this turn copies the exact targeted permanent.
    NextEntryCohortCopiesTarget {
        kinds: u16,
    },
    /// Copy the exact entrant with a copiable equip discount and a one-shot upkeep sacrifice.
    CopyEnteringWithEquipDiscount(u32),
    /// Until cleanup, copy the exact entrant while keeping the ability's
    /// printed source name and adding legendary.
    CopyEnteringOnSourceUntilEndKeepingName,
    /// Reveal the top card publicly. If it is a creature, copy it on the
    /// exact source until cleanup with the specified additional keywords.
    RevealTopCopyCreatureOnSourceUntilEnd(Keywords),
    /// Reveal and remember the exact top object. Skip the copy offer for a noncreature.
    RevealTopIfCreature {
        skip: usize,
    },
    /// Publicly reveal and remember the top card. Skip the optional
    /// deployment if it does not match or cannot enter.
    RevealTopIfDeployable {
        kinds: u16,
        skip: usize,
    },
    DeployRevealedTopWithCharacteristics {
        addition: CharacteristicAddition,
        counter: CounterKind,
    },
    CopyRevealedTopToOtherCreaturesUntilEnd,
    MayBottomRevealedTop,
    /// Public reveal, optional eligible entry, otherwise move the revealed card to hand.
    RevealTopMayDeployPermanent {
        maximum: u64,
    },
    /// Grant a distinct, expiring graveyard activation to each exact targeted creature card.
    GrantEmbalmTargets,
    /// Create the immutable printed source copy with copiable white/Zombie/no-cost exceptions.
    CreateEmbalmedSourceCopy,
    /// Make the printed source a copiable black 4/4 with Zombie added and no mana cost.
    CreateEternalizedSourceCopy,
    /// Copy the targeted linked exile creature, retaining this exact activated template.
    CopySourceFromLinkedExile {
        base: (i16, i16),
    },
    /// Copy an exact targeted creature card from your graveyard indefinitely,
    /// retaining the resolving activated template and these copiable keywords.
    CopySourceFromGraveyardRetainingActivation {
        blueprint_group: u16,
        keywords: Keywords,
    },
    /// Copy the selected graveyard creature while retaining the activating template's name,
    /// legendary status, and the exact activated ability.
    CopySourceFromGraveyardKeepingNameLegendaryAndActivation {
        blueprint_group: u16,
    },
    /// The selected player copies this resolving spell and may choose new targets.
    CopyResolvingSpell(PlayerSet),
    /// Copy the captured actual spell, optionally permitting new legal targets.
    CopyCapturedSpell {
        count: SpellCopyCount,
        retarget: bool,
        modification: CapturedSpellModification,
    },
    /// Exile only the unchanged captured stack spell, then grant suspend and time counters.
    SuspendCapturedSpell {
        time: u16,
    },
    /// Exile one optional card from hand. The exact exile card gains an upkeep
    /// trigger and a last-counter trigger that offers an ordinary discounted cast.
    MayExileHandCardWithCountdown {
        kinds: u16,
        counter: CounterKind,
        amount: u16,
        generic_reduction: u32,
    },
    ResolveExileCounterTick,
    /// Grant the exact card leaving the battlefield a land-entry ability in exile.
    ExileSourceWithLandfallReturn(CounterKind),
    OfferExileLandfallCounter,
    ApplyExileLandfallCounter {
        return_source: bool,
    },
    ResolveExileCounterCast,
    ResolveSuspendTick,
    ResolveSuspendCast,
    GrantCastRebound,
    /// Register an exile replacement on the exact cast's successful graveyard exit.
    ExileResolvingCastThenReturnAtEndStep {
        ability: u16,
    },
    /// Exile and plot only when the exact triggering spell would finish resolving into its graveyard.
    GrantCastPlotOnResolution,
    /// Exile the exact target spell, even if it cannot be countered. Plot the physical arrival.
    ExileTargetSpellPlotted,
    /// The targeted spell's controller may exile it. A successful exile skips
    /// the next instruction; declining continues into an optional free cast.
    MayTargetSpellControllerExile,
    ResolveReboundCast,
    /// Count this ability controller's other instant and sorcery casts when it resolves.
    CopyCastSpellForOtherInstantsSorceriesThisTurn,
    MayCopyCastSpellWithKeywords(Keywords),
    /// Optionally copy the captured spell with every target set to this ability's source.
    MayCopyCastSpellTargetingSource,
    /// Copy the exact single permanent targeted when the triggering spell was cast.
    CreateCopyOfCastTarget(CopyExceptions),
    /// Copy one of the triggering spell's current or last targets without targeting it again.
    CopyOneOtherControlledCastTarget,
    /// Copy the causing spell with every target fixed to one other controlled creature.
    CopyCastSpellToOtherCreature,
    /// The original caster copies their spell once per other legal creature they control.
    CopyCastSpellToEachOtherCreature,
    /// This ability’s controller copies the causing spell for their other legal creatures.
    CopyCastSpellToEachOtherCreatureYouControl,
    MayBlightCopyAttacking,
    /// Exile legal graveyard targets together, then copy the exiled cards and offer free casts.
    ExileTargetsCopyFreeWithBudget {
        mana_value: u64,
    },
    CopyPaidExiledCardsFree {
        maximum_casts: u16,
    },
    CopyCasualtySpell,
    ChangeSingleStackTarget,
    /// May change exactly one target of the selected spell or ability to this source.
    ChangeOneStackTargetToSource,
    /// Copy the exact triggered ability captured by an observer.
    CopyRelatedTriggeredAbility,
    /// Optionally choose new targets for the exact spell captured by this cast trigger.
    ChangeCastSpellTargets,
    /// Exchange this permanent with the causing spell, then permit new targets.
    ExchangeControlWithCastSpell,
    /// The resolving controller may change any target of the exact target spell.
    ChangeTargetSpellTargets,
    /// An opponent's actual single-target cast must target this Aura's
    /// enchanted permanent instead, if the spell can legally target it.
    ChangeSingleCastSpellTargetToAttached,
    GrantGraveyardCast(GraveyardCastKind),
    /// Allow the controller to cast this exact source from their graveyard until cleanup.
    GrantSourceGraveyardCast,
    /// Allow this exact targeted card to be cast this turn, redirecting its spell from graveyard to exile.
    GrantTargetedGraveyardCastWithExileReplacement,
    /// Choose an instant or sorcery card in your graveyard to cast this turn, with exile redirection.
    ChooseInstantSorceryGraveyardCastThisTurn,
    /// This turn the targeted graveyard card may be played; a permanent played by this route enters tapped.
    GrantTargetedGraveyardPlayTapped,
    /// Allow ordinary plays of the exact legendary cards now in the controller's graveyard.
    GrantLegendaryGraveyardPlayThisTurn,
    /// The granted cast costs more unless it targets a creature its caster controls.
    GrantTargetedGraveyardCastUnlessOwnCreature {
        increase: u32,
    },
    /// Allow the exact departed source card's Adventure through the controller's next turn.
    GrantDepartedAdventureUntilNextTurn,
    GrantCreatureGraveyardCast,
    SolveSource,
    /// Accumulate a generic discount on the controller's next spell through cleanup.
    ReduceNextSpellCostThisTurn(u32),
    /// The next spell with this subtype uses the reduction even if it has no generic cost.
    ReduceNextSubtypeSpellCostThisTurn {
        subtype: &'static str,
        amount: u32,
    },
    /// Sample the generic discount now; consume it on the next instant or sorcery cast.
    ReduceNextInstantSorceryCostThisTurn(AmountValue),
    ReduceArtifactSpellCostsThisTurn(u32),
    ReduceSpellCostsOfKindsThisTurn {
        kinds: u16,
        amount: u32,
    },
    ReduceFaceDownSpellCostsThisTurn(u32),
    /// Sample a generic discount for this controller's matching spell colors until cleanup.
    ReduceColoredSpellCostsThisTurn {
        colors: u8,
        amount: AmountValue,
    },
    NextRedOrGreenCreatureFreeThisTurn,
    /// The controller may cast spells from their hand without paying their mana costs this turn.
    GrantFreeHandCastThisTurn,
    /// Permission for the exact public card(s) just milled by this resolution.
    GrantMilledPlay,
    /// Cast up to one matching spell from this mill batch during resolution.
    /// The filter applies to the proposed face, irrespective of the card's owner.
    CastOneMilledSpellFree {
        spell_kinds: u16,
    },
    ExileDiscardedWithStash,
    /// Optional exact discarded-card exile; only actual success grants paid plays.
    MayExileDiscardedPlay {
        next_turn: bool,
    },
    ExileEachLibraryTopCastFree,
    /// Leave all exiled lands in exile, then offer the exact first nonland from
    /// each library as a free spell during this resolution.
    ExileEachLibraryThroughFirstNonlandCastFree,
    /// Uniformly exile an own graveyard card; grant normal play through cleanup.
    ExileRandomGraveyardPlayThisTurn,
    /// Exile up to this many random own graveyard cards together and remember the actual exiles.
    ExileRandomGraveyardRemember(u16),
    /// Exile a random matching own graveyard card, retaining only its exact successful arrival.
    ExileRandomMatchingGraveyardRemember {
        filter: CastFilter,
        amount: u16,
    },
    /// Uniformly exile one qualifying graveyard card linked to this exact source.
    ExileRandomGraveyardCardLinked(SearchFilter),
    /// Copy each exact linked exile card and offer any number of the copies as free casts.
    CopyLinkedExileCardsCastFree,
    /// Exile an exact graveyard target, link successful exiles to the source,
    /// and retain the original's resulting public incarnation for a later copy.
    ExileTargetForLinkedCopy,
    /// Make a copy in the remembered card's zone. None pays its normal costs,
    /// Some replaces the mana cost with the one specified by the effect.
    CopyRememberedCardMayCast {
        alternative: Option<ManaCost>,
    },
    /// Choose and copy one remembered exile, then offer the copy as a free cast now.
    CopyRememberedExileCastFree {
        excluded_kinds: u16,
    },
    /// Choose one exact remembered face-up exile matching any specified type,
    /// then offer the indicated number of free card-copy casts.
    CopyRememberedExileCastFreeRepeated {
        kinds: u16,
        copies: u16,
    },
    /// Exile a uniform random hand card of the specified player, retaining its exact arrival.
    ExileRandomHandCardRemember(PlayerSet),
    /// Offer direct battlefield entry for the remembered land or a free cast for the nonland.
    MayDeployRememberedExileLandOrCastFree,
    /// Exile a random own permanent card and make a tapped copy. Repeat for lands.
    CopyRandomGraveyardPermanentUntilNonland,
    /// Until cleanup, each tap of a Mountain for mana triggers an extra red mana.
    AddMountainManaTrigger,
    AllowJaceLoyaltyAnytime,
    /// Exile the controller’s top card, then offer one normal-cost cast.
    ExileTopMayCastPaid,
    /// Exile the specified player's top card, then offer the controller one cast.
    ExileTopMayCastPaidFrom(PlayerSet),
    /// Immediately play any exact remembered library exiles.
    PlayRememberedExilePaid,
    /// Exile an exact targeted graveyard card, then offer a paid cast of its copy
    /// from the public zone the original is in, including after a prevented move.
    ExileTargetCopyCastPaid,
    /// Exile an exact targeted graveyard card, then offer a free cast of its copy
    /// from the public zone the original is in, including after a prevented move.
    ExileTargetCopyCastFree,
    /// Exile one exact graveyard target, make the resolved number of card copies,
    /// and offer each copy as a free cast during this resolution.
    ExileTargetCopyCastFreeRepeated(StatValue),
    /// Exile the exact targeted graveyard cards and optionally cast each copy by paying.
    ExileTargetsCopyCastPaid,
    /// Exile the targets together and copy each legal card in its resulting public zone.
    /// Any number of the copies may be cast for free during this resolution.
    ExileTargetsCopyCastFree,
    /// Skip the following instructions if that offered cast did not commit.
    IfOfferedCastDeclined {
        skip: usize,
    },
    /// Skip the following instructions if that offered cast committed.
    IfOfferedCastCommitted {
        skip: usize,
    },
    ExileTargetLibraryTopCastFree {
        amount: u16,
        maximum_casts: u16,
    },
    /// Cast the targeted cards for free and exile them if they would go to a graveyard.
    CastTargetedGraveyardFree,
    /// Also retain the spell identities of the actual committed casts.
    CastTargetedGraveyardFreeRemembering,
    /// Copy the still-live remembered spells, after all the cast choices have finished.
    CopyRememberedResolutionSpells {
        minimum_x: u32,
        copies: u16,
    },
    /// Cast the targeted cards for free with no change to their normal destination.
    CastTargetedGraveyardFreeWithoutExile,
    CastOpponentGraveyardFreeThenExile,
    /// Choose a spell face of the permitted type among owned cards in exile with this counter.
    CastOwnedCounteredExileFree {
        counter: CounterKind,
        spell_kinds: u16,
    },
    /// Offer a remembered exile card, returning it to hand if it is not cast.
    CastRememberedExileOrHand {
        spell_kinds: u16,
        maximum_mana_value: u64,
    },
    /// Offer one matching spell face from the player's hand, graveyard, or owned exile cards they can look at.
    CastOwnedHandGraveyardExileFree(CastFilter),
    /// Offer spells from the controller's hand and graveyard under one count and mana-value budget.
    CastHandOrGraveyardFree {
        spell_kinds: u16,
        maximum_casts: u16,
        total_mana_value: u64,
        exile_on_graveyard: bool,
    },
    /// Offer one free cast from the specified graveyards, using the chosen spell face.
    CastOneGraveyardFreeThenExile {
        players: PlayerSet,
        spell_kinds: u16,
        maximum_mana_value: u64,
    },
    /// Offer one paid cast of a surviving exact graveyard target during resolution.
    CastTargetedGraveyardPaid {
        spend_any_mana: bool,
        exile_on_graveyard: bool,
    },
    /// Optional paid cast from the controller’s graveyard, during resolution.
    CastGraveyard {
        kinds: u16,
        exile_instants_sorceries: bool,
    },
    /// Ask the triggering opponent to pay by getting poison counters.
    MayPayWardPoison {
        amount: u16,
        skip: usize,
    },
    PayWardPoison(u16),
    /// The captured ward payer may discard privately, with an optional mana alternative.
    CounterRelatedUnlessDiscard {
        alternative: Option<ManaCost>,
    },
    CounterRelatedUnlessDiscardRandom,
    /// The related object's controller must pay the entire ward cost at once.
    CounterRelatedUnlessSacrifice {
        filter: SacrificeFilter,
        amount: u16,
    },
    CreateTemporaryArtifactCopy,
    /// A normal token copy with source-independent next-end-step sacrifice.
    CreateCopyWithDelayedSacrifice,
    /// Copy the frozen source card after it has left the graveyard as an
    /// activation cost; sacrifice the resulting token at the next end step.
    CreateSourceCopyWithDelayedSacrifice,
    /// Copy the source using its live or last-known copiable values and set
    /// the token's copiable starting loyalty.
    CreateSourceCopyWithStartingLoyalty {
        loyalty: u64,
        nonlegendary: bool,
    },
    /// Copy the exact source tapped and attacking, then put its counters of this kind
    /// on each resulting token. Sacrifice those tokens at the next end step.
    CreateAttackingSourceCopyWithCounters(CounterKind),
    /// Create a tapped, attacking token copy and independently choose its defender.
    CreateTargetCopyTappedAttacking,
    /// Tapped and attacking copy with the named delayed exile trigger at end of combat.
    CreateTargetCopyTappedAttackingUntilEndOfCombat {
        ability: u16,
    },
    /// Add one copiable triggered ability to the target's recipe before token entry.
    CreateTargetCopyWithTrigger {
        ability: u16,
        nonlegendary: bool,
    },
    /// Give each attacking copy the indicated immutable trigger as part of its copiable values.
    CreateTargetCopyTappedAttackingWithTrigger {
        ability: u16,
        nonlegendary: bool,
    },
    /// Create a token with all the triggered abilities of the cards exiled to pay this ability.
    CreateTokenWithPaidExileTriggers(Card),
    /// Use one token creation event, doubling its initial count if the original has a listed subtype.
    CreateTargetCopyTappedAttackingDoubleForSubtypes(&'static [&'static str]),
    /// One token with copiable exceptions and a separate next-end-step sacrifice.
    CreateCopyWithExceptionsAndDelayedSacrifice(CopyExceptions),
    /// Copy the exact card exiled to pay this ability’s cost, using last-known information if needed.
    CreateCopyOfExileCost {
        exceptions: CopyExceptions,
        temporary_keywords: Keywords,
    },
    /// Copiable exceptions plus a temporary, noncopiable keyword grant and delayed sacrifice.
    CreateCopyWithExceptionsAndTemporaryKeywordsAndDelayedSacrifice {
        exceptions: CopyExceptions,
        keywords: Keywords,
    },
    CreateHastyCopyWithDelayedSacrifice,
    CreateHastyCopiesWithDelayedSacrifice(AmountValue),
    /// Copy the target, grant noncopiable keywords without expiry, and
    /// sacrifice the resulting cohort at the next end step.
    CreateTargetCopiesWithPermanentKeywordsAndDelayedSacrifice {
        amount: u16,
        keywords: Keywords,
    },
    /// Copy the exact target, then grant noncopiable keywords and register cleanup.
    CreateTargetCopyWithPermanentKeywordsAndCleanup {
        keywords: Keywords,
        cleanup: crate::engine::temporary_tokens::TokenCleanup,
    },
    /// Copy the target, then grant a separate death ability and keywords to
    /// the resulting tokens. The next end step sacrifices that exact cohort.
    CreateTargetCopiesWithDeathTriggerAndDelayedSacrifice {
        amount: u16,
        keywords: Keywords,
        death_trigger: u16,
    },
    /// Copy the target, grant haste, offer each resulting Saga extra lore,
    /// then sacrifice the exact tokens at the controller's next end step.
    CreateHastyCopyWithSagaLore {
        maximum: u8,
    },
    CreateHastyTokensDestroyedAtEnd {
        token: Card,
        amount: AmountValue,
    },
    /// For each opponent, create a tapped token attacking them or one of their planeswalkers.
    CreateTokenAttackingEachOpponent(Card),
    CreateTokensAttacking {
        token: Card,
        amount: AmountValue,
        tapped: bool,
    },
    /// Untapped creatures enter blocking the exact attacker in a block event.
    CreateTokensBlockingEventAttacker {
        token: Card,
        amount: AmountValue,
    },
    /// Create one tapped token, using the sampled stat as both copiable base values.
    CreateSizedAttackingToken {
        token: Card,
        size: ResolvedStatValue,
    },
    /// Copy each physical card linked to this acquired ability, tapped attacking opponents.
    CreateLinkedExileAttackingCopies,
    IfSneakPaid {
        skip: usize,
    },
    /// Create a replacement-aware cohort with its own cleanup.
    CreateTokensThenCleanup {
        token: Card,
        amount: AmountValue,
        attacking: bool,
        cleanup: crate::engine::temporary_tokens::TokenCleanup,
    },
    CreateTemporaryTokens {
        token: Card,
        amount: AmountValue,
        keywords: Keywords,
    },
    /// Grant keywords through cleanup and schedule a separate exact-token obligation.
    CreateTemporaryTokensThenCleanup {
        token: Card,
        amount: AmountValue,
        keywords: Keywords,
        cleanup: crate::engine::temporary_tokens::TokenCleanup,
    },
    /// Grant noncopiable keywords for each actual token's incarnation,
    /// and register a separate exact-token cleanup.
    CreateTokensWithPermanentKeywordsThenCleanup {
        token: Card,
        amount: AmountValue,
        keywords: Keywords,
        cleanup: crate::engine::temporary_tokens::TokenCleanup,
    },
    BecomeSourceLandUntilNextTurn,
    BecomeCopy(InPlaceCopySpec),
    /// The source copies the target's layer-one recipe with these copiable exceptions until cleanup.
    CopyTargetOntoSourceUntilEnd(&'static CopyExceptions),
    /// The source copies its target for the lifetime of that exact permanent.
    CopyTargetForSourceIncarnation,
    /// Keep this resolving trigger as part of the source's new copiable values.
    CopyTargetRetainingThisTrigger,
    /// The recipient becomes a copy of the other surviving battlefield target
    /// for its battlefield incarnation.
    CopyTargetGroupsForIncarnation {
        recipient: u16,
        blueprint: u16,
    },
    /// Copy a frozen cast spell's copiable values until cleanup without entering.
    CopyTargetsFromCastSpell,
    /// Copy the chosen permanent's copiable values onto this exact source until cleanup.
    CopySourceFromRememberedPermanent,
    /// All surviving targets copy one chosen permanent through cleanup.
    CopyTargetsFromRememberedPermanentUntilEndTurn,
    /// Create a token copy of the exact still-present chosen permanent.
    CreateCopyOfRememberedPermanent,
    CopySourceFromRememberedExiledCreature,
    /// Link actual face-up exile arrivals to this instance of the source ability.
    LinkRememberedExiledCards,
    /// Put counters on the exact remembered permanents in one event.
    /// Choose uniformly among destructible opposing permanents with the named counter.
    DestroyRandomOpposingPermanentWithCounter(CounterKind),
    /// Randomly choose among live creatures actually declared attacking this turn, then destroy one.
    DestroyRandomCreatureThatAttackedThisTurn,
    /// Simultaneously destroy all opposing creatures bearing this exact kind.
    DestroyOpposingCreaturesWithCounter(CounterKind),
    /// Sample the amount after the complete event that produced these permanents.
    PutRememberedPermanentCounters {
        kind: CounterKind,
        amount: AmountValue,
    },
    /// Animate the still-live remembered permanents in addition to their current types.
    AnimateRememberedPermanents(AnimationSpec),
    /// Copy one frozen artifact blueprint onto the other controlled artifacts until cleanup.
    CopyTargetToOtherControlledArtifactsUntilEndOfTurn,
    /// Freeze one target blueprint and every other currently controlled creature.
    CopyTargetToOtherControlledCreatures,
    /// Freeze the same cohort, removing legendary as part of each copiable blueprint.
    CopyTargetToOtherControlledCreaturesNonlegendary,
    /// One permanent copy effect over the frozen controlled nonland cohort.
    CopyControlledNonlandsFromTarget,
    /// Freeze one target Equipment, then copy it onto each controlled Equipment token until cleanup.
    CopyControlledEquipmentTokensFromTargetUntilEndOfTurn,
    CopyEntryBatchCreature,
    /// Copy each exact entrant in the captured token batch, creating them tapped together.
    CreateTappedCopiesOfEntryBatch,
    /// Choose an exact source and prevent its next hit on the controller.
    PreventNextSourceDamageToController {
        color: Option<ChoiceColor>,
    },
    /// Choose one exact source and prevent every hit on the controller this turn.
    PreventChosenSourceDamageToControllerThisTurn,
    /// Choose a source on resolution and prevent all its damage this turn.
    PreventChosenSourceDamageThisTurn,
    /// Prevent all hits from that source in its next simultaneous damage event.
    PreventNextSourceDamageToAll {
        color: ChoiceColor,
    },
    /// Prevent the exact target's next damage event this turn, including simultaneous hits.
    PreventNextDamageFromTarget,
    /// Prevent damage dealt by the exact spell in the selected target group through cleanup.
    PreventDamageFromTargetSpellThisTurn,
    /// Prevent the next hit on the controller and queue the indexed reflexive ability.
    PreventNextChosenSourceDamage {
        ability: u16,
    },
    /// Prevent the chosen source's next hit on you this turn. This source
    /// immediately deals the prevented amount to that source's controller.
    PreventNextChosenSourceDamageAndDealToController,
    /// Sample the limit once. All sources share it for the same recipient until cleanup.
    PreventNextDamageToTarget {
        amount: AmountValue,
    },
    /// Shield the first target. This spell deals the amount prevented to the second target.
    PreventNextDamageToFirstAndDealToSecond(AmountValue),
    PreventNextDamageToSource(AmountValue),
    PreventNextDamageToController(AmountValue),
    /// Consume this turn's allowance only on combat damage to the ability controller.
    PreventNextCombatDamageToController(AmountValue),
    PreventDamageToTargetsThisTurn,
    /// Prevent damage from colorless sources to these exact permanents until cleanup.
    PreventColorlessDamageToTargetsThisTurn,
    PreventDamageFromTargetsThisTurn {
        combat_only: bool,
    },
    PreventCombatDamageFromAndTo(Subject),
    /// Prevent combat damage by the exact permanents chosen during resolution.
    PreventCombatDamageFromRememberedPermanents,
    /// Prevent all combat damage to these exact permanents through cleanup.
    PreventCombatDamageTo(Subject),
    PreventAllCreatureDamageThisTurn,
    /// Prevent damage from sources without the Human subtype through cleanup.
    PreventNonhumanSourceDamageThisTurn,
    /// Use each damage source's colors when damage would be dealt.
    PreventChosenColorSourceDamageThisTurn,
    /// Prevent each hit by a source of the chosen color on an exact target through cleanup.
    PreventChosenColorDamageToTargetsThisTurn,
    PreventDamageFromCreaturesThisTurn,
    PreventCombatFromCreaturesWithoutKeywordThisTurn(Keywords),
    PreventAttackerCombatDamageThisTurn,
    PreventCombatDamageToPlayersThisTurn,
    PreventCombatFromCreaturesWithoutColorThisTurn(u8),
    /// Prevent up to this much damage to one exact target from one chosen source this turn.
    PreventChosenSourceDamageToTarget {
        group: u16,
        amount: u16,
    },
    /// Replace an exact target's next combat damage to players this combat and create that many tokens.
    PreventNextTargetCombatDamageToPlayersForTokens(Card),
    /// Copy a chosen card from the trigger's exact exile batch onto its token target.
    CopyChosenExiledTriggerCreature,
    /// The resolving controller ignores the legend rule for the rest of this turn.
    IgnoreLegendRuleThisTurn,
    /// Each recipient creates one batch with the same copiable values.
    CreateCopyToken {
        players: PlayerSet,
        subject: Subject,
        amount: AmountValue,
        tapped: bool,
        exceptions: CopyExceptions,
    },
    /// Create this many copies of each still-legal permanent target in one batch.
    CreateCopiesOfEachTarget(AmountValue),
    /// Freeze each surviving target's copy recipe, then create one simultaneous
    /// group with copiable exceptions, temporary keywords and end-step exile.
    CreateTemporaryCopiesOfEachTarget {
        exceptions: CopyExceptions,
        keywords: Keywords,
        exile_ability: u16,
    },
    /// Skip instructions unless this is the specified successful resolution this turn.
    IfThisAbilityResolutionNumber {
        number: u64,
        skip: usize,
    },
    /// Test this exact paid activation's ordinal among this ability's activations this turn.
    IfActivationOrdinalAtLeast {
        minimum: u64,
        skip: usize,
    },
    PutPowerExcessCounters {
        filter: CreatureFilter,
    },
    Suspect {
        subject: Subject,
    },
    Unsuspect {
        subject: Subject,
    },
    IfSubjectSuspected {
        subject: Subject,
        skip: usize,
    },
    UnsuspectCreatures {
        filter: CreatureFilter,
    },
    ReturnGrantedSourceWithSuspect {
        tapped: bool,
    },
    ReturnToBattlefieldSuspected,
    GiveGift,
    ReturnSpellToHand,
    ProhibitCastingThisTurn,
    /// All players are barred from casting these spell kinds through the end of the
    /// resolving controller's next actual turn.
    ProhibitSpellKindsUntilEndOfNextTurn(u16),
    /// Prohibit the selected players from casting the matching kinds during their next own turn.
    ProhibitSpellKindsOnNextOwnTurn {
        players: PlayerSet,
        kinds: u16,
    },
    ProhibitPlayersCastingThisTurn(PlayerSet),
    ProhibitPlaneswalkerLoyaltyThisTurn(PlayerSet),
    /// All players are barred from casting noncreature spells through cleanup.
    ProhibitNoncreatureCastingThisTurn,
    /// Selected players cannot cast noncreature spells until the controller begins their next turn.
    ProhibitNoncreatureCastingUntilNextTurn(PlayerSet),
    /// The resolving controller cannot cast any more spells until cleanup.
    ProhibitControllerCastingThisTurn,
    /// Count only spells actually cast after this instruction resolves.
    LimitFurtherControllerSpellsThisTurn(u8),
    PlayerHexproofThisTurn,
    /// The controller's spells and abilities can ignore an opponent's and opposing creatures' hexproof.
    IgnoreOpposingPlayerAndCreatureHexproofThisTurn,
    /// The controller gains hexproof from each specified color until cleanup.
    PlayerHexproofFromColorsThisTurn(&'static [ChoiceColor]),
    HarnessSource,
    GrantPermanentsThisTurn(Keywords),
    /// Grant keywords through cleanup to the permanents that are transformed now.
    GrantControlledTransformedPermanentsThisTurn(Keywords),
    /// The source damages the target creature as that creature deals its power to your player.
    DamageTargetAndTakeItsPowerDamage(u16),
    DamageTargetAndControllerByRandomHandManaValue,
    /// In one batch, damage each target and the controller of the resolving spell or ability.
    DamageTargetAndController {
        damage: i32,
        controller_damage: i32,
    },
    /// Sample the amount once, then damage each target and its controller simultaneously.
    DamageWithController {
        damage: i32,
        controller_damage: AmountValue,
    },
    IfGift {
        promised: bool,
        skip: usize,
    },
    /// Register an exact current target for a direct exile replacement until cleanup.
    ExileIfDiesThisTurn,
    /// Exile surviving creature targets whose signed power is at most the revealed cost creature’s.
    ExileTargetsAtMostRevealedCreaturePower,
    /// Until cleanup, opposing creatures that would die are exiled instead.
    ExileOpposingCreaturesThatWouldDieThisTurn,
    /// Exile creatures that would die this turn, including creatures entering later.
    ExileAllCreatureDeathsThisTurn,
    /// Exile creature cards still in the graveyard incarnation entered from the battlefield this turn.
    ExileCreatureCardsFromBattlefieldThisTurn,
    /// Queue a reflexive ability only when this exact Role actually enters attached.
    CreateTokensReflexive {
        token: Card,
        amount: u16,
        ability: u16,
    },
    SacrificeSourceIfAttachedCounters {
        minimum: u64,
    },
    /// Capture all actual created tokens for one reflexive trigger.
    CreateTokensReflexiveWithSubjects {
        token: Card,
        amount: u16,
        ability: u16,
    },
    AttachReflexiveSubjects,
    GrantEquippedAttackers(Keywords),
    /// Grant these keywords through cleanup to the currently equipped creatures you control.
    GrantControlledEquippedCreatures(Keywords),
    CreateRoleReflexive {
        token: Card,
        ability: u16,
    },
    /// The first fighter is the captured non-targeted successful-action subject.
    ReflexiveFight,
    /// Damage from a different object than the ability's source. With no
    /// player set, use the spell or ability's surviving legal targets.
    DamageByObject {
        actor: DamageActor,
        players: Option<PlayerSet>,
    },
    /// Use the exact pre-sacrifice Aura bearer and all creatures sharing a type with it.
    BoostBearerAndSharedTypes(EquipmentSpec),
    /// The resolving source damages the permanent it is or was attached to.
    DamageAttachedPermanent(i32),
    /// The resolving ability's source deals damage to its exact battlefield incarnation.
    DamageSource(i32),
    CreateRolesMatching {
        token: Card,
        filter: CreatureFilter,
    },
    ReturnToBattlefieldWithRole {
        token: Card,
    },
    CreateRole {
        token: Card,
        subject: Subject,
    },
    /// Excludes this cast, but includes an original spell when resolving an uncast copy.
    IfAnotherInstantSorceryCast {
        skip: usize,
    },
    IfAnotherSpellCast {
        skip: usize,
    },
    IfManaSpent {
        minimum: Option<u64>,
        maximum: Option<u64>,
        skip: usize,
    },
    IfActivationManaSpent {
        condition: ActivationManaCondition,
        skip: usize,
    },
    /// Branch on the poison count of a surviving target's current controller.
    IfTargetControllerPoisonAtLeast {
        minimum: u64,
        skip: usize,
    },
    /// Compare surviving card targets to a fixed or sampled mana value limit.
    IfTargetManaValueAtMost {
        maximum: AmountValue,
        skip: usize,
    },
    /// Check the current kinds of surviving targets, including tokens.
    IfTargetKinds {
        group: u16,
        kinds: u16,
        skip: usize,
    },
    /// Skip unless this group contains a surviving legendary permanent target.
    IfTargetLegendary {
        group: u16,
        skip: usize,
    },
    /// Save whether a surviving creature target is tapped before moving it.
    RememberTargetTapped,
    /// Branch on the current incarnation of a surviving target in one group.
    IfTargetEnteredThisTurn {
        group: u16,
        skip: usize,
    },
    /// Skip unless a surviving battlefield target in the active group matches now.
    IfLiveTarget {
        predicate: LiveTargetPredicate,
        skip: usize,
    },
    /// Check the chosen spell face before an instruction can remove that spell.
    IfTargetStackSpellHasSubtype {
        kinds: u16,
        subtype: &'static str,
        skip: usize,
    },
    /// Skip unless a surviving target in the active group is currently attacking a battle.
    IfTargetAttackingBattle {
        skip: usize,
    },
    IfTargetSpellManaValueAtMost {
        maximum: u64,
        skip: usize,
    },
    CounterThenDrawIfDiscounted,
    CounterAndDelayManaIfSubtype {
        subtype: &'static str,
        ability: u16,
    },
    /// Countering may fail; the spell's captured current controller still creates tokens.
    CounterAndCreateForController {
        token: Card,
        amount: u16,
    },
    /// Resolution-time life condition on the targeted player.
    IfTargetPlayerLife {
        life: i128,
        skip: usize,
    },
    /// The exact source permanent fights its targeted creature without targeting itself.
    FightSource,
    /// The exact source fights the exact creature referred to by its event, without targeting.
    FightEventCreature,
    /// The exact event creature fights a surviving creature target of this group.
    FightEventCreatureWithTarget(u16),
    /// The currently enchanted creature fights the targeted creature.
    FightAttached,
    DiscardManaValueLifeLoss,
    /// Mandatory one-card discard; only its actual land in your graveyard enters.
    DiscardThenReturnLand {
        tapped: bool,
    },
    PutLandCards {
        maximum: AmountValue,
        tapped: bool,
    },
    PutHandLands {
        maximum: AmountValue,
        tapped: bool,
    },
    PutHandCreatures {
        maximum: u16,
    },
    /// Optional resolution payment: selecting a legal filtered hand permanent pays
    /// before any replacement changes the resulting move. Decline skips a block.
    PutHandFiltered {
        filter: SearchFilter,
        skip: usize,
    },
    /// The same private choice, with a tapped entry instruction.
    PutHandFilteredTapped {
        filter: SearchFilter,
        skip: usize,
    },
    /// Privately deploy up to one qualifying hand permanent within the sampled limit.
    PutHandFilteredUpTo {
        filter: SearchFilter,
        maximum: AmountValue,
    },
    PutHandAndAttachEquipment {
        filter: SearchFilter,
    },
    PutHandCreature,
    PutHandCreatureAttacking {
        maximum: AmountValue,
    },
    /// Use the exact event creature's live or last known mana value as an exclusive bound.
    PutHandCreatureAttackingBelowEventManaValue,
    /// Optional private hand selection. An actual creature of this subtype enters tapped and attacking a chosen defender.
    PutHandCreatureSubtypeAttacking(&'static str),
    PutHandCreatureAndLand,
    PutHandPermanent {
        maximum: AmountValue,
        tapped: bool,
    },
    /// Declining skips the following conditional block, including when the hidden hand has no land.
    MayPutHandLand {
        tapped: bool,
        skip: usize,
    },
    /// Draw, then repeat the preceding optional hand-land action after this draw completes.
    DrawAndRepeatHandLand,
    PutHandLandWithLife {
        tapped: bool,
        subtype: &'static str,
        life: u16,
    },
    JobSelect {
        token: Card,
    },
    /// Create the entire replacement-adjusted event before optionally attaching
    /// this exact source to one of its created creatures, without targeting.
    CreateTokensThenMayAttachSource {
        token: Card,
        amount: u16,
    },
    /// Choose and pay X during resolution, then create a separate reflexive trigger.
    PayXReflexive {
        ability: u16,
    },
    /// Retain the exact entrant for the separate ability caused by paying X.
    PayXReflexiveForEntrant {
        ability: u16,
    },
    /// One reflexive trigger after one or more unit generic payments, with a finite bound.
    PayXReflexiveLimited {
        ability: u16,
        maximum: u32,
    },
    /// Pay any positive number of copies of the same mana cost, then queue
    /// one separately respondable ability with X equal to the paid count.
    PayRepeatedManaReflexive {
        ability: u16,
        unit: ManaCost,
    },
    /// Queue one reflexive trigger after paying a chosen positive number of one colored symbol.
    PayColoredUnitsReflexive {
        ability: u16,
        color: ChoiceColor,
        maximum: u32,
    },
    /// Pay a chosen number of one colored symbol, including zero, for a reflexive trigger.
    MayPayColoredUnitsReflexive {
        ability: u16,
        color: ChoiceColor,
    },
    /// Pay a chosen generic amount during resolution. The paid number supplies
    /// ChosenX to the continuing instructions; declining skips the given block.
    MayPayGenericX {
        maximum: Option<AmountValue>,
        skip: usize,
    },
    /// Pay a fixed mana cost plus a chosen amount of generic mana in this resolution.
    /// Continuing instructions read the paid X through ResolutionManaPaid.
    MayPayManaPlusX {
        cost: ManaCost,
        skip: usize,
    },
    /// One payer may pay one whole cost. Skip the dependent block on refusal.
    MayPayCosts {
        payer: PlayerSet,
        costs: &'static [ResolutionCost],
        skip: usize,
    },
    MayPayManaAlternatives {
        costs: &'static [ManaCost],
        skip: usize,
    },
    /// Endure on the exact recipient. Fixed amounts use the matching printed
    /// Spirit. Other amounts set its copiable base size at resolution.
    Endure {
        recipient: EndureRecipient,
        amount: AmountValue,
        token: Card,
    },
    /// One token whose copiable base power and toughness are the sampled quantity.
    CreateSizedToken {
        token: Card,
        size: AmountValue,
    },
    /// Create N tokens together, each with copiable base power and toughness N.
    CreateSizedTokenBatch {
        token: Card,
        size_and_count: AmountValue,
    },
    /// One tapped token with the sampled copiable base power and toughness.
    CreateTappedSizedToken {
        token: Card,
        size: AmountValue,
    },
    /// The surviving player target creates a token with a sampled copiable base size.
    /// Sample the size once. The resulting tokens each deal that amount to their creator.
    CreateSizedTokenThenDamageController {
        token: Card,
        size: AmountValue,
    },
    CreateSizedTokenForTargetPlayer {
        token: Card,
        size: AmountValue,
    },
    /// Sample this exact source's signed power and grant temporary keywords to all creation results.
    CreateTokenSizedFromSourcePower {
        token: Card,
        multiplier: u16,
        keywords: Keywords,
    },
    /// Create a token with sampled copiable power, fixed toughness and delayed cleanup.
    CreateSizedTokenThenCleanup {
        token: Card,
        power: AmountValue,
        toughness: i16,
        cleanup: crate::engine::temporary_tokens::TokenCleanup,
    },
    /// Set both copiable base stats to the signed total power of creatures actually sacrificed to cast the spell.
    CreateTokenSizedFromSacrificedPower {
        token: Card,
    },
    /// Preserve the signed toughness frozen by the sacrifice payment.
    CreateTokenSizedFromSacrificedToughness {
        token: Card,
    },
    /// Sample a common X/X base and schedule cleanup for all tokens actually created.
    CreateSquareTokenThenCleanup {
        token: Card,
        size: AmountValue,
        cleanup: crate::engine::temporary_tokens::TokenCleanup,
    },
    /// Set a token's copiable base power and toughness to the signed total
    /// power of the creatures captured by the triggering death batch.
    CreateSizedTokenFromDeathBatchPower {
        token: Card,
    },

    Mobilize {
        token: Card,
        amount: AmountValue,
    },
    SacrificeDelayedTokens,
    /// At the next end step sacrifice the same targets the resolving player still controls.
    SacrificeTargetsAtNextEndStep,
    /// Follow the current or last attachment, including an Equipment sacrificed as a cost.
    SacrificeAttachedAtNextEndStep,
    SacrificeAttachedCreature,
    /// Create a source-independent delayed ability for this exact source.
    SacrificeSourceAtEndCombat,
    SacrificeSource,
    /// The trigger always goes on the stack, even when the source escaped.
    SacrificeSourceUnlessEscaped,
    /// Sacrifice the exact source under its current controller (evoke).
    SacrificeSourceByController,
    SacrificeSourceIfNoPlaneswalker,
    /// Check the named counter after earlier instructions and costs, then sacrifice this exact permanent.
    SacrificeSourceWithoutCounter(CounterKind),
    /// Sacrifice the exact permanent chosen by the source's as-entry ability.
    SacrificeEntryChosenPermanent,
    /// Sacrifice the exact permanent described by this ability's subject.
    SacrificePermanentSubject(Subject),
    /// Grant a keyword this turn to the exact permanent selected as the source entered.
    GrantEntryChosenPermanentKeywords(Keywords),
    /// Pay a mandatory source sacrifice. A following Reflexive needs the
    /// actual sacrifice event, just as for MaySacrifice.
    SacrificeSourceOrSkip {
        skip: usize,
    },
    /// A sacrifice cost paid by the ability's controller. For an attachment
    /// grant the filter's "this" and "other" refer to the grantor, even if it
    /// has moved. A following Reflexive instruction supplies "when you do".
    MaySacrifice {
        filter: SacrificeFilter,
        remember: SacrificeValue,
        relative_to_grantor: bool,
        skip_if_unpaid: usize,
    },
    Train,
    /// Evolve only if the counter placement actually succeeds.
    Evolve,
    BecomeRenowned,
    /// If the exact source is not monstrous, put the counters on it, then
    /// mark it monstrous regardless of changes to the number placed.
    Monstrosity(AmountValue),
    PutSourceCounterReflexive {
        kind: CounterKind,
        amount: u64,
        ability: u16,
    },
    /// Offer a tap of the exact untapped source, then trigger on the actual tap.
    MayTapSourceReflexive {
        ability: u16,
    },
    /// Exile the graveyard target and make an ordinary token copy from its printed face.
    ExileAndCopyGraveyardCard,
    /// Add copiable exceptions to the graveyard card and remember all resulting tokens.
    ExileAndCopyGraveyardCardRememberEntrants(&'static CopyExceptions),
    ExileAndCopyNightmare,
    /// Exile surviving graveyard targets, then copy the actual exiled creatures
    /// in one event and sacrifice that token group at the controller's next end step.
    ExileGraveyardTargetsCopyUntilOwnEndStep,
    /// One cohort of 4/4 black Zombies with the printed mana costs.
    /// If required, include only cards that actually reached exile.
    ExileGraveyardTargetsCopyAsZombies {
        require_exile: bool,
    },
    /// Exile the exact graveyard creature card, copy its printed face after a
    /// successful exile, grant a lasting keyword, and sacrifice the actual token
    /// at the next end step.
    ExileGraveyardTargetCopyWithNextEndStepSacrifice {
        keywords: Keywords,
    },
    /// Exile the exact graveyard target, copy it as a token, and schedule its exile.
    ExileGraveyardTargetCopyWithNextEndStepExile {
        keywords: Keywords,
        ability: u16,
    },
    /// Exile the exact creature card, then copy it only if it actually reached exile.
    ExileAndCopyCreatureAs {
        base: (i16, i16),
        color: ChoiceColor,
        subtype: &'static str,
    },
    /// Exile the exact permanent, remembering a 1/1 white flying Spirit copy if it was not an Aura.
    ExileTargetRememberSpiritCopy,
    /// Create a copy of the creature's frozen pre-departure recipe, with these exceptions.
    CopyCreatureFromDeathEvent(&'static CopyExceptions),
    /// Exile the exact death arrival and link it to the added trigger on each resulting copy.
    ExileDeathAndCopyWithLinkedTrigger {
        exceptions: &'static CopyExceptions,
        ability: u16,
    },
    /// Schedule the dying permanent's copy with a fraction of its pre-death counters on entry.
    ScheduleDeathCopyWithCountersAtNextEnd {
        ability: u16,
        kind: CounterKind,
        divisor: std::num::NonZeroU16,
    },
    /// Optionally pay both life and exile of the exact death arrival, then copy its battlefield recipe.
    MayPayLifeExileDeathAndCopy {
        life: u16,
        exceptions: &'static CopyExceptions,
    },
    ExileOtherNightmares,
    /// Lock the total and the shares for the selected target group at announcement.
    DamageDivided {
        total: AmountValue,
        /// Retain only the creatures actually dealt damage.
        remember_creatures: bool,
    },
    /// Uses the same announcement and copy rules as divided damage.
    DistributeCounters {
        total: AmountValue,
        kind: CounterKind,
    },
    /// The controller may divide the whole amount among matching permanents of a targeted player.
    DistributeCountersAmongTargetPlayersPermanents {
        total: u16,
        kind: CounterKind,
        filters: &'static [BattlefieldFilter],
    },
    DamageByGroup {
        first: i32,
        other: i32,
    },
    /// Apply one simultaneous damage batch, with one amount for each original target group.
    DamageByGroupAmounts {
        amounts: &'static [u16],
        exile_if_dies: Option<DamageExile>,
    },
    DamageForExcess(AmountValue),
    RetainManaColorThisTurn(ChoiceColor),
    /// Destroy only the exact permanents in the preceding damage record.
    DestroyDamagedPermanents,
    /// Tap only the exact permanents in the preceding damage record.
    TapDamagedPermanents,
    DamageCannotBePreventedThisTurn,
    /// The selected players cannot gain life until this turn’s cleanup.
    ProhibitLifeGainThisTurn(PlayerSet),
    /// Opposing spells of these colors cannot target the resolving player's permanents this turn.
    ProhibitOpponentSpellTargetsByColorThisTurn(u8),
    /// Compute every affected player's loss before applying any of them.
    LoseLifeFraction {
        players: PlayerSet,
        fraction: LifeFraction,
    },
    /// Set the selected players' totals by gaining or losing the difference.
    SetPlayersLife {
        players: PlayerSet,
        value: ResolvedStatValue,
    },
    /// Each player's total becomes the count described relative to that player.
    SetEachPlayersLifeToCount(CountFilter),
    /// Exchange with the targeted player, optionally drawing the controller's actual loss.
    ExchangeLifeTotalsWithTarget {
        draw_controller_loss: bool,
    },
    /// Exchange the totals of both surviving player targets in this group.
    ExchangeTargetPlayersLifeTotals(u16),
    /// Exchange the resolving controller's life with the exact source creature's live power.
    ExchangeLifeWithSourcePower,
    /// Exchange target life with the exact source creature's live toughness.
    ExchangeTargetLifeWithSourceToughness,
    CopyTargetSpell {
        group: u16,
        retarget: bool,
        exceptions: CopyExceptions,
    },
    /// The spell's controller at resolution makes and may retarget the copy.
    TargetControllerCopiesSpell {
        group: u16,
    },
    CopyTargetAbility {
        group: u16,
        amount: AmountValue,
    },
    /// Copy the selected spell or ability, permitting legal new targets.
    CopyTargetSpellOrAbility {
        group: u16,
    },
    /// Copy the nonmana activated ability captured by this trigger, if it
    /// remains on the stack, with optional new targets.
    CopyCapturedActivatedAbility,
    /// Copy the captured spell or activation this many times with independent choices of new targets.
    CopyCapturedSpellOrActivatedAbility {
        amount: u16,
    },
    /// Flip once, advancing past the winning branch on a loss.
    IfCoinFlipWon {
        skip: usize,
    },
    /// Flip a coin, then create one of two reflexive triggers with the captured spell.
    FlipCoinForCapturedSpell {
        win: u16,
        loss: u16,
    },
    /// Flip two coins then grant the matching result to the exact source through cleanup.
    FlipTwoCoinsGrantSourceKeywords {
        both_heads: Keywords,
        both_tails: Keywords,
    },
    /// Flip a simultaneous set without calling the flips. Take one extra turn per head.
    FlipCoinsExtraTurns {
        coins: u16,
    },
    FlipCoinsSkipTurns {
        coins: u16,
    },
    /// Flip a group of individually labeled coins and destroy all tails together.
    FlipCoinsDestroyCreaturesExceptSubtypes(&'static [&'static str]),
    /// Make one copy of the entrant per consecutive win, with haste and a next-end-step exile.
    FlipUntilLossCopyEnteringCreature {
        ability: u16,
    },
    /// Copy the entering creature or its last known copiable values, then grant
    /// haste and exile the created token cohort at the beginning of the next end step.
    CreateHastyEnteringCreatureCopyNextEndExile {
        ability: u16,
    },
    /// Freeze half of each player's matching objects before anyone chooses.
    ChooseHalf {
        players: PlayerSet,
        kind: EffectChoiceKind,
        filter: SacrificeFilter,
        round_up: bool,
    },
    /// Each player draws the number they actually discarded, plus any bonus.
    DiscardThenDraw {
        players: PlayerSet,
        count: DiscardCount,
        bonus: u16,
    },
    /// Choose any number of cards to discard, saving the actual total as MovedCount.
    DiscardAnyRememberCount(PlayerSet),
    /// Mandatory opponent sacrifice, falling back to discard only if none is legal.
    OpponentSacrificeIfAbleElseDiscard {
        any: &'static [CostMatch],
    },
    /// Compare current target mana values at this instruction, after prior effects.
    DestroyTargetsAtMostManaValue(AmountValue),
    /// Destroy only surviving targets of this subtype as a single event.
    DestroyTargetsWithSubtype(&'static str),
    /// Record 1 if this destroys a token or a permanent you controlled, otherwise 0.
    DestroyThenRememberControlledOrToken,
    /// Destroy the target and remember whether it was controlled by the resolver, regardless of the outcome.
    DestroyThenRememberIfControlled,
    /// Reward once if an actual destruction included a creature controlled by this packet.
    DestroyTargetsThenSourceCountersIfOwnCreature {
        kind: CounterKind,
        amount: u16,
    },

    AdditionalCombat,
    /// Insert a combat after this phase with a live land-creature attack restriction.
    AdditionalLandCreatureCombat,
    /// Insert upkeep-only beginning phases after this controller's combat.
    AdditionalUpkeepsAfterCombat(AmountValue),
    /// If this is the turn's first end step, insert one more before cleanup.
    AdditionalEndStepIfFirst,
    /// Insert this many combats after the current main, then resume its frozen successor.
    AdditionalCombatsAfterCurrentMain(u16),
    /// Insert one combat and queue the supplied delayed trigger when that combat begins.
    AdditionalCombatAfterCurrentMainWithTrigger {
        ability: u16,
    },
    /// Source-independent repeated delayed trigger, expiring at cleanup.
    ScheduleBeginCombatThisTurn {
        ability: u16,
    },
    /// All current creatures whose exact objects declared an attack this turn.
    UntapCreaturesThatAttackedThisTurn,
    ExtraTurn {
        power_up_prohibited: bool,
    },
    /// Consecutive ordinary extra turns for this ability's controller.
    ExtraTurns(AmountValue),
    /// Schedule an additional turn for the surviving player target in this group.
    ExtraTurnForTargetPlayer {
        group: u16,
    },
    /// Queue a delayed trigger only if this extra turn reaches an end step.
    ExtraTurnWithEndTrigger(u16),
    /// Damage cannot be prevented during this exact additional turn. A specified
    /// trigger fires only if that turn reaches the beginning of an end step.
    ExtraTurnWithoutDamagePrevention {
        end_trigger: Option<u16>,
    },
    TransformSource,
    /// Set the game designation immediately, including all corresponding face changes.
    BecomeDayNight(DayNight),
    /// CR 701.49. The card library supplies the ordinary dungeons available outside the game.
    VentureIntoDungeon(&'static [Card]),
    /// CR 727. The catalogue supplies the sole dungeon available to an
    /// initiative venture when its recipient is not already in a dungeon.
    TakeInitiative(&'static [Card; 1]),
    /// Resolve one of the three inherent initiative triggers.
    ResolveInitiative,
    /// Become day at night, or become night otherwise.
    ToggleDayNight,
    /// Transform the legal permanent target, if possible.
    TransformTarget,
    /// Transform the exact untargeted entrant remembered by this trigger.
    TransformEnteringPermanent,
    /// Choose one matching permanent that can transform, if any.
    /// Choose any number of controlled permanents having every listed subtype, then transform them simultaneously if possible.
    TransformChosenControlledSubtypes(&'static [&'static str]),
    ChoosePermanentToTransform(TransformationFilter),
    /// Choose by characteristics, even when the selected permanent cannot transform.
    ChoosePermanentToAttemptTransform(TransformationFilter),
    /// Transform all matching permanents in one event.
    TransformPermanents(TransformationFilter),
    RequireBlocks(CreatureFilter),
    /// The chosen blocker must block this ability's source this turn if able.
    RequireTargetBlockSource,
    /// Bind a specific pair of independently legal target groups for this turn.
    RequireTargetBlock {
        attacker: u16,
        blocker: u16,
    },
    /// Install one independent rules requirement per exact subject.
    RequireSubjectCombat {
        subject: Subject,
        requirement: CombatRequirement,
        duration: CombatRequirementDuration,
    },
    /// Each exact target must attack in its controller's next combat if able.
    RequireTargetsAttackNextControllerCombat,
    /// Each exact target must attack this source during its controller's next turn if able.
    RequireTargetsAttackSourcePlaneswalkerNextTurn,
    /// The exact targets must attack a player if able until your next turn.
    RequireTargetsAttackPlayerUntilNextTurn,
    /// Goad each legal creature target until the resolving controller's next turn.
    GoadTargets,
    /// The exact targets cannot be blocked by creatures with this power or greater this turn.
    RestrictBlockerPower {
        group: u16,
        minimum: i32,
    },
    /// The exact subject cannot be blocked by creatures with the specified power or less this turn.
    ProhibitBlockerPowerAtMost {
        subject: Subject,
        maximum: i32,
    },
    /// Require each exact creature in the announced target group to be blocked this turn.
    RequireTargetsBlocked {
        group: u16,
    },
    /// Each eligible blocker must block the exact targets if able this turn.
    RequireAllBlockersForTargets {
        group: u16,
    },
    /// Require the exact subject to be blocked each combat this turn if able.
    RequireAllBlockersForSubject {
        subject: Subject,
    },
    RequireSubjectBlocked {
        subject: Subject,
    },
    /// A cumulative bonus through cleanup, or permission to block any number.
    AllowAdditionalBlocks {
        subject: Subject,
        additional: Option<u16>,
    },
    /// Marks the outlast keyword for activation triggers. The counter is
    /// placed by the following instruction as the ability resolves.
    ActivationOutlast,
    /// Definition header: announce X as a generic activation mana cost.
    ActivationX,
    /// Definition header for a single generic X fixed by the total mana value
    /// of this activated ability's face-up linked cards in exile.
    ActivationXFromLinkedExileManaValue,
    /// Definition header: pay the same chosen X in generic mana and source counters.
    ActivationXWithSourceCounters {
        kind: CounterKind,
    },
    /// Definition header for a variable activation with a minimum X.
    ActivationXWithMinimum {
        symbols: u16,
        minimum: u32,
    },
    /// An activated instance of this template cannot be copied.
    ActivationCannotBeCopied,
    /// Definition header: declare X for a nonmana cost and its target quantity.
    ActivationNonmanaX,
    /// Definition header: pay the announced X as an additional life cost.
    ActivationLifeX,
    /// Definition header: the single homogeneous target group requires exactly X.
    /// Its static minimum is zero; the announced cardinality is not narrowed to u16.
    TargetsExactlyX,
    /// Only this independent occurrence of "target" requires exactly the announced X.
    TargetGroupExactlyX(u16),
    DestroyCombatDamagedPlayersPermanents,
    /// Copy a permanent with replaced colors, base power/toughness and creature subtypes. Other card subtypes are retained.
    CreateCreatureFormCopyToken {
        subtype: &'static str,
        colors: u8,
        base: (i16, i16),
    },
    /// Copy an initially legal target, using the exact object's last copiable values if it left mid-resolution.
    CreateCopyTokenFromTargetWithLki,
    /// Copy the subject and schedule an exile trigger for the actual created group.
    CreateCopyTokenUntilNextEndStep {
        subject: Subject,
        amount: u16,
        ability: u16,
    },
    /// Copy the subject and schedule an end-of-combat exile for the actual created group.
    CreateCopyTokenUntilEndOfCombat {
        subject: Subject,
        amount: u16,
        ability: u16,
    },
    CreateCounteredCopyToken {
        subject: Subject,
        exceptions: CopyExceptions,
        kind: CounterKind,
        amount: u64,
    },
    ExileWarpedPermanent,
    ResolveSiegeDefeat,
    Crew {
        minimum: u16,
    },
    BecomeSaddled {
        minimum: u16,
    },
    /// A resolving designation, independent of any Saddle ability or payment.
    MarkSaddled(Subject),
    /// Choose current exact riders without targeting. Repeat the instruction
    /// for an independent choice from the same paid history.
    ChooseSaddleRiders(SaddleRiderEffect),
    /// Exiled creatures in the last result may be cast while the player
    /// controls a planeswalker of this subtype. Eligibility is fixed at exile.
    GrantExiledCreatureCastWhileControlPlaneswalker(&'static str),
    /// Exile one at a time and retain only the successful permanent hits.
    ExileUntilPermanents {
        amount: AmountValue,
        nonland: bool,
    },
    /// Exile from the top until a nonland is actually exiled, then grant only
    /// a cast of that exact card through this turn.
    ExileUntilNonlandCastThisTurn,
    /// Exile through the first nonland, then grant ordinary play of that exact
    /// card this turn, including a land face if one is available.
    ExileUntilNonlandPlayThisTurn,
    /// Each player exiles through their first nonland. The opponent excludes one nonland.
    ExileEachUntilNonlandCastRemainingFree {
        maximum_casts: u16,
    },
    /// Exile to the first nonland and grant that exact card a source-owned
    /// activated copy-and-paid-cast template. The caller shuffles first.
    ExileUntilNonlandGrantCopyCast {
        ability: u16,
    },
    /// The exiled activation source creates one copiable card copy and offers
    /// its controller an ordinary paid cast during this ability's resolution.
    CopyExiledSourceOfferPaidCast,
    /// Look at and play the live top card, using a life alternative for spells.
    GrantLibraryTopLifePlayUntilEndTurn,
    /// Grant normal play and private access to the live library top this turn.
    GrantLibraryTopPlayUntilEndTurn,
    /// This turn the target opponent cannot cast, and the controller may look at and
    /// play the top of that library, spending mana as any color for those spells.
    GrantTargetOpponentLibraryTopPlayUntilEndTurn,
    Forage {
        skip: usize,
    },
    CollectEvidence {
        threshold: u16,
        skip: usize,
    },
    /// Declare X, then pay that evidence cost before continuing the program.
    /// Use a separate optional choice when the payment is optional.
    CollectEvidenceX,
    /// Optionally exile the exact source card after death and collect evidence, then
    /// return its actual exiled cards tapped under their owners' control.
    ExileDepartedSourceCollectEvidenceReturnTapped(u16),
    /// Offer one immediate paid instant or sorcery cast from the actual
    /// exiles paid for this linked activation. Its graveyard move goes to the
    /// bottom of its owner's library instead.
    CastLinkedEvidenceInstantOrSorcery {
        activation: u16,
    },
    EvidenceWard(u16),
    IfEvidence {
        skip: usize,
    },
    /// Each selected player sacrifices a creature with greatest power.
    /// Remember the power of the creature actually sacrificed.
    SacrificeGreatestPower(PlayerSet),
    Reflexive {
        ability: u16,
    },
    /// Queue only for an actual chosen exile and capture its mana value for both modes.
    ReflexiveForChosenGraveyardExile {
        ability: u16,
    },
    /// The new ability explicitly refers to the permanent that initiated the parent trigger.
    ReflexiveForEntering {
        ability: u16,
    },
    /// Freeze a resolving amount for the new reflexive trigger's target qualification.
    ReflexiveWithTargetLimit {
        ability: u16,
        limit: AmountValue,
    },
    /// Immediately lose the game, independently of life total or state-based actions.
    LoseGame(PlayerSet),
    /// The controller exiles one owned hand or graveyard card or controlled permanent per unit.
    ExileOwnCardsOrControlledPermanentsRepeated(AmountValue),
    /// Each affected player loses if they own enough exiled cards with the named counter.
    LoseGameIfExiledCardsWithCounter {
        players: PlayerSet,
        kind: CounterKind,
        minimum: u16,
    },
    WinGame,
    /// Win if the resolving controller has no cards in their library.
    WinIfLibraryEmpty,
    /// Compare the controller's current library with a previously sampled quantity.
    WinIfLibraryAtMostRememberedCount,
    WinIfDistinctSubtypeNames {
        subtype: &'static str,
        minimum: u16,
    },
    /// Win if any one effective name belongs to this many controlled artifacts.
    WinIfSameNamedArtifacts {
        minimum: u16,
    },
    EndTurn,
    /// Definition-only ability header selected before targets.
    Modal {
        modes: &'static [SpellMode],
        selection: ModeSelection,
    },
    /// Skip the following block when its live condition is false.
    If {
        guard: StepGuard,
        skip: usize,
    },
    /// Skip the following block unless this exact resolving spell was its
    /// caster's first committed spell cast of the game.
    IfFirstSpellCastThisGame {
        skip: usize,
    },
    /// Historical paid qualification of the exact cast.
    Explore(Subject),
    /// Resolve each explore in order, with a fresh replacement and library choice.
    ExploreRepeated {
        subject: Subject,
        amount: AmountValue,
    },
    /// Return one graveyard target, then explore with the exact resulting permanent.
    ReturnToBattlefieldThenExplore(AmountValue),
    /// Destroy all other creatures if the exact source's current or last power equals 20.
    DestroyOthersIfSourcePowerTwenty,
    /// Select a door and perform a lock or unlock instruction during resolution.
    ChooseRoomDoor {
        selection: crate::engine::RoomSelection,
        operation: crate::engine::RoomOperation,
    },
    /// Skip a resolution branch if no door can receive the specified change.
    IfRoomDoorAvailable {
        selection: crate::engine::RoomSelection,
        operation: crate::engine::RoomOperation,
        skip: usize,
    },
    /// Look at the top two cards, manifest one and put the rest into the graveyard.
    ManifestDread,
    /// Manifest for the selected target group's controller, using resolution LKI after a move.
    ManifestDreadForTargetController,
    /// Each distinct owner of a card still in this ability's linked exile manifests dread.
    ManifestDreadForLinkedExileOwners,
    /// Attempt to counter the target spell, then have that spell's controller manifest dread.
    CounterAndManifestForController,
    /// Complete each manifest separately before proceeding to the next instruction.
    ManifestDreadRepeated(AmountValue),
    /// Put counters on each exact permanent created by this resolution's manifest sequence.
    PutCountersOnManifested {
        kind: CounterKind,
        amount: AmountValue,
    },
    /// Reveal the exact target. If it's a creature card that can turn face up, offer the next instruction.
    RevealFaceDownTargetAndMayTurnUp,
    /// Turn the exact face-down target up as an effect, without a special-action payment.
    TurnTargetFaceUp,
    /// Turn this exact permanent face down without moving it.
    TurnSourceFaceDown,
    /// Attempt to turn the exact source face up. Exile it on failure and remember the actual result.
    TurnSourceFaceUpOrExile,
    /// Return the exact graveyard arrival face down under its owner's control.
    ReturnDepartedPermanentFaceDown,
    /// Return the exact graveyard arrival face down under the trigger controller's control.
    ReturnDepartedPermanentFaceDownUnderYourControl,
    /// The resolving trigger may return its exact graveyard source face up or face down.
    MayReturnGraveyardSourceFaceUpOrDown,
    TurnEntryResultFaceUp,
    MayTurnControlledCreatureFaceUp,
    LookAtOpposingFaceDownCreaturesUntilEndOfTurn,
    /// Privately inspect the exact face-down creatures attacking or blocking now.
    LookAtFaceDownCombatCreatures,
    /// Privately inspect the exact face-down target without revealing it.
    LookAtFaceDownTarget,
    /// Put counters on the attacking attachment recipient and creatures you control sharing a type with it.
    PutCountersOnAttackBearerAndSharedCreatureTypes {
        kind: CounterKind,
        amount: u64,
    },
    /// Put counters on the controller's other creatures that share a creature type
    /// with the exact card exiled for this reflexive ability.
    PutCountersOnOtherCreaturesSharingExiledType {
        kind: CounterKind,
        amount: u64,
    },
    /// Skip if a face-down permanent entered under your control or you turned one face up this turn.
    SkipIfFaceDownEntryOrTurnUp(usize),
    /// When this exact target dies this turn, its controller's spell manifests dread.
    ManifestDreadWhenTargetDies,
    /// Delay token creation until this exact target dies during the current turn.
    CreateTokenWhenTargetDiesThisTurn(Card),
    /// Watch the first target in the selected group for its next death this turn.
    TriggerWhenTargetDiesThisTurn(u16),
    /// Manifest the top card of your library without looking at another card.
    ManifestLibraryTop,
    /// Use the targeted permanent's controller at resolution, including its last known controller.
    ManifestLibraryTopForTargetController,
    /// Exile the exact source and the top card face down, then shuffle and manifest the pile.
    ManifestShuffledSourceAndLibraryTop,
    /// Exile a targeted player's creature cards face down, then shuffle and manifest the pile.
    ManifestShuffledTargetGraveyardCreatures,
    /// The exact source becomes an Aura with enchant creature, retaining its other abilities.
    BecomeCreatureAura,
    /// Cloak the top card of the selected player's library under your control.
    CloakLibraryTop(PlayerSet),
    /// Shuffle the exact face-down exile receipts from the preceding choice, then cloak them.
    CloakShuffledRememberedExile,
    /// The resolving player chooses a card from their own hand to cloak.
    CloakFromHand,
    DestroyAndCreateForController {
        token: Card,
        amount: u16,
    },
    /// Destroy targets and retain the exact creature cards put into graveyards this way.
    DestroyTargetsRememberCreatureCards,
    /// Return those cards under your control and sacrifice them at your next end step.
    ReturnRememberedCardsForOwnEndStep,
    IfTeamwork {
        skip: usize,
    },
    /// Skip when the spell's optional blight cost was not paid.
    IfBlighted {
        skip: usize,
    },
    IfKicked {
        skip: usize,
    },
    /// Compare the Spectacle choice on this spell or its own entry event.
    IfSpectaclePaid {
        paid: bool,
        skip: usize,
    },
    IfBargained {
        skip: usize,
    },
    /// Live predicate on an exact resolving object, never on a reincarnation.
    /// Check the exact event object's subtype in its expected zone, or its last known subtype.
    IfEventObjectSubtype {
        subtype: &'static str,
        skip: usize,
    },
    IfSubject {
        subject: Subject,
        filter: CreatureFilter,
        skip: usize,
    },
    IfSubjectHasCounter {
        subject: Subject,
        kind: CounterKind,
        skip: usize,
    },
    /// Compare the exact subject's live counter total after any earlier instructions.
    IfSubjectCounterAtLeast {
        subject: Subject,
        kind: CounterKind,
        minimum: u64,
        skip: usize,
    },
    /// Live subtype check on one exact permanent, including noncreatures.
    IfSubjectSubtypeAny {
        subject: Subject,
        subtypes: &'static [&'static str],
        skip: usize,
    },
    IfSubjectSubtype {
        subject: Subject,
        subtype: &'static str,
        skip: usize,
    },
    /// Evaluate the current colors of the exact battlefield subject.
    IfSubjectColor {
        subject: Subject,
        color: ChoiceColor,
        skip: usize,
    },
    Skip(usize),
    /// Exile the exact surviving source and the filtered battlefield group simultaneously.
    ExileSourceAndBattlefieldGroup(&'static [BattlefieldFilter]),
    /// Simultaneously destroy other permanents with none of these live kinds or subtype.
    DestroyOtherPermanentsExcept {
        kinds: u16,
        subtype: &'static str,
    },
    /// Freeze a non-targeted battlefield group, then return it simultaneously.
    /// An all-or-nothing, simultaneous fixed exchange of exactly two legal objects.
    ExchangeControlTargets,
    ExchangeControlTargetGroup(u16),
    /// Exchange the exact surviving source and the single legal permanent target.
    ExchangeControlSourceAndTarget,
    TakeOpposingArtifactsUntilEndTurn,
    /// Gain control of all targets as a group, untap them and grant haste.
    TakeTargetsUntilEndTurn,
    /// Gain lasting control of the exact current tokens with this subtype, as one batch.
    GainControlOfTokensWithSubtype(&'static str),
    ReturnNewNonlandPermanents,
    GainControlUntilEndTurn,
    GainControlUntilEndOfNextTurn,
    /// Lock control through your next turn when a controlled Villain has greater mana value.
    GainControlConditionalVillainManaValue,
    /// Take a fixed cohort of the targeted player's creatures indefinitely.
    GainControlOfTargetPlayersCreatures,
    /// Gain control of the targeted player's permanents with any matching type.
    GainControlOfTargetPlayersPermanents {
        kinds: u16,
    },
    /// A fixed controller for this exact permanent, with no expiry or source dependence.
    GainControl {
        subject: Subject,
        controller: PlayerSet,
    },
    /// Grant control as one batch and save the number of actual gains as MovedCount.
    GainControlRememberCount {
        subject: Subject,
        controller: PlayerSet,
    },
    /// CR 701.72: acquire a permanent or put a creature card onto the battlefield
    /// with its entry counter and lasting Borg artifact-creature form.
    Assimilate(Subject),
    /// Assimilate one creature card linked to this source; if none is available,
    /// exile the independently targeted permanent with this same source.
    AssimilateLinkedExileOrExileTarget,
    /// Skip unless the named player controls an exact live permanent in this subject.
    IfSubjectControlledBy {
        subject: Subject,
        controller: PlayerSet,
        skip: usize,
    },
    /// Choose any number of Auras for controlled creatures. Each returned Aura
    /// is exiled on leaving, and all share one trigger at your next end step.
    ReturnGraveyardAurasToControlledCreatures {
        end_step_ability: u16,
    },
    /// Choose up to this many creature cards with a combined mana-value limit.
    ChooseGraveyardReturn {
        maximum: u16,
        total_mana_value: u64,
    },
    /// Choose exactly this many of your graveyard creature cards, or all if fewer.
    ChooseGraveyardReturnCount(AmountValue),
    /// Choose one creature card for entry and retain the choice even if entry fails.
    ChooseGraveyardCreatureReturnRememberChoice,
    /// Return a different creature card from your graveyard to your hand if able.
    ReturnAnotherGraveyardCreatureToHand,
    /// Optionally put a matching card from your graveyard onto the battlefield.
    MayReturnGraveyardPermanentMatching(&'static SearchFilter),
    /// If possible, choose one creature card in your graveyard and return it tapped.
    ChooseGraveyardCreatureReturnTapped,
    /// If possible, choose one creature card within the sampled mana value to return tapped.
    ChooseGraveyardCreatureReturnTappedAtMost(AmountValue),
    /// Return a card of an allowed permanent kind within the sampled mana value.
    ChooseGraveyardPermanentReturnAtMost {
        kinds: u16,
        amount: AmountValue,
    },
    /// Choose one of your graveyard creature cards to return with an entry counter.
    ChooseGraveyardReturnWithCounter(CounterKind),
    /// A specified player chooses one nonlegendary creature card in your graveyard.
    /// Return it under your control with a counter and the additional creature types.
    ChooseNonlegendaryGraveyardReturn {
        chooser: PlayerSet,
        types: &'static [&'static str],
        counter: CounterKind,
    },
    /// Put one creature card from either graveyard onto the battlefield under your control.
    ChooseGraveyardReturnFromEither,
    /// Choose up to this many creature cards from either graveyard and enter them together.
    ChooseGraveyardReturnFromEitherUpTo(u16),
    /// Mandatory nontargeted return; its exact entrant creates an indefinite delayed death trigger.
    ChooseGraveyardReturnFromEitherWithDeathTrigger {
        ability: u16,
    },
    /// Choose uniformly among the controller's graveyard cards and put that card in hand.
    ReturnRandomGraveyardCardToHand,
    /// Sample once from all cards, returning a creature to the battlefield
    /// and any other card to hand.
    ReturnRandomGraveyardCardByType,
    /// Sample only eligible cards in the controller's graveyard.
    ReturnRandomMatchingGraveyardCardToHand(CastFilter),
    /// Return a uniformly chosen creature card from your graveyard, optionally
    /// exiling the resulting permanent instead of a move to another zone.
    ReturnRandomGraveyardCreature {
        exile_on_exit: bool,
    },
    /// Choose one matching permanent card from each graveyard that has one;
    /// put all chosen cards onto the battlefield together under your control.
    ChooseGraveyardReturnFromEach {
        kinds: u16,
    },
    /// Choose one owned creature card for each available mana value; enter all together.
    ReturnGraveyardCreaturesOnePerManaValue(&'static [u64]),
    ReturnGraveyardManaValue {
        kinds: u16,
        value: AmountValue,
    },
    DestroyManaValue {
        kinds: u16,
        maximum: AmountValue,
    },
    DestroyNonlandsAtMostManaValue(AmountValue),
    /// Exile the exact battlefield source and all matching permanents and graveyard cards in one event.
    ExileSourceAndMatchingBattlefieldAndGraveyards {
        kinds: u16,
        maximum: AmountValue,
    },
    /// Simultaneously destroy permanents of these kinds at exactly this mana value.
    DestroyManaValueExactly {
        kinds: u16,
        excluded: u16,
        amount: AmountValue,
    },
    /// Choose one creature of at most this power per player when possible, then destroy the rest.
    DestroyCreaturesExceptChosenByPower(i128),
    /// The ability's controller chooses one creature for each player who controls any.
    /// Each player then sacrifices all other creatures they control in one batch.
    SacrificeCreaturesExceptOneChosenForEachPlayer,
    /// Each player chooses one permanent they control with any of these types in APNAP order.
    /// All other permanents of those types are then sacrificed simultaneously.
    SacrificePermanentsExceptEachPlayersChoice(u16),
    /// Affected players may save zero through the limit, then sacrifice their other creatures.
    SacrificeCreaturesExceptUpTo {
        players: PlayerSet,
        maximum: u16,
    },
    /// Each player keeps a nonland of each available type. Optionally let the
    /// spell's controller choose for both players. Sacrifice the rest together.
    SacrificeNonlandsExceptTypeChoices {
        by_controller: bool,
    },
    /// The controller keeps a permanent of each eligible type for each player.
    /// Lands can fill a type slot and are never sacrificed by this instruction.
    SacrificeNonlandsExceptChosenPermanentsByType,
    /// Each player chooses one controlled nonland, then return all other nonlands together.
    ReturnNonlandsExceptEachPlayersChoice,
    /// Each player chooses creatures within the power budget in APNAP order,
    /// then all unchosen creatures are sacrificed together.
    SacrificeCreaturesExceptEachPlayersChoice(i128),
    /// Starting with the controller, each player may choose a permanent controlled
    /// by the controller's opponent that meets this minimum mana value.
    ExileOpposingPermanentsChosenByEachPlayer(u64),
    /// Destroy a simultaneous group using current toughness, optionally saving graveyard receipts.
    DestroyCreaturesByToughness {
        maximum: AmountValue,
        remember: bool,
    },
    /// Destroy all creatures, remembering the controller's creature cards actually put into their graveyard.
    DestroyAllCreaturesRememberOwned,
    /// Record each successful destruction by the creature's last controller.
    DestroyCreaturesRememberControllers,
    /// Destroy the current matching permanents together and record each actual
    /// destruction by its controller before it left the battlefield.
    DestroyKindsRememberControllers(u16),
    /// Give each player one token per recorded destruction of a creature they controlled.
    CreateTokensForDestroyedCreatures(Card),
    /// Record each legal target by its current controller, then destroy them simultaneously.
    DestroyTargetsRememberControllers,
    /// Remember only the predeparture controllers of targets actually destroyed.
    DestroyTargetsRememberActualControllers,
    /// For each remembered destruction, reveal through and exile the first card
    /// with a matching kind in that controller's library. Enter the exiled
    /// cohort together, then shuffle the participating libraries.
    ReplaceRememberedDestructionsFromLibraries(u16),
    /// Record successful battlefield-to-exile moves, including tokens, by last controller.
    ExileTargetsRememberControllers,
    /// Give each player one token per permanent previously recorded for them.
    CreateTokensForRememberedControllers(Card),
    /// Destroy one simultaneous creature group excluding any of these live type bits.
    DestroyCreaturesWithoutKinds(u16),
    /// Destroy the creatures lacking this subtype in a single simultaneous event.
    DestroyCreaturesWithoutSubtype(&'static str),
    /// Destroy one simultaneous creature group with the indicated live legendary status.
    DestroyCreaturesByLegendaryStatus(bool),
    /// Destroy every other current creature dealt damage this turn.
    DestroyOtherDamagedCreatures,
    /// Change the status of every current permanent of any listed kind in one event.
    PhaseOutAll(u16),
    /// Choose up to the amount of controlled permanents, then phase them out together.
    PhaseOutChosenControlled {
        kinds: u16,
        maximum: AmountValue,
    },
    /// Phase out the exact surviving subjects simultaneously. Attachments phase out indirectly.
    PhaseOut(Subject),
    /// Phase out one target. It cannot phase in while the resolving controller
    /// continues to control the exact source.
    PhaseOutTargetWhileSourceControlled,
    /// Phase out the targeted player's creatures and hold the exact cohort out
    /// through the end of the resolving controller's next turn.
    PhaseOutTargetPlayerCreaturesUntilNextTurnEnd,
    /// Return the controller's graveyard permanent cards sharing any of the specified kinds.
    ReturnOwnedGraveyardPermanentsOfKinds(u16),
    /// Return a single group and bind the next step trigger to the actual entrants.
    ReturnGraveyardCreaturesAtMostWithDelayedStep {
        maximum: AmountValue,
        step: TriggerStep,
        relation: CastRelation,
        ability: u16,
    },
    /// Return all legendary permanent cards from the controller's graveyard together.
    ReturnOwnedGraveyardLegendaryPermanents,
    /// Return all physical cards of these kinds from your graveyard to your hand together.
    ReturnOwnGraveyardKindsToHand(u16),
    /// Return matching physical cards from all graveyards to their owners' hands together.
    ReturnEachGraveyardKindsToHand(u16),
    ReturnOwnGraveyardCreaturesWithPowerAtMost(i32),
    ReturnDiscardedThisTurnToHand,
    /// Return exact current graveyard cards of the given kinds put there this turn.
    ReturnOwnGraveyardKindsEnteredThisTurnToHand(u16),
    /// Simultaneously return the controller's nonland permanent cards.
    ReturnOwnedGraveyardNonlandPermanents,
    /// Simultaneously return the controller's nonland permanent cards up to this mana value.
    ReturnOwnedGraveyardNonlandPermanentsAtMost(u64),
    /// Simultaneously return every land card in the controller's graveyard tapped.
    ReturnOwnedGraveyardLandsTapped,
    /// Put the still-present graveyard arrivals recorded by this trigger onto the battlefield.
    ReturnGraveyardArrivalBatch {
        tapped: bool,
    },
    /// Return exactly one land from the controller's graveyard if possible.
    ChooseOwnGraveyardLandReturn {
        tapped: bool,
    },
    /// The resolving player chooses one land from the target player's graveyard.
    ChooseTargetPlayerGraveyardLandReturn {
        tapped: bool,
    },
    /// The resolving player may put a land from either graveyard under their control.
    MayChooseAnyGraveyardLandReturn {
        tapped: bool,
    },
    /// Each player sacrifices all creatures they control except the exact source.
    /// Remember the physical cards actually put into graveyards this way.
    SacrificeOtherCreaturesRememberGraveyard,
    /// Return each player's eligible cards simultaneously under their owners' control.
    ReturnGraveyardCreaturesToOwnersExceptRemembered,
    ReturnGraveyardCreatures {
        players: PlayerSet,
        maximum_mana_value: u64,
    },
    ExileTargetCreatureAndMatchingCardsFromController,
    /// Exile the targeted creature and its controller's same-named creatures.
    /// MovedCount is the number of original nontoken creatures actually exiled.
    /// Remember this count for their controller before the batch as well.
    ExileSameNamedCreaturesRememberNontokens,
    RevealTargetHandExileHandAndGraveyardExceptKinds(u16),
    DestroyTargetNameGroup,
    /// Target creature and each other creature with its name, through cleanup.
    GrowTargetCreatureNameGroup(i32, i32),
    ExileTargetAndItsControllersSameNameTokens,
    /// Return all permanents with none of these live card types simultaneously.
    ReturnPermanentsWithoutKinds(u16),
    /// Save the number of controlled nontokens moved by the return as MovedCount,
    /// including moves redirected to another zone.
    ReturnPermanentsWithoutKindsCountControlledNontokens(u16),
    ReturnBattlefield {
        filters: &'static [BattlefieldFilter],
        attacking: bool,
        players: Option<PlayerSet>,
    },
    /// Return the group simultaneously, saving the number of opposing controllers
    /// whose permanents actually moved to hand as MovedCount.
    ReturnBattlefieldCountOpposingControllers(&'static [BattlefieldFilter]),
    /// Return all nonlands at or below a sampled mana value in one batch.
    ReturnNonlandsAtMostManaValue(AmountValue),
    /// Damage the other live creatures of the current or last-known target controller.
    DamageOtherCreaturesOfTargetController {
        group: u16,
        amount: i32,
    },
    /// Destroy the target player's creatures and retain their exact initial cohort.
    DestroyTargetPlayersCreaturesRememberPower(u16),
    /// Damage the previously sampled player using signed live and departure power.
    DamagePlayerByRememberedCreaturePower,
    /// The target and the player defining the affected group can be
    /// independent choices. Revalidate each group even if the other is illegal.
    DamageTargetAndPermanents {
        target_group: u16,
        player_group: u16,
        target_amount: i32,
        permanent_amount: i32,
        kinds: u16,
        excluded_kinds: u16,
    },
    /// Damage the specified players and the Battles they currently protect in one event.
    DamagePlayersAndProtectedBattles {
        players: PlayerSet,
        amount: i32,
    },
    /// One damage batch to all creatures except the controller’s tokens.
    DamageCreaturesExceptControlledTokens(i32),
    /// One batch of damage to the creatures blocking this ability's source.
    DamageCreaturesBlockingSource(i32),
    /// Damage each creature and each planeswalker without the given subtype once.
    DamageCreaturesAndPlaneswalkersWithoutSubtype {
        subtype: &'static str,
        amount: i32,
    },
    DamageCreaturesWithoutSubtypeAndPlaneswalkers {
        subtype: &'static str,
        amount: i32,
    },
    /// Split the original damage event at lethal before applying prevention or other replacements.
    DamageTargetExcessToController(u16),
    CreateEmblem(Card),
    /// The selected players each own and control one new command-zone emblem.
    CreateEmblems {
        players: PlayerSet,
        factory: Card,
    },
    /// Choose a creature type, then create an emblem carrying that choice.
    CreateEmblemForChosenCreatureType(Card),
    /// This turn, the next batch of enchantment creatures to enter under your control
    /// each enter with this many additional +1/+1 counters.
    NextEnchantmentCreatureEntryCounters(u16),
    /// The controller’s next committed spell cast this turn cannot be countered.
    GrantNextSpellUncounterable,
    /// The next instant or sorcery cast from your hand this turn goes to
    /// its owner's hand instead of the graveyard as it resolves.
    ReturnNextHandInstantSorceryOnResolution,
    /// Spells currently controlled by this player cannot be countered until cleanup.
    GrantControlledSpellsUncounterableThisTurn,
    GrantSpellsCastUncounterableThisTurn {
        kinds: u16,
    },
    /// The resolving controller may cast their sorcery spells as though they had flash until cleanup.
    GrantSorceryFlashThisTurn,
    /// Only the next sorcery cast by this player before cleanup has this timing permission.
    GrantNextSorceryFlashThisTurn,
    /// The next creature cast this turn gets instant timing, cannot be countered,
    /// and enters with an extra +1/+1 counter for each such grant.
    GrantNextCreatureFlashUncounterableAndEntryCounter,
    /// Cast matching spell kinds as though they had flash. A zero mask permits all spells.
    GrantCastAsThoughFlash {
        kinds: u16,
        duration: CastFlashDuration,
    },
    /// Cast spells of this effective subtype as though they had flash until cleanup.
    GrantSubtypeCastAsThoughFlashThisTurn(&'static str),
    /// Until the controller’s next turn, permit creature spells as though they had flash and add one counter to each creature entering under that player’s control.
    CreatureFlashAndEntryCounterUntilNextTurn,
    /// Each creature that enters under this controller gets these additional +1/+1 counters.
    GrantCreatureEntryCountersThisTurn(u16),
    /// This turn, the controller may cast from their graveyard and their
    /// cards that would enter it from anywhere are exiled instead.
    GrantGraveyardSpellsAndExileCardsThisTurn,
    /// The next noncreature spell this turn has affinity for artifacts.
    GrantNextNoncreatureArtifactAffinity,
    /// Add to these players' generic spell costs until cleanup.
    IncreaseSpellGenericCostThisTurn(PlayerSet, u32),
    /// Affects opposing noncreature spell proposals until your next turn begins.
    IncreaseOpposingNoncreatureSpellCostUntilNextTurn(u32),
    Connive {
        subject: Subject,
        amount: AmountValue,
    },
    /// Counter a spell or ability unless its payer pays one complete cost.
    CounterUnlessPay {
        subject: CounterSubject,
        costs: &'static [ResolutionCost],
        exile: bool,
        unpaid_skip: usize,
    },
    ReturnSourceToHand(TargetZone),
    /// Return the source's current or last exact attached permanent to its owner's hand.
    ReturnAttachedPermanentToHand,
    /// Return the exact battlefield permanent that granted this attached ability.
    ReturnAttachmentGrantorToHand,
    /// The exact attachment's controller sacrifices it. Exposes that controller to the program.
    SacrificeAttachmentGrantor,
    ReturnSourceFromFirstPublicZoneToHand,
    ReturnDepartedSourceTransformedAttachedToTargetPlayer,
    /// Return this exact death's card transformed attached to the targeted permanent.
    ReturnDepartedSourceTransformedAttachedToTargetPermanent,
    /// Stop a targeted permanent’s activated abilities until its next actual untap.
    PreventTargetActivationsWhileTapped,
    /// Return the exact resulting graveyard card captured from this death event.
    ReturnEventCardToHand,
    /// Exile surviving graveyard arrivals, including merged components.
    ExileGraveyardArrival {
        from: TriggerObject,
        result: ArrivalExile,
    },
    /// Exile the exact event permanent, allowing its actual resulting cards to be played this turn.
    ExileEventPermanentPlayThisTurn,
    /// Return the exact battlefield permanent identified by this trigger to its owner's hand.
    ReturnEventPermanentToHand,
    /// Move the surviving cards from one death to their owner's library in owner order.
    PutDeathOnLibraryBottom(TriggerObject),
    /// Insert the source's exact surviving death or exile arrivals in their owner's library.
    PutDepartedSourceNthFromTop(u16),
    /// Attempt to pay the exact death-card cost before returning linked exiles.
    BottomDepartedSourceAndReturnLinkedExile,
    /// Return the exact card(s) produced by the triggering zone change.
    ReturnEventCard(ReturnSpec),
    ReturnSourceWithCounterAndEquipment(CounterKind),
    /// Return the exact death-event card, then modify only its actual entrant.
    ReturnSourceBlankWithHaste,
    /// Return this exact Aura from your graveyard already attached to its target.
    ReturnSourceAuraAttached,
    ReturnOpponentsBattlefieldGraveyardCardsAsFood,
    /// Return the exact death incarnation with its noncreature artifact form as it enters.
    ReturnSourceAsArtifact,
    /// Return the exact died source under its owner as a noncreature enchantment.
    ReturnSourceAsEnchantment,
    /// Return the exact card from its death event as a noncopiable land Aura.
    ReturnSourceAsLandAura(&'static LandAuraSpec),
    /// Return as a blank Aura enchanting a creature you control. The new
    /// activated ability belongs to the Aura and follows the exact attachment.
    ReturnSourceAsCreatureAura {
        activation: u16,
    },
    /// Return the exact graveyard source and legal targets together, tapped.
    ReturnSourceAndTargetsTapped,
    ReturnExiledSourceTapped,
    /// Return this card from your graveyard with the effects of CR 702.84a.
    Unearth,
    /// Give a targeted graveyard return the same post-entry effects as unearth.
    UnearthTarget,
    /// Return the source only if its exact graveyard incarnation remains.
    ReturnSource(ReturnSpec),
    /// Resolve a hand activation by putting its exact source in tapped and
    /// attacking the defender captured when its unblocked attacker was returned.
    PutHandSourceAttacking,
    /// Put the exact hand source onto the battlefield tapped and attacking, with
    /// its controller choosing a current defender as it enters (CR 508.4).
    PutHandSourceAttackingChosenDefender,
    /// Put the exact, still-in-hand source of an activation onto the battlefield.
    PutHandSourceOntoBattlefield,
    CounterRelated,
    AddPoison(PlayerSet, u16),
    /// Sample one resolved quantity and place that many counters on each selected player.
    PutPlayerCountersScaled {
        players: PlayerSet,
        kind: PlayerCounterKind,
        amount: AmountValue,
    },
    #[allow(dead_code, reason = "Gated typed proliferate foundation")]
    MayOpponent {
        skip: usize,
    },
    /// Offer the following payment block only when the controller can afford it.
    MayPayEnteringPower {
        skip: usize,
    },
    PayEnteringPowerLifeAndCounters,
    /// Offer an exact counter payment only when the resolving controller can pay.
    MayPayPlayerCounters {
        cost: PlayerCounterCost,
        skip: usize,
    },
    /// Choose a positive amount up to the controller's available counters, or
    /// decline with zero. The dependent block reads the amount actually paid.
    MayPayVariablePlayerCounters {
        kind: PlayerCounterKind,
        skip: usize,
    },
    /// Offer the exact evaluated cost, including a zero cost.
    MayPayScaledPlayerCounters {
        kind: PlayerCounterKind,
        amount: AmountValue,
        skip: usize,
    },
    /// Pay the counters when possible, otherwise skip the success block.
    PayPlayerCountersOrSkip {
        cost: PlayerCounterCost,
        skip: usize,
    },
    /// Pay life during resolution. If the player declines or cannot pay,
    /// skip the next instructions. No separate life loss is required.
    MayPayLife {
        payer: LifePayer,
        amount: AmountValue,
        skip: usize,
    },
    /// Freeze the current or last-known controller of the source's attached permanent
    /// as EventPlayer. Without a bearer, skip the dependent instructions.
    RememberAttachedController {
        skip: usize,
    },
    /// Draw the alternate quantity if this entry came directly or by cast from its owner's library.
    DrawForOwnLibraryEntry {
        normal: u16,
        library: u16,
    },
    DiscardThenPutLand {
        players: PlayerSet,
        amount: u16,
        tapped: bool,
    },
    /// Return up to one qualifying discarded card for each mana value, together.
    ReturnDiscardedByManaValue {
        kinds: u16,
        minimum: u16,
        maximum: u16,
    },
    Mill(PlayerSet, MillAmount),
    /// Mill for the controller, then deal the total mana value of the public results to the targeted player.
    MillControllerAndDamageTargetPlayerByManaValue(u16),
    /// Draw once and repeat the preceding mill when two cards it milled share a card type.
    DrawAndRepeatMillingIfSharedType,
    /// Repeat the preceding mill if two identifiable milled nonlands share a color.
    RepeatMillingIfTwoNonlandsShareColor,
    /// Inherent rad-counter trigger: mill, lose life, then remove rad counters.
    ResolveRadiation,
    IncreaseSpeed,
    /// Decrease a selected player's speed by one only while they strictly lead, with a floor.
    DecreaseLeadingSpeed {
        players: PlayerSet,
        minimum: u8,
    },
    /// Event-local self-replacements belong to this resolving instruction.
    #[allow(dead_code, reason = "Gated typed proliferate foundation")]
    PutPlayerCountersWithSelf {
        players: PlayerSet,
        kind: PlayerCounterKind,
        amount: u64,
        effects: &'static [SelfPlayerCounterTemplate],
    },
    /// Mill the specified number, then queue a reflexive ability only if all were milled.
    MillThenReflexive {
        amount: u16,
        ability: u16,
    },
    DrawForGraveyardsAtLeast(u16),
    /// Optionally take one exact card from this mill. Choosing it skips the
    /// fallback block even if a replacement changes its destination (CR 118.12).
    RecoverMilled {
        filter: MilledFilter,
        skip: usize,
    },
    CollectGraveyard,
    /// After prior milling, an empty library causes exact-source exile and a
    /// mandatory private selection/order of up to the available graveyard cards.
    RefillEmptyLibraryFromGraveyard(u16),
    /// Privately look at top one; optionally reveal a land to hand, otherwise
    /// optionally put that same exact card into the graveyard.
    LookTopLandThenMayGraveyard,
    LookTopMayPutLandOntoBattlefieldElseHand,
    /// Privately look at top one; optionally put the creature there onto the battlefield, else into hand.
    LookTopMayPutCreatureOntoBattlefieldElseHand,
    /// The optional land enters tapped. The looked card otherwise goes to hand.
    LookTopMayPutLandOntoBattlefieldTappedElseHand,
    /// Privately look, optionally take a card, then put any remaining lands in tapped and put the rest in the graveyard.
    LookTopOneToHandThenLandsTapped(AmountValue),
    /// Privately look at this many top cards and offer one spell from among them without paying its mana cost.
    CastLibraryTopFree(u16),
    CastLibraryTopUpToAttackingPower(u16),
    /// Privately look and cast a qualifying spell face with mana value at most this source's power.
    CastLibraryTopUpToSourcePower {
        amount: u16,
        spell_kinds: u16,
    },
    /// Look at that many top cards and offer a free cast with strictly lower mana value.
    CastLibraryTopBelowManaValue(AmountValue),
    /// Reveal this many cards and offer one spell with at most that mana value.
    /// Pair with BottomLookedLibraryRandom to move the exact uncast cards.
    RevealLibraryTopMayCastFreeUpTo(AmountValue),
    /// The opponent may put the revealed top card into the graveyard and
    /// take damage equal to its mana value. Otherwise put it into hand.
    RevealTopOpponentMayMillForDamage,
    /// Reveal the cohort, then for each card the opponent may pay life.
    /// Put unpaid cards into hand as chosen, then exile all paid cards.
    RevealTopOpponentMayPayLifeOrHand {
        count: u16,
        life: u16,
    },
    /// Privately look at the top card, allow one land play or a free spell
    /// within this inclusive bound, and move the unplayed card to hand.
    LookLibraryTopPlayFreeElseHand(AmountValue),
    /// Reveal exactly the top card, offer its spell below the exclusive bound,
    /// and move the exact uncast card to hand.
    RevealLibraryTopSpellBelowManaValueElseHand(AmountValue),
    /// Reveal the targeted player's top cards. The controller may cast up to
    /// the quota from the library for free; put the exact remainder into its
    /// owner's graveyard together.
    RevealTargetLibraryCastFreeElseGraveyard {
        cards: u16,
        casts: u16,
        spell_kinds: u16,
    },
    /// Reveal the exact top card and offer a land play or a free spell cast now.
    /// Exile the card if it is still in the library and was not played.
    RevealLibraryTopPlayFreeElseExile,
    /// Privately offer one immediate free spell from hand with at most this mana value.
    CastHandFreeUpTo(AmountValue),
    /// Privately offer one matching spell face from hand at exactly this mana value.
    CastHandFreeAtManaValue {
        value: AmountValue,
        filter: CastFilter,
    },
    /// Offer one eligible hand spell without paying its mana cost during resolution.
    CastFilteredHandFree(CastFilter),
    /// Choose privately. Only an incorrect guess by the damaged player
    /// permits an immediate free cast of the exact chosen card.
    GuessHandManaValueCastFree {
        greater_than: u64,
    },
    /// Cast any number of spells from the controller's current hand without paying their mana costs.
    CastAnyNumberFromHandFree,
    /// Offer one free spell from hand sharing a type with the triggering cast
    /// and with strictly lower mana value. Record whether the cast committed.
    CastHandFreeSharingCastType,
    /// Privately look at the current top and offer its free cast once this turn.
    LookLibraryTopMayCastFreeOncePerTurn,
    /// Reveal the current top. A land enters directly; a nonland can be cast in place for this mana cost.
    RevealTopLandOrCastFor(ManaCost),
    /// Reveal up to and including the first match, then offer that exact card for a free cast.
    /// BottomLookedLibraryRandom moves the entire uncast revealed remainder.
    RevealLibraryUntilMayCastFree(LibrarySelectionFilter),
    /// Privately remember the exact top card of each selected library for the controller.
    LookAtLibraryTops(PlayerSet),
    /// Privately inspect, without reordering or moving, the first N cards of the target's library.
    LookAtTargetLibraryTop(u16),
    /// The controller privately chooses whether to put the target player's looked-at card in its graveyard.
    LookAtTargetLibraryTopMayPutInGraveyard,
    /// Privately offer one immediate free permanent spell from hand up to this mana value.
    CastHandPermanentFreeUpTo(AmountValue),
    /// Offer one permanent spell face from hand with exactly this resolved mana value, recording its cast receipt.
    CastHandPermanentFreeAtManaValue(AmountValue),
    /// The cast face must have this permanent type.
    CastHandFreeUpToOfType {
        maximum: AmountValue,
        permanent_type: PermanentType,
    },
    BottomLookedLibraryRandom,
    ControlTargetPlayerNextTurn,
    /// The player takes an additional turn after the next actual turn.
    ControlTargetPlayerNextTurnWithFollowUp,
    ControlTargetPlayerNextCombat,
    ExileAllCreaturesRemember,
    /// Remember the exact physical cards actually exiled by this target group.
    ExileTargetsRemember,
    /// Exile legal target cards in one staged batch and retain actual exile results.
    ExileTargetCardsRemember,
    /// Opponent splits the remembered face-up exiles; controller puts one pile
    /// onto the battlefield under their control and the other into owners' graveyards.
    OpponentPartitionsRememberedExilesForBattlefield,
    /// Exile exact targets and put this counter on each physical card that arrives.
    ExileTargetCardsWithCounter(CounterKind),
    ExileTargetsReplaceWithSharedTypes,
    IfTargetHasUnearth {
        skip: usize,
    },
    /// Exile creatures simultaneously and count only those actually exiled, including tokens.
    ExileAllCreaturesCount,
    /// Exile every current colored permanent within the sampled mana-value ceiling.
    ExileColoredPermanentsAtMost(AmountValue),
    /// Exile the current permanents of two or more colors simultaneously.
    ExileMulticoloredPermanents,
    /// Exile every live nonland, nonlegendary permanent in one batch.
    ExileNonlegendaryNonlands,
    DeployHandCreaturesEach,
    /// Each player privately selects any number of lands in APNAP order; they enter together.
    DeployHandLandsEach,
    /// The controller privately chooses any number of creature cards in hand.
    DeployControllerHandCreatures,
    /// Privately choose any number of the resolving controller's hand permanents,
    /// then put the exact chosen cards onto the battlefield simultaneously.
    DeployHandPermanents,
    /// Privately choose any number of hand cards to enter as face-down 5/5 artifact creatures.
    DeployHandFaceDownArtifacts,
    /// Privately choose up to a fixed number of matching hand permanents and
    /// put them onto the battlefield as one batch.
    DeployFilteredHandPermanents {
        maximum: u16,
        filter: SearchFilter,
    },
    /// Privately choose up to one qualifying creature card in your hand or
    /// graveyard and put it onto the battlefield with the given counter.
    MayDeployFromHandOrGraveyard {
        filter: SearchFilter,
        counter: CounterKind,
    },
    /// Deploy an owned creature card after sampling the ceiling as this instruction resolves.
    MayDeployFromHandOrGraveyardAtMost {
        filter: SearchFilter,
        maximum_mana_value: AmountValue,
        counters: (CounterKind, u64),
    },
    MayDeployAttachmentToSource,
    ReturnExiledResultToHands,
    /// Put every still-exiled permanent card from the preceding exact library
    /// exile batch onto the battlefield, leaving nonpermanents in exile.
    PutRememberedExiledPermanentsOntoBattlefield,
    /// Put the face-up, still-exiled permanent cards matching this filter onto the battlefield.
    PutFilteredRememberedExiledPermanentsOntoBattlefield(RecoveryFilter),
    ExileDamagedLibraryUntilNonland,
    MayCounterSourceOtherwiseCast,
    /// Private look, optional exact card choice, then discard and a draw for that player.
    LookTargetHandMayDiscardThenDraw,
    /// Privately inspect the targeted player's hand, then continue the program.
    LookTargetHand,
    /// Privately inspect the hand of the player recorded by this event.
    LookEventPlayerHand,
    /// Privately inspect the targeted player's hand and optionally discard one nonland.
    LookTargetHandMayDiscardNonland,
    /// Privately inspect the targeted hand and choose a card for them to discard if able.
    LookTargetHandDiscard,
    /// Reveal the target's hand. Choose a nonland to discard, or optionally
    /// put a face-up exiled card they own into their graveyard.
    RevealTargetHandDiscardOrMoveExileToGraveyard,
    /// Independent optional choice, including when the preceding discard was impossible.
    MayPutTargetPlayersExiledAdventureInGraveyard,
    /// Inspect a targeted player's hand privately and optionally exile a nonland
    /// card from it while the exact source remains on the battlefield.
    LookTargetHandMayExileUntilSourceLeaves,
    /// Return a permanent, then have its owner choose a card to exile from hand.
    ReturnToHandThenOwnerExilesCard,
    /// Optionally reveal one card of this subtype from the controller's hand.
    /// Declining skips the following instructions.
    MayRevealHandSubtype {
        subtype: &'static str,
        skip: usize,
    },
    /// Privately choose any number of matching hand cards, then reveal them
    /// together and queue the reflexive ability even when none were chosen.
    RevealHandSubtypeThenReflexive {
        subtype: &'static str,
        ability: u16,
    },
    RevealTargetHandSubsetDiscard(AmountValue),
    /// Reveal the target's hand. Choose one nonland up to the given mana
    /// value and one card above it, as many as possible, then discard both together.
    RevealTargetHandDiscardManaValuePartition(u64),
    /// Reveal all cards and select a simultaneous discard, optionally by subtype.
    RevealTargetHandDiscardMatching {
        count: u16,
        subtypes: &'static [&'static str],
    },
    RevealTargetHandExileUntilSourceLeaves,
    /// Reveal the target's hand; exile one card without any excluded kind until this source leaves.
    RevealTargetHandExileExceptKindsUntilSourceLeaves {
        excluded: u16,
    },
    /// Reveal the opponent's hand, then exile a matching card until this exact source leaves.
    RevealOpponentHandExileUntilSourceLeaves {
        kinds: u16,
    },
    RevealTargetHandExileLinked,
    /// Link a mandatory nonland exile to the source for a separate return ability.
    RevealTargetHandExileLinkedForReturn,
    /// Reveal the full target hand, then optionally link one nonland exile.
    RevealTargetHandMayExileLinked,
    /// Exile top cards one at a time until an actual nonland exile. Offer only
    /// spells at or below the inclusive bound; otherwise put that card in hand.
    /// All other exiled cards stay in exile.
    ExileUntilNonlandCastOrHand {
        maximum_mana_value: u64,
    },
    /// Move actually exiled nonlands into hand, repeating at the stated mana value.
    /// Then deal one damage per actual hand arrival in a single damage instance.
    RepeatExileNonlandToHandThenDamageController {
        repeat_at_mana_value: u64,
    },
    /// Exile through this many qualifying nonlands. Offer one free cast, put
    /// one remaining qualifying card into hand, and randomly bottom the misses.
    ExileUntilNonlandsCastOneThenHand {
        count: std::num::NonZeroU16,
        maximum_mana_value: u64,
    },
    /// Exile from the targeted player's library through a nonland card, then
    /// offer that exact card as a free cast only during this resolution.
    ExileTargetLibraryUntilNonlandCastFree,
    /// Exile the actual prefix and grant the first nonland a normal-timing free cast until cleanup.
    ExileTargetLibraryUntilNonlandFreeThisTurn,
    /// Exile the target player's prefix through an instant or sorcery, offer
    /// that card for a free cast now, then return the remaining exiles randomly.
    ExileTargetLibraryUntilInstantSorceryCastAndBottom,
    /// Offer the exiled nonland only below the resolving ceiling for its chosen spell face.
    ExileUntilNonlandCastBelowOrHand(AmountValue),
    /// Optional one-card discard; actual nonland discard queues this template.
    MayDiscardNonlandReflexive(u16),
    /// Optionally discard one nonland card and queue this template.
    MayDiscardOneNonlandReflexive(u16),
    /// Select any number of cards privately and discard them as one batch.
    /// A successful discard queues this template with its actual discard count.
    MayDiscardAnyReflexive(u16),
    /// Select any number of matching cards privately for one discard receipt.
    MayDiscardMatchingReflexive {
        filter: SearchFilter,
        ability: u16,
    },
    /// Remember the exact public object produced by discarding one card.
    DiscardOneRememberCard,
    /// Immediately offer a free cast of the exact remembered discard result.
    CastRememberedDiscardFree,
    /// Discard one card and queue a reflexive ability with its frozen mana value.
    DiscardOneReflexiveManaValue(u16),
    /// All cards may be discarded. Only a known nonland queues the trigger.
    DiscardOneReflexiveNonlandManaValue(u16),
    DiscardOneReflexiveManaValueMatching {
        kinds: u16,
        ability: u16,
    },
    /// Choose this many discards simultaneously. Queue the reflexive ability only
    /// after that many cards actually moved, with their greatest known mana value.
    DiscardExactlyReflexiveManaValue {
        amount: u16,
        ability: u16,
    },
    /// Each distinct linked card owner creates one token sized by the sum of
    /// all cards still in exile for this exact acquired linked ability pair.
    CreateSizedTokensForLinkedExileOwners {
        token: Card,
    },
    /// Immediate free casts from the damaged player's top X, each mana value
    /// at most the frozen actual damage X; no shared mana-value budget.
    ExileDamageEventLibraryCastFree,
    /// Exile the specified number from the targeted player's library and allow
    /// lands and free spells from this exact cohort during this resolution.
    ExileTargetTopPlayFree(AmountValue),
    /// Immediately cast any number of spells from the target's top cards for free.
    /// The amount is both the exile count and the inclusive limit for each spell.
    ExileTargetTopCastFreeUpTo(AmountValue),
    /// Exile the controller's top cards. Immediately offer any number of spells
    /// whose chosen faces match the mask from among this exact batch for free.
    ExileTopCastFree {
        amount: AmountValue,
        kinds: u16,
    },
    /// Reveal the targeted player's hand. Choose one matching card from it and
    /// one from their graveyard, if present, then exile the selections together.
    ExileFromRevealedHandAndGraveyard {
        kinds: u16,
    },
    /// Reveal the targeted player's hand, then exile a single nonland from either zone.
    ExileNonlandFromRevealedHandOrGraveyard,
    /// Choose one nonland from the revealed hand or any card from the same player's graveyard.
    ExileRevealedNonlandOrAnyGraveyardCard,
    /// Reveal the targeted player's whole hand, then choose one matching card if able.
    /// Kind bits form a positive union; exile is permanent and has no source link.
    RevealTargetHandChoose {
        kinds: u16,
        exile: bool,
    },
    /// Reveal the targeted hand and exile one card meeting the mana-value floor.
    RevealTargetHandExileManaValueAtLeast(u64),
    /// The controller chooses one card matching both masks from the revealed hand.
    RevealTargetHandExileKindsOfColors {
        kinds: u16,
        colors: u8,
    },
    /// Publicly reveal one random card per indicated player, leaving it in hand.
    RevealRandomHandCard(PlayerSet),
    /// Reveal the targeted hand. If a matching card is chosen, skip the fallback and discard it.
    RevealTargetHandMayDiscard {
        kinds: u16,
        skip_if_chosen: usize,
    },
    /// Reveal the whole hand, skipping the fallback only when a nonland is chosen for discard.
    RevealTargetHandMayDiscardNonland {
        skip_if_chosen: usize,
    },
    /// Reveal the targeted player's entire hand, then exile one nonland if able.
    /// The packet controller chooses; any land type excludes a card from selection.
    RevealTargetHandExileNonland,
    /// Reveal and exile up to this many nonlands. Search separately for each
    /// actual exile's names, then shuffle once even if no cards were exiled.
    RevealTargetHandExileNonlandsAndSearch(AmountValue),
    /// Exile the target, then reveal its former controller’s hand and exile name matches
    /// if the legal target had this subtype immediately before the attempted move.
    ExileTargetRevealHandAndExileNameIfSubtype(&'static str),
    /// Reveal the targeted hand, exile a nonland if able, and retain its exact successful movement.
    RevealTargetHandExileNonlandRemember,
    /// After a successful exile of a card lacking this color, exile a card from your hand.
    RevealTargetHandMayExileNonlandThenExileOwnUnlessColor(ChoiceColor),
    /// Reveal the hand of the player in the original damage event and exile a chosen nonland.
    RevealDamagedPlayerHandExileNonland,
    /// Private look; choose up to one nonland, then its owner may play it with a tax.
    LookTargetHandMayExileNonlandWithPlaySurcharge(std::num::NonZeroU32),
    /// Private optional choice; only a successful exile lets that hand's owner draw.
    LookTargetHandMayExileNonlandThenVictimDraw,
    RevealTargetHandExileNonlandCastIfGift,
    /// Exile the chosen nonland and create a token if its mana value is within the limit.
    RevealTargetHandExileNonlandReward {
        maximum: u64,
        token: Card,
    },
    RevealTargetHandDiscardNonlegendaryNonland,
    RevealHandDiscard {
        excluded_kinds: u16,
    },
    RevealHandDiscardAtMost {
        excluded_kinds: u16,
        maximum: u64,
    },
    RevealHandDiscardAtLeast {
        minimum: u64,
    },
    DestroyLoseManaValue,
    SelectMilled(MilledSelectionSpec),
    SelectTargetPlayerMilled(MilledSelectionSpec),
    AttachSource,
    /// Attach as the first reconfigure ability. It is not an equip activation.
    ReconfigureAttach,
    /// Unattach the exact source of this ability, even if its bearer changed.
    UnattachSource,
    /// Unattach the Equipment currently enchanted by this Aura, using its last bearer if it left.
    UnattachEnchantedEquipment,
    Equip(EquipMode),
    /// Attach the source to the announced creature, or skip the conditional instructions.
    MayAttachSource {
        recipient: u16,
        skip: usize,
    },
    /// Attach a legal Aura in one target group to another group's recipient.
    MoveAuraByGroups {
        attachment: u16,
        recipient: u16,
    },
    /// Optionally attach the legal Aura or Equipment in one target group to another group's permanent.
    MayMoveAttachmentByGroups {
        attachment: u16,
        recipient: u16,
    },
    /// Attach the exact source Equipment to a creature you control without targeting.
    AttachSourceToControlledCreature,
    AttachSourceReflexive {
        ability: u16,
    },
    /// Attach the resolving Equipment to an exact, previously determined permanent.
    AttachSourceTo(AttachmentRecipient),
    /// Move this Aura to the exact non-targeted recipient if it can enchant it.
    AttachSourceAuraTo(AttachmentRecipient),
    AttachTargetEquipmentToEntering,
    /// The Equipment is targeted. Its intended bearer is the exact ability source.
    AttachTargetEquipmentToSource,
    /// Attach the exact Equipment that caused this entry trigger to its target.
    AttachEnteringEquipmentToTarget,
    UnattachEventObject,
    ExileAttached,
    /// One optional nontargeting Equipment attachment to the selected target group.
    MayAttachControlledEquipment {
        recipient: u16,
        required_subtype: Option<&'static str>,
    },
    /// Attach any number of controlled Equipment to the announced recipient simultaneously.
    MayAttachAnyControlledEquipment {
        recipient: u16,
    },
    /// Choose a controlled permanent, then any number of controlled Equipment to attach to it.
    AttachAnyEquipmentToChosenSubtype(&'static str),
    /// Assign up to one different controlled Equipment to each actual remembered entrant.
    MayAttachEquipmentToRememberedEntrants,
    /// Optionally attach one controlled Equipment to one actual remembered entrant.
    MayAttachOneEquipmentToRememberedEntrant,
    /// Move the triggering Aura to up to one actual remembered entrant without targeting.
    MayAttachEnteringAuraToRememberedEntrant,
    /// Attach one controlled Equipment and remember that exact object for the next end step.
    MayAttachControlledEquipmentUntilNextEndStep {
        recipient: u16,
        ability: u16,
    },
    /// Destroy the matching attachments in a single simultaneous event.
    DestroyAllAurasAndEquipmentAttachedToTarget {
        group: u16,
    },
    /// Destroy up to one Equipment attached to the announced recipient without targeting it.
    MayDestroyAttachedEquipment {
        recipient: u16,
    },
    DestroyAllEquipmentAttachedToTarget {
        group: u16,
    },
    /// Attach one surviving Equipment that was attached to the exact sacrificed source.
    AttachPriorSourceEquipment {
        recipient: u16,
    },
    /// Attach every eligible Equipment from the exact event subject to the source.
    AttachEventEquipmentToSource,
    /// Choose a legal creature of this subtype, then one Equipment from the reflexive event.
    MayAttachReflexiveEquipment {
        recipient_subtype: &'static str,
    },
    AttachEquipmentByGroups {
        equipment: u16,
        recipient: u16,
    },
    /// Queue one reflexive ability only for actual new attachments in this batch.
    AttachEquipmentGroupsReflexive {
        equipment: u16,
        recipient: u16,
        ability: u16,
    },
    AttachEquipmentToAttached {
        group: u16,
    },
    PutGrantorCounter(CounterKind),
    /// Remove one counter from the exact granting permanent, then destroy it if none remain.
    RemoveGrantorCounterThenDestroyIfEmpty(CounterKind),
    RemoveSourceCounterIfAny {
        kind: CounterKind,
        skip: usize,
    },
    /// Remove every counter of this kind from the exact battlefield source.
    RemoveAllSourceCounters(CounterKind),
    /// Remove this kind from the exact source and exile other nonlands up to the number removed.
    RemoveAllSourceCountersExileOtherNonlands(CounterKind),
    /// Offer to pay by removing exactly this many counters from the exact source.
    /// On decline or when unable to pay, skip the given number of instructions.
    MayPaySourceCounters {
        kind: CounterKind,
        amount: u64,
        skip: usize,
    },
    /// Offer an optional removal only while the exact source has this counter.
    MayRemoveSourceCounter {
        kind: CounterKind,
        skip: usize,
    },
    CreateTokenIfControllerSacrificed(Card),
    OpponentsDiscardTwoDrawUnlessTwoNonland,
    /// Each affected player discards one. Draw for each without a discard at this mana value or greater.
    DiscardOneEachDrawUnlessManaValue {
        players: PlayerSet,
        minimum: u64,
    },
    ChooseOutsideGameCard,
    /// Privately choose an owned outside card of this rules name, then reveal and admit it.
    ChooseNamedOutsideGameCard(&'static str),
    /// Privately select an owned creature card from outside the game and reveal it.
    ChooseOutsideCreatureCard,
    /// Privately select an owned noncreature card from outside the game and reveal it.
    ChooseOutsideNoncreatureCard,
    /// The controller may put a privately chosen owned outside card on their library.
    ChooseOutsideCardToLibraryTop,
    /// CR 701 learn: discard to draw, reveal an owned outside Lesson, or decline.
    Learn,
    /// One ordinary play this turn of an owned card from outside the game.
    GrantOutsidePlayUntilEndTurn,
    SearchLibraryOrOutsideLegendarySplit {
        maximum: u16,
        opponent_choices: u16,
    },
    RevealTwoOutsideCards,
    /// The instruction owns these self-replacements; they precede other effects.
    #[allow(
        dead_code,
        reason = "Synthetic outside admission self-replacement foundation"
    )]
    RevealTwoOutsideCardsWithSelf(&'static [SelfOutsideEntryTemplate]),
    /// Discard two, then create a reflexive trigger for actual nonland discards.
    DiscardTwoNonlandReflexive(u16),
    /// Discard one card, then queue this template only for an actual nonland discard.
    DiscardOneNonlandReflexive(u16),
    TargetStatsUntilNextTurn {
        power: i32,
        toughness: i32,
    },
    TargetStatsScaledUntilNextTurn {
        amount: AmountValue,
        power: i32,
        toughness: i32,
    },
    CreatureStatsUntilNextTurn {
        filter: CreatureFilter,
        power: i32,
        toughness: i32,
    },
    /// Choose during resolution, after sampling the quantity once for every player.
    ChooseObjects {
        kind: EffectChoiceKind,
        players: PlayerSet,
        filter: SacrificeFilter,
        amount: AmountValue,
        optional_skip: Option<usize>,
    },
    /// Choose one controlled permanent during resolution, even if the quantity is zero.
    ChooseControlledPermanentForCounters {
        filter: SacrificeFilter,
        kind: CounterKind,
        amount: AmountValue,
    },
    SacrificeOrLoseLife {
        players: PlayerSet,
        filter: SacrificeFilter,
        life: u16,
    },
    MaySacrificeOrLoseLife {
        players: PlayerSet,
        filter: SacrificeFilter,
        life: u16,
    },
    /// Resolve exploit by optionally sacrificing exactly one creature.
    Exploit,
    /// Sacrifice any number of matching permanents together and remember the actual count.
    MaySacrificeAnyNumber(SacrificeFilter),
    /// Save the actual sacrificed creatures' combined last-known power.
    MaySacrificeAnyNumberForPower(SacrificeFilter),
    /// May sacrifice a controlled permanent sharing any current card type with the target.
    MaySacrificeMatchingTargetCardType {
        skip: usize,
    },
    /// Skip the fallback when the opponent sacrifices a permanent sharing a remembered card type.
    OpponentMaySacrificeMatchingCardType {
        skip_if_paid: usize,
    },
    OpponentsSacrificeMatchingPaidCardTypes,
    /// Choose and link an opposing creature, then change other creatures' stats this turn.
    ChooseOpposingCreatureForDeparture {
        other_power: i32,
        other_toughness: i32,
    },
    SelectGroup(u16),
    Fight {
        source: u16,
        recipient: u16,
    },
    /// Each of two targeted creatures deals its current toughness to the other.
    /// This simultaneous noncombat damage does not cause a fight.
    ExchangeToughnessDamage {
        first: u16,
        second: u16,
    },
    /// Track excess dealt by the first creature during this fight.
    FightForExcess {
        source: u16,
        recipient: u16,
    },
    /// Each legal creature in the source target groups deals its current power
    /// times the factor to each recipient in a single simultaneous damage event.
    PowerDamage {
        sources: &'static [u16],
        recipients: CreaturePowerDamageRecipients,
        factor: u16,
    },
    /// Each matching permanent deals damage using its own power to the selected target group.
    PermanentsDealPowerDamage {
        filters: &'static [BattlefieldFilter],
        exclude_source: bool,
    },
    /// Each matching permanent deals damage equal to its power to itself simultaneously.
    PermanentsDealPowerDamageToThemselves(&'static [BattlefieldFilter]),
    /// Each matching permanent deals its own power to the indicated players without targeting.
    PermanentsDealPowerDamageToPlayers {
        filters: &'static [BattlefieldFilter],
        players: PlayerSet,
    },
    /// As above, using only sources with at least this much effective power.
    PermanentsDealPowerDamageAtLeast {
        filters: &'static [BattlefieldFilter],
        exclude_source: bool,
        minimum: i32,
    },
    /// Each matching permanent deals a fixed amount in the same damage batch.
    PermanentsDealFixedDamage {
        filters: &'static [BattlefieldFilter],
        exclude_source: bool,
        amount: u16,
    },
    /// The targeted permanents' controllers sacrifice them together. Each
    /// successful player reveals their top card and puts it onto the battlefield if permanent.
    SacrificeTargetsThenRevealTopPermanent,
    SacrificeTarget {
        group: u16,
    },
    /// A targeted planeswalker deals damage equal to its current loyalty.
    LoyaltyDamage {
        source: u16,
        recipient: u16,
    },
    /// If the creature dealing its power has trample, split off excess to the defender.
    PowerDamageWithTrample {
        source: u16,
        recipient: u16,
    },
    AddMana(ManaProduction),
    /// A resolving effect can use an amount captured on its stack item.
    AddManaScaled {
        players: PlayerSet,
        unit: ManaUnit,
        amount: AmountValue,
        quality: &'static ManaQuality,
    },
    IfSacrificedVehicle {
        skip: usize,
    },
    IfSacrificedOutlaw {
        skip: usize,
    },
    /// Skip unless an actual sacrifice paid for this item while its object was suspected.
    IfSacrificedSuspected {
        skip: usize,
    },
    /// Test the effective subtype of an object actually sacrificed as this
    /// ability's cost, frozen before its zone change.
    IfSacrificedKlingon {
        skip: usize,
    },
    /// Continue only if a creature actually sacrificed to the additional cost had this live subtype.
    IfSacrificedCreatureSubtype {
        subtype: &'static str,
        skip: usize,
    },
    /// Check the last-known legendary supertype of an actual sacrifice cost.
    IfSacrificedLegendary {
        skip: usize,
    },
    /// Continue only if the actual card discarded to pay this spell's cost was nonland.
    IfPaidDiscardWasNonland {
        skip: usize,
    },
    /// Check the effective creature types of a known card discarded to pay this cost.
    IfPaidDiscardWasSubtype {
        subtype: &'static str,
        skip: usize,
    },
    /// Resolve one instance of firebending and add its combat-retained red mana.
    AddCombatRed(AmountValue),
    /// Scry or surveil for one player, preserving private card order
    /// and the appropriate follow-up for cards that actually moved.
    /// Both players independently choose whether to scry one, then scry together.
    MayScryOneEach,
    ArrangeLibrary {
        player: PlayerSet,
        operation: LibraryArrangement,
        amount: AmountValue,
    },
    /// Apply the given characteristics together at a single timestamp.
    ChangeForm {
        subject: Subject,
        mode: AnimationTypeMode,
        spec: &'static AnimationSpec,
        colors: Option<u8>,
        /// An X/X form overrides the base stats with this quantity at resolution.
        base_size: Option<AmountValue>,
    },
    /// Permanently set the exact source's name and type, replacing its abilities.
    BecomeLegendaryEquipment {
        name: &'static str,
        equip: u16,
        power: i32,
        toughness: i32,
    },
    /// Animate and give the same incarnation a separate ability for that duration.
    AnimateSourceColoredWithAbility {
        spec: &'static AnimationSpec,
        colors: u8,
        kind: crate::engine::SelfGrantedAbilityKind,
    },
    /// Add creature and an ability at the same timestamp, preserving existing colors.
    AnimateSourceWithAbility {
        spec: &'static AnimationSpec,
        kind: crate::engine::SelfGrantedAbilityKind,
    },
    AnimateSourceWithAbilityIfNoncreature {
        spec: AnimationSpec,
        kind: crate::engine::SelfGrantedAbilityKind,
    },
    /// Add the creature type and legendary supertype, and set the name of the
    /// exact targets for the same duration as their animation.
    AnimateTargetsAsNamedLegendary {
        name: &'static str,
        spec: AnimationSpec,
    },
    /// Permanently add creature and set its base stats to its live mana value.
    AnimateTargetsWithManaValueBase,
    /// Set base stats from live mana value while animated through the controller's next turn boundary.
    AnimateTargetsWithManaValueBaseUntilNextTurn,
    /// Sample the source's signed power and toughness (or LKI) as the animation's base.
    AnimateTargetsWithSourceStats(AnimationSpec),
    AnimateTargetsWithAbility {
        spec: AnimationSpec,
        kind: crate::engine::SelfGrantedAbilityKind,
    },
    /// Add the creature type and set base stats while the exact source remains.
    AnimateTargetsWhileSourceRemains {
        artifact: bool,
        base: (i128, i128),
    },
    /// Add creature type, base stats, and keywords until the resolving controller's next turn.
    AnimateTargetsUntilNextTurn {
        creature_types: AnimationCreatureTypes,
        base: (i128, i128),
        keywords: Keywords,
    },
    /// Add creature type and subtypes, set color and base stats, and grant keywords
    /// until this exact source first untaps or leaves the battlefield.
    AnimateTargetsWhileSourceTapped {
        creature_types: &'static [&'static str],
        colors: u8,
        base: (i128, i128),
        keywords: Keywords,
    },
    /// Add artifact and creature and set base stats, preserving colors and subtypes.
    AnimateArtifactTargetsWhileSourceTapped {
        base: (i128, i128),
    },
    AnimateNoncreatureTargets(AnimationSpec),
    /// Add artifact without also granting creature or changing other characteristics.
    AddArtifactToTargets,
    AddCharacteristics {
        subject: Subject,
        addition: CharacteristicAddition,
    },
    /// Give the exact source a permanent name, legendary creature form and acquired ability.
    BecomeNamedLegendaryCreature {
        name: &'static str,
        base: (i128, i128),
        ability: crate::engine::SelfGrantedAbilityKind,
    },
    /// One permanent continuous effect sets card type, subtypes, color and base
    /// power/toughness and removes abilities from the exact targeted objects.
    RemoveAbilitiesAndBecomeCreature {
        color: ChoiceColor,
        creature_types: &'static [&'static str],
        base: (i128, i128),
    },
    MoveAllCountersFromSource,
    /// Move one counter only if both exact target groups remain legal.
    MoveCounterBetweenTargets {
        from: u16,
        to: u16,
        kind: CounterKind,
    },
    /// Select uniformly among the specified kinds absent from the live source.
    PutRandomMissingCounter(&'static [CounterKind]),
    MoveCountersFromSource {
        kind: CounterKind,
        amount: AmountValue,
    },
    /// Choose and move any amount of one counter kind from the source to its sole target.
    ChooseAmountToMoveCountersFromSource(CounterKind),
    /// Skip the following instructions if the exact source cannot receive counters.
    IfSourceCanReceiveCounters {
        skip: usize,
    },
    /// Test the exact source's current or last-known creature subtype.
    IfSourceCreatureSubtype {
        subtype: &'static str,
        skip: usize,
    },
    /// Test the exact source's current or last-known subtype, including Kindred sources.
    IfSourceSubtype {
        subtype: &'static str,
        skip: usize,
    },
    /// Skip unless the subject is one exact permanent that can receive counters.
    IfSubjectCanReceiveCounters {
        subject: Subject,
        skip: usize,
    },
    /// Put counters on the exact source as a cost during resolution (CR118.12).
    PaySourceCounterPlacement {
        player: PlayerSet,
        kind: CounterKind,
        amount: u16,
    },
    /// Put counters on one exact permanent as a cost during resolution.
    PaySubjectCounterPlacement {
        subject: Subject,
        player: PlayerSet,
        kind: CounterKind,
        amount: u16,
    },
    AnimateSourceIfNoncreature {
        spec: AnimationSpec,
        ability: u16,
    },
    SearchLibraryAndGraveyardWithXCounters {
        filter: SearchFilter,
        counter: CounterKind,
        haste_at: Option<u32>,
    },
    /// Choose a nonempty subset of the two zones and deploy one matching card
    /// with mana value at most the cost's frozen X.
    SearchLibraryAndOrGraveyardToBattlefieldUpToX(SearchFilter),
    /// Choose one or both zones and deploy one matching card.
    SearchLibraryAndOrGraveyardToBattlefield(SearchFilter),
    SearchUniquelyNamedAuraForSourceAtMostEventManaValue,
    /// Search for a creature of strictly lesser mana value than the departing event object.
    SearchCreatureBelowDepartureManaValueTapped,
    /// Search after the next creature cast, using that cast's actual mana value including X.
    SearchCreatureBelowCastManaValue,
    /// A nontargeted choice after any earlier instructions, bounded by the departure snapshot.
    ReturnGraveyardCreatureBelowDepartureManaValue,
    /// Search for a card of these kinds sharing at least one current or last-known source color.
    SearchSharingSourceColor {
        kinds: u16,
        destination: SearchDestination,
    },
    /// Reveal one card with the sampled mana value into hand, then shuffle.
    SearchExactManaValueToHand(AmountValue),
    /// Reveal one creature with exactly this mana value into hand, deferring shuffle to ShuffleAfterSearches.
    SearchCreatureExactManaValueWithoutShuffle(AmountValue),
    /// Put one creature with exactly this mana value onto the battlefield, then shuffle.
    SearchCreatureExactManaValueToBattlefield(AmountValue),
    SearchCreatureManaValue {
        maximum: AmountValue,
        destination: SearchDestination,
    },
    /// Search for one card with any of these kinds under a resolution-time mana value ceiling.
    SearchKindsAtMostManaValue {
        kinds: u16,
        maximum: AmountValue,
        destination: SearchDestination,
        reveal: bool,
    },
    /// Search for one card with a matching color and a resolution-time mana value ceiling.
    SearchColorsAtMostManaValue {
        colors: u8,
        maximum: AmountValue,
    },
    /// Search the library and graveyard for any number, then exile the selection.
    SearchLibraryAndGraveyardToExile(SearchFilter),
    SearchWithoutShuffle(SearchSpec),
    ShuffleAfterSearches,
    SearchScaled {
        spec: SearchSpec,
        maximum: AmountValue,
    },
    SearchLibraryAndOrGraveyardToHand(SearchFilter),
    /// Search at least one selected zone for one qualified card.
    SearchRequiredLibraryAndOrGraveyardToHand(SearchFilter),
    /// Search any of three independently opened sources for a single revealed card.
    SearchLibraryGraveyardOrOutsideToHand(SearchFilter),
    /// Optionally take one owned face-up card from exile or one offered outside card.
    ChooseOwnedExiledOrOutsideCardToHand(SearchFilter),
    /// Search for an exact mana value using a sacrifice paid during this resolution
    /// or when the resolving spell or ability was announced.
    SearchSacrificedManaValue {
        kinds: u16,
        increment: u16,
    },
    /// Find one card of these kinds up to the paid donor's mana value plus the increment.
    SearchSacrificedManaValueAtMost {
        kinds: u16,
        increment: u16,
    },
    SearchSacrificedManaValueWithEntryCounters {
        kinds: u16,
        increment: u16,
        counters: &'static [(CounterKind, u64)],
    },
    SearchSacrificedCreatureTypeAndManaValue {
        increment: u16,
    },
    /// Search up to the damage actually dealt to the source in this trigger event.
    SearchDamageReceived(SearchSpec),
    /// Qualify the creature search by the colors of the single sacrificed cost object plus one.
    SearchCreatureWithMoreColorsThanSacrificed(SearchSpec),
    /// Search for a creature card sharing a rules name with the legal target.
    SearchCreatureWithTargetName(SearchSpec),
    /// Choose hidden hand/library search zones, then find up to one card.
    SearchHandAndOrLibrary(SearchFilter),
    /// Choose one or more of your graveyard, hand, and library for one battlefield result.
    SearchGraveyardHandAndOrLibrary(SearchFilter),
    /// The found card enters attached to this ability's exact source.
    SearchGraveyardHandAndOrLibraryAttachedToSource(SearchFilter),
    /// Optionally search any of your graveyard, hand and library for one of each name.
    /// Put the chosen cards onto the battlefield together, then shuffle if you searched the library.
    SearchGraveyardHandLibraryForNames([&'static str; 2]),
    /// Remember the exact result of the immediately following library search.
    CaptureSearchResult,
    /// May immediately cast one spell from the exact exiled search result.
    CastExiledSearchResultFreeUpTo(u64),
    /// May immediately cast the exact exiled search result by paying its costs.
    CastExiledSearchResultPaid,
    /// Permit ordinary plays of the exact face-down search result while it stays exiled.
    GrantFaceDownSearchResultPlay,
    /// Put the exact search result into its owner's hand if still exiled.
    PutExiledSearchResultInHand,
    /// Compare the selected library card with the permanent sacrificed to cast this spell.
    IfSearchedCardCheaperThanSacrificed {
        skip: usize,
    },
    /// Test the revealed library card's legendary supertype even if its hand move was replaced.
    IfSearchedCardLegendary {
        skip: usize,
    },
    /// Test the first card found by the captured search, as it was in the library.
    IfSearchedCardHasKinds {
        kinds: u16,
        skip: usize,
    },
    IfSearchPutInHand {
        skip: usize,
    },
    /// Capture the first attempted entry of the next entry operation, including failure/decline.
    CaptureEntryResult,
    /// Trigger only for a successful entry, carrying its exact battlefield incarnation.
    ReflexiveForEntryResult {
        ability: u16,
    },
    /// Apply additions to the exact successful entrant captured by this resolution.
    AddEntryResultCharacteristics(CharacteristicAddition),
    /// Continue only if an exact successful entrant has any listed subtype.
    IfEntryResultSubtype {
        subtypes: &'static [&'static str],
        skip: usize,
    },
    /// Post-entry actions qualify using the effective controller at the entry event.
    PutCountersOnOwnEntryResults {
        kind: CounterKind,
        amount: u16,
    },
    TapOtherEntryResults,
    /// Copy the exact successful nonlegendary entrant with fixed copiable power and toughness.
    CopyNonlegendaryEntryResult {
        base: (i16, i16),
    },
    AnimateEntryResultIfSubtype {
        subtype: &'static str,
        spec: AnimationSpec,
    },
    /// Put counters on the exact successful entry, after it enters.
    PutEntryResultCounters {
        kind: CounterKind,
        amount: AmountValue,
    },
    PutEntryResultCountersIfKinds {
        kinds: u16,
        kind: CounterKind,
        amount: u16,
    },
    GrantEntryResultKeywords {
        keywords: Keywords,
        permanent: bool,
    },
    /// Grant keywords to the exact successful entrant until the resolving controller’s next turn.
    GrantEntryResultKeywordsUntilNextTurn(Keywords),
    /// Give the exact successful entrant the listed trigger templates indefinitely.
    GrantEntryResultTriggers(&'static [u16]),
    /// Give the exact successful entrant the ability until it leaves the battlefield.
    GrantEntryResultPermanentAbility(crate::engine::SelfGrantedAbilityKind),
    ScheduleEntryResultExile {
        own_end_step: bool,
    },
    ReturnGraveyardWithDelayedSacrifice(SearchFilter),
    /// Each returned permanent gains these keywords until end of turn.
    ReturnGraveyardTargetsWithKeywordsUntilEndTurn(Keywords),
    ReturnGraveyardTargetsWithHasteAndDelayedSacrifice {
        permanent_haste: bool,
    },
    ReturnGraveyardTargetsWithTemporaryStatsHasteAndDelayedSacrifice(Stats),
    ReturnGraveyardEquipmentAttachedToSource,
    AnimatePermanentGroup {
        filters: &'static [BattlefieldFilter],
        spec: AnimationSpec,
    },
    /// Animate a frozen nontargeted group until the resolving player's next turn.
    AnimatePermanentGroupUntilNextTurn {
        filters: &'static [BattlefieldFilter],
        creature_types: AnimationCreatureTypes,
        base: (i128, i128),
        keywords: Keywords,
    },
    /// Freeze the currently controlled permanents of these types. They become
    /// creatures of the given color, retaining other abilities and supertypes.
    ReplaceControlledPermanentForms {
        kinds: u16,
        color: ChoiceColor,
        spec: AnimationSpec,
    },
    /// Optionally behold a subtype, then untap the searched-for permanent.
    BeholdToUntapSearchResult(&'static str),
    /// Always offer a private choice, even with no eligible hand witness.
    MayBehold {
        subtype: &'static str,
        skip: usize,
    },
    /// Captured cast qualification, copied independently of the chosen witness.
    IfBeheld {
        beheld: bool,
        skip: usize,
    },
    /// Untap the searched permanent if its controller controls enough lands.
    UntapSearchResultIfLandsAtLeast(u32),
    /// Animate the exact land which entered through the captured search, then put counters on that object.
    AnimateSearchResultWithCounters {
        spec: AnimationSpec,
        colors: u8,
        counter: CounterKind,
        amount: AmountValue,
    },
    /// Battlefield results enter with all counters. A targeted object's
    /// controller is captured before it leaves the battlefield.
    SearchWithEntryCounters {
        player: PlayerSet,
        spec: SearchSpec,
        amounts: &'static [(CounterKind, u64)],
    },
    /// Search up to the saved actual result of the preceding move instruction.
    SearchTargetPlayerMovedCount(SearchSpec),
    /// Get both public choices in turn order before either hand moves.
    /// Shuffle includes the graveyard. Otherwise discard the hand.
    OptionalWheel {
        amount: u16,
        shuffle: bool,
    },
    /// Shuffle all selected hands and graveyards first, then draw in turn order.
    ShuffleHandAndGraveyardThenDraw {
        players: PlayerSet,
        amount: u16,
    },
    /// Shuffle hands and owned permanents into their libraries, then draw by actual arrivals.
    ShuffleHandsAndOwnedPermanentsThenDraw,
    /// Freeze the current controlled attacking creatures, then save successful moves.
    ExileAttackingCreatures(PlayerSet),
    ExileAndGainLifeEqualPower,
    /// Freeze the target's last battlefield toughness, then exile it. The next
    /// instruction can test the board after any linked returns have completed.
    ExileRememberToughness,
    /// Exile a targeted graveyard card, then read that card's resulting toughness.
    ExileGraveyardTargetGainToughness,
    /// Capture the destroyed land's controller, then offer both optional basic searches.
    DestroyLandAndSearch,
    /// Each player searches for a basic, puts it onto the battlefield, then shuffles.
    EachPlayerSearchesForBasicLand,
    /// Only the targeted land's controller may search for a basic.
    DestroyLandThenControllerMaySearch,
    /// The prior controller may search for one tapped basic, or two if a land was actually destroyed.
    DestroyThenControllerMaySearchExtraBasicForLand,
    SelectLibrary(LibrarySelectionEffect),
    SelectTopLandOrCreatureAtMost(AmountValue),
    /// The targeted creature's controller reveals through their first creature
    /// card, puts it onto the battlefield, and shuffles their library.
    DeployFirstCreatureFromTargetControllersLibrary,
    /// Each player looks privately, reveals in turn order, then all take their picks together.
    EachRevealLibraryToHand {
        look: u16,
        kind_groups: [u16; 2],
    },
    /// Put the selected lands onto the battlefield as one entry batch and
    /// sacrifice only their successful exact entrants at your next end step.
    SelectLibraryToSacrificeAtNextOwnEndStep(LibrarySelectionEffect),
    /// Save the exact card actually exiled by this library selection.
    SelectLibraryToExileRemember(LibrarySelectionEffect),
    /// Offer a free cast of the exact card saved by the preceding selection.
    CastRememberedExileFree,
    /// Offer each exact surviving exile for a free cast during this resolution.
    CastRememberedExilesFree,
    /// Reveal the top cards. The opponent exiles one nonland card and the rest
    /// go to hand. Save the exact exile for the following cast offer.
    OpponentExilesNonlandFromTop(u16),
    OpponentCastsRememberedExileFree,
    /// Cast at most this many spells from face-up cards the opponent owns in exile.
    CastOpponentFaceUpExileFree(u16),
    /// Offer each exact card exiled by this resolving effect, with a live mana-value ceiling.
    CastRememberedExileFreeUpTo(StatValue),
    /// Optionally cast one of the exact exiles free after at least this many actual exiles.
    /// Put the exact remaining exiled cards into hand after the offer.
    CastOneRememberedExileFreeThenRestToHand {
        minimum: u16,
    },
    /// Privately choose cards from the targeted player's top group, then
    /// exile the selection face down and put the rest on the bottom at random.
    SelectTargetLibraryFaceDownPlay {
        look: u16,
        count: u16,
        spend_any_mana: bool,
    },
    /// Privately choose one card from the targeted player's top cards to exile
    /// and cast. Put the rest on the bottom in a random order.
    SelectTargetLibraryFaceDownCast {
        look: u16,
    },
    /// Privately choose one card from this player's top cards to exile and cast;
    /// put the rest of the looked cards into their graveyard.
    SelectPlayerLibraryFaceDownCast {
        player: PlayerSet,
        look: u16,
    },
    /// Select cards for the hand and remember the actual number that moved there.
    SelectLibraryToHandRememberCount(LibrarySelectionEffect),
    SelectLibraryToHandGainLifeIfLegendary {
        effect: LibrarySelectionEffect,
        life: u16,
    },
    /// Reveal through the first match, attempt its normal entry, and put the
    /// other revealed cards on the bottom at random. Remember the reveal count.
    RevealUntilMatchToBattlefieldRememberCount(LibrarySelectionFilter),
    /// Select cards to enter and remember how many actual entrants have any of these kinds.
    SelectLibraryToRememberEntryCount {
        effect: LibrarySelectionEffect,
        kinds: u16,
    },
    /// Reveal the top cards, alternating the owner's hand and the opponent's
    /// choices for the bottom of that library, starting with the hand.
    AlternateRevealedLibraryPicks(u16),
    /// Enter first; optionally transform the exact actual entrant before the remainder.
    SelectLibraryThenMayTransform(LibrarySelectionEffect),
    /// Queue once with the exact Equipment that entered from the selection.
    SelectLibraryThenReflexiveEquipment {
        effect: LibrarySelectionEffect,
        ability: u16,
    },
    /// Finish selecting and moving the cards, then queue with the exact qualifying entrants.
    SelectLibraryThenReflexiveEntry {
        effect: LibrarySelectionEffect,
        ability: u16,
        kinds: u16,
    },
    NoMaximumHandSize,
    /// A timestamped reduction with no duration limit (CR 613.11).
    ReduceMaximumHandSize(u16),
    /// A spell grant expires as its controller's next turn begins.
    NoMaximumHandSizeUntilNextTurn,
    /// Apply while the resolving controller continuously controls this exact source.
    NoMaximumHandSizeWhileSourceControlled,
    ExileResolvingSpell,
    /// Return the exact resolving spell to its owner's hand.
    ReturnResolvingSpellToHand,
    UntapLands(u16),
    /// Choose up to this many controlled lands to untap without targeting them.
    UntapControlledLandsUpTo(u16),
    /// Continue only when this sampled nonnegative amount has the requested parity.
    IfAmountParity {
        value: AmountValue,
        odd: bool,
        skip: usize,
    },
    /// Sample a nonnegative count once for later instructions in this program.
    RememberCount(AmountValue),
    IfAmountAtLeast {
        value: AmountValue,
        minimum: u128,
        skip: usize,
    },
    /// Branch on an exact current or last known quantity.
    IfResolvedStatAtLeast {
        value: ResolvedStatValue,
        minimum: i128,
        skip: usize,
    },
    /// Compare signed powers at this point in the program, after earlier changes.
    IfEnteringPowerGreaterThanSource {
        skip: usize,
    },
    RevealUntilLandToGraveyard(PlayerSet),
    /// Reveal through this many lands or exhaustion, then move the prefix together.
    RevealUntilLandsToGraveyard {
        players: PlayerSet,
        count: u16,
    },
    /// Reveal through the first creature, set the exact source's sampled base stats,
    /// then put only the public prefix on the bottom in owned random order.
    RevealUntilCreatureSetSourceBaseUntilNextTurn {
        multiplier: i32,
    },
    Damage {
        amount: AmountValue,
        mode: DamageMode,
    },
    DamageRandomOpposingCreature(i32),
    /// Grant to still-live targets in this group other than the preceding damage choice.
    GrantKeywordsToUnchosenTargets {
        group: u16,
        keywords: Keywords,
    },
    /// Sample the amount once per resolution. Each legal target occurrence contributes to its recipient’s single simultaneous damage event.
    DamageAllTargetsScaled(AmountValue),
    ChooseCreatureType,
    ChooseSecretCreatureType(&'static [&'static str]),
    IfTargetHasRevealedCreatureType {
        skip: usize,
    },
    ReturnChosenCreatureTypeFromGraveyard,
    ReturnCreatureSubtypeFromGraveyard(&'static str),
    ReturnUpToChosenCreatureTypeFromGraveyard(u32),
    /// May deploy a matching permanent from hand with haste, then sacrifice it at the next end step.
    PutHandPermanentHasteSacrifice(SearchFilter),
    /// May deploy a matching permanent from hand and sacrifice it at the next end step.
    PutHandPermanentSacrifice(SearchFilter),
    PutHandCreatureHasteSacrifice {
        maximum_total_stats: u64,
    },
    ExileNonlandLifeFreeCast,
    /// Exile through the first actual nonland exile and offer that card now
    /// with a discard as the alternative to its mana cost.
    ExileUntilNonlandCastByDiscarding,
    MarkCastDreamExile,
    CastOwnedDreamCard,
    /// Exile successive top cards until their actual total mana value reaches the minimum.
    ExileUntilTotalManaValue {
        players: PlayerSet,
        minimum: u16,
    },
    ExileUntilManaValueFreeCast {
        players: PlayerSet,
        minimum: u16,
    },
    RevealHandForControlledCast(AmountValue),
    /// Reveal the controller's hand. Skip unless they own a card with this
    /// name in each of hand, graveyard, face-up exile and battlefield.
    RevealHandCheckOwnedName {
        name: &'static str,
        skip: usize,
    },
    /// Reveal the controller's hand, then skip unless it contains enough distinct mana values.
    RevealHandCheckDistinctManaValues {
        minimum: u16,
        skip: usize,
    },
    ExileTopChoosePlay {
        amount: AmountValue,
        next_turn: bool,
    },
    /// Exile the opponent's top X cards; this ability's controller chooses one
    /// opponent-owned land among those exact results to play while exiled.
    ExileOpponentTopChooseLandPlayWhileExiled(AmountValue),
    /// Choose any number of face-up exiled land cards owned by the selected
    /// player and put those exact cards onto the battlefield under your control.
    PutTargetPlayersExiledLandsOntoBattlefield,
    /// Each legal targeted player searches privately for one card, then shuffles
    /// their library and puts the selected card on top without revealing it.
    EachTargetedPlayerSearchesToTop,
    /// The selected player searches their library. A target's controller
    /// is captured before any preceding instruction moves the target.
    SearchFor {
        player: PlayerSet,
        /// An unqualified search must find the maximum, or all remaining cards.
        required: bool,
        spec: SearchSpec,
    },
    /// Damage legal targets in the selected group using the other legal target's
    /// power captured at resolution start, before any instruction moves it.
    DamageByTargetPower {
        power_group: u16,
    },
    GrowRememberedDamagedCreatures {
        power: i32,
        toughness: i32,
    },
    /// Apply both effects through cleanup to the exact creature recipients
    /// of positive damage recorded by the preceding batch.
    RemoveKeywordsAndExileDamagedCreaturesIfTheyDie(Keywords),
    PreventDamagedCreaturesBlockingThisTurn,
    /// Only players actually damaged by the preceding remembered batch discard.
    DiscardDamagedPlayers(u16),
    /// Skip the next instructions unless a player received positive damage in the saved batch.
    IfDealtDamageToPlayer {
        skip: usize,
    },
    /// Test the actual recipients, after prevention and redirection, at damage time.
    IfDealtDamageToPermanentWithoutColor {
        color: ChoiceColor,
        skip: usize,
    },
    /// A lasting prohibition for actual player recipients of the remembered batch.
    DamagedPlayersCannotGainLifeForGame,
    DamagePlayers(PlayerSet, AmountValue),
    /// The event object deals simultaneous damage using live or last-known characteristics.
    EventObjectDamagesOtherCreaturesAndPlayers(AmountValue),
    /// Deal one damage batch to opponents, retaining its actual player recipients.
    DamageOpponentsRecordPlayers(AmountValue),
    /// Damage the player or planeswalker the source is attacking.
    DamageAttackedPlayerOrPlaneswalker(i32),
    /// Deal damage to the exact battlefield object referenced by the event, without targeting.
    DamageToEventObject {
        amount: AmountValue,
        /// Optionally retain actual damage recipients that had this subtype.
        remember_subtype: Option<&'static str>,
    },
    /// One damage event to the exact event object and its current or last-known controller.
    DamageToEventObjectAndController {
        permanent: u32,
        controller: u32,
    },
    /// Require a qualifying permanent to appear in the preceding damage receipt.
    IfDealtDamageToRememberedPermanent {
        skip: usize,
    },
    RemoveFromCombat(Subject),
    /// Creatures blocked by the selected blocker during this combat gain trample this turn.
    GrantTrampleToCreaturesBlockedByTarget,
    /// The exact creature hit by the source becomes a copy of the source.
    CopySourceOntoCombatDamageRecipient,
    /// Follow the exact nontargeted event object through resolution.
    TapEventObjectAndSkipNextUntap,
    /// One simultaneous tap event for the exact source and all surviving targets.
    TapSourceAndTargets,
    /// Freeze the group at resolution. All additional predicates must hold.
    /// These are characteristic checks, never targeting restrictions.
    AffectBattlefieldGroup {
        group: BattlefieldGroup,
        predicates: &'static [TargetPredicate],
        effect: BattlefieldGroupEffect,
    },
    /// Skip the next actual untap step for each chosen player.
    SkipNextUntapStep(PlayerSet),
    /// Tap the exact matching permanents, which cannot untap in each selected player's next untap step.
    TapPermanentsAndPreventPlayersNextUntap {
        players: PlayerSet,
        kinds: u16,
    },
    /// Grant target land colorless mana until the paid exiled source is cast.
    GrantLandManaUntilSourceCast,
    /// Freeze the controller's current lands, granting one tap ability per recipient.
    GrantControlledLandManaUntilCleanup {
        colors: u8,
    },
    /// Grant the targeted land a tap ability for one mana of any listed color.
    GrantLandManaChoiceUntilSourceCast {
        colors: u8,
    },
    /// Sample the threshold and eligible controlled creatures before the counter batch.
    PutControlledCreatureCountersBelowToughness {
        threshold: AmountValue,
        kind: CounterKind,
        amount: u32,
    },
    SetBaseStats {
        subject: Subject,
        power: Option<i128>,
        toughness: Option<i128>,
    },
    /// Change only layer 7b for the targeted creatures until the controller's next turn.
    SetTargetCreatureBaseUntilNextTurn {
        power: i128,
        toughness: i128,
    },
    /// A lasting layer-7b base P/T change on exact object incarnations.
    SetBaseStatsPermanent {
        subject: Subject,
        power: Option<i128>,
        toughness: Option<i128>,
    },
    /// Sample signed source P/T once, using departure LKI if its exact object left.
    SetBaseStatsFromSource {
        subject: Subject,
    },
    /// Freeze one non-targeted group and sampled signed values until cleanup.
    SetPermanentGroupBaseStats {
        filters: &'static [BattlefieldFilter],
        exclude_source: bool,
        power: Option<ResolvedStatValue>,
        toughness: Option<ResolvedStatValue>,
    },
    SetResolvedBaseStats {
        subject: Subject,
        power: Option<ResolvedStatValue>,
        toughness: Option<ResolvedStatValue>,
    },
    /// Apply the signed bonus multiplied by the sampled amount, normally one.
    Grow {
        subject: Subject,
        amount: AmountValue,
        power: i32,
        toughness: i32,
    },
    /// Apply an ordinary temporary bonus and trigger only if this change makes the source's power exactly the threshold.
    GrowSourceWithPowerReflexive {
        power: i32,
        toughness: i32,
        threshold: i32,
        ability: u16,
    },
    /// Count this exact activated ability's resolutions this turn, then give its bearer +X/+0.
    GrowAttachedByAbilityResolutions,
    /// Replace creature types until the affected permanent changes zones.
    #[allow(
        dead_code,
        reason = "Core instruction is scenario-tested while complete-card consumers remain gated"
    )]
    /// A permanent, exact-incarnation evolution, conditional at resolution.
    EvolveSource {
        required: &'static str,
        types: &'static [&'static str],
        stats: Option<Stats>,
        keywords: Keywords,
        ability: Option<u16>,
    },
    /// Permanent additive creature subtypes on the exact selected subjects.
    AddCreatureTypes {
        subject: Subject,
        types: &'static [&'static str],
    },
    /// Permanently add creature types to the current controlled creature cohort.
    AddControlledCreatureTypes(&'static [&'static str]),
    /// Change the exact recipients' creature types until cleanup.
    ChangeCreatureTypesUntilEndTurn {
        subject: Subject,
        types: &'static [&'static str],
        additional: bool,
    },
    GrantCreatureGraveyardCastThisTurn {
        entry_counter: Option<CounterKind>,
        additional_types: &'static [&'static str],
    },
    /// Repeated creature casts this turn with an independent forage cost.
    GrantCreatureGraveyardForageThisTurn {
        entry_counter: Option<CounterKind>,
    },
    /// The controller can cast instants and sorceries from any graveyard this turn.
    /// Each spell cast using this permission is exiled if it would go to a graveyard.
    GrantInstantSorceryFromAnyGraveyardThisTurn,
    /// Allow ordinary repeated casts of spells of this subtype from your own graveyard this turn.
    GrantOwnGraveyardSpellSubtypeCastThisTurn(&'static str),
    /// Give the exact recipient legendary and add the indicated creature types.
    AddLegendaryCreatureTypes {
        subject: Subject,
        types: &'static [&'static str],
    },
    /// A lasting type-changing effect, not a grant of changeling.
    GrantAllCreatureTypes(Subject),
    /// Add a basic land subtype to the selected exact land incarnations.
    #[allow(
        dead_code,
        reason = "Shared rule remains gated until a complete card consumes it"
    )]
    /// Give the currently controlled lands all five basic land types until cleanup.
    GrantAllBasicLandTypesUntilCleanup,
    /// Choose a basic land type as this resolves and replace the target land's
    /// land types and rules-text abilities through cleanup (CR 305.7).
    SetTargetBasicLandTypeUntilCleanup,
    /// Choose an ordered color or basic land word substitution for the target (CR 612).
    ChangeTargetTextUntilCleanup,
    /// Replace a target land's land types and printed abilities for the turn, without a choice.
    SetFixedBasicLandTypeUntilCleanup(BasicLandType),
    /// Choose a basic land type and add it without replacing the target land’s types.
    AddTargetBasicLandTypeUntilCleanup,
    AddBasicLandType {
        subject: Subject,
        kind: BasicLandType,
    },
    /// Replace the recipient's land types and rules-text abilities indefinitely.
    SetFixedBasicLandType(BasicLandType),
    /// Add a basic land type until the exact recipient next has no counter of this kind.
    AddBasicLandTypeWhileCounter {
        subject: Subject,
        kind: BasicLandType,
        counter: CounterKind,
    },
    SetCreatureTypes {
        subject: Subject,
        types: &'static [&'static str],
    },
    ExileBattlefieldSource,
    /// Exile the exact battlefield source or skip this many instructions if it did not move to exile.
    ExileBattlefieldSourceOrSkip(usize),
    /// Exile the exact source from this zone as an effect.
    ExileSourceFromZone(TargetZone),
    /// Exile the exact source from this zone; skip if no actual exile results.
    ExileSourceFromZoneOrSkip {
        zone: TargetZone,
        skip: usize,
    },
    ExileSourceGainLifeIfMoved(u16),
    GrantCreatureAbility {
        filter: CreatureFilter,
        ability: u16,
    },
    GrantUntilEndTurn {
        ability: u16,
    },
    ReturnGrantedSource {
        counter: Option<(CounterKind, u64)>,
        role: Option<Card>,
    },
    ReturnGrantedSourceUntapped,
    /// Grant to the exact, non-target creature subjects frozen by a cast event.
    GrantCastCreatureKeywords(Keywords),
    /// Give the exact triggering spell haste until cleanup, including the permanent it becomes.
    GrantCastSpellHaste,
    GrantCastSpellKeywords(Keywords),
    /// Grant a triggered ability to the exact spell that caused this trigger.
    GrantCastSpellTrigger(u16),
    /// Bestow a real self-owned static ability, rather than a resolved stat modifier.
    GrantSelfAbility(crate::engine::SelfGrantedAbilityKind),
    /// Bestow a real self-owned ability on each exact legal target until cleanup.
    GrantTargetSelfAbilityUntilEndOfTurn(crate::engine::SelfGrantedAbilityKind),
    /// Give the controller's exact creatures a recipient-owned ability until cleanup.
    GrantControlledCreatureSelfAbilityUntilEndOfTurn(crate::engine::SelfGrantedAbilityKind),
    GrantPermanentSelfAbility(crate::engine::SelfGrantedAbilityKind),
    /// Grant the exact source a triggered template until it changes zones.
    GrantSourcePermanentTrigger(u16),
    /// Give the exact legal targets a triggered template until they change zones.
    GrantTargetPermanentTrigger(u16),
    /// Grant a triggered ability to this exact source until cleanup.
    GrantSourceTriggerUntilEndOfTurn(u16),
    GrantTargetTriggerUntilEndOfTurn(u16),
    /// Lend a printed battlefield activation from this program's definition to its targets until cleanup.
    GrantTargetActivationUntilEndOfTurn(u16),
    /// Lend a battlefield activation for as long as the resolving player
    /// controls this exact granting permanent.
    GrantTargetActivationWhileSourceControlled(u16),
    /// Give each creature currently controlled by the resolving player this hidden activation template until cleanup.
    GrantControlledCreatureActivationUntilEndOfTurn(u16),
    /// Sample only attacking creatures you control on resolution.
    GrantAttackingCreatureActivationUntilEndOfTurn(u16),
    /// Grant a template to the current colorless creatures you control until cleanup.
    GrantControlledColorlessCreatureActivationUntilEndOfTurn(u16),
    /// Give exact current controlled creatures a template until the resolving player's next turn.
    GrantControlledCreatureActivationUntilNextTurn(u16),
    /// Freeze only controlled creatures with the indicated effective subtype.
    GrantControlledSubtypeCreatureActivationUntilEndOfTurn {
        subtype: &'static str,
        ability: u16,
    },
    /// Grant a template to the current group, including noncreature permanents.
    GrantControlledSubtypeActivationUntilEndOfTurn {
        subtype: &'static str,
        ability: u16,
    },
    /// Second instruction of Backup, after its ordinary counter placement.
    GrantBackupAbilities(BackupGrants),
    /// Grant keywords only to targets cast for their warp cost.
    GrantWarpedTargetsKeywords(Keywords),
    /// Register the exact targets for earthbend's delayed return.
    RegisterEarthbendReturn,
    AnimateEarthbendTargets,
    GrantKeywords {
        subject: Subject,
        keywords: Keywords,
    },
    /// The source gains the current union of allowed keywords among controlled creatures.
    GrantSourceKeywordsFromControlledCreatures(Keywords),
    /// Each current controlled creature gains the same frozen union until cleanup.
    ShareControlledCreatureKeywords(Keywords),
    /// Grant keywords to exact battlefield recipients for their current incarnations.
    GrantKeywordsForIncarnation {
        subject: Subject,
        keywords: Keywords,
    },
    GrantKeywordsUntilNextTurn {
        subject: Subject,
        keywords: Keywords,
    },
    /// Remove the listed abilities from the exact subject through cleanup.
    RemoveKeywords {
        subject: Subject,
        keywords: Keywords,
    },
    RemoveKeywordsForIncarnation {
        subject: Subject,
        keywords: Keywords,
    },
    RemoveKeywordsUntilNextTurn {
        subject: Subject,
        keywords: Keywords,
    },
    /// Grant keywords to the remembered exact creature recipients until cleanup.
    GrantRememberedCreatures(Keywords),
    GrantRememberedCreaturesUntilNextTurn(Keywords),
    /// Freeze current creatures controlled by the selected players until cleanup.
    DoublePlayerCreatureStats(PlayerSet),
    GrowCreaturesExceptChosenType {
        power: i32,
        toughness: i32,
    },
    GrowCreaturesOfChosenType {
        power: i32,
        toughness: i32,
    },
    Counter,
    /// Counter the target spell and retain its exact template only on success.
    CounterSpellAndCaptureForCopy,
    /// Counter the target. A successfully countered spell goes to exile.
    CounterExile,
    /// If successfully countered, put the card on top of its owner's library.
    CounterToLibraryTop,
    /// Counter; a successfully exiled permanent card gains a lasting free cast.
    CounterPermanentExileCast,
    /// Counter a spell into exile and grant a free cast of that exact card while exiled.
    CounterExileCast,
    CounterAbilityAndRemoveSourceAbilities,
    RemoveAbilitiesThenDestroyCreaturesManaAtMost(AmountValue),
    /// Use the current target group unless all independent groups resolve together.
    MoveTargets {
        movement: TargetMove,
        all_groups: bool,
    },
    /// Exile valid targets and grant each actual exiled card's owner a {2} alternate cast.
    AirbendTargets,
    /// Airbend all creatures except the selected exact target, if any.
    AirbendOtherCreatures,
    /// Opponents may cast only from their hands until this controller's next turn.
    ProhibitOpponentNonhandCastsUntilNextTurn,
    /// Opponents cannot cast the captured mana value until this controller begins another turn.
    ProhibitOpponentCastEventManaValueUntilNextTurn,
    ProhibitOpponentsCastingChosenNameUntilNextTurn,
    ExileTargetsForModifiedCast,
    ExileTargetsPlay {
        next_turn: bool,
    },
    ExileTargetsAndTopPlayForOwners,
    /// Each physical card exiled this way can be played by its owner until it leaves exile.
    ExileTargetsPlayForOwnersWhileExiled,
    /// Each actual exiled physical card's owner can cast it free while it remains exiled.
    ExileTargetsFreeCastForOwnersWhileExiled,
    /// The owner may play each exact exiled card. Opposing owners pay the
    /// surcharge only for spells cast using this permission.
    ExileTargetsPlayForOwnersWithOpponentSurcharge(std::num::NonZeroU32),
    /// Exile the selected permanents until this source leaves the battlefield.
    ExileUntilSourceLeaves(ExileFollowUp),
    /// Use signed current power in exile. Missing power contributes zero.
    ModifyTargetsByLinkedExiledPower(u16),
    /// Exile the target and its controller's nonland permanents sharing its live name.
    /// Use the exact source's leave-the-battlefield return for every actual exile.
    ExileTargetAndMatchingNonlandsUntilSourceLeaves,
    /// Exile the creature identified by this event without targeting it.
    ExileEventPermanentUntilSourceLeaves,
    /// Exile the object in target group zero until the object in group one leaves.
    ExileTargetUntilSecondTargetLeaves,
    /// Link qualifying creature cards from your graveyard to this exact source.
    ExileGraveyardCreaturesUntilSourceLeaves {
        maximum_mana_value: u64,
    },
    /// Put the exact targeted exile cards in their owners' graveyards.
    PutExileTargetsIntoGraveyards,
    MayExileDepartedSource {
        skip: usize,
    },
    ExileBattlefieldUntilSourceLeaves {
        filters: &'static [BattlefieldFilter],
    },
    /// Use current power to select an untargeted batch of creatures.
    ExileCreaturesUntilSourceLeaves {
        minimum_power: i32,
    },
    /// Count only linked cards actually moved to a graveyard, then create tokens.
    LinkedExileToGraveyardTokens {
        token: Card,
    },
    /// Freeze copiable values before a successful linked exile; wait for immediate returns.
    ExileAndCaptureAttachedCopy,
    /// Apply the captured blueprint to the Aura's current exact attached creature.
    ApplyCapturedAttachedCopy,
    /// Copy the legal target onto the exact original attachment recipient until detachment.
    CopyTargetUntilAttachmentEnds,
    ExileGraveyard(PlayerSet),
    /// Link each actual face-up arrival to the resolving source and ability origin.
    ExileGraveyardLinked(PlayerSet),
    /// Exile the exact source and the selected players’ graveyards in the same event.
    ExileSourceAndGraveyards(PlayerSet),
    ExileGraveyardRememberCount(PlayerSet),
    /// Filter before the simultaneous move and count actual arrivals in exile.
    ExileGraveyardKindsRememberCount {
        players: PlayerSet,
        kinds: u16,
    },
    /// Save the exact cards that actually reach exile for subsequent instructions.
    ExileGraveyardRememberCards(PlayerSet),
    /// Allow the emblem created by this incarnation and ability set to play the saved exiles.
    GrantRememberedExilesToEntryEmblem,
    /// Return each surviving target and every currently attached Aura simultaneously.
    ReturnTargetAndAttachedAurasToHand,
    ExileTargetsAndAttachedAuras,
    /// Optionally return one surviving exact contributor from this combat damage cohort.
    MayReturnCombatDamageContributor,
    /// Following a contributor return choice, raise the exact source's limit to two.
    AllowSourceLoyaltyTwiceIfReturned,
    /// Set the maximum to two for planeswalkers the effect's controller controls this turn.
    AllowControlledPlaneswalkerLoyaltyTwiceThisTurn,
    /// Each resolution gives the player one more use on each planeswalker they control.
    AddPlaneswalkerLoyaltyUseThisTurn,
    /// Return selected permanents, skipping a following block if none actually return.
    ReturnToHandOrSkip {
        skip: usize,
    },
    ReturnNonlandNontokenPermanents,
    /// Destroy all legal targets together and save actual destroyed objects' copiable values at X or above.
    DestroyTargetsRememberCopies {
        minimum_x: u32,
    },
    /// Create the remembered token copies together.
    CreateRememberedCopies,
    /// Freeze the graveyard creature blueprint and its independently sampled companion.
    CaptureGraveyardCreatureCopyAndSizedToken {
        exceptions: CopyExceptions,
        sized_token: Card,
    },
    /// Create one exact remembered recipe as its own token-creation event.
    CreateRememberedCopyAtIndex(u16),
    /// Grant the resulting tokens noncopiable keywords through cleanup.
    CreateRememberedCopiesWithKeywords(Keywords),
    /// Create the remembered token copies together and grant keywords to the actual entrants.
    CreateRememberedCopiesThenCleanup {
        keywords: Keywords,
        cleanup: crate::engine::temporary_tokens::TokenCleanup,
    },
    /// Return owned graveyard targets to hand, with an optional permanent entry instead.
    /// Return the exact targeted graveyard cards except the one previously chosen for hand.
    ReturnOtherGraveyardTargetsToBattlefield,
    ReturnGraveyardTargetsToHandOrBattlefield {
        maximum_mana_value: u64,
        bargain_only: bool,
    },
    /// Return every creature lacking the named subtype in one simultaneous batch.
    ReturnCreaturesWithoutSubtype(&'static str),
    /// Return all creatures that have none of these live subtypes.
    ReturnCreaturesWithoutSubtypes(&'static [&'static str]),
    ReturnNonlandsWithoutSubtypes(&'static [&'static str]),
    /// Freeze successful returns, then one token-creation trigger next upkeep.
    ReturnTargetsCreateNextUpkeep {
        token: Card,
    },
    ResolveDelayedTokenCreation,
    /// Capture token status before the return. Draw even if its destination is replaced.
    ReturnToHandDrawForTokens,
    /// Capture a legal graveyard target's subtype, return it, then draw for a match.
    ReturnToHandDrawForSubtype(&'static str),
    /// A fixed position in the target's owner's library.
    PutTargetsInLibrary(LibraryPosition),
    /// Put the target beneath this many cards, counted once during resolution.
    PutTargetsBeneathTop(AmountValue),
    /// Choose for each surviving target before moving it.
    OwnerLibrary(OwnerLibraryChoice),
    /// Each owner puts every attacking creature on top or bottom in one batch.
    OwnersPlaceAttackersInLibraries,
    /// Choose top or bottom of the owner's library for the source's exact graveyard arrivals.
    ChooseDepartedSourceLibraryPosition,
    /// Move this exact source only if it is still in the named zone.
    PutSourceInLibrary {
        origin: Zone,
        position: LibraryPosition,
    },
    /// Simultaneously put the surviving targets on top in their owner's private order.
    PutOwnGraveyardTargetsOnTop,
    /// Simultaneously put the surviving targets on the bottom in a private order.
    PutOwnGraveyardTargetsOnBottom,
    AdditionalLandPlays(AmountValue),
    /// Spell ascend checks the resolving controller's board at this instruction.
    Ascend,
    /// Controlled lands enter tapped for the rest of the current turn.
    ControlledLandsEnterTappedUntilCleanup,
    /// Exile nontoken creature entrants that were not cast, through cleanup.
    ExileUncastCreatureEntriesUntilCleanup,
    /// Exile uncast creature entrants through cleanup, including tokens.
    ExileUncastCreatureEntriesIncludingTokensUntilCleanup,
    ChooseManaValueParityDestroyOthers,
    ChooseManaValueParityDestroyCreatures,
    ChooseManaValueParityExileCreatures,
    TakeCreaturesUntilEndTurn,
    /// Freeze each recipient before changing control, untapping and granting haste.
    TakeCreaturesWithPowerAtLeastUntilEndTurn(i32),
    TakeCreaturesWithPowerAtMostUntilEndTurn(i32),
    /// Shuffle even when the exact source permanent has left (CR701.24c).
    ShuffleSourceIntoOwnerLibrary,
    /// Move this exact permanent and the controller's graveyard together.
    /// Each affected owner shuffles once, even for an empty graveyard.
    ShuffleSourceAndControllerGraveyard,
    /// Shuffle the exact source death's surviving cards into their owner's library.
    /// The owner still shuffles when no card arrives.
    ShuffleDepartedSourceIntoOwnerLibrary,
    /// Shuffle the source's exact discard-cost result into your library from
    /// your graveyard. Shuffle the library even when that result is absent.
    ShuffleDiscardedSourceIntoLibrary,
    /// On cycling, shuffle the exact discarded card back, or return it to
    /// the battlefield if this player has cycled that name enough times.
    ShuffleCycledSourceOrEnter {
        name: &'static str,
        minimum: u16,
    },
    ShuffleAttachedIntoOwnerLibrary,
    ShuffleTargetIntoLibrary,
    /// Shuffle the live source and valid target into their owners' libraries together.
    ShuffleSourceAndTargetIntoLibraries,
    /// Include the source and its current (or last-known) combat partners.
    ShuffleSourceAndCombatOpponents,
    /// Exchange your entire hand and library as a single zone-change event.
    ExchangeHandAndLibrary,
    /// Exchange all cards in the controller’s hand and graveyard in one event.
    ExchangeHandAndGraveyard,
    ShuffleYourLibrary,
    /// Each selected player shuffles their graveyard into their library, even if empty.
    ShuffleGraveyardIntoLibrary(PlayerSet),
    /// Each selected player shuffles their controlled nonlands into their owners’ libraries.
    ShuffleControlledNonlandsIntoOwnersLibraries(PlayerSet),
    /// Shuffle the controller's qualifying graveyard cards and record actual arrivals.
    ShuffleGraveyardIntoLibraryCount {
        excluded_kinds: u16,
    },
    ShuffleGraveyardTargets {
        library: ShuffleLibrary,
        cards_group: u16,
    },
    /// Each doubling uses the signed power after all preceding doublings.
    DoublePower {
        subject: Subject,
        times: AmountValue,
    },
    /// Sample both signed characteristics before applying the bonus.
    MultiplyStats {
        subject: Subject,
        factor: u8,
    },
    /// Give each subject a turn-duration bonus to both stats equal to its signed power.
    GrowByOwnPower(Subject),
    DrawAndProtectCounterCreatures,
    /// Return the exact graveyard target, then gain life equal to its resulting toughness.
    ReturnTargetAndGainToughness,
    /// Return the first exact graveyard target to hand, then apply the negated
    /// toughness of the returned card to the surviving creature target.
    ReturnGraveyardTargetAndShrink {
        returned_group: u16,
        creature_group: u16,
    },
    ReturnArtifactAsRobot,
    /// Return the target with a Skeleton subtype and no abilities as it enters.
    ReturnToBattlefieldAsSkeletonWithoutAbilities,
    /// Return the current graveyard target attached to a chosen controlled creature.
    ReturnTargetAttachmentToControlledCreature,
    /// Return under your control; grant attack-each-combat and a permanent triggered template.
    ReturnToBattlefieldWithAttackTrigger(u16),
    /// Return exact graveyard targets with this counter and exile them if they would leave.
    ReturnGraveyardTargetsWithCounterAndExileOnExit(CounterKind),
    /// Apply this entry counter only to an entrant with one of these prospective kinds.
    ReturnToBattlefieldWithCounterIfKinds {
        kind: CounterKind,
        kinds: u16,
    },
    /// One mixed pre-entry counter event, visible to entry observers.
    ReturnToBattlefieldWithCounters(&'static [(CounterKind, u64)]),
    /// Return legal graveyard targets in a new creature form, optionally with X counters.
    ReturnGraveyardTargetsAnimated {
        animation: &'static AnimationSpec,
        x_counters: Option<CounterKind>,
    },
    /// Return legal graveyard targets under your control with additional creature types on entry.
    ReturnGraveyardTargetsWithCreatureTypes(&'static [&'static str]),
    /// Apply these type and color additions as the exact graveyard targets enter.
    ReturnGraveyardTargetsWithCharacteristics(CharacteristicAddition),
    ReturnGraveyardTargetsWithCreatureTypesAndCounter {
        types: &'static [&'static str],
        counter: CounterKind,
    },
    /// Return exact exile targets tapped under the ability controller.
    ReturnLinkedCreatureCardsWithKeywords(Keywords),
    ReturnExiledTargetTappedWithCounters(&'static [(CounterKind, u64)]),
    /// Return first, freeze entry observers, then counter only successful exact results.
    ReturnToBattlefieldThenCounters(&'static [(CounterKind, u64)]),
    ReturnToBattlefieldAttacking(PlayerSet),
    /// Return an exact graveyard target under your control, tapped and attacking
    /// a defender chosen as it enters.
    ReturnTargetTappedAttacking,
    /// Schedule one next-end-step sacrifice for the resulting exact battlefield entrant.
    ReturnTargetTappedAttackingWithDelayedSacrifice,
    /// Return the exact source from the graveyard tapped and attacking.
    ReturnSourceTappedAttacking,
    /// Return the exact graveyard source tapped and attacking with an entry counter.
    ReturnSourceTappedAttackingWithCounter(CounterKind),
    ReturnTargetAttackingWithCounter(CounterKind),
    /// Create one regeneration shield per exact permanent until cleanup.
    Regenerate(Subject),
    /// Prevent regeneration of the exact subjects through cleanup, including later shields.
    ProhibitRegenerationThisTurn(Subject),
    /// Attempt to destroy a live target and gain life from its pre-destruction toughness.
    DestroyTargetGainLifeEqualToughness,
    /// Destroy the legal target and gain life equal to its last toughness if destroyed.
    DestroyTargetGainLifeIfDestroyed,
    /// Destroy an exact permanent without targeting it. A later change
    /// to its type or controller cannot rebind it.
    DestroyPermanent {
        subject: Subject,
        regenerate: bool,
    },
    DestroyCounted {
        kinds: u16,
    },
    Tap(Subject),
    GainControlTargetsUntilSourceLeaves,
    /// A single timestamp for the continuous control, ability and combat restrictions.
    GainControlWithoutAbilitiesOrCombatUntilSourceLeaves,
    /// The resolving controller gains control until they cease to control the source.
    GainControlTargetsWhileSourceControlled,
    /// Gain control of the exact event permanent for as long as you control the source.
    GainControlEventPermanentWhileSourceControlled,
    /// All owners gain control simultaneously, including of permanents they already control.
    OwnersGainControlOfOwnedPermanents,
    /// All owners gain control of their current creatures with one timestamp.
    OwnersGainControlOfOwnedCreatures,
    GrantKeywordsWhileSourceControlled(Keywords),
    /// Take the untargeted event permanent while the exact event Aura remains attached.
    GainControlWhileEventAuraAttached,
    /// Linked control plus combat prohibition, ending irreversibly when source control is lost.
    GainControlAndPreventCombatWhileSourceControlled,
    /// Exact target restriction that ends as the resolving controller's next turn starts.
    PreventTargetAttackAndBlockUntilNextTurn,
    PreventTargetAttackAndBlockThisTurn,
    PreventTargetAttackThisTurn,
    PreventTargetActivationsUntilNextTurn,
    /// Lock the current opposing nonlands through the beginning of your next turn.
    DetainOpposingNonlands {
        maximum_mana_value: u64,
    },
    PreventTargetActivationsUntilCleanup,
    /// The exact recipient cannot attack until the resolving controller's next turn.
    PreventTargetAttackUntilNextTurn,
    /// The captured entry cannot attack or block while you continuously control
    /// the exact source of this effect.
    PreventEntryResultAttackAndBlockWhileSourceControlled,
    RemoveTargetAbilitiesUntilSourceLeaves,
    MakeTargetsTreasureWhileSourceRemains,
    /// Replace the exact recipients' types and abilities for their battlefield incarnation.
    MakeTargetsTreasure,
    RemoveTargetAbilitiesUntilEndOfTurn,
    /// Apply the exact land's source-independent duration after placing its blight counter.
    BlankTargetLandWhileBlighted,
    GrantTargetHexproofUntilSourceLeaves,
    DamageEachPlayerPerNonbasicLand,
    PreventTargetDamageUntilSourceLeaves,
    PreventTargetUntapWhileSourceControlled,
    /// Prevent only the target controller’s untap step while control of the source is continuous.
    PreventTargetControllerUntapWhileSourceControlled,
    /// These exact permanents skip the next actual untap of their controllers.
    PreventNextControllerUntap(Subject),
    /// Follows the resolving controller's next actual untap even after a control change.
    PreventUntapInYourNextStep(Subject),
    /// Overlapping effects expire in parallel, following the object's current controller.
    PreventControllerUntaps {
        subject: Subject,
        steps: u8,
    },
    /// During each chosen player's next actual untap, check the kinds they then control.
    PreventKindsUntapInTargetPlayersNextStep(u16),
    /// Checks the specified players’ live permanents at their next actual untap.
    PreventKindsUntapInPlayersNextStep {
        players: PlayerSet,
        kinds: u16,
    },
    /// The target's triggered abilities trigger one more time until this exact
    /// source first untaps or leaves the battlefield.
    DoubleTargetTriggersWhileSourceTapped,
    /// Suppress only ordinary controller-step untaps until this source first untaps.
    PreventTargetControllerUntapWhileSourceTapped,
    TapOrUntap,
    Untap(Subject),
    /// Untap the exact surviving union of every target group as one event.
    UntapAllTargets,
    /// Untap all legal chosen permanents you control together, then tap the rest together.
    UntapOwnAndTapOtherTargets,
    /// Place both sets of counters simultaneously, excluding the exact source only for `other`.
    PutControlledPermanentCounterBatch {
        all: &'static [ControlledPermanentCounterClause],
        other: &'static [ControlledPermanentCounterClause],
    },
    /// Place counters simultaneously on the current creatures declared attacking this turn.
    PutCountersOnCreaturesThatAttackedThisTurn {
        kind: CounterKind,
        amount: u32,
    },
    DoubleCounters,
    /// Add exactly one of every currently present kind to a permanent or player.
    AddOneOfEachCounterKind,
    /// Put one counter on each surviving exact permanent that convoked the entrant.
    PutCountersOnConvokers(CounterKind),
    /// Give the exact source keyword counters only for current target keywords it lacks.
    GainMissingTargetKeywordCounters,
    DoubleCounterKind {
        subject: Subject,
        kind: CounterKind,
    },
    /// Link each actual graveyard exile to the source's shared activation grant.
    ExileGraveTargetsLinkedGrant {
        creature_reflexive: u16,
    },
    ReturnLinkedGhosts,
    /// Repeat this non-targeting counter event a frozen number of times.
    Proliferate(AmountValue),
    RemoveAllCounters,
    RemoveAllPlayerCounters(PlayerSet),
    PreventCountersOnTargetsWhileSourceRemains,
    RemoveAllCountersFrom(Subject),
    /// Remove up to a resolved amount of the named counter from each exact subject.
    RemoveCountersOfKind {
        subject: Subject,
        kind: CounterKind,
        amount: AmountValue,
    },
    SnapshotDoubleCreatures(CreatureFilter),
    /// Double the signed current power of the frozen recipients and grant them keywords.
    SnapshotDoubleCreaturePowerAndGrantKeywords {
        filter: CreatureFilter,
        keywords: Keywords,
    },
    PutCounters {
        subject: Subject,
        kind: CounterKind,
        amount: AmountValue,
    },
    /// Put this many +1/+1 counters on one of your creatures with the least toughness.
    Bolster(AmountValue),
    /// Simultaneously place one on each current attacking creature with this counter.
    PutCounterOnAttackersWithCounter(CounterKind),
    PutCountersThenScheduleEndStep {
        subject: Subject,
        kind: CounterKind,
        amount: u32,
        ability: u16,
    },
    /// Place counters on surviving targets that currently have any specified kind.
    /// Put counters only on legal targets in the selected target group.
    PutCountersOnTargetGroup {
        group: u16,
        kind: CounterKind,
        amount: u16,
    },
    /// Put counters on the exact surviving targets with this live controller relation.
    PutCountersOnTargetsByController {
        relation: CastRelation,
        kind: CounterKind,
        amount: u16,
    },
    PutCountersOnTargetKinds {
        kinds: u16,
        kind: CounterKind,
        amount: u32,
    },
    PutCountersOnTargetAllKinds {
        kinds: u16,
        kind: CounterKind,
        amount: u32,
    },
    /// One simultaneous placement may contain multiple counter kinds.
    PutCountersMixed {
        subject: Subject,
        amounts: &'static [(CounterKind, u32)],
    },
    CreateTokensWithTemporaryKeywords {
        token: Card,
        amount: AmountValue,
        keywords: Keywords,
    },
    /// Public resolution choice followed by one current controlled-type count.
    /// Choose a creature type, then destroy every creature without it.
    DestroyCreaturesExceptChosenType,
    CreateTokensForChosenCreatureType {
        token: Card,
    },
    /// Remember the exact entrants of one replacement-aware token event.
    CreateTokensScaledRememberEntrants {
        token: Card,
        amount: AmountValue,
        tapped: bool,
    },
    /// Simultaneously destroy current creatures outside the remembered exact cohort.
    DestroyCreaturesExceptRemembered,
    DestroyPermanentsExceptRemembered,
    /// Destroy all permanents with any of these live types except the recorded exact objects.
    DestroyKindsExceptRemembered(u16),
    /// Create one token in each of a frozen number of consecutive events.
    CreateTokensRepeated {
        token: Card,
        amount: AmountValue,
    },
    /// Complete this many separate Investigate actions for each recipient.
    /// The canonical Clue recipe is supplied by the typed card definition.
    Investigate {
        players: PlayerSet,
        clue: Card,
        amount: AmountValue,
    },
    /// Create consecutive one-token entry events, each with the specified entry counters.
    CreateTokensRepeatedEnteringWithCounters {
        token: Card,
        amount: AmountValue,
        kind: CounterKind,
        counters: u64,
    },
    /// Create a fixed token batch, then put scaled counters on those exact tokens.
    /// Copy every supported counter kind from this exact source/LKI to new tokens.
    CreateTokensWithSourceCounters {
        token: Card,
        amount: u16,
    },
    /// Copy the complete counter multiset from the source or an independent departure.
    PutSavedCounters {
        from: TriggerObject,
        subject: Subject,
    },
    /// Choose one controlled permanent of the subtype for every WUBRG color,
    /// place simultaneous +1/+1 counters, and win for five distinct successes.
    PutColorCountersAndWin {
        subtype: &'static str,
    },
    ExileEventPermanent,
    /// Move this exact Aura to the legal permanent target on resolution.
    AttachSourceAura,
    DestroyTargetsAtMostPower(i32),
    /// Recheck whether any current creature has more power than the exact target.
    DestroyTargetsUnlessGreaterCreaturePower,
    /// Choose and remove up to this many counters from one targeted permanent.
    /// Remove exactly the stored reflexive value, or all of this permanent’s counters if it has fewer.
    RemoveTargetCountersEqualToReflexiveValue,
    /// Remove one counter per matching card or permanent, choosing the kinds on the target.
    RemoveTargetCountersForCount(CountFilter),
    RemoveUpToTargetCounters(u16),
    RemoveAnyTargetCounters,
    /// Optionally remove this counter kind from any number of controlled creatures.
    /// Saves the actual total for later instructions in the same resolution.
    RemoveControlledCreatureCounters(CounterKind),
    /// Move chosen +1/+1 counters from other controlled permanents to this
    /// exact source as one placement and donor debit transaction.
    MoveControlledPlusOneCountersToSource,
    /// Optional non-targeted source-counter removal; an actual removal queues the named reflexive trigger.
    MayRemoveAnySourceCounterReflexive(u16),
    CreateTokensWithCounters {
        token: Card,
        amount: u16,
        kind: CounterKind,
        counters: AmountValue,
    },
    /// Evaluate the counter amount before creation and have each resulting token enter with it.
    CreateTokensEnteringWithCounters {
        token: Card,
        amount: u16,
        kind: CounterKind,
        counters: AmountValue,
    },
    /// Evaluate the counter amount only after the actual tokens have entered.
    CreateTokensThenCounters {
        token: Card,
        amount: u16,
        kind: CounterKind,
        counters: AmountValue,
    },
    /// If cast from a graveyard, count its controller's graveyard after creation.
    CreateTokensWithGraveyardGroups {
        token: Card,
        amount: u16,
        group: std::num::NonZeroU16,
    },
    /// Create first, then attach every exact resulting Equipment to this source.
    CreateEquipmentForSource {
        token: Card,
        amount: u16,
    },
    /// Create a token, then put counters on other controlled Wizard tokens.
    CreateTokenThenCounterOtherWizards {
        token: Card,
    },
    /// Suspect every exact token that entered from the replacement-aware creation event.
    CreateTokensThenSuspect {
        token: Card,
        amount: u16,
    },
    /// Every creature must attack if able, preferring a player other than
    /// this effect's controller, until that controller's next turn.
    RequireAllAttacksUntilNextTurn,
    /// Creatures currently controlled by opponents must attack if able each combat
    /// until the resolving controller's next turn.
    RequireOpposingAttacksUntilNextTurn,
    /// Creatures controlled by the specified players must attack each combat this turn if able.
    RequirePlayersAttacksThisTurn(PlayerSet),
    /// Opposing creatures must block if able. You choose their declarations this turn.
    RequireAndChooseOpposingBlocksThisTurn,
    /// Charge this much for each attacker at the resolving controller or their planeswalkers
    /// until that player's next actual turn.
    TaxAttacksAgainstControllerUntilNextTurn(u32),
    /// The specified players can't attack this ability's controller or their planeswalkers this turn.
    ProhibitAttacksOnControllerOrPlaneswalkersThisTurn(PlayerSet),
    /// The specified players cannot declare attackers at all this turn.
    ProhibitAttacksThisTurn(PlayerSet),
    /// Creatures controlled by these players can't block until cleanup.
    ProhibitBlocksThisTurn(PlayerSet),
    /// Freeze the maximum once; affected creatures use their live power when declaring blocks.
    ProhibitBlocksByPowerThisTurn {
        players: PlayerSet,
        maximum: AmountValue,
    },
    /// Exact resolved subjects cannot be declared as blockers for the rest of this combat.
    ProhibitBlocksThisCombat(Subject),
    /// Exact resolved subjects cannot be declared as attackers this combat.
    ProhibitAttacksThisCombat(Subject),
    /// Skip assignment in each remaining damage step, before any prevention.
    AssignNoCombatDamageThisCombat(Subject),
    /// The exact creatures can be blocked only by creatures with these abilities until cleanup.
    RequireArtifactOrColorBlockersThisTurn {
        subject: Subject,
        color: ChoiceColor,
    },
    RequireBlockersWithKeywordsThisTurn {
        subject: Subject,
        keywords: Keywords,
    },
    /// Creatures without flying cannot block until cleanup.
    ProhibitNonflyingBlocksThisTurn,
    /// Only nonfliers controlled by an opponent of the resolving controller.
    ProhibitOpposingNonflyingBlocksThisTurn,
    ProhibitBlocksWithColorsThisTurn(u8),
    ProhibitMonocoloredBlocksThisTurn,
    /// Check each would-be blocker's live characteristics at declaration.
    ProhibitBlocksByGreaterToughnessThisTurn,
    /// Only these exact targets cannot block the exact source this turn.
    TargetsCannotBlockSourceThisTurn,
    ProhibitBlocksWithSubtypeThisTurn(&'static str),
    /// Creatures with any of these live abilities cannot block until cleanup.
    ProhibitBlocksWithKeywordsThisTurn(Keywords),
    /// Create the replacement-aware group, then register one departure clause
    /// if the exact original source is still on the battlefield.
    CreateTokensWithSourceDeparture {
        token: Card,
        amount: AmountValue,
        ability: u16,
    },
    ExileDelayedCreatedTokens,
    /// Exile the exact battlefield incarnations named by the delayed step packet.
    ExileDelayedBattlefieldObjects,
    /// Actual created tokens must attack only the current combat if able.
    CreateTokensAttackThisCombat {
        token: Card,
        amount: u16,
    },
    /// The actual entrants gain these abilities until cleanup and must attack this combat.
    CreateTokensWithKeywordsAttackThisCombat {
        token: Card,
        amount: u16,
        keywords: Keywords,
    },
    /// Create heterogeneous fixed token groups as a single replacement event.
    CreateTokenBatch(&'static [crate::engine::replacements::TokenGroupView]),
    /// Sample the count once before any selected player's replacements.
    CreateTokens {
        players: PlayerSet,
        token: Card,
        amount: AmountValue,
        tapped: bool,
    },
    DrawPowerOfTwoChosenX(PlayerSet),
    /// Each affected player draws half their current library size, rounded up.
    DrawHalfLibraryRoundedUp(PlayerSet),
    /// Each player draws their remembered count less the indicated number, floored at zero.
    DrawForRememberedControllersMinus(u16),
    Draw(PlayerSet, AmountValue),
    /// Reveal the controller's exact unreplaced draw and remove loyalty from
    /// the unchanged source equal to the revealed card's mana value.
    DrawRevealAndRemoveSourceLoyalty,
    DrawAndLoseLife(AmountValue),
    /// Draw greatest controlled creature power and remember successful draws.
    DrawGreatestCreaturePowerRemember,
    /// Draw for the controller and remember actual completed draws through replacements.
    DrawRemembered(AmountValue),
    /// Record the exact hand incarnations produced by the controller's actual draws.
    DrawRememberedObjects(u16),
    /// Reveal the recorded cards still in hand and offer one immediate free cast.
    RevealRememberedHandMayCastOneFree,
    /// Execute the next block only if no remembered draw actually completed.
    /// An omitted draw instruction (a preceding false guard) also means no draw.
    IfNoRememberedDraws {
        skip: usize,
    },
    /// Skip the next instructions if fewer draws actually completed in this effect.
    IfRememberedDrawsBelow {
        minimum: u16,
        skip: usize,
    },
    /// Lose life for the successful draws in the preceding remembered draw.
    LoseLifeRememberedDraws,
    AddCastEntryCounters {
        kind: CounterKind,
        amount: AmountValue,
    },
    /// Count each permanent controlled by the trigger's controller with any
    /// listed subtype as the exact triggering spell enters.
    AddCastEntryCountersForControlledSubtypes {
        kind: CounterKind,
        subtypes: &'static [&'static str],
    },
    /// Draw, discard, and create a Human Soldier if a nonland was discarded.
    Recruit {
        token: Card,
    },
    DrawThenDiscardIfDrew {
        amount: AmountValue,
        discard: u16,
    },
    /// Players choose privately in turn order, then discard together.
    Discard {
        players: PlayerSet,
        amount: DiscardAmount,
        remember: Option<DiscardResult>,
    },
    /// The controller may discard one matching card. Otherwise they discard the stated number.
    DiscardOneMatchingOr {
        filter: SearchFilter,
        otherwise: u16,
    },
    /// At each repetition, the chosen player may discard or sacrifice a nonland
    /// to avoid losing life. "Another" excludes the exact targeted permanent.
    SacrificeDiscardOrLoseLife {
        player: PlayerSet,
        repetitions: AmountValue,
        life: u16,
        exclude_target: bool,
    },
    /// Resolve the discards together before players who declined lose life.
    MayDiscardOrLoseLife {
        players: PlayerSet,
        amount: u16,
    },
    /// Each player discards one card. Opponents unable to discard lose this much life.
    DiscardEachOrOpponentLosesLife(u16),
    /// The legal card target's owner discards, including after the target moved.
    DiscardTargetOwner(AmountValue),
    /// A private simultaneous discard. The controller draws for their own actual discards.
    DiscardThenDrawForOwnCount {
        players: PlayerSet,
        amount: u16,
    },
    DiscardThenDrawForTypes {
        players: PlayerSet,
        amount: u16,
    },
    /// Choose uniformly without replacement, then discard the batch.
    DiscardRandom(PlayerSet, u16),
    /// Remember the known card types of the cards actually discarded.
    DiscardRandomRememberKinds(PlayerSet, u16),
    /// Remember only card types shared by two or more actual known discards.
    DiscardRandomRememberSharedKinds(PlayerSet, u16),
    /// Record successful random discards regardless of replacement destination.
    DiscardRandomRememberCount(PlayerSet, u16),
    /// Single-card discard. Skip when a card known to be nonland was discarded.
    UnlessDiscardedNonland {
        skip: usize,
    },
    IfDiscardedKinds {
        kinds: u16,
        skip: usize,
    },
    /// Skip if this controller has used the ability this turn. At the start of
    /// a trigger program, also suppress later triggers for that controller.
    IfOptionalAbilityUnused {
        skip: usize,
    },
    /// Optional resolution choice; its accepted branch records an exact ability use.
    MayOncePerTurn {
        skip: usize,
    },
    /// Open a trigger program with this optional choice to limit the exact
    /// ability regardless of controller changes.
    MayOncePerAbilityEachTurn {
        skip: usize,
    },
    /// Offer the optional copy cost only when the captured spell can be copied.
    MayCopyOncePerTurn {
        skip: usize,
    },
    /// Choose one controlled permanent of a matching kind, without targeting.
    MayCopyNonlegendaryPermanentOncePerTurn {
        kinds: u16,
    },
    RecordOncePerTurn,
    MemoryVessel,
    ExileAndBorrowActivatedAbilities,
    GainLife(PlayerSet, AmountValue),
    /// A single gain if any controlled permanent matches at resolution.
    GainLifeIfControlsAny {
        filters: &'static [ControlledPermanentFilter],
        amount: u8,
    },
    /// Both the ability controller and the damaged player gain the event amount.
    /// If they coincide, there is one double-sized life gain.
    GainLifeForDamageEventPlayers,
    /// Double the controller's signed life total via a gain or loss event.
    DoubleControllerLifeTotal,
    /// Read the most recent public note for this incarnation.
    DrawIfLifeAtLeastSourceNote,
    /// Write a new note after all earlier resolution instructions, including a replaced draw.
    NoteControllerLife,
    LoseLife(PlayerSet, AmountValue),
    CombatDamageByGreaterToughnessThisTurn,
    /// Each selected player loses life equal to the number of cards in their own graveyard.
    LoseLifeForOwnGraveyardSize(PlayerSet),
    /// Each opponent loses life. The wording determines what the controller gains.
    DrainLife {
        amount: AmountValue,
        gain: DrainGain,
    },
    /// Offer the following block to a single player during resolution.
    May {
        player: PlayerSet,
        condition: OptionalCondition,
        skip: usize,
    },
}

impl Instruction {
    pub const fn add_mana(unit: ManaUnit, amount: AmountValue) -> Self {
        Self::AddManaScaled {
            players: PlayerSet::Controller,
            unit,
            amount,
            quality: &ManaQuality::ORDINARY,
        }
    }

    /// Keep just this production until cleanup. Effects such as The Last
    /// Agni Kai that retain a player's other mana use RetainManaColorThisTurn.
    pub const fn add_turn_mana(unit: ManaUnit, amount: AmountValue) -> Self {
        Self::AddManaScaled {
            players: PlayerSet::Controller,
            unit,
            amount,
            quality: &ManaQuality::THROUGH_TURN,
        }
    }

    /// Targeted protection from a color of the controller's choice until cleanup.
    pub const PROTECTION_FROM_COLOR: Self = Self::ChooseGrantKeywords {
        subject: Subject::Targets,
        choices: &[
            Keywords::PROTECTION_WHITE,
            Keywords::PROTECTION_BLUE,
            Keywords::PROTECTION_BLACK,
            Keywords::PROTECTION_RED,
            Keywords::PROTECTION_GREEN,
        ],
    };

    const fn selected_targets(movement: TargetMove) -> Self {
        Self::MoveTargets {
            movement,
            all_groups: false,
        }
    }

    pub const fn all_targets(movement: TargetMove) -> Self {
        Self::MoveTargets {
            movement,
            all_groups: true,
        }
    }

    pub const fn double_power(subject: Subject) -> Self {
        Self::DoublePower {
            subject,
            times: AmountValue::Fixed(1),
        }
    }

    pub const fn double_stats(subject: Subject) -> Self {
        Self::MultiplyStats { subject, factor: 2 }
    }

    pub const EXILE: Self = Self::selected_targets(TargetMove::Exile);
    pub const EXILE_LINKED: Self = Self::selected_targets(TargetMove::ExileLinked);
    pub const RETURN_TO_HAND: Self = Self::selected_targets(TargetMove::Hand);
    /// Count only successful arrivals in the controller's hand from the selected target group.
    pub const RETURN_TO_HAND_COUNTED: Self =
        Self::selected_targets(TargetMove::HandCountedForController);
    pub const RETURN_TO_HAND_REMEMBERING_MANA_VALUE: Self =
        Self::selected_targets(TargetMove::HandRememberTargetManaValue);
    pub const DESTROY: Self = Self::selected_targets(TargetMove::Destroy { regenerate: true });
    pub const DESTROY_WITHOUT_REGENERATION: Self =
        Self::all_targets(TargetMove::Destroy { regenerate: false });

    pub const fn return_targets(spec: ReturnSpec) -> Self {
        Self::selected_targets(TargetMove::Battlefield(spec))
    }

    /// Remember the number of matching cards actually exiled this way.
    pub const fn exile_counted(kinds: u16) -> Self {
        Self::selected_targets(TargetMove::ExileCounting {
            kinds,
            require_exile: true,
        })
    }

    /// Remember whether the targeted card matched before attempting exile.
    pub const fn exile_checking_type(kinds: u16) -> Self {
        Self::selected_targets(TargetMove::ExileCounting {
            kinds,
            require_exile: false,
        })
    }

    pub const fn if_any_counted(skip: usize) -> Self {
        Self::IfAmountAtLeast {
            value: AmountValue::MovedCount,
            minimum: 1,
            skip,
        }
    }

    pub const fn modal(modes: &'static [SpellMode]) -> Self {
        Self::Modal {
            modes,
            selection: ModeSelection::Choose,
        }
    }

    /// The first entry represents choosing no modes (CR 603.3c).
    pub const fn optional_modes(modes: &'static [SpellMode]) -> Self {
        assert!(
            modes[0].program.is_empty()
                && matches!(
                    modes[0].targets,
                    TargetPlan::Single(TargetSpec { max: 0, .. })
                )
        );
        Self::Modal {
            modes,
            selection: ModeSelection::MayDecline,
        }
    }

    pub const fn may(skip: usize) -> Self {
        Self::may_for(PlayerSet::Controller, skip)
    }

    pub const fn may_for(player: PlayerSet, skip: usize) -> Self {
        Self::May {
            player,
            condition: OptionalCondition::FirstInstruction,
            skip,
        }
    }

    pub const fn may_if(condition: OptionalCondition, skip: usize) -> Self {
        Self::May {
            player: PlayerSet::Controller,
            condition,
            skip,
        }
    }

    /// Select one permanent on resolution without targeting. An optional
    /// selection offers the permanent and the decline action together.
    pub const fn return_controlled(filter: SacrificeFilter, optional_skip: Option<usize>) -> Self {
        Self::ChooseObjects {
            kind: EffectChoiceKind::ReturnToHand,
            players: PlayerSet::Controller,
            filter,
            amount: AmountValue::Fixed(1),
            optional_skip,
        }
    }

    pub const fn counter_unless_pay<const N: u16>(subject: CounterSubject) -> Self {
        Self::CounterUnlessPay {
            subject,
            costs: const { &[ResolutionCost::generic(AmountValue::Fixed(N))] },
            exile: false,
            unpaid_skip: 0,
        }
    }

    pub const fn ward_costs(costs: &'static [ResolutionCost]) -> Self {
        Self::CounterUnlessPay {
            subject: CounterSubject::Related,
            costs,
            exile: false,
            unpaid_skip: 0,
        }
    }

    pub const COPY_TARGET_ABILITY: Self = Self::CopyTargetAbility {
        group: 0,
        amount: AmountValue::Fixed(1),
    };

    /// Copy the captured spell once, allowing its controller to choose new targets.
    pub const COPY_SPELL: Self = Self::copy_spell(SpellCopyCount::Fixed(1));

    pub const fn copy_spell(count: SpellCopyCount) -> Self {
        Self::CopyCapturedSpell {
            count,
            retarget: true,
            modification: CapturedSpellModification::None,
        }
    }

    /// A fixed cost. Skipping it bypasses the following instructions.
    pub const fn may_discard(amount: u16, skip: usize) -> Self {
        Self::ChooseObjects {
            kind: EffectChoiceKind::Discard,
            players: PlayerSet::Controller,
            filter: SacrificeFilter::ANY,
            amount: AmountValue::Fixed(amount),
            optional_skip: Some(skip),
        }
    }

    pub const fn may_discard_to_draw(discard: u16, draw: u16) -> [Self; 2] {
        [Self::may_discard(discard, 1), Self::draw(draw)]
    }

    /// Up to a limit, then draw that many. A fixed draw for a paid
    /// discard uses may_discard_to_draw instead.
    pub const fn discard_up_to_draw(maximum: u16) -> Self {
        Self::DiscardThenDraw {
            players: PlayerSet::Controller,
            count: DiscardCount::UpTo(AmountValue::Fixed(maximum)),
            bonus: 0,
        }
    }

    pub const fn affect_group(group: BattlefieldGroup, effect: BattlefieldGroupEffect) -> Self {
        Self::AffectBattlefieldGroup {
            group,
            predicates: &[],
            effect,
        }
    }

    pub const fn damage_group(group: BattlefieldGroup, amount: AmountValue) -> Self {
        Self::damage_group_with_exile(group, amount, None)
    }

    pub const fn damage_group_with_exile(
        group: BattlefieldGroup,
        amount: AmountValue,
        exile_if_dies: Option<DamageExile>,
    ) -> Self {
        Self::affect_group(
            group,
            BattlefieldGroupEffect::Damage {
                amount,
                players: GroupDamagePlayers::None,
                target_amount: 0,
                exile_if_dies,
            },
        )
    }

    pub const fn grow_group(group: BattlefieldGroup, power: i32, toughness: i32) -> Self {
        Self::affect_group(
            group,
            BattlefieldGroupEffect::Modify {
                power,
                toughness,
                amount: AmountValue::Fixed(1),
                keywords: Keywords::NONE,
            },
        )
    }

    /// Temporary rules follow the exact subjects even if they lose all abilities.
    pub const fn cannot_be_blocked(subject: Subject) -> Self {
        Self::GrantKeywords {
            subject,
            keywords: Keywords::CANT_BE_BLOCKED,
        }
    }

    pub const fn prevent_blocking(subject: Subject) -> Self {
        Self::GrantKeywords {
            subject,
            keywords: Keywords::CANT_BLOCK,
        }
    }

    pub const fn grant_group(group: BattlefieldGroup, keywords: Keywords) -> Self {
        Self::affect_group(group, BattlefieldGroupEffect::Grant(keywords))
    }

    pub const fn put_group_counters(
        group: BattlefieldGroup,
        kind: CounterKind,
        amount: u16,
    ) -> Self {
        Self::affect_group(
            group,
            BattlefieldGroupEffect::AddCounters {
                kind,
                amount: AmountValue::Fixed(amount),
                remember: false,
            },
        )
    }

    pub fn uses_event_damage_actor(&self) -> bool {
        matches!(
            self,
            Self::EventObjectDamagesOtherCreaturesAndPlayers(_)
                | Self::DamageByObject {
                    actor: DamageActor::Event(_) | DamageActor::EventPower,
                    ..
                }
        )
    }

    pub fn uses_attached_damage_actor(&self) -> bool {
        matches!(
            self,
            Self::DamageByObject {
                actor: DamageActor::AttachedPower,
                ..
            }
        )
    }

    pub const fn damage(amount: u16) -> Self {
        Self::damage_amount(AmountValue::Fixed(amount))
    }

    pub const fn damage_amount(amount: AmountValue) -> Self {
        Self::Damage {
            amount,
            mode: DamageMode::Normal,
        }
    }

    pub const fn damage_players(players: PlayerSet, amount: u16) -> Self {
        Self::DamagePlayers(players, AmountValue::Fixed(amount))
    }

    pub const fn discard(amount: u16) -> Self {
        Self::discard_from(PlayerSet::Controller, AmountValue::Fixed(amount))
    }

    pub const fn discard_from(players: PlayerSet, amount: AmountValue) -> Self {
        Self::Discard {
            players,
            amount: DiscardAmount::Cards(amount),
            remember: None,
        }
    }

    pub const fn discard_hand(players: PlayerSet) -> Self {
        Self::Discard {
            players,
            amount: DiscardAmount::Hand,
            remember: None,
        }
    }

    pub const fn draw(amount: u16) -> Self {
        Self::Draw(PlayerSet::Controller, AmountValue::Fixed(amount))
    }

    pub const fn lose_and_gain_life(amount: u16) -> Self {
        Self::DrainLife {
            amount: AmountValue::Fixed(amount),
            gain: DrainGain::SameAmount,
        }
    }

    pub const fn drain_life(amount: u16) -> Self {
        Self::DrainLife {
            amount: AmountValue::Fixed(amount),
            gain: DrainGain::LifeLost,
        }
    }

    pub const fn gain_life(amount: u16) -> Self {
        Self::GainLife(PlayerSet::Controller, AmountValue::Fixed(amount))
    }

    pub const fn lose_life(amount: u16) -> Self {
        Self::LoseLife(PlayerSet::Controller, AmountValue::Fixed(amount))
    }

    pub const fn mill(players: PlayerSet, amount: u16) -> Self {
        Self::Mill(players, MillAmount::Amount(AmountValue::Fixed(amount)))
    }

    /// Each affected player privately chooses cards from their own hand, then exiles them together.
    pub const fn exile_from_hand(players: PlayerSet, amount: u16) -> Self {
        Self::ChooseObjects {
            kind: EffectChoiceKind::ExileFromHand,
            players,
            filter: SacrificeFilter::ANY,
            amount: AmountValue::Fixed(amount),
            optional_skip: None,
        }
    }

    pub const fn scry(amount: u16) -> Self {
        Self::ArrangeLibrary {
            player: PlayerSet::Controller,
            operation: LibraryArrangement::Scry,
            amount: AmountValue::Fixed(amount),
        }
    }

    pub const fn surveil(amount: u16) -> Self {
        Self::ArrangeLibrary {
            player: PlayerSet::Controller,
            operation: LibraryArrangement::Surveil,
            amount: AmountValue::Fixed(amount),
        }
    }

    /// Add the creature type while keeping existing card types and colors.
    pub const fn animate(subject: Subject, spec: &'static AnimationSpec) -> Self {
        Self::ChangeForm {
            subject,
            mode: AnimationTypeMode::AddCreature,
            spec,
            colors: None,
            base_size: None,
        }
    }

    pub const fn grow(subject: Subject, power: i32, toughness: i32) -> Self {
        Self::Grow {
            subject,
            amount: AmountValue::Fixed(1),
            power,
            toughness,
        }
    }

    pub const fn destroy_permanent(subject: Subject) -> Self {
        Self::DestroyPermanent {
            subject,
            regenerate: true,
        }
    }

    pub const fn put_counters(subject: Subject, kind: CounterKind, amount: u16) -> Self {
        Self::PutCounters {
            subject,
            kind,
            amount: AmountValue::Fixed(amount),
        }
    }

    pub const fn connive(subject: Subject, amount: u16) -> Self {
        Self::Connive {
            subject,
            amount: AmountValue::Fixed(amount),
        }
    }

    pub const fn exile_for_play(amount: AmountValue, window: ExileWindow) -> Self {
        Self::ExileTopLibrary {
            players: PlayerSet::Controller,
            amount,
            result: LibraryExile::Grant(ExileGrant::play(window)),
        }
    }

    pub const fn exile_and_play_this_turn(amount: u16) -> Self {
        Self::exile_for_play(AmountValue::Fixed(amount), ExileWindow::ThisTurn)
    }

    pub const fn exile_and_play_through_next_turn(amount: u16) -> Self {
        Self::exile_for_play(AmountValue::Fixed(amount), ExileWindow::ThroughNextTurn)
    }

    /// Keep creation separate so replacement choices finish before the Army is chosen.
    pub const fn ensure_army(token: Card) -> Self {
        Self::EnsureArmy {
            player: PlayerSet::Controller,
            token,
        }
    }

    pub const fn amass(subtype: &'static [&'static str; 1], amount: u16) -> Self {
        Self::Amass {
            player: PlayerSet::Controller,
            amount: AmountValue::Fixed(amount),
            subtype,
            remember: false,
        }
    }

    pub const fn copy_tokens(subject: Subject, amount: u16) -> Self {
        Self::copy_tokens_with(subject, amount, CopyExceptions::NONE)
    }

    pub const fn copy_tokens_with(
        subject: Subject,
        amount: u16,
        exceptions: CopyExceptions,
    ) -> Self {
        Self::CreateCopyToken {
            players: PlayerSet::Controller,
            subject,
            amount: AmountValue::Fixed(amount),
            tapped: false,
            exceptions,
        }
    }

    /// Which exact permanent's copiable values must survive a zone change?
    pub fn copies_subject(&self, expected: Subject) -> bool {
        match self {
            Self::CreateCopyToken { subject, .. }
            | Self::CreateCounteredCopyToken { subject, .. }
            | Self::CreateCopyTokenUntilNextEndStep { subject, .. }
            | Self::CreateCopyTokenUntilEndOfCombat { subject, .. } => *subject == expected,
            Self::CreateSourceCopyWithStartingLoyalty { .. }
            | Self::CopySourceOntoCombatDamageRecipient => expected == Subject::Source,
            _ => false,
        }
    }

    pub const fn create_tokens(token: Card, amount: u16) -> Self {
        Self::CreateTokens {
            players: PlayerSet::Controller,
            token,
            amount: AmountValue::Fixed(amount),
            tapped: false,
        }
    }

    /// CR 701. Populate is a mandatory non-targeting choice during resolution.
    /// Reuse the copy operation so all copiable values and exceptions survive.
    pub const CHOOSE_CREATURE_TOKEN: Self = Self::ChooseObjects {
        kind: EffectChoiceKind::RememberPermanents {
            require_battlefield_source: false,
        },
        players: PlayerSet::Controller,
        filter: SacrificeFilter {
            tokens: Some(true),
            ..SacrificeFilter::CREATURE
        },
        amount: AmountValue::Fixed(1),
        optional_skip: None,
    };

    pub const fn investigate(clue: Card, amount: u16) -> Self {
        Self::Investigate {
            players: PlayerSet::Controller,
            clue,
            amount: AmountValue::Fixed(amount),
        }
    }

    pub const fn create_tapped_tokens(token: Card, amount: u16) -> Self {
        Self::CreateTokens {
            players: PlayerSet::Controller,
            token,
            amount: AmountValue::Fixed(amount),
            tapped: true,
        }
    }

    pub const fn may_pay_life(amount: u16, skip: usize) -> Self {
        Self::MayPayLife {
            payer: LifePayer::Controller,
            amount: AmountValue::Fixed(amount),
            skip,
        }
    }

    pub const fn may_pay_generic<const N: u16>(skip: usize) -> Self {
        Self::may_pay(
            const { &[ResolutionCost::generic(AmountValue::Fixed(N))] },
            skip,
        )
    }

    pub const fn may_pay(costs: &'static [ResolutionCost], skip: usize) -> Self {
        Self::MayPayCosts {
            payer: PlayerSet::Controller,
            costs,
            skip,
        }
    }

    pub const fn schedule_next(step: TriggerStep, ability: u16) -> Self {
        Self::ScheduleStep {
            step,
            ability,
            relation: CastRelation::Any,
            this_turn_only: false,
        }
    }

    pub const fn sacrifice(players: PlayerSet, filter: SacrificeFilter, amount: u16) -> Self {
        Self::ChooseObjects {
            kind: EffectChoiceKind::Sacrifice,
            players,
            filter,
            amount: AmountValue::Fixed(amount),
            optional_skip: None,
        }
    }

    /// Each affected player sacrifices the required number of multicolored permanents if able.
    pub const fn sacrifice_multicolored(players: PlayerSet, amount: u16) -> Self {
        Self::ChooseObjects {
            kind: EffectChoiceKind::FilteredCost {
                action: CostAction::Sacrifice,
                any: &[CostMatch::ColorCount(ColorCount::AtLeast(2))],
            },
            players,
            filter: SacrificeFilter::ANY,
            amount: AmountValue::Fixed(amount),
            optional_skip: None,
        }
    }

    /// One distinct permanent per specified type, with as many types filled as possible.
    pub const fn sacrifice_distinct_types(players: PlayerSet, kinds: u16) -> Self {
        Self::ChooseObjects {
            kind: EffectChoiceKind::SacrificeDistinctCardTypes(kinds),
            players,
            filter: SacrificeFilter {
                kinds,
                ..SacrificeFilter::ANY
            },
            amount: AmountValue::Fixed(kinds.count_ones() as u16),
            optional_skip: None,
        }
    }

    pub const fn may_sacrifice(filter: SacrificeFilter, skip: usize) -> Self {
        Self::may_sacrifice_remembering(filter, SacrificeValue::None, skip)
    }

    pub const fn may_sacrifice_remembering(
        filter: SacrificeFilter,
        remember: SacrificeValue,
        skip: usize,
    ) -> Self {
        Self::MaySacrifice {
            filter,
            remember,
            relative_to_grantor: false,
            skip_if_unpaid: skip,
        }
    }

    pub const fn may_sacrifice_for_grant(filter: SacrificeFilter, skip: usize) -> Self {
        Self::MaySacrifice {
            filter,
            remember: SacrificeValue::None,
            relative_to_grantor: true,
            skip_if_unpaid: skip,
        }
    }

    pub const fn may_recover_milled(filter: MilledFilter) -> Self {
        Self::RecoverMilled { filter, skip: 0 }
    }

    /// This choice includes cards already in the graveyard before the mill.
    pub const fn may_return_from_graveyard(kinds: u16) -> Self {
        Self::ChooseObjects {
            kind: EffectChoiceKind::ReturnGraveyardToHand { kinds },
            players: PlayerSet::Controller,
            filter: SacrificeFilter::ANY,
            amount: AmountValue::Fixed(1),
            optional_skip: Some(0),
        }
    }

    /// Search your library. A hidden quality permits finding fewer cards.
    pub const fn search(spec: SearchSpec) -> Self {
        Self::SearchFor {
            player: PlayerSet::Controller,
            required: false,
            spec,
        }
    }

    pub const fn search_required(spec: SearchSpec) -> Self {
        Self::SearchFor {
            player: PlayerSet::Controller,
            required: true,
            spec,
        }
    }

    /// Target groups are numbered in printed order. Unlike a fight, only the
    /// creatures in the source groups deal damage.
    pub const fn power_damage(sources: &'static [u16], recipient: u16) -> Self {
        Self::PowerDamage {
            sources,
            recipients: CreaturePowerDamageRecipients::TargetGroup(recipient),
            factor: 1,
        }
    }

    /// The number of additional legal targets each unit of X unlocks.
    #[doc(hidden)]
    pub fn x_target_factor(&self) -> Option<u16> {
        match *self {
            Self::UpToTargets(AmountValue::ChosenX) => Some(1),
            Self::UpToTargets(AmountValue::Multiple {
                value: &AmountValue::ChosenX,
                factor,
            }) if factor != 0 => Some(factor),
            _ => None,
        }
    }

    /// The amount expressions on one instruction, in evaluation order.
    /// Program traversal handles modes separately. Keep source, event and
    /// payment capture on this same list whenever a new amount is added.
    #[doc(hidden)]
    pub fn visit_amounts(&self, visit: &mut dyn FnMut(AmountValue)) {
        match *self {
            Self::SelectLibraryThenMayTransform(effect)
            | Self::SelectLibraryThenReflexiveEntry { effect, .. }
            | Self::SelectLibraryThenReflexiveEquipment { effect, .. }
            | Self::SelectLibrary(effect)
            | Self::SelectLibraryToExileRemember(effect)
            | Self::SelectLibraryToHandGainLifeIfLegendary { effect, .. }
            | Self::SelectLibraryToHandRememberCount(effect)
            | Self::SelectLibraryToRememberEntryCount { effect, .. }
            | Self::SelectLibraryToSacrificeAtNextOwnEndStep(effect) => {
                effect.sampled_amounts().for_each(visit);
            }
            Self::CounterUnlessPay { costs, .. } | Self::MayPayCosts { costs, .. } => {
                for cost in costs {
                    cost.extra_generic
                        .into_iter()
                        .chain(cost.life)
                        .for_each(&mut *visit);
                }
            }
            Self::MayPayGenericX {
                maximum: Some(value),
                ..
            }
            | Self::Mill(_, MillAmount::Amount(value))
            | Self::AddCastEntryCounters { amount: value, .. }
            | Self::AddCombatRed(value)
            | Self::AddManaScaled { amount: value, .. }
            | Self::AdditionalLandPlays(value)
            | Self::AdditionalUpkeepsAfterCombat(value)
            | Self::ExtraTurns(value)
            | Self::Amass { amount: value, .. }
            | Self::AnimateSearchResultWithCounters { amount: value, .. }
            | Self::CastHandFreeUpTo(value)
            | Self::CastHandFreeAtManaValue { value, .. }
            | Self::CastHandFreeUpToOfType { maximum: value, .. }
            | Self::CastHandPermanentFreeAtManaValue(value)
            | Self::CastHandPermanentFreeUpTo(value)
            | Self::CastLibraryTopBelowManaValue(value)
            | Self::DamageByObject {
                actor: DamageActor::Event(value),
                ..
            }
            | Self::ChooseControlledPermanentForCounters { amount: value, .. }
            | Self::ChooseObjects { amount: value, .. }
            | Self::ChooseGraveyardCreatureReturnTappedAtMost(value)
            | Self::ChooseGraveyardPermanentReturnAtMost { amount: value, .. }
            | Self::ChooseGraveyardReturnCount(value)
            | Self::Connive { amount: value, .. }
            | Self::CreateCopiesOfEachTarget(value)
            | Self::CreateCopyToken { amount: value, .. }
            | Self::CreateHastyCopiesWithDelayedSacrifice(value)
            | Self::CreateHastyTokensDestroyedAtEnd { amount: value, .. }
            | Self::Monstrosity(value)
            | Self::CreateSizedTokenBatch {
                size_and_count: value,
                ..
            }
            | Self::CreateSizedToken { size: value, .. }
            | Self::CreateTappedSizedToken { size: value, .. }
            | Self::CreateSizedTokenForTargetPlayer { size: value, .. }
            | Self::CreateSizedTokenThenCleanup { power: value, .. }
            | Self::CreateSizedTokenThenDamageController { size: value, .. }
            | Self::CreateSquareTokenThenCleanup { size: value, .. }
            | Self::CreateTemporaryTokens { amount: value, .. }
            | Self::CreateTemporaryTokensThenCleanup { amount: value, .. }
            | Self::CreateTokens { amount: value, .. }
            | Self::CreateTokensAttacking { amount: value, .. }
            | Self::CreateTokensBlockingEventAttacker { amount: value, .. }
            | Self::CreateTokensEnteringWithCounters {
                counters: value, ..
            }
            | Self::CreateTokensRepeated { amount: value, .. }
            | Self::Investigate { amount: value, .. }
            | Self::CreateTokensRepeatedEnteringWithCounters { amount: value, .. }
            | Self::CreateTokensScaledRememberEntrants { amount: value, .. }
            | Self::CreateTokensThenCleanup { amount: value, .. }
            | Self::CreateTokensThenCounters {
                counters: value, ..
            }
            | Self::CreateTokensWithCounters {
                counters: value, ..
            }
            | Self::CreateTokensWithPermanentKeywordsThenCleanup { amount: value, .. }
            | Self::CreateTokensWithSourceDeparture { amount: value, .. }
            | Self::CreateTokensWithTemporaryKeywords { amount: value, .. }
            | Self::DamageAllTargetsScaled(value)
            | Self::AffectBattlefieldGroup {
                effect:
                    BattlefieldGroupEffect::Modify { amount: value, .. }
                    | BattlefieldGroupEffect::Damage { amount: value, .. }
                    | BattlefieldGroupEffect::AddCounters { amount: value, .. },
                ..
            }
            | Self::DamageDivided { total: value, .. }
            | Self::DamageForExcess(value)
            | Self::DamagePlayers(_, value)
            | Self::EventObjectDamagesOtherCreaturesAndPlayers(value)
            | Self::DamageOpponentsRecordPlayers(value)
            | Self::Damage { amount: value, .. }
            | Self::DamageToEventObject { amount: value, .. }
            | Self::DamageWithController {
                controller_damage: value,
                ..
            }
            | Self::DestroyCreaturesByToughness { maximum: value, .. }
            | Self::DestroyManaValue { maximum: value, .. }
            | Self::DestroyManaValueExactly { amount: value, .. }
            | Self::DestroyNonlandsAtMostManaValue(value)
            | Self::DestroyTargetsAtMostManaValue(value)
            | Self::ReturnNonlandsAtMostManaValue(value)
            | Self::Discard {
                amount: DiscardAmount::Cards(value),
                ..
            }
            | Self::DiscardThenDraw {
                count: DiscardCount::UpTo(value),
                ..
            }
            | Self::Discover(value)
            | Self::DistributeCounters { total: value, .. }
            | Self::DoublePower { times: value, .. }
            | Self::DrainLife { amount: value, .. }
            | Self::DrawAndLoseLife(value)
            | Self::DiscardTargetOwner(value)
            | Self::DrawRemembered(value)
            | Self::Draw(_, value)
            | Self::DrawThenDiscardIfDrew { amount: value, .. }
            | Self::EmpowerJace(value)
            | Self::Endure { amount: value, .. }
            | Self::ExileColoredPermanentsAtMost(value)
            | Self::ExileOpponentTopChooseLandPlayWhileExiled(value)
            | Self::ExileOwnCardsOrControlledPermanentsRepeated(value)
            | Self::ExileSourceAndMatchingBattlefieldAndGraveyards { maximum: value, .. }
            | Self::ExileTargetTopPlayFree(value)
            | Self::RevealTargetHandExileNonlandsAndSearch(value)
            | Self::ExileTargetTopCastFreeUpTo(value)
            | Self::ExileTopCastFree { amount: value, .. }
            | Self::ExileTopChoosePlay { amount: value, .. }
            | Self::CopyTargetAbility { amount: value, .. }
            | Self::ExileTopLibrary { amount: value, .. }
            | Self::ExileUntilNonlandCastBelowOrHand(value)
            | Self::ExileUntilPermanents { amount: value, .. }
            | Self::ExploreRepeated { amount: value, .. }
            | Self::GainLife(_, value)
            | Self::Grow { amount: value, .. }
            | Self::IfAmountAtLeast { value, .. }
            | Self::IfAmountParity { value, .. }
            | Self::IfTargetManaValueAtMost { maximum: value, .. }
            | Self::IfLiveTarget {
                predicate:
                    LiveTargetPredicate::PowerAtMost(value)
                    | LiveTargetPredicate::ToughnessAtMost(value),
                ..
            }
            | Self::LookLibraryTopPlayFreeElseHand(value)
            | Self::RevealLibraryTopSpellBelowManaValueElseHand(value)
            | Self::LookTopOneToHandThenLandsTapped(value)
            | Self::LoseLife(_, value)
            | Self::ManifestDreadRepeated(value)
            | Self::MayDeployFromHandOrGraveyardAtMost {
                maximum_mana_value: value,
                ..
            }
            | Self::MayPayLife { amount: value, .. }
            | Self::Mobilize { amount: value, .. }
            | Self::MoveCountersFromSource { amount: value, .. }
            | Self::PartitionRevealedLibraryPiles(value)
            | Self::OpponentPartitionsRevealedLibraryPiles(value)
            | Self::SacrificeDiscardOrLoseLife {
                repetitions: value, ..
            }
            | Self::PhaseOutChosenControlled { maximum: value, .. }
            | Self::PreventNextDamageToController(value)
            | Self::PreventNextCombatDamageToController(value)
            | Self::PreventNextDamageToFirstAndDealToSecond(value)
            | Self::PreventNextDamageToSource(value)
            | Self::PreventNextDamageToTarget { amount: value }
            | Self::ProhibitBlocksByPowerThisTurn { maximum: value, .. }
            | Self::Proliferate(value)
            | Self::PutControlledCreatureCountersBelowToughness {
                threshold: value, ..
            }
            | Self::ReturnGraveyardCreaturesAtMostWithDelayedStep { maximum: value, .. }
            | Self::PutEntryResultCounters { amount: value, .. }
            | Self::PutCountersOnManifested { amount: value, .. }
            | Self::PutCounters { amount: value, .. }
            | Self::Bolster(value)
            | Self::PutHandCreatureAttacking { maximum: value }
            | Self::PutHandFilteredUpTo { maximum: value, .. }
            | Self::PutHandLands { maximum: value, .. }
            | Self::PutHandPermanent { maximum: value, .. }
            | Self::PutLandCards { maximum: value, .. }
            | Self::PutPlayerCountersScaled { amount: value, .. }
            | Self::PutRememberedPermanentCounters { amount: value, .. }
            | Self::MayPayScaledPlayerCounters { amount: value, .. }
            | Self::ReduceColoredSpellCostsThisTurn { amount: value, .. }
            | Self::ReduceNextInstantSorceryCostThisTurn(value)
            | Self::ReflexiveWithTargetLimit { limit: value, .. }
            | Self::PutTargetsBeneathTop(value)
            | Self::RememberCount(value)
            | Self::RemoveAbilitiesThenDestroyCreaturesManaAtMost(value)
            | Self::RemoveCountersOfKind { amount: value, .. }
            | Self::ReturnGraveyardManaValue { value, .. }
            | Self::ReturnToBattlefieldThenExplore(value)
            | Self::RevealHandForControlledCast(value)
            | Self::RevealLibraryTopMayCastFreeUpTo(value)
            | Self::RevealTargetHandSubsetDiscard(value)
            | Self::ArrangeLibrary { amount: value, .. }
            | Self::SearchColorsAtMostManaValue { maximum: value, .. }
            | Self::SearchExactManaValueToHand(value)
            | Self::SearchCreatureExactManaValueWithoutShuffle(value)
            | Self::SearchCreatureExactManaValueToBattlefield(value)
            | Self::SearchCreatureManaValue { maximum: value, .. }
            | Self::SearchKindsAtMostManaValue { maximum: value, .. }
            | Self::SearchScaled { maximum: value, .. }
            | Self::SelectTopLandOrCreatureAtMost(value)
            | Self::ChangeForm {
                base_size: Some(value),
                ..
            }
            | Self::TargetStatsScaledUntilNextTurn { amount: value, .. }
            | Self::UpToTargets(value) => visit(value),
            _ => {}
        }
    }

    #[doc(hidden)]
    pub fn reads_amount(&self, mut predicate: impl FnMut(AmountValue) -> bool) -> bool {
        let mut found = false;
        self.visit_amounts(&mut |value| {
            found = found || value.any_leaf(&mut predicate);
        });
        found
    }

    #[doc(hidden)]
    pub fn reads_sacrificed_toughness(&self) -> bool {
        matches!(
            self,
            Self::CreateTokenSizedFromSacrificedToughness { .. }
                | Self::AffectBattlefieldGroup {
                    effect: BattlefieldGroupEffect::ReturnToHandBelowSacrificedToughness,
                    ..
                }
        ) || self.reads_amount(|amount| amount == AmountValue::SacrificedToughness)
    }

    #[doc(hidden)]
    pub fn can_transform_source(self) -> bool {
        matches!(
            self,
            Self::TransformSource
                | Self::RevealTopTransformSourceIf(_)
                | Self::TransformTarget
                | Self::TransformEnteringPermanent
                | Self::TransformChosenControlledSubtypes(_)
                | Self::ChoosePermanentToTransform(_)
                | Self::ChoosePermanentToAttemptTransform(_)
                | Self::TransformPermanents(_)
        )
    }
}

/// Live static recipients use only earlier-layer facts; no derived-stat predicates.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum LiveStatRecipients {
    Creatures {
        relation: CastRelation,
        other: bool,
        enchanted_by_controller: bool,
    },
    /// Includes the provider itself when it is a creature of the specified color.
    ColoredCreaturesYouControl(ChoiceColor),
    OtherColoredCreaturesYouControl(ChoiceColor),
    /// Includes the source if it is itself a creature of its chosen color.
    ChosenColorCreaturesYouControl,
    ColoredCreatures(ChoiceColor),
    EnchantedCreaturesYouControl,
    CreaturesOfSubtypeWhileAttachedToBasic {
        subtype: &'static str,
        land_type: &'static str,
    },
    OtherSnowOrSubtypeCreaturesYouControl(&'static str),
    EquippedCreaturesYouControl,
    /// Controlled creatures with any attached Aura or Equipment, regardless of its controller.
    EnchantedOrEquippedCreaturesYouControl {
        tokens: Option<bool>,
    },
    ModifiedCreaturesYouControl,
    CreaturesAttackingYou,
    EnchantedPlayerCreatures,
    /// The exact enchanted creature if it currently has this color.
    AttachedOfColor(ChoiceColor),
    ControlledCreaturesWithCounter(CounterKind),
    ControlledCreatureTokens,
    CreatureTokens,
    /// All creatures without the specified subtype, regardless of controller.
    CreaturesWithoutSubtype(&'static str),
    CreaturesWithoutSubtypeWithCounter {
        subtype: &'static str,
        counter: CounterKind,
    },
    Attached,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum LiveStatValue {
    Fixed(i128),
    ControllerLife,
    ControllerCreatureCount,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct LiveStatCondition {
    pub subtype: &'static str,
    pub negated: bool,
}
/// Immutable complete continuous-effect clause. Values and membership remain live.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct LiveStaticEffect {
    pub recipients: LiveStatRecipients,
    pub condition: Option<LiveStatCondition>,
    pub power: Option<LiveStatValue>,
    pub toughness: Option<LiveStatValue>,
    pub bonus_power: i128,
    pub bonus_toughness: i128,
    pub keywords: Keywords,
    pub cannot_block_subtype: Option<&'static str>,
}

/// Fixed additive layer-7c values, including asymmetric temporary modifiers.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub power: i128,
    pub toughness: i128,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Stats {
    pub fn scaled(power: i32, toughness: i32, amount: u128) -> Self {
        let factor = i128::try_from(amount).capacity("growth amount representation exhausted");
        Self {
            power: i128::from(power)
                .checked_mul(factor)
                .capacity("power representation exhausted"),
            toughness: i128::from(toughness)
                .checked_mul(factor)
                .capacity("toughness representation exhausted"),
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl From<i128> for Stats {
    fn from(value: i128) -> Self {
        Self {
            power: value,
            toughness: value,
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl std::ops::AddAssign for Stats {
    fn add_assign(&mut self, other: Self) {
        self.power = self
            .power
            .checked_add(other.power)
            .capacity("power representation exhausted");
        self.toughness = self
            .toughness
            .checked_add(other.toughness)
            .capacity("toughness representation exhausted");
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CountZone {
    Battlefield,
    Graveyard,
    Exile,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CountFilter {
    pub zone: CountZone,
    pub relation: CastRelation,
    pub kind: u16,
    pub exclude: u16,
    pub subtype: Option<&'static str>,
    pub basic: bool,
    pub other: bool,
    pub cards_only: bool,
}
impl CountFilter {
    /// A zero mask includes all kinds. Permanent counts include tokens.
    pub const fn battlefield(relation: CastRelation, kind: u16) -> Self {
        Self {
            zone: CountZone::Battlefield,
            relation,
            kind,
            exclude: 0,
            subtype: None,
            basic: false,
            other: false,
            cards_only: false,
        }
    }

    pub const fn controlled(kind: u16) -> Self {
        Self::battlefield(CastRelation::You, kind)
    }

    pub const fn graveyard(relation: CastRelation, kind: u16) -> Self {
        Self {
            zone: CountZone::Graveyard,
            cards_only: true,
            ..Self::battlefield(relation, kind)
        }
    }

    pub const fn in_your_graveyard(kind: u16) -> Self {
        Self::graveyard(CastRelation::You, kind)
    }

    pub const fn exile(relation: CastRelation, kind: u16) -> Self {
        Self {
            zone: CountZone::Exile,
            ..Self::graveyard(relation, kind)
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AmountValue {
    /// Successful merges of this exact permanent, independent of copiable values.
    SourceMutations,
    /// Station contribution of the exact creature tapped to pay the cost.
    TappedCostCreaturePower,
    /// Power of the exact untargeted creature or card chosen to pay a cost.
    ChosenCostCreaturePower,
    OpponentCreaturesExiledThisTurn,
    Opponents,
    ControllerHandDeficit(u16),
    ControllerLibrarySize,
    ControllerCyclingCardsInGraveyard,
    /// How many more cards the opponent has in hand than this player.
    OpponentHandSizeExcess,
    /// Current hand size of the spell's surviving targeted player.
    TargetPlayerHandSize,
    /// Evaluate a stat for the player currently targeted by this group.
    TargetPlayerStat {
        group: u16,
        value: StatValue,
    },
    /// The nonnegative difference between the specified total and the target's counters.
    TargetPlayerCounterDeficit {
        kind: PlayerCounterKind,
        total: u64,
    },
    /// Whether a surviving permanent target in this group was dealt damage this turn.
    TargetDamagedThisTurn(u16),
    /// Whether an exact surviving target was dealt positive noncombat damage this turn.
    TargetNoncombatDamagedThisTurn(u16),
    /// Current mana value of the first surviving permanent target in this group.
    TargetPermanentManaValue(u16),
    /// Sample a stat relative to the surviving permanent target and its current controller.
    TargetPermanentStat {
        group: u16,
        value: StatValue,
    },
    /// Current mana value of the exact, surviving card target in this group.
    TargetCardManaValue(u16),
    /// Mana value of the exact stack spell bound in a single-target group.
    TargetSpellManaValue(u16),
    /// Sum the current mana values of this group's surviving exact card targets.
    TargetCardsTotalManaValue(u16),
    /// Successful library-to-graveyard transitions for the surviving target this turn.
    TargetPlayerLibraryToGraveyardThisTurn,
    /// Cumulative actual card arrivals in the enchanted player’s graveyard.
    EnchantedPlayerGraveyardArrivalsThisTurn,
    /// Current creatures controlled by the surviving player in the selected target group.
    TargetPlayerCreatureCount,
    /// Greatest nonnegative power among creatures controlled by the targeted player.
    TargetPlayerGreatestCreaturePower,
    /// The nonnegative excess of this controller’s land count over the targeted player’s.
    ControllerLandSurplusOverTarget,
    /// Sum the current creatures controlled by the spell's surviving player targets.
    TargetPlayersCreatureCount,
    /// Count qualifying permanents other than this exact source at resolution.
    OtherControlledPermanentsManaValueAtLeast(u64),
    /// Count matching objects other than this exact live permanent subject.
    CountExceptSubject {
        filter: CountFilter,
        subject: Subject,
    },
    /// Number of distinct keyword families present across the controller's creatures.
    /// Each mask represents a single family, including its qualified variants.
    DistinctControlledCreatureKeywordFamilies(&'static [Keywords]),
    /// Exact cards retained by a delayed step packet and still in exile.
    DelayedExiledCardCount,
    Sum(&'static [AmountValue]),
    ManaSpent,
    /// Actual mana units of this color spent to cast the spell.
    ManaSpentOfColor(ChoiceColor),
    ColorsSpent,
    SpellColors,
    CastSpellManaValue,
    /// Mana value of the actual instant or sorcery that caused a cast-or-copy trigger.
    CastOrCopySpellManaValue,
    OtherSpellsCastThisTurn,
    NoncreatureSpellsCastByCastingPlayer,
    /// Actual mana from Cave sources paid for this cast, including additional mana.
    CaveManaSpent,
    /// Actual units of Treasure-produced mana spent on this cast or activation.
    TreasureManaSpent,
    /// Mana produced by snow sources and actually spent to cast this spell.
    SnowManaSpent,
    /// Count actual creatures tapped for the event's cast.
    ConvokingCreatures,
    /// The value of the completed discovery that caused this trigger.
    DiscoverEventAmount,
    /// The value of the most recent discovery minus its found card's mana value.
    /// If no card was found, the shortfall is zero.
    DiscoverManaValueShortfall,
    /// Controlled modified creatures after this spell completed casting, zero for uncast copies.
    ModifiedCreaturesAtCast,
    CastCardTypeCount,
    CastSpellManaSymbols(ChoiceColor),
    SourcePower,
    SourceToughness,
    /// Resolution-time derived quantity, floored at zero if no positive toughness exists.
    GreatestCreatureToughness,
    GreatestCreaturePower(CreatureFilter),
    GreatestCreaturePowerWithoutSubtype {
        filter: CreatureFilter,
        subtype: &'static str,
    },
    GreatestFilteredCreatureToughness(CreatureFilter),
    GreatestCreaturePowerOrToughness(CreatureFilter),
    /// Greatest effective power in a live permanent set, with a floor.
    GreatestPermanentPower {
        filter: BattlefieldFilter,
        minimum: u16,
    },
    GreatestCreatureCardPowerInGraveyard,
    /// Count each current equipped creature controlled by this player once.
    EquippedCreaturesYouControl,
    TokensYouControl,
    NonbasicLandsYouControl,
    /// Frozen qualifying subjects of one attack declaration.
    DeclaredAttackerCount,
    /// Distinct exact creatures that paid a Crew cost for this source this turn.
    CrewContributorCount,
    /// Counters on the exact event permanent, or its latest departure snapshot.
    EventObjectTotalCounters,
    /// Zombies that entered under the trigger controller this turn, excluding the entrant.
    OtherZombieEntriesThisTurn,
    /// Count the controller’s permanents with this creature subtype at their actual entry.
    SubtypeEntriesThisTurn(&'static str),
    SourceEquipmentCount,
    /// Effective Auras and Equipment attached to the exact source, or departure LKI.
    SourceAuraOrEquipmentCount,
    /// Actual damage captured by the triggering source, recipient, or combat cohort.
    DamageEventAmount,
    /// Last battlefield mana value saved by a granted departure trigger.
    DepartureManaValue,
    /// Nonnegative power of the exact entrant, including its departure value.
    EnteringPower,
    /// Actual excess from the preceding damage or fight in this resolution.
    ExcessDamage,
    /// Damage in excess of lethal for the exact permanent in this event.
    ExcessDamageEventAmount,
    /// Damage actually prevented by the exact effect that produced this trigger.
    PreventedDamageAmount,
    /// Counters actually removed by the damage prevention effect that made this trigger.
    CountersRemovedByPrevention,
    /// Total damage dealt by the recording instruction in this resolution.
    DamageDealtThisWay,
    /// The number of permanents the controller actually untapped in the triggering step.
    UntapStepCount,
    DamageReceivedAmount,
    /// Evaluate a live statistic for the player in this exact damage event.
    DamagedPlayerStat(StatValue),
    /// Evaluate a live statistic for the player captured by the triggering event.
    EventPlayerStat(StatValue),
    /// Total actual damage to the exact source incarnation during the current turn.
    SourceDamageReceivedThisTurn,
    /// Actual damage this exact battlefield source dealt to any recipient this turn.
    SourceDamageDealtThisTurn,
    /// Total mana value of the cards still exiled by this Craft.
    CraftMaterialManaValue,
    /// Quantity actually placed on the qualifying recipient by the triggering counter event.
    CounterPlacementAmount,
    /// Quantity actually removed in the triggering counter event.
    CounterRemovalAmount,
    /// Actual counter quantity removed by the resolution's distributed choice.
    ResolutionRemovedCounters,
    /// Actual +1/+1 counters the controller put on their own creatures this turn.
    PlusOneCountersPutOnControlledCreaturesThisTurn,
    /// Mana actually produced by the exact resolved mana ability.
    ManaAbilityOutput,
    /// Quantity of this counter kind immediately before the triggering departure.
    DepartureCounterCount(CounterKind),
    /// Toughness of the creature immediately before the triggering death.
    DeathEventToughness,
    DeathEventPower,
    /// Auras you controlled attached to the creature immediately before it died.
    DeathEventControlledAuras,
    /// Positive difference between the dying creature's signed LKI power and the source's current power.
    DeathPowerAboveSource,
    /// Last battlefield mana value of the permanent that was actually sacrificed.
    SacrificeEventManaValue,
    DeathEventCounterTotal,
    #[allow(
        dead_code,
        reason = "Core quantity is scenario-tested while its consumer cards remain gated"
    )]
    SourceCounterQuantity(CounterKind),
    /// All counter kinds on the exact source, using departure LKI after it leaves.
    SourceTotalCounters,
    /// Frozen successful source-counter cost; never the source current counter count.
    PaidSourceCounterQuantity(CounterKind),
    /// Frozen before the selected sacrifice changes any battlefield object.
    SacrificedPower,
    /// Frozen count bounding a reflexive trigger’s optional targets.
    ReflexiveTargetLimit,
    /// Sacrificed power carried by a spell, activated ability or reflexive trigger.
    SacrificeCostPower,
    SacrificeCostManaValueWithBonus(u16),
    ExiledCostManaValue,
    /// Frozen at the beginning of resolution, before target destruction.
    TargetCreaturePower,
    /// Nonnegative current power of the same entering creature, or zero after it leaves.
    EnteringCreaturePower,
    EnteringCreatureToughness,
    /// Battlefield mana value recorded by paying a sacrifice cost during this resolution.
    ResolutionSacrificedManaValue,
    SacrificedToughness,
    Fixed(u16),
    /// Explicit immutable parameter of the resolving spell or its exact ETB packet.
    ChosenX,
    /// Use the declared X only for the Madness cast; otherwise use the printed amount.
    MadnessXOr(u16),
    /// Multiply the declared X after it reaches the inclusive threshold.
    ChosenXWithThresholdMultiplier {
        minimum: u32,
        factor: u16,
    },
    /// The number of kicker costs paid for this spell or its exact entry event.
    KickerCount,
    /// Generic mana paid by the most recent variable payment in this resolution.
    ResolutionManaPaid,
    MilledCreatures,
    /// Count these card kinds only among the actual graveyard arrivals of the last mill.
    MilledGraveyardCardKinds(u16),
    /// Cards of this subtype still identifiable from the preceding actual mill.
    MilledSubtypeCount(&'static str),
    /// Count currently identifiable cards of this color in the remembered public arrivals.
    MilledCardsOfColor(ChoiceColor),
    /// Exact publicly identifiable results of the last mill; zero in any allows all types.
    MilledCardKinds {
        any: u16,
        excluded: u16,
    },
    Stat(StatValue),
    LifeGainedThisTurn,
    /// Gross life actually lost by the controller this turn, including life payments.
    LifeLostThisTurn,
    /// Gross life lost by the opponent during the current turn, before this effect.
    OpponentLifeLostThisTurn,
    /// Remaining gross loss needed for the opponent to have lost this much life this turn.
    OpponentLifeLossShortfall(u16),
    LifeEventAmount,
    /// Actual cards in this packet's one completed simultaneous discard event.
    DiscardEventAmount,
    /// Greatest known mana value in the actual discard event captured by this ability.
    DiscardedCardManaValue,
    /// Count the exact objects retained by this reflexive trigger, even if they moved again.
    ReflexiveSubjectCount,
    /// Count the event's exact objects, including those that have since moved.
    EventObjectCount,
    /// Numeric result of the preceding zone move or RememberCount.
    MovedCount,
    /// Nonnegative power of the creature captured by RevealTopRememberCreatureStats.
    RevealedCreaturePower,
    /// Nonnegative toughness of the creature captured by RevealTopRememberCreatureStats.
    RevealedCreatureToughness,
    /// Successful moves recorded for the resolving controller before they occurred.
    RememberedControllerCount,
    /// Count cards of the given kinds still in exile with the resolving ability's exact source.
    LinkedExileCardsOfKinds(u16),
    /// Positive difference between this threshold and the saved move count.
    MovedCountShortfall(u16),
    /// Whether CaptureEntryResult recorded an actual battlefield entry.
    CapturedEntryResultCount,
    /// Mana value of the first exact remembered exile, or zero if absent.
    RememberedExileManaValue,
    /// Actual completed departure events of this packet's additional cost.
    PaidAdditionalCostCount,
    /// Actual creatures sacrificed as part of the paid additional or combined cost.
    PaidCreatureSacrificeCount,
    /// Known mana value of the resolution discard, or the packet's discard cost.
    PaidDiscardManaValue,
    /// Actual counters spent by the preceding optional player-counter payment.
    PaidPlayerCounters,
    /// Chosen cardinality for an X nonmana cost, retained even if replaced.
    PaidAdditionalCostSelectionCount,
    Multiple {
        value: &'static AmountValue,
        factor: u16,
    },
    /// A nonnegative quantity such as X minus one.
    Reduced {
        value: &'static AmountValue,
        by: u16,
    },
    Divided {
        value: &'static AmountValue,
        divisor: std::num::NonZeroU16,
    },
}

impl AmountValue {
    #[doc(hidden)]
    pub fn any_leaf(self, predicate: impl FnMut(Self) -> bool) -> bool {
        self.leaves().any(predicate)
    }

    #[doc(hidden)]
    pub fn leaves(self) -> impl Iterator<Item = Self> {
        let mut current = Some(self);
        let mut others = Vec::new();
        std::iter::from_fn(move || {
            loop {
                match current.take().or_else(|| others.pop())? {
                    Self::Multiple { value, .. }
                    | Self::Reduced { value, .. }
                    | Self::Divided { value, .. } => current = Some(*value),
                    Self::Sum(terms) => others.extend(terms.iter().rev().copied()),
                    leaf => return Some(leaf),
                }
            }
        })
    }
}

/// The printed fraction determines both the divisor and rounding direction.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LifeFraction {
    HalfRoundedDown,
    HalfRoundedUp,
    ThirdRoundedUp,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl LifeFraction {
    #[doc(hidden)]
    pub fn of(self, life: i128) -> i128 {
        // CR 107.1b. Clamp a negative loss to zero. Divide before rounding
        // so even the largest representable total cannot overflow.
        let total = life.max(0);
        let (divisor, round_up) = match self {
            Self::HalfRoundedDown => (2, false),
            Self::HalfRoundedUp => (2, true),
            Self::ThirdRoundedUp => (3, true),
        };
        total / divisor + i128::from(round_up && total % divisor != 0)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResolvedStatValue {
    StartingLife,
    StartingLifeFraction(LifeFraction),
    Fixed(i128),
    /// The X chosen for this exact spell or activation.
    ChosenX,
    /// Capture a signed scalar once, when the instruction resolves.
    Stat(StatValue),
    ActivePlayerStat(StatValue),
    /// Evaluate before creating the fixed, until-cleanup layer-7b effect.
    Threshold {
        value: StatValue,
        minimum: i128,
        yes: i128,
        no: i128,
    },
    /// Current exact event object, or its signed departure LKI.
    EnteringPower,
    EnteringToughness,
    /// Signed current power of the exact source, or its departure LKI.
    SourcePower,
    /// Signed current toughness of the exact source, or its departure LKI.
    SourceToughness,
    /// Highest signed power among other creatures currently attacking.
    GreatestOtherAttackingCreaturePower,
    /// One plus the greatest signed power of another controlled creature. An empty set gives one.
    GreatestOtherControlledCreaturePowerPlusOne,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceCharacteristicFilter {
    Color(ChoiceColor),
    Instant,
    Multicolored,
    Planeswalker,
}

impl SourceCharacteristicFilter {
    #[doc(hidden)]
    pub const fn hexproof_keyword(self) -> Keywords {
        match self {
            Self::Color(color) => Keywords::hexproof_from_color(color),
            Self::Instant => Keywords::HEXPROOF_INSTANTS,
            Self::Multicolored => Keywords::HEXPROOF_MULTICOLORED,
            Self::Planeswalker => Keywords::HEXPROOF_PLANESWALKERS,
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatValue {
    /// Actual discards by the evaluating player, including one for each paid cycling.
    CardsDiscardedThisTurn,
    /// Physical cards with an available cycling ability in the player’s graveyard.
    CyclingCardsInGraveyard,
    /// Devotion of the evaluating controller, including all-zone stat definitions.
    Devotion(ChoiceColor),
    IsDayNight(DayNight),
    /// One if the current exact subject has the specified color count.
    SourceColorCountMatches(ColorCount),
    /// The largest assignment of controlled creatures to distinct party roles.
    PartySize,
    /// Count controlled snow permanents of the specified kinds, or all for zero.
    ControlledSnow(u16),
    /// One when a single controlled land has both snow and this subtype.
    ControlsSnowLandSubtype(&'static str),
    /// Count controlled snow permanents matching the kind mask, excluding this exact source.
    OtherControlledSnow(u16),
    /// Number of times this player completed a dungeon, optionally of one identity.
    DungeonsCompleted(Option<Card>),
    DistinctDungeonsCompleted,
    PlacedPlusOneOnCreatureThisTurn,
    /// One if the exact attachment recipient is currently legendary; otherwise zero.
    AttachedPermanentIsLegendary,
    /// One while the exact attachment recipient has the creature type in layer four.
    AttachedPermanentIsCreature,
    AttachedPermanentOfKinds(u16),
    ControlsCommanderOfKinds(u16),
    ControlsCreatureNamed(&'static str),
    AttachedPermanentHasSubtype(&'static str),
    AttachedPermanentHasColor(ChoiceColor),
    OtherAttackingCreatureCount,
    /// Other creatures of this type currently attacking in this combat.
    OtherAttackingSubtypeCount(&'static str),
    /// Current controlled creatures with this keyword.
    ControlledCreatureKeywordCount(Keywords),
    /// The same count excluding this exact source incarnation.
    OtherControlledCreatureKeywordCount(Keywords),
    ControlledColorlessCreatures,
    /// Colorless creatures you control excluding this exact object.
    OtherControlledColorlessCreatures,
    /// Current controlled creatures meeting the power threshold.
    ControlledCreaturePowerAtLeast {
        minimum: i32,
        other: bool,
    },
    ControlledCreaturePowerAtMost {
        maximum: i32,
        other: bool,
    },
    ControlledEnchantedCreatures,
    ControlledAurasOnCreatures,
    ControlledCreaturesWithToughnessGreaterThanPower,
    /// Signed totals for guards, costs and resolving effects. Never use final
    /// creature stats to define those same stats in an earlier layer.
    ControlledTotalCreaturePower,
    ControlledTotalCreatureToughness,
    /// Greatest nonnegative power among creature cards in the player's graveyard.
    GreatestCreatureCardPowerInGraveyard,
    /// One if two controlled nonland, nontoken permanents have a name in common.
    ControlledNonlandNontokenSharedName,
    /// Another permanent of this creature type entered under this controller.
    OtherSubtypeEnteredThisTurn(&'static str),
    CreatureEntriesThisTurn {
        other: bool,
    },
    /// One count for each actual declaration by this player this turn.
    DeclaredAttackersThisTurn,
    /// Different creature incarnations this player declared as attackers this turn.
    DistinctOwnDeclaredAttackersThisTurn,
    /// Number of different bending actions this player has completed this turn.
    ElementsBentThisTurn,
    /// Distinct creature incarnations declared by either player this turn.
    DistinctDeclaredAttackersThisTurn,
    DeclaredSubtypeAttackersThisTurn(&'static str),
    /// Number of different planeswalker types among planeswalkers controlled by the source controller.
    DistinctControlledPlaneswalkerTypes,
    /// The exact source incarnation was declared attacking a battle this turn.
    SourceAttackedBattleThisTurn,
    /// Number of declarations made by the exact source incarnation this turn.
    SourceAttackDeclarationsThisTurn,
    /// Distinct pairs among controlled permanents that have exactly two colors.
    ControlledTwoColorPairs,
    /// Controlled double-faced permanents with the back face currently up.
    ControlledTransformedPermanents,
    UnlockedRoomDoors,
    DifferentUnlockedRoomNames,
    /// This battlefield incarnation entered as the resolution of an actually cast spell.
    SourceWasCast,
    /// The source has not dealt combat damage in its current incarnation.
    SourceHasNotDealtCombatDamage,
    /// No positive combat or noncombat damage in this exact incarnation.
    SourceHasNotDealtDamage,
    /// The exact permanent has the renowned designation.
    SourceRenowned,
    /// The exact permanent is monstrous, independently of its counters.
    SourceMonstrous,
    /// The source's current battlefield incarnation is suspected.
    SourceSuspected,
    /// Suspected permanents controlled by this player with the effective subtype.
    ControlledSuspectedSubtype(&'static str),
    /// Controlled creatures with at least one counter of any supported kind.
    CounterBearingCreatures,
    /// Controlled battlefield permanents with any counter kind.
    CounterBearingPermanents,
    ControlledCreaturesWithCounter(CounterKind),
    /// Count creatures with the specified counter, excluding the exact source.
    OtherControlledCreaturesWithCounter(CounterKind),
    ControlledLandsWithCounter(CounterKind),
    ControlledPermanentsWithCounter(CounterKind),
    OpposingPermanentsWithCounter(CounterKind),
    /// One if a live creature under either player's control has this counter.
    AnyCreatureHasCounter(CounterKind),
    /// Every requested type is present among controlled permanents, possibly on one object.
    ControlsEachPermanentType(u16),
    /// Total counters of this kind on the controller's lands.
    ControlledLandCounters(CounterKind),
    /// Total counters of one kind on controlled permanents with any of these effective types.
    ControlledPermanentCounters {
        kinds: u16,
        kind: CounterKind,
    },
    /// Total counters of this kind on creatures the Aura's controller controls,
    /// excluding the exact enchanted permanent.
    ControlledCreatureCountersExceptEnchanted(CounterKind),
    /// Total individual counters of all kinds on the controller’s creatures.
    ControlledCreatureCounterTotal,
    /// Union of positive counter kinds among current controlled creatures.
    DistinctCreatureCounterKinds,
    ControlledCreatureDiedThisTurn,
    /// Creatures that died this turn while under this player's control.
    ControlledCreaturesDiedThisTurn,
    /// A creature of either player died without the Zombie subtype in its last known state.
    NonZombieCreatureDiedThisTurn,
    /// At least one creature that died lacked this effective battlefield name.
    CreatureNotNamedDiedThisTurn(&'static str),
    /// Creatures that actually left the battlefield under this player's control.
    ControlledCreatureDeparturesThisTurn,
    CardLeftGraveyardThisTurn,
    /// Actual physical-card departures from this player's graveyard this turn.
    CardsLeftGraveyardThisTurn,
    FoodSacrificedThisTurn,
    /// Actual sacrifices by this player with the Clue subtype immediately before leaving.
    CluesSacrificedThisTurn,
    /// An actual sacrifice of a permanent with the artifact type at departure.
    ArtifactSacrificedThisTurn,
    /// Physical creature-card arrivals, with their graveyard characteristics.
    CreatureCardsPutIntoGraveyardsThisTurn,
    OwnCreatureCardsPutIntoGraveyardThisTurn,
    /// Artifact permanents, including tokens, that entered graveyards from the battlefield.
    ArtifactsPutIntoGraveyardsFromBattlefieldThisTurn,
    /// Distinct exact sources that dealt positive damage while controlled by this player.
    DistinctControlledDamageSourcesThisTurn,
    CommittedCrimeThisTurn,
    /// Whether the controller owns a face-up adventurer card in exile.
    OwnExiledAdventurerCard,
    OwnedExileCardsWithFlashback,
    /// Number of physical cards in the largest graveyard.
    LargestGraveyard,
    /// Physical cards in your graveyard that are instants, sorceries, or adventurers.
    GraveyardInstantSorceryAdventure,
    /// Live condition for a provider's own end step, including projected control.
    ControllerEndStep,
    ControllerTurn,
    ControllerGainedLife,
    /// The exact source is attached to a permanent controlled by the evaluating player.
    AttachedToYourPermanent,
    Fixed(u16),
    TappedCount(CountFilter),
    UntappedCount(CountFilter),
    Not(&'static StatValue),
    CardsDrawnThisTurn,
    /// Actual cards drawn by this player's opponent since the turn began.
    OpponentCardsDrawnThisTurn,
    /// Completed draws this turn excluding the first, floored at zero.
    CardsDrawnAfterFirstThisTurn,
    /// The controller has no physical cards in their library.
    ControllerLibraryEmpty,
    PermanentsSacrificedThisTurn,
    /// Actual permanent card arrivals in this player's graveyard this turn.
    DescendedThisTurn,
    ControllerHandSize,
    ControllerForetoldCards,
    /// Permanents with this subtype attached to the evaluating player, under any controller.
    AttachedToPlayerWithSubtype(&'static str),
    OpponentHandSize,
    OpponentPoisonCounters,
    /// At least one player's current hand has at most this many cards.
    AnyPlayerHandSizeAtMost(u16),
    /// Number of distinct basic land types among lands the controller controls.
    ControllerDomain,
    NonlandEntriesThisTurn,
    /// Actual and projected land entries under the controller this turn.
    LandsEnteredThisTurn,
    MountOrVehicleEntriesThisTurn,
    SourceAttacking,
    /// Includes creatures entering combat and blockers whose attackers have left.
    SourceAttackingOrBlocking,
    /// The exact battlefield source currently lacks the creature card type.
    SourceNoncreature,
    /// Exact battlefield source is untapped in the actual or projected world.
    SourceUntapped,
    /// The current incarnation resolves from a spell whose printed Blitz cost was selected.
    SourceBlitzed,
    /// The current battlefield incarnation was paid for using Dash.
    SourceDashed,
    /// Creatures attacking this player, excluding attacks on their permanents.
    CreaturesAttackingYou,
    AttackingCreatures,
    AttackingSubtype(&'static str),
    OtherNamedCreatures(&'static str),
    /// Unqualified all-player count; distinct from controller-owned attackers.
    AllAttackingCreatures,
    /// Current attacking creatures of this subtype, regardless of controller.
    AllAttackingSubtype(&'static str),
    /// Gate a continuous effect on this exact permanent's current Class level.
    SourceClassLevelAtLeast(u8),
    ArtifactEnteredThisTurn,
    /// Actual artifact arrivals under the evaluating player, retained after departure.
    ArtifactEntriesThisTurn,
    /// A named counter was removed from a controlled permanent or a permanent
    /// bearing that kind went from the battlefield to any graveyard this turn.
    NamedCounterRemovedOrPermanentSentToGraveyard(CounterKind),
    /// This exact incarnation entered under the player evaluating the ability.
    SourceEnteredUnderYourControlThisTurn,
    /// This exact incarnation entered this turn under either player.
    SourceEnteredThisTurn,
    SourceModified,
    ControlledModifiedCreatures,
    OtherControlledModifiedCreatures,
    ControlledAttackingModifiedCreatures,
    /// Largest number of controlled creatures with any one effective creature type.
    LargestControlledCreatureTypeGroup,
    /// Distinct effective creature types among controlled creatures without this subtype.
    DistinctControlledCreatureTypesExcept(&'static str),
    SourceEquipmentCount,
    SourceEnchanted,
    /// Current Auras attached to the exact source, regardless of their controllers.
    SourceAuraCount,
    SourceAuraOrEquipmentCount,
    /// Number of live creatures currently blocking this exact attacker.
    SourceBlockingCreatureCount,
    /// Number of Equipment attached to the creature this Equipment equips.
    EquippedCreatureEquipmentCount,
    /// Whether an Equipment with this name is attached to any creature you control.
    NamedEquipmentOnControlledCreature(&'static str),
    /// Greatest current creature count of any player.
    GreatestPlayerCreatureCount,
    PlayerDamageReceivedThisTurn,
    /// Actual noncombat damage received by opponents, regardless of source.
    OpponentNoncombatDamageReceivedThisTurn,
    /// Count each controlled creature or permanent with the Vehicle subtype once.
    /// Number of different effective powers among creatures this player controls.
    DistinctControlledCreaturePowers,
    ControlledCreaturesOrVehicles,
    LegendaryCreaturesYouControl,
    /// Number of distinct controlled legendary creatures or planeswalkers.
    LegendaryCreaturesOrPlaneswalkersYouControl,
    MulticoloredPermanentsYouControl,
    /// Live battlefield permanents owned by this player and controlled by the opponent.
    OwnedPermanentsOpponentsControl,
    /// Live battlefield permanents controlled by this player and owned by another player.
    ControlledPermanentsOpponentsOwn,
    /// Exclude the exact source incarnation from the current controlled creatures.
    OtherLegendaryCreaturesYouControl,
    HasEnduringStory,
    /// The controller has acquired the public, lasting city's blessing.
    HasCitysBlessing,
    SourceCounters(CounterKind),
    /// Total across hot and named counter kinds on the exact source.
    SourceTotalCounters,
    /// A boolean parity predicate; zero is even.
    Parity {
        value: &'static StatValue,
        odd: bool,
    },
    Tokens(CountFilter),
    AtLeast {
        value: &'static StatValue,
        minimum: u16,
    },
    Exactly {
        value: &'static StatValue,
        expected: u16,
    },
    SpellsCastThisTurn,
    OpponentSpellsCastThisTurn,
    /// Actual nonempty modal choices made by this player during the current turn.
    DilemmasFacedThisTurn,
    /// One if this controller completed a positive surveil this turn.
    SurveilledThisTurn,
    /// Committed casts this turn excluding the first, independent of the resolving packet.
    SpellsCastAfterFirstThisTurn,
    CreatureSpellsCastThisTurn,
    /// Count of this player's committed noncreature spell casts this turn.
    NoncreatureSpellsCastThisTurn,
    /// The caster's actual committed instant and sorcery casts in this turn.
    InstantSorcerySpellsCastThisTurn,
    LifeGainOccurredThisTurn,
    /// Whether an opponent has actually been dealt noncombat damage this turn.
    OpponentNoncombatDamageThisTurn,
    /// Actual noncombat damage dealt by sources of this color you controlled.
    NoncombatDamageDealtByColorThisTurn(ChoiceColor),
    /// One if this controller lost life this turn, otherwise zero.
    LifeLostThisTurn,
    /// Total life this controller lost this turn, including costs paid in life.
    GrossLifeLostThisTurn,
    OpponentLostLifeThisTurn,
    LinkedExileCardTypes,
    /// The mana value of cards linked to this exact entrant and its current ability origin.
    LinkedExileManaValue,
    LinkedExileCardCount,
    /// Physical cards still exiled by the source's exact leave-and-return link.
    ReturnLinkedExileCardCount,
    CreaturesDiedThisTurn,
    NontokenCreaturesDiedThisTurn,
    ControlledNontokenCreaturesDiedThisTurn,
    LifeGainedThisTurn,
    /// Number of distinct colors among the cards still exiled by this Craft.
    CraftMaterialColorCount,
    /// Signed total power of the cards still exiled by this Craft.
    CraftMaterialPower,
    ControllerLife,
    /// Half the controller’s current life, rounded up with a floor of zero.
    ControllerHalfLifeRoundedUp,
    /// Unspent mana of all colors and restrictions in the current world.
    UnspentMana,
    /// Whether this controller has the highest life total, including ties.
    ControllerHasMostLife,
    /// Signed life total of the player with the most life.
    HighestLifeTotal,
    /// Persistent player designation; zero means the controller has no speed.
    ControllerSpeed,
    /// Compare current land counts using the same actual or speculative world.
    OpponentControlsMoreLands,
    /// Nonbasic lands controlled by the matching players in the current world.
    NonbasicLands(CastRelation),
    /// Whether the opposing player's life is at most this threshold.
    OpponentLifeAtMost(u16),
    /// Boolean threshold relative to the rules configuration, not a printed 20.
    ControllerLifeAboveStarting {
        minimum: u16,
    },
    /// Whether the controller's current life is at most half their starting life.
    ControllerLifeAtMostHalfStarting,
    /// The amount by which this controller's life is below their starting total.
    ControllerLifeBelowStarting,
    /// Boolean presence, rather than number of distinct colors.
    HasColor {
        filter: CountFilter,
        color: ChoiceColor,
    },
    /// Count objects with any of the given colors, once per object.
    CountWithColors {
        filter: CountFilter,
        mask: u8,
    },
    Count(CountFilter),
    /// Return the entire filtered count on your turn when it meets this threshold.
    OwnTurnCountAtLeast {
        filter: CountFilter,
        minimum: u16,
    },
    /// Every kind bit must occur on one matching object; ordinary Count is a union.
    CountAllKinds(CountFilter),
    /// Count namesakes of the specified spell in all graveyards, including
    /// cards whose graveyard abilities explicitly extend this spell's count.
    GraveyardCopiesForSpell(&'static str),
    NamedCount {
        filter: CountFilter,
        name: &'static str,
    },
    GreatestManaValue(CountFilter),
    TotalManaValue(CountFilter),
    DistinctNames(CountFilter),
    /// Different nonempty names among controlled basic lands and lands of the listed types.
    DistinctBasicOrTypedLandNames(&'static [&'static str]),
    DistinctControlledCreatureTokenNames,
    OwnedGraveyardOrFaceUpExileNameOrSubtype {
        name: &'static str,
        subtype: &'static str,
    },
    DistinctManaValues(CountFilter),
    /// Distinct printed mana costs of nonland cards in the controller's graveyard.
    DistinctOwnGraveyardNonlandManaCosts,
    DistinctManaValuesWithCounter {
        filter: CountFilter,
        counter: CounterKind,
    },
    /// Controlled creatures with the source's exact chosen creature type.
    CreaturesOfChosenType,
    CountUnion(&'static [CountFilter]),
    /// Count each effective card type once across all matching objects in all zones.
    CardTypesUnion(&'static [CountFilter]),
    Colors(CountFilter),
    CardTypes(CountFilter),
    GraveyardCardTypes,
    /// Distinct permanent card types in this player's graveyard.
    GraveyardPermanentTypes,
    /// Number of complete positive-sized groups in a nonnegative quantity.
    GroupsOf {
        value: &'static StatValue,
        size: std::num::NonZeroU16,
    },
    Sum(&'static [StatValue]),
}
impl StatValue {
    pub const CONTROLLER_CREATURES: Self = Self::Count(CountFilter::controlled(CREATURE_KIND));
    pub const CONTROLLER_TAPPED_CREATURES: Self =
        Self::TappedCount(CountFilter::controlled(CREATURE_KIND));
    /// Physical cards currently in your graveyard.
    pub const GRAVEYARD_CARDS: Self = Self::Count(CountFilter::in_your_graveyard(0));

    pub const ATTACKING_ALONE: Self = Self::AtLeast {
        value: &Self::Sum(&[
            Self::SourceAttacking,
            Self::Not(&Self::OtherAttackingCreatureCount),
        ]),
        minimum: 2,
    };

    /// Current lands controlled by the evaluating player, including tokens.
    pub const CONTROLLER_LANDS: Self = Self::Count(CountFilter::controlled(LAND_KIND));
    /// Distinct card types among physical cards in the evaluating controller's graveyard.
    pub const CONTROLLER_GRAVEYARD_CARD_TYPES: Self =
        Self::CardTypes(CountFilter::in_your_graveyard(0));
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StatExpr {
    pub value: StatValue,
    pub multiplier: i128,
    pub offset: i128,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivationGenericReduction {
    Stat {
        value: StatValue,
        multiplier: u32,
    },
    /// Sample the current power of the ability's source, including a grant recipient.
    SourcePower,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BaseStatSetter {
    pub power: Option<i128>,
    pub toughness: Option<i128>,
    pub own_turn: bool,
    pub condition: Option<StatValue>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DynamicStats {
    pub power: Option<StatExpr>,
    pub toughness: Option<StatExpr>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScalingSubject {
    Source,
    /// The attached permanent, even when it isn't a creature.
    Attached,
    /// The attached permanent only while it is a creature.
    AttachedCreature,
    /// Read the value using the recipient and its controller.
    AttachedFromRecipient,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScalingModifier {
    pub subject: ScalingSubject,
    pub value: StatValue,
    pub stats: Stats,
}

impl ScalingModifier {
    pub const fn source(value: StatValue, power: i128, toughness: i128) -> Self {
        Self {
            subject: ScalingSubject::Source,
            value,
            stats: Stats { power, toughness },
        }
    }
    pub const fn attached(value: StatValue, power: i128, toughness: i128) -> Self {
        Self {
            subject: ScalingSubject::Attached,
            value,
            stats: Stats { power, toughness },
        }
    }
    pub const fn attached_creature(value: StatValue, power: i128, toughness: i128) -> Self {
        Self {
            subject: ScalingSubject::AttachedCreature,
            value,
            stats: Stats { power, toughness },
        }
    }
    pub const fn from_recipient(value: StatValue, power: i128, toughness: i128) -> Self {
        Self {
            subject: ScalingSubject::AttachedFromRecipient,
            value,
            stats: Stats { power, toughness },
        }
    }
}

/// Predicates depend only on earlier-layer characteristics and combat membership.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CreatureFilter {
    pub relation: CastRelation,
    pub other: bool,
    pub subtype: Option<&'static str>,
    pub keyword: Keywords,
    pub attacking: bool,
    pub tokens: Option<bool>,
    /// Additional card types that the recipient must have simultaneously.
    pub required_kinds: u16,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CreatureFilter {
    /// A subtype alone can match a Kindred permanent. For a grant printed
    /// as “Sliver creatures”, also require the creature card type.
    pub const fn with_subtype(self, subtype: &'static str) -> Self {
        Self {
            subtype: Some(subtype),
            ..self
        }
    }

    pub const ANY: Self = Self {
        relation: CastRelation::Any,
        other: false,
        subtype: None,
        keyword: Keywords::NONE,
        attacking: false,
        tokens: None,
        required_kinds: 0,
    };
    pub const YOURS: Self = Self {
        relation: CastRelation::You,
        ..Self::ANY
    };
    pub const OTHER_YOURS: Self = Self {
        other: true,
        ..Self::YOURS
    };
    pub const OPPONENTS: Self = Self {
        relation: CastRelation::Opponent,
        ..Self::ANY
    };

    #[allow(clippy::too_many_arguments)]
    #[doc(hidden)]
    pub fn matches_characteristics(
        self,
        card: Card,
        token: bool,
        kinds: u16,
        added: impl SubtypeQuery,
        yours: bool,
        same: bool,
        attacking: bool,
    ) -> bool {
        self.matches_characteristics_with(card, token, kinds, || added, yours, same, || attacking)
    }

    // Resolving subtypes or combat membership can require a board walk.
    #[allow(clippy::too_many_arguments)]
    #[doc(hidden)]
    pub fn matches_characteristics_with<S: SubtypeQuery>(
        self,
        card: Card,
        token: bool,
        kinds: u16,
        added: impl FnOnce() -> S,
        yours: bool,
        same: bool,
        attacking: impl FnOnce() -> bool,
    ) -> bool {
        self.relation.matches_controller(yours)
            && (!self.other || !same)
            && self.tokens.is_none_or(|tokens| token == tokens)
            && (kinds & self.required_kinds == self.required_kinds)
            && (!self.attacking || attacking())
            && self
                .subtype
                .is_none_or(|subtype| added().has(card, subtype))
    }
}

/// Grant a keyword or impose a rule on controlled creatures with counters.
/// A missing kind accepts any counter, including one that does not modify stats.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CounterGrant {
    pub kind: Option<CounterKind>,
    pub other: bool,
    pub own_turn: bool,
    pub keywords: Keywords,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CounterGrant {
    pub const fn any(keywords: Keywords) -> Self {
        Self {
            kind: None,
            other: false,
            own_turn: false,
            keywords,
        }
    }

    pub const fn plus_one(keywords: Keywords) -> Self {
        Self {
            kind: Some(CounterKind::PlusOne),
            ..Self::any(keywords)
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeywordRecipients {
    Source,
    /// Creature groups, including Kindred permanents when only a subtype is requested.
    Matching(CreatureFilter),
    /// Any of the listed types, including noncreatures.
    ControlledPermanents {
        kinds: u16,
        other: bool,
    },
}

/// Positive grants use conditions from earlier layers. Ability removal and
/// direct combat rules are evaluated separately by their printed groups.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeywordGrant {
    pub recipients: KeywordRecipients,
    pub condition: Option<StatValue>,
    pub own_turn: bool,
    pub keywords: Keywords,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl KeywordGrant {
    pub const fn source(keywords: Keywords) -> Self {
        Self {
            recipients: KeywordRecipients::Source,
            condition: None,
            own_turn: false,
            keywords,
        }
    }

    pub const fn matching(filter: CreatureFilter, keywords: Keywords) -> Self {
        Self {
            recipients: KeywordRecipients::Matching(filter),
            ..Self::source(keywords)
        }
    }

    pub const fn controlled(kinds: u16, other: bool, keywords: Keywords) -> Self {
        Self {
            recipients: KeywordRecipients::ControlledPermanents { kinds, other },
            ..Self::source(keywords)
        }
    }

    pub const fn when(self, condition: StatValue) -> Self {
        Self {
            condition: Some(condition),
            ..self
        }
    }

    pub const fn during_your_turn(self) -> Self {
        Self {
            own_turn: true,
            ..self
        }
    }

    pub const fn source_only(self) -> bool {
        matches!(self.recipients, KeywordRecipients::Source)
    }

    // Borrowed actual/virtual characteristics are passed without allocating a view.
    #[allow(clippy::too_many_arguments)]
    #[doc(hidden)]
    pub fn matches_characteristics(
        self,
        card: Card,
        token: bool,
        kinds: u16,
        added: impl SubtypeQuery,
        yours: bool,
        same: bool,
        attacking: bool,
        own_turn: bool,
    ) -> bool {
        self.matches_characteristics_with(
            card,
            token,
            kinds,
            || added,
            yours,
            same,
            || attacking,
            own_turn,
        )
    }

    // Resolving subtypes or combat membership can require a board walk.
    #[allow(clippy::too_many_arguments)]
    #[doc(hidden)]
    pub fn matches_characteristics_with<S: SubtypeQuery>(
        self,
        card: Card,
        token: bool,
        kinds: u16,
        added: impl FnOnce() -> S,
        yours: bool,
        same: bool,
        attacking: impl FnOnce() -> bool,
        own_turn: bool,
    ) -> bool {
        if self.own_turn && !own_turn {
            return false;
        }
        match self.recipients {
            KeywordRecipients::Source => same,
            KeywordRecipients::ControlledPermanents { kinds: mask, other } => {
                yours && (!same || !other) && kinds & mask != 0
            }
            KeywordRecipients::Matching(filter) => {
                assert_eq!(
                    filter.keyword,
                    Keywords::NONE,
                    "keyword-dependent layer-6 filter"
                );
                (filter.subtype.is_some() || kinds & CREATURE_KIND != 0)
                    && filter.matches_characteristics_with(
                        card, token, kinds, added, yours, same, attacking,
                    )
            }
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EquipmentSpec {
    pub stats: Stats,
    pub keywords: Keywords,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LandAuraSpec {
    pub land_type: BasicLandType,
    /// Fixed tap-mana production granted to the enchanted land.
    pub mana: [u32; 6],
    /// Dormant activated template on the death trigger's immutable definition.
    pub activation: u16,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnchantRestriction {
    Tapped,
    Nonbasic,
    Colors(u8),
    WithoutColors(u8),
    PowerAtMost(i32),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AuraSpec {
    /// Enchant object-kind union, evaluated using live characteristics.
    /// With zero, use the subtype restriction alone when supplied, or allow any permanent.
    pub kinds: u16,
    pub relation: CastRelation,
}

impl AuraSpec {
    pub const CREATURE: Self = Self {
        kinds: CREATURE_KIND,
        relation: CastRelation::Any,
    };
    pub const YOUR_CREATURE: Self = Self {
        kinds: CREATURE_KIND,
        relation: CastRelation::You,
    };
    pub const LAND: Self = Self {
        kinds: LAND_KIND,
        relation: CastRelation::Any,
    };
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttachmentRecipient {
    Entering,
    LastManifested,
    EntryResult,
    Remembered,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndureRecipient {
    Source,
    Entering,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArrivalExile {
    Only,
    /// Put a counter on each actual exile before announcing the zone change.
    WithCounter(CounterKind),
    /// Link the actual exiles to this ability (for example, Bag of Holding).
    Link,
    /// Remember every resulting card. Skip the dependent effect if none moved.
    RememberOrSkip(usize),
    /// "When you do" creates an independent trigger only on an actual exile.
    Reflexive(u16),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TriggerObject {
    /// The source of the ability, even when its own zone change is the trigger.
    Source,
    /// The object described by the event, tracked independently of the source.
    Event,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subject {
    /// The exact entrant or attacker in the trigger's entering_object field.
    Entering,
    /// The independent event object, such as a permanent turned face up.
    Event,
    /// The exact object that dealt the damage, even for a planeswalker hit.
    DamageDealer,
    /// The permanent that was dealt damage, independent of the dealer.
    DamageRecipient,
    Source,
    Targets,
    Attached,
}

/// How an exact exiled battlefield source returns to its owner.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceReturnState {
    Tapped,
    FaceDown,
}

/// A counter replacement applied during the face-up status change.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TurnUpCounterAmount {
    Fixed(u64),
    Stat(StatValue),
}

/// Quantity evaluated from the entrant's actual cast payment. Noncast entries paid zero.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryPaymentCount {
    PerColorPair {
        color: ChoiceColor,
        counters: u16,
    },
    IfFewerColors {
        minimum: u8,
        counters: u16,
    },
    /// A single award, even when several colors meet the threshold.
    AtLeastOfColor {
        color: Option<ChoiceColor>,
        minimum: u32,
        counters: u16,
    },
}

impl EntryPaymentCount {
    #[doc(hidden)]
    pub fn counters(self, payment: Option<Mana>) -> u64 {
        let paid = payment.unwrap_or([0; 6]);
        match self {
            Self::PerColorPair { color, counters } => {
                u64::from(paid[color.index()] / 2) * u64::from(counters)
            }
            Self::AtLeastOfColor {
                color,
                minimum,
                counters,
            } => {
                let met = color.map_or_else(
                    || paid[..5].iter().any(|&n| n >= minimum),
                    |color| paid[color.index()] >= minimum,
                );
                u64::from(met) * u64::from(counters)
            }
            Self::IfFewerColors { minimum, counters } => {
                let colors = paid[..5].iter().filter(|amount| **amount > 0).count();
                if colors < usize::from(minimum) {
                    u64::from(counters)
                } else {
                    0
                }
            }
        }
    }
}

/// Immutable counter replacements evaluated against the pre-entry world.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryCounterAmount {
    CastPayment(EntryPaymentCount),
    /// Last battlefield mana value of the creature returned to Web-sling this entrant.
    WebSlingingReturnedManaValue,
    /// Counters for an entrant that carried the subtype qualification on the stack.
    IfCastWithRevealedOrControlledSubtype(u16),
    ControlledCreatureDeaths,
    GreatestOtherCreaturePower,
    /// The total loyalty on planeswalkers already controlled before this entry event.
    ControlledPlaneswalkerLoyalty,
    ColorsSpent,
    /// Sunburst with a specified counter kind, such as charge counters.
    ColorsSpentKind(CounterKind),
    /// Actual paid mana of a cast entrant, zero for a noncast entry.
    ManaSpent,
    /// Number of +1/+1 counters per creature that convoked the entrant.
    PerConvokingCreature(u16),
    IfNotCastOrZero(u16),
    /// Choose a single entry amount, before applying counter replacements.
    IfEscaped {
        escaped: u16,
        otherwise: u16,
    },
    Fixed(u16),
    /// A mixed set of fixed counters placed as one entry event.
    FixedCounters(&'static [(CounterKind, u64)]),
    /// Put the resolving spell's chosen X in this counter kind, or zero on an entry without a spell.
    ChosenX(CounterKind),
    NamedStat {
        kind: CounterKind,
        value: StatValue,
    },
    /// Sample the quantity for a kicked permanent spell as it enters.
    StatIfKicked(StatValue),
    Stat(StatValue),
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct TypeEntryCounter {
    pub kinds: u16,
    pub kind: CounterKind,
    pub amount: u64,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntryCounterRule {
    pub guard: StepGuard,
    pub amount: EntryCounterAmount,
}

/// Immutable replacement programs; active games retain only exact event/source identities.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplacementFilter {
    /// A creature whose current power is at most this signed threshold.
    #[cfg_attr(not(test), allow(dead_code))]
    CreaturePowerAtMost(i128),
    Permanent,
    /// At least one current card type in the mask qualifies the permanent once.
    PermanentWithAnyKinds(u16),
    Creature,
    CreatureOrVehicle,
    CreatureSpacecraftPlanet,
    BattleProtectedByOpponent,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplacementSpec {
    /// Enter with two fewer loyalty counters per symbol paid with life on this cast.
    Compleated,
    /// Draw one card before the original creature connive proceeds.
    ConniveDraw,
    /// Change a positive placement of one counter kind on this exact permanent.
    /// Includes counters on entry and placements made by another player.
    SelfCounters {
        kind: CounterKind,
        factor: u32,
        add: u32,
    },
    /// Add one of each positive kind, only for the provider controller placing
    /// counters on their own permanent. General providers do not apply entering.
    CountersPlacedByController,
    /// Reduce each positive minus-one counter placement on the provider's creatures by one.
    ReduceControlledCreatureMinusOneCounterPlacement,
    /// Multiply one counter kind placed by this provider's controller on an artifact they control.
    ControlledArtifactCountersPlaced {
        kind: CounterKind,
        factor: u32,
    },
    /// Double each positive counter kind this provider's controller would put
    /// on a creature they control, including an entering creature.
    ControlledCreatureCountersPlacedByController {
        factor: u32,
    },
    /// Double each positive kind the provider's controller would put on a permanent or player.
    DoubleCountersPlacedByController {
        condition: StatValue,
    },
    /// An opponent of the provider puts half of each kind on a permanent or player, rounded down.
    HalveCountersPlacedByOpponents,
    DoubleControlledChosenTypeDamage,
    /// Use the actual dealer's effective or last-known mana value, including spell X.
    DoubleControlledOddManaValueDamage,
    /// Double damage dealt by a source of this subtype controlled by the provider's controller.
    DoubleControlledSubtypeDamage(&'static str),
    /// Increase damage from a controlled permanent with any listed subtype.
    ControlledSubtypeDamagePlus {
        subtypes: &'static [&'static str],
        amount: u16,
    },
    /// Replace noncombat damage by a controlled source to an opposing creature with counters.
    ReplaceControlledNoncombatDamageToOpposingCreaturesWithCounters,
    /// Multiply each positive damage event by a source controlled by the provider's controller.
    MultiplyControlledDamage(u16),
    /// Add to damage from a controlled noncreature source to a creature, Battle, or opponent.
    ControlledNoncreatureDamageToCreatureBattleOrOpponentPlus(u16),
    /// Double each positive damage event regardless of dealer, recipient or controller.
    DoubleDamage,
    DoubleCreatureDamage,
    /// Double this permanent’s combat damage to a player after assignment.
    DoubleSelfCombatDamageToPlayer,
    /// All damage to this permanent's controller, regardless of dealer.
    DoubleDamageToController,
    /// All damage to this exact permanent, regardless of dealer.
    DoubleDamageToSelf,
    DoubleEnteredCreatureDamage,
    DoubleOpponentDamage,
    /// Double noncombat damage from a controlled source to an opponent or their permanent.
    DoubleOpponentNoncombatDamage,
    /// Double noncombat damage by a controlled source while the live condition is true.
    ConditionalDoubleControlledNoncombatDamage {
        condition: StatValue,
    },
    NoncombatDamagePlusSourcePower,
    /// Add to each positive damage event from another controlled source of this color.
    OtherControlledColorDamagePlus {
        color: ChoiceColor,
        amount: u16,
    },
    /// An instant or sorcery spell or a planeswalker of this color that you control.
    ControlledColorSpellOrPlaneswalkerDamagePlus {
        color: ChoiceColor,
        amount: u16,
    },
    /// Add a fixed amount to controlled-source noncombat damage to opponents or their permanents.
    NoncombatDamageToOpponentPlus(u16),
    /// Damage from any spell to an opponent or a permanent they control.
    SpellDamageToOpponentPlus(u16),
    /// Damage from any spell to the provider’s controller or another permanent they control.
    PreventSpellDamageToYouOrOtherPermanent,
    PreventNoncombatDamageToYouOrOtherPermanent,
    /// Prevent this much damage from each opposing source to the controller or their permanents.
    /// Prevent this much damage from each opposing source to the provider's controller.
    PreventOpposingDamageToController(u32),
    /// Prevent this much damage from a creature to the provider's controller.
    PreventCreatureDamageToController(u32),
    /// Prevent all damage by sources with the provider's chosen name to its controller or their permanents.
    PreventChosenNameDamageToControllerOrPermanent,
    PreventOpposingDamageToControllerOrPermanent(u32),
    /// Prevent this much of each damage event to the exact equipped creature.
    PreventDamageToEquippedCreature(u32),
    /// Prevent damage on the exact bearer up to the provider controller's live creature count.
    PreventEquippedDamageByControlledCreatureCount,
    /// Prevent damage above this amount to the controller or each planeswalker they control.
    CapDamageToControllerOrPlaneswalker(u16),
    /// Prevent this much of each event to any planeswalker controlled by the provider.
    PreventDamageToControlledPlaneswalkers(u32),
    ConditionalNoncombatDamageToOpponentPlus {
        condition: StatValue,
        amount: u16,
    },
    /// Raise positive noncombat damage to an opposing player from a
    /// controlled source of this color to the provider's current power.
    NoncombatDamageToOpponentAtLeastSourcePower {
        color: ChoiceColor,
    },
    /// Add to any controlled-source damage to an opposing player or permanent.
    ConditionalControlledDamageToOpponentPlus {
        condition: StatValue,
        amount: u16,
    },
    /// Add the provider's live counter count to controlled-source damage to opponents and their permanents.
    ControlledDamageToOpponentPlusSourceCounters(CounterKind),
    DoubleEquippedDamage,
    /// Redirect damage to the provider's controller or their other permanents to the provider.
    RedirectControlledDamageToSource,
    /// Redirect damage to this Aura's controller to its exact enchanted creature.
    RedirectControllerDamageToEnchantedCreature,
    HealPreviousDamageToSelf,
    PreventOtherCreatureNoncombatDamage,
    /// Prevent damage to other attacking permanents of this subtype you control.
    PreventDamageToOtherAttackingSubtype(&'static str),
    /// Prevent damage to attacking creatures you control, including the provider.
    PreventDamageToControlledAttackers,
    /// All damage to creature tokens currently under this provider's control.
    PreventDamageToControlledCreatureTokens,
    /// Increase damage from a controlled source with a matching color or kind
    /// when the recipient is an opponent or a permanent an opponent controls.
    ControlledColorOrKindDamageToOpponentPlus {
        colors: u8,
        kinds: u16,
        amount: u16,
    },
    PreventAllDamageToSelf,
    PreventCombatDamageToSelf,
    /// Prevent the part above this maximum from each event to another controlled permanent of the subtype.
    CapDamageToOtherControlledSubtype {
        subtype: &'static str,
        maximum: u16,
    },
    PreventAllDamageToSelfDuringOwnTurn,
    /// Prevent damage to this exact source and create the reflexive trigger if successful.
    PreventSelfDamageWithReflexive {
        ability: u16,
    },
    /// While this source has the counter, prevent incoming damage and remove that many counters.
    /// Trigger once for the total actually removed from the simultaneous damage event.
    PreventSelfDamageRemovingCounters {
        kind: CounterKind,
        ability: u16,
    },
    /// As long as a counter remains, prevent the full simultaneous damage and
    /// remove that many counters. This instance has no reflexive trigger.
    PreventSelfDamageAndRemoveCounters(CounterKind),
    /// Remove a single counter per simultaneous damage event, independent of its amount.
    PreventSelfDamageAndRemoveOneCounter(CounterKind),
    /// Prevent the full event even with no counters left. Remove one if present.
    PreventSelfDamageAndRemoveCounterIfPresent(CounterKind),
    /// Prevent combat damage from creatures and put one counter here per creature.
    PreventSelfCreatureCombatDamageWithCounterPerSource(CounterKind),
    /// Prevent incoming damage and put that many +1/+1 counters on the recipient.
    PreventSelfDamageWithCounters,
    /// One +1/+1 counter per point actually prevented from noncombat damage.
    PreventSelfNoncombatDamageWithCounters,
    /// Prevent damage to this permanent's controller and put one counter on it per damage source.
    PreventControllerDamageWithCounterPerSource(CounterKind),
    /// Prevent damage from a controlled source to an opponent. Each opponent mills that many cards.
    PreventControlledOpponentDamageAndMill,
    /// Prevent damage dealt to this permanent's controller and mill the sampled amount times the factor.
    PreventControllerDamageAndMill {
        factor: u16,
    },
    Counters {
        filter: ReplacementFilter,
        kind: Option<CounterKind>,
        factor: u32,
        add: u32,
        effects_only: bool,
    },
    /// Replace an outside-card admission. The outside card has no game object
    /// until the resulting event is committed.
    #[allow(dead_code, reason = "Outside admission scheduler is not yet exposed")]
    OutsideEntry {
        relation: CastRelation,
        from: OutsideEntryEffectDestination,
        to: OutsideEntryEffectDestination,
    },
    /// Replace a proliferate event by a number of events for the related player.
    #[allow(dead_code, reason = "Gated typed proliferate foundation")]
    Proliferate {
        relation: CastRelation,
        factor: u32,
        add: u32,
    },
    /// Add one of each positive kind the source controller would receive.
    AdditionalPlayerCounterOfEachKind,
    /// Replace counters placed on a player related to the source controller.
    #[allow(dead_code, reason = "Gated typed proliferate foundation")]
    PlayerCounters {
        kind: PlayerCounterKind,
        relation: CastRelation,
        /// Relation of the player placing the counter to the provider controller.
        placed_by: Option<CastRelation>,
        effects_only: bool,
        factor: u32,
        add: u32,
    },
    /// Replace a positive poison receipt for this controller with one counter,
    /// then prohibit any additional poison events for that player this turn.
    FirstPoisonCountersToController,
    FirstTokensCopyAttached,
    DoubleTokens {
        effects_only: bool,
    },
    /// Multiply each token group that has any of the given creation-time kinds.
    /// Zero kinds matches every group.
    MultiplyTokens {
        kinds: u16,
        factor: u32,
    },
    AddToken(Card),
    /// Replace every positive token group in one creation event with this recipe.
    ReplaceTokens(Card),
    /// The affected player may replace the whole creation event with one recipe.
    MayReplaceTokensWithOneOf(&'static [Card]),
    ReplaceArtifactTokens(Card),
    /// Replace each token recipe that has the creature type as it would be created.
    ReplaceCreatureTokens(Card),
    AddArtifactToken(Card),
    /// Add one token when at least one creature token would be created in this event.
    AddCreatureToken(Card),
    /// Add one token if a positive group in the proposed creation event has this subtype.
    AddTokenForSubtype {
        subtype: &'static str,
        token: Card,
    },
}

impl ReplacementSpec {
    #[doc(hidden)]
    pub fn is_token_replacement(self) -> bool {
        matches!(
            self,
            Self::FirstTokensCopyAttached
                | Self::DoubleTokens { .. }
                | Self::MultiplyTokens { .. }
                | Self::AddToken(_)
                | Self::ReplaceTokens(_)
                | Self::MayReplaceTokensWithOneOf(_)
                | Self::ReplaceArtifactTokens(_)
                | Self::ReplaceCreatureTokens(_)
                | Self::AddArtifactToken(_)
                | Self::AddCreatureToken(_)
                | Self::AddTokenForSubtype { .. }
        )
    }

    #[doc(hidden)]
    pub fn optional_token_replacement(self) -> bool {
        matches!(
            self,
            Self::FirstTokensCopyAttached | Self::MayReplaceTokensWithOneOf(_)
        )
    }

    #[doc(hidden)]
    pub fn replaces_permanent_counters(self) -> bool {
        matches!(
            self,
            Self::Counters { .. }
                | Self::SelfCounters { .. }
                | Self::CountersPlacedByController
                | Self::ReduceControlledCreatureMinusOneCounterPlacement
                | Self::ControlledArtifactCountersPlaced { .. }
                | Self::ControlledCreatureCountersPlacedByController { .. }
                | Self::DoubleCountersPlacedByController { .. }
                | Self::HalveCountersPlacedByOpponents
        )
    }
}

/// Destinations used by an outside-card admission replacement. Prevention is
/// terminal, so it cannot be the input of a subsequent replacement.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutsideEntryEffectDestination {
    Hand,
    Exile,
    #[allow(
        dead_code,
        reason = "Only synthetic outside-entry prevention providers exist"
    )]
    Prevent,
}

/// A replacement belonging to the resolving outside-admission instruction.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelfOutsideEntryTemplate {
    pub from: OutsideEntryEffectDestination,
    pub to: OutsideEntryEffectDestination,
}

/// One descendant event produced by a split player-counter replacement.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct PlayerCounterSplit {
    pub to_opponent: bool,
    pub kind: Option<PlayerCounterKind>,
    pub factor: u32,
    pub add: u32,
}

/// One typed same-effect counter replacement. Redirects are relative to each
/// affected player; absence retains the original player or counter kind.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelfPlayerCounterTemplate {
    pub factor: u32,
    pub add: u32,
    pub redirect_to_opponent: bool,
    pub redirect_kind: Option<PlayerCounterKind>,
    pub split: &'static [PlayerCounterSplit],
}

/// Player counters currently represented by the game state.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PlayerCounterKind {
    Poison,
    Energy,
    Experience,
    Rad,
    Ticket,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl PlayerCounterKind {
    pub const ALL: [Self; 5] = [
        Self::Poison,
        Self::Energy,
        Self::Experience,
        Self::Rad,
        Self::Ticket,
    ];
    #[doc(hidden)]
    pub fn index(self) -> usize {
        self as usize
    }
}

/// A positive payment from a single player's counters.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayerCounterCost {
    pub kind: PlayerCounterKind,
    pub amount: u64,
}

/// An exact multiset of player counters, independently of permanent counters.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PlayerCounters {
    #[serde(skip_serializing_if = "is_zero_counter")]
    pub poison: u64,
    #[serde(skip_serializing_if = "is_zero_counter")]
    pub energy: u64,
    #[serde(skip_serializing_if = "is_zero_counter")]
    pub experience: u64,
    #[serde(skip_serializing_if = "is_zero_counter")]
    pub rad: u64,
    #[serde(skip_serializing_if = "is_zero_counter")]
    pub ticket: u64,
}

impl PlayerCounters {
    pub fn get(self, kind: PlayerCounterKind) -> u64 {
        match kind {
            PlayerCounterKind::Poison => self.poison,
            PlayerCounterKind::Energy => self.energy,
            PlayerCounterKind::Experience => self.experience,
            PlayerCounterKind::Rad => self.rad,
            PlayerCounterKind::Ticket => self.ticket,
        }
    }

    pub fn set(&mut self, kind: PlayerCounterKind, amount: u64) {
        *match kind {
            PlayerCounterKind::Poison => &mut self.poison,
            PlayerCounterKind::Energy => &mut self.energy,
            PlayerCounterKind::Experience => &mut self.experience,
            PlayerCounterKind::Rad => &mut self.rad,
            PlayerCounterKind::Ticket => &mut self.ticket,
        } = amount;
    }

    pub fn total(self) -> u128 {
        PlayerCounterKind::ALL
            .into_iter()
            .map(|kind| u128::from(self.get(kind)))
            .sum()
    }
}

/// Shared card-type bits for targets, costs, filters and live characteristics.
pub const CREATURE_KIND: u16 = PermanentType::Creature.mask();
pub const LAND_KIND: u16 = PermanentType::Land.mask();
pub const SORCERY_KIND: u16 = NoncreatureCardType::Sorcery.spell_mask();
pub const INSTANT_KIND: u16 = NoncreatureCardType::Instant.spell_mask();
pub const ARTIFACT_KIND: u16 = PermanentType::Artifact.mask();
pub const ENCHANTMENT_KIND: u16 = PermanentType::Enchantment.mask();
pub const PLANESWALKER_KIND: u16 = PermanentType::Planeswalker.mask();
pub const KINDRED_KIND: u16 = NoncreatureCardType::Kindred.spell_mask();
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub const BATTLE_KIND: u16 = PermanentType::Battle.mask();

pub const INSTANT_OR_SORCERY: u16 = INSTANT_KIND | SORCERY_KIND;
pub const PERMANENT_KINDS: u16 =
    CREATURE_KIND | LAND_KIND | ARTIFACT_KIND | ENCHANTMENT_KIND | PLANESWALKER_KIND | BATTLE_KIND;

/// Removing the land bit from the allowed types still matches an artifact land.
#[doc(hidden)]
pub const fn nonland_permanent(kinds: u16) -> bool {
    kinds & LAND_KIND == 0 && kinds & PERMANENT_KINDS != 0
}

/// CR 700.6: artifacts, legendary objects and Sagas are historic.
#[doc(hidden)]
pub fn historic(
    kinds: u16,
    legendary: impl FnOnce() -> bool,
    has_subtype: impl FnOnce(&str) -> bool,
) -> bool {
    kinds & ARTIFACT_KIND != 0 || legendary() || has_subtype("Saga")
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum CounterKind {
    Lore,
    PlusOne,
    MinusOne,
    Stun,
    Loyalty,
    Incubation,
    Bait,
    Page,
    Divinity,
    Revival,
    Soul,
    Fellowship,
    Wish,
    Stash,
    Charge,
    Growth,
    Plan,
    Invasion,
    Haste,
    Flying,
    FirstStrike,
    DoubleStrike,
    Deathtouch,
    Indestructible,
    Lifelink,
    Menace,
    Reach,
    Trample,
    Vigilance,
    Finality,
    Shield,
    Hone,
    Quest,
    Defense,
    Hexproof,
    Blight,
    Bloodstain,
    Bore,
    Chorus,
    Coin,
    Conqueror,
    Decayed,
    Dread,
    Dream,
    Film,
    Fire,
    Flood,
    Impostor,
    Ingenuity,
    Landmark,
    Loot,
    Nest,
    Net,
    Point,
    Possession,
    Rev,
    Skewer,
    Supply,
    Time,
    Unlock,
    Promotion,
    Peace,
    Rejection,
    Oil,
    Phyresis,
    Collection,
    Hatching,
    Judgment,
    Invitation,
    Omen,
    Slime,
    Bloodline,
    Croak,
    Suspect,
    Valor,
    Ritual,
    Flame,
    Ember,
    Enlightened,
    Void,
    Harmony,
    Book,
    Study,
    Refine,
    Night,
    Ice,
    Ghostform,
    Voyage,
    Incarnation,
    Foreshadow,
    Bounty,
    Task,
    Knowledge,
    Hour,
    Blood,
    Hit,
    Gold,
    Corpse,
    Phylactery,
    Aim,
    Egg,
    Silver,
    Prey,
    Spore,
    Javelin,
    Carrion,
    Credit,
    ZeroMinusOne,
    PlusOnePlusTwo,
    ZeroMinusTwo,
    Arrowhead,
    Depletion,
    Ki,
    Brick,
    Doom,
    Unity,
    Velocity,
    Crystal,
    Isolation,
    Storage,
    Gem,
    Verse,
    Manifestation,
    Fate,
}
// Each named kind has a distinct bit in live, projected and historical
// counter masks. Extend that representation before exhausting the bits.
const _: () = assert!(CounterKind::ALL.len() <= u128::BITS as usize);

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CounterKind {
    /// Stable allocation order for mixed counter costs; existing kinds stay first.
    pub const ALL: [Self; 124] = [
        Self::PlusOne,
        Self::MinusOne,
        Self::Stun,
        Self::Loyalty,
        Self::Lore,
        Self::Incubation,
        Self::Bait,
        Self::Page,
        Self::Divinity,
        Self::Revival,
        Self::Soul,
        Self::Fellowship,
        Self::Wish,
        Self::Stash,
        Self::Charge,
        Self::Growth,
        Self::Plan,
        Self::Invasion,
        Self::Haste,
        Self::Flying,
        Self::FirstStrike,
        Self::DoubleStrike,
        Self::Deathtouch,
        Self::Indestructible,
        Self::Lifelink,
        Self::Menace,
        Self::Reach,
        Self::Trample,
        Self::Vigilance,
        Self::Finality,
        Self::Shield,
        Self::Hone,
        Self::Quest,
        Self::Defense,
        Self::Hexproof,
        Self::Blight,
        Self::Bloodstain,
        Self::Bore,
        Self::Chorus,
        Self::Coin,
        Self::Conqueror,
        Self::Decayed,
        Self::Dread,
        Self::Dream,
        Self::Film,
        Self::Fire,
        Self::Flood,
        Self::Impostor,
        Self::Ingenuity,
        Self::Landmark,
        Self::Loot,
        Self::Nest,
        Self::Net,
        Self::Point,
        Self::Possession,
        Self::Rev,
        Self::Skewer,
        Self::Supply,
        Self::Time,
        Self::Unlock,
        Self::Promotion,
        Self::Peace,
        Self::Rejection,
        Self::Oil,
        Self::Phyresis,
        Self::Collection,
        Self::Hatching,
        Self::Judgment,
        Self::Invitation,
        Self::Omen,
        Self::Slime,
        Self::Bloodline,
        Self::Croak,
        Self::Suspect,
        Self::Valor,
        Self::Ritual,
        Self::Flame,
        Self::Ember,
        Self::Enlightened,
        Self::Void,
        Self::Harmony,
        Self::Book,
        Self::Study,
        Self::Refine,
        Self::Night,
        Self::Ice,
        Self::Ghostform,
        Self::Voyage,
        Self::Incarnation,
        Self::Foreshadow,
        Self::Bounty,
        Self::Task,
        Self::Knowledge,
        Self::Hour,
        Self::Blood,
        Self::Hit,
        Self::Gold,
        Self::Corpse,
        Self::Phylactery,
        Self::Aim,
        Self::Egg,
        Self::Silver,
        Self::Prey,
        Self::Spore,
        Self::Javelin,
        Self::Carrion,
        Self::Credit,
        Self::ZeroMinusOne,
        Self::PlusOnePlusTwo,
        Self::ZeroMinusTwo,
        Self::Arrowhead,
        Self::Depletion,
        Self::Ki,
        Self::Brick,
        Self::Doom,
        Self::Unity,
        Self::Velocity,
        Self::Crystal,
        Self::Isolation,
        Self::Storage,
        Self::Gem,
        Self::Verse,
        Self::Manifestation,
        Self::Fate,
    ];
    #[doc(hidden)]
    pub const fn history_bit(self) -> u128 {
        1u128 << (self as u32)
    }

    #[doc(hidden)]
    pub fn is_named(self) -> bool {
        matches!(
            self,
            Self::Incubation
                | Self::Bait
                | Self::Page
                | Self::Divinity
                | Self::Revival
                | Self::Soul
                | Self::Fellowship
                | Self::Wish
                | Self::Stash
                | Self::Charge
                | Self::Growth
                | Self::Plan
                | Self::Invasion
                | Self::Haste
                | Self::Flying
                | Self::FirstStrike
                | Self::DoubleStrike
                | Self::Deathtouch
                | Self::Indestructible
                | Self::Lifelink
                | Self::Menace
                | Self::Reach
                | Self::Trample
                | Self::Vigilance
                | Self::Finality
                | Self::Shield
                | Self::Hone
                | Self::Quest
                | Self::Defense
                | Self::Hexproof
                | Self::Blight
                | Self::Bloodstain
                | Self::Bore
                | Self::Chorus
                | Self::Coin
                | Self::Conqueror
                | Self::Decayed
                | Self::Dread
                | Self::Dream
                | Self::Film
                | Self::Fire
                | Self::Flood
                | Self::Impostor
                | Self::Ingenuity
                | Self::Landmark
                | Self::Loot
                | Self::Nest
                | Self::Net
                | Self::Point
                | Self::Possession
                | Self::Rev
                | Self::Skewer
                | Self::Supply
                | Self::Time
                | Self::Unlock
                | Self::Promotion
                | Self::Peace
                | Self::Rejection
                | Self::Oil
                | Self::Phyresis
                | Self::Collection
                | Self::Hatching
                | Self::Judgment
                | Self::Invitation
                | Self::Omen
                | Self::Slime
                | Self::Bloodline
                | Self::Croak
                | Self::Suspect
                | Self::Valor
                | Self::Ritual
                | Self::Flame
                | Self::Ember
                | Self::Enlightened
                | Self::Void
                | Self::Harmony
                | Self::Book
                | Self::Study
                | Self::Refine
                | Self::Night
                | Self::Ice
                | Self::Ghostform
                | Self::Voyage
                | Self::Incarnation
                | Self::Foreshadow
                | Self::Bounty
                | Self::Task
                | Self::Knowledge
                | Self::Hour
                | Self::Blood
                | Self::Hit
                | Self::Gold
                | Self::Corpse
                | Self::Phylactery
                | Self::Aim
                | Self::Egg
                | Self::Silver
                | Self::Prey
                | Self::Spore
                | Self::Javelin
                | Self::Carrion
                | Self::Credit
                | Self::ZeroMinusOne
                | Self::PlusOnePlusTwo
                | Self::ZeroMinusTwo
                | Self::Arrowhead
                | Self::Depletion
                | Self::Ki
                | Self::Brick
                | Self::Doom
                | Self::Unity
                | Self::Velocity
                | Self::Crystal
                | Self::Isolation
                | Self::Storage
                | Self::Gem
                | Self::Verse
                | Self::Manifestation
                | Self::Fate
        )
    }
}

/// Common live fields and catalogue initializers remain compact Copy values.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct InitialCounters {
    #[serde(default, skip_serializing_if = "is_zero_counter")]
    pub lore: u64,
    pub plus_one: u64,
    pub minus_one: u64,
    pub stun: u64,
    #[serde(default, skip_serializing_if = "is_zero_counter")]
    pub loyalty: u64,
}

/// Cold counter storage is allocated only when present. Sorting and removing
/// zero entries make equality, hashing, serialization and branching canonical.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
pub struct NamedCounters(Vec<(CounterKind, u64)>);

impl NamedCounters {
    pub fn entries(&self) -> &[(CounterKind, u64)] {
        &self.0
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl<'de> Deserialize<'de> for NamedCounters {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        // Keep discriminant order, which differs from the allocation
        // order in ALL. Each kind can occur at most once.
        let mut values = Vec::<(CounterKind, u64)>::deserialize(deserializer)?;
        let mut ordered = [None; CounterKind::ALL.len()];
        let invalid =
            || serde::de::Error::custom("named counters must be distinct, nonzero named kinds");
        if values.is_empty() || values.len() > ordered.len() {
            return Err(invalid());
        }
        for (kind, n) in values.drain(..) {
            let slot = ordered.get_mut(kind as usize).ok_or_else(invalid)?;
            if !kind.is_named() || n == 0 || slot.replace((kind, n)).is_some() {
                return Err(invalid());
            }
        }
        values.extend(ordered.into_iter().flatten());
        values.shrink_to_fit();
        Ok(Self(values))
    }
}

/// Owned public counter values and payments. Live objects keep their hot fields
/// separately from the game state's optional copy-on-write named-counter rows.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Counters {
    #[serde(default, skip_serializing_if = "is_zero_counter")]
    pub lore: u64,
    pub plus_one: u64,
    pub minus_one: u64,
    pub stun: u64,
    #[serde(default, skip_serializing_if = "is_zero_counter")]
    pub loyalty: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) named: Option<Box<NamedCounters>>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub fn is_zero_counter(value: &u64) -> bool {
    *value == 0
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl From<InitialCounters> for Counters {
    fn from(value: InitialCounters) -> Self {
        Self {
            lore: value.lore,
            plus_one: value.plus_one,
            minus_one: value.minus_one,
            stun: value.stun,
            loyalty: value.loyalty,
            named: None,
        }
    }
}
/// Allocation-free amounts shared by actual and speculative rules queries.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Default)]
pub struct CounterAmounts<'a> {
    pub hot: InitialCounters,
    pub named: Option<&'a NamedCounters>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl<'a> From<&'a Counters> for CounterAmounts<'a> {
    #[inline]
    fn from(value: &'a Counters) -> Self {
        Self {
            hot: value.hot(),
            named: value.named.as_deref(),
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CounterAmounts<'_> {
    #[doc(hidden)]
    pub fn get(self, kind: CounterKind) -> u64 {
        match kind {
            CounterKind::PlusOne => self.hot.plus_one,
            CounterKind::MinusOne => self.hot.minus_one,
            CounterKind::Stun => self.hot.stun,
            CounterKind::Loyalty => self.hot.loyalty,
            CounterKind::Lore => self.hot.lore,
            _ => self
                .named
                .and_then(|v| {
                    v.0.binary_search_by_key(&kind, |(k, _)| *k)
                        .ok()
                        .map(|i| v.0[i].1)
                })
                .unwrap_or(0),
        }
    }
    #[doc(hidden)]
    pub fn total(self) -> u128 {
        u128::from(self.hot.plus_one)
            + u128::from(self.hot.minus_one)
            + u128::from(self.hot.stun)
            + u128::from(self.hot.loyalty)
            + u128::from(self.hot.lore)
            + self
                .named
                .map_or(0, |v| v.0.iter().map(|(_, n)| u128::from(*n)).sum())
    }
    #[doc(hidden)]
    pub fn has_any(self) -> bool {
        (self.hot.plus_one | self.hot.minus_one | self.hot.stun | self.hot.loyalty | self.hot.lore)
            != 0
            || self.named.is_some()
    }
    #[doc(hidden)]
    pub fn available(self, kind: Option<CounterKind>) -> u128 {
        kind.map_or_else(|| self.total(), |kind| u128::from(self.get(kind)))
    }
    #[doc(hidden)]
    pub fn named_mask(self) -> u128 {
        self.named.map_or(0, |rows| {
            rows.0
                .iter()
                .fold(0, |mask, (kind, _)| mask | kind.history_bit())
        })
    }

    #[doc(hidden)]
    pub fn contains(self, payment: &Counters) -> bool {
        self.hot.plus_one >= payment.plus_one
            && self.hot.minus_one >= payment.minus_one
            && self.hot.stun >= payment.stun
            && self.hot.loyalty >= payment.loyalty
            && self.hot.lore >= payment.lore
            && payment.named.as_ref().is_none_or(|named| {
                named
                    .0
                    .iter()
                    .all(|&(kind, amount)| self.get(kind) >= amount)
            })
    }
    #[doc(hidden)]
    pub fn to_owned(self) -> Counters {
        let mut result: Counters = self.hot.into();
        result.named = self.named.map(|v| Box::new(v.clone()));
        result
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Counters {
    #[doc(hidden)]
    pub fn into_named(self) -> Option<Box<NamedCounters>> {
        self.named
    }
    #[doc(hidden)]
    pub fn hot(&self) -> InitialCounters {
        InitialCounters {
            lore: self.lore,
            plus_one: self.plus_one,
            minus_one: self.minus_one,
            stun: self.stun,
            loyalty: self.loyalty,
        }
    }

    pub fn get(&self, kind: CounterKind) -> u64 {
        match kind {
            CounterKind::PlusOne => self.plus_one,
            CounterKind::MinusOne => self.minus_one,
            CounterKind::Stun => self.stun,
            CounterKind::Loyalty => self.loyalty,
            CounterKind::Lore => self.lore,
            _ => self
                .named
                .as_ref()
                .and_then(|v| {
                    v.0.binary_search_by_key(&kind, |(k, _)| *k)
                        .ok()
                        .map(|i| v.0[i].1)
                })
                .unwrap_or(0),
        }
    }
    /// Canonical named storage is nonempty whenever it exists. Presence queries
    /// need neither wide quantity arithmetic nor a scan of cold counter rows.
    #[inline]
    pub fn is_empty(&self) -> bool {
        (self.plus_one | self.minus_one | self.stun | self.loyalty | self.lore) == 0
            && self.named.is_none()
    }
    #[inline]
    pub fn has_any(&self) -> bool {
        !self.is_empty()
    }
    pub fn total(&self) -> u128 {
        u128::from(self.plus_one)
            + u128::from(self.minus_one)
            + u128::from(self.stun)
            + u128::from(self.loyalty)
            + u128::from(self.lore)
            + self
                .named
                .as_ref()
                .map_or(0, |v| v.0.iter().map(|(_, n)| u128::from(*n)).sum())
    }
    /// Construct an action's typed counter payment, including named counters.
    pub fn of(kind: CounterKind, amount: u64) -> Self {
        Self::default().with(kind, amount)
    }
    /// Set one kind's count while constructing an owned mixed-kind payment.
    /// A zero count removes that kind from sparse storage.
    pub fn with(mut self, kind: CounterKind, amount: u64) -> Self {
        self.set(kind, amount);
        self
    }
    #[doc(hidden)]
    pub fn set(&mut self, kind: CounterKind, amount: u64) {
        match kind {
            CounterKind::PlusOne => self.plus_one = amount,
            CounterKind::MinusOne => self.minus_one = amount,
            CounterKind::Stun => self.stun = amount,
            CounterKind::Loyalty => self.loyalty = amount,
            CounterKind::Lore => self.lore = amount,
            _ => {
                if amount == 0 && self.named.is_none() {
                    return;
                }
                let values = &mut self
                    .named
                    .get_or_insert_with(|| Box::new(NamedCounters(Vec::with_capacity(1))))
                    .0;
                match values.binary_search_by_key(&kind, |(k, _)| *k) {
                    Ok(i) if amount == 0 => {
                        values.remove(i);
                    }
                    Ok(i) => values[i].1 = amount,
                    Err(i) if amount > 0 => values.insert(i, (kind, amount)),
                    Err(_) => {}
                }
                if values.is_empty() {
                    self.named = None;
                }
            }
        }
    }
    #[doc(hidden)]
    pub fn add(&mut self, kind: CounterKind, amount: u64) {
        if amount > 0 {
            self.set(
                kind,
                self.get(kind)
                    .checked_add(amount)
                    .capacity("counter representation exhausted"),
            );
        }
    }
    #[doc(hidden)]
    pub fn remove(&mut self, kind: CounterKind, amount: u64) -> Option<()> {
        if amount != 0 {
            self.set(kind, self.get(kind).checked_sub(amount)?);
        }
        Some(())
    }
    #[doc(hidden)]
    pub fn owned_bytes(&self) -> usize {
        self.named.as_ref().map_or(0, |v| {
            std::mem::size_of::<NamedCounters>()
                + v.0.len() * std::mem::size_of::<(CounterKind, u64)>()
        })
    }
    #[doc(hidden)]
    /// Validate the entire payment before changing either inline or named counters.
    pub fn pay(&mut self, payment: &Self) -> Option<()> {
        if !CounterAmounts::from(&*self).contains(payment) {
            return None;
        }
        self.plus_one -= payment.plus_one;
        self.minus_one -= payment.minus_one;
        self.stun -= payment.stun;
        self.loyalty -= payment.loyalty;
        self.lore -= payment.lore;
        if let Some(values) = &payment.named {
            for (kind, n) in &values.0 {
                self.remove(*kind, *n)?;
            }
        }
        Some(())
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CastTarget {
    Creature(CastRelation),
    OpponentOrCreature,
    PermanentKinds(u16),
    Permanent {
        /// Zero admits any permanent, including one without a current card type.
        kinds: u16,
        relation: CastRelation,
        other: bool,
    },
    Source,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreatureCastQualifier {
    Human,
    Legendary,
    FlyingNonLemur,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CreatureCastQualifier {
    #[doc(hidden)]
    pub const ALL: [Self; 3] = [Self::Human, Self::Legendary, Self::FlyingNonLemur];

    #[doc(hidden)]
    pub const fn index(self) -> usize {
        self as usize
    }

    #[doc(hidden)]
    pub fn matches(
        self,
        card: Card,
        keywords: impl FnOnce() -> Keywords,
        has_subtype: impl FnOnce(&str) -> bool,
    ) -> bool {
        card.is_creature()
            && match self {
                Self::Human => card.has_subtype("Human"),
                Self::Legendary => card.is_legendary(),
                Self::FlyingNonLemur => {
                    !has_subtype("Lemur") && keywords().contains(Keywords::FLYING)
                }
            }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CastFilter {
    SourceChosenCreatureType,
    SourceChosenCreatureSpell,
    SourceChosenCardType,
    CreaturePowerAtLeast(i32),
    /// Signed effective power of the actual creature spell, including both bounds.
    CreaturePowerRange {
        minimum: i32,
        maximum: i32,
    },
    CreatureToughnessGreaterThanPower,
    CreatureManaValueEqualsSourcePower,
    /// A creature spell sharing no creature type with the caster's creatures or graveyard creature cards.
    CreatureTypeUnsharedWithBattlefieldAndGraveyard,
    /// A spell cast from an actual prepared card copy.
    PreparedSpell,
    NotOwnedByYou,
    /// Physical ownership is compared to the actual caster, not the observer.
    NotOwnedByCaster,
    /// Event qualification against the actual caster's turn, never the observer's.
    CasterOffTurn {
        filter: &'static CastFilter,
    },
    /// The committed spell was cast during either of its caster's main phases.
    CasterMainPhase {
        filter: &'static CastFilter,
    },
    HasX,
    SourceChosenColor,
    SourceChosenManaValueParity,
    /// A committed cast's mana value, or its creature spell's power or toughness.
    SourceChosenNumberMatchesSpell,
    /// A spell of this subtype sharing a rules name with a card held until this source leaves.
    SubtypeNamedByTemporaryExile(&'static str),
    PermanentAdventure,
    /// An adventurer cast as a creature, never its Adventure spell.
    CreatureAdventure,
    Permanent,
    Any,
    Colorless,
    ColorCount(ColorCount),
    HasAnyKeyword(Keywords),
    /// A creature spell with at least one of the listed effective keywords.
    CreatureWithKeyword(Keywords),
    Creature,
    Noncreature,
    Convoke,
    Legendary,
    Historic,
    /// Historical qualifying cast ordinal, evaluated only with the actual caster.
    InstantSorceryOrdinal(u64),
    /// Actual per-caster ordinal, including casts before the observer entered.
    NonCreatureOrdinal(u64),
    /// First spell of two or more colors cast by this caster this turn.
    FirstMulticolored,
    /// A committed casting with no mana in its final payment.
    NoManaSpent,
    /// At least one kicker cost was selected for this spell.
    Kicked,
    /// The first kicked spell by this caster in the current turn.
    FirstKicked,
    /// The caster's first matching creature spell this turn.
    FirstQualifiedCreature(CreatureCastQualifier),
    InstantSorcery,
    Instant,
    Sorcery,
    Artifact,
    Nonartifact,
    Planeswalker,
    PlaneswalkerSubtype(&'static str),
    // Compiler vocabulary; no complete admitted card currently uses this filter.
    #[allow(dead_code)]
    Enchantment,
    Subtype(&'static str),
    CreatureSubtype(&'static str),
    Outlaw,
    AnyOf(&'static [CastFilter]),
    Multicolored,
    MulticoloredInstantSorcery,
    Colors {
        filter: &'static CastFilter,
        mask: u8,
    },
    ManaSymbols {
        filter: &'static CastFilter,
        color: ChoiceColor,
    },
    TargetCount {
        filter: &'static CastFilter,
        count: u16,
    },
    Targeted {
        filter: &'static CastFilter,
        target: CastTarget,
    },
    /// CR 115.9c compares distinct targets across all occurrences of "target".
    OnlyTargeted {
        filter: &'static CastFilter,
        target: CastTarget,
    },
    ManaValueMaximum {
        filter: &'static CastFilter,
        maximum: u64,
    },
    ManaValueMinimum {
        filter: &'static CastFilter,
        minimum: u64,
    },
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CastFilter {
    #[doc(hidden)]
    pub fn clause(self, card: Card, mana_value: u64) -> predicates::Term<Self> {
        use predicates::Term;
        match self {
            Self::AnyOf(filters) => Term::Any(filters),
            Self::Colors { filter, mask } => Term::Require(card.colors() & mask != 0, *filter),
            Self::ManaSymbols { filter, color } => {
                Term::Require(card.mana_symbols_of_color(color) > 0, *filter)
            }
            Self::ManaValueMaximum { filter, maximum } => {
                Term::Require(mana_value <= maximum, *filter)
            }
            Self::ManaValueMinimum { filter, minimum } => {
                Term::Require(mana_value >= minimum, *filter)
            }
            _ => Term::Leaf,
        }
    }

    pub fn matches(self, card: Card) -> bool {
        self.matches_mana_value(card, card.fixed_mana_value())
    }
    pub(crate) fn matches_mana_value(self, card: Card, mana_value: u64) -> bool {
        self.matches_mana_value_with(card, mana_value, |subtype| card.has_subtype(subtype))
    }
    pub(crate) fn matches_mana_value_with(
        self,
        card: Card,
        mana_value: u64,
        has_subtype: impl Fn(&str) -> bool + Copy,
    ) -> bool {
        self.matches_mana_value_with_keywords(card, mana_value, has_subtype, |wanted| {
            card.keywords().intersects(wanted)
        })
    }
    pub(crate) fn matches_mana_value_with_keywords(
        self,
        card: Card,
        mana_value: u64,
        has_subtype: impl Fn(&str) -> bool + Copy,
        has_any_keyword: impl Fn(Keywords) -> bool + Copy,
    ) -> bool {
        self.matches_characteristics(
            card,
            mana_value,
            card.kind_mask(),
            has_subtype,
            has_any_keyword,
        )
    }

    #[doc(hidden)]
    pub fn matches_characteristics(
        self,
        card: Card,
        mana_value: u64,
        kinds: u16,
        has_subtype: impl Fn(&str) -> bool + Copy,
        has_any_keyword: impl Fn(Keywords) -> bool + Copy,
    ) -> bool {
        self.matches_characteristics_with_legendary(
            card,
            mana_value,
            kinds,
            has_subtype,
            has_any_keyword,
            || card.is_legendary(),
        )
    }

    #[doc(hidden)]
    pub fn matches_characteristics_with_legendary(
        self,
        card: Card,
        mana_value: u64,
        kinds: u16,
        has_subtype: impl Fn(&str) -> bool + Copy,
        has_any_keyword: impl Fn(Keywords) -> bool + Copy,
        legendary: impl Fn() -> bool,
    ) -> bool {
        self.matches_with_color_words(
            card,
            mana_value,
            kinds,
            has_subtype,
            has_any_keyword,
            legendary,
            |mask| mask,
        )
    }

    #[doc(hidden)]
    #[allow(clippy::too_many_arguments)]
    pub fn matches_with_color_words(
        self,
        card: Card,
        mana_value: u64,
        kinds: u16,
        has_subtype: impl Fn(&str) -> bool + Copy,
        has_any_keyword: impl Fn(Keywords) -> bool + Copy,
        legendary: impl Fn() -> bool,
        color_words: impl Fn(u8) -> u8,
    ) -> bool {
        predicates::evaluate(
            self,
            |f| match f {
                Self::Colors { filter, mask } => {
                    predicates::Term::Require(card.colors() & color_words(mask) != 0, *filter)
                }
                _ => f.clause(card, mana_value),
            },
            |filter| match filter {
                Self::Any => true,
                Self::Permanent => nonland_permanent(kinds),
                Self::Colorless => card.colors() == 0,
                Self::ColorCount(count) => count.matches(card.colors()),
                Self::HasAnyKeyword(keywords) => has_any_keyword(keywords),
                Self::CreatureWithKeyword(keywords) => {
                    kinds & CREATURE_KIND != 0 && has_any_keyword(keywords)
                }
                Self::HasX => card.x_symbols() > 0,
                Self::CreatureAdventure => {
                    kinds & CREATURE_KIND != 0 && card.adventure_spell().is_some()
                }
                Self::PermanentAdventure => {
                    card.adventure_spell().is_some() && card.kind_mask() & PERMANENT_KINDS != 0
                }
                // Contextual cast observers use Game::cast_filter_matches instead.
                Self::PreparedSpell
                | Self::NotOwnedByYou
                | Self::NotOwnedByCaster
                | Self::CasterOffTurn { .. }
                | Self::CasterMainPhase { .. }
                | Self::SourceChosenColor
                | Self::SourceChosenCreatureType
                | Self::SourceChosenCreatureSpell
                | Self::SourceChosenCardType
                | Self::CreaturePowerAtLeast(_)
                | Self::CreaturePowerRange { .. }
                | Self::CreatureToughnessGreaterThanPower
                | Self::CreatureManaValueEqualsSourcePower
                | Self::CreatureTypeUnsharedWithBattlefieldAndGraveyard
                | Self::SourceChosenManaValueParity
                | Self::SourceChosenNumberMatchesSpell
                | Self::SubtypeNamedByTemporaryExile(_)
                | Self::TargetCount { .. }
                | Self::Targeted { .. }
                | Self::OnlyTargeted { .. }
                | Self::InstantSorceryOrdinal(_)
                | Self::NonCreatureOrdinal(_)
                | Self::FirstMulticolored
                | Self::Kicked
                | Self::NoManaSpent
                | Self::FirstKicked
                | Self::FirstQualifiedCreature(_) => false,
                Self::Multicolored => card.colors().count_ones() >= 2,
                Self::MulticoloredInstantSorcery => {
                    card.kind_mask() & INSTANT_OR_SORCERY != 0 && card.colors().count_ones() >= 2
                }
                Self::Colors { .. }
                | Self::ManaSymbols { .. }
                | Self::ManaValueMaximum { .. }
                | Self::ManaValueMinimum { .. }
                | Self::AnyOf(_) => unreachable!(),
                Self::Creature => kinds & CREATURE_KIND != 0,
                Self::Noncreature => kinds & CREATURE_KIND == 0,
                Self::Convoke => card.has_convoke(),
                Self::Legendary => legendary(),
                Self::Historic => historic(kinds, &legendary, has_subtype),
                Self::InstantSorcery => kinds & INSTANT_OR_SORCERY != 0,
                Self::Instant => kinds & INSTANT_KIND != 0,
                Self::Sorcery => kinds & SORCERY_KIND != 0,
                Self::Artifact => kinds & ARTIFACT_KIND != 0,
                Self::Nonartifact => kinds & ARTIFACT_KIND == 0,
                Self::Planeswalker => kinds & PLANESWALKER_KIND != 0,
                Self::PlaneswalkerSubtype(subtype) => {
                    kinds & PLANESWALKER_KIND != 0 && has_subtype(subtype)
                }
                Self::Enchantment => kinds & ENCHANTMENT_KIND != 0,
                Self::Subtype(subtype) => has_subtype(subtype),
                Self::CreatureSubtype(subtype) => {
                    kinds & CREATURE_KIND != 0 && has_subtype(subtype)
                }
                Self::Outlaw => OUTLAW_SUBTYPES.iter().copied().any(has_subtype),
            },
        )
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CostTurn {
    Any,
    /// The spell was proposed from the caster's own graveyard.
    Graveyard,
    /// Cast from the caster's graveyard or from exile.
    GraveyardOrExile,
    /// Historical origin is not this caster’s hand (independent of payment).
    NonHand,
    // Parsed vocabulary; all complete own-turn bodies still have other dependencies.
    #[allow(dead_code)]
    Own,
    Other,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpellReductionAmount {
    /// One generic mana for each distinct card type shared with a linked exiled card.
    SharedTypesWithLinkedExile,
    /// Reduce generic mana on a face-down creature spell.
    FaceDownCreature(u32),
    Fixed(u32),
    /// Reduce generic mana only when the chosen alternative is Dash.
    Dash(u32),
    /// Apply a printed reduction to matching mana first, then generic mana.
    Mana(ManaCost),
    Attackers {
        factor: u16,
    },
    Stat {
        value: StatValue,
        factor: u16,
    },
    /// Reduce this color first, then generic mana under CR 118.7b–c.
    ColoredStat {
        color: ChoiceColor,
        value: StatValue,
        factor: u16,
    },
    /// Remove the specified colors together, without reducing generic mana.
    MatchingColors([u32; 5]),
    CreaturePower {
        filter: CreatureFilter,
        greatest: bool,
    },
    SourcePower,
    GreatestCreatureToughness,
    EquippedPower,
}
/// Duration of an independent spell timing permission.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CastFlashDuration {
    UntilCleanup,
    UntilControllerNextTurn,
}

/// Permission belonging to the chosen spell, checked before costs (CR601.6a).
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelfCastTiming {
    /// Cast as though it had flash while controlling this subtype.
    ControlSubtype(&'static str),
    /// Cast as though it had flash while controlling a permanent of any of these colors.
    ControlPermanentColors(u8),
    /// Cast as though this spell had flash while controlling a creature of sufficient power.
    ControlCreaturePowerAtLeast(i32),
    /// Cast as though it had flash if the announced X does not exceed this value.
    AsThoughFlashAtMostX(u32),
    /// Cast as though it had flash while enough cards of this subtype are in your graveyard.
    AsThoughFlashWithGraveyardSubtype { subtype: &'static str, minimum: u16 },
    /// Cast as though it had flash while enough cards of any of these kinds are in your graveyard.
    AsThoughFlashWithGraveyardKinds { kinds: u16, minimum: u16 },
    /// The spell has flash while controlling this subtype.
    FlashWhileControlSubtype(&'static str),
    /// This spell gains flash while its controller has a permanent with the given keyword.
    FlashWhileControlKeyword(Keywords),
    /// This spell has flash while its caster has enough distinct graveyard mana values.
    FlashWithGraveyardManaValues(u16),
    /// This spell has flash while its controller has committed a crime this turn.
    FlashAfterCrime,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpellReduction {
    pub source_only: bool,
    pub filter: CastFilter,
    pub amount: SpellReductionAmount,
    pub turn: CostTurn,
    pub guard: StepGuard,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(into = "i8")]
pub enum CastRelation {
    You,
    Opponent,
    Any,
}

// Preserve numeric relations in public battlefield and live-stat filters.
impl From<CastRelation> for i8 {
    fn from(relation: CastRelation) -> Self {
        match relation {
            CastRelation::You => 0,
            CastRelation::Opponent => 1,
            CastRelation::Any => -1,
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CastRelation {
    #[doc(hidden)]
    pub fn matches(self, controller: Player, actor: Player) -> bool {
        self.matches_controller(controller == actor)
    }
    pub fn matches_controller(self, same: bool) -> bool {
        match self {
            Self::You => same,
            Self::Opponent => !same,
            Self::Any => true,
        }
    }
}

/// Continuous restrictions are not abilities granted to their subject.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CombatRestriction {
    pub subject: Subject,
    pub attack: bool,
    pub block: bool,
    pub unless: Option<StepGuard>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepGuard {
    /// Match the paid kicker fact on this exact live battlefield incarnation.
    SourceEnteredKicked(bool),
    SourceHasCounters,
    SourceKeyword {
        keyword: Keywords,
        present: bool,
    },
    OpponentControlsNoCounter(CounterKind),
    SourceUnprepared,
    ClassLevelAtLeast(u8),
    FirstCombatPhase,
    /// This player has never actually begun an extra turn in this game.
    NoExtraTurnBegunThisGame,
    SecondMainPhase,
    SourceSneakedThisTurn,
    UnsolvedLifeGainedAtLeast(u128),
    /// The exact battlefield source is unsolved and the enclosed condition holds.
    SourceUnsolved(&'static StepGuard),
    /// The exact battlefield source has the solved designation.
    SourceSolved,
    AnyPlayerCombatDamageAtLeast(u128),
    /// At least one player has lost this much life in total during this turn.
    AnyPlayerLifeLostAtLeast(u128),
    /// A creature or planeswalker an opponent controlled took excess damage this turn.
    OpponentPermanentDealtExcessDamageThisTurn,
    /// Trigger-time attachment relation; wrap the step event in When.
    AttachedControllerTurn,
    /// Trigger-time restriction for a player Aura, independent of who controls it.
    EnchantedPlayerTurn,
    /// The source is attached to an exact creature with positive effective toxic.
    AttachedCreatureHasToxic,
    AttachedCreatureHasGreatestPower,
    /// Joint settled damage fact, independent of the attachment at the time of damage.
    AttachedCreatureDealtNoCombatDamageToCreatureThisTurn,
    AttachedCreaturePowerAtLeast(i32),
    /// The enchanted Equipment currently has a creature bearer.
    EnchantedEquipmentHasCreature,
    /// At trigger time, another controlled creature has a permanent of this subtype attached.
    OtherControlledCreatureWithAttachedSubtype(&'static str),
    PermanentLeftBattlefieldThisTurn,
    PermanentPutIntoGraveyardThisTurn,
    /// A permanent with any of these types went from the battlefield to your graveyard.
    OwnedPermanentTypePutIntoGraveyardThisTurn(u16),
    /// A permanent actually moved from the battlefield to this player's hand.
    PermanentReturnedToYourHandThisTurn,
    /// Either player warped a spell or a nonland permanent left this turn.
    VoidActive,
    ArtifactEnteredThisTurn,
    /// A planeswalker actually entered under this controller during the current turn.
    PlaneswalkerEnteredThisTurn,
    /// An Equipment or Spacecraft permanent entered under this player this turn.
    EquipmentOrSpacecraftEnteredThisTurn,
    HeroEnteredOrAttackedThisTurn,
    PlayedFromOutsideOwnHandThisTurn,
    /// This player has neither cast a card nor played a land card from exile this turn.
    NoCardPlayedFromExileThisTurn,
    NoSpellCastFromOwnHandThisTurn,
    CastNoncreatureSpellThisTurn,
    CastManaValueAtLeastFourThisTurn,
    /// An opponent finished casting a spell with any of these effective colors.
    OpponentCastSpellWithAnyColorThisTurn(&'static [ChoiceColor]),
    CardExiledThisTurn,
    FaceDownCreatureEnteredThisTurn,
    OpponentHasMoreCardsInHand,
    ActiveHandEmpty,
    EitherHandEmpty,
    EachPlayerLifeAtMost(u16),
    ControlsGreatestArtifactManaValue,
    OpponentControlsMoreCreatures,
    ControlsPermanentSubtypeAny(&'static [&'static str]),
    ControlsCreatureWithStats {
        power: i32,
        toughness: i32,
    },
    ControlsOtherCreatureWithoutSubtype(&'static str),
    /// Require two disjoint groups among the controller's current creatures.
    ControlsCreaturesWithAndWithoutSubtype(&'static str),
    AnyPlayerControlsNoCreatures,
    ControlsGreatestCreaturePower,
    /// All creatures tied for greatest signed power must be ours.
    ControlsAllGreatestPowerCreatures,
    ControlsGreatestCreatureToughness,
    /// A creature this player controls has current power above its current base power.
    ControlsCreatureWithPowerAboveBase,
    OwnSourceAndNamedCreature(Card),
    OwnSourceAndNamedPermanent {
        partner: Card,
        kind: PermanentType,
    },
    SourceReceivedCounterThisTurn,
    SourceEnteredThisTurn(bool),
    /// A land entered under this player's control and their current land count is prime.
    LandEnteredAndPrimeLandCount,
    PutCounterOnCreatureThisTurn,
    /// A +1/+1 counter was placed on a permanent while controlled by this player.
    ReceivedPlusOneCounterOnPermanentThisTurn,
    YourTurn,
    /// The exact source card is still in the evaluating player's graveyard.
    SourceInYourGraveyard,
    /// At least one card in your graveyard is both colorless and a creature.
    ColorlessCreatureCardInYourGraveyard,
    YourMainPhase,
    YourCombatPhase,
    SourcePowerAtLeast(u16),
    SourceCreature,
    SourceNoncreature,
    /// Token status belongs to the physical object, independent of its copied characteristics.
    SourceNontoken,
    SourceToughnessAtMost(u16),
    Outlaw,
    Always,
    Attacked,
    /// This player hasn't declared a creature as an attacker this turn.
    DidNotAttackThisTurn,
    /// Historical declaration facts; one attacker may satisfy several subtypes.
    DeclaredAttackSubtypesAll(&'static [&'static str]),
    /// The exact source was declared an attacker during the current combat.
    SourceDeclaredAttackThisCombat,
    /// The exact source and at least this many other creatures attacked this combat.
    SourceDeclaredAttackWithOthersThisCombat(u16),
    /// The exact source incarnation was declared an attacker this turn.
    SourceAttackedThisTurn,
    /// The exact source incarnation was declared as an attacker or blocker this turn.
    SourceAttackedOrBlockedThisTurn,
    /// The exact source was declared as an attacker or blocker in this combat.
    SourceDeclaredAttackOrBlockThisCombat,
    CreatureDied,
    OpponentControlledCreatureDied,
    /// Either player actually discarded a card this turn.
    AnyPlayerDiscardedThisTurn,
    OpponentLostLife,
    OpponentLifeLostLessThan(u16),
    CommittedCrimeThisTurn,
    /// The source's current designation, or the one it had as it left the battlefield.
    SourceSaddled,
    /// Check the exact source or its last battlefield attachment status.
    SourceEnchantedOrEquipped,
    /// The exact source is still a battlefield creature with Equipment attached.
    SourceEquippedOnBattlefield,
    GainedLife,
    ScriedOrSurveilledThisTurn,
    LoyaltyAbilityActivatedThisTurn,
    NoPlaneswalkerLoyaltyActivatedThisTurn,
    OpponentNoncombatDamageLastTurn,
    /// The controller lost positive life during the immediately preceding turn.
    LostLifeLastTurn,
    OpponentLostLifeLastTurn,
    /// Another exact creature entered under this player’s control in the last actual turn.
    AnotherCreatureEnteredLastTurn,
    /// No player cast a spell in the preceding actual turn.
    NoSpellsCastLastTurn,
    /// At least one player cast two or more spells in the preceding actual turn.
    AnyPlayerCastAtLeastTwoSpellsLastTurn,
    /// The controller has taken no combat damage since their last completed turn.
    NoCombatDamageSinceLastOwnTurn,
    /// The controller had any actual positive gain or loss during the current turn.
    GainedOrLostLife,
    GainedAndLostLife,
    SourceTapped,
    /// Read current or last-known tapped status for the ability's exact source.
    SourceUntapped,
    /// The exact permanent's impending cost was paid and it has a time counter.
    ImpendingHasTimeCounters,
    Expression {
        value: StatValue,
        minimum: Option<i128>,
        maximum: Option<i128>,
    },
}

impl StepGuard {
    pub const fn at_most(value: StatValue, maximum: i128) -> Self {
        Self::Expression {
            value,
            minimum: None,
            maximum: Some(maximum),
        }
    }
    pub const fn exactly(value: StatValue, amount: i128) -> Self {
        Self::Expression {
            value,
            minimum: Some(amount),
            maximum: Some(amount),
        }
    }

    pub const fn at_least(value: StatValue, minimum: i128) -> Self {
        Self::Expression {
            value,
            minimum: Some(minimum),
            maximum: None,
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TriggerStep {
    Upkeep,
    Draw,
    Main1,
    Main2,
    MainPhases,
    BeginCombat,
    EndCombat,
    End,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DamageQualification {
    Any,
    EnteredBattlefieldThisTurn,
    PowerAboveBase,
    Modified,
    Counter,
    PlusOne,
    /// A positive effective toxic value in this damage event.
    Toxic,
    WithoutSubtype(&'static str),
    /// The dealer has all listed card types at the damage event.
    AllKinds(u16),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DamageSubject {
    /// A creature dealing damage to this trigger source's controller.
    CreatureToController,
    /// Damage from any source, combat or noncombat.
    AnySources,
    AnyNoncombatSources,
    ControlledNoncombatSources,
    /// Controlled battlefield sources with any of these effective subtypes at the event.
    ControlledSubtypes(&'static [&'static str]),
    ControlledLegendaryCreatures,
    ControlledFaceDownCreatures,
    Source,
    /// Damage from this permanent, with an intervening threshold for this individual player.
    SourceWithTurnDamageToPlayerAtLeast(u128),
    SourceOrControlledEnchantedCreature,
    SourceOrControlledInstantSorcerySpell,
    /// The exact dealer is this source or the creature it equips.
    SourceOrEquippedCreature,
    Attached,
    Creatures {
        filter: CreatureFilter,
        qualification: DamageQualification,
    },
}

impl DamageSubject {
    pub const YOUR_CREATURES: Self = Self::Creatures {
        filter: CreatureFilter::YOURS,
        qualification: DamageQualification::Any,
    };
}

/// Qualifying sources at the time they actually dealt damage to a permanent.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DamageHistorySource {
    Spell,
    Giant,
    Wizard,
}

/// Complete entry-time predicates over the post-event permanent.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryPredicate {
    SourceOr(&'static EntryPredicate),
    /// A permanent matching all specified properties. An empty type or
    /// subtype list imposes no condition on that property.
    Permanent {
        kinds: u16,
        subtypes: &'static [&'static str],
        tokens: Option<bool>,
    },
    /// The actual entrant is a creature with this effective rules name.
    CreatureNamed(&'static str),
    /// A creature whose effective colors at entry include this color.
    CreatureWithColor(ChoiceColor),
    ColorlessCreature,
    CreatureWithKeyword(Keywords),
    CreatureWithCounter(CounterKind),
    NonbasicLand,
    CreatureToughnessGreaterThanPower,
    CreaturePowerEqualsToughness,
    SourceChosenCreatureType,
    FaceDown,
    FaceDownCreature,
    NoncreatureNonland,
    Snow,
    LegendaryCreature,
    LegendarySubtype(&'static str),
    CreatureWithoutSubtype(&'static str),
    ArtifactManaValueAtLeast(u32),
    CreatureManaValueAtLeast(u32),
    CreatureManaValueAtMost(u32),
    CreaturePowerAtMost(i32),
    CreaturePowerAtLeast(i32),
    KindOrSubtype {
        kinds: u16,
        subtype: &'static str,
    },
}

impl EntryPredicate {
    pub const fn kinds(kinds: u16) -> Self {
        Self::Permanent {
            kinds,
            subtypes: &[],
            tokens: None,
        }
    }
    pub const fn subtypes(subtypes: &'static [&'static str]) -> Self {
        Self::Permanent {
            kinds: 0,
            subtypes,
            tokens: None,
        }
    }
    pub const fn nontoken(kinds: u16) -> Self {
        Self::Permanent {
            kinds,
            subtypes: &[],
            tokens: Some(false),
        }
    }
    pub const fn nontoken_subtypes(subtypes: &'static [&'static str]) -> Self {
        Self::Permanent {
            kinds: 0,
            subtypes,
            tokens: Some(false),
        }
    }
    pub const TOKEN: Self = Self::Permanent {
        kinds: 0,
        subtypes: &[],
        tokens: Some(true),
    };
    pub const CREATURE_TOKEN: Self = Self::Permanent {
        kinds: CREATURE_KIND,
        subtypes: &[],
        tokens: Some(true),
    };
    pub const NONTOKEN_EQUIPMENT: Self = Self::Permanent {
        kinds: ARTIFACT_KIND,
        subtypes: &["Equipment"],
        tokens: Some(false),
    };
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReturnDeathFilter {
    ControlledCreatureWithoutKeyword(Keywords),
    SourceNonDemon,
    SourceCounter {
        kind: CounterKind,
        minimum: u64,
    },
    SourceRevival,
    SourceWithoutCounter(CounterKind),
    SourceWithoutCounters,
    Creature(CastRelation),
    /// A creature going to the source controller's graveyard, regardless
    /// of which player controlled the creature on the battlefield.
    OwnedCreature,
    ControlledNontokenNonAngel,
    OpposingNontokenCreature,
    ControlledSubtype(&'static str),
}
/// How a returning card enters. Its identity comes from the target, source
/// or event, independently of who controls the resolving spell or ability.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReturnSpec {
    pub under_controller: bool,
    pub tapped: bool,
    pub counter: Option<(CounterKind, u64)>,
}

impl ReturnSpec {
    pub const OWNER: Self = Self {
        under_controller: false,
        tapped: false,
        counter: None,
    };
    pub const YOUR_CONTROL: Self = Self {
        under_controller: true,
        ..Self::OWNER
    };

    pub const fn tapped(mut self) -> Self {
        self.tapped = true;
        self
    }

    pub const fn with_counter(mut self, kind: CounterKind, amount: u64) -> Self {
        self.counter = Some((kind, amount));
        self
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReturnKind {
    WithoutAbilities,
    SkeletonWithoutAbilities,
    FlyingRobot,
    /// Return tapped under the resolving controller as a Treasure, retaining abilities.
    Treasure,
    Demon,
    Angel,
    AdditionalCreatureTypes(&'static [&'static str]),
    Characteristics(CharacteristicAddition),
    Revival,
    HeroFinality,
    Persist,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DepartureCounters {
    Unrestricted,
    Any,
    Kind(CounterKind),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DepartureSubject {
    Any,
    Other,
    /// "Another creature or a land" allows the source if it was a land.
    OtherOrSourceKinds(u16),
    Equipped,
    EnchantedOrEquipped {
        other: bool,
    },
    /// One trigger per departing object, regardless of how many Auras qualified.
    Enchanted {
        by_you: bool,
    },
    /// The exact permanent the observer was attached to immediately before the event.
    AttachedToSource,
    /// The exact attached permanent was historic immediately before departing.
    HistoricAttachedToSource,
    /// The departing permanent was an Aura or Equipment before the event.
    AuraOrEquipment,
    SelfOnly,
    Token,
    /// The departing permanent was owned by the source’s controller.
    OwnedBySourceController,
    /// Another permanent owned by the source's controller, regardless of who controlled it.
    OtherOwnedBySourceController,
    /// The departing permanent was owned by an opponent of the source controller.
    OwnedByOpponentOfSourceController,
    /// The source itself with the required counters, or another object that meets every filter.
    SelfOrOtherMatching,
}

/// Conditions evaluated immediately before a battlefield object moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DepartureRule {
    /// A union of qualifying permanent kinds. Zero allows all kinds.
    pub kinds: u16,
    /// Exclude a permanent with any of these effective pre-event kinds.
    pub excluded_kinds: u16,
    /// Each of these kinds must be present, e.g. both artifact and creature.
    pub required_kinds: u16,
    /// Any listed effective pre-event subtype. Empty accepts all subtypes.
    pub subtypes: &'static [&'static str],
    /// Exclude the departing permanent if it had this effective pre-event subtype.
    pub excluded_subtype: Option<&'static str>,
    pub legendary: bool,
    pub multicolored: bool,
    pub attacking: Option<bool>,
    /// All of these effective abilities must be present before the departure.
    pub keywords: Keywords,
    pub relation: CastRelation,
    pub subject: DepartureSubject,
    /// Actual destinations after replacement effects. Empty allows all destinations.
    pub destinations: &'static [Zone],
    pub nontoken: bool,
    /// Only a creature that was modified before the departure event.
    pub modified: bool,
    /// The object had face-down status immediately before it left.
    pub face_down: bool,
    pub counters: DepartureCounters,
    pub minimum_power: Option<i32>,
}

impl DepartureRule {
    pub const ANY: Self = Self {
        kinds: 0,
        excluded_kinds: 0,
        required_kinds: 0,
        subtypes: &[],
        excluded_subtype: None,
        legendary: false,
        multicolored: false,
        attacking: None,
        keywords: Keywords::NONE,
        relation: CastRelation::Any,
        subject: DepartureSubject::Any,
        destinations: &[],
        nontoken: false,
        modified: false,
        face_down: false,
        counters: DepartureCounters::Unrestricted,
        minimum_power: None,
    };

    pub const DIES: Self = Self {
        destinations: &[Zone::Graveyard],
        ..Self::ANY
    };

    pub const CREATURE_DIES: Self = Self {
        kinds: CREATURE_KIND,
        ..Self::DIES
    };
    pub const YOUR_CREATURE_DIES: Self = Self {
        relation: CastRelation::You,
        ..Self::CREATURE_DIES
    };
    pub const YOUR_PERMANENT_DIES: Self = Self {
        relation: CastRelation::You,
        ..Self::DIES
    };
    pub const YOUR_OTHER_PERMANENT_DIES: Self = Self {
        subject: DepartureSubject::Other,
        ..Self::YOUR_PERMANENT_DIES
    };
    pub const OPPOSING_CREATURE_DIES: Self = Self {
        relation: CastRelation::Opponent,
        ..Self::CREATURE_DIES
    };
    /// CR 303.4m and 700.4. An Aura refers to its exact host, even if
    /// a type change made the attachment illegal during resolution.
    pub const ENCHANTED_PERMANENT_DIES: Self = Self {
        subject: DepartureSubject::AttachedToSource,
        ..Self::DIES
    };
    /// CR 301.5a and 301.5f. “Equipped creature” requires a creature.
    pub const EQUIPPED_CREATURE_DIES: Self = Self {
        subject: DepartureSubject::AttachedToSource,
        ..Self::CREATURE_DIES
    };
    /// "When this permanent dies, if it was a creature..."
    pub const SELF_DIES_AS_CREATURE: Self = Self {
        subject: DepartureSubject::SelfOnly,
        ..Self::CREATURE_DIES
    };
    /// CR 700.7. "This creature or another creature you control" includes
    /// the source even after it loses the creature type. Counter conditions
    /// apply to either object. Type, power and token filters apply to the other.
    pub const SELF_OR_YOUR_CREATURE_DIES: Self = Self {
        subject: DepartureSubject::SelfOrOtherMatching,
        ..Self::YOUR_CREATURE_DIES
    };
    pub const OTHER_CREATURE_DIES: Self = Self {
        subject: DepartureSubject::Other,
        ..Self::CREATURE_DIES
    };
    pub const YOUR_OTHER_CREATURE_DIES: Self = Self {
        subject: DepartureSubject::Other,
        ..Self::YOUR_CREATURE_DIES
    };

    pub const fn nontoken(mut self) -> Self {
        self.nontoken = true;
        self
    }
}

/// Filter the creatures declared in this attack. Creatures entering
/// attacking are not part of the declaration.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttackerFilter {
    Any,
    PowerAtLeast(i32),
    Subtype(&'static str),
    WithoutSubtype(&'static str),
    ExceptPlaneswalkerSubtype(&'static str),
    Keywords(Keywords),
    AnyKeyword(Keywords),
    WithCounters,
    Suspected,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TriggerCondition {
    /// An instant or sorcery was revealed by this source's first-draw ability.
    RevealedFirstDraw,
    SelfMutates,
    ControlledCreatureMutates,
    /// Once per simultaneous group rolled by this ability's controller.
    YouRolledDice,
    /// Once per retained die whose unmodified upper face shows the given number.
    YouRolledNatural(u16),
    /// One printed ability observing either entry or an actual untapped-to-tapped change.
    SelfEntersOrBecomesTapped,
    /// A single ability slot, including when subject to a shared trigger limit.
    SelfEntersOrYouGainLife,
    /// One triggered ability on this permanent's entry or a new Aura spell targeting
    /// this permanent (front) or its enchanted creature (back).
    SelfEntersOrTargetedByAuraSpell {
        enchanted_creature: bool,
    },
    /// One packet for each controlled creature declared attacking or blocking.
    ControlledCreatureAttacksOrBlocks,
    /// Once per distinct declared blocker, regardless of its controller.
    AnyCreatureBlocks,
    /// Schedule-only ability that triggers only while a card from its exact cohort remains exiled.
    DelayedStepIfAnyExiledCards,
    /// The controller completed a positive scry, independently of cards bottomed.
    Scried,
    /// The controller completed a positive scry or surveil instruction.
    ScryOrSurveil,
    /// This exact face-up exiled card has this counter at the start of its owner's upkeep.
    ExiledWithCounterAtOwnersUpkeep(CounterKind),
    /// A white instant or sorcery spell caused its observer's controller to gain life.
    LifeGainedFromWhiteInstantSorcery,
    /// The controller completed one positive surveil.
    Surveilled,
    /// The controller completed their first positive surveil of this turn.
    FirstSurveilThisTurn,
    /// This source becomes monstrous. The event freezes the monstrosity value as X.
    SelfBecomesMonstrous,
    /// The source itself, or any creature its controller controls, becomes renowned.
    BecomesRenowned {
        source_only: bool,
    },
    /// The controller completed their first Investigate action this turn.
    FirstInvestigateThisTurn,
    ScryToBottom,
    /// The controller completed a qualifying bending action.
    BendsYou,
    /// This player’s declared attacker caused its own ability to trigger.
    OwnAttackerAbilityTriggered,
    /// A permanent entering caused another ability to trigger.
    PermanentEntryCausedAbilityToTrigger,
    /// One event for each completed proliferate, even when no object was chosen.
    #[allow(dead_code, reason = "Gated typed proliferate foundation")]
    Proliferated(CastRelation),
    /// First declaration in the turn whose signed creature-power total reaches this threshold.
    FirstAttackWithTotalPowerAtLeast(u16),
    PlayerAttacksWithAtLeast(u16),
    /// Pre-event observer and other permanent, with an actual owner-hand result.
    OtherControlledNonlandReturnedToOwnersHand,
    /// One event per simultaneous batch, using types immediately before departure.
    NoncreaturePermanentsReturnedToHand,
    /// Global target acquisition, not a cast-completion or self-target event.
    ControlledAbilityTargetsPlayerOrPermanent,
    /// Each other creature acquired as a target of an ability of a specified land you control.
    OtherCreatureTargetedByControlledLandAbility {
        name: &'static str,
    },
    ControlledCreatureTargetedByBackup,
    /// Any spell acquires a creature permanent controlled by this observer.
    ControlledCreatureTargetedBySpell,
    /// Your spell or ability acquired an opposing battlefield creature as a target.
    ControlledSpellOrAbilityTargetsOpposingCreature,
    /// Once per controlled creature of the specified subtype becoming a target.
    ControlledCreatureSubtypeTargeted(&'static str),
    /// One trigger per controlled permanent with any of the specified creature
    /// types newly targeted by an instant or sorcery spell, including a copy.
    ControlledTypeTargetedByInstantSorcery(&'static [CreatureType]),
    OpponentTargetsControlledCreatureOrSpell,
    /// An opponent's spell or ability acquires a controlled creature permanent.
    OpponentTargetsControlledCreature,
    /// An opponent's spell acquires a distinct controlled creature with this counter.
    OpponentSpellTargetsControlledCreatureWithCounter(CounterKind),
    /// One event for each distinct controlled permanent acquired as a target.
    OpponentTargetsControlledPermanent,
    /// An opposing spell or ability newly targets a permanent you control with this subtype.
    OpponentTargetsControlledPermanentOfSubtype(&'static str),
    /// One opposing spell or ability newly acquired this controlled creature.
    OpponentTargetsControlledCreatureOfSubtype(&'static str),
    /// Opposing stack object targets this controller or a different permanent they control.
    OpponentTargetsController,
    OpponentTargetsControllerOrPermanents,
    OpponentTargetsControllerOrOtherPermanent,
    /// A completed cast used at least one mana unit from this exact permanent.
    SpellCastUsingSourceMana(CastFilter),
    /// Each completed instant or sorcery cast or each new copy put onto the stack.
    InstantSorceryCastOrCopied(CastRelation),
    /// The physical source spell itself was cast; stack copies never dispatch it.
    SelfCast,
    /// This spell's actual kicked cast, observed from the stack.
    SelfCastKicked,
    /// The printed ranged sacrifice cost of this spell actually sacrificed one or more objects.
    SelfCastAfterRangedSacrifice,
    /// The source was cast as a spell or was declared as an attacker.
    SelfCastOrAttacks,
    /// The controller actually activates an ability of a creature permanent.
    CreatureAbilityActivated,
    /// A mana ability of the exact permanent resolved.
    ManaAbilityResolved,
    /// This source's controller tapped it for mana and its primary ability produced mana.
    SelfTappedForMana,
    /// A nonbasic land's mana ability with a tap-symbol cost produced mana.
    NonbasicLandTappedForMana,
    /// Once per actual activation with at least one creature or player target.
    AbilityActivatedTargetingCreatureOrPlayer,
    /// The controller completed a ninjutsu activation from hand.
    NinjutsuActivated,
    /// The controller activated this exact permanent's outlast ability.
    SelfOutlastActivated,
    /// A boast ability completed activation, by the indicated player.
    BoastActivatedBy(CastRelation),
    /// The controller activated a nonmana ability.
    NonmanaAbilityActivated,
    /// Each completed nonmana activation by the specified player, in any legal origin.
    NonmanaAbilityActivatedBy(CastRelation),
    /// Each completed nonmana activation of a battlefield source with any of these effective types.
    NonmanaBattlefieldAbilityActivatedBy {
        relation: CastRelation,
        kinds: u16,
    },
    /// An opposing cast or activation whose effective source name matches the
    /// nonland card name chosen as this exact permanent entered.
    OpponentCastsOrActivatesChosenName,
    OpponentCastsChosenName,
    /// An opponent commits a spell of these types sharing a name with a card in their graveyard.
    OpponentCastsMatchingOwnGraveyardName {
        kinds: u16,
    },
    EnchantedPlayerCastsChosenName,
    EnchantedPlayerCastsNonfirstOrCopiesSpell,
    /// A committed exhaust activation, including mana abilities.
    ExhaustAbilityActivated,
    /// Source-independent next nonmana exhaust activation until cleanup.
    DelayedExhaustAbilityActivated,
    /// One registration consumed by a committed instant, sorcery or loyalty activation.
    DelayedInstantSorceryOrLoyalty,
    /// Template dispatched only by an owned delayed target-event registration.
    DelayedTargetEvent,
    /// Recheck attachment and the recipient's controller on resolution.
    DelayedTargetControlLostWhileAttached,
    /// The source's pre-event controller lost control of a permanent.
    OpponentTakesPermanent,
    /// A controlled Aura attaches to an opposing nonland with at most the Aura's mana value.
    ControlledAuraAttachesToOpponentNonland,
    /// The observer controls both the Aura and its creature recipient.
    ControlledAuraAttachesToControlledCreature,
    /// An Aura of any controller became attached to this exact permanent.
    AuraAttachesToSource,
    /// This permanent becomes attached to the exact event creature.
    SelfBecomesAttachedToCreature,
    /// Use the permanent’s exact former attachment as the untargeted event object.
    SelfBecomesUnattachedFromPermanent,
    /// This permanent was sacrificed by its controller while casting a spell with emerge.
    SelfSacrificedDuringEmergeCast,
    /// The controller committed an activation of a loyalty ability.
    LoyaltyAbilityActivated,
    /// The controller completed a loyalty activation of a planeswalker of this subtype.
    LoyaltyAbilityActivatedOfPlaneswalkerSubtype(&'static str),
    /// The controller completed any activation of a planeswalker of this subtype.
    AbilityActivatedOfPlaneswalkerSubtype(&'static str),
    /// Committed loyalty activation paid at least this many loyalty counters.
    LoyaltyAbilityActivatedRemoving(u64),
    /// An opponent committed a loyalty activation.
    OpponentLoyaltyAbilityActivated,
    /// One or more physical cards leave your graveyard together. Zero accepts all kinds.
    CardsLeaveGraveyard(u16),
    /// One batch exiling physical cards from your graveyard, counted once per card.
    CardsExiledFromYourGraveyard,
    /// One physical-card batch from either battlefield or graveyard to exile.
    CardsExiledFromBattlefieldOrGraveyard,
    /// One or more physical cards entered exile from any zone in the same event.
    CardsPutIntoExile,
    /// One trigger per actual creature CARD departing its owner's graveyard.
    CreatureCardLeavesYourGraveyard,
    /// One trigger per creature card departing an opponent’s graveyard.
    CreatureCardLeavesOpponentGraveyard,
    /// One post-event batch of creature cards entering the controller's graveyard.
    CreatureCardsEnterYourGraveyard,
    /// One trigger for each matching physical card, including simultaneous arrivals.
    CreatureCardEntersYourGraveyard,
    /// One trigger per actual creature card entering an opponent's graveyard from any zone.
    CreatureCardEntersOpponentGraveyard,
    /// One post-move trigger for each physical card entering a related player's graveyard.
    CardEntersGraveyard(CastRelation),
    /// One simultaneous batch of physical creature cards arriving in any graveyards.
    CreatureCardsEnterAnyGraveyard,
    /// Each physical creature card, without counting an arrival from the battlefield.
    CreatureCardEntersAnyGraveyardExceptFromBattlefield,
    /// Each physical land arriving in your graveyard, even within a batch.
    LandCardEntersYourGraveyard,
    /// A whole event batch put one or more owned permanent cards into a graveyard.
    PermanentCardsEnterYourGraveyard,
    /// A separate trigger for each permanent card moved from your library to your graveyard.
    PermanentCardEntersYourGraveyardFromLibrary,
    /// One printed ability with pre-departure creature deaths and post-move library arrivals.
    CreatureDiesOrCreatureCardEntersGraveyardFromLibrary,
    /// One occurrence for a simultaneous batch of land cards from your library.
    LandCardsEnterYourGraveyardFromLibrary,
    /// One occurrence for a simultaneous batch of creature cards from your library.
    CreatureCardsEnterYourGraveyardFromLibrary,
    /// One trigger per simultaneous library-to-graveyard event, regardless of type.
    CardsEnterYourGraveyardFromLibrary,
    /// This exact physical card entered the graveyard from a library.
    SelfEntersGraveyardFromLibrary,
    LandCardsEnterYourGraveyard,
    /// The first actual batch putting owned land cards into your graveyard this turn.
    FirstLandCardsEnterYourGraveyard,
    /// One trigger for a batch exiling controlled creatures or cards from your graveyard.
    ControlledCreaturesOrGraveyardCardsExiled,
    /// This permanent was exiled from the battlefield while its controller
    /// was activating a craft ability.
    SelfExiledWhileCrafting,
    ReturnDeath(ReturnDeathFilter),
    /// Delayed ability carried by a produced mana unit, independent of its source.
    ManaSpentForSpell,
    /// Explicit printed source zone; legacy events keep their existing origins.
    InZone {
        zone: TargetZone,
        event: &'static TriggerCondition,
    },
    /// Historical lore threshold crossing; never a live resolution recheck.
    Chapter {
        number: u16,
    },
    ManaSpentBelowValue(&'static TriggerCondition),
    ManaSpentAboveSourcePower(&'static TriggerCondition),
    TreasureManaSpent(&'static TriggerCondition),
    /// The actual cast paid mana from a snow source matching a color of the spell.
    SnowManaMatchingSpellColor(&'static TriggerCondition),
    /// Require actual mana spent from sources that produced it as creatures.
    CreatureManaSpent {
        minimum: std::num::NonZeroU64,
        event: &'static TriggerCondition,
    },
    ManaSpent {
        minimum: u64,
        increment: bool,
        event: &'static TriggerCondition,
    },
    /// Immutable Equipment program, with the exact recipient as ability source.
    Granted(&'static TriggerCondition),
    /// An ability written inside a token-creation effect. It functions on a copy recipient.
    CopiedTemplate(&'static TriggerCondition),
    SelfAttacksWhileSaddled,
    SelfEntersOrAttacksWhileSaddled,
    SelfSaddledFirst,
    /// A Crew ability of this exact permanent resolved, even if already a creature.
    SelfBecomesCrewed {
        first_each_turn: bool,
    },
    /// The exact physical card acquired the plotted designation in exile.
    SelfBecomesPlotted,
    /// This creature was tapped to pay a committed Crew or Saddle cost.
    SelfCrewsOrSaddles,
    /// This creature was tapped to pay the committed Crew cost of a Vehicle.
    SelfCrewsVehicle,
    SelfPaysTeamwork,
    /// A paid promise belongs to this actual cast-to-battlefield entry event.
    SelfGiftEnters,
    /// You give the paid gift as a spell or its Gift entry trigger resolves.
    GiftGiven,
    SelfEntersIfCast,
    /// Linked to an "escapes with" entry replacement (CR 702.138c).
    SelfEntersEscaped,
    /// Only a completed cast using this card's madness cost qualifies.
    SelfEntersMadnessPaid,
    /// This entrant was actually cast by the trigger's controller.
    SelfEntersIfCastByController,
    /// This entrant was cast by the trigger's controller during their main phase.
    SelfEntersIfCastDuringOwnMainPhase,
    SelfEntersIfCastFromOwnHand,
    /// The entrant is the exact spell this player cast at this ordinal this turn.
    SelfEntersIfCastOrdinal(u64),
    ControlledSubtypeEntersIfCastByController(&'static str),
    /// The incoming object itself moved from a graveyard.
    SelfEntersFromGraveyard,
    /// The incoming permanent’s controller owned the card in its former graveyard.
    SelfEntersFromYourGraveyard,
    SelfEntersFromYourHand,
    /// One event for each creature entering from this player's graveyard under any controller.
    CreatureEntersFromYourGraveyard,
    /// The permanent spell was cast from the ability controller's graveyard.
    SelfEntersIfCastFromYourGraveyard,
    /// The entrant moved from the ability controller's graveyard or that player cast it from there.
    SelfEntersFromOrCastFromYourGraveyard,
    /// Each creature entering from your graveyard or resolving after you cast it from there.
    CreatureEntersFromOrCastFromYourGraveyard,
    SelfEntersWithWebSlinging,
    /// The opponent declined Tribute for this exact entry (CR 702.104).
    SelfEntersTributeUnpaid,
    SelfEntersIfCastWithRevealedOrControlledSubtype,
    SelfEvokedEnters,
    /// The selected alternative cost belongs to this exact spell or spell copy.
    SelfSpectacleEnters,
    /// Entry of the exact permanent spell whose surge alternative was selected.
    SelfSurged,
    /// One event for qualifying actual colored mana, independent of symbols in the cost.
    SelfEntersSameColorManaSpent(u32),
    SelfEntersManaSpent {
        color: u8,
        minimum: u32,
    },
    Foraged,
    FoodsSacrificed,
    SelfExploits,
    ControlledCreatureExploitsNontoken,
    Reflexive,
    /// A cast-event qualification, not an intervening-if resolution guard.
    DuringOpponentsTurn(&'static TriggerCondition),
    /// Cast-event origin qualification, independent of spell payment method.
    CastFromHand(&'static TriggerCondition),
    /// This cast originated in exile, as recorded at announcement.
    CastFromExile(&'static TriggerCondition),
    /// The cast originated in the caster's own graveyard.
    CastFromOwnGraveyard(&'static TriggerCondition),
    /// The cast originated in the caster's own library, regardless of permission.
    CastFromOwnLibrary(&'static TriggerCondition),
    /// A spell cast or land played from a zone other than the actor's own hand.
    PlayFromOutsideOwnHand(&'static TriggerCondition),
    /// One event for each committed spell or ability with an opposing target.
    CommittedCrime,
    OncePerTurn(&'static TriggerCondition),
    /// Trigger only once for this exact source incarnation and ability.
    OncePerIncarnation(&'static TriggerCondition),
    /// Qualification checked only when the event occurs.
    When {
        guard: StepGuard,
        event: &'static TriggerCondition,
    },
    /// Must hold both at trigger time and when the ability resolves.
    InterveningIf {
        guard: StepGuard,
        event: &'static TriggerCondition,
    },
    CardDrawn {
        relation: CastRelation,
        ordinal: Option<u64>,
    },
    /// The controller’s first actual draw in each of their draw steps.
    FirstCardDrawnInOwnDrawStep,
    /// The controller completed a discovery, even if no card qualified.
    DiscoveredYou,
    /// The related player caused an exact battlefield permanent to become solved.
    CaseSolved(CastRelation),
    /// Completion of a library search, including a search that finds no card.
    LibrarySearched {
        relation: CastRelation,
    },
    /// This exact permanent has actually changed to the specified Class level.
    BecomesClassLevel(u8),
    SelfDiscarded,
    SelfDiscardedByOpponentEffect,
    SelfCycled,
    /// The controller committed an actual embalm or eternalize activation.
    ActivatedEmbalmOrEternalize,
    /// A cycling activation by the controller. A battlefield observer
    /// necessarily sees another object, even after a prior zone change.
    Cycled {
        first_each_turn: bool,
    },
    /// The controller's first nonempty simultaneous discard batch this turn.
    FirstDiscardEachTurn,
    /// The holder's madness replacement exiled this exact discarded card.
    Madness,
    Discarded {
        relation: CastRelation,
        one_or_more: bool,
    },
    /// One trigger for each publicly classifiable discard matching the subtype or disturb.
    DiscardedSubtypeOrDisturb(&'static str),
    /// One trigger per actual discard of a card of any specified kind.
    DiscardedKinds {
        relation: CastRelation,
        kinds: u16,
    },
    /// One trigger per discard with known characteristics and none of these kinds.
    DiscardedExcludingKinds {
        relation: CastRelation,
        excluded: u16,
    },
    /// One event for one or more discarded cards with none of these kinds.
    DiscardedOneOrMoreExcludingKinds {
        relation: CastRelation,
        excluded: u16,
    },
    /// One event for one or more discarded cards with any of the specified kinds.
    DiscardedKindsOneOrMore {
        relation: CastRelation,
        kinds: u16,
    },
    Ward,
    /// The first spell or ability its controller has targeted this exact permanent with this turn.
    FirstTargetedByController,
    FirstTargetedByEitherPlayer,
    SelfTargeted {
        relation: CastRelation,
        spells_only: bool,
    },
    /// One occurrence per simultaneous positive damage event by this exact source.
    SourceDealtDamage,
    SourceDealtDamageAtLeast(u128),
    /// An instant or sorcery spell you control damages its sole distinct target,
    /// which must be a creature. The amount is the actual damage dealt to it.
    ControlledSpellDamagesSoleCreatureTarget,
    /// An instant or sorcery spell you control dealt actual damage to an opponent or Battle.
    ControlledInstantSorceryDamagesOpponentOrBattle,
    /// One event per damaged opponent, with the post-prevention amount.
    ControlledInstantSorceryDamagesOpponent,
    /// One opposing player damaged by your instant or sorcery spell or your
    /// planeswalker of the specified color, including a combat damage event.
    ControlledColorSpellOrPlaneswalkerDamagesOpponent(ChoiceColor),
    /// Once per controlled spell that deals positive damage in a simultaneous event.
    ControlledSpellDealsDamage,
    /// Once per controlled instant or sorcery spell dealing positive damage in a batch.
    ControlledInstantSorceryDealsDamage,
    /// Per damaged creature. An empty slice accepts all creatures, otherwise at least one subtype must match.
    SourceDealtDamageToCreature {
        any_subtype: &'static [&'static str],
    },
    /// One occurrence per simultaneous batch in which this exact source
    /// dealt positive damage to one or more creatures.
    SourceDealtDamageToOneOrMoreCreatures,
    /// Once per simultaneous combat damage event, regardless of blocker count.
    SourceDealtCombatDamageToOneOrMoreBlockers,
    /// One event per exact planeswalker this source deals actual damage to.
    SourceDealtDamageToPlaneswalker,
    SourceDealtCombatDamage,
    /// One event per creature this source dealt positive combat damage to.
    SourceDealtCombatDamageToCreature,
    SourceCombatDamagePlayerOrPlaneswalker,
    /// One occurrence per player or Battle this creature damages in a combat damage event.
    SourceCombatDamagePlayerOrBattle,
    /// One occurrence per player or Battle damaged by controlled creatures of this subtype.
    ControlledCombatDamageCohort(&'static str),
    /// One occurrence per simultaneous event, combining all the attached
    /// creature's positive combat and noncombat damage.
    AttachedDealtDamage,
    AttachedDealtCombatDamage,
    /// One event per creature the bearer dealt positive combat damage to.
    AttachedDealtCombatDamageToCreature,
    /// One occurrence per player or Battle damaged by this attachment's creature.
    AttachedDealtCombatDamageToPlayerOrBattle,
    /// One occurrence per player damaged by this attachment's creature.
    AttachedDealtCombatDamageToPlayer,
    ControlledCreatureCombatDamageOwnTurn,
    /// One event per controlled creature and exact planeswalker dealt combat damage.
    ControlledCreatureCombatDamagesPlaneswalker,
    /// One event per controlled creature with deathtouch and exact planeswalker it damages.
    ControlledDeathtouchCreatureDamagesPlaneswalker,
    /// One event per controlled deathtouch creature and damaged player or planeswalker.
    ControlledDeathtouchCreatureDamagesPlayerOrPlaneswalker,
    DamagedCreatureDies,
    /// Historical placement event: before < threshold <= after. Never a live recheck.
    CounterThresholdCrossed {
        kind: CounterKind,
        threshold: u64,
    },
    StateControllerLacksLegendarySubtype(&'static str),
    /// No permanent controlled by this ability's bearer has a counter of this kind.
    StateControllerLacksPermanentWithCounter(CounterKind),
    StateCounterAtLeast {
        kind: CounterKind,
        minimum: u64,
    },
    /// One occurrence per damaged creature in a simultaneous actual damage batch.
    /// Once for actual positive damage to this exact source in a completed batch.
    SelfDamaged,
    /// Only positive combat damage actually received by this exact permanent, once per batch.
    SelfCombatDamaged,
    /// Sum actual damage dealt to this exact permanent in one damage event.
    SelfDamagedAtLeast(u16),
    /// Once per exact source that actually dealt positive damage to this permanent in the batch.
    SelfDamagedBySource,
    /// The same per-source event, tracking the exact dealer's live or last-known controller.
    SelfDamagedBySourceTrackController,
    /// Once per opposing source and distinct damaged recipient among you and your permanents.
    OpposingSourceDamagesYouOrControlledPermanent,
    /// The creature this source is attached to was actually dealt damage.
    AttachedCreatureDamaged,
    CreatureDamaged {
        relation: CastRelation,
    },
    /// One occurrence per damaged permanent, including planeswalkers and battles.
    PermanentDamaged {
        relation: CastRelation,
    },
    /// An actual controlled-source noncombat hit matches a creature's toughness.
    ControlledNoncombatDamageMatchesCreatureToughness,
    /// Once per completed damage batch with one or more excess noncombat hits.
    ExcessNoncombatDamageToCreatures {
        relation: CastRelation,
    },
    /// Once for each creature or planeswalker dealt excess damage in this batch.
    /// A nonempty history filter requires an earlier or simultaneous hit by the
    /// observer's controller from at least one of the listed source kinds.
    ExcessDamageToCreatureOrPlaneswalker {
        relation: CastRelation,
        noncombat_only: bool,
        damage_history: &'static [DamageHistorySource],
    },
    PlayerDamaged {
        subject: DamageSubject,
        combat_only: bool,
        opponent_only: bool,
        one_or_more: bool,
    },
    /// One occurrence per actual damage batch to the exact enchanted player.
    AttachedPlayerDamaged,
    /// Each creature that deals combat damage to the attached player.
    CreatureDealsCombatDamageToEnchantedPlayer,
    /// One combat damage batch to this observer's controller. EventPlayer is the attacker.
    CombatDamageToController,
    LifeLost {
        relation: CastRelation,
    },
    /// This controller’s first actual life loss event this turn, including payments.
    FirstLifeLostThisTurn,
    /// A positive life payment, distinct from damage or incidental life loss.
    LifePaid {
        relation: CastRelation,
    },
    /// Match the actual life loss after replacements and simultaneous damage.
    LifeLostExactly {
        relation: CastRelation,
        amount: u16,
    },
    /// One occurrence per actual gain or loss by this ability's controller on their turn.
    LifeGainedOrLostOwnTurn,
    /// The placing player controls this observer; the other creature may belong to either player.
    OtherCreatureCounterPlacedByYou {
        kind: CounterKind,
    },
    /// One event per battlefield recipient; the placing player controls this observer.
    CounterPlacedByYou {
        kind: CounterKind,
        filter: CountFilter,
    },
    /// One event for the whole simultaneous placement, across all recipients and kinds.
    /// One positive placement event per controlled creature, independent of placer/kind.
    /// `first_only` freezes whether this was its first placement event this turn.
    ControlledCreatureCountersPlaced {
        first_only: bool,
    },
    /// A positive placement of this kind on a controlled creature by any player.
    ControlledCreatureCounterPlaced(CounterKind),
    /// A positive placement of this kind on another controlled creature by any player.
    OtherControlledCreatureCounterPlaced(CounterKind),
    /// Each distinct creature the ability's controller controls in an actual fight.
    ControlledCreatureFights,
    /// Once for each controlled permanent that actually receives positive
    /// +1/+1 counters, including as it enters.
    ControlledPermanentPlusOneCountersPlaced,
    /// One simultaneous placement of loyalty counters on planeswalkers you control.
    LoyaltyPlacedOnControlledPlaneswalkers,
    /// Actual loyalty removed from this exact battlefield permanent.
    SelfLoyaltyCountersRemoved,
    /// One event per simultaneous positive placement of this kind on one or more
    /// controlled permanents with the given subtype, regardless of who placed it.
    CounterBatchOnControlledSubtype {
        kind: CounterKind,
        subtype: &'static str,
    },
    CounterBatchPlacedByYou {
        kind: CounterKind,
        filter: CountFilter,
    },
    /// One trigger per qualifying recipient in a placement event, irrespective of counter kinds.
    CounterPlacedByYouOnControlledSubtypes {
        subtypes: &'static [&'static str],
    },
    /// Once per permanent or player on whom the observer placed positive counters.
    CountersPlacedOnRecipientByYou,
    /// One trigger per completed positive placement of this kind on the controller.
    PlayerCountersReceived(PlayerCounterKind),
    CreatureCountersPutByYou,
    /// Self enters, or another nontoken permanent of this subtype dies under your control.
    SelfEntersOrOtherControlledNontokenSubtypeDies(&'static str),
    OtherCreatureCountersAdded {
        kind: CounterKind,
        excluded_subtype: &'static str,
    },
    /// A separate trigger for every individual counter actually placed, including on entry.
    SelfEachCounterAdded(CounterKind),
    SelfCountersAdded {
        kind: CounterKind,
        controller_only: bool,
    },
    /// The first actual placement of this counter kind on the exact incarnation this turn.
    /// Earlier placements count even while this ability is absent or suppressed.
    FirstSelfCountersAddedThisTurn {
        kind: CounterKind,
    },
    /// Per other controlled permanent, the turn's first actual placement of
    /// this counter kind on that exact object by either player.
    FirstOtherControlledPermanentCountersAddedThisTurn {
        kind: CounterKind,
    },
    LifeGained {
        first_only: bool,
        own_turn: bool,
    },
    Sacrificed {
        filter: SacrificeFilter,
        own_turn: bool,
    },
    /// An opponent sacrifices a permanent matching its pre-departure characteristics.
    SacrificedByOpponent {
        filter: SacrificeFilter,
    },
    /// A single ability watching each payment, including sacrifices by a nonowner.
    NontokenSacrificedOrPermanentDiscarded(CastRelation),
    /// Either player sacrifices a permanent matching its pre-departure characteristics.
    SacrificedByAny {
        filter: SacrificeFilter,
    },
    CreatureDiesWithMaximumStat {
        relation: CastRelation,
        maximum: i32,
    },
    CreatureDiesWithPowerGreaterThanSource,
    /// Compare only the departing creature's signed last-known toughness.
    CreatureDiesWithMaximumToughness {
        relation: CastRelation,
        maximum: i32,
    },
    CreatureDiesWithMinimumToughness {
        relation: CastRelation,
        minimum: i32,
    },
    /// The step and whose turn it is. Use When for event-time checks or
    /// InterveningIf for a condition checked again at resolution.
    AtStep {
        step: TriggerStep,
        relation: CastRelation,
    },
    /// Require an exact remaining linked exile at trigger time and at resolution.
    AtStepWithLinkedExile {
        step: TriggerStep,
        relation: CastRelation,
    },
    /// A registered next-spell callback, never a passive battlefield observer.
    DelayedSpellCastSourcePower,
    /// Source-independent one-shot callback for the next spell of any type.
    DelayedSpellCastAny,
    /// Source-independent one-shot callback for the next spell with this effective subtype.
    DelayedSpellCastSubtype(&'static str),
    /// Source-independent one-shot callback for the next creature spell.
    DelayedSpellCastCreature,
    /// One-shot callback for a committed instant or sorcery cast from the caster's own hand.
    DelayedInstantSorceryCastFromOwnHand,
    /// One-shot callback for a committed instant or sorcery cast at or below this value.
    DelayedInstantSorceryCastManaValueAtMost {
        maximum: u64,
    },
    /// The controller played a land as a special action or committed a spell cast.
    SpellCastOrLandPlayed,
    /// A related player played a land or committed a spell cast.
    SpellCastOrLandPlayedBy(CastRelation),
    /// Intervening-if condition on the played land or cast spell and this source’s linked cards.
    SpellCastOrLandPlayedSharingLinkedType(CastRelation),
    /// A land played or spell cast by you was exiled with this linked ability.
    PlayCardExiledWithSource,
    /// The controller spends their Nth unit of mana casting spells this turn.
    Expend(u64),
    /// Capture the number of modes chosen for the controller's committed spell.
    ModalSpellCastByYou,
    /// One event when a player chooses one or more modes for a spell or ability.
    FaceDilemma(CastRelation),
    /// The controller's first spell of any listed kind, or first spell of the
    /// chosen creature type excluding the spell this exact source entered from.
    FirstSpellKindOrOtherCreatureType {
        kinds: u16,
        subtype: &'static str,
    },
    /// A spell or ability controlled by the observer actually countered a spell.
    ControlledStackItemCounteredSpell,
    SpellCast {
        relation: CastRelation,
        filter: CastFilter,
        ordinal: Option<u64>,
    },
    /// Compare the cast mana value to the source's counter total plus this offset
    /// when the spell is cast and again when the triggered ability resolves.
    SpellCastMatchingSourceCounters {
        relation: CastRelation,
        kind: CounterKind,
        offset: u64,
    },
    /// The spell matches the source’s counter count when cast.
    SpellCastMatchingInitialSourceCounters {
        relation: CastRelation,
        kind: CounterKind,
    },
    SelfEnters,
    Backup,
    /// Trigger only if this exact permanent entered the battlefield untapped.
    SelfEntersUntapped,
    /// Follows ownership even when another player controls the commander.
    OwnedCommanderEntersOrAttacks,
    SelfEntersOrTransforms,
    CreaturesFromGraveyardEnterYou {
        other: bool,
    },
    /// One event for a simultaneous batch with any nontoken creature that
    /// enters directly from exile or resolves after being cast from exile.
    NontokenCreaturesEnterFromExile,
    /// Each permanent that moves directly from the given zone under your control.
    ControlledPermanentEntersFrom(Zone),
    /// The exact source and/or other controlled nontoken creatures enter together.
    /// None of the qualifying entrants were cast using mana.
    CreaturesEnterYouWithoutManaSpent,
    SelfTransforms,
    /// An existing public day or night designation changed to the other one.
    DayNightChanged,
    /// A dungeon room template. Only movement of its owner's marker queues it.
    DungeonRoom,
    DungeonCompleted,
    /// Each controlled permanent that transforms and has the specified resulting subtype, if any.
    ControlledPermanentTransforms {
        subtype: Option<&'static str>,
    },
    /// Each controlled permanent that becomes a non-Human creature by transforming.
    ControlledNonHumanCreatureTransforms,
    /// The creature attached to the source at the start of an actual transform event.
    EquippedCreatureTransforms,
    /// Each controlled permanent that transforms in either direction or enters transformed.
    ControlledPermanentTransformsOrEntersTransformed,
    SelfOffspring,
    SelfKicked,
    SelfKickedAtLeast(u8),
    /// Linked triggered half of an instance of enlist.
    EnlistBonus,
    /// This exact creature paid one instance of its enlist cost.
    SelfEnlists,
    CreatureExploresYou,
    // Only the gated observer fixture currently constructs these triggers.
    #[cfg_attr(not(test), allow(dead_code))]
    SelfTurnedFaceUp,
    SelfEntersOrTurnsFaceUp,
    /// Each controlled entrant matching the entry predicate, or each controlled
    /// permanent of the specified subtype immediately after it turns face up.
    FilteredEntersOrTurnsFaceUpYou {
        entry: EntryPredicate,
        other_on_entry: bool,
        face_up_subtype: &'static str,
    },
    #[cfg_attr(not(test), allow(dead_code))]
    PermanentYouControlTurnedFaceUp,
    AnyPermanentTurnedFaceUp,
    SelfOrControlledCreatureTurnedFaceUp,
    /// Includes the source. The turned-up permanent must be a creature
    /// immediately after the event and again when the trigger resolves.
    ControlledPermanentTurnedFaceUpIfCreature,
    /// Another controlled creature turned face up. It must be a creature at the
    /// status change and when this trigger resolves.
    OtherControlledCreatureTurnedFaceUp,
    YouTurnPermanentFaceUp,
    FaceDownPermanentEntersOrTurnsUpYou,
    YouManifestDread,
    YouForetell,
    CreatureExploresCardYou {
        land: bool,
    },
    SelfBargained,
    SelfEvidence,
    EvidenceCollected,
    /// Historical departure condition; queued only if the frozen source had counters.
    SelfDiesWithCounters,
    /// Historical threshold on this permanent immediately before its death.
    SelfDiesWithCounterAtLeast {
        kind: CounterKind,
        minimum: u64,
    },
    SelfDies,
    SelfDiesWithPowerAtLeast(i128),
    /// Token status is immutable for an incarnation, including through source LKI.
    SelfNontokenEnters,
    SelfLeaves,
    BattlefieldDeparture(DepartureRule),
    /// One trigger per simultaneous group with any matching actual departure.
    BattlefieldDepartureBatch(DepartureRule),
    /// Uses the opposing controller's maximum power before the whole departure.
    OpponentHighestPowerCreatureDies,
    /// The dying creature was blocking this exact permanent immediately before departure.
    CreatureBlockingSourceDies,
    /// The linked battlefield incarnation leaves, regardless of its current types.
    ChosenCreatureLeaves,
    /// The opponent selected by this face's as-transform ability loses the game.
    ChosenPlayerLosesGame,
    SelfEntersOrDies,
    SelfAttacks,
    SelfAttacksBattle,
    /// Capture the actual defending player for this exact attack declaration.
    SelfAttacksDefendingPlayer,
    /// Intervening condition using the same defender at declaration and resolution.
    SelfAttacksUnlessDefenderControlsCreatureSubtype(&'static str),
    /// Check all permanents of the defending player, including noncreature Kindred.
    SelfAttacksUnlessDefenderControlsSubtypes(&'static [&'static str]),
    /// Declare this creature attacking a player whose life is highest, including ties.
    SelfAttacksPlayerWithMostLife,
    /// Intervening equipped clause, with exact source-departure quantities.
    SelfAttacksIfEquipped,
    SelfAttacksOrBlocks,
    /// Once when this exact creature is declared as a blocker.
    SelfBlocks,
    /// One trigger for each attacker with this effective ability that the source blocks.
    SelfBlocksCreatureWithKeyword(Keywords),
    /// One event for each attacking creature this exact blocker was declared against.
    SelfBlocksCreature,
    /// One event for each opposing creature paired with this source by a block.
    SelfBlocksOrBecomesBlockedByCreature,
    /// Test the opposing creature's keyword at the moment this pair forms.
    SelfBlocksOrBecomesBlockedByCreatureWithKeyword(Keywords),
    /// Check the other creature's color at the instant this block pair forms.
    SelfBlocksOrBecomesBlockedByCreatureWithoutColor(ChoiceColor),
    /// One event for each equipped creature in a block pair with this source.
    SelfBlocksOrBecomesBlockedByEquippedCreature,
    /// One event for each creature that blocks this attacker.
    SelfBecomesBlockedByCreature,
    /// One event per artifact creature that blocks this attacker.
    SelfBecomesBlockedByArtifactCreature,
    /// One event per blocking creature of this color at declaration.
    SelfBecomesBlockedByCreatureWithColor(ChoiceColor),
    /// One trigger when this attacker becomes blocked, regardless of blocker count.
    SelfBecomesBlocked,
    /// This exact creature is still attacking when blockers finish and is unblocked.
    SelfAttacksAndIsUnblocked,
    /// At the end of declaring blockers, this unblocked creature attacks a player.
    SelfAttacksPlayerAndIsUnblocked,
    /// This player actually exerted a permanent that was a creature at payment.
    CreatureExertedByYou,
    /// The optional exert cost linked to this printed attack ability was paid.
    AttackExerted,
    /// Once for each newly blocked attacker that is this source or the creature it equips.
    SourceOrEquippedCreatureBecomesBlocked,
    /// The object wearing this Equipment becomes blocked, once for all its blockers.
    EquippedCreatureBecomesBlocked,
    /// The exact equipped attacker acquires one or more colorless blockers in one event.
    EquippedCreatureBecomesBlockedByColorless,
    /// One trigger for all new combat opponents of the bearer in one event.
    EquippedCreatureBlocksOrBecomesBlocked,
    /// One event for each controlled attacker of this subtype newly blocked.
    ControlledSubtypeBecomesBlocked(&'static str),
    ControlledCreatureBecomesBlocked,
    ControlledKeywordCreatureBecomesBlocked(Keywords),
    SelfFirstAttack,
    CreatureAttacksYou {
        colors: u8,
    },
    /// Once per declaration, capturing only creatures declared attacking this controller as a player.
    CreaturesAttackYou,
    /// One trigger per attacker against this controller or one of their planeswalkers.
    CreatureAttacksYouOrPlaneswalker,
    /// Each nonflying attacker at declaration. Flying gained later does not matter.
    NonflyingCreatureAttacksYouOrPlaneswalker,
    /// A distinct trigger for each attacker directed at the player themselves.
    EachCreatureAttacksYou,
    /// One opposing declaration with at least this many attackers directed at
    /// you or your planeswalkers. Recheck those exact attackers at resolution.
    CreaturesAttackYouOrPlaneswalkersAtLeast(u16),
    /// Once for the entire opposing declaration against any of your planeswalkers.
    OpponentAttacksYourPlaneswalkers,
    /// Once for each of this controller's planeswalkers in the opposing declaration.
    OpponentAttacksControlledPlaneswalker,
    OpponentAttacked,
    /// Declaration-time condition; not a resolution-time intervening if.
    SelfAttacksAlone,
    SelfAttacksWithOthers,
    /// This creature was declared with at least this many other creatures.
    SelfAttacksWithAtLeastOtherCreatures(u16),
    /// Another creature of this subtype was declared in the same attack.
    SelfAttacksWithOtherSubtype(&'static str),
    /// At declaration, another declared attacker had strictly greater power.
    SelfAttacksWithGreaterPower,
    /// This source was declared with attackers whose combined signed power reached the bound.
    SelfAttacksWithTotalPowerAtLeast(u16),
    /// A training ability just put at least one +1/+1 counter on this exact permanent.
    SelfTrains,
    /// One completed evolve ability, regardless of how many counters it placed.
    SelfEvolves,
    /// Capture the exact other attacker when this creature attacks with one companion.
    SelfAttacksWithOneCompanion,
    /// This creature and at least one distinct creature token were declared as attackers.
    SelfAttacksWithCreatureToken,
    /// A completed declaration with exactly one controlled creature, whether this source attacked or not.
    ControlledCreatureAttacksAlone,
    /// Exactly one creature was declared, with at least one of these effective subtypes.
    ControlledSubtypeAttacksAlone(&'static [&'static str]),
    /// One trigger per controlled declared attacker or actual attacking entrant.
    ControlledCreatureAttacksOrEntersAttacking,
    DelayedCreatureAttacksAlone,
    /// One delayed trigger per qualifying declared attacker of either player.
    DelayedCreatureAttacksSubtypeAny(&'static [&'static str]),
    /// One delayed trigger per matching attacker controlled by the registered player.
    DelayedControlledCreatureAttacksSubtypeAny(&'static [&'static str]),
    /// One event for each creature declared attacking by the source controller.
    ControlledCreatureAttacks,
    /// Each nontoken creature declared as an attacker by the source controller.
    ControlledNontokenCreatureAttacks,
    /// One declaration event per other controlled attacker with positive effective toxic.
    OtherControlledToxicCreatureAttacks,
    /// Each other creature this controller actually declared as an attacker.
    OtherControlledCreatureAttacks,
    /// One event for each declared attacker with the live keyword.
    ControlledCreatureAttacksWithKeyword(Keywords),
    /// One event per creature with the effective keyword that is actually declared as an attacker.
    CreatureAttacksWithKeyword {
        relation: CastRelation,
        keyword: Keywords,
    },
    ControlledCreatureAttacksWithEqualPowerToughness,
    /// One event per matching creature with at least this signed power at declaration.
    ControlledCreatureAttacksMatching {
        filter: CreatureFilter,
        power_min: i32,
    },
    /// One event for each controlled attacker with at most this signed power at declaration.
    ControlledCreatureAttacksWithPowerAtMost(i32),
    /// One event for each declared attacker carrying at least one counter of this kind.
    ControlledCreatureAttacksWithCounter(CounterKind),
    /// One attack by a Vehicle whose Crew cost this exact source paid this turn.
    CrewedVehicleAttacks,
    /// One event for each declared attacker matching this subtype test.
    ControlledSubtypeAttacks {
        subtype: &'static str,
        exclude: bool,
    },
    /// One event for each attacker declared by the controller with any of these subtypes.
    ControlledSubtypeAttacksAny(&'static [&'static str]),
    /// Once when at least one nontoken attacker of this effective creature type is declared.
    ControlledNontokenCreatureTypeAttackDeclaration(CreatureType),
    ControlledCreatureAttacksPlayerAlone,
    /// Once per opponent-controlled blocker meeting either stat ceiling.
    OpponentCreatureBlocksSmall,
    ControlledEquippedCreatureAttacks,
    /// One trigger for each other equipped creature the controller declares or that dies.
    OtherControlledEquippedCreatureAttacksOrDies,
    EquippedAttacks,
    /// Attachment recipient was the sole creature declared in this attack event.
    EquippedAttacksAlone,
    /// One event per player attacked by at least one declared matching creature.
    AttackPlayer(CreatureFilter),
    /// One trigger for each player attacked by one or more creatures without this subtype.
    AttackPlayerExcludingSubtype(&'static str),
    AttackPlayerWithPowerAtLeast(i32),
    /// Once per player attacked by any number of equipped creatures in this declaration.
    AttackPlayerWithEquippedCreatures,
    /// One event per player or planeswalker attacked by any declared creature at or below this power.
    AttackPlayerOrPlaneswalkerWithPowerAtMost(i32),
    AttachedAttacks,
    AttachedBlocks,
    AttachedAttacksOrBlocks,
    SelfBecomesTapped,
    /// This exact permanent changed from tapped to untapped.
    SelfBecomesUntapped,
    /// The controller untapped at least one permanent during their untap step.
    OwnUntapStepUntaps,
    /// One event after the complete simultaneous tap group, using post-event types.
    ControlledCreaturesBecomeTapped,
    /// One trigger per actual tap of a matching permanent, even for a simultaneous group.
    ControlledPermanentBecomesTapped {
        kinds: u16,
    },
    ControlledPermanentOfSubtypeBecomesTapped(&'static str),
    /// One actual simultaneous tap group, including noncreature permanents of the subtype.
    ControlledPermanentsOfSubtypeTapped {
        subtype: &'static str,
        nontoken: bool,
    },
    /// Per-creature own-turn tap, with a first-tap intervening condition.
    ControlledCreatureFirstTapOwnTurn,
    /// The observer's controller caused an untapped opposing creature to tap.
    OpponentCreatureTappedByYou {
        one_or_more: bool,
    },
    /// Each actual opposing creature tap unless declaring it as an attacker caused the tap.
    OpponentCreatureTappedOutsideDeclaration,
    AttachedBecomesUntapped,
    AttachedCreatureBecomesTapped,
    AttachedPermanentBecomesTapped,
    /// The Aura itself observes target acquisition, irrespective of control.
    AttachedCreatureTargeted {
        spells_only: bool,
    },
    /// "Whenever you attack" refers to the player's action, not a list of creatures.
    YouAttack,
    /// One trigger for the group of qualifying attackers in this declaration.
    /// Keep the matching objects for effects that refer to them or count them.
    AttackWith {
        filter: AttackerFilter,
        minimum: u16,
        exact: bool,
    },
    SelfEntersOrAttacks,
    /// One trigger per qualifying entrant. Use SourceOr for "this or
    /// another" when the source itself need not satisfy the predicate.
    Enters {
        relation: CastRelation,
        other: bool,
        predicate: EntryPredicate,
    },
    /// One event for each token this player creates with this effective subtype.
    YouCreateTokenWithSubtype(&'static str),
    /// The nontoken entrant has no shared name with another controlled creature
    /// or a creature card in the controller's graveyard, also checked at resolution.
    NontokenCreatureEntersYouWithoutSameName,
    /// One trigger per simultaneous group of qualifying entrants you control.
    FilteredEntersBatchYou {
        predicate: EntryPredicate,
        other: bool,
    },
    TokensEnterYou,
    /// One event for a simultaneous batch containing any tokens under an opponent's control.
    TokensEnterOpponent,
    CreatureEntersUnderEnchantedPlayer,
    OtherCreatureEntersYouIfGreaterStats,
    /// Another creature you control enters or dies and its power exceeds this permanent's power.
    /// The exact event creature's power is checked again when the ability resolves.
    OtherControlledCreatureEntersOrDiesIfGreaterPower,
    /// The entrant must match, and the intervening threshold excludes its exact incarnation.
    SubtypeEntersYouWithOthers {
        subtype: &'static str,
        minimum: u16,
    },
    /// Enchantment entry under your control or completion of a Room you unlock.
    Eerie,
    SelfDoorUnlocked(RoomDoor),
    /// Entry under your control of an actual spell cast by you.
    CreatureEntersYouIfCast,
    /// Binds the opponent receiving the land and requires another land entry
    /// under that player's control this turn, both at trigger time and resolution.
    OpponentLandEntersAfterAnother,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TriggerLimit {
    Turn,
    Incarnation,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl TriggerCondition {
    pub const fn attack_with(minimum: u16, filter: AttackerFilter) -> Self {
        Self::AttackWith {
            filter,
            minimum,
            exact: false,
        }
    }

    pub const YOUR_END_STEP: Self = Self::AtStep {
        step: TriggerStep::End,
        relation: CastRelation::You,
    };
    pub const EACH_END_STEP: Self = Self::AtStep {
        step: TriggerStep::End,
        relation: CastRelation::Any,
    };
    pub const YOUR_UPKEEP: Self = Self::AtStep {
        step: TriggerStep::Upkeep,
        relation: CastRelation::You,
    };
    pub const EACH_UPKEEP: Self = Self::AtStep {
        step: TriggerStep::Upkeep,
        relation: CastRelation::Any,
    };
    pub const OPPONENT_UPKEEP: Self = Self::AtStep {
        step: TriggerStep::Upkeep,
        relation: CastRelation::Opponent,
    };
    pub const YOUR_BEGINNING_OF_COMBAT: Self = Self::AtStep {
        step: TriggerStep::BeginCombat,
        relation: CastRelation::You,
    };
    pub const EACH_BEGINNING_OF_COMBAT: Self = Self::AtStep {
        step: TriggerStep::BeginCombat,
        relation: CastRelation::Any,
    };
    pub const YOUR_FIRST_MAIN: Self = Self::AtStep {
        step: TriggerStep::Main1,
        relation: CastRelation::You,
    };
    pub const YOUR_SECOND_MAIN: Self = Self::AtStep {
        step: TriggerStep::Main2,
        relation: CastRelation::You,
    };

    /// One occurrence per player this source damages in combat.
    pub const COMBAT_DAMAGE_TO_PLAYER: Self = Self::PlayerDamaged {
        subject: DamageSubject::Source,
        combat_only: true,
        opponent_only: false,
        one_or_more: false,
    };
    pub const RENOWN: Self = Self::InterveningIf {
        guard: StepGuard::exactly(StatValue::SourceRenowned, 0),
        event: &Self::COMBAT_DAMAGE_TO_PLAYER,
    };
    pub const ATTACHED_COMBAT_DAMAGE_TO_PLAYER: Self = Self::PlayerDamaged {
        subject: DamageSubject::Attached,
        combat_only: true,
        opponent_only: false,
        one_or_more: false,
    };
    pub const DAMAGE_TO_OPPONENT: Self = Self::PlayerDamaged {
        subject: DamageSubject::Source,
        combat_only: false,
        opponent_only: true,
        one_or_more: false,
    };

    /// One trigger per dealer, even in the same combat damage step.
    pub const YOUR_CREATURE_COMBAT_DAMAGE_TO_PLAYER: Self = Self::PlayerDamaged {
        subject: DamageSubject::YOUR_CREATURES,
        combat_only: true,
        opponent_only: false,
        one_or_more: false,
    };
    /// One trigger per recipient with every contributing dealer.
    pub const YOUR_CREATURES_COMBAT_DAMAGE_TO_PLAYER_ONCE: Self = Self::PlayerDamaged {
        subject: DamageSubject::YOUR_CREATURES,
        combat_only: true,
        opponent_only: false,
        one_or_more: true,
    };
    pub const YOUR_CREATURES_COMBAT_DAMAGE_TO_OPPONENT_ONCE: Self = Self::PlayerDamaged {
        subject: DamageSubject::YOUR_CREATURES,
        combat_only: true,
        opponent_only: true,
        one_or_more: true,
    };

    pub const fn enters_you(predicate: EntryPredicate) -> Self {
        Self::Enters {
            relation: CastRelation::You,
            other: false,
            predicate,
        }
    }

    pub const fn other_enters_you(predicate: EntryPredicate) -> Self {
        Self::Enters {
            relation: CastRelation::You,
            other: true,
            predicate,
        }
    }

    pub const LANDFALL: Self = Self::enters_you(EntryPredicate::kinds(LAND_KIND));
    pub const YOUR_CREATURE_ENTERS: Self = Self::enters_you(EntryPredicate::kinds(CREATURE_KIND));
    pub const YOUR_ARTIFACT_ENTERS: Self = Self::enters_you(EntryPredicate::kinds(ARTIFACT_KIND));
    pub const YOUR_OTHER_ARTIFACT_ENTERS: Self =
        Self::other_enters_you(EntryPredicate::kinds(ARTIFACT_KIND));
    pub const YOUR_ENCHANTMENT_ENTERS: Self =
        Self::enters_you(EntryPredicate::kinds(ENCHANTMENT_KIND));
    /// "This [object] or another ... you control" matches the exact source
    /// independently of the characteristics required of other entrants.
    pub const SELF_OR_YOUR_CREATURE_ENTERS: Self = Self::enters_you(EntryPredicate::SourceOr(
        &EntryPredicate::kinds(CREATURE_KIND),
    ));
    pub const SELF_OR_YOUR_ARTIFACT_ENTERS: Self = Self::enters_you(EntryPredicate::SourceOr(
        &EntryPredicate::kinds(ARTIFACT_KIND),
    ));
    pub const SELF_OR_YOUR_ENCHANTMENT_ENTERS: Self = Self::enters_you(EntryPredicate::SourceOr(
        &EntryPredicate::kinds(ENCHANTMENT_KIND),
    ));
    pub const YOUR_OTHER_CREATURE_ENTERS: Self =
        Self::other_enters_you(EntryPredicate::kinds(CREATURE_KIND));

    /// The actual second main phase is a trigger-time qualification. The
    /// tapped intervening-if also checks the source at resolution.
    pub const SURVIVAL: Self = Self::When {
        guard: StepGuard::SecondMainPhase,
        event: &Self::InterveningIf {
            guard: StepGuard::SourceTapped,
            event: &Self::AtStep {
                step: TriggerStep::MainPhases,
                relation: CastRelation::You,
            },
        },
    };

    #[doc(hidden)]
    pub fn without_incarnation_limit(mut self) -> Self {
        while let Self::OncePerIncarnation(event) = self {
            self = *event;
        }
        self
    }

    #[doc(hidden)]
    pub fn requires_mana_spent_below_value(self) -> bool {
        self.find_cast_condition(|condition| matches!(condition, Self::ManaSpentBelowValue(_)))
            .is_some()
    }
    #[doc(hidden)]
    pub fn requires_mana_spent_above_source_power(self) -> bool {
        self.find_cast_condition(|condition| {
            matches!(condition, Self::ManaSpentAboveSourcePower(_))
        })
        .is_some()
    }
    #[doc(hidden)]
    pub fn requires_treasure_mana(self) -> bool {
        self.find_cast_condition(|condition| matches!(condition, Self::TreasureManaSpent(_)))
            .is_some()
    }
    #[doc(hidden)]
    pub fn requires_snow_mana_matching_spell_color(self) -> bool {
        self.find_cast_condition(|condition| {
            matches!(condition, Self::SnowManaMatchingSpellColor(_))
        })
        .is_some()
    }
    #[doc(hidden)]
    pub fn cast_mana_value_source_counter(self, resolving: bool) -> Option<(CounterKind, u64)> {
        self.clauses().find_map(|condition| match condition {
            Self::SpellCastMatchingSourceCounters { kind, offset, .. } => Some((kind, offset)),
            Self::SpellCastMatchingInitialSourceCounters { kind, .. } if !resolving => {
                Some((kind, 0))
            }
            _ => None,
        })
    }

    /// Visit each printed qualifier and the underlying event once. Keep
    /// wrapper order, since a copy can change which source grants a trigger.
    #[doc(hidden)]
    pub fn clauses(self) -> impl Iterator<Item = Self> {
        std::iter::successors(Some(self), |clause| match *clause {
            Self::InZone { event, .. }
            | Self::Granted(event)
            | Self::CopiedTemplate(event)
            | Self::OncePerTurn(event)
            | Self::OncePerIncarnation(event)
            | Self::DuringOpponentsTurn(event)
            | Self::CastFromHand(event)
            | Self::CastFromExile(event)
            | Self::CastFromOwnGraveyard(event)
            | Self::CastFromOwnLibrary(event)
            | Self::PlayFromOutsideOwnHand(event)
            | Self::ManaSpentBelowValue(event)
            | Self::ManaSpentAboveSourcePower(event)
            | Self::TreasureManaSpent(event)
            | Self::SnowManaMatchingSpellColor(event)
            | Self::ManaSpent { event, .. }
            | Self::CreatureManaSpent { event, .. }
            | Self::When { event, .. }
            | Self::InterveningIf { event, .. } => Some(*event),
            _ => None,
        })
    }

    fn find_cast_condition(self, test: fn(Self) -> bool) -> Option<Self> {
        self.clauses().find(|&clause| test(clause))
    }
    #[doc(hidden)]
    pub fn creature_mana_spent_minimum(self) -> Option<std::num::NonZeroU64> {
        self.clauses()
            .filter_map(|clause| match clause {
                Self::CreatureManaSpent { minimum, .. } => Some(minimum),
                _ => None,
            })
            .max()
    }
    /// The ownership bit distinguishes the actor's own hand from another hand.
    #[doc(hidden)]
    pub fn matches_play_origin(self, origin: Option<(Zone, bool)>) -> bool {
        self.clauses().all(|clause| match clause {
            Self::CastFromHand(_) => origin == Some((Zone::Hand, true)),
            Self::CastFromExile(_) => origin.is_some_and(|(zone, _)| zone == Zone::Exile),
            Self::CastFromOwnGraveyard(_) => origin == Some((Zone::Graveyard, true)),
            Self::CastFromOwnLibrary(_) => origin == Some((Zone::Library, true)),
            Self::PlayFromOutsideOwnHand(_) => origin.is_some_and(|o| o != (Zone::Hand, true)),
            _ => true,
        })
    }
    #[doc(hidden)]
    pub fn minimum_dealt_damage(self) -> Option<u128> {
        match self.event() {
            Self::SourceDealtDamage => Some(1),
            Self::SourceDealtDamageAtLeast(minimum) => Some(minimum),
            _ => None,
        }
    }
    #[doc(hidden)]
    pub fn origin(self) -> Option<TargetZone> {
        self.clauses().find_map(|clause| match clause {
            Self::InZone { zone, .. } => Some(zone),
            _ => None,
        })
    }
    #[doc(hidden)]
    pub fn mana_spent_rule(self) -> Option<(u64, bool)> {
        self.clauses().find_map(|clause| match clause {
            Self::ManaSpent {
                minimum, increment, ..
            } => Some((minimum, increment)),
            _ => None,
        })
    }

    #[doc(hidden)]
    pub fn is_granted(self) -> bool {
        self.clauses()
            .take_while(|c| !matches!(c, Self::CopiedTemplate(_)))
            .any(|c| matches!(c, Self::Granted(_)))
    }
    #[doc(hidden)]
    pub fn requires_opponents_turn(self) -> bool {
        self.clauses()
            .any(|c| matches!(c, Self::DuringOpponentsTurn(_)))
    }
    #[doc(hidden)]
    pub fn event(self) -> Self {
        match self.clauses().last().unwrap_or(self) {
            Self::SelfDiesWithCounters | Self::SelfDiesWithCounterAtLeast { .. } => Self::SelfDies,
            Self::SpellCastMatchingSourceCounters { relation, .. }
            | Self::SpellCastMatchingInitialSourceCounters { relation, .. } => Self::SpellCast {
                relation,
                filter: CastFilter::Any,
                ordinal: None,
            },
            event => event,
        }
    }
    #[doc(hidden)]
    pub fn trigger_limit(self) -> Option<TriggerLimit> {
        let mut limit = None;
        for clause in self.clauses() {
            match clause {
                Self::OncePerIncarnation(_) => return Some(TriggerLimit::Incarnation),
                Self::OncePerTurn(_) => limit = Some(TriggerLimit::Turn),
                _ => (),
            }
        }
        limit
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TriggeredAbility {
    pub condition: TriggerCondition,
    pub targets: TargetPlan,
    pub program: &'static [Instruction],
}

impl TriggeredAbility {
    pub const fn untargeted(condition: TriggerCondition, program: &'static [Instruction]) -> Self {
        Self {
            condition,
            targets: TargetPlan::NONE,
            program,
        }
    }

    /// Require this same card in the graveyard at combat damage and resolution.
    pub const fn graveyard_combat_damage(program: &'static [Instruction]) -> Self {
        Self::untargeted(
            TriggerCondition::InZone {
                zone: TargetZone::Graveyard,
                event: &TriggerCondition::InterveningIf {
                    guard: StepGuard::SourceInYourGraveyard,
                    event: &TriggerCondition::YOUR_CREATURES_COMBAT_DAMAGE_TO_PLAYER_ONCE,
                },
            },
            program,
        )
    }

    /// An exception to an as-entry copy. Each inherited instance triggers independently.
    pub const COPY_EACH_UPKEEP_IF_NONTOKEN: Self = Self::untargeted(
        TriggerCondition::CopiedTemplate(&TriggerCondition::InterveningIf {
            guard: StepGuard::SourceNontoken,
            event: &TriggerCondition::YOUR_UPKEEP,
        }),
        &[Instruction::copy_tokens(Subject::Source, 1)],
    );

    pub const fn enters(program: &'static [Instruction]) -> Self {
        Self::untargeted(TriggerCondition::SelfEnters, program)
    }

    pub const fn dies(program: &'static [Instruction]) -> Self {
        Self::untargeted(TriggerCondition::SelfDies, program)
    }

    pub const fn on_departure(rule: DepartureRule, program: &'static [Instruction]) -> Self {
        Self::untargeted(TriggerCondition::BattlefieldDeparture(rule), program)
    }

    pub const fn attacks(program: &'static [Instruction]) -> Self {
        Self::untargeted(TriggerCondition::SelfAttacks, program)
    }

    pub const fn ward_life<const LIFE: u16>() -> Self {
        Self::untargeted(
            TriggerCondition::Ward,
            const {
                &[Instruction::ward_costs(
                    const { &[ResolutionCost::life(AmountValue::Fixed(LIFE))] },
                )]
            },
        )
    }

    /// Once when this creature blocks or becomes blocked, regardless of the
    /// number of creatures on the other side of the block.
    pub const fn blocks_or_becomes_blocked(program: &'static [Instruction]) -> [Self; 2] {
        [
            Self::untargeted(TriggerCondition::SelfBlocks, program),
            Self::untargeted(TriggerCondition::SelfBecomesBlocked, program),
        ]
    }

    pub const fn ward<const GENERIC: u16>() -> Self {
        Self::untargeted(
            TriggerCondition::Ward,
            const {
                &[Instruction::counter_unless_pay::<GENERIC>(
                    CounterSubject::Related,
                )]
            },
        )
    }

    /// The triggered part of evoke. The alternate casting cost remains separate.
    pub const EVOKE_SACRIFICE: Self = TriggeredAbility::untargeted(
        TriggerCondition::SelfEvokedEnters,
        &[Instruction::SacrificeSourceByController],
    );

    /// The triggered part of offspring. The additional cost remains on the card.
    pub const OFFSPRING_COPY: Self = TriggeredAbility::untargeted(
        TriggerCondition::SelfOffspring,
        &[Instruction::copy_tokens_with(
            Subject::Source,
            1,
            CopyExceptions {
                base: Some((1, 1)),
                ..CopyExceptions::NONE
            },
        )],
    );

    pub const EXPLOIT: Self = TriggeredAbility::enters(&[Instruction::Exploit]);

    /// Both power values are checked again when the ability resolves.
    pub const MENTOR: Self = TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Attacking,
            },
            predicate: &TargetPredicate::PowerLessThanSourcePower,
        })),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            1,
        )],
    };

    pub const CASCADE: Self =
        TriggeredAbility::untargeted(TriggerCondition::SelfCast, &[Instruction::Cascade]);

    pub const PERSIST: Self = TriggeredAbility::untargeted(
        TriggerCondition::ReturnDeath(ReturnDeathFilter::SourceWithoutCounter(
            CounterKind::MinusOne,
        )),
        &[Instruction::ReturnDeathCard(ReturnKind::Persist)],
    );

    /// The mana spent must exceed power or toughness at both checks.
    pub const INCREMENT: Self = TriggeredAbility::untargeted(
        TriggerCondition::ManaSpent {
            minimum: 0,
            increment: true,
            event: &TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Any,
                ordinal: None,
            },
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )],
    );

    pub const STORM: Self = TriggeredAbility::untargeted(
        TriggerCondition::SelfCast,
        &[Instruction::copy_spell(
            SpellCopyCount::EarlierSpellsThisTurn,
        )],
    );

    /// A single hybrid payment, followed by life gain equal to the life lost.
    pub const EXTORT: Self = TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Any,
            ordinal: None,
        },
        &[
            Instruction::MayPayManaAlternatives {
                costs: &[ManaCost::WHITE, ManaCost::BLACK],
                skip: 1,
            },
            Instruction::drain_life(1),
        ],
    );

    /// Reuse the same hybrid payment and drain for each grant to a recipient.
    pub const GRANTED_EXTORT: Self = Self {
        condition: TriggerCondition::Granted(&Self::EXTORT.condition),
        ..Self::EXTORT
    };

    pub const CIPHER: Self = Self::untargeted(
        TriggerCondition::Granted(&TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Source,
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        }),
        &[Instruction::CastEncodedCopy],
    );

    pub const PROWESS: Self = Self::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        &[Instruction::grow(Subject::Source, 1, 1)],
    );

    /// The next-spell effect decides which cast fires this delayed callback.
    pub const DELAYED_SPELL_COPY: Self =
        Self::untargeted(TriggerCondition::Reflexive, &[Instruction::COPY_SPELL]);

    pub const EVOLVE: Self = Self::untargeted(
        TriggerCondition::OtherCreatureEntersYouIfGreaterStats,
        &[Instruction::Evolve],
    );

    pub const TRAINING: Self = Self::untargeted(
        TriggerCondition::SelfAttacksWithGreaterPower,
        &[Instruction::Train],
    );
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActivationCost {
    pub colored: Mana,
    pub generic: u32,
    pub alternatives: &'static [ManaCost],
    pub additional: Option<AdditionalCost>,
    pub mana_component: bool,
    pub tap: bool,
    pub sacrifice: bool,
    pub exile_self: bool,
    pub discard: bool,
    pub life: u16,
    pub remove: Option<(Option<CounterKind>, u32)>,
    pub loyalty: Option<i32>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ActivationCost {
    /// A printed mana component, including an explicit {0}. An ability
    /// with no mana component instead starts from ZERO.
    pub const fn mana(mana: ManaCost) -> Self {
        Self {
            generic: mana.generic,
            colored: mana.colored,
            mana_component: true,
            ..Self::ZERO
        }
    }

    /// Return this exact permanent to its owner's hand while paying for the activation.
    pub const fn return_source(mana: ManaCost) -> Self {
        Self {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ReturnToHand,
                filter: SacrificeFilter::SOURCE,
            }),
            ..Self::mana(mana)
        }
    }

    pub const fn mana_and_tap(mana: ManaCost) -> Self {
        Self {
            tap: true,
            ..Self::mana(mana)
        }
    }

    /// Add a sacrifice of this ability's own source to the activation cost.
    /// A choice of what to sacrifice belongs in the additional cost instead.
    pub const fn with_self_sacrifice(self) -> Self {
        Self {
            sacrifice: true,
            ..self
        }
    }

    pub const fn loyalty(change: i32) -> Self {
        Self {
            loyalty: Some(change),
            ..Self::ZERO
        }
    }

    pub const TAP: Self = Self {
        tap: true,
        ..Self::ZERO
    };
    pub const ZERO: Self = Self {
        colored: [0; 6],
        generic: 0,
        alternatives: &[],
        additional: None,
        mana_component: false,
        tap: false,
        sacrifice: false,
        exile_self: false,
        discard: false,
        life: 0,
        remove: None,
        loyalty: None,
    };
    #[doc(hidden)]
    pub fn mana_options(self) -> ManaCostOptions {
        ManaCost::options(
            Some(ManaCost {
                colored: self.colored,
                generic: self.generic,
            }),
            self.alternatives,
        )
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivationOrigin {
    Battlefield,
    /// A battlefield ability that puts its exact source on the bottom of its owner's library as a cost.
    BattlefieldBottomLibrary,
    /// Any player may activate this battlefield ability using its usual timing.
    BattlefieldAnyPlayer,
    /// Only an opponent of the permanent's current controller, at sorcery timing.
    OpponentBattlefieldAsSorcery,
    /// An owner may activate a face-up card in exile.
    Exile,
    Hand,
    Graveyard,
    /// A graveyard ability that puts its exact source below its owner's library as a cost.
    GraveyardBottomLibrary,
    /// An activated ability of an emblem in its controller's command zone.
    Emblem,
}
/// Starting restrictions, not costs that must still hold during payment.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivationGuard {
    AttachedToCreature,
    SourceLacksKeyword(Keywords),
    SourceHasColor(ChoiceColor),
    /// The ability may be activated only once in this exact source incarnation.
    OncePerIncarnation(&'static ActivationGuard),
    SourcePowerAtLeast(u16),
    SourceCounterAtLeast {
        kind: CounterKind,
        minimum: u64,
    },
    SourceCounterExactly {
        kind: CounterKind,
        amount: u64,
    },
    ControlColorsAtLeast(u8),
    GraveyardSubtype(&'static str),
    ClassLevelExactly(u8),
    SourceSolved,
    /// Availability of the linked reveal cost. The choice is exposed only on payment.
    RevealChosenSecretCreatureType,
    ScriedOrSurveilledThisTurn,
    ControlledNonSkeletonCreatureDiedThisTurn,
    OpponentNoncombatDamageThisTurn,
    OpponentWasDealtLegendaryCombatDamageThisTurn,
    SourceAttackedThisTurn,
    /// The source is currently an attacking creature.
    SourceCurrentlyAttacking,
    /// The bearer's declared attack and this ability's activation quota.
    Boast,
    /// A missing ability cannot be activated, even with a zero cost.
    Never,
    Always,
    OwnTurn,
    OwnUpkeep,
    EndCombat,
    /// Both starting restrictions must already hold before announcement.
    OwnTurnAfterGraveyardDeparture,
    /// Own turn with a positive gross loss by an opponent, including their payments.
    OwnTurnAfterOpponentLifeLoss,
    ControlSubtypeAny(&'static [&'static str]),
    SubtypeEnteredUnderYourControl(&'static [&'static str]),
    ControlledPlaneswalkerSubtypeLoyaltyAtLeast {
        subtype: &'static str,
        minimum: u64,
    },
    ControlCreatureToughnessAtLeast(u16),
    SourceEnteredOrControlsBasicLand,
    HandSizeEither(u16, u16),
    StatAtLeast {
        value: StatValue,
        minimum: u16,
    },
}

impl ActivationGuard {
    pub const THRESHOLD: Self = Self::at_least(StatValue::GRAVEYARD_CARDS, 7);
    pub const fn at_least(value: StatValue, minimum: u16) -> Self {
        Self::StatAtLeast { value, minimum }
    }

    #[doc(hidden)]
    pub fn allows_hand_size(self, count: usize) -> bool {
        match self {
            Self::HandSizeEither(a, b) => count == usize::from(a) || count == usize::from(b),
            _ => unreachable!("expected a hand-size activation guard"),
        }
    }
    #[doc(hidden)]
    pub fn reveals_secret_creature_type(self) -> bool {
        matches!(self.condition(), Self::RevealChosenSecretCreatureType)
    }

    fn condition(mut self) -> Self {
        while let Self::OncePerIncarnation(guard) = self {
            self = *guard;
        }
        self
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ActivationGuard {
    #[doc(hidden)]
    pub fn once_per_incarnation(self) -> bool {
        matches!(self, Self::OncePerIncarnation(_))
    }

    #[doc(hidden)]
    pub fn subtypes(self) -> &'static [&'static str] {
        match self.condition() {
            Self::OncePerIncarnation(_) => unreachable!("condition stripped the wrapper"),
            Self::SourcePowerAtLeast(_)
            | Self::AttachedToCreature
            | Self::SourceLacksKeyword(_)
            | Self::SourceHasColor(_)
            | Self::SourceCounterAtLeast { .. }
            | Self::SourceCounterExactly { .. }
            | Self::ClassLevelExactly(_)
            | Self::ControlColorsAtLeast(_)
            | Self::GraveyardSubtype(_)
            | Self::Never
            | Self::Always
            | Self::SourceSolved
            | Self::RevealChosenSecretCreatureType
            | Self::SourceAttackedThisTurn
            | Self::SourceCurrentlyAttacking
            | Self::Boast
            | Self::ScriedOrSurveilledThisTurn
            | Self::ControlledNonSkeletonCreatureDiedThisTurn
            | Self::OpponentNoncombatDamageThisTurn
            | Self::OpponentWasDealtLegendaryCombatDamageThisTurn
            | Self::OwnTurn
            | Self::OwnUpkeep
            | Self::EndCombat
            | Self::OwnTurnAfterGraveyardDeparture
            | Self::OwnTurnAfterOpponentLifeLoss
            | Self::ControlledPlaneswalkerSubtypeLoyaltyAtLeast { .. }
            | Self::ControlCreatureToughnessAtLeast(_)
            | Self::SourceEnteredOrControlsBasicLand
            | Self::HandSizeEither(..)
            | Self::StatAtLeast { .. } => &[],
            Self::ControlSubtypeAny(types) | Self::SubtypeEnteredUnderYourControl(types) => types,
        }
    }
}
/// Optional creature-tap cost and immutable choices unlocked by paying it.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlightSpec {
    pub amount: u16,
    pub normal_modes: u64,
    pub paid_modes: u64,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TeamworkSpec {
    pub minimum: u16,
    pub paid_targets: Option<TargetPlan>,
    /// Bitsets over the predeclared modal combinations; ignored for nonmodal spells.
    pub normal_modes: u64,
    pub paid_modes: u64,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActivatedAbility {
    pub exhaust: bool,
    pub guard: ActivationGuard,
    pub origin: ActivationOrigin,
    pub cycling: bool,
    pub cost: ActivationCost,
    pub targets: TargetPlan,
    pub program: &'static [Instruction],
    pub sorcery: bool,
    pub once_per_turn: bool,
}

/// Immediate effects after a mana ability produces mana.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManaFollowup {
    DamageController(i32),
    LoseLifeEach(u16),
    GainLife(u16),
    GainLifeIfControlsAny {
        filters: &'static [ControlledPermanentFilter],
        amount: u8,
    },
    RemoveTime,
    SacrificeWithoutCounter(CounterKind),
    Place {
        kind: CounterKind,
        amount: u32,
    },
}
impl ManaFollowup {
    #[doc(hidden)]
    pub fn from_program(program: &[Instruction]) -> Option<Self> {
        match program {
            [
                Instruction::AddMana(_),
                Instruction::DamagePlayers(PlayerSet::Controller, AmountValue::Fixed(amount)),
            ] if *amount > 0 => Some(Self::DamageController(i32::from(*amount))),
            [
                Instruction::AddMana(_),
                Instruction::LoseLife(PlayerSet::Each, AmountValue::Fixed(amount)),
            ] if *amount > 0 => Some(Self::LoseLifeEach(*amount)),
            [
                Instruction::AddMana(_),
                Instruction::GainLife(PlayerSet::Controller, AmountValue::Fixed(amount)),
            ] if *amount > 0 => Some(Self::GainLife(*amount)),
            [
                Instruction::AddMana(_),
                Instruction::GainLifeIfControlsAny { filters, amount },
            ] if *amount > 0 => Some(Self::GainLifeIfControlsAny {
                filters,
                amount: *amount,
            }),
            [
                Instruction::AddMana(_),
                Instruction::SacrificeSourceWithoutCounter(kind),
            ] => Some(Self::SacrificeWithoutCounter(*kind)),
            [
                Instruction::AddMana(production),
                Instruction::RemoveSourceCounterIfAny {
                    kind: CounterKind::Time,
                    skip: 0,
                },
            ] if matches!(production.base(), ManaProduction::Fixed(_)) => Some(Self::RemoveTime),
            [
                Instruction::AddMana(_),
                Instruction::PutCounters {
                    subject: Subject::Source,
                    kind,
                    amount: AmountValue::Fixed(amount),
                },
            ] => Some(Self::Place {
                kind: *kind,
                amount: u32::from(*amount),
            }),
            _ => None,
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ActivatedAbility {
    /// Bloodrush discards the exact source. The attacker can belong to either player.
    pub const fn bloodrush(mana: ManaCost, program: &'static [Instruction]) -> Self {
        Self {
            origin: ActivationOrigin::Hand,
            ..Self::battlefield(
                ActivationCost {
                    discard: true,
                    ..ActivationCost::mana(mana)
                },
                TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
                    base: &TargetRule::CREATURE,
                    predicate: &TargetPredicate::Attacking,
                })),
                program,
            )
        }
    }

    /// CR702.97. Exile the source on payment and remember its last graveyard power.
    pub const fn scavenge(mana: ManaCost) -> Self {
        Self {
            origin: ActivationOrigin::Graveyard,
            sorcery: true,
            ..Self::battlefield(
                ActivationCost {
                    exile_self: true,
                    ..ActivationCost::mana(mana)
                },
                TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
                &[Instruction::PutCounters {
                    subject: Subject::Targets,
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::ChosenCostCreaturePower,
                }],
            )
        }
    }

    /// GraveyardCreatureScavenge supplies the recipient's printed mana cost.
    pub const GRANTED_SCAVENGE: Self = Self::scavenge(ManaCost::ZERO);

    pub const fn cycling(mana: ManaCost) -> Self {
        Self::cycling_with(mana, const { &[Instruction::draw(1)] })
    }

    /// Cycling and typecycling use the same timing, discard and cycle event.
    pub const fn cycling_with(mana: ManaCost, program: &'static [Instruction]) -> Self {
        Self {
            origin: ActivationOrigin::Hand,
            cycling: true,
            ..Self::untargeted(
                ActivationCost {
                    discard: true,
                    ..ActivationCost::mana(mana)
                },
                program,
            )
        }
    }

    pub const fn loyalty(
        change: i32,
        targets: TargetPlan,
        program: &'static [Instruction],
    ) -> Self {
        Self {
            sorcery: true,
            ..Self::battlefield(ActivationCost::loyalty(change), targets, program)
        }
    }

    /// Station taps another creature as a cost. Its power is recorded at payment.
    pub const STATION: Self = Self {
        sorcery: true,
        ..Self::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::TapPermanents(1),
                    filter: SacrificeFilter::OTHER_CREATURE,
                }),
                ..ActivationCost::ZERO
            },
            &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::Charge,
                amount: AmountValue::TappedCostCreaturePower,
            }],
        )
    };

    /// The usual Food ability, specified explicitly by the printing or grant.
    pub const FOOD: Self = Self::untargeted(
        ActivationCost::mana_and_tap(ManaCost {
            generic: 2,
            ..ManaCost::ZERO
        })
        .with_self_sacrifice(),
        &[Instruction::gain_life(3)],
    );

    pub const fn equip(mana: ManaCost) -> Self {
        Self::equip_to(mana, TargetRule::YOUR_CREATURE)
    }

    pub const fn equip_to(mana: ManaCost, recipient: TargetRule) -> Self {
        Self {
            sorcery: true,
            ..Self::battlefield(
                ActivationCost::mana(mana),
                TargetPlan::Single(TargetSpec::one(recipient)),
                &[Instruction::Equip(EquipMode::Standard)],
            )
        }
    }

    pub const fn outlast(mana: ManaCost) -> Self {
        const PROGRAM: &[Instruction] = &[
            Instruction::ActivationOutlast,
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        ];
        Self {
            sorcery: true,
            ..Self::untargeted(ActivationCost::mana_and_tap(mana), PROGRAM)
        }
    }

    pub const fn crew<const MINIMUM: u16>() -> Self {
        Self::untargeted(
            ActivationCost::ZERO,
            &[Instruction::Crew { minimum: MINIMUM }],
        )
    }

    pub const fn saddle<const MINIMUM: u16>() -> Self {
        Self {
            sorcery: true,
            ..Self::untargeted(
                ActivationCost::ZERO,
                &[Instruction::BecomeSaddled { minimum: MINIMUM }],
            )
        }
    }

    pub const fn battlefield(
        cost: ActivationCost,
        targets: TargetPlan,
        program: &'static [Instruction],
    ) -> Self {
        Self {
            cost,
            targets,
            program,
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            exhaust: false,
            cycling: false,
            sorcery: false,
            once_per_turn: false,
        }
    }

    pub const fn untargeted(cost: ActivationCost, program: &'static [Instruction]) -> Self {
        Self::battlefield(cost, TargetPlan::NONE, program)
    }

    pub const fn tap(program: &'static [Instruction]) -> Self {
        Self::untargeted(ActivationCost::TAP, program)
    }

    pub const TAP_WHITE: Self = Self::tap(&[Instruction::AddMana(ManaProduction::colored(
        ChoiceColor::White,
        1,
    ))]);
    pub const TAP_BLUE: Self = Self::tap(&[Instruction::AddMana(ManaProduction::colored(
        ChoiceColor::Blue,
        1,
    ))]);
    pub const TAP_BLACK: Self = Self::tap(&[Instruction::AddMana(ManaProduction::colored(
        ChoiceColor::Black,
        1,
    ))]);
    pub const TAP_RED: Self = Self::tap(&[Instruction::AddMana(ManaProduction::colored(
        ChoiceColor::Red,
        1,
    ))]);
    pub const TAP_GREEN: Self = Self::tap(&[Instruction::AddMana(ManaProduction::colored(
        ChoiceColor::Green,
        1,
    ))]);
    pub const TAP_COLORLESS: Self =
        Self::tap(&[Instruction::AddMana(ManaProduction::colorless(1))]);
    pub const TAP_ANY_COLOR: Self =
        Self::tap(&[Instruction::AddMana(ManaProduction::any_color(1))]);
    pub const TAP_CHOSEN_COLOR: Self =
        Self::tap(&[Instruction::AddMana(ManaProduction::ChosenColor(1))]);

    pub const TAP_TWO_COLORLESS: Self =
        Self::tap(&[Instruction::AddMana(ManaProduction::colorless(2))]);
    pub const TAP_ANY_COLOR_FOR_CREATURE_SPELL: Self =
        Self::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::any_color(1),
            quality: &ManaQuality::restricted(ManaRestriction::CreatureSpells),
        })]);
    pub const TAP_ANY_COLOR_FOR_CHOSEN_CREATURE_SPELL: Self =
        Self::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::any_color(1),
            quality: &ManaQuality::restricted(ManaRestriction::ChosenCreatureSpell),
        })]);
    pub const TAP_TWO_COLORLESS_FOR_ACTIVATIONS: Self =
        Self::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::colorless(2),
            quality: &ManaQuality::restricted(ManaRestriction::AbilityActivation),
        })]);
    pub const TAP_TWO_COLORLESS_FOR_ARTIFACTS: Self =
        Self::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::colorless(2),
            quality: &ManaQuality::restricted(
                ManaRestriction::ArtifactSpellOrBattlefieldArtifactActivation,
            ),
        })]);

    /// One mana from the listed colors. The constant mask allows the
    /// instruction slice to live with the card's other static rules.
    pub const fn tap_for_colors<const MASK: u8>() -> Self {
        Self::tap(&[Instruction::AddMana(ManaProduction::Choice {
            mask: MASK,
            amount: 1,
        })])
    }

    #[doc(hidden)]
    pub const fn puts_source_on_library_bottom(&self) -> bool {
        matches!(
            self.origin,
            ActivationOrigin::BattlefieldBottomLibrary | ActivationOrigin::GraveyardBottomLibrary
        )
    }

    /// CR702.151a. The two sorcery-speed activations share a price, not targets
    /// or activation restrictions.
    pub const fn reconfigure(mana: ManaCost) -> [Self; 2] {
        let attach = Self {
            sorcery: true,
            ..Self::battlefield(
                ActivationCost::mana(mana),
                TargetPlan::Single(TargetSpec::one(TargetRule::OTHER_CREATURE_YOU_CONTROL)),
                &[Instruction::ReconfigureAttach],
            )
        };
        let unattach = Self {
            guard: ActivationGuard::AttachedToCreature,
            targets: TargetPlan::NONE,
            program: &[Instruction::UnattachSource],
            ..attach
        };
        [attach, unattach]
    }

    pub const fn ninjutsu(mana: ManaCost) -> Self {
        let cost = ActivationCost {
            additional: Some(AdditionalCost::RETURN_UNBLOCKED_ATTACKER),
            ..ActivationCost::mana(mana)
        };
        Self {
            origin: ActivationOrigin::Hand,
            ..Self::untargeted(cost, &[Instruction::PutHandSourceAttacking])
        }
    }

    #[doc(hidden)]
    pub fn is_embalm_or_eternalize(&self) -> bool {
        self.origin == ActivationOrigin::Graveyard
            && self.sorcery
            && self.cost.exile_self
            && matches!(
                self.mana_program().first(),
                Some(
                    Instruction::CreateEmbalmedSourceCopy
                        | Instruction::CreateEternalizedSourceCopy
                )
            )
    }

    #[doc(hidden)]
    pub fn is_ninjutsu(&self) -> bool {
        self.origin == ActivationOrigin::Hand
            && self
                .cost
                .additional
                .is_some_and(|cost| cost.kind == EffectChoiceKind::ReturnUnblockedAttacker)
            && self.program.contains(&Instruction::PutHandSourceAttacking)
    }

    pub const fn unearth(mana: ManaCost) -> Self {
        Self {
            origin: ActivationOrigin::Graveyard,
            sorcery: true,
            ..Self::untargeted(ActivationCost::mana(mana), &[Instruction::Unearth])
        }
    }

    #[doc(hidden)]
    pub fn lifetime_use_limit(&self) -> bool {
        self.exhaust || self.guard.once_per_incarnation()
    }

    #[doc(hidden)]
    pub fn has_use_limit(&self) -> bool {
        self.once_per_turn || self.lifetime_use_limit()
    }

    #[doc(hidden)]
    pub fn modes(&self) -> Option<&'static [SpellMode]> {
        match self.program.first() {
            Some(Instruction::Modal {
                modes,
                selection: ModeSelection::Choose | ModeSelection::Once | ModeSelection::OncePerTurn,
            }) => Some(modes),
            _ => None,
        }
    }
    #[doc(hidden)]
    pub fn life_x_cost(&self) -> bool {
        self.program.contains(&Instruction::ActivationLifeX)
    }
    fn equip_mode(&self) -> Option<EquipMode> {
        match self.program {
            [Instruction::Equip(mode)] if self.origin == ActivationOrigin::Battlefield => {
                Some(*mode)
            }
            _ => None,
        }
    }
    #[doc(hidden)]
    pub fn equip_discard_alternative(&self) -> bool {
        self.equip_mode() == Some(EquipMode::DiscardAlternative)
    }
    #[doc(hidden)]
    pub fn equip_pays_life_for_hand(&self) -> bool {
        self.equip_mode() == Some(EquipMode::LifeForHand)
    }
    #[doc(hidden)]
    pub fn is_equip(&self) -> bool {
        self.equip_mode().is_some()
    }
    #[doc(hidden)]
    pub fn exerts(&self) -> bool {
        let exerts = self
            .program
            .iter()
            .any(|instruction| matches!(instruction, Instruction::ExertCost));
        assert!(
            !exerts || self.origin == ActivationOrigin::Battlefield,
            "only battlefield permanents can be exerted"
        );
        exerts
    }
    #[doc(hidden)]
    pub fn player_counter_cost(&self) -> Option<PlayerCounterCost> {
        match self.program.first() {
            Some(Instruction::ActivationPlayerCounterCost(cost)) => Some(*cost),
            _ => None,
        }
    }
    #[doc(hidden)]
    pub fn source_counter_cost(&self) -> Option<CounterKind> {
        match self.program.first() {
            Some(
                Instruction::SourceCounterCost { kind }
                | Instruction::ActivationXWithSourceCounters { kind },
            ) => {
                // Ki is reserved separately from tapping. No ordinary mana
                // producer can consume it during the enclosing mana window.
                assert!(
                    self.origin == ActivationOrigin::Battlefield
                        && self.cost.remove.is_none()
                        && (self.cost.tap
                            || *kind == CounterKind::Ki
                            || (*kind == CounterKind::Loyalty && self.cost.loyalty == Some(0))),
                    "variable counter cost requires an independently reservable counter"
                );
                Some(*kind)
            }
            _ => None,
        }
    }
    #[doc(hidden)]
    pub fn source_counter_uses_mana_x(&self) -> bool {
        matches!(
            self.program.first(),
            Some(Instruction::ActivationXWithSourceCounters { .. })
        )
    }
    #[doc(hidden)]
    pub fn all_source_counter_cost(&self) -> Option<CounterKind> {
        match self.program.first()? {
            Instruction::AllSourceCounterCost { kind } => Some(*kind),
            _ => None,
        }
    }

    #[doc(hidden)]
    pub fn has_phyrexian_activation_cost(&self) -> bool {
        matches!(
            self.program.first(),
            Some(Instruction::PhyrexianActivationCost(_))
        )
    }

    #[doc(hidden)]
    pub fn phyrexian_activation_costs(&self) -> Vec<(ManaCost, u16)> {
        if !self.has_phyrexian_activation_cost() {
            return Vec::new();
        }
        assert!(
            self.mana_production().is_none(),
            "Phyrexian costs require a stack ability"
        );
        let symbols = self
            .program
            .iter()
            .map_while(|instruction| match *instruction {
                Instruction::PhyrexianActivationCost(color) => Some(PhyrexianSymbol::Mono(color)),
                _ => None,
            });
        mana_symbols::phyrexian_payment_options(
            ManaCost {
                colored: self.cost.colored,
                generic: self.cost.generic,
            },
            symbols,
        )
    }
    fn mana_program(&self) -> &'static [Instruction] {
        let first = self
            .program
            .iter()
            .take_while(|instruction| {
                matches!(
                    instruction,
                    Instruction::PhyrexianActivationCost(_)
                        | Instruction::AllSourceCounterCost { .. }
                        | Instruction::ActivationPlayerCounterCost(_)
                        | Instruction::RevealHandSourceCost
                )
            })
            .count();
        let program = &self.program[first..];
        program
            .strip_prefix(&[Instruction::ExertCost])
            .unwrap_or(program)
    }
    #[doc(hidden)]
    pub fn mana_followup(&self) -> Option<ManaFollowup> {
        ManaFollowup::from_program(self.mana_program())
    }
    /// A Time counter is removed after production if the same permanent is still present.
    #[doc(hidden)]
    pub fn mana_removes_time_counter(&self) -> bool {
        self.mana_followup() == Some(ManaFollowup::RemoveTime)
    }
    #[doc(hidden)]
    pub fn reveals_hand_source_as_cost(&self) -> bool {
        self.program.contains(&Instruction::RevealHandSourceCost)
    }

    #[doc(hidden)]
    pub fn mana_production(&self) -> Option<ManaProduction> {
        // Moving a card into a library as a cost makes this a stack ability (CR 605.1a).
        if self.cost.loyalty.is_some() || self.puts_source_on_library_bottom() {
            return None;
        }
        if let Some((_, mask)) = self.variable_counter_mana() {
            // The quantity is declared later. Retain the restriction from the
            // printed ability when freezing the initial activation.
            if mask == colors::ALL
                && let Instruction::AddManaScaled { quality, .. } = self.program[1]
            {
                return Some(ManaProduction::Tagged {
                    production: &ManaProduction::Combination {
                        mask: colors::ALL,
                        amount: 0,
                    },
                    quality,
                });
            }
            return Some(ManaProduction::Fixed([0; 6]));
        }
        match self.mana_program() {
            [Instruction::AddMana(production)]
            | [
                Instruction::AddMana(production),
                Instruction::Reflexive { .. }
                | Instruction::CopyNextInstantSorcery { .. }
                | Instruction::CopyNextSpell { .. },
            ] if !self.targets.has_targets() => Some(*production),
            [Instruction::AddMana(production), _]
                if !self.targets.has_targets() && self.mana_followup().is_some() =>
            {
                Some(*production)
            }
            _ => None,
        }
    }

    /// The amount is supplied by the selected counter payment, rather than the
    /// number of counters left on the source when it produces mana.
    #[doc(hidden)]
    pub fn variable_counter_mana(&self) -> Option<(CounterKind, u8)> {
        let [
            Instruction::SourceCounterCost { kind },
            Instruction::AddManaScaled {
                players: PlayerSet::Controller,
                unit,
                amount: AmountValue::PaidSourceCounterQuantity(paid),
                quality,
            },
        ] = self.program
        else {
            return None;
        };
        if kind != paid
            || (*unit != ManaUnit::Combination && **quality != ManaQuality::ORDINARY)
            || self.targets.has_targets()
            || !self.cost.tap
            || self.origin != ActivationOrigin::Battlefield
        {
            return None;
        }
        let mask = match unit {
            ManaUnit::Colorless => 1 << 5,
            ManaUnit::Colored(color) => 1 << color.index(),
            ManaUnit::Combination => colors::ALL,
            _ => return None,
        };
        Some((*kind, mask))
    }
}

/// Immutable zone replacement behavior; each of these replaces a graveyard event.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZoneReplacementRule {
    RevealShuffleSelf,
    /// Exile this exact permanent if it would die with its ability active.
    ExileSelfCreatureDeath,
    /// Exile this permanent instead of a battlefield-to-graveyard move.
    /// Its last controller takes an extra turn only if this replacement wins.
    ExileSelfForExtraTurn,
    /// Replace this permanent's death with exile bearing these counters.
    ExileSelfDeathWithCounters {
        kind: CounterKind,
        amount: u16,
    },
    /// This object replaces its own movement to a graveyard from any zone.
    ExileSelfInsteadOfGraveyard,
    ExileInstantSorceryCards,
    ExileAllCardsAndTokens,
    /// Replace cards and tokens entering the replacement source's controller's graveyard.
    ExileControllerGraveyard,
    /// A cycling card entering this controller’s graveyard outside its cycling cost.
    ExileControllerGraveyardCyclingCards,
    /// Exile physical cards entering an opponent's graveyard from any zone.
    ExileOpponentGraveyardCards,
    /// Use the card's type in the zone it is leaving, including current
    /// creature type on the battlefield. Former control is immaterial.
    ExileOpponentCreatureCards,
    /// Link the exile of an opponent-owned card with a different or absent former controller.
    ExileUncontrolledOpponentGraveyardCardsLinked,
    ExileOpposingCreatureDeath {
        ability: u16,
    },
    /// A separate trigger only for a nontoken creature actually exiled by this provider.
    ExileOpposingNontokenCreatureDeath {
        ability: u16,
    },
    /// Replace one opposing nontoken creature death, creating a token immediately.
    ExileOpposingNontokenCreatureDeathCreateToken(Card),
    ExileOpposingCreatureDeathPlain,
    /// Track creatures actually exiled by this replacement and its exact source.
    ExileOpposingCreatureDeathLinked,
    /// Exile a dying creature damaged this turn by a source this permanent’s controller controlled.
    ExileCreatureDamagedByController,
    /// Replace a creature's death only while the exact permanent that damaged it this turn has this ability.
    ExileCreatureDamagedBySource,
    /// Exile opposing nontoken creatures that would die, with a linked life gain.
    ExileOpposingNontokenCreatureDeathLinked {
        life: u8,
    },
    /// Mark a nontoken creature an opponent controlled on its new exile incarnation.
    ExileOpposingNontokenCreatureDeathWithCounter(CounterKind),
    OpponentDiscardToBattlefield,
}

/// Implemented static keyword flags. Other keyword cards remain unsupported.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(transparent)]
pub struct Keywords(u64);

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Keywords {
    pub const FLYING: Self = Self(1);
    pub const REACH: Self = Self(2);
    pub const HASTE: Self = Self(4);
    pub const VIGILANCE: Self = Self(8);
    pub const DEFENDER: Self = Self(16);
    pub const FLASH: Self = Self(32);
    pub const LIFELINK: Self = Self(64);
    pub const DEATHTOUCH: Self = Self(128);
    pub const TRAMPLE: Self = Self(256);
    pub const FIRST_STRIKE: Self = Self(512);
    pub const DOUBLE_STRIKE: Self = Self(1024);
    pub const CANT_BLOCK: Self = Self(2048);
    pub const NONE: Self = Self(0);
    pub const HEXPROOF: Self = Self(4096);
    pub const INDESTRUCTIBLE: Self = Self(8192);
    pub const CANT_BE_BLOCKED: Self = Self(16384);
    pub const MENACE: Self = Self(32768);
    pub const MAX_ONE_BLOCKER: Self = Self(65536);
    pub const MIN_THREE_BLOCKERS: Self = Self(131072);
    pub const NO_TOKEN_BLOCKERS: Self = Self(262144);
    pub const CHANGELING: Self = Self(524288);
    pub const SKULK: Self = Self(1048576);
    pub const NO_POWER_LE_TWO_BLOCKERS: Self = Self(2097152);
    pub const NO_POWER_GE_THREE_BLOCKERS: Self = Self(4194304);
    /// Equivalent evasion text does not itself grant the skulk keyword.
    pub const NO_GREATER_POWER_BLOCKERS: Self = Self(8388608);
    pub const PREVENT_COMBAT_TO: Self = Self(16777216);
    pub const PREVENT_COMBAT_BY: Self = Self(33554432);
    pub const NO_HUMAN_BLOCKERS: Self = Self(67108864);
    pub const PROTECTION_EVERYTHING: Self = Self(134217728);
    pub const PROTECTION_INSTANT_SORCERY: Self = Self(268435456);
    /// A resolved blocking rule, not an ability granted to its recipient.
    pub const ONLY_HASTE_BLOCKERS: Self = Self(536870912);
    /// Contribution bonus while paying crew or saddle costs.
    pub const CREW_SADDLE_PLUS_TWO: Self = Self(1073741824);
    /// The spell prevents further spells and nonmana activations while on the stack.
    pub const SPLIT_SECOND: Self = Self(1u64 << 31);
    pub const PROTECTION_WHITE: Self = Self(1u64 << 32);
    pub const PROTECTION_BLUE: Self = Self(1u64 << 33);
    pub const PROTECTION_BLACK: Self = Self(1u64 << 34);
    pub const PROTECTION_RED: Self = Self(1u64 << 35);
    pub const PROTECTION_GREEN: Self = Self(1u64 << 36);
    /// Both the blocking restriction and the attack-triggered delayed sacrifice.
    pub const DECAYED: Self = Self(1u64 << 37);
    /// Hexproof qualified by an opposing source having exactly one color.
    pub const HEXPROOF_MONOCOLORED: Self = Self(1u64 << 38);
    /// A granted static ability, removed with the recipient's other abilities.
    pub const CANT_BE_SACRIFICED: Self = Self(1u64 << 39);
    /// Damage to creatures is dealt in the form of -1/-1 counters.
    pub const WITHER: Self = Self(1u64 << 45);
    /// Protection considers the source controller, including captured damage LKI.
    pub const PROTECTION_OPPONENTS: Self = Self(1u64 << 46);
    /// Hexproof qualified by any color the protected object currently has.
    pub const HEXPROOF_OWN_COLORS: Self = Self(1u64 << 47);
    /// Independent replacements that offer a +1/+1 counter or permanent haste.
    pub const RIOT: Self = Self(1u64 << 48);
    /// Resolution-only spell exile with one delayed free cast.
    pub const REBOUND: Self = Self(1u64 << 49);
    pub const HEXPROOF_INSTANTS: Self = Self(1u64 << 50);
    pub const HEXPROOF_MULTICOLORED: Self = Self(1u64 << 51);
    /// A removable ability that uses toughness for combat damage assignment.
    pub const COMBAT_DAMAGE_BY_TOUGHNESS: Self = Self(1u64 << 52);
    pub const PROTECTION_COLORLESS: Self = Self(1u64 << 53);
    pub const PROTECTION_MULTICOLORED: Self = Self(1u64 << 54);
    /// Contributes two additional power to a Vehicle crew cost.
    pub const CREW_VEHICLES_PLUS_TWO: Self = Self(1u64 << 55);
    /// An effective ability of the recipient permanent, including an attachment grant.
    pub const CANT_LOSE_GAME_AND_OPPONENTS_CANT_WIN: Self = Self(1u64 << 56);
    pub const PROTECTION_ABILITIES: Self = Self(
        Self::PROTECTION_EVERYTHING.0
            | Self::PROTECTION_INSTANT_SORCERY.0
            | Self::PROTECTION_OPPONENTS.0
            | Self::PROTECTION_COLORLESS.0
            | Self::PROTECTION_MULTICOLORED.0
            | Self::PROTECTION_PLANESWALKERS.0
            | Self::PROTECTION_ODD.0
            | Self::PROTECTION_EVEN.0
            | (31u64 << 32),
    );
    /// A resolved blocking restriction, independent of the attacker's abilities.
    pub const ONLY_FLYING_OR_REACH_BLOCKERS: Self = Self(1u64 << 57);
    pub const HEXPROOF_PLANESWALKERS: Self = Self(1u64 << 58);
    pub const PROTECTION_PLANESWALKERS: Self = Self(1u64 << 59);
    pub const ASSIGN_AS_UNBLOCKED: Self = Self(1u64 << 60);
    pub const PROTECTION_ODD: Self = Self(1u64 << 61);
    pub const PROTECTION_EVEN: Self = Self(1u64 << 62);
    /// Present even when a creature spell is cast normally.
    pub const MUTATE: Self = Self(1u64 << 63);
    const HEXPROOF_COLOR_SHIFT: u32 = 40;
    /// Hexproof and all supported qualifications, preserving each ability's restriction.
    pub const HEXPROOF_ABILITIES: Self = Self(
        Self::HEXPROOF.0
            | Self::HEXPROOF_MONOCOLORED.0
            | Self::HEXPROOF_OWN_COLORS.0
            | Self::HEXPROOF_INSTANTS.0
            | Self::HEXPROOF_MULTICOLORED.0
            | Self::HEXPROOF_PLANESWALKERS.0
            | (31u64 << Self::HEXPROOF_COLOR_SHIFT),
    );
    pub const fn hexproof_from_color(color: ChoiceColor) -> Self {
        Self(1u64 << (Self::HEXPROOF_COLOR_SHIFT + color.index() as u32))
    }
    #[doc(hidden)]
    pub const fn hexproof_colors(self) -> u8 {
        ((self.0 >> Self::HEXPROOF_COLOR_SHIFT) & 31) as u8
    }
    pub const fn protection_from_color(color: ChoiceColor) -> Self {
        match color {
            ChoiceColor::White => Self::PROTECTION_WHITE,
            ChoiceColor::Blue => Self::PROTECTION_BLUE,
            ChoiceColor::Black => Self::PROTECTION_BLACK,
            ChoiceColor::Red => Self::PROTECTION_RED,
            ChoiceColor::Green => Self::PROTECTION_GREEN,
        }
    }
    #[doc(hidden)]
    pub const fn protection_colors(self) -> u8 {
        ((self.0 >> 32) & 31) as u8
    }
    #[doc(hidden)]
    pub fn has_qualified_protection(self) -> bool {
        self.protection_colors() != 0
            || self.intersects(
                Self::PROTECTION_INSTANT_SORCERY
                    .union(Self::PROTECTION_COLORLESS)
                    .union(Self::PROTECTION_MULTICOLORED)
                    .union(Self::PROTECTION_PLANESWALKERS),
            )
    }
    /// CR702.16 checks the source's qualities, independently of its controller.
    #[doc(hidden)]
    pub fn protects_from(self, colors: u8, kinds: u16) -> bool {
        self.contains(Self::PROTECTION_EVERYTHING)
            || self.protection_colors() & colors != 0
            || (self.contains(Self::PROTECTION_COLORLESS) && colors == 0)
            || (self.contains(Self::PROTECTION_MULTICOLORED) && colors.count_ones() > 1)
            || (self.contains(Self::PROTECTION_INSTANT_SORCERY) && kinds & INSTANT_OR_SORCERY != 0)
            || (self.contains(Self::PROTECTION_PLANESWALKERS) && kinds & PLANESWALKER_KIND != 0)
    }
    #[doc(hidden)]
    pub fn protects_from_parity(self, source_odd: impl FnOnce() -> Option<bool>) -> bool {
        let both = Self::PROTECTION_ODD.union(Self::PROTECTION_EVEN);
        self.intersects(both)
            && self.contains(match source_odd() {
                Some(true) => Self::PROTECTION_ODD,
                Some(false) => Self::PROTECTION_EVEN,
                // A spell with undeclared X could still satisfy either parity.
                None => both,
            })
    }
    #[doc(hidden)]
    pub fn protects_from_controller(
        self,
        colors: u8,
        kinds: u16,
        opponent: bool,
        source_odd: impl FnOnce() -> bool,
    ) -> bool {
        self.protects_from(colors, kinds)
            || (opponent && self.contains(Self::PROTECTION_OPPONENTS))
            || self.protects_from_parity(|| Some(source_odd()))
    }
    #[doc(hidden)]
    pub const fn is_single_keyword(self) -> bool {
        self.0.is_power_of_two()
    }

    pub fn contains(self, keyword: Self) -> bool {
        self.0 & keyword.0 == keyword.0
    }
    pub const fn intersects(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
    #[doc(hidden)]
    pub const fn intersection(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
    /// Default resolving grants use these bits for direct rule restrictions.
    /// Explicit ability grants keep these bits in the removable ability set.
    #[doc(hidden)]
    pub const fn resolution_rules(self) -> Self {
        Self(
            self.0
                & (Self::CANT_BLOCK.0
                    | Self::CANT_BE_BLOCKED.0
                    | Self::MAX_ONE_BLOCKER.0
                    | Self::MIN_THREE_BLOCKERS.0
                    | Self::NO_TOKEN_BLOCKERS.0
                    | Self::NO_POWER_LE_TWO_BLOCKERS.0
                    | Self::NO_POWER_GE_THREE_BLOCKERS.0
                    | Self::NO_GREATER_POWER_BLOCKERS.0
                    | Self::PREVENT_COMBAT_TO.0
                    | Self::PREVENT_COMBAT_BY.0
                    | Self::ONLY_HASTE_BLOCKERS.0
                    | Self::ONLY_FLYING_OR_REACH_BLOCKERS.0),
        )
    }
    #[doc(hidden)]
    pub const fn without(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }
}

/// Checked against the physical starting deck before any cards are drawn.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CompanionCondition {
    EvenManaValues,
    UniqueManaSymbols,
    CreatureSubtypes(&'static [&'static str]),
    MinimumNonlandManaValue(u64),
    MaximumPermanentManaValue(u64),
    UniqueNonlandNames,
    OddNonlandManaValues,
    SharedNonlandType,
    MinimumExtraCards(u16),
    ActivatedPermanents,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, Serialize)]
pub struct CardInfo {
    pub name: &'static str,
    pub oracle_id: Option<&'static str>,
    pub mana_cost: &'static str,
    pub type_line: &'static str,
    pub oracle_keywords: &'static [&'static str],
    pub standard_legal: bool,
    pub legendary: bool,
    pub implemented: bool,
    pub keywords: Keywords,
    pub deck_limit: Option<u8>,
}

/// Immutable characteristics of a fixed creature token. Colors use W/U/B/R/G bits.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct TokenInfo {
    /// Catalogue-scoped factory lookup identity, distinct from the copied name.
    pub factory_identity: &'static str,
    pub name: &'static str,
    pub subtypes: &'static str,
    pub colors: u8,
}

/// Immutable abilities of a generated command-zone emblem.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct EmblemInfo {
    pub oracle_text: &'static str,
}

/// Self replacement evaluated against the battlefield immediately before entry.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryTapped {
    UnlessPlainsOrIsland,
    UnlessControlsEitherSubtype(&'static str, &'static str),
    Never,
    Always,
    OpponentsTurn,
    DuringFirstThreeTurns,
    UnlessBasic,
    /// Count basic lands this player controls before the entry batch.
    UnlessControlsBasicLands(u16),
    UnlessAtMostTwo,
    /// Count other lands already controlled before this entry batch.
    IfOtherLandsAtLeast(u16),
    UnlessAtLeastTwo,
    UnlessLowLife,
    UnlessPlaneswalker,
    UnlessControlsSubtype(&'static str),
    /// Count permanents of this subtype before the incoming batch.
    UnlessControlsSubtypeCount {
        subtype: &'static str,
        minimum: u16,
    },
    UnlessControlsLegendaryCreatureOfColor(ChoiceColor),
    PayLife(u32),
    UnlessBehold(&'static str),
    /// Reveal a card of this subtype or already control a permanent of that subtype.
    UnlessRevealOrControlSubtype(&'static str),
    /// Reveal a hand card with either subtype as this enters, or it enters tapped.
    UnlessRevealEitherSubtype(&'static str, &'static str),
    ChosenXAtMost(u32),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Debug)]
pub struct Definition {
    pub info: CardInfo,
    pub effect: Effect,
    pub triggers: &'static [TriggeredAbility],
    pub activated: &'static [ActivatedAbility],
    pub enters: InitialCounters,
    pub entry: EntryTapped,
    pub kind: u16,
    pub basic: bool,
    pub mana_color: Option<usize>,
    pub colored: Mana,
    pub generic: u32,
}

#[doc(hidden)]
#[path = "card_definitions/mod.rs"]
pub mod authored;

#[doc(hidden)]
#[path = "catalogue.rs"]
pub mod generated;
pub use generated::{CREATURE_TYPES, CatalogueEntry};

/// Creature types from the pinned Comprehensive Rules, including Time Lord.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub fn is_creature_type(subtype: &str) -> bool {
    CREATURE_TYPES.binary_search(&subtype).is_ok()
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn printed_subtype(type_line: &str, subtype: &str) -> bool {
    let Some((_, types)) = type_line.split_once(" — ") else {
        return false;
    };
    if subtype == "Time Lord" {
        let mut words = types.split_whitespace();
        while let Some(word) = words.next() {
            if word == "Time" && words.next() == Some("Lord") {
                return true;
            }
        }
        false
    } else {
        // CR205.3m defines one two-word creature type, not separate Time/Lord types.
        subtype != "Time" && subtype != "Lord" && types.split_whitespace().any(|ty| ty == subtype)
    }
}

/// Mana is W U B R G C; C is colorless. Generic costs deliberately have no colour slot.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub type Mana = [u32; 6];

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Card {
    /// Constructor for generated, catalogue-scoped metadata. Prefer `from_name`.
    /// An out-of-catalogue ID will panic when its characteristics are queried.
    #[doc(hidden)]
    pub const fn from_catalogue_id(index: u16) -> Self {
        Self(index)
    }
    /// Supported physical cards in the catalogue linked into this application.
    pub const ALL: generated::SupportedCards = generated::SupportedCards;

    #[cfg(feature = "test-support")]
    #[doc(hidden)]
    pub const fn test_index(index: u16) -> Self {
        Self(index)
    }

    #[doc(hidden)]
    pub fn attached_subtype(self) -> Option<&'static str> {
        self.static_fragments()
            .find_map(|fragment| match *fragment {
                StaticAbilityFragment::AttachedSubtype(value) => Some(value),
                _ => None,
            })
    }
    #[doc(hidden)]
    pub fn replacement_effects(self) -> impl Iterator<Item = &'static ReplacementSpec> {
        self.static_fragments()
            .filter_map(|fragment| match fragment {
                StaticAbilityFragment::Replacement(_, spec) => Some(spec),
                _ => None,
            })
    }
    /// Intrinsic colors (W=1, U=2, B=4, R=8, G=16), including both hybrid halves
    /// and token colors. Unsupported multiple-face identities describe the front.
    #[inline]
    pub fn colors(self) -> u8 {
        // Production masks come from Oracle. A test fixture can give a colored face devoid.
        #[cfg(feature = "test-support")]
        if fixture_rules::rules(self).is_some_and(|rules| rules.extras.devoid) {
            return 0;
        }
        generated::catalogue().colors[self.index()]
    }
    /// Printed color identity of a physical deck card, as a WUBRG bitmask.
    /// This includes symbols in rules text and on its other faces.
    pub fn color_identity(self) -> u8 {
        generated::catalogue().color_identities[self.index()]
    }
    /// Intrinsic subtype membership in every zone. Use ObjectView for live type effects.
    pub fn has_subtype(self, subtype: &str) -> bool {
        self.keywords().contains(Keywords::CHANGELING) && is_creature_type(subtype)
            || printed_subtype(self.info().type_line, subtype)
            || subtype == "Room" && (self.room().is_some() || self.room_parent().is_some())
            || (self.kind_mask() & (CREATURE_KIND | KINDRED_KIND) != 0
                && self
                    .intrinsic_creature_subtype_bundles()
                    .any(|types| types.contains(&subtype)))
    }
    #[doc(hidden)]
    pub fn intrinsic_creature_subtype_bundles(
        self,
    ) -> impl Iterator<Item = &'static [&'static str]> {
        self.static_ability_groups()
            .iter()
            .filter(|group| group.first_layer == AbilityLayer::Type)
            .flat_map(|group| group.fragments)
            .filter_map(|fragment| match *fragment {
                StaticAbilityFragment::IntrinsicCreatureSubtypes(types) => Some(types),
                _ => None,
            })
    }
    pub fn from_name(name: &str) -> Option<Self> {
        // Accept the foundation's JSON tokens as aliases for canonical names.
        let canonical = match name {
            "GrizzlyBears" => "Grizzly Bears",
            "GoblinPiker" => "Goblin Piker",
            "HillGiant" => "Hill Giant",
            "LlanowarElves" => "Llanowar Elves",
            "LightningBolt" => "Lightning Bolt",
            "GiantGrowth" => "Giant Growth",
            _ => name,
        };
        generated::catalogue()
            .names
            .binary_search_by_key(&canonical, |&(name, _)| name)
            .ok()
            .map(|index| Self(generated::catalogue().names[index].1))
    }
    pub fn catalogue() -> impl ExactSizeIterator<Item = Card> {
        (0..generated::catalogue().definitions.len()).map(|index| Card(index as u16))
    }
    pub fn catalogue_len() -> usize {
        generated::catalogue().definitions.len()
    }
    #[inline]
    pub fn info(self) -> &'static CardInfo {
        &generated::catalogue().definitions[self.0 as usize].info
    }
    /// Stable catalogue lookup/serialization identity, distinct from a token copy's printed name.
    pub fn identity(self) -> &'static str {
        if let Some(identity) = generated::physical_identity(self) {
            return identity;
        }
        if let Some(identity) =
            authored::rules(self).and_then(|rules| rules.extras.prepared_identity)
        {
            return identity;
        }
        generated::adventure_identity(self).unwrap_or_else(|| {
            self.token_info()
                .map_or(self.name(), |token| token.factory_identity)
        })
    }
    /// Actual rules name, shared as a regular string across all games.
    /// Token recipes may share a name; use `identity()` for stable lookup.
    pub fn name(self) -> &'static str {
        self.token_info()
            .map_or(self.info().name, |token| token.name)
    }
    pub fn is_legendary(self) -> bool {
        self.info().legendary
    }
    pub fn dash_cost(self) -> Option<ManaCost> {
        authored::extras(self).dash_cost
    }
    pub fn has_devoid(self) -> bool {
        authored::rules(self).is_some_and(|rules| rules.extras.devoid)
    }
    pub fn is_snow(self) -> bool {
        authored::rules(self).is_some_and(|rules| rules.extras.snow)
    }
    pub fn is_supported(self) -> bool {
        self.info().implemented
    }
    pub fn is_standard_legal(self) -> bool {
        self.info().standard_legal
    }
    pub fn token_info(self) -> Option<&'static TokenInfo> {
        generated::token_info(self)
    }
    pub fn emblem_info(self) -> Option<&'static EmblemInfo> {
        generated::emblem_info(self)
    }
    pub fn is_emblem(self) -> bool {
        self.emblem_info().is_some()
    }
    /// Closed battlefield casting restrictions; unsupported bodies emit no rule.
    #[doc(hidden)]
    pub fn static_cast_restriction(self) -> u8 {
        self.static_fragments()
            .fold(0, |mask, fragment| match *fragment {
                StaticAbilityFragment::StaticCastRestriction(value) => mask | value,
                _ => mask,
            })
    }
    /// Executable prohibition for this card's own spell while on the stack.
    /// Unsupported bodies do not emit this metadata.
    pub fn cannot_be_countered(self) -> bool {
        generated::uncounterable(self)
    }
    #[doc(hidden)]
    pub fn cannot_be_countered_at_x(self, x: Option<u32>) -> bool {
        self.cannot_be_countered()
            || x.zip(authored::extras(self).uncounterable_x_minimum)
                .is_some_and(|(x, minimum)| x >= minimum)
    }
    #[doc(hidden)]
    pub fn uncounterable_stat_minimum(self) -> Option<(StatValue, u16)> {
        authored::extras(self).uncounterable_stat_minimum
    }
    #[doc(hidden)]
    pub fn uncounterable_if_cast_with_revealed_or_controlled_subtype(self) -> bool {
        authored::extras(self).uncounterable_if_cast_with_revealed_or_controlled_subtype
    }
    #[doc(hidden)]
    pub fn exhaust_mask(self) -> u64 {
        generated::exhaust_mask(self)
    }
    #[doc(hidden)]
    pub fn retain_lifetime_activation_uses(self, used: u64) -> u64 {
        if used == 0 {
            return 0;
        }
        let mut retained = used & self.exhaust_mask();
        let mut candidates = used & !retained;
        let abilities = self.activations();
        while candidates != 0 {
            let index = candidates.trailing_zeros();
            let bit = 1 << index;
            candidates &= !bit;
            if abilities
                .get(index as usize)
                .is_some_and(|ability| ability.guard.once_per_incarnation())
            {
                retained |= bit;
            }
        }
        retained
    }
    pub fn is_token(self) -> bool {
        self.token_info().is_some()
    }
    pub fn vehicle_stats(self) -> Option<(i128, i128)> {
        generated::vehicle_stats(self).map(|s| (s.power, s.toughness))
    }
    /// Immutable inset spell definition; never a second physical deck card.
    #[doc(hidden)]
    pub fn transforming_double_face(self) -> bool {
        authored::extras(self).transforming_double_face
    }
    #[doc(hidden)]
    pub fn bound_face(self) -> Option<DayNight> {
        authored::rules(self).and_then(|rules| rules.extras.bound_face)
    }
    #[doc(hidden)]
    pub fn linked_exile_emblem_as_enters(self) -> Option<Card> {
        authored::rules(self)?.extras.linked_exile_emblem_as_enters
    }
    #[doc(hidden)]
    pub fn establishes_day_as_enters(self) -> bool {
        authored::rules(self).is_some_and(|rules| rules.extras.establishes_day_as_enters)
    }
    #[doc(hidden)]
    pub fn as_transform_effect(self) -> Option<AsTransformEffect> {
        authored::rules(self).and_then(|rules| rules.extras.as_transform)
    }
    pub fn is_dungeon(self) -> bool {
        matches!(self.effect(), Effect::Dungeon)
    }
    pub fn dungeon_rooms(self) -> &'static [DungeonRoom] {
        authored::rules(self).map_or(&[], |rules| rules.extras.dungeon_rooms)
    }
    pub fn room(self) -> Option<&'static RoomSpec> {
        authored::rules(self).and_then(|rules| rules.extras.room)
    }
    pub fn split_faces(self) -> Option<[Card; 2]> {
        authored::rules(self).and_then(|rules| rules.extras.split_faces)
    }
    #[doc(hidden)]
    pub fn fuse_faces(self) -> Option<[Card; 2]> {
        let extras = authored::extras(self);
        if extras.fuse {
            extras.split_faces
        } else {
            None
        }
    }
    #[doc(hidden)]
    pub fn split_parent(self) -> Option<Card> {
        authored::rules(self).and_then(|rules| rules.extras.split_parent)
    }
    #[doc(hidden)]
    pub fn has_aftermath(self) -> bool {
        authored::extras(self).aftermath
    }
    #[doc(hidden)]
    pub fn has_conditional_static_groups(self) -> bool {
        authored::rules(self).is_some_and(|rules| {
            let extras = rules.extras;
            extras.room.is_some()
                || matches!(extras.entry_choice, Some(EntryChoiceKind::NamedModes(_)))
                || !extras.solved_static_groups.is_empty()
        })
    }
    #[doc(hidden)]
    pub fn room_parent(self) -> Option<Card> {
        authored::rules(self).and_then(|rules| rules.extras.room_parent)
    }
    #[doc(hidden)]
    pub fn room_half(self) -> Option<(Card, RoomDoor)> {
        let room = self.room_parent()?;
        let spec = room.room()?;
        RoomDoor::ALL
            .into_iter()
            .find(|door| spec.halves[door.index()] == self)
            .map(|door| (room, door))
    }
    pub fn back_face(self) -> Option<Card> {
        #[cfg(feature = "test-support")]
        if let Some(face) = fixture_rules::paired_face(self, true) {
            return Some(face);
        }
        generated::back_face(self)
    }
    pub fn face_parent(self) -> Option<Card> {
        #[cfg(feature = "test-support")]
        if let Some(face) = fixture_rules::paired_face(self, false) {
            return Some(face);
        }
        generated::face_parent(self)
    }
    pub fn front_face(self) -> Card {
        self.face_parent()
            .or_else(|| self.prototype_parent())
            .or_else(|| self.bestow_parent())
            .unwrap_or(self)
    }
    pub fn bestow(self) -> Option<(Card, ManaCost)> {
        authored::rules(self).and_then(|rules| rules.extras.bestow)
    }
    pub fn bestow_parent(self) -> Option<Card> {
        authored::rules(self).and_then(|rules| rules.extras.bestow_parent)
    }
    pub fn prototype(self) -> Option<Card> {
        authored::rules(self).and_then(|rules| rules.extras.prototype)
    }
    pub fn prototype_parent(self) -> Option<Card> {
        authored::rules(self).and_then(|rules| rules.extras.prototype_parent)
    }
    pub fn is_meld_face(self) -> bool {
        authored::rules(self).is_some_and(|rules| rules.extras.meld_face)
    }
    #[doc(hidden)]
    pub fn other_face(self) -> Option<Card> {
        self.back_face().or_else(|| self.face_parent())
    }
    pub fn adventure_spell(self) -> Option<Card> {
        generated::adventure_spell(self)
    }
    /// Homogeneous optional target group whose maximum is the chosen X.
    #[doc(hidden)]
    pub fn life_x_cost(self) -> bool {
        authored::rules(self).is_some_and(|r| r.extras.life_x_cost)
    }
    #[doc(hidden)]
    pub fn spell_cannot_be_copied(self) -> bool {
        authored::rules(self).is_some_and(|r| r.extras.spell_cannot_be_copied)
    }
    #[doc(hidden)]
    pub fn records_approach_cast(self) -> bool {
        authored::extras(self).record_approach_cast
    }

    #[doc(hidden)]
    pub fn records_modified_creatures_at_cast(self) -> bool {
        authored::rules(self).is_some_and(|rules| rules.extras.record_modified_creatures_at_cast)
    }
    #[doc(hidden)]
    pub fn cast_controlled_subtype(self) -> Option<&'static str> {
        authored::rules(self).and_then(|rules| rules.extras.cast_controlled_subtype)
    }
    #[doc(hidden)]
    pub fn is_prepared_face(self) -> bool {
        authored::rules(self).is_some_and(|rules| rules.extras.prepared_identity.is_some())
    }
    #[doc(hidden)]
    pub fn prepared_spell(self) -> Option<Card> {
        authored::rules(self).and_then(|rules| rules.extras.prepared_spell)
    }
    #[doc(hidden)]
    pub fn x_complement_entry_counters(self) -> Option<(CounterKind, u32)> {
        authored::rules(self).and_then(|rules| rules.extras.x_complement_entry_counters)
    }
    #[doc(hidden)]
    pub fn enters_prepared(self) -> bool {
        authored::rules(self).is_some_and(|rules| rules.extras.enters_prepared)
    }
    pub fn adventure_parent(self) -> Option<Card> {
        generated::adventure_parent(self)
    }
    /// Immutable Omen inset spell; never a separate physical card.
    pub fn omen_spell(self) -> Option<Card> {
        generated::omen_spell(self)
    }
    pub fn omen_parent(self) -> Option<Card> {
        generated::omen_parent(self)
    }
    pub fn inset_parent(self) -> Option<Card> {
        self.adventure_parent().or_else(|| self.omen_parent())
    }
    #[doc(hidden)]
    pub fn mayhem_cost_options(self) -> Option<ManaCostOptions> {
        let extras = authored::rules(self)?.extras;
        Some(ManaCost::options(
            Some(extras.mayhem_cost?),
            extras.mayhem_cost_alternatives,
        ))
    }
    #[doc(hidden)]
    pub fn has_mayhem_land(self) -> bool {
        authored::rules(self).is_some_and(|rules| rules.extras.mayhem_land)
    }
    #[doc(hidden)]
    pub fn harmonize_cost(self) -> Option<ManaCost> {
        authored::rules(self).and_then(|r| r.extras.harmonize_cost)
    }
    #[doc(hidden)]
    pub fn harmonize_x_symbols(self) -> u8 {
        authored::rules(self).map_or(0, |r| r.extras.harmonize_x_symbols)
    }
    #[doc(hidden)]
    pub fn sneak_cost_options(self) -> impl Iterator<Item = ManaCost> {
        let extras = authored::rules(self).map(|rules| rules.extras);
        extras
            .and_then(|extras| extras.sneak_cost)
            .into_iter()
            .chain(
                extras
                    .into_iter()
                    .flat_map(|extras| extras.sneak_costs.iter().copied()),
            )
    }
    #[doc(hidden)]
    pub fn web_slinging_cost(self) -> Option<ManaCost> {
        authored::rules(self).and_then(|rules| rules.extras.web_slinging_cost)
    }
    #[doc(hidden)]
    pub fn beam_me_up_cost(self) -> Option<ManaCost> {
        authored::rules(self).and_then(|rules| rules.extras.beam_me_up_cost)
    }
    #[doc(hidden)]
    pub fn self_exile_cast(self) -> bool {
        authored::rules(self).is_some_and(|rules| rules.extras.self_exile_cast)
    }
    #[doc(hidden)]
    pub fn disguise_spec(self) -> Option<DisguiseSpec> {
        let extras = authored::rules(self)?.extras;
        extras
            .disguise
            .or_else(|| extras.disguise_cost.map(DisguiseSpec::fixed))
    }
    #[doc(hidden)]
    pub fn morph_spec(self) -> Option<MorphSpec> {
        authored::rules(self)?.extras.morph
    }
    #[doc(hidden)]
    pub fn morph_cost(self) -> Option<MorphCost> {
        let extras = authored::rules(self)?.extras;
        extras
            .morph
            .map(MorphCost::Mana)
            .or_else(|| extras.reveal_morph.map(MorphCost::Reveal))
    }
    pub fn warp_cost(self) -> Option<ManaCost> {
        self.warp_spec().map(|spec| spec.mana)
    }
    #[doc(hidden)]
    pub fn impending_spec(self) -> Option<ImpendingSpec> {
        authored::rules(self).and_then(|rules| rules.extras.impending)
    }
    #[doc(hidden)]
    pub fn overload(self) -> Option<&'static OverloadSpec> {
        authored::rules(self)?.extras.overload
    }
    #[doc(hidden)]
    pub fn cleave(self) -> Option<&'static CleaveSpec> {
        authored::rules(self)?.extras.cleave
    }
    #[doc(hidden)]
    pub fn awaken(self) -> Option<&'static AwakenSpec> {
        authored::rules(self)?.extras.awaken
    }
    #[doc(hidden)]
    pub fn mutate_spec(self) -> Option<&'static MutateSpec> {
        authored::rules(self)?.extras.mutate
    }
    #[doc(hidden)]
    pub fn warp_spec(self) -> Option<WarpSpec> {
        authored::rules(self)
            .and_then(|rules| rules.extras.warp.copied())
            .or_else(|| generated::warp_cost(self).map(WarpSpec::fixed))
    }
    pub fn plot_cost(self) -> Option<ManaCost> {
        generated::plot_cost(self)
    }
    pub fn disturb_cost(self) -> Option<ManaCost> {
        authored::rules(self).and_then(|rules| rules.extras.disturb_cost)
    }
    #[doc(hidden)]
    pub fn foretell_x_symbols(self) -> u8 {
        authored::rules(self).map_or(0, |rules| rules.extras.foretell_x_symbols)
    }
    pub fn suspend_cost(self) -> Option<SuspendCost> {
        authored::rules(self).and_then(|rules| rules.extras.suspend)
    }
    pub fn foretell_cost(self) -> Option<ManaCost> {
        authored::rules(self).and_then(|rules| rules.extras.foretell_cost)
    }
    #[doc(hidden)]
    pub fn mana_additional_alternative(self) -> Option<ManaCost> {
        let r = authored::rules(self)?;
        if let Some(extra) = r.extras.additional_mana_alternative {
            return Some(extra);
        }
        if !r.extras.mana_alternative_replaces_additional {
            return None;
        }
        let mut fee = *r.extras.cost_alternatives.first()?;
        let (colored, generic) = self.cost();
        for (amount, base) in fee.colored.iter_mut().zip(colored) {
            *amount = amount.checked_sub(base)?;
        }
        fee.generic = fee.generic.checked_sub(generic)?;
        Some(fee)
    }
    #[doc(hidden)]
    pub fn flashback_additional(self) -> Option<AdditionalCost> {
        authored::rules(self).and_then(|r| r.extras.flashback_additional)
    }
    #[doc(hidden)]
    pub fn flashback_uses_counter_x(self) -> bool {
        self.flashback_additional().is_some_and(|cost| {
            matches!(
                cost.kind,
                EffectChoiceKind::RemoveChosenXPermanentCounters { .. }
            )
        })
    }
    #[doc(hidden)]
    pub fn additional_cost(self) -> Option<AdditionalCost> {
        generated::additional_cost(self)
    }
    #[doc(hidden)]
    pub fn static_ability_groups(self) -> &'static [StaticAbilityGroup] {
        #[cfg(feature = "test-support")]
        if let Some(groups) = test_counter_providers::provider(self) {
            return groups;
        }
        authored::rules(self).map_or(&[], |rules| rules.static_groups)
    }

    /// Printed fragments in ability order. Consumers that check live availability
    /// must keep the enclosing group and its index instead.
    #[doc(hidden)]
    pub fn static_fragments(
        self,
    ) -> impl DoubleEndedIterator<Item = &'static StaticAbilityFragment> + Clone {
        self.static_ability_groups()
            .iter()
            .flat_map(|group| group.fragments)
    }

    #[doc(hidden)]
    pub fn live_static_effects(self) -> &'static [LiveStaticEffect] {
        generated::live_static_effects(self)
    }
    #[doc(hidden)]
    pub fn cast_mode_requirement(self, index: usize) -> Option<StatValue> {
        authored::rules(self)?
            .extras
            .cast_mode_requirements
            .iter()
            .find_map(|&(mode, condition)| (usize::from(mode) == index).then_some(condition))
    }
    #[doc(hidden)]
    pub fn tiered_costs(self) -> Option<&'static [ManaCost]> {
        authored::rules(self).and_then(|rules| rules.mode_costs)
    }
    #[doc(hidden)]
    pub fn modal_material_cost(self) -> Option<authored::ModalMaterialCost> {
        authored::rules(self)?.mode_material_cost
    }
    #[doc(hidden)]
    pub fn selected_mode_count(self, index: u16) -> Option<u8> {
        let Effect::Modal(modes) = self.effect() else {
            return None;
        };
        let index = usize::from(index);
        modes.get(index)?;
        Some(
            authored::rules(self)
                .and_then(|rules| rules.mode_counts)
                .map_or(1, |counts| counts[index]),
        )
    }
    #[doc(hidden)]
    pub fn base_stat_setter(self) -> Option<BaseStatSetter> {
        self.static_fragments()
            .find_map(|fragment| match *fragment {
                StaticAbilityFragment::BaseStatSetter(value) => Some(value),
                _ => None,
            })
    }
    #[doc(hidden)]
    pub fn dynamic_stats(self) -> Option<DynamicStats> {
        self.static_fragments()
            .find_map(|fragment| match *fragment {
                StaticAbilityFragment::DynamicStats(value) => Some(value),
                _ => None,
            })
    }
    /// Immutable entering-kind mask; valid while this source is on the battlefield.
    #[doc(hidden)]
    pub fn entry_trigger_suppression(self) -> u16 {
        self.static_fragments()
            .fold(0, |mask, fragment| match *fragment {
                StaticAbilityFragment::EntryTriggerSuppression(value) => mask | value,
                _ => mask,
            })
    }
    /// Opposing entering-kind mask while this source is on the battlefield.
    #[doc(hidden)]
    pub fn opponent_entry_tapped(self) -> u16 {
        self.static_fragments()
            .fold(0, |mask, fragment| match *fragment {
                StaticAbilityFragment::OpponentEntryTapped(value) => mask | value,
                _ => mask,
            })
    }
    #[doc(hidden)]
    pub fn controlled_entry_untapped(self) -> u16 {
        self.static_fragments()
            .fold(0, |mask, fragment| match *fragment {
                StaticAbilityFragment::ControlledEntryUntapped(value) => mask | value,
                _ => mask,
            })
    }

    #[doc(hidden)]
    pub fn flash_surcharge(self) -> Option<ManaCost> {
        generated::flash_surcharge(self)
    }
    #[doc(hidden)]
    pub fn role(self) -> Option<RoleKind> {
        generated::role(self)
    }
    #[doc(hidden)]
    pub fn aura_artifact_or_non_aura_enchantment(self) -> bool {
        authored::rules(self)
            .is_some_and(|rules| rules.extras.aura_artifact_or_non_aura_enchantment)
    }
    #[doc(hidden)]
    pub fn entry_reveal_counter(self) -> Option<(&'static str, CounterKind)> {
        authored::rules(self).and_then(|rules| rules.extras.entry_reveal_counter)
    }
    #[doc(hidden)]
    pub fn entry_exile_counters(self) -> Option<EntryExileCountersSpec> {
        authored::rules(self).and_then(|rules| rules.extras.entry_exile_counters)
    }

    #[doc(hidden)]
    pub fn entry_link_graveyard_exile(self) -> Option<SearchFilter> {
        authored::rules(self)?.extras.entry_link_graveyard_exile
    }

    #[doc(hidden)]
    pub fn has_graveyard_entry_exile(self) -> bool {
        authored::rules(self).is_some_and(|rules| {
            rules.extras.entry_exile_counters.is_some()
                || rules.extras.entry_link_graveyard_exile.is_some()
        })
    }
    #[doc(hidden)]
    pub fn entry_processor(self) -> Option<EntryProcessorSpec> {
        authored::rules(self).and_then(|rules| rules.extras.entry_processor)
    }
    #[doc(hidden)]
    pub fn tribute(self) -> Option<u8> {
        authored::rules(self).and_then(|rules| rules.extras.tribute)
    }

    pub fn devour(self) -> Option<DevourSpec> {
        authored::rules(self).and_then(|rules| rules.extras.devour)
    }
    #[doc(hidden)]
    pub fn entry_copy_keywords(self) -> Keywords {
        authored::rules(self).map_or(Keywords::NONE, |rules| rules.extras.entry_copy_keywords)
    }
    #[doc(hidden)]
    pub fn entry_copy(self) -> Option<EntryCopySpec> {
        authored::rules(self).and_then(|rules| rules.extras.entry_copy)
    }
    #[doc(hidden)]
    pub fn entry_copy_options(self) -> EntryCopyOptions {
        authored::rules(self)
            .and_then(|rules| rules.extras.entry_copy_options)
            .copied()
            .unwrap_or(EntryCopyOptions::DEFAULT)
    }
    #[doc(hidden)]
    pub fn enchant_restriction(self) -> Option<EnchantRestriction> {
        authored::extras(self).enchant_restriction
    }
    #[doc(hidden)]
    pub fn enchant_basic(self) -> bool {
        authored::rules(self).is_some_and(|rules| rules.extras.enchant_basic)
    }
    #[doc(hidden)]
    pub fn enchant_nonland(self) -> bool {
        matches!(
            self.effect(),
            Effect::Aura(TargetPlan::Single(TargetSpec {
                rule: TargetRule::Object(ObjectTarget {
                    zone: TargetZone::Battlefield,
                    nonland: true,
                    ..
                }),
                ..
            }))
        )
    }
    #[doc(hidden)]
    pub fn enchant_without_keyword(self) -> Option<Keywords> {
        match self.effect() {
            Effect::Aura(TargetPlan::Single(TargetSpec {
                rule:
                    TargetRule::Filtered {
                        predicate: &TargetPredicate::WithoutKeyword(keyword),
                        ..
                    },
                ..
            })) => Some(keyword),
            _ => None,
        }
    }
    #[doc(hidden)]
    pub fn aura_kind_or_subtype(self) -> Option<&'static str> {
        authored::rules(self).and_then(|rules| rules.extras.aura_kind_or_subtype)
    }
    #[doc(hidden)]
    pub fn enchant_legendary(self) -> bool {
        authored::rules(self).is_some_and(|rules| rules.extras.enchant_legendary)
    }
    #[doc(hidden)]
    pub fn enchants_player(self) -> bool {
        authored::rules(self).is_some_and(|rules| rules.extras.enchant_player)
    }
    #[doc(hidden)]
    pub fn aura(self) -> Option<AuraSpec> {
        authored::rules(self).and_then(|rules| rules.aura)
    }
    /// Unconditional printed bonuses for the policy. Gameplay checks the
    /// availability and timing of each ability in the actual or projected world.
    #[doc(hidden)]
    pub fn fixed_attachment_bonus(self) -> EquipmentSpec {
        let mut stats = Stats::default();
        let mut keywords = Keywords::NONE;
        for fragment in self.static_fragments() {
            match *fragment {
                StaticAbilityFragment::AttachmentStats(value) => stats += value,
                StaticAbilityFragment::AttachmentKeywords(value) => {
                    keywords = keywords.union(value)
                }
                _ => {}
            }
        }
        EquipmentSpec { stats, keywords }
    }

    #[doc(hidden)]
    pub fn is_attachment_source(self) -> bool {
        self.aura().is_some()
            || self.enchants_player()
            || (self.is_artifact() && self.has_subtype("Equipment"))
    }
    /// Explicit immutable authored fact. Unreviewed/gated cards conservatively have abilities.
    pub fn has_rules_abilities(self) -> bool {
        self.is_basic_land()
            || authored::rules(self)
                .is_none_or(|rules| rules.extras.has_rules_abilities.unwrap_or(true))
    }
    #[doc(hidden)]
    pub fn printed_toxic(self) -> u32 {
        authored::rules(self).map_or(0, |rules| rules.extras.toxic)
    }
    #[inline]
    pub fn keywords(self) -> Keywords {
        #[cfg(feature = "test-support")]
        if let Some(rules) = fixture_rules::rules(self) {
            return rules.keywords;
        }
        self.info().keywords
    }
    pub fn is_creature(self) -> bool {
        generated::catalogue().definitions[self.0 as usize].kind & CREATURE_KIND != 0
    }
    pub fn is_land(self) -> bool {
        generated::catalogue().definitions[self.0 as usize].kind & LAND_KIND != 0
    }
    pub fn is_artifact(self) -> bool {
        generated::catalogue().definitions[self.0 as usize].kind & ARTIFACT_KIND != 0
    }
    #[doc(hidden)]
    #[inline]
    pub fn kind_mask(self) -> u16 {
        generated::catalogue().definitions[self.0 as usize].kind
    }
    pub fn is_basic_land(self) -> bool {
        generated::catalogue().definitions[self.0 as usize].basic
    }
    pub fn is_instant(self) -> bool {
        Self::kinds_are_instant(self.kind_mask())
    }
    /// One canonical Instant-kind interpretation for printed and live type queries.
    #[doc(hidden)]
    pub const fn kinds_are_instant(kinds: u16) -> bool {
        kinds & INSTANT_KIND != 0
    }
    #[doc(hidden)]
    pub fn effect(self) -> Effect {
        #[cfg(feature = "test-support")]
        if let Some(rules) = fixture_rules::rules(self) {
            return rules.effect;
        }
        #[cfg(feature = "test-support")]
        if let Some(effect) = test_counter_providers::outside_self_spell(self) {
            return effect;
        }
        generated::catalogue().definitions[self.0 as usize].effect
    }
    #[doc(hidden)]
    pub fn spell_program(self, mode: Option<u16>) -> Option<(TargetPlan, &'static [Instruction])> {
        match self.effect() {
            Effect::Spell(spec, program) => Some((spec, program)),
            Effect::Aura(spec) => Some((spec, &[])),
            Effect::Modal(modes) => mode
                .and_then(|id| modes.get(usize::from(id)))
                .map(|mode| (mode.targets, mode.program)),
            _ => None,
        }
    }
    #[doc(hidden)]
    pub fn triggers(self) -> &'static [TriggeredAbility] {
        #[cfg(feature = "test-support")]
        if let Some(rules) = fixture_rules::rules(self) {
            return rules.triggers;
        }
        generated::catalogue().definitions[self.0 as usize].triggers
    }

    #[doc(hidden)]
    pub fn graveyard_counter_cost(self) -> Option<u16> {
        authored::rules(self).and_then(|r| r.extras.graveyard_counter_cost)
    }
    /// A template must be granted by its effect before it can be used.
    /// It is not a printed activation of the card that stores it.
    #[doc(hidden)]
    pub fn activation_is_template(self, index: u16) -> bool {
        self.self_granted_activation_template(index) || self.grants_activation(index)
    }

    #[doc(hidden)]
    pub fn self_granted_activation_template(self, index: u16) -> bool {
        authored::extras(self)
            .self_granted_activation_templates
            .contains(&index)
    }
    #[doc(hidden)]
    pub fn attached_activation_taps(self, index: u16) -> bool {
        self.static_fragments().any(|fragment| {
            matches!(fragment, StaticAbilityFragment::AttachmentActivation {
                    ability, tap_attachment: true,
                } if *ability == index)
        })
    }
    #[doc(hidden)]
    pub fn attached_activation_exiles(self, index: u16) -> bool {
        authored::extras(self)
            .attachment_activation_exile_costs
            .contains(&index)
    }

    #[doc(hidden)]
    pub fn attached_activation_sacrifices(self, index: u16) -> bool {
        authored::rules(self).is_some_and(|rules| {
            rules
                .extras
                .attachment_activation_sacrifice_costs
                .contains(&index)
        })
    }

    #[doc(hidden)]
    pub fn attached_activation_unattaches(self, index: u16) -> bool {
        authored::rules(self).is_some_and(|rules| {
            rules
                .extras
                .attachment_activation_unattach_costs
                .contains(&index)
        })
    }

    #[doc(hidden)]
    pub fn grants_activation(self, index: u16) -> bool {
        use StaticAbilityFragment as F;
        self.static_fragments().any(|fragment| {
            matches!(
                *fragment,
                F::AttachmentActivation { ability, .. }
                    | F::AttachmentConditionalActivation { ability, .. }
                    | F::AttachmentManaActivation(ability)
                    | F::ControlledPlaneswalkerActivation(ability)
                    | F::ControlledArtifactFood(ability)
                    | F::OtherCreaturesFood(ability)
                    | F::ControlledArtifactActivation(ability)
                    | F::ControlledLandActivation(ability)
                    | F::GraveyardArtifactActivation(ability)
                    | F::GraveyardCreatureScavenge(ability)
                    | F::HandCreatureActivation(ability)
                    | F::ControlledCreatureActivation(ability)
                    | F::ControlledCreatureKeywordActivation { ability, .. }
                    | F::ControlledSubtypeActivation { ability, .. }
                    | F::SubtypeActivation { ability, .. }
                    | F::ControlledNontokenCreatureActivation(ability)
                    | F::ControlledFaceDownCreatureActivation(ability)
                    | F::OtherControlledSubtypeTapManaActivation { ability, .. }
                    | F::SourceMaxSpeedActivation(ability)
                    | F::SourceConditionalActivation { ability,.. }
                    | F::SourceEntryModeActivation { ability, .. }
                    | F::SourceCelebrationCreatureForm { activation: ability, .. }
                    if ability == index
            )
        })
    }
    #[doc(hidden)]
    pub fn granted_mana_template(self, index: Option<u16>) -> bool {
        self.static_fragments().any(|fragment| {
            let slot = match *fragment {
                StaticAbilityFragment::AttachmentManaActivation(slot) => Some(slot),
                _ => fragment
                    .controlled_subtype_mana_template(self, true)
                    .map(|(_, slot)| slot),
            };
            slot.is_some_and(|slot| index.is_none_or(|index| index == slot))
        })
    }
    #[doc(hidden)]
    pub fn graveyard_activation_scope(self) -> Option<GraveyardActivationScope> {
        self.static_fragments()
            .find_map(|fragment| GraveyardActivationScope::from_fragment(*fragment))
    }
    #[doc(hidden)]
    pub fn borrows_activations(self) -> bool {
        self.borrows_exiled_activations() || self.graveyard_activation_scope().is_some()
    }
    #[doc(hidden)]
    pub fn grants_other_walkers_loyalty(self) -> bool {
        self.static_fragments().any(|fragment| {
            matches!(
                fragment,
                StaticAbilityFragment::GrantOtherPlaneswalkersSourceLoyaltyAbilities
            )
        })
    }
    #[doc(hidden)]
    pub fn inherits_activations(self) -> bool {
        self.static_fragments()
            .any(StaticAbilityFragment::inherits_activations)
    }
    #[doc(hidden)]
    pub fn borrows_exiled_activations(self) -> bool {
        authored::extras(self).borrows_exiled_activations
            || self.grants_chosen_linked_creature_abilities()
    }
    #[doc(hidden)]
    pub fn grants_chosen_linked_creature_abilities(self) -> bool {
        self.static_fragments().any(|fragment| {
            matches!(
                fragment,
                StaticAbilityFragment::GrantChosenLinkedCreatureAbilities
            )
        })
    }
    /// Only the ability template on the provider copies a recipient mana cost.
    #[doc(hidden)]
    pub fn grants_scavenge(self, index: u16) -> bool {
        let Some(ability) = self.try_activation(index) else {
            return false;
        };
        ability.origin == ActivationOrigin::Graveyard
            && ability.cost.exile_self
            && self.static_fragments().any(|fragment| {
                matches!(*fragment, StaticAbilityFragment::GraveyardCreatureScavenge(slot) if slot == index)
            })
    }

    /// Intrinsic land/dork mana is stored separately from printed activation tables.
    /// The reserved index is used only by a captured inherited-ability descriptor.
    #[doc(hidden)]
    pub fn activation_cost_options(self, index: u16) -> mana_symbols::ManaOptions {
        self.activation_cost_options_for(index, self)
    }
    /// The template comes from the provider but the mana symbols belong to
    /// its recipient. A copied X is zero for scavenge and cannot be declared.
    #[doc(hidden)]
    pub fn activation_cost_options_for(
        self,
        index: u16,
        recipient: Card,
    ) -> mana_symbols::ManaOptions {
        if index == crate::engine::embalm::ACTIVATION_INDEX || self.grants_scavenge(index) {
            let card = if index == crate::engine::embalm::ACTIVATION_INDEX {
                self
            } else {
                recipient
            };
            mana_symbols::ManaOptions::Printed(
                mana_symbols::granted_cost(card, card.info().mana_cost)
                    .map_or_else(Vec::new, |c| c.options)
                    .into_iter(),
            )
        } else {
            mana_symbols::ManaOptions::Static(self.try_activation(index).map_or_else(
                || ManaCost::options(None, &[]),
                |ability| ability.cost.mana_options(),
            ))
        }
    }
    #[doc(hidden)]
    pub fn activation_x_symbols(self, index: u16) -> u32 {
        if index == crate::engine::embalm::ACTIVATION_INDEX {
            mana_symbols::granted_cost(self, self.info().mana_cost).map_or(0, |c| c.x_symbols)
        } else {
            self.activation(index).x_symbols()
        }
    }
    #[doc(hidden)]
    pub const GRANTED_TAP_MANA: u16 = activation_slots::GRANTED_TAP_MANA;
    #[doc(hidden)]
    pub const GRANTED_SACRIFICE_MANA: u16 = activation_slots::GRANTED_SACRIFICE_MANA;
    #[doc(hidden)]
    pub fn intrinsic_mana_activation_index(color: usize) -> u16 {
        activation_slots::intrinsic(color)
    }
    #[doc(hidden)]
    pub fn activation(self, index: u16) -> &'static ActivatedAbility {
        // A stale descriptor must not manufacture a mana color or a payable action.
        const UNAVAILABLE: ActivatedAbility = ActivatedAbility {
            guard: ActivationGuard::Never,
            ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
        };
        self.try_activation(index).unwrap_or(&UNAVAILABLE)
    }
    #[doc(hidden)]
    pub fn try_activation(self, index: u16) -> Option<&'static ActivatedAbility> {
        if index == crate::engine::embalm::ACTIVATION_INDEX {
            return Some(&crate::engine::embalm::TEMPLATE);
        }
        if matches!(index, Self::GRANTED_TAP_MANA | Self::GRANTED_SACRIFICE_MANA) {
            // The concrete production belongs to the frozen grant receipt.
            const TAP: ActivatedAbility =
                ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Fixed([0; 6]))]);
            const SACRIFICE: ActivatedAbility = ActivatedAbility {
                cost: ActivationCost {
                    tap: true,
                    sacrifice: true,
                    ..ActivationCost::ZERO
                },
                ..TAP
            };
            return Some(if index == Self::GRANTED_TAP_MANA {
                &TAP
            } else {
                &SACRIFICE
            });
        }
        if index >= activation_slots::INTRINSIC_COLORLESS {
            static INTRINSIC: [ActivatedAbility; 6] = [
                ActivatedAbility::TAP_WHITE,
                ActivatedAbility::TAP_BLUE,
                ActivatedAbility::TAP_BLACK,
                ActivatedAbility::TAP_RED,
                ActivatedAbility::TAP_GREEN,
                ActivatedAbility::TAP_COLORLESS,
            ];
            let color = if index == u16::MAX {
                self.mana_color()?
            } else {
                usize::from(u16::MAX - index - 1)
            };
            INTRINSIC.get(color)
        } else {
            self.activations().get(usize::from(index))
        }
    }
    fn has_printed_mana_ability(self) -> bool {
        use StaticAbilityFragment as F;
        self.printed_intrinsic_mana_colors().next().is_some()
            || self
                .activations()
                .iter()
                .enumerate()
                .any(|(index, ability)| {
                    let index = index as u16;
                    ability.mana_production().is_some() && !self.activation_is_template(index)
                })
            || self.static_fragments().any(|fragment| {
                matches!(
                    fragment,
                    F::ControlledLandTapManaBonus(_)
                        | F::ControlledLandSubtypeTapManaBonus { .. }
                        | F::ControlledCreatureTapManaBonus(_)
                        | F::ControlledLandColorlessTapManaBonus
                        | F::ControlledPermanentColorlessTapManaBonus
                        | F::ControlledArtifactTokenTapManaBonus
                        | F::ControlledNonlandTapManaBonus
                        | F::ControlledLandProducedTypeTapManaBonus
                        | F::AttachmentManaBonus(_)
                        | F::BasicLandTapManaBonus(_)
                        | F::LandTapManaBonus(_)
                )
            })
    }

    #[doc(hidden)]
    pub fn has_cycling(self) -> bool {
        self.activations()
            .iter()
            .enumerate()
            .any(|(index, ability)| ability.cycling && !self.grants_activation(index as u16))
    }
    #[doc(hidden)]
    pub fn has_printed_activation(self, nonmana_only: bool) -> bool {
        self.activations()
            .iter()
            .enumerate()
            .any(|(index, ability)| {
                (!nonmana_only || ability.mana_production().is_none())
                    && !self.activation_is_template(index as u16)
            })
    }

    #[doc(hidden)]
    pub fn activations(self) -> &'static [ActivatedAbility] {
        #[cfg(feature = "test-support")]
        if let Some(rules) = fixture_rules::rules(self) {
            return rules.activated;
        }
        #[cfg(feature = "test-support")]
        if issue_93_copy_cost_fixture::enabled()
            && Some(self) == Card::from_name("Fanatical Firebrand")
        {
            return issue_93_copy_cost_fixture::abilities();
        }
        #[cfg(feature = "test-support")]
        if self == Card::JacePlaneswalkerToken && issue_93_copy_cost_fixture::prepaid_enabled() {
            return issue_93_copy_cost_fixture::prepaid_abilities();
        }
        #[cfg(feature = "test-support")]
        if self == Card::test_index(5437) && sacrifice_mana_fixture::enabled() {
            return sacrifice_mana_fixture::abilities();
        }
        #[cfg(feature = "test-support")]
        if self == Card::test_index(470) && sacrifice_mana_fixture::enabled() {
            return sacrifice_mana_fixture::abilities();
        }
        #[cfg(feature = "test-support")]
        if self == Card::JacePlaneswalkerToken && composite_loyalty_fixture::enabled() {
            return composite_loyalty_fixture::abilities();
        }
        generated::catalogue().definitions[self.0 as usize].activated
    }
    #[doc(hidden)]
    pub fn entry_tapped(self) -> EntryTapped {
        #[cfg(feature = "test-support")]
        if let Some(rules) = fixture_rules::rules(self) {
            return rules.entry;
        }
        generated::catalogue().definitions[self.0 as usize].entry
    }
    pub fn saga_final_chapter(self) -> Option<u16> {
        self.triggers()
            .iter()
            .filter_map(|a| match a.condition {
                TriggerCondition::Chapter { number } => Some(number),
                _ => None,
            })
            .max()
    }
    #[doc(hidden)]
    pub fn read_ahead(self) -> bool {
        authored::extras(self).read_ahead
    }
    #[doc(hidden)]
    pub fn enters_counters(self) -> Counters {
        let initial = generated::catalogue().definitions[self.0 as usize].enters;
        #[cfg(feature = "test-support")]
        let initial = fixture_rules::rules(self).map_or(initial, |rules| rules.enters);
        let mut counters: Counters = initial.into();
        counters.loyalty = self.starting_loyalty();
        counters.lore = u64::from(self.saga_final_chapter().is_some() && !self.read_ahead());
        counters.add(CounterKind::Defense, self.printed_defense());
        for &(kind, amount) in authored::extras(self).fixed_entry_counters {
            counters.add(kind, amount);
        }
        counters
    }
    #[doc(hidden)]
    pub fn printed_defense(self) -> u64 {
        authored::extras(self).battle_defense
    }
    #[doc(hidden)]
    pub fn as_turned_face_up_counters(self) -> &'static [(CounterKind, TurnUpCounterAmount)] {
        authored::extras(self).as_turned_face_up_counters
    }
    #[doc(hidden)]
    pub fn opening_hand_battlefield(self) -> bool {
        authored::extras(self).opening_hand_battlefield
    }
    #[doc(hidden)]
    pub fn opening_hand_upkeep_trigger(self) -> Option<u16> {
        authored::extras(self).opening_hand_upkeep_trigger
    }
    pub fn opening_hand_first_global_upkeep(self) -> bool {
        authored::extras(self).opening_hand_first_global_upkeep
    }
    #[doc(hidden)]
    pub fn named_activation_lock(self) -> bool {
        authored::extras(self).named_activation_lock
    }
    #[doc(hidden)]
    pub fn enters_under_opponent_control(self) -> bool {
        authored::extras(self).enters_under_opponent_control
    }
    #[doc(hidden)]
    pub fn notes_controller_life_as_enters(self) -> bool {
        authored::rules(self).is_some_and(|rules| rules.extras.note_controller_life_as_enters)
    }
    #[doc(hidden)]
    pub fn entry_choice(self) -> Option<EntryChoiceKind> {
        if self.read_ahead() {
            return self
                .saga_final_chapter()
                .map(|maximum| EntryChoiceKind::NumberRange {
                    minimum: 1,
                    maximum,
                });
        }
        authored::extras(self).entry_choice
    }
    #[doc(hidden)]
    pub fn chosen_entry_counters(self) -> Option<CounterKind> {
        authored::extras(self).chosen_entry_counters
    }
    #[doc(hidden)]
    pub fn activation_turn_limit(self, ability: u16) -> Option<u8> {
        authored::extras(self)
            .activation_turn_limits
            .iter()
            .find_map(|&(slot, limit)| (slot == ability).then_some(limit))
    }
    #[doc(hidden)]
    pub fn power_up_abilities(self) -> &'static [u16] {
        authored::extras(self).power_up_abilities
    }
    #[doc(hidden)]
    pub fn power_up_additional_uses(self) -> u32 {
        authored::extras(self).power_up_additional_uses
    }
    #[doc(hidden)]
    pub fn power_up_other_creature_reduction(self) -> u32 {
        authored::extras(self).power_up_other_creature_reduction
    }
    #[doc(hidden)]
    pub fn power_up_mana_cost_alternatives(self) -> &'static [ManaCost] {
        authored::extras(self).power_up_mana_cost_alternatives
    }
    #[doc(hidden)]
    pub fn activation_target_reduction(self, ability: u16) -> Option<TargetActivationReduction> {
        #[cfg(feature = "test-support")]
        if self == Card::JacePlaneswalkerToken
            && ability == 0
            && composite_loyalty_fixture::target_discount()
        {
            return Some(TargetActivationReduction {
                rule: TargetRule::CREATURE,
                generic: 1,
            });
        }
        authored::extras(self)
            .activation_target_reductions
            .iter()
            .find(|(index, _)| *index == ability)
            .map(|(_, rule)| *rule)
    }
    #[doc(hidden)]
    pub fn activation_target_counter_discount(self, ability: u16) -> Option<CounterKind> {
        authored::extras(self)
            .activation_target_counter_discounts
            .iter()
            .find(|(index, _)| *index == ability)
            .map(|(_, kind)| *kind)
    }
    #[doc(hidden)]
    pub fn activation_target_color_discount(self, ability: u16) -> u32 {
        authored::extras(self)
            .activation_target_color_discounts
            .iter()
            .find(|(slot, _)| *slot == ability)
            .map_or(0, |(_, amount)| *amount)
    }
    #[doc(hidden)]
    pub fn activation_snow_cost(self, ability: u16) -> u32 {
        authored::rules(self)
            .and_then(|rules| {
                rules
                    .extras
                    .activation_snow_costs
                    .iter()
                    .find_map(|&(slot, snow)| (slot == ability).then_some(u32::from(snow)))
            })
            .unwrap_or(0)
    }
    #[doc(hidden)]
    pub fn activation_subtype_discount(self, ability: u16) -> Option<(&'static str, bool)> {
        let extras = authored::extras(self);
        extras
            .activation_subtype_discounts
            .iter()
            .map(|&(slot, subtype)| (slot, subtype, false))
            .chain(
                extras
                    .activation_other_subtype_discounts
                    .iter()
                    .map(|&(slot, subtype)| (slot, subtype, true)),
            )
            .find_map(|(slot, subtype, other)| (slot == ability).then_some((subtype, other)))
    }
    #[doc(hidden)]
    pub fn activation_counter_discount(self, ability: u16) -> Option<CounterKind> {
        authored::extras(self)
            .activation_counter_discounts
            .iter()
            .find(|(index, _)| *index == ability)
            .map(|(_, kind)| *kind)
    }
    #[doc(hidden)]
    pub fn activation_generic_reductions(
        self,
        ability: u16,
    ) -> impl Iterator<Item = ActivationGenericReduction> {
        authored::extras(self)
            .activation_generic_reductions
            .iter()
            .filter_map(move |&(index, reduction)| (index == ability).then_some(reduction))
    }
    #[doc(hidden)]
    pub fn activation_put_counter(self, ability: u16) -> Option<(CounterKind, u64)> {
        #[cfg(feature = "test-support")]
        if ability == 0
            && let Some(kind) = issue_93_mana_counter_fixture::counter_kind(self)
        {
            return Some((kind, 1));
        }
        authored::extras(self)
            .activation_put_counters
            .iter()
            .find(|(index, _, _)| *index == ability)
            .map(|(_, kind, amount)| (*kind, *amount))
    }
    #[doc(hidden)]
    pub fn cast_entry_counters(self) -> &'static [(CounterKind, u64)] {
        authored::extras(self).cast_entry_counters
    }
    #[doc(hidden)]
    pub fn graveyard_cast_entry_counters(self) -> &'static [(CounterKind, u64)] {
        authored::extras(self).graveyard_cast_entry_counters
    }
    #[doc(hidden)]
    pub fn hand_cast_entry_counters(self) -> &'static [(CounterKind, u64)] {
        authored::extras(self).hand_cast_entry_counters
    }
    #[doc(hidden)]
    pub fn entry_counter_rules(self) -> &'static [EntryCounterRule] {
        generated::entry_counter_rules(self)
    }
    pub fn is_planeswalker(self) -> bool {
        self.kind_mask() & PLANESWALKER_KIND != 0
    }
    /// Printed starting loyalty of the represented face; zero for non-walkers.
    pub fn starting_loyalty(self) -> u64 {
        generated::starting_loyalty(self)
    }
    /// Printed intrinsic mana abilities include all basic land subtypes, even in exile.
    #[doc(hidden)]
    pub fn printed_intrinsic_mana_colors(self) -> impl Iterator<Item = usize> {
        let land = self.is_land();
        let fallback = self.mana_color();
        (0..6).filter(move |&color| {
            if land && color < 5 {
                self.has_subtype(["Plains", "Island", "Swamp", "Mountain", "Forest"][color])
            } else {
                !land && fallback == Some(color)
            }
        })
    }
    #[doc(hidden)]
    pub fn mana_color(self) -> Option<usize> {
        generated::catalogue().definitions[self.0 as usize].mana_color
    }
    pub fn x_symbols(self) -> u8 {
        generated::x_symbols(self)
    }
    #[doc(hidden)]
    pub fn cast_x_at_most_players(self) -> bool {
        authored::rules(self).is_some_and(|rules| rules.extras.cast_x_at_most_players)
    }
    #[doc(hidden)]
    pub fn x_entry_counters(self) -> bool {
        generated::x_entry_counters(self)
    }
    /// Intrinsic mana value of the represented face; X is zero outside the stack.
    pub fn fixed_mana_value(self) -> u64 {
        // The canonical equivalent takes every two-brid symbol's generic side;
        // a cheaper chosen payment never changes the printed mana value.
        if let Some(extras) = authored::rules(self).map(|rules| rules.extras)
            && let Some(halves) = extras.room.map(|room| room.halves).or(extras.split_faces)
        {
            return halves.into_iter().map(Card::fixed_mana_value).sum();
        }
        let ManaCost { colored, generic } = self.printed_mana_cost();
        u64::from(generic) + colored.into_iter().map(u64::from).sum::<u64>()
    }
    fn printed_mana_cost(self) -> ManaCost {
        let definition = &generated::catalogue().definitions[self.0 as usize];
        ManaCost {
            colored: definition.colored,
            generic: definition.generic,
        }
    }
    #[doc(hidden)]
    pub fn cost(self) -> (Mana, u32) {
        // CR 702.102c. Combine the two printed prices before any cost changes.
        // Individual split spells already use the selected half's definition.
        let cost = if let Some([left, right]) = self.fuse_faces() {
            Self::add_mana_cost(left.printed_mana_cost(), right.printed_mana_cost())
                .capacity("fused mana cost")
        } else {
            self.printed_mana_cost()
        };
        (cost.colored, cost.generic)
    }
    #[doc(hidden)]
    pub fn off_turn_spell_surcharge(self) -> u32 {
        authored::extras(self).off_turn_spell_surcharge
    }
    #[doc(hidden)]
    pub fn target_cost_reduction(self) -> Option<&'static TargetSpellReduction> {
        self.static_fragments().find_map(|fragment| match fragment {
            StaticAbilityFragment::TargetCostReduction(rule) => Some(rule),
            _ => None,
        })
    }
    #[doc(hidden)]
    pub fn target_cost_increase(self) -> Option<&'static TargetSpellIncrease> {
        authored::extras(self).target_cost_increase
    }
    #[doc(hidden)]
    pub fn additional_target_mana(self) -> Option<ManaCost> {
        authored::rules(self)?.extras.additional_target_mana
    }
    #[doc(hidden)]
    pub fn has_target_cost_modifier(self) -> bool {
        self.target_cost_reduction().is_some() || self.target_cost_increase().is_some()
    }
    #[doc(hidden)]
    pub fn reveal_hand_subtype_or_pay(self) -> Option<RevealHandSubtypeCost> {
        authored::rules(self)?.extras.reveal_hand_subtype_or_pay
    }
    #[doc(hidden)]
    pub fn behold_cast(self) -> Option<BeholdCastSpec> {
        let extras = authored::rules(self)?.extras;
        extras.behold_cast.or_else(|| {
            extras
                .reveal_hand_subtype_or_pay
                .map(|cost| BeholdCastSpec {
                    subtype: cost.subtype,
                    decline_generic: cost.fallback_generic,
                    grants_flash: false,
                })
        })
    }
    /// Timing permission is an as-though effect, not a granted Flash keyword.
    #[doc(hidden)]
    pub fn cast_timing_grants_all_players(self) -> bool {
        authored::rules(self).is_some_and(|rules| rules.extras.cast_timing_grants_all_players)
    }
    #[doc(hidden)]
    pub fn cast_timing_grants(self) -> impl Iterator<Item = &'static CastFilter> {
        self.static_fragments()
            .filter_map(|fragment| match fragment {
                StaticAbilityFragment::CastTiming(rule) => Some(rule),
                _ => None,
            })
    }
    #[doc(hidden)]
    pub fn self_cast_timing(self) -> Option<SelfCastTiming> {
        authored::rules(self).and_then(|r| r.extras.self_cast_timing)
    }
    #[doc(hidden)]
    pub fn as_though_flash_maximum_x(self) -> Option<u32> {
        match self.self_cast_timing()? {
            SelfCastTiming::AsThoughFlashAtMostX(maximum) => Some(maximum),
            _ => None,
        }
    }
    #[doc(hidden)]
    pub fn cast_graveyard_minimum(self) -> u8 {
        authored::rules(self).map_or(0, |r| r.extras.cast_graveyard_minimum)
    }
    #[doc(hidden)]
    pub fn cast_after_first_three_turns(self) -> bool {
        authored::rules(self).is_some_and(|r| r.extras.cast_after_first_three_turns)
    }
    #[doc(hidden)]
    pub fn self_cast_guard(self) -> StepGuard {
        authored::rules(self).map_or(StepGuard::Always, |r| r.extras.self_cast_guard)
    }
    #[doc(hidden)]
    pub fn cast_timing_guard(self) -> StepGuard {
        authored::rules(self).map_or(StepGuard::Always, |r| r.extras.cast_timing_guard)
    }
    #[doc(hidden)]
    pub fn cast_timing_requires_opponent_spell(self) -> bool {
        authored::rules(self).is_some_and(|r| r.extras.cast_timing_requires_opponent_spell)
    }
    #[doc(hidden)]
    pub fn cost_reductions(self) -> impl Iterator<Item = &'static SpellReduction> {
        self.static_fragments()
            .filter_map(|fragment| match fragment {
                StaticAbilityFragment::CostReduction(rule) => Some(rule),
                _ => None,
            })
    }
    #[doc(hidden)]
    pub fn cost_alternative_guard(self) -> Option<StepGuard> {
        generated::cost_alternative_guard(self)
    }
    #[doc(hidden)]
    pub fn mana_alternative_replaces_additional(self, cost: ManaCost) -> bool {
        generated::mana_alternative_replaces_additional(self)
            && generated::cost_alternatives(self).contains(&cost)
    }
    #[doc(hidden)]
    pub fn kicked_targets(self) -> Option<TargetPlan> {
        generated::kicked_targets(self)
    }
    #[doc(hidden)]
    pub fn phyrexian_spell_symbols(self) -> impl Iterator<Item = PhyrexianSymbol> {
        let extras = authored::extras(self);
        extras
            .phyrexian_spell_symbols
            .iter()
            .copied()
            .chain(extras.phyrexian_spell_symbol.map(PhyrexianSymbol::Mono))
    }
    #[doc(hidden)]
    pub fn has_phyrexian_spell_cost(self) -> bool {
        self.phyrexian_spell_symbols().next().is_some()
    }
    #[doc(hidden)]
    pub fn has_hybrid_cost(self) -> bool {
        !generated::cost_alternatives(self).is_empty()
    }
    #[doc(hidden)]
    pub fn evoke_costs(self) -> &'static [ManaCost] {
        authored::rules(self).map_or(&[], |r| r.extras.evoke_costs)
    }
    pub fn spectacle_cost(self) -> Option<ManaCost> {
        authored::extras(self).spectacle_cost
    }
    pub fn collect_evidence_cost(self) -> Option<u16> {
        generated::collect_evidence(self).map(|v| v.0)
    }
    #[doc(hidden)]
    pub fn evidence_reduction(self) -> u32 {
        generated::collect_evidence(self).map_or(0, |v| v.1)
    }
    pub fn has_delve(self) -> bool {
        authored::extras(self).has_delve
    }
    pub fn has_conspire(self) -> bool {
        authored::extras(self).has_conspire
    }
    pub fn has_improvise(self) -> bool {
        authored::extras(self).has_improvise
    }
    pub fn has_convoke(self) -> bool {
        generated::has_convoke(self)
    }
    pub fn has_bargain(self) -> bool {
        generated::bargain_reduction(self).is_some()
    }
    #[doc(hidden)]
    pub fn bargain_reduction(self) -> u32 {
        generated::bargain_reduction(self).unwrap_or(0)
    }
    #[doc(hidden)]
    pub fn bargain_targets(self) -> Option<TargetPlan> {
        authored::rules(self).and_then(|rules| rules.extras.bargain_targets)
    }
    /// Fixed optional kicker surcharge for this immutable whole-card definition.
    #[doc(hidden)]
    pub fn blight(self) -> Option<BlightSpec> {
        authored::rules(self).and_then(|r| r.extras.blight)
    }
    #[doc(hidden)]
    pub fn teamwork(self) -> Option<TeamworkSpec> {
        authored::rules(self).and_then(|r| r.extras.teamwork)
    }
    #[doc(hidden)]
    pub fn kicker_additional_cost(self) -> Option<AdditionalCost> {
        authored::rules(self).and_then(|rules| rules.extras.kicker_additional_cost)
    }
    pub fn kicker_cost(self) -> Option<ManaCost> {
        generated::kicker_cost(self)
    }
    #[doc(hidden)]
    pub fn kicker_x_minimum(self) -> Option<u32> {
        authored::rules(self)?.extras.kicker_x_minimum
    }
    #[doc(hidden)]
    pub fn unkicked_mode_count(self) -> Option<u8> {
        authored::rules(self)?.extras.unkicked_mode_count
    }
    #[doc(hidden)]
    pub fn independent_kicker_costs(self) -> Option<[ManaCost; 2]> {
        authored::rules(self).and_then(|rules| rules.extras.independent_kicker_costs)
    }
    #[doc(hidden)]
    pub fn has_kicker(self) -> bool {
        authored::rules(self).is_some_and(|rules| {
            rules.extras.kicker_cost.is_some()
                || rules.extras.independent_kicker_costs.is_some()
                || rules.extras.kicker_x_minimum.is_some()
        })
    }
    #[doc(hidden)]
    pub fn kicker_selections(self) -> std::ops::Range<u8> {
        0..if self.independent_kicker_costs().is_some() {
            4
        } else {
            2
        }
    }
    #[doc(hidden)]
    pub fn waterbend_additional(self) -> Option<WaterbendAdditional> {
        authored::rules(self)?.extras.waterbend_additional
    }
    #[doc(hidden)]
    pub fn gift(self) -> Option<GiftSpec> {
        generated::gift(self)
    }
    #[doc(hidden)]
    pub fn kicked_entry_counters(self) -> u16 {
        generated::kicked_entry_counters(self)
    }
    #[doc(hidden)]
    pub fn kicked_entry_keywords(self) -> Keywords {
        authored::rules(self).map_or(Keywords::NONE, |rules| rules.extras.kicked_entry_keywords)
    }
    #[doc(hidden)]
    pub fn entry_mill_per_kick(self) -> u16 {
        authored::rules(self).map_or(0, |rules| rules.extras.entry_mill_per_kick)
    }
    /// Optional additional mana cost for the immutable offspring recipe.
    pub fn offspring_cost(self) -> Option<ManaCost> {
        generated::offspring_cost(self)
    }
    /// Immutable factory with the source copiable values and a 1/1 base.
    pub fn offspring_copy(self) -> Option<Card> {
        generated::offspring_copy(self)
    }
    #[doc(hidden)]
    pub fn printed_jump_start(self) -> bool {
        authored::extras(self).jump_start
    }
    /// The fixed alternative mana cost for casting this complete card from its graveyard.
    pub fn flashback_cost(self) -> Option<ManaCost> {
        generated::flashback_cost(self)
    }
    #[doc(hidden)]
    pub fn flashback_condition(self) -> Option<StatValue> {
        authored::rules(self).and_then(|rules| rules.extras.flashback_condition)
    }
    #[doc(hidden)]
    pub fn flashback_cost_options(self) -> ManaCostOptions {
        let extras = authored::extras(self);
        ManaCost::options(extras.flashback_cost, extras.flashback_cost_alternatives)
    }
    #[doc(hidden)]
    pub fn zone_replacement(self) -> Option<ZoneReplacementRule> {
        generated::zone_replacement(self)
    }
    #[doc(hidden)]
    pub fn explicit_additional_mana(self) -> Option<ManaCost> {
        authored::rules(self).and_then(|r| r.extras.additional_mana_alternative)
    }
    #[doc(hidden)]
    pub fn add_mana_cost(mut base: ManaCost, extra: ManaCost) -> Option<ManaCost> {
        for (amount, addition) in base.colored.iter_mut().zip(extra.colored) {
            *amount = amount.checked_add(addition)?;
        }
        base.generic = base.generic.checked_add(extra.generic)?;
        Some(base)
    }
    #[doc(hidden)]
    pub fn cost_options(self) -> ManaCostOptions {
        let (colored, generic) = self.cost();
        ManaCost::options(
            Some(ManaCost { colored, generic }),
            generated::cost_alternatives(self),
        )
    }
    #[doc(hidden)]
    pub fn spell_payments(
        self,
        pool: Mana,
        total: impl Fn(ManaCost) -> (Mana, u64),
        mut emit: impl FnMut(Mana),
    ) {
        let mut rows = PaymentRows::new(pool, None);
        for (required, generic) in self.cost_options().map(total) {
            rows.visit(required, generic, |payment| {
                emit(payment);
                false
            });
        }
    }
    #[doc(hidden)]
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// Synthetic cost overlay for testing retained mana with replacement choices.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[cfg(feature = "test-support")]
pub mod issue_93_mana_counter_fixture {
    use super::{Card, CounterKind};
    std::thread_local! { static MODE: std::cell::Cell<u8> = const { std::cell::Cell::new(0) }; }
    pub struct Guard;
    impl Guard {
        pub(crate) fn new() -> Self {
            Self::set(1)
        }
        pub(crate) fn with_plus_one() -> Self {
            Self::set(2)
        }
        fn set(mode: u8) -> Self {
            MODE.with(|enabled| assert_eq!(enabled.replace(mode), 0));
            Self
        }
    }
    impl Drop for Guard {
        fn drop(&mut self) {
            MODE.with(|enabled| enabled.set(0));
        }
    }
    pub(super) fn counter_kind(card: Card) -> Option<CounterKind> {
        let mode = MODE.with(|enabled| enabled.get());
        if mode == 0 {
            return None;
        }
        let loot = Some(card) == Card::from_name("Loot, the Pathfinder");
        let devotee = Some(card) == Card::from_name("Abzan Devotee");
        match mode {
            1 if loot => Some(CounterKind::Stun),
            2 if loot || devotee => Some(CounterKind::PlusOne),
            _ => None,
        }
    }
}

/// Synthetic self-sacrifice source-copy ability for announcement LKI tests.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[cfg(feature = "test-support")]
pub mod issue_93_copy_cost_fixture {
    use super::*;
    std::thread_local! { static MODE: std::cell::Cell<u8> = const { std::cell::Cell::new(0) }; }
    pub struct Guard;
    impl Guard {
        pub(crate) fn new() -> Self {
            MODE.with(|mode| assert_eq!(mode.replace(1), 0));
            Self
        }
        pub(crate) fn prepaid() -> Self {
            MODE.with(|mode| assert_eq!(mode.replace(2), 0));
            Self
        }
    }
    impl Drop for Guard {
        fn drop(&mut self) {
            MODE.with(|mode| mode.set(0));
        }
    }
    pub(super) fn enabled() -> bool {
        MODE.with(|mode| mode.get() == 1)
    }
    pub(super) fn prepaid_enabled() -> bool {
        MODE.with(|mode| mode.get() == 2)
    }
    pub(super) const fn abilities() -> &'static [ActivatedAbility] {
        &[ActivatedAbility {
            exhaust: false,
            guard: ActivationGuard::Always,
            cycling: false,
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                colored: [0; 6],
                generic: 0,
                alternatives: &[],
                additional: None,
                mana_component: false,
                tap: false,
                sacrifice: true,
                exile_self: false,
                discard: false,
                life: 0,
                remove: None,
                loyalty: None,
            },
            targets: TargetPlan::NONE,
            program: &[const { Instruction::copy_tokens(Subject::Source, 1) }],
            sorcery: false,
            once_per_turn: false,
        }]
    }
    pub(super) fn prepaid_abilities() -> &'static [ActivatedAbility] {
        const PREPAID: &[ActivatedAbility] = &[ActivatedAbility {
            cost: ActivationCost {
                colored: [0; 6],
                generic: 0,
                alternatives: &[],
                additional: None,
                mana_component: false,
                tap: false,
                sacrifice: true,
                exile_self: false,
                discard: false,
                life: 0,
                remove: None,
                loyalty: Some(-1),
            },
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::OPPOSING_CREATURE,
                min: 0,
                max: 2,
            }),
            ..abilities()[0]
        }];
        PREPAID
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Serialize for Card {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.identity())
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl<'de> Deserialize<'de> for Card {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let name = String::deserialize(deserializer)?;
        Self::from_name(&name)
            .ok_or_else(|| serde::de::Error::custom(format!("unknown card: {name}")))
    }
}

/// Emit each bounded six-component distribution once in lexicographic
/// order. Fill from the right, then move one unit to the rightmost earlier
/// component with room. At most six positions are read per emitted choice,
/// independent of the quantity. A failed or singleton domain is constant work.
#[doc(hidden)]
pub fn visit_mana_splits(
    capacity: [u64; 6],
    total: u64,
    emit: impl FnMut([u64; 6]) -> bool,
) -> bool {
    visit_bounded_splits(capacity, total, emit)
}

/// The number of columns is fixed by the rules, for example six mana
/// types or all counter kinds. Only emit complete allocations. No work
/// is proportional to the number of individual units or failed prefixes.
#[doc(hidden)]
pub fn visit_bounded_splits<const N: usize>(
    capacity: [u64; N],
    total: u64,
    mut emit: impl FnMut([u64; N]) -> bool,
) -> bool {
    let mut result = [0; N];
    let mut left = total;
    loop {
        for i in (0..N).rev() {
            let n = left.min(capacity[i] - result[i]);
            left -= n;
            result[i] += n;
        }
        if left != 0 {
            return false;
        }
        if emit(result) {
            return true;
        }
        let mut advanced = false;
        for i in (0..N).rev() {
            if left > 0 && result[i] < capacity[i] {
                result[i] += 1;
                left -= 1;
                advanced = true;
                break;
            }
            left += std::mem::take(&mut result[i]);
        }
        if !advanced {
            return false;
        }
    }
}

/// One card's printed alternatives may lead to identical payments. Keep
/// the earlier requirements, never a growing set of emitted distributions.
/// Raw membership tests one six-component vector against each printed row.
#[doc(hidden)]
pub struct PaymentRows {
    pool: Mana,
    wanted: Option<Mana>,
    first: Option<(Mana, u64)>,
    other: Vec<(Mana, u64)>,
}
impl PaymentRows {
    pub fn new(pool: Mana, wanted: Option<Mana>) -> Self {
        Self {
            pool,
            wanted,
            first: None,
            other: Vec::new(),
        }
    }
    fn covers(payment: Mana, required: Mana, generic: u64) -> bool {
        let mut extra = 0u64;
        for i in 0..6 {
            let Some(n) = payment[i].checked_sub(required[i]) else {
                return false;
            };
            extra += u64::from(n);
        }
        extra == generic
    }
    pub fn visit(
        &mut self,
        required: Mana,
        generic: u64,
        mut emit: impl FnMut(Mana) -> bool,
    ) -> bool {
        if (0..6).any(|i| self.pool[i] < required[i]) {
            return false;
        }
        let mut offer = |p| {
            !self
                .first
                .iter()
                .chain(&self.other)
                .any(|&(r, g)| Self::covers(p, r, g))
                && emit(p)
        };
        let done = if let Some(p) = self.wanted {
            (0..6).all(|i| p[i] <= self.pool[i]) && Self::covers(p, required, generic) && offer(p)
        } else {
            let capacity = std::array::from_fn(|i| u64::from(self.pool[i] - required[i]));
            visit_mana_splits(capacity, generic, |extra| {
                offer(std::array::from_fn(|i| required[i] + extra[i] as u32))
            })
        };
        if self.first.is_none() {
            self.first = Some((required, generic));
        } else {
            self.other.push((required, generic));
        }
        done
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub fn payments(pool: Mana, colored: Mana, generic: u64, mut emit: impl FnMut(Mana)) {
    PaymentRows::new(pool, None).visit(colored, generic, |payment| {
        emit(payment);
        false
    });
}

/// Predefined Role characteristics are rules data, independent of printed card names.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoleKind {
    Cursed,
    Monster,
    Royal,
    Sorcerer,
    Wicked,
    YoungHero,
}

/// A scoped, thread-local typed provider for exercising composite loyalty costs
/// through the public action path. It never changes non-test gameplay.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[cfg(feature = "test-support")]
pub mod composite_loyalty_fixture {
    use super::*;
    std::thread_local! { static MODE: std::cell::Cell<u8> = const { std::cell::Cell::new(0) }; }
    pub struct Guard;
    impl Guard {
        pub(crate) fn new() -> Self {
            Self::set(1)
        }
        pub(crate) fn with_mana() -> Self {
            Self::set(2)
        }
        pub(crate) fn with_mana_two_counters() -> Self {
            Self::set(3)
        }
        pub(crate) fn with_mana_positive() -> Self {
            Self::set(4)
        }
        pub(crate) fn with_mana_positive_target() -> Self {
            Self::set(5)
        }
        fn set(mode: u8) -> Self {
            MODE.with(|value| {
                assert_eq!(value.replace(mode), 0);
            });
            Self
        }
    }
    impl Drop for Guard {
        fn drop(&mut self) {
            MODE.with(|value| value.set(0));
        }
    }
    pub(super) fn enabled() -> bool {
        MODE.with(|value| value.get() != 0)
    }
    pub(super) fn target_discount() -> bool {
        MODE.with(|value| value.get() == 5)
    }
    pub(super) fn abilities() -> &'static [ActivatedAbility] {
        match MODE.with(|value| value.get()) {
            2 => MANA_ABILITIES,
            3 => TWO_COUNTER_ABILITIES,
            4 => POSITIVE_MANA_ABILITIES,
            5 => POSITIVE_MANA_TARGET_ABILITIES,
            _ => ABILITIES,
        }
    }
    const fn ability(mana_component: bool, amount: u16) -> ActivatedAbility {
        ActivatedAbility {
            exhaust: false,
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            once_per_turn: false,
            sorcery: true,
            cost: ActivationCost {
                colored: [0; 6],
                generic: if mana_component { 1 } else { 0 },
                alternatives: &[],
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::RemoveCreatureCounters(amount),
                    filter: SacrificeFilter::CREATURE,
                }),
                mana_component,
                tap: false,
                sacrifice: false,
                exile_self: false,
                discard: false,
                life: 0,
                remove: Some((None, 1)),
                loyalty: Some(-1),
            },
            targets: TargetPlan::NONE,
            program: &[],
        }
    }
    const ABILITIES: &[ActivatedAbility] = &[ability(false, 1)];
    const MANA_ABILITIES: &[ActivatedAbility] = &[ability(true, 1)];
    const TWO_COUNTER_ABILITIES: &[ActivatedAbility] = &[ability(true, 2)];
    const POSITIVE_MANA_ABILITIES: &[ActivatedAbility] = &[ActivatedAbility {
        cost: ActivationCost {
            colored: [0; 6],
            generic: 1,
            alternatives: &[],
            additional: None,
            mana_component: true,
            tap: false,
            sacrifice: false,
            exile_self: false,
            discard: false,
            life: 0,
            remove: None,
            loyalty: Some(1),
        },
        ..ability(false, 0)
    }];
    const POSITIVE_MANA_TARGET_ABILITIES: &[ActivatedAbility] = &[ActivatedAbility {
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        ..POSITIVE_MANA_ABILITIES[0]
    }];
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[cfg(feature = "test-support")]
pub mod sacrifice_mana_fixture {
    use super::*;
    std::thread_local! { static MODE: std::cell::Cell<u8> = const { std::cell::Cell::new(0) }; }
    pub struct Guard;
    impl Guard {
        pub(crate) fn new() -> Self {
            Self::set(1)
        }
        pub(crate) fn artifact_only() -> Self {
            Self::set(2)
        }
        fn set(mode: u8) -> Self {
            MODE.with(|v| assert_eq!(v.replace(mode), 0));
            Self
        }
    }
    impl Drop for Guard {
        fn drop(&mut self) {
            MODE.with(|v| v.set(0));
        }
    }
    pub(super) fn enabled() -> bool {
        MODE.with(|v| v.get() != 0)
    }
    const fn ability(program: &'static [Instruction]) -> ActivatedAbility {
        ActivatedAbility {
            exhaust: false,
            guard: ActivationGuard::Always,
            cycling: false,
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                colored: [0; 6],
                generic: 0,
                alternatives: &[],
                additional: None,
                mana_component: false,
                tap: false,
                sacrifice: true,
                exile_self: false,
                discard: false,
                life: 0,
                remove: None,
                loyalty: None,
            },
            targets: TargetPlan::NONE,
            program,
            sorcery: false,
            once_per_turn: false,
        }
    }
    const ARTIFACT_ONLY: &[ActivatedAbility] =
        &[ability(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Fixed([0, 0, 0, 0, 1, 0]),
            quality: &ManaQuality {
                restriction: ManaRestriction::ArtifactSpell,
                spell_bonus: ManaSpellBonus::None,
                retention: ManaRetention::Step,
            },
        })])];
    const ORDINARY: &[ActivatedAbility] =
        &[ability(&[Instruction::AddMana(ManaProduction::Fixed([
            0, 0, 0, 0, 1, 0,
        ]))])];
    pub(super) fn abilities() -> &'static [ActivatedAbility] {
        match MODE.with(|v| v.get()) {
            2 => ARTIFACT_ONLY,
            _ => ORDINARY,
        }
    }
}
