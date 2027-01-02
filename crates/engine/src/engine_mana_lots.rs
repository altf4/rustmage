//! Cold, owned mana provenance. Unattributed mana retains the six-counter fast path.
//! Lots retain an exact source incarnation alongside their frozen spending rules.
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn is_zero(amount: &u64) -> bool {
    *amount == 0
}
use crate::cards::{
    CREATURE_KIND, ChoiceColor, ColorCount, CreatureType, ManaQuality, ManaRestriction,
    ManaRetention, ManaSpellBonus, StaticAbilityFragment,
};

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub enum ManaRestrictionView {
    DevoidSpell,
    ColorlessSpellOrPermanentActivationOrColorlessCost,
    Nongeneric,
    SpellManaValueAtLeast(u64),
    SpellManaValueAtLeastOrX(u64),
    CreatureSpellManaValueAtLeastOrX(u64),
    ExceptCastFromHand,
    CastFromNonhand,
    CastFromExile,
    LegendarySpell,
    ArtifactSpell,
    ArtifactActivation,
    ArtifactSpellOrActivation,
    ArtifactSpellOrArtifactActivation,
    ArtifactSpellOrBattlefieldArtifactActivation,
    ExceptNonArtifactSpells,
    SubtypeSpellOrActivation(&'static str),
    SubtypeSpellOrBattlefieldActivation(&'static str),
    AnySubtypeSpellOrBattlefieldActivation(&'static [&'static str]),
    InstantSorcery,
    InstantSorceryOrKickedSpell,
    KickedSpell,
    InstantSorceryOrDisturb,
    /// Cast an instant or sorcery spell, or activate a Class level bar (CR 716.2c).
    InstantSorceryOrClassLevel,
    ForetellOrInstantSorcery,
    ForetellOrSpellWithForetell,
    CastFromOwnGraveyard,
    NoncreatureSpell,
    CreatureSpells,
    SpellSubtypeAny(&'static [&'static str]),
    PlaneswalkerSpell,
    RoomSpellOrUnlockDoor,
    EnchantmentSpellOrUnlockDoorOrFaceUp,
    Unrestricted,
    Unavailable,
    SpellSubtype(&'static str),
    CreatureSpellOrActivation(CreatureType),
    CreatureSpell(CreatureType),
    EquipmentSpellOrEquip,
    CreatureActivation,
    CreatureSpellsOrActivations,
    BattlefieldCreatureActivation,
    LandActivation,
    AbilityActivation,
    TurnFaceUp,
    FaceDownSpellOrTurnCreatureFaceUp,
    FaceDownSpellOrManifestOrMorph,
    SpellColorCount(ColorCount),
    ColoredSpellWithoutX,
    SpellKinds(u16),
    ChosenTypeOrLegendaryCreatureSpell(Option<CreatureType>),
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub enum ManaSpellBonusView {
    None,
    DragonCreatureHaste,
    Uncounterable,
    CopyRedInstantSorcery,
    CopyColoredInstantSorcery(ChoiceColor),
    CopyInstantSorcery,
    CreatureSpellRiot,
    MulticoloredCreaturePlusOneCounter,
    CreatureHaste,
}
impl ManaSpellBonusView {
    fn tracks_spell_copy(self) -> bool {
        matches!(
            self,
            Self::CopyRedInstantSorcery
                | Self::CopyColoredInstantSorcery(_)
                | Self::CopyInstantSorcery
        )
    }

    fn copies_paid_spell(self, purpose: Purpose) -> bool {
        match purpose {
            Purpose::Spell(facts) if facts.kinds & (4 | 8) != 0 => match self {
                Self::CopyRedInstantSorcery => facts.card.colors() & 8 != 0,
                Self::CopyColoredInstantSorcery(color) => {
                    facts.card.colors() & (1 << color.index()) != 0
                }
                Self::CopyInstantSorcery => true,
                _ => false,
            },
            _ => false,
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ManaCopySource {
    pub object: ObjectRef,
    pub card: Card,
    pub definition: Card,
    pub controller: Player,
    pub facts: DamageFacts,
    pub keywords: Keywords,
    pub tapped: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl std::hash::Hash for ManaCopySource {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        std::hash::Hash::hash(
            &(
                self.object,
                self.card,
                self.definition,
                self.controller.index(),
            ),
            state,
        );
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ManaCopySource {
    fn capture<W: ability_world::CharacteristicWorld + ?Sized>(world: &W, source: CardId) -> Self {
        let object = world.object(source);
        let mut facts = world.game().damage_facts(source);
        facts.card = object.card;
        facts.controller = object.controller;
        facts.kinds = world.kinds(source);
        facts.colors = world.colors(source);
        facts.granted_subtypes = world.subtypes(source);
        facts.token = world.is_token(source);
        facts.counter = world.counter_amounts(source).has_any();
        facts.plus_one = world.counter_count(source, CounterKind::PlusOne) > 0;
        facts.attacking = world.attacking(source);
        Self {
            object: world.reference(source),
            card: object.card,
            definition: object.card,
            controller: object.controller,
            facts,
            keywords: world.game().keywords(source),
            tapped: object.tapped,
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ManaSourcePayment {
    pub source: ObjectRef,
    pub amount: u64,
    pub cave: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub(super) struct SpellManaProvenance {
    pub sources: Vec<ManaSourcePayment>,
    #[serde(skip_serializing_if = "is_zero")]
    pub creature_mana_spent: u64,
    #[serde(skip_serializing_if = "is_zero")]
    pub snow_mana_spent: u64,
    #[serde(skip)]
    pub snow_colors: u8,
    #[serde(skip)]
    pub convokers: Option<SharedVec<ObjectRef>>,
    /// Unlike mana spent, cards referred to by a spell's own abilities
    /// remain part of that spell's payment history on copies (CR 707.10).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delved_keywords: Option<Keywords>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SpellManaProvenance {
    pub(super) fn owned_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.sources.len() * std::mem::size_of::<ManaSourcePayment>()
            + self.convokers.as_ref().map_or(0, |objects| {
                objects.len() * std::mem::size_of::<ObjectRef>()
            })
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct SpendOutcome {
    pub treasure_units: u64,
    pub haste: bool,
    pub uncounterable: bool,
    pub riot_instances: u64,
    pub plus_one_entry_counters: u64,
    #[allow(clippy::box_collection)]
    pub copies: Option<Box<Vec<(ManaCopySource, u64)>>>,
    pub provenance: Option<Box<SpellManaProvenance>>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub(super) struct Quality {
    pub restriction: ManaRestrictionView,
    pub spell_bonus: ManaSpellBonusView,
    pub retention: ManaRetention,
    pub copy_source: Option<ManaCopySource>,
    /// Exact source of this mana. A later copy or transform can acquire a listener.
    pub producer: Option<ObjectRef>,
    /// Frozen at production, including when a cost sacrifices the source.
    pub cave_source: bool,
    pub treasure_source: bool,
    pub creature_source: bool,
    pub snow_source: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn quality_from_world<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    production: ManaProduction,
    source: CardId,
) -> Option<Quality> {
    Some(Quality::capture(world, source, production.quality()))
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Quality {
    pub(super) const ORDINARY: Self = Self {
        restriction: ManaRestrictionView::Unrestricted,
        spell_bonus: ManaSpellBonusView::None,
        retention: ManaRetention::Step,
        copy_source: None,
        producer: None,
        cave_source: false,
        treasure_source: false,
        creature_source: false,
        snow_source: false,
    };
    pub(super) fn with_producer<W: ability_world::CharacteristicWorld + ?Sized>(
        mut self,
        world: &W,
        source: CardId,
    ) -> Self {
        let card = world.object(source).card;
        let subtypes = world.subtypes(source);
        self.producer = Some(world.reference(source));
        self.cave_source = subtypes.has(card, "Cave");
        self.treasure_source = subtypes.has(card, "Treasure");
        self.creature_source = world.object(source).zone == Zone::Battlefield
            && world.kinds(source) & CREATURE_KIND != 0;
        self.snow_source = world.snow(source);
        self
    }
    pub(super) fn capture<W: ability_world::CharacteristicWorld + ?Sized>(
        world: &W,
        source: CardId,
        quality: ManaQuality,
    ) -> Self {
        Self {
            restriction: match quality.restriction {
                ManaRestriction::DevoidSpell => ManaRestrictionView::DevoidSpell,
                ManaRestriction::ColorlessSpellOrPermanentActivationOrColorlessCost => {
                    ManaRestrictionView::ColorlessSpellOrPermanentActivationOrColorlessCost
                }
                ManaRestriction::Nongeneric => ManaRestrictionView::Nongeneric,
                ManaRestriction::ColoredSpellWithoutX => ManaRestrictionView::ColoredSpellWithoutX,
                ManaRestriction::SpellColorCount(count) => {
                    ManaRestrictionView::SpellColorCount(count)
                }
                ManaRestriction::SpellManaValueAtLeast(minimum) => {
                    ManaRestrictionView::SpellManaValueAtLeast(minimum)
                }
                ManaRestriction::SpellManaValueAtLeastOrX(minimum) => {
                    ManaRestrictionView::SpellManaValueAtLeastOrX(minimum)
                }
                ManaRestriction::CreatureSpellManaValueAtLeastOrX(minimum) => {
                    ManaRestrictionView::CreatureSpellManaValueAtLeastOrX(minimum)
                }
                ManaRestriction::ChosenSubtypeSpellOrActivation => {
                    match world.entry_value(world.reference(source)) {
                        Some(EntryChoiceValue::CreatureType(kind)) => {
                            ManaRestrictionView::SubtypeSpellOrActivation(kind.name())
                        }
                        _ => ManaRestrictionView::Unavailable,
                    }
                }
                ManaRestriction::ExceptCastFromHand => ManaRestrictionView::ExceptCastFromHand,
                ManaRestriction::CastFromNonhand => ManaRestrictionView::CastFromNonhand,
                ManaRestriction::CastFromExile => ManaRestrictionView::CastFromExile,
                ManaRestriction::EquipmentSpellOrEquip => {
                    ManaRestrictionView::EquipmentSpellOrEquip
                }
                ManaRestriction::CreatureActivation => ManaRestrictionView::CreatureActivation,
                ManaRestriction::CreatureSpellsOrActivations => {
                    ManaRestrictionView::CreatureSpellsOrActivations
                }
                ManaRestriction::BattlefieldCreatureActivation => {
                    ManaRestrictionView::BattlefieldCreatureActivation
                }
                ManaRestriction::LandActivation => ManaRestrictionView::LandActivation,
                ManaRestriction::AbilityActivation => ManaRestrictionView::AbilityActivation,
                ManaRestriction::ForetellOrInstantSorcery => {
                    ManaRestrictionView::ForetellOrInstantSorcery
                }
                ManaRestriction::ForetellOrSpellWithForetell => {
                    ManaRestrictionView::ForetellOrSpellWithForetell
                }
                ManaRestriction::TurnFaceUp => ManaRestrictionView::TurnFaceUp,
                ManaRestriction::FaceDownSpellOrTurnCreatureFaceUp => {
                    ManaRestrictionView::FaceDownSpellOrTurnCreatureFaceUp
                }
                ManaRestriction::FaceDownSpellOrManifestOrMorph => {
                    ManaRestrictionView::FaceDownSpellOrManifestOrMorph
                }
                ManaRestriction::LegendarySpell => ManaRestrictionView::LegendarySpell,
                ManaRestriction::ArtifactSpell => ManaRestrictionView::ArtifactSpell,
                ManaRestriction::ArtifactActivation => ManaRestrictionView::ArtifactActivation,
                ManaRestriction::ArtifactSpellOrActivation => {
                    ManaRestrictionView::ArtifactSpellOrActivation
                }
                ManaRestriction::ArtifactSpellOrArtifactActivation => {
                    ManaRestrictionView::ArtifactSpellOrArtifactActivation
                }
                ManaRestriction::ArtifactSpellOrBattlefieldArtifactActivation => {
                    ManaRestrictionView::ArtifactSpellOrBattlefieldArtifactActivation
                }
                ManaRestriction::ExceptNonArtifactSpells => {
                    ManaRestrictionView::ExceptNonArtifactSpells
                }
                ManaRestriction::SubtypeSpellOrActivation(subtype) => {
                    ManaRestrictionView::SubtypeSpellOrActivation(subtype)
                }
                ManaRestriction::SubtypeSpellOrBattlefieldActivation(subtype) => {
                    ManaRestrictionView::SubtypeSpellOrBattlefieldActivation(subtype)
                }
                ManaRestriction::AnySubtypeSpellOrBattlefieldActivation(subtypes) => {
                    ManaRestrictionView::AnySubtypeSpellOrBattlefieldActivation(subtypes)
                }
                ManaRestriction::InstantSorcery => ManaRestrictionView::InstantSorcery,
                ManaRestriction::InstantSorceryOrClassLevel => {
                    ManaRestrictionView::InstantSorceryOrClassLevel
                }
                ManaRestriction::InstantSorceryOrDisturb => {
                    ManaRestrictionView::InstantSorceryOrDisturb
                }
                ManaRestriction::CastFromOwnGraveyard => ManaRestrictionView::CastFromOwnGraveyard,
                ManaRestriction::InstantSorceryOrKickedSpell => {
                    ManaRestrictionView::InstantSorceryOrKickedSpell
                }
                ManaRestriction::KickedSpell => ManaRestrictionView::KickedSpell,
                ManaRestriction::NoncreatureSpell => ManaRestrictionView::NoncreatureSpell,
                ManaRestriction::CreatureSpells => ManaRestrictionView::CreatureSpells,
                ManaRestriction::SpellKinds(kinds) => ManaRestrictionView::SpellKinds(kinds),
                ManaRestriction::CreatureSpellSubtype(subtype) => {
                    ManaRestrictionView::CreatureSpell(
                        CreatureType::from_name(subtype)
                            .or_rollback("typed creature mana restriction"),
                    )
                }
                ManaRestriction::SpellSubtypeAny(subtypes) => {
                    ManaRestrictionView::SpellSubtypeAny(subtypes)
                }
                ManaRestriction::PlaneswalkerSpell => ManaRestrictionView::PlaneswalkerSpell,
                ManaRestriction::RoomSpellOrUnlockDoor => {
                    ManaRestrictionView::RoomSpellOrUnlockDoor
                }
                ManaRestriction::EnchantmentSpellOrUnlockDoorOrFaceUp => {
                    ManaRestrictionView::EnchantmentSpellOrUnlockDoorOrFaceUp
                }

                ManaRestriction::Unrestricted => ManaRestrictionView::Unrestricted,
                ManaRestriction::SpellSubtype(subtype) => {
                    ManaRestrictionView::SpellSubtype(subtype)
                }
                ManaRestriction::ChosenCreatureSpell => {
                    match world.entry_value(world.reference(source)) {
                        Some(EntryChoiceValue::CreatureType(kind)) => {
                            ManaRestrictionView::CreatureSpell(kind)
                        }
                        _ => ManaRestrictionView::Unavailable,
                    }
                }
                ManaRestriction::ChosenTypeOrLegendaryCreatureSpell => {
                    let chosen_type = match world.entry_value(world.reference(source)) {
                        Some(EntryChoiceValue::CreatureType(kind)) => Some(kind),
                        _ => None,
                    };
                    ManaRestrictionView::ChosenTypeOrLegendaryCreatureSpell(chosen_type)
                }
                ManaRestriction::ChosenCreatureSpellOrActivation => {
                    match world.entry_value(world.reference(source)) {
                        Some(EntryChoiceValue::CreatureType(kind)) => {
                            ManaRestrictionView::CreatureSpellOrActivation(kind)
                        }
                        _ => ManaRestrictionView::Unavailable,
                    }
                }
            },
            spell_bonus: match quality.spell_bonus {
                ManaSpellBonus::None => ManaSpellBonusView::None,
                ManaSpellBonus::Uncounterable => ManaSpellBonusView::Uncounterable,
                ManaSpellBonus::DragonCreatureHaste => ManaSpellBonusView::DragonCreatureHaste,
                ManaSpellBonus::CreatureHaste => ManaSpellBonusView::CreatureHaste,
                ManaSpellBonus::CopyRedInstantSorcery => ManaSpellBonusView::CopyRedInstantSorcery,
                ManaSpellBonus::CopyInstantSorcery => ManaSpellBonusView::CopyInstantSorcery,
                ManaSpellBonus::CreatureSpellRiot => ManaSpellBonusView::CreatureSpellRiot,
                ManaSpellBonus::MulticoloredCreaturePlusOneCounter => {
                    ManaSpellBonusView::MulticoloredCreaturePlusOneCounter
                }
            },
            retention: quality.retention,
            copy_source: matches!(
                quality.spell_bonus,
                ManaSpellBonus::CopyRedInstantSorcery | ManaSpellBonus::CopyInstantSorcery
            )
            .then(|| ManaCopySource::capture(world, source)),
            ..Self::ORDINARY
        }
        .with_producer(world, source)
    }
    /// The matching color is fixed when the mana is produced. The mana
    /// symbol and the source's later text are independent of this choice.
    pub(super) fn with_words(mut self, words: TextChanges) -> Self {
        if self.spell_bonus == ManaSpellBonusView::CopyRedInstantSorcery {
            let color = words.color(ChoiceColor::Red);
            if color != ChoiceColor::Red {
                self.spell_bonus = ManaSpellBonusView::CopyColoredInstantSorcery(color);
            }
        }
        self
    }
    pub(super) fn with_definition(mut self, definition: Card) -> Self {
        if let Some(source) = &mut self.copy_source {
            source.definition = definition;
        }
        self
    }
    // Tap triggers freeze exactly the producer and these four characteristics.
    // Ignore restricted lots from the same source, even if they have the same color.
    fn tap_bonus_key(self) -> Option<u128> {
        let producer = self.producer?;
        let plain = Self {
            producer: Some(producer),
            cave_source: self.cave_source,
            treasure_source: self.treasure_source,
            creature_source: self.creature_source,
            snow_source: self.snow_source,
            ..Self::ORDINARY
        };
        self.same_rules(plain).then(|| {
            linear::identity(Some(producer)) << 4
                | u128::from(self.cave_source) << 3
                | u128::from(self.treasure_source) << 2
                | u128::from(self.creature_source) << 1
                | u128::from(self.snow_source)
        })
    }
    fn same_rules(self, other: Self) -> bool {
        let identity = |source: Option<ManaCopySource>| {
            source.map(|s| (s.object, s.card, s.definition, s.controller))
        };
        self.restriction == other.restriction
            && self.spell_bonus == other.spell_bonus
            && self.retention == other.retention
            && self.treasure_source == other.treasure_source
            && self.creature_source == other.creature_source
            && self.snow_source == other.snow_source
            && self.producer == other.producer
            && self.cave_source == other.cave_source
            && identity(self.copy_source) == identity(other.copy_source)
    }
    pub(super) fn eligible(self, purpose: Purpose) -> bool {
        if purpose.treasure_only() && !self.treasure_source {
            return false;
        }
        match self.restriction {
            ManaRestrictionView::DevoidSpell => {
                matches!(purpose, Purpose::Spell(source) if source.card.has_devoid())
            }
            ManaRestrictionView::ColorlessSpellOrPermanentActivationOrColorlessCost => {
                purpose.has_colorless_cost()
                    || matches!(purpose, Purpose::Spell(source) if source.colorless)
                    || matches!(purpose, Purpose::Activation(source) if source.on_battlefield && source.colorless)
            }
            // Eligibility by purpose precedes the check of individual cost symbols.
            ManaRestrictionView::Nongeneric => true,
            ManaRestrictionView::ColoredSpellWithoutX => {
                matches!(purpose, Purpose::Spell(facts)
                    if facts.card.colors() != 0 && facts.card.x_symbols() == 0)
            }
            ManaRestrictionView::SpellColorCount(count) => {
                matches!(purpose, Purpose::Spell(facts) if count.matches(facts.card.colors()))
            }
            ManaRestrictionView::SpellManaValueAtLeast(minimum) => {
                matches!(purpose, Purpose::Spell(source) if source.mana_value >= minimum)
            }
            ManaRestrictionView::SpellManaValueAtLeastOrX(minimum) => {
                matches!(purpose, Purpose::Spell(source)
                    if source.mana_value >= minimum || source.card.x_symbols() != 0)
            }
            ManaRestrictionView::CreatureSpellManaValueAtLeastOrX(minimum) => {
                matches!(purpose, Purpose::Spell(source) if source.card.is_creature()
                    && (source.mana_value >= minimum || source.card.x_symbols() != 0))
            }
            ManaRestrictionView::ExceptCastFromHand => {
                !matches!(purpose, Purpose::Spell(source) if source.cast_from_hand)
            }
            ManaRestrictionView::CastFromNonhand => {
                matches!(purpose, Purpose::Spell(source) if !source.cast_from_hand)
            }
            ManaRestrictionView::CastFromExile => {
                matches!(purpose, Purpose::Spell(source) if source.cast_from_exile)
            }
            ManaRestrictionView::EquipmentSpellOrEquip => match purpose {
                Purpose::Spell(facts) => facts.has_subtype("Equipment"),
                Purpose::Activation(facts) => facts.equip,
                _ => false,
            },
            ManaRestrictionView::CreatureActivation => {
                matches!(purpose, Purpose::Activation(facts) if facts.kinds & CREATURE_KIND != 0)
            }
            ManaRestrictionView::CreatureSpellsOrActivations => match purpose {
                Purpose::Spell(facts) => facts.kinds & CREATURE_KIND != 0,
                Purpose::Activation(facts) => {
                    facts.on_battlefield && facts.kinds & CREATURE_KIND != 0
                }
                _ => false,
            },
            ManaRestrictionView::BattlefieldCreatureActivation => {
                matches!(purpose, Purpose::Activation(facts)
                    if facts.on_battlefield && facts.kinds & CREATURE_KIND != 0)
            }
            ManaRestrictionView::LandActivation => {
                matches!(purpose, Purpose::Activation(facts) if facts.kinds & 2 != 0)
            }
            ManaRestrictionView::AbilityActivation => matches!(purpose, Purpose::Activation(_)),
            ManaRestrictionView::TurnFaceUp => matches!(purpose, Purpose::FaceUp { .. }),
            ManaRestrictionView::FaceDownSpellOrTurnCreatureFaceUp => {
                matches!(purpose, Purpose::FaceUp { creature: true, .. })
                    || matches!(purpose, Purpose::Spell(source)
                        if manifest::FaceDownCause::is_creature_spell_definition(source.card))
            }
            ManaRestrictionView::FaceDownSpellOrManifestOrMorph => {
                use manifest::FaceUpMethod;
                matches!(
                    purpose,
                    Purpose::FaceUp {
                        method: FaceUpMethod::ManifestMana
                            | FaceUpMethod::Morph
                            | FaceUpMethod::Megamorph,
                        ..
                    }
                ) || matches!(purpose, Purpose::Spell(source)
                    if manifest::FaceDownCause::is_creature_spell_definition(source.card))
            }
            ManaRestrictionView::LegendarySpell => {
                matches!(purpose, Purpose::Spell(facts) if facts.legendary)
            }
            ManaRestrictionView::ArtifactSpell => {
                matches!(purpose, Purpose::Spell(facts) if facts.kinds & 16 != 0)
            }
            ManaRestrictionView::ArtifactActivation => {
                matches!(purpose, Purpose::Activation(facts) if facts.kinds & 16 != 0)
            }
            ManaRestrictionView::ArtifactSpellOrActivation => match purpose {
                Purpose::Spell(facts) => facts.kinds & 16 != 0,
                Purpose::Activation(_) => true,
                _ => false,
            },
            ManaRestrictionView::ArtifactSpellOrArtifactActivation => match purpose {
                Purpose::Spell(facts) | Purpose::Activation(facts) => facts.kinds & 16 != 0,
                _ => false,
            },
            ManaRestrictionView::ArtifactSpellOrBattlefieldArtifactActivation => match purpose {
                Purpose::Spell(facts) => facts.kinds & 16 != 0,
                Purpose::Activation(facts) => facts.kinds & 16 != 0 && facts.on_battlefield,
                _ => false,
            },
            ManaRestrictionView::ExceptNonArtifactSpells => {
                !matches!(purpose, Purpose::Spell(facts) if facts.kinds & 16 == 0)
            }
            ManaRestrictionView::SubtypeSpellOrActivation(subtype) => match purpose {
                Purpose::Spell(facts) | Purpose::Activation(facts) => facts.has_subtype(subtype),
                _ => false,
            },
            ManaRestrictionView::SubtypeSpellOrBattlefieldActivation(subtype) => match purpose {
                Purpose::Spell(facts) => facts.has_subtype(subtype),
                Purpose::Activation(facts) => facts.on_battlefield && facts.has_subtype(subtype),
                _ => false,
            },
            ManaRestrictionView::AnySubtypeSpellOrBattlefieldActivation(subtypes) => {
                let facts = match purpose {
                    Purpose::Spell(facts) => facts,
                    Purpose::Activation(facts) if facts.on_battlefield => facts,
                    _ => return false,
                };
                subtypes.iter().any(|subtype| facts.has_subtype(subtype))
            }
            ManaRestrictionView::ForetellOrInstantSorcery => {
                matches!(purpose, Purpose::Foretell)
                    || matches!(purpose, Purpose::Spell(spell) if spell.kinds & (4 | 8) != 0)
            }
            ManaRestrictionView::ForetellOrSpellWithForetell => {
                matches!(purpose, Purpose::Foretell)
                    || matches!(purpose, Purpose::Spell(spell) if spell.card.foretell_cost().is_some())
            }
            ManaRestrictionView::InstantSorcery => {
                matches!(purpose, Purpose::Spell(facts) if facts.kinds & (4 | 8) != 0)
            }
            ManaRestrictionView::CastFromOwnGraveyard => {
                matches!(purpose, Purpose::Spell(source) if source.cast_from_own_graveyard)
            }
            ManaRestrictionView::InstantSorceryOrClassLevel => match purpose {
                Purpose::Spell(facts) => facts.kinds & (4 | 8) != 0,
                Purpose::Activation(facts) => facts.gains_class_level,
                _ => false,
            },
            ManaRestrictionView::InstantSorceryOrDisturb => {
                matches!(purpose, Purpose::Spell(source) if source.kinds & (4 | 8) != 0 || source.disturbed)
            }
            ManaRestrictionView::InstantSorceryOrKickedSpell => {
                matches!(purpose, Purpose::Spell(facts) if facts.kinds & (4 | 8) != 0 || facts.kicked)
            }
            ManaRestrictionView::KickedSpell => {
                matches!(purpose, Purpose::Spell(facts) if facts.kicked)
            }
            ManaRestrictionView::NoncreatureSpell => {
                matches!(purpose, Purpose::Spell(facts) if facts.kinds & CREATURE_KIND == 0)
            }
            ManaRestrictionView::CreatureSpells => {
                matches!(purpose, Purpose::Spell(facts) if facts.kinds & CREATURE_KIND != 0)
            }
            ManaRestrictionView::SpellKinds(kinds) => {
                matches!(purpose, Purpose::Spell(facts) if facts.kinds & kinds != 0)
            }
            ManaRestrictionView::ChosenTypeOrLegendaryCreatureSpell(chosen_type) => {
                matches!(purpose, Purpose::Spell(facts) if facts.kinds & CREATURE_KIND != 0
                    && (facts.legendary || chosen_type.is_some_and(|kind| facts.has_subtype(kind.name()))))
            }
            ManaRestrictionView::SpellSubtypeAny(subtypes) => {
                matches!(purpose, Purpose::Spell(facts) if subtypes.iter().any(|subtype| facts.has_subtype(subtype)))
            }
            ManaRestrictionView::PlaneswalkerSpell => {
                matches!(purpose, Purpose::Spell(facts) if facts.kinds & 64 != 0)
            }
            ManaRestrictionView::RoomSpellOrUnlockDoor => {
                matches!(
                    purpose,
                    Purpose::UnlockDoor | Purpose::UnlockDoorColorlessCost
                ) || matches!(purpose, Purpose::Spell(facts) if facts.has_subtype("Room"))
            }
            ManaRestrictionView::EnchantmentSpellOrUnlockDoorOrFaceUp => {
                matches!(
                    purpose,
                    Purpose::UnlockDoor | Purpose::UnlockDoorColorlessCost | Purpose::FaceUp { .. }
                ) || matches!(purpose, Purpose::Spell(facts) if facts.kinds & 32 != 0)
            }
            ManaRestrictionView::Unrestricted => true,
            ManaRestrictionView::Unavailable => false,
            ManaRestrictionView::SpellSubtype(subtype) => {
                matches!(purpose, Purpose::Spell(facts) if facts.has_subtype(subtype))
            }
            ManaRestrictionView::CreatureSpell(kind) => {
                matches!(purpose, Purpose::Spell(facts) if facts.kinds & CREATURE_KIND != 0 && facts.has_subtype(kind.name()))
            }
            ManaRestrictionView::CreatureSpellOrActivation(kind) => match purpose {
                Purpose::Spell(facts) | Purpose::Activation(facts) => {
                    facts.kinds & CREATURE_KIND != 0 && facts.has_subtype(kind.name())
                }
                _ => false,
            },
        }
    }
    pub(super) fn grants_haste(self, purpose: Purpose) -> bool {
        matches!(purpose, Purpose::Spell(facts)
            if facts.kinds & CREATURE_KIND != 0
                && (self.spell_bonus == ManaSpellBonusView::CreatureHaste
                    || self.spell_bonus == ManaSpellBonusView::DragonCreatureHaste
                        && facts.has_subtype("Dragon")))
    }
    fn grants_multicolored_entry_counter(self) -> bool {
        self.spell_bonus == ManaSpellBonusView::MulticoloredCreaturePlusOneCounter
    }
    fn grants_riot(self, purpose: Purpose) -> bool {
        self.spell_bonus == ManaSpellBonusView::CreatureSpellRiot
            && matches!(purpose, Purpose::Spell(facts) if facts.kinds & CREATURE_KIND != 0)
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Purpose {
    Other,
    OtherColorlessCost,
    Foretell,
    UnlockDoor,
    UnlockDoorColorlessCost,
    FaceUp {
        object: ObjectRef,
        creature: bool,
        method: manifest::FaceUpMethod,
        colorless_cost: bool,
    },
    Spell(Source),
    Activation(Source),
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Purpose {
    /// Evaluate the whole price before spend-as substitutions. A {C} symbol
    /// allows this mana to pay even the generic portion of that same cost.
    pub(super) fn with_required(self, required: Mana) -> Self {
        self.with_colorless_cost(required[5] != 0)
    }

    pub(super) fn with_colorless_cost(self, present: bool) -> Self {
        match self {
            Self::Spell(mut source) => {
                source.colorless_cost = present;
                Self::Spell(source)
            }
            Self::Activation(mut source) => {
                source.colorless_cost = present;
                Self::Activation(source)
            }
            Self::FaceUp {
                object,
                creature,
                method,
                ..
            } => Self::FaceUp {
                object,
                creature,
                method,
                colorless_cost: present,
            },
            Self::UnlockDoor | Self::UnlockDoorColorlessCost => {
                if present {
                    Self::UnlockDoorColorlessCost
                } else {
                    Self::UnlockDoor
                }
            }
            Self::Other | Self::OtherColorlessCost => {
                if present {
                    Self::OtherColorlessCost
                } else {
                    Self::Other
                }
            }
            Self::Foretell => self,
        }
    }

    pub(super) fn has_colorless_cost(self) -> bool {
        match self {
            Self::Spell(source) | Self::Activation(source) => source.colorless_cost,
            Self::FaceUp { colorless_cost, .. } => colorless_cost,
            Self::OtherColorlessCost | Self::UnlockDoorColorlessCost => true,
            _ => false,
        }
    }

    #[cfg(feature = "test-support")]
    pub(super) fn opposing_ice_exile(self) -> bool {
        matches!(self, Self::Spell(source) if source.opposing_ice_exile)
    }

    pub(super) fn with_spell_source(self, source: Option<ObjectRef>) -> Self {
        match self {
            Self::Spell(mut spell) => {
                spell.source_object = source;
                Self::Spell(spell)
            }
            _ => self,
        }
    }

    fn qualifying_for_paid_entry_counter(self, game: &Game) -> bool {
        let Self::Spell(spell) = self else {
            return false;
        };
        spell.kinds & CREATURE_KIND != 0
            && spell
                .source_object
                .map_or_else(
                    || spell.card.colors(),
                    |object| characteristic_layers::stack_colors(game, object.card, spell.card),
                )
                .count_ones()
                > 1
    }

    pub(super) fn treasure_only(self) -> bool {
        matches!(self, Self::Spell(source) if source.treasure_mana_only)
    }

    pub(super) fn face_up<W: ability_world::CharacteristicWorld + ?Sized>(
        world: &W,
        object: ObjectRef,
        method: manifest::FaceUpMethod,
    ) -> Self {
        let creature = world.reference(object.card) == object
            && world.object(object.card).zone == Zone::Battlefield
            && world.kinds(object.card) & CREATURE_KIND != 0;
        Self::FaceUp {
            object,
            creature,
            method,
            colorless_cost: false,
        }
    }

    pub(super) fn with_live_characteristics<W: ability_world::CharacteristicWorld + ?Sized>(
        self,
        world: &W,
        caster: Player,
    ) -> Self {
        match self {
            Self::Spell(mut spell) => {
                if let Some(object) = spell.source_object {
                    spell.colorless =
                        characteristic_layers::stack_colors(world, object.card, spell.card) == 0;
                }
                spell.subtypes =
                    subtypes::spell_subtypes(world, caster, spell.card, spell.subtypes);
                spell.kinds = characteristic_layers::add_nonland_permanent_artifact(
                    world,
                    caster,
                    spell.kinds,
                );
                Self::Spell(spell)
            }
            Self::FaceUp {
                object,
                method,
                colorless_cost,
                ..
            } => Self::face_up(world, object, method).with_colorless_cost(colorless_cost),
            _ => self,
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct Source {
    pub card: Card,
    pub mana_value: u64,
    pub kinds: u16,
    pub colorless: bool,
    pub colorless_cost: bool,
    /// The actual selected face and copiable legendary supertype for a spell.
    pub legendary: bool,
    pub kicked: bool,
    pub dashed: bool,
    pub subtypes: GrantedSubtypes,
    pub foreign_stash: bool,
    /// Frozen cast origin; irrelevant for abilities and non-cast payments.
    pub cast_from_hand: bool,
    /// A library card whose announcement has yet to move it to the stack.
    pub library_departure: Option<CardId>,
    pub cast_from_exile: bool,
    pub opposing_ice_exile: bool,
    pub cast_from_own_graveyard: bool,
    pub disturbed: bool,
    pub spend_any_mana: bool,
    /// The exact exiled card can spend any color, while explicit {C} still requires colorless.
    pub spend_any_color: bool,
    pub treasure_mana_only: bool,
    pub color_payment_source: Option<CastColorPaymentSource>,
    pub linked_mana_source: Option<(ObjectRef, Option<u64>)>,
    /// The live rules object for source-specific spending terms and bonuses.
    pub source_object: Option<ObjectRef>,
    /// The exact acquired instance determines its scoped spending permission.
    pub activation_slot: Option<u64>,
    pub on_battlefield: bool,
    pub equip: bool,
    pub gains_class_level: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Source {
    pub(super) fn with_activation(mut self, ability: &ActivatedAbility) -> Self {
        self.colorless_cost = ability.cost.colored[5] != 0;
        self.equip = ability.is_equip();
        self.gains_class_level = matches!(ability.guard, ActivationGuard::ClassLevelExactly(_))
            && matches!(ability.program, [Instruction::GainClassLevel(_)]);
        self
    }
    pub(super) fn with_activation_slot(mut self, slot: Option<u64>) -> Self {
        self.activation_slot = slot;
        self
    }
    pub(super) fn in_world<W: ability_world::CharacteristicWorld + ?Sized>(
        world: &W,
        id: CardId,
    ) -> Self {
        Self {
            card: world.object(id).card,
            mana_value: world.mana_value(id),
            kinds: world.kinds(id),
            colorless: world.colors(id) == 0,
            colorless_cost: false,
            legendary: false,
            kicked: false,
            dashed: false,
            subtypes: world.subtypes(id),
            foreign_stash: false,
            cast_from_hand: false,
            library_departure: None,
            cast_from_exile: false,
            opposing_ice_exile: false,
            cast_from_own_graveyard: false,
            disturbed: false,
            spend_any_mana: false,
            spend_any_color: false,
            treasure_mana_only: false,
            color_payment_source: None,
            linked_mana_source: None,
            source_object: Some(world.reference(id)),
            activation_slot: None,
            on_battlefield: world.object(id).zone == Zone::Battlefield,
            equip: false,
            gains_class_level: false,
        }
    }
    fn has_subtype(self, subtype: &str) -> bool {
        self.subtypes.has(self.card, subtype)
    }
    fn printed(card: Card) -> Self {
        Self {
            card,
            mana_value: card.fixed_mana_value(),
            kinds: card.kind_mask(),
            colorless: card.colors() == 0,
            colorless_cost: card.cost().0[5] != 0,
            legendary: card.is_legendary(),
            kicked: false,
            dashed: false,
            subtypes: GrantedSubtypes::default(),
            foreign_stash: false,
            cast_from_hand: false,
            library_departure: None,
            cast_from_exile: false,
            opposing_ice_exile: false,
            cast_from_own_graveyard: false,
            disturbed: false,
            spend_any_mana: false,
            spend_any_color: false,
            treasure_mana_only: false,
            color_payment_source: None,
            linked_mana_source: None,
            source_object: None,
            activation_slot: None,
            on_battlefield: false,
            equip: false,
            gains_class_level: false,
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl From<DamageFacts> for Source {
    fn from(facts: DamageFacts) -> Self {
        Self {
            card: facts.card,
            mana_value: facts.card.fixed_mana_value(),
            kinds: facts.kinds,
            colorless: facts.colors == 0,
            colorless_cost: false,
            legendary: false,
            kicked: false,
            dashed: false,
            subtypes: facts.granted_subtypes,
            foreign_stash: false,
            cast_from_hand: false,
            library_departure: None,
            cast_from_exile: false,
            opposing_ice_exile: false,
            cast_from_own_graveyard: false,
            disturbed: false,
            spend_any_mana: false,
            spend_any_color: false,
            treasure_mana_only: false,
            color_payment_source: None,
            linked_mana_source: None,
            source_object: None,
            activation_slot: None,
            on_battlefield: facts.battlefield,
            equip: false,
            gains_class_level: false,
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) struct Lot {
    pub quality: Quality,
    pub amounts: [u128; 6],
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ManaLotView {
    pub player: Player,
    pub lot: usize,
    pub restriction: ManaRestrictionView,
    pub spell_bonus: ManaSpellBonusView,
    pub retention: ManaRetention,
    pub copy_source: Option<ManaCopySource>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub producer: Option<ObjectRef>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub cave_source: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub treasure_source: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub creature_source: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub snow_source: bool,
    pub amounts: Mana,
}
/// One scalar allocation domain; large pools never enumerate a Cartesian product.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ManaLotSpendRange {
    /// Original action whose costs remain uncommitted during this choice.
    pub action: Action,
    pub lot: usize,
    pub color: usize,
    pub minimum: u32,
    pub maximum: u32,
    /// When present, this exact sorted set refines the interval (guided mana
    /// windows can have holes). None means every integer in the interval.
    pub values: Option<Vec<u32>>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ManaLotSpendRange {
    pub fn contains(&self, amount: u32) -> bool {
        (self.minimum..=self.maximum).contains(&amount)
            && self
                .values
                .as_ref()
                .is_none_or(|values| values.binary_search(&amount).is_ok())
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct ManaState {
    pub pools: [SharedVec<Lot>; 2],
    pub retained_colors_until_cleanup: [u8; 2],
    /// No stated duration: lost or ineligibly spent mana makes its DTA inert,
    /// not ended. Only exact source identity remains observable (CR609.7a).
    #[allow(clippy::box_collection)]
    pub inert_copy_sources: Option<Box<legality_work::Rows<ObjectRef>>>,
    pub prepared: Option<legality_work::Rows<payment_symbols::Cost>>,
    pub effect_quality: Option<Quality>,
    pub announcement_quality: Option<(ObjectRef, Quality)>,
    pub trace: Option<SpendRequest>,
    pub replay: Option<legality_work::Rows<Mana>>,
    pub choice: Option<Box<SpendChoice>>,
    pub tap_bonus: Option<Box<mana_tap_bonus::TapBonusChoice>>,
    pub tap_production: Option<Box<mana_tap_bonus::TapProductionChoice>>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ManaState {
    fn retain_inert_copy_sources(&mut self, sources: Vec<ObjectRef>) {
        if sources.is_empty() {
            return;
        }
        // A single spend can consume many attributed lots, including
        // several belonging to one producer. Preserve the canonical
        // history without shifting its entire tail per source.
        let roots = self.inert_copy_sources.get_or_insert_with(Default::default);
        roots.extend(sources);
        linear::order(roots, |&r| linear::identity(Some(r)));
        roots.dedup();
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct SpendingLot {
    first: usize,
    count: usize,
    lot: Lot,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct SpendRequest {
    actor: Player,
    purpose: Purpose,
    payment: Mana,
    lots: SharedVec<Lot>,
    costs: legality_work::Rows<payment_symbols::Cost>,
    ordinary: [u128; 6],
    /// Public spending rules can group multiple exact producer receipts.
    groups: legality_work::Rows<SpendingLot>,
    group_by_lot: legality_work::Rows<Option<usize>>,
    fungible: [u128; 6],
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SpendRequest {
    fn concrete_allocation(&self, spent: &[Mana], mut remaining: [u128; 6]) -> Vec<Mana> {
        for (left, ordinary) in remaining.iter_mut().zip(self.ordinary) {
            *left = left.saturating_sub(ordinary);
        }
        lift_spending_allocation(
            &self.lots,
            &self.group_by_lot,
            spent.iter().map(|amount| amount.map(u128::from)).collect(),
            remaining,
        )
        .into_iter()
        .map(|allocation| allocation.map(|used| u32::try_from(used).capacity("concrete payment")))
        .collect()
    }

    fn distribution(&self) -> payment_symbols::Allocation {
        payment_symbols::Allocation::new(
            self.fungible,
            self.groups.iter().map(|g| &g.lot),
            self.purpose,
        )
    }
    fn default_allocation(&self) -> Vec<Mana> {
        let mut spent = legality_work::table([0; 6], self.groups.len());
        let mut remaining = self.payment.map(u128::from);
        let mut supply = self.distribution();
        for (position, group) in spent.iter_mut().enumerate() {
            let lot = &self.groups[position].lot;
            if !lot.quality.eligible(self.purpose) {
                continue;
            }
            for (color, value) in group.iter_mut().enumerate() {
                let (minimum, _) = supply
                    .bounds(lot, color, remaining, self.costs.first().copied())
                    .or_rollback("validated payment has a debit");
                *value = u32::try_from(minimum).capacity("concrete payment");
                remaining[color] -= minimum;
                supply.commit(lot, color, minimum);
            }
        }
        self.concrete_allocation(&spent, remaining)
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct SpendChoice {
    request: SpendRequest,
    action: Action,
    pending: Pending,
    spent: legality_work::Rows<Mana>,
    remaining: [u128; 6],
    cursor: usize,
    supply: payment_symbols::Allocation,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SpendChoice {
    fn intervals(&self) -> Vec<(u32, u32)> {
        let lot = &self.request.groups[self.cursor / 6].lot;
        if !lot.quality.eligible(self.request.purpose) {
            return vec![(0, 0)];
        }
        let mut intervals = Vec::new();
        let mut add = |cost| {
            if let Some((lo, hi)) = self
                .supply
                .bounds(lot, self.cursor % 6, self.remaining, cost)
            {
                intervals.push((
                    u32::try_from(lo).capacity("concrete payment"),
                    u32::try_from(hi).capacity("concrete payment"),
                ));
            }
        };
        if self.request.costs.is_empty() {
            add(None);
        } else {
            for &cost in &self.request.costs {
                add(Some(cost));
            }
        }
        debug_assert!(!intervals.is_empty());
        intervals
    }

    fn commit(&mut self, amount: u32) {
        let position = self.cursor / 6;
        let color = self.cursor % 6;
        let lot = &self.request.groups[position].lot;
        if lot.quality.eligible(self.request.purpose) {
            let selected = u128::from(amount);
            self.request.costs.retain(|&cost| {
                self.supply
                    .bounds(lot, color, self.remaining, Some(cost))
                    .is_some_and(|(lo, hi)| (lo..=hi).contains(&selected))
            });
            self.supply.commit(lot, color, selected);
            self.remaining[color] -= selected;
        }
        self.spent[position][color] = amount;
        self.cursor += 1;
    }

    fn advance(&mut self) -> bool {
        while self.cursor < self.request.groups.len() * 6 {
            let ranges = self.intervals();
            let amount = ranges[0].0;
            if ranges.iter().any(|&r| r != (amount, amount)) {
                return true;
            }
            self.commit(amount);
        }
        false
    }

    fn bounds(&self) -> (u32, u32, Option<Vec<u32>>) {
        let mut ranges = self.intervals();
        linear::order(&mut ranges, |r| u128::from(r.0));
        let mut joined: Vec<(u32, u32)> = Vec::new();
        for (lower, upper) in ranges {
            if let Some((_, previous)) = joined.last_mut()
                && lower <= previous.saturating_add(1)
            {
                *previous = (*previous).max(upper);
            } else {
                joined.push((lower, upper));
            }
        }
        let minimum = joined[0].0;
        let maximum = joined.last().or_rollback("joined").1;
        // Materialize separated display ranges only for the public menu.
        // A single raw choice is checked directly against the intervals.
        let values =
            (joined.len() > 1).then(|| joined.into_iter().flat_map(|(a, b)| a..=b).collect());
        (minimum, maximum, values)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn add_lot(lots: &mut Vec<Lot>, quality: Quality, amounts: [u128; 6]) {
    if quality == Quality::ORDINARY || amounts == [0; 6] {
        return;
    }
    legality_work::charge(lots.len());
    legality_work::relation_reads(lots.len());
    if let Some(lot) = lots.iter_mut().find(|lot| lot.quality.same_rules(quality)) {
        merge_lot(lot, amounts);
    } else {
        lots.push(Lot { quality, amounts });
    }
}

fn merge_lot(lot: &mut Lot, amounts: [u128; 6]) {
    for (held, amount) in lot.amounts.iter_mut().zip(amounts) {
        *held = held
            .checked_add(amount)
            .capacity("mana lot representation exhausted");
    }
}

/// A single tap can trigger any number of different sources. Keep the
/// original lot order and append new producers in trigger order. Index the
/// pool once, including exact generations and the frozen production flags.
pub(super) fn add_bonus_lots(lots: &mut Vec<Lot>, bonus: &[(Quality, Mana)]) {
    match bonus {
        [] => return,
        [(quality, mana)] => return add_lot(lots, *quality, mana.map(u128::from)),
        _ => {}
    }
    let mut first = linear::IdIndex::default();
    legality_work::relation_reads(lots.len() + bonus.len());
    for (i, lot) in legality_work::rows(lots).iter().enumerate() {
        if let Some(key) = lot.quality.tap_bonus_key() {
            first.insert(key, i);
        }
    }
    for &(quality, mana) in legality_work::rows(bonus) {
        if mana == [0; 6] {
            continue;
        }
        let amounts = mana.map(u128::from);
        let key = quality
            .tap_bonus_key()
            .or_rollback("tap bonus captures an ordinary producer");
        if let Some(index) = first.insert(key, lots.len()) {
            merge_lot(&mut lots[index], amounts);
        } else {
            lots.push(Lot { quality, amounts });
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn available_snow(lots: &[Lot], purpose: Purpose) -> [u128; 6] {
    let mut total = [0; 6];
    for lot in lots
        .iter()
        .filter(|lot| lot.quality.snow_source && lot.quality.eligible(purpose))
    {
        for (total, amount) in total.iter_mut().zip(lot.amounts) {
            *total += amount;
        }
    }
    total
}
#[cfg(feature = "test-support")]
thread_local! {
    static POOL_READS: std::cell::Cell<usize> = const {std::cell::Cell::new(0)};
}
#[cfg(feature = "test-support")]
impl Game {
    /// Number of tagged rows passed through purpose restriction checks.
    pub fn take_mana_pool_reads() -> usize {
        POOL_READS.replace(0)
    }
}
/// Restrictions are separable by color once the purpose is fixed. Each ordinary
/// unit is the residual of the total pool after subtracting all explicit lots.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn available(pool: [u128; 6], lots: &[Lot], purpose: Purpose) -> [u128; 6] {
    #[cfg(feature = "test-support")]
    POOL_READS.set(POOL_READS.get() + lots.len());
    legality_work::charge(lots.len());
    if purpose.treasure_only() {
        let mut result = [0; 6];
        for lot in lots.iter().filter(|lot| lot.quality.eligible(purpose)) {
            for (amount, available) in result.iter_mut().zip(lot.amounts) {
                *amount += available;
            }
        }
        return result;
    }
    let mut result = pool;
    for lot in lots {
        if !lot.quality.eligible(purpose) {
            for (amount, excluded) in result.iter_mut().zip(lot.amounts) {
                *amount -= excluded;
            }
        }
    }
    result
}
/// Remaining feasible interval when the preceding lots are already fixed.
/// `ordinary` excludes every tagged lot, including ineligible lots.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn ordinary(pool: [u128; 6], lots: &[Lot]) -> [u128; 6] {
    legality_work::charge(lots.len());
    let mut result = pool;
    for lot in lots {
        for (amount, tagged) in result.iter_mut().zip(lot.amounts) {
            *amount -= tagged;
        }
    }
    result
}

fn payable_ordinary(pool: [u128; 6], lots: &[Lot], purpose: Purpose) -> [u128; 6] {
    if purpose.treasure_only() {
        [0; 6]
    } else {
        ordinary(pool, lots)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn capture_mana_copy_source_departure(&mut self, before: &ObjectView) {
        self.capture_mana_copy_source_departures(|object| {
            (object == before.reference).then_some(before)
        });
    }

    pub(super) fn capture_mana_copy_source_departures<'a>(
        &mut self,
        departing: impl Fn(ObjectRef) -> Option<&'a ObjectView>,
    ) {
        let Some(state) = &mut self.state.mana_lots else {
            return;
        };
        for lots in &mut state.pools {
            for lot in lots.iter_mut() {
                legality_work::source_departure_witness_rows(1);
                if let Some(source) = &mut lot.quality.copy_source
                    && let Some(before) = departing(source.object)
                {
                    source.facts = DamageFacts::from_view(before);
                    source.keywords = before.keywords;
                    source.tapped = before.tapped;
                }
            }
        }
    }
    pub(super) fn waiting_mana_copy_sources(&self) -> impl Iterator<Item = ObjectRef> + '_ {
        self.state
            .mana_lots
            .iter()
            .flat_map(|state| state.pools.iter())
            .flat_map(|pool| pool.iter())
            .filter(|lot| {
                lot.quality.spell_bonus.tracks_spell_copy()
                    && lot.amounts.iter().any(|&amount| amount > 0)
            })
            .filter_map(|lot| lot.quality.copy_source.map(|source| source.object))
            .chain(self.state.mana_lots.iter().flat_map(|state| {
                state
                    .inert_copy_sources
                    .iter()
                    .flat_map(|roots| roots.iter().copied())
            }))
    }
    pub(super) fn inert_mana_copy_source_views(&self) -> Vec<ObjectRef> {
        self.state
            .mana_lots
            .as_ref()
            .and_then(|state| state.inert_copy_sources.as_deref())
            .map_or_else(Vec::new, |roots| roots.to_vec())
    }
    pub(super) fn mana_lots(&self, actor: Player) -> &[Lot] {
        self.state.mana_lots.as_ref().map_or(&[], |state| {
            legality_work::rows(&state.pools[actor.index()])
        })
    }
    pub(super) fn available_mana(&self, actor: Player, purpose: Purpose) -> Mana {
        let pool = self.state.players[actor.index()].mana;
        if self.state.mana_lots.is_none() {
            return if purpose.treasure_only() {
                [0; 6]
            } else {
                pool
            };
        }
        let purpose = purpose.with_live_characteristics(self, actor);
        available(pool.map(u128::from), self.mana_lots(actor), purpose)
            .map(|amount| u32::try_from(amount).capacity("subset of concrete mana pool"))
    }
    pub(super) fn mana_quality(
        &self,
        production: ManaProduction,
        source: CardId,
    ) -> Option<Quality> {
        quality_from_world(self, production, source)
    }
    /// Mana from a departed source uses that exact object's last-known type,
    /// never an unrelated new incarnation occupying the same card slot.
    pub(super) fn item_mana_quality(&self, item: &SpellView, tag: ManaQuality) -> Option<Quality> {
        let source = item.source?;
        let mut quality = Quality::capture(self, source.id, tag)
            .with_definition(source.card)
            .with_words(item.words());
        quality.producer = Some(source.object);
        if self.object_ref(source.id) != source.object {
            quality.cave_source = source.facts.granted_subtypes.has(source.facts.card, "Cave");
            quality.treasure_source = source
                .facts
                .granted_subtypes
                .has(source.facts.card, "Treasure");
            quality.creature_source =
                source.facts.battlefield && source.facts.kinds & CREATURE_KIND != 0;
            quality.snow_source = source.facts.snow;
        }
        (quality != Quality::ORDINARY).then_some(quality)
    }
    // Capture before announcement costs can remove the producer or its choice.
    // The exact source reference identifies this announcement, not a live lookup.
    pub(super) fn announced_mana_recipe(
        &self,
        item: &SpellView,
        selected: Option<Mana>,
    ) -> Option<ManaProduction> {
        let StackKind::ActivatedAbility { ability } = item.kind else {
            return None;
        };
        let source = item.source?;
        if matches!(
            ability,
            Card::GRANTED_TAP_MANA | Card::GRANTED_SACRIFICE_MANA
        ) {
            if let Some(slot) = item.borrowed_slot {
                return inherited_activations::descriptor(self, source.object, slot)
                    .and_then(|ability| ability.mana);
            }
            let origin = item.attachment_trigger.as_ref()?;
            ability_world::CharacteristicWorld::granted_mana(self, source.id)
                .into_iter()
                .find(|grant| {
                    grant.source == origin.grantor
                        && grant.sacrifice == (ability == Card::GRANTED_SACRIFICE_MANA)
                        && selected.is_none_or(|selected| {
                            grant.production.accepts_at_start(self, source.id, selected)
                        })
                })
                .map(|grant| grant.production)
        } else {
            source.card.activation(ability).mana_production()
        }
    }
    pub(super) fn announced_mana_quality(
        &self,
        item: &SpellView,
        selected: Option<Mana>,
    ) -> Option<(ObjectRef, Quality)> {
        let source = item.source?;
        self.announced_mana_recipe(item, selected)
            .and_then(|recipe| self.mana_quality(recipe, source.id))
            .map(|quality| {
                (
                    source.object,
                    quality
                        .with_definition(source.card)
                        .with_words(item.words()),
                )
            })
    }
    pub(super) fn capture_announced_mana_quality(
        &mut self,
        item: &SpellView,
        production: Option<Mana>,
    ) {
        if let Some(quality) = self.announced_mana_quality(item, production) {
            self.state
                .mana_lots
                .get_or_insert_default()
                .announcement_quality = Some(quality);
        }
    }
    pub(super) fn mana_tap_bonuses(
        &self,
        actor: Player,
        card: CardId,
        source_may_depart: bool,
    ) -> ManaTapBonus {
        mana_tap_bonus::capture(self, actor, card, source_may_depart)
    }
    pub(super) fn produce_tap_mana_bonus(
        &mut self,
        actor: Player,
        bonus: &mana_tap_bonus::TapBonusOutput,
    ) {
        if bonus.total != [0; 6] {
            self.record_cast_mana_bonus(actor, bonus);
            self.add_mana(actor, bonus.total);
            self.add_tap_bonus_lots(actor, &bonus.lots);
        }
    }
    pub(super) fn add_tap_bonus_lots(&mut self, actor: Player, bonus: &[(Quality, Mana)]) {
        if !bonus.is_empty() {
            let state = self.state.mana_lots.get_or_insert_default();
            add_bonus_lots(&mut state.pools[actor.index()], bonus);
        }
    }
    pub(super) fn add_announced_mana(&mut self, item: &SpellView, mana: Mana) {
        let quality = self.state.mana_lots.as_mut().and_then(|state| {
            state.announcement_quality.take().map(|(source, quality)| {
                assert_eq!(Some(source), item.source.map(|identity| identity.object));
                quality
            })
        });
        self.add_mana_tap_event(
            item.controller,
            item.source.or_rollback("mana ability source").object,
            item.tap_mana_bonus(self),
            mana,
            quality,
        );
    }
    pub(super) fn add_quality_mana(&mut self, actor: Player, mana: Mana, quality: Option<Quality>) {
        self.record_cast_mana_production(actor, mana, quality);
        self.add_mana(actor, mana);
        if let Some(quality) = quality {
            self.add_produced_mana_lot(actor, mana, quality);
        }
    }
    /// A resolving controller makes one choice for all recipients. Fixed
    /// production can be credited immediately without opening a decision.
    pub(super) fn resolve_effect_mana(
        &mut self,
        item: &SpellView,
        players: PlayerSet,
        production: ManaProduction,
        tag: ManaQuality,
    ) -> bool {
        let quality = self.item_mana_quality(item, tag);
        let players = self.program_players(players, item);
        match production {
            ManaProduction::Combination { amount: 0, .. } => false,
            ManaProduction::Fixed(mana) => {
                for player in players {
                    self.add_quality_mana(player, mana, quality);
                }
                false
            }
            ManaProduction::Choice { .. }
            | ManaProduction::ColorAmounts(_)
            | ManaProduction::Combination { .. }
            | ManaProduction::DistinctColorPair { .. }
            | ManaProduction::Split(_) => {
                let mut recipients = [false; 2];
                for player in players {
                    recipients[player.index()] = true;
                }
                if !recipients.contains(&true) {
                    return false;
                }
                self.offer_effect_mana(item.controller, production, recipients, quality);
                true
            }
            _ => unreachable!("expected resolved mana production"),
        }
    }

    pub(super) fn offer_effect_mana(
        &mut self,
        player: Player,
        production: ManaProduction,
        recipients: [bool; 2],
        quality: Option<Quality>,
    ) {
        self.require_mana_split_capacity(player, production, recipients);
        self.state.pending = Pending::EffectMana {
            player,
            production,
            recipients,
        };
        if quality.is_some() {
            self.state.mana_lots.get_or_insert_default().effect_quality = quality;
        }
    }
    pub(super) fn add_produced_mana_lot(&mut self, actor: Player, mana: Mana, quality: Quality) {
        if quality != Quality::ORDINARY && mana != [0; 6] {
            let state = self.state.mana_lots.get_or_insert_default();
            add_lot(
                &mut state.pools[actor.index()],
                quality,
                mana.map(u128::from),
            );
        }
    }
    pub(super) fn retain_mana_color_until_cleanup(&mut self, player: Player, color: ChoiceColor) {
        self.state
            .mana_lots
            .get_or_insert_default()
            .retained_colors_until_cleanup[player.index()] |= 1 << color.index();
    }

    pub(super) fn expire_mana_color_retention(&mut self) {
        if let Some(state) = &mut self.state.mana_lots {
            state.retained_colors_until_cleanup = [0; 2];
        }
    }

    fn mana_expiry_rules(&self, keep_turn: bool) -> ([u8; 2], [u8; 2]) {
        let mut colors = [0; 2];
        let mut convert = [0; 2];
        if self
            .state
            .players
            .iter()
            .all(|player| player.mana == [0; 6])
        {
            return (colors, convert);
        }
        if keep_turn && let Some(state) = &self.state.mana_lots {
            colors = state.retained_colors_until_cleanup;
        }
        for &id in &self.state.static_sources {
            let source = &self.state.objects[id as usize];
            for fragment in source.card.static_fragments() {
                if matches!(
                    fragment,
                    StaticAbilityFragment::RetainManaColor(_)
                        | StaticAbilityFragment::ExpiringManaBecomesRed
                        | StaticAbilityFragment::ExpiringManaBecomesBlack
                        | StaticAbilityFragment::ExpiringManaBecomesColorless
                ) && self.active_rule_fragment(id, |candidate| std::ptr::eq(candidate, fragment))
                {
                    match *fragment {
                        StaticAbilityFragment::RetainManaColor(color) => {
                            colors[source.controller.index()] |=
                                1 << source.text_changes.color(color).index();
                        }
                        StaticAbilityFragment::ExpiringManaBecomesRed => {
                            convert[source.controller.index()] |=
                                1 << source.text_changes.color(ChoiceColor::Red).index();
                        }
                        StaticAbilityFragment::ExpiringManaBecomesBlack => {
                            convert[source.controller.index()] |=
                                1 << source.text_changes.color(ChoiceColor::Black).index();
                        }
                        StaticAbilityFragment::ExpiringManaBecomesColorless => {
                            convert[source.controller.index()] |= ManaProduction::COLORLESS_MASK;
                        }
                        _ => unreachable!("mana expiry fragment"),
                    }
                }
            }
        }
        (colors, convert)
    }

    fn has_expiring_mana(
        &self,
        player: Player,
        colors: u8,
        keep_combat: bool,
        keep_turn: bool,
    ) -> bool {
        let pool = &self.state.players[player.index()];
        let mut retained = [0u128; 6];
        if keep_combat {
            retained[ChoiceColor::Red.index()] = u128::from(pool.combat_red_mana);
        }
        if let Some(state) = &self.state.mana_lots {
            for lot in &state.pools[player.index()] {
                if mana_duration_survives(lot.quality.retention, keep_combat, keep_turn) {
                    for (remaining, amount) in retained.iter_mut().zip(lot.amounts) {
                        *remaining += amount;
                    }
                }
            }
        }
        pool.mana.iter().enumerate().any(|(index, &amount)| {
            colors & (1 << index) == 0 && u128::from(amount) > retained[index]
        })
    }

    pub(super) fn clear_step_mana(&mut self, keep_combat: bool, keep_turn: bool) {
        let (retained_colors, converters) = self.mana_expiry_rules(keep_turn);
        let mut conversion = [None; 2];
        // CR 101.4 and 616.1: choices for simultaneous events are made in APNAP
        // order. Retained mana is outside the event, so it needs no choice.
        for player in [self.state.active, self.state.active.other()] {
            let index = player.index();
            let mask = converters[index];
            conversion[index] = if mask == 0 {
                None
            } else if mask.is_power_of_two() {
                Some(mask.trailing_zeros() as usize)
            } else if self.has_expiring_mana(player, retained_colors[index], keep_combat, keep_turn)
            {
                Some(self.select_mana_expiry_replacement(player, mask))
            } else {
                None
            };
        }
        for actor in [Player::P0, Player::P1] {
            let index = actor.index();
            let colors = retained_colors[index];
            let convert = conversion[index];
            let mut ordinary = convert.map(|_| self.state.players[index].mana.map(u128::from));
            let mut keep = [0; 6];
            if let Some(state) = self.state.mana_lots.as_mut() {
                let mut lost_copy_sources = Vec::new();
                let mut expired_durations = Vec::new();
                state.pools[index].retain_mut(|lot| {
                    if let Some(ordinary) = &mut ordinary {
                        for (untagged, amount) in ordinary.iter_mut().zip(lot.amounts) {
                            *untagged -= amount;
                        }
                    }
                    if mana_duration_survives(lot.quality.retention, keep_combat, keep_turn) {
                        return true;
                    }
                    let lost_mana = expire_mana_amounts(&mut lot.amounts, colors, convert);
                    if lost_mana && let Some(source) = lot.quality.copy_source {
                        lost_copy_sources.push(source.object);
                    }
                    if lot.amounts != [0; 6] && lot.quality.retention != ManaRetention::Step {
                        // The lot survived its own turn or combat deadline.
                        expired_durations.push(Lot {
                            quality: Quality {
                                retention: ManaRetention::Step,
                                ..lot.quality
                            },
                            amounts: lot.amounts,
                        });
                        return false;
                    }
                    lot.amounts != [0; 6]
                });
                for lot in expired_durations {
                    add_lot(&mut state.pools[actor.index()], lot.quality, lot.amounts);
                }
                state.retain_inert_copy_sources(lost_copy_sources);
                for lot in &state.pools[index] {
                    for (total, amount) in keep.iter_mut().zip(lot.amounts) {
                        *total += amount;
                    }
                }
            }
            let player = &mut self.state.players[actor.index()];
            player.combat_red_mana = if keep_combat {
                player.combat_red_mana
            } else {
                0
            };
            // Legacy firebending remains implicit until it is migrated to lots.
            let red = ChoiceColor::Red.index();
            keep[red] += u128::from(player.combat_red_mana);
            if let Some(mut ordinary) = ordinary {
                ordinary[red] -= u128::from(player.combat_red_mana);
                expire_mana_amounts(&mut ordinary, colors, convert);
                for (kept, amount) in keep.iter_mut().zip(ordinary) {
                    *kept += amount;
                }
            } else if colors != 0 {
                for (color, amount) in keep.iter_mut().enumerate() {
                    if colors & (1 << color) != 0 {
                        // The pool already includes tagged mana and the combat
                        // subset. Keep its total exactly once for this color.
                        *amount = u128::from(player.mana[color]);
                    }
                }
            }
            player.mana =
                keep.map(|amount| u32::try_from(amount).capacity("mana representation exhausted"));
        }
        if self.state.mana_lots.as_ref().is_some_and(|state| {
            state.pools.iter().all(|pool| pool.is_empty())
                && state.retained_colors_until_cleanup == [0; 2]
                && state.inert_copy_sources.is_none()
                && state.choice.is_none()
                && state.tap_bonus.is_none()
                && state.tap_production.is_none()
                && state.effect_quality.is_none()
                && state.announcement_quality.is_none()
                && state.replay.is_none()
                && state.trace.is_none()
        }) {
            self.state.mana_lots = None;
        }
    }
}

fn mana_duration_survives(retention: ManaRetention, keep_combat: bool, keep_turn: bool) -> bool {
    (retention == ManaRetention::Turn && keep_turn)
        || (retention == ManaRetention::Combat && keep_combat)
}

fn expire_mana_amounts(
    amounts: &mut [u128; 6],
    retained_colors: u8,
    conversion: Option<usize>,
) -> bool {
    let mut expiring = 0;
    for (color, amount) in amounts.iter_mut().enumerate() {
        if retained_colors & (1 << color) == 0 {
            expiring += std::mem::take(amount);
        }
    }
    if let Some(output) = conversion {
        amounts[output] += expiring;
    }
    expiring != 0 && conversion.is_none()
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn mana_lot_spend_range(&self) -> Option<ManaLotSpendRange> {
        self.check_work(|| self.read_mana_lot_spend_range())
            .flatten()
    }
    fn read_mana_lot_spend_range(&self) -> Option<ManaLotSpendRange> {
        if !matches!(self.state.pending, Pending::ManaLotSpend { .. }) {
            return None;
        }
        let choice = self.state.mana_lots.as_ref()?.choice.as_ref()?;
        let position = choice.cursor / 6;
        let lot = choice.request.groups[position].first;
        let color = choice.cursor % 6;
        let (minimum, maximum, values) = choice.bounds();
        Some(ManaLotSpendRange {
            action: choice.action.clone(),
            lot,
            color,
            minimum,
            maximum,
            values,
        })
    }
    /// Plan concrete debits once for the bounded-quality classes of this payment.
    /// Entries use the same original lot indices as ChooseManaLotSpend's ranges.
    pub(super) fn auto_tap_lot_debits(&self, treasure: std::cmp::Ordering) -> Vec<Mana> {
        let Some(choice) = self
            .state
            .mana_lots
            .as_ref()
            .and_then(|s| s.choice.as_ref())
        else {
            return Vec::new();
        };
        let request = &choice.request;
        let qualifying_spell = request
            .lots
            .iter()
            .any(|lot| lot.quality.grants_multicolored_entry_counter())
            && request.purpose.qualifying_for_paid_entry_counter(self);
        let rank = |q: Quality| {
            let desired_producer = match treasure {
                std::cmp::Ordering::Equal => false,
                std::cmp::Ordering::Greater => q.treasure_source,
                std::cmp::Ordering::Less => !q.treasure_source,
            };
            let bonus = q.grants_haste(request.purpose)
                || q.grants_riot(request.purpose)
                || (qualifying_spell && q.grants_multicolored_entry_counter())
                || matches!(request.purpose, Purpose::Spell(_))
                    && q.spell_bonus == ManaSpellBonusView::Uncounterable
                || q.spell_bonus.copies_paid_spell(request.purpose);
            let expiry = match q.retention {
                ManaRetention::Step => 2,
                ManaRetention::Combat => 1,
                ManaRetention::Turn => 0,
            };
            usize::from(desired_producer) * 12
                + usize::from(bonus) * 6
                + expiry * 2
                + usize::from(q.restriction != ManaRestrictionView::Unrestricted)
        };
        let mut classes: [Vec<&SpendingLot>; 24] = std::array::from_fn(|_| Vec::new());
        for group in &request.groups {
            if group.lot.quality.eligible(request.purpose) {
                classes[rank(group.lot.quality)].push(group);
            }
        }
        let mut remaining = request.payment.map(u128::from);
        let mut debit = legality_work::table([0; 6], request.lots.len());
        for (priority, groups) in classes.iter().enumerate().rev() {
            if priority == rank(Quality::ORDINARY) {
                for (left, amount) in remaining.iter_mut().zip(request.fungible) {
                    *left = left.saturating_sub(amount);
                }
            }
            for group in groups {
                for (color, left) in remaining.iter_mut().enumerate() {
                    let amount = (*left).min(group.lot.amounts[color]);
                    debit[group.first][color] = amount as u32;
                    *left -= amount;
                }
            }
        }
        debit
    }

    fn has_source_mana_trigger(card: Card, granted: bool) -> bool {
        card.triggers().iter().any(|ability| {
            ability.condition.is_granted() == granted
                && matches!(
                    ability.condition.event(),
                    TriggerCondition::SpellCastUsingSourceMana(_)
                )
        })
    }

    fn observes_own_source_mana(&self, id: CardId) -> bool {
        self.has_trigger(id, |ability| {
            !ability.condition.is_granted()
                && matches!(
                    ability.condition.event(),
                    TriggerCondition::SpellCastUsingSourceMana(_)
                )
        })
    }

    fn observes_mana_producer(&self, producer: ObjectRef, copyable_trigger: bool) -> bool {
        if !self.on_battlefield(producer.card) || self.object_ref(producer.card) != producer {
            return false;
        }
        // Copy effects can put a public source-mana trigger on another
        // permanent without changing its identity as a mana producer.
        if copyable_trigger {
            return true;
        }
        if !self.is_face_down(producer)
            && (self.observes_own_source_mana(producer.card)
                || self
                    .physical_copy_faces(producer)
                    .turned()
                    .is_some_and(|(_, other)| Self::has_source_mana_trigger(other, false)))
        {
            return true;
        }
        self.state.cast_sources.iter().any(|&id| {
            Self::has_source_mana_trigger(self.state.objects[id as usize].card, true)
                && self.attachment_recipient(id) == Some(producer)
        })
    }

    pub(super) fn cave_payment_requires_announcement(&self, actor: Player, spell: Card) -> bool {
        self.mana_lots(actor)
            .iter()
            .any(|lot| lot.quality.cave_source)
            && cast_symbol_quantities::uses_cave_mana(spell)
    }

    /// The origin is always stored. Distinguish otherwise equivalent lots at
    /// payment only if a public cast observer can use the distinction.
    fn distinguishes_creature_mana(&self, lots: &[Lot]) -> bool {
        lots.iter().any(|lot| lot.quality.creature_source)
            && (self.state.cast_sources.iter().any(|&id| {
                self.state.objects[id as usize].zone != Zone::PhasedOut
                    && self.has_trigger(id, |ability| {
                        ability.condition.creature_mana_spent_minimum().is_some()
                    })
            }) || self.state.temporary_abilities.as_ref().is_some_and(|rows| {
                rows.iter().any(|grant| {
                    (grant.permanent || grant.expires_turn == self.state.turn)
                        && self.on_battlefield(grant.recipient.card)
                        && self.object_ref(grant.recipient.card) == grant.recipient
                        && grant.granting_card.triggers()[usize::from(grant.ability)]
                            .condition
                            .creature_mana_spent_minimum()
                            .is_some()
                })
            }))
    }

    fn spending_lots(
        &self,
        lots: &[Lot],
        distinguish_creature_mana: bool,
    ) -> (Vec<SpendingLot>, Vec<Option<usize>>) {
        let copyable_trigger = !lots.is_empty()
            && (self.state.cast_sources.iter().any(|&id| {
                !self.is_face_down(self.object_ref(id)) && self.observes_own_source_mana(id)
            }) || self.state.objects.iter().enumerate().any(|(id, object)| {
                if object.zone != Zone::Battlefield {
                    return false;
                }
                let source = self.object_ref(id as CardId);
                !self.is_face_down(source)
                    && self
                        .physical_copy_faces(source)
                        .turned()
                        .is_some_and(|(_, face)| Self::has_source_mana_trigger(face, false))
            }));
        group_lots(lots, distinguish_creature_mana, |source| {
            self.observes_mana_producer(source, copyable_trigger)
        })
    }

    #[cfg(feature = "test-support")]
    /// Project only differences that can change a later funding action.
    pub(super) fn funding_lot_key(&self, lots: &[Lot]) -> Vec<Lot> {
        group_lots(lots, self.distinguishes_creature_mana(lots), |_| false)
            .0
            .into_iter()
            .map(|group| group.lot)
            .collect()
    }

    pub(super) fn mana_lot_views(&self) -> Vec<ManaLotView> {
        let Some(state) = &self.state.mana_lots else {
            return Vec::new();
        };
        let mut views = Vec::new();
        for player in [Player::P0, Player::P1] {
            let lots = &state.pools[player.index()];
            let current = state
                .choice
                .as_ref()
                .filter(|choice| choice.request.actor == player);
            let ordinary;
            let groups = if let Some(choice) = current {
                &choice.request.groups
            } else {
                ordinary = self
                    .spending_lots(lots, self.distinguishes_creature_mana(lots))
                    .0;
                &ordinary
            };
            views.extend(groups.iter().map(|group| {
                let quality = group.lot.quality;
                ManaLotView {
                    lot: group.first,
                    player,
                    restriction: quality.restriction,
                    spell_bonus: quality.spell_bonus,
                    retention: quality.retention,
                    copy_source: quality.copy_source,
                    producer: quality.producer.or_else(|| {
                        (group.count == 1 && quality.cave_source)
                            .then(|| lots[group.first].quality.producer)
                            .flatten()
                    }),
                    cave_source: quality.cave_source,
                    treasure_source: quality.treasure_source,
                    creature_source: quality.creature_source,
                    snow_source: quality.snow_source,
                    amounts: group
                        .lot
                        .amounts
                        .map(|n| u32::try_from(n).capacity("concrete lot bound")),
                }
            }));
        }
        views
    }
    pub(super) fn defer_mana_allocation(
        &mut self,
        actor: Player,
        action: Action,
        checkpoint: &State,
        revision: u64,
    ) {
        let request = self
            .state
            .mana_lots
            .as_mut()
            .and_then(|state| state.trace.take());
        let Some(request) = request else {
            self.compact_mana_lots();
            return;
        };
        let mut choice = SpendChoice {
            supply: request.distribution(),
            spent: legality_work::table([0; 6], request.groups.len()).into(),
            remaining: request.payment.map(u128::from),
            cursor: 0,
            action,
            pending: checkpoint.pending.clone(),
            request,
        };
        if !choice.advance() {
            self.compact_mana_lots();
            return;
        }
        // Discard the tentative pure-state transaction using apply's original
        // checkpoint. RNG, costs, trigger queues and revisions all roll back.
        self.state = checkpoint.clone();
        self.state.mana_lots.get_or_insert_default().choice = Some(Box::new(choice));
        self.state.pending = Pending::ManaLotSpend { player: actor };
        self.revision = revision.checked_add(1).capacity("revision exhausted");
    }
    pub(super) fn apply_mana_lot_choice(
        &mut self,
        actor: Player,
        action: Action,
        before: &mut dyn FnMut(&Game, &Action),
    ) -> Result<(), Error> {
        if action == Action::Concede {
            before(self, &action);
            self.state
                .mana_lots
                .as_mut()
                .ok_or(Error::InvalidState("mana lots"))?
                .choice = None;
            return self.apply_transaction(actor, action);
        }
        if self.semantic_actor() != Some(actor) {
            return Err(Error::WrongActor);
        }
        let Action::ChooseManaLotSpend { amount } = action else {
            return Err(Error::IllegalAction);
        };
        let choice = self
            .state
            .mana_lots
            .as_ref()
            .and_then(|s| s.choice.as_ref())
            .ok_or(Error::IllegalAction)?;
        if !choice
            .intervals()
            .iter()
            .any(|&(lo, hi)| (lo..=hi).contains(&amount))
        {
            return Err(Error::IllegalAction);
        }
        before(self, &action);
        let lots = self
            .state
            .mana_lots
            .as_mut()
            .ok_or(Error::InvalidState("mana lots"))?;
        let mut choice = lots
            .choice
            .take()
            .ok_or(Error::InvalidState("mana lot choice"))?;
        choice.commit(amount);
        if choice.advance() {
            lots.choice = Some(choice);
            self.revision = self.revision.checked_add(1).capacity("revision exhausted");
            return Ok(());
        }
        self.state.pending = choice.pending;
        if !choice.request.costs.is_empty() {
            lots.prepared = Some(choice.request.costs.clone());
        }
        lots.replay = Some(
            choice
                .request
                .concrete_allocation(&choice.spent, choice.remaining)
                .into(),
        );
        self.apply_transaction(actor, choice.action)
    }
    pub(super) fn purpose_for_item(&self, item: &SpellView) -> Purpose {
        let Some(identity) = item.source else {
            return Purpose::Other;
        };
        if item.kind == StackKind::Spell && !item.is_copy {
            let mut source = Source::printed(identity.card);
            source.kinds = self.spell_face_kinds(identity.object, identity.card);
            source.colorless = identity.facts.colors == 0;
            source.legendary = self.spell_face_legendary(identity.object, identity.card);
            source.mana_value = item.mana_value();
            source.kicked = item.cast.is_some_and(|cast| cast.kicker_count() != 0);
            source.dashed = item
                .cast
                .is_some_and(|cast| cast.method == CastMethod::Dash);
            source.subtypes = identity.facts.granted_subtypes;
            source.foreign_stash = item.cast.is_some_and(|c| c.stash_origin);
            if let Some(cast) = item.cast {
                let own = self.state.objects[identity.id as usize].owner == cast.caster;
                source.cast_from_hand = own && cast.origin == Zone::Hand;
                source.cast_from_exile = cast.origin == Zone::Exile;
                source.opposing_ice_exile = cast.opposing_ice_exile;
                source.cast_from_own_graveyard = own && cast.origin == Zone::Graveyard;
                source.disturbed = cast.method == CastMethod::Disturb;
            }
            source.spend_any_mana = item.cast.is_some_and(|c| c.spend_any_mana);
            source.spend_any_color = item.cast.is_some_and(|c| c.spend_any_color);
            source.treasure_mana_only = item.cast.is_some_and(|c| c.treasure_mana_only);
            source.color_payment_source = item.cast.and_then(|c| c.color_payment_source);
            source.linked_mana_source =
                self.threshold_linked_source(item.source.or_rollback("object-backed packet").id);
            Purpose::Spell(source)
        } else if let StackKind::ActivatedAbility { ability } = item.kind {
            let source = if self
                .state
                .objects
                .get(identity.object.card as usize)
                .is_some_and(|o| {
                    o.zone != Zone::Outside
                        && self.object_ref(identity.object.card) == identity.object
                }) {
                Source::in_world(self, identity.object.card)
            } else {
                identity.facts.into()
            };
            Purpose::Activation(
                source
                    .with_activation(identity.card.activation(ability))
                    .with_activation_slot(item.borrowed_slot),
            )
        } else {
            // Costs of triggered abilities (including ward) are not activations.
            Purpose::Other
        }
    }
    pub(super) fn spell_mana_purpose_for_card(
        &self,
        actor: Player,
        card: CardId,
        definition: Card,
    ) -> Purpose {
        let mut source = Source::printed(definition);
        let object = self.object_ref(card);
        source.kinds = self.spell_face_kinds(object, definition);
        source.legendary = self.spell_face_legendary(object, definition);
        if let Some(a) = self.state.announcing.as_ref().filter(|a| {
            a.item.kind == StackKind::Spell
                && a.item
                    .source
                    .is_some_and(|s| s.id == card && s.card == definition)
        }) {
            source.mana_value = a.item.mana_value();
            source.kicked = a.item.cast.is_some_and(|cast| cast.kicker_count() != 0);
            source.dashed = a
                .item
                .cast
                .is_some_and(|cast| cast.method == CastMethod::Dash);
            source.treasure_mana_only = a.item.cast.is_some_and(|cast| cast.treasure_mana_only);
            source.subtypes = a
                .item
                .source
                .or_rollback("spell announcement")
                .facts
                .granted_subtypes;
        }
        let cast = self
            .state
            .announcing
            .as_ref()
            .filter(|a| a.item.source.is_some_and(|source| source.id == card))
            .and_then(|a| a.item.cast);
        let object = &self.state.objects[card as usize];
        let origin = cast.map_or(object.zone, |cast| cast.origin);
        source.library_departure = (object.zone == Zone::Library).then_some(card);
        source.cast_from_hand = object.owner == actor && origin == Zone::Hand;
        source.cast_from_exile = origin == Zone::Exile;
        source.opposing_ice_exile = cast.map_or_else(
            || self.opposing_ice_exile(actor, card),
            |cast| cast.opposing_ice_exile,
        );
        source.cast_from_own_graveyard = object.owner == actor && origin == Zone::Graveyard;
        source.disturbed = cast.is_some_and(|cast| cast.method == CastMethod::Disturb);
        let independent_exile_announcement = self.state.announcing.as_ref().is_some_and(|a| {
            a.item.source.is_some_and(|source| source.id == card)
                && a.item.cast.is_some_and(|cast| {
                    matches!(cast.method, CastMethod::Airbend | CastMethod::Foretell)
                })
        });
        source.spend_any_mana = (!independent_exile_announcement
            && self.exile_cast_modifiers(actor, card).any_type)
            || self.resolution_offer_spends_any_mana(actor, card)
            || self.state.announcing.as_ref().is_some_and(|a| {
                a.item
                    .source
                    .or_rollback("cost announcement has object source")
                    .id
                    == card
                    && a.item.cast.is_some_and(|c| c.spend_any_mana)
            });
        source.spend_any_color = self.exile_cast_modifiers(actor, card).any_color
            || (self.state.resolving.is_none()
                && cast_origins::foreign_library_top(self, actor, card))
            || self.state.announcing.as_ref().is_some_and(|a| {
                a.item.source.is_some_and(|source| source.id == card)
                    && a.item.cast.is_some_and(|cast| cast.spend_any_color)
            });
        source.color_payment_source = self
            .state
            .announcing
            .as_ref()
            .filter(|a| a.item.source.is_some_and(|source| source.id == card))
            .and_then(|a| a.item.cast.and_then(|cast| cast.color_payment_source));
        source.linked_mana_source = self.threshold_linked_source(card);
        source.foreign_stash = self.foreign_stash(actor, card)
            || self.state.announcing.as_ref().is_some_and(|a| {
                a.item
                    .source
                    .or_rollback("cost announcement has object source")
                    .id
                    == card
                    && a.item.cast.is_some_and(|c| c.stash_origin)
            });
        if let Some(terms) = self.linked_paid_resolution_terms(actor, card) {
            // Funding for this offer uses its own terms, even when another
            // effect gives the same exiled card a different play permission.
            source.spend_any_mana = terms.spend_any_mana;
            source.foreign_stash = false;
        }
        Purpose::Spell(source)
    }
    pub(super) fn spend_mana_for(
        &mut self,
        actor: Player,
        payment: Mana,
        purpose: Purpose,
    ) -> SpendOutcome {
        if payment == [0; 6] {
            return SpendOutcome::default();
        }
        if self.mana_lots(actor).is_empty() {
            assert!(!purpose.treasure_only(), "validated Treasure payment");
            self.spend_ordinary_mana(actor, payment);
            if matches!(purpose, Purpose::Spell(_)) {
                self.record_expend(actor, payment);
            }
            return SpendOutcome::default();
        }
        let pool = self.state.players[actor.index()].mana.map(u128::from);
        let state = self.state.mana_lots.as_mut().or_rollback("mana lots");
        let costs = state.prepared.take();
        let lots = state.pools[actor.index()].clone();
        let purpose = purpose.with_live_characteristics(self, actor);
        let purpose = costs.as_ref().map_or(purpose, |prices| {
            purpose.with_colorless_cost(prices.iter().any(|cost| cost.contains_colorless()))
        });
        let qualifying_spell = lots
            .iter()
            .any(|lot| lot.quality.grants_multicolored_entry_counter())
            && purpose.qualifying_for_paid_entry_counter(self);
        let ordinary = payable_ordinary(pool, &lots, purpose);
        let available = available(pool, &lots, purpose);
        assert!(
            payment
                .iter()
                .enumerate()
                .all(|(i, n)| u128::from(*n) <= available[i]),
            "validated mana purpose"
        );
        let replay = self
            .state
            .mana_lots
            .as_mut()
            .or_rollback("mana lots")
            .replay
            .take();
        let selected = if let Some(selected) = replay {
            selected
        } else {
            // A payment may leave Cave mana available for a later cast.
            let distinguish_creature_mana = self.distinguishes_creature_mana(&lots);
            let (groups, group_by_lot) = self.spending_lots(&lots, distinguish_creature_mana);
            let mut fungible = ordinary;
            for (lot, group) in lots.iter().zip(&group_by_lot) {
                if group.is_none() && lot.quality.eligible(purpose) {
                    for (amount, available) in fungible.iter_mut().zip(lot.amounts) {
                        *amount += available;
                    }
                }
            }
            let state = self.state.mana_lots.as_mut().or_rollback("mana lots");
            assert!(state.trace.is_none(), "one committed payment per action");
            let request = SpendRequest {
                costs: costs.unwrap_or_default(),
                actor,
                purpose,
                payment,
                lots: lots.clone(),
                ordinary,
                groups: groups.into(),
                group_by_lot: group_by_lot.into(),
                fungible,
            };
            let selected = request.default_allocation();
            if !request.groups.is_empty() {
                state.trace = Some(request);
            }
            selected.into()
        };
        self.record_cast_mana_spent_lots(&lots, &selected);
        let mut outcome = SpendOutcome::default();
        let state = self.state.mana_lots.as_mut().or_rollback("mana lots");
        let mut ordinary_payment = payment;
        let mut inert_copy_sources = Vec::new();
        // Attribute all lots from one producer to its first payment row.
        // Cave status can differ between two taps of that same object.
        let mut by_producer = linear::IdIndex::default();
        for ((lot, original), allocation) in state.pools[actor.index()]
            .iter_mut()
            .zip(&lots)
            .zip(selected)
        {
            if allocation != [0; 6]
                && matches!(purpose, Purpose::Spell(_))
                && let Some(source) = original.quality.producer
            {
                let amount = allocation.into_iter().map(u64::from).sum();
                let provenance = outcome.provenance.get_or_insert_with(Default::default);
                if original.quality.creature_source {
                    provenance.creature_mana_spent = provenance
                        .creature_mana_spent
                        .checked_add(amount)
                        .capacity("creature mana payment exhausted");
                }
                if original.quality.snow_source {
                    provenance.snow_mana_spent = provenance
                        .snow_mana_spent
                        .checked_add(amount)
                        .capacity("snow mana payment exhausted");
                    for (color, mana) in allocation.into_iter().enumerate() {
                        if mana != 0 {
                            provenance.snow_colors |= 1 << color;
                        }
                    }
                }
                let sources = &mut provenance.sources;
                let key = (linear::identity(Some(source)) << 1)
                    | u128::from(original.quality.cave_source);
                legality_work::relation_reads(1);
                if let Some(index) = by_producer.insert(key, sources.len()) {
                    let payment = &mut sources[index];
                    payment.amount = payment
                        .amount
                        .checked_add(amount)
                        .capacity("mana source payment exhausted");
                } else {
                    sources.push(ManaSourcePayment {
                        source,
                        amount,
                        cave: original.quality.cave_source,
                    });
                }
            }
            if original.quality.treasure_source {
                let units = allocation.into_iter().map(u64::from).sum::<u64>();
                outcome.treasure_units += units;
            }
            if allocation != [0; 6]
                && original.quality.spell_bonus == ManaSpellBonusView::Uncounterable
                && matches!(purpose, Purpose::Spell(_))
            {
                outcome.uncounterable = true;
            }
            if allocation != [0; 6] && original.quality.grants_haste(purpose) {
                outcome.haste = true
            }
            if allocation != [0; 6]
                && qualifying_spell
                && original.quality.grants_multicolored_entry_counter()
            {
                let count = allocation.into_iter().map(u64::from).sum::<u64>();
                outcome.plus_one_entry_counters = outcome
                    .plus_one_entry_counters
                    .checked_add(count)
                    .capacity("paid entry counter count exhausted");
            }
            if allocation != [0; 6] && original.quality.grants_riot(purpose) {
                let count = allocation.into_iter().map(u64::from).sum::<u64>();
                outcome.riot_instances = outcome
                    .riot_instances
                    .checked_add(count)
                    .capacity("paid Riot ability instance count exhausted");
            }
            if allocation != [0; 6] && original.quality.spell_bonus.tracks_spell_copy() {
                let source = original
                    .quality
                    .copy_source
                    .or_rollback("copy mana attribution");
                if original.quality.spell_bonus.copies_paid_spell(purpose) {
                    let amount = allocation.into_iter().map(u64::from).sum();
                    outcome
                        .copies
                        .get_or_insert_with(Default::default)
                        .push((source, amount));
                } else {
                    // No qualifying event occurred. This DTA has become inert,
                    // but603.7a/b provides no implicit end to its lifetime.
                    inert_copy_sources.push(source.object);
                }
            }
            for color in 0..6 {
                lot.amounts[color] -= u128::from(allocation[color]);
                ordinary_payment[color] -= allocation[color];
            }
        }
        state.retain_inert_copy_sources(inert_copy_sources);
        state.pools[actor.index()].retain(|lot| lot.amounts != [0; 6]);
        // The legacy retained-red subset is contained in the ordinary residual.
        let player = &mut self.state.players[actor.index()];
        let ordinary_red =
            u32::try_from(ordinary[3]).capacity("concrete ordinary bound") - player.combat_red_mana;
        player.combat_red_mana -= ordinary_payment[3].saturating_sub(ordinary_red);
        for (held, paid) in player.mana.iter_mut().zip(payment) {
            *held -= paid
        }
        if matches!(purpose, Purpose::Spell(_)) {
            self.record_expend(actor, payment);
        }
        outcome
    }
}

/// Reuse the eligibility proof for all color splits of the same payment.
/// Kept on the stack of one immutable visit, never across a mutation.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) struct PaymentPool {
    actor: Player,
    purpose: Purpose,
    available: Mana,
    supply: Option<payment_symbols::Supply>,
    colorless_cost: Option<Box<payment_symbols::Supply>>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// Concrete color payments still use the established public actions. Their
    /// eligibility depends on what is being paid for, including raw shortcuts.
    pub(super) fn mana_action_payable(
        &self,
        action: &Action,
        last: &mut Option<PaymentPool>,
    ) -> bool {
        let Some(actor) = self.semantic_actor() else {
            return false;
        };
        let (payment, purpose) = match self.action_payment(actor, action) {
            Ok(Some(data)) => data,
            Ok(None) => return true,
            Err(_) => return false,
        };
        if payment == [0; 6] {
            return true;
        }
        let purpose = purpose.with_colorless_cost(false);
        let cache = match last {
            Some(cache) if cache.actor == actor && cache.purpose == purpose => cache,
            _ => {
                let purpose_live = purpose.with_live_characteristics(self, actor);
                let lots = self.mana_lots(actor);
                let available = available(
                    self.state.players[actor.index()].mana.map(u128::from),
                    lots,
                    purpose_live,
                );
                let (supply, colorless_cost) = if payment_symbols::checks_colorless_cost(lots) {
                    // Direct actions can represent multiple prices. Reuse both
                    // pools across all splits of this immutable payment.
                    let with_symbol = purpose_live.with_colorless_cost(true);
                    (
                        Some(payment_symbols::Supply::for_purpose(
                            available,
                            lots,
                            purpose_live,
                        )),
                        Some(Box::new(self.symbol_supply(actor, with_symbol))),
                    )
                } else {
                    (
                        payment_symbols::Supply::eligible(available, lots, purpose_live),
                        None,
                    )
                };
                last.insert(PaymentPool {
                    actor,
                    purpose,
                    available: available
                        .map(|n| u32::try_from(n).capacity("subset of concrete mana pool")),
                    supply,
                    colorless_cost,
                })
            }
        };
        (cache.colorless_cost.is_some()
            || payment
                .iter()
                .zip(cache.available)
                .all(|(paid, held)| *paid <= held))
            && self.payment_symbols_allow(
                actor,
                action,
                purpose,
                payment,
                cache.supply.as_ref(),
                cache.colorless_cost.as_deref(),
            )
    }

    pub(super) fn action_payment(
        &self,
        actor: Player,
        action: &Action,
    ) -> Result<Option<(Mana, Purpose)>, Error> {
        let (payment, purpose) = match action {
            Action::Cast { card, payment, .. } | Action::BeginCast { card, payment } => (
                *payment,
                self.spell_mana_purpose_for_card(actor, *card, self.effective_spell_card(*card)),
            ),
            Action::Activate {
                card,
                ability,
                payment,
                ..
            }
            | Action::BeginActivate {
                card,
                ability,
                payment,
                ..
            } => {
                (
                    *payment,
                    Purpose::Activation(Source::in_world(self, *card).with_activation(
                        self.state.objects[*card as usize].card.activation(*ability),
                    )),
                )
            }
            Action::ActivateMana { card, payment, .. }
            | Action::ActivateBorrowedMana { card, payment, .. }
            | Action::ActivateGraveyardBorrowedMana { card, payment, .. } => {
                (*payment, Purpose::Activation(Source::in_world(self, *card)))
            }
            Action::ActivateInheritedMana {
                source,
                slot,
                payment,
                ..
            } => {
                let Some(ability) = inherited_activations::descriptor(self, *source, *slot) else {
                    return Err(Error::IllegalAction);
                };
                (
                    *payment,
                    Purpose::Activation(
                        Source::in_world(self, source.card)
                            .with_activation(ability.rules())
                            .with_activation_slot(Some(*slot)),
                    ),
                )
            }
            Action::PayCosts { payment } => {
                let Some(a) = &self.state.announcing else {
                    return Err(Error::IllegalAction);
                };
                (*payment, self.purpose_for_item(&a.item))
            }
            Action::PayRoomUnlock { payment } => (*payment, Purpose::UnlockDoor),
            Action::PayFaceUp { payment } => (
                *payment,
                self.guided_payment_mana_purpose(&self.state.pending),
            ),
            Action::PayForetell { payment } => (*payment, Purpose::Foretell),
            Action::PayPlot { payment }
            | Action::PaySuspend { payment }
            | Action::PayCompanion { payment }
            | Action::PayResolutionMana { payment }
            | Action::PayAttackCost { payment }
            | Action::PayBlockCost { payment } => (*payment, Purpose::Other),
            _ => return Ok(None),
        };
        Ok(Some((payment, purpose)))
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn group_lots(
    lots: &[Lot],
    distinguish_creature_mana: bool,
    mut keep_producer: impl FnMut(ObjectRef) -> bool,
) -> (Vec<SpendingLot>, Vec<Option<usize>>) {
    // Only object incarnations and numeric thresholds have an open
    // domain. Group them by stable radix passes before comparing the
    // remaining (fixed catalogue) flags. Restore first-seen menu order.
    let keys: Vec<_> = lots
        .iter()
        .map(|lot| Quality {
            producer: lot.quality.producer.filter(|&source| keep_producer(source)),
            creature_source: distinguish_creature_mana && lot.quality.creature_source,
            ..lot.quality
        })
        .collect();
    let numeric = |q: Quality| match q.restriction {
        ManaRestrictionView::SpellManaValueAtLeast(n)
        | ManaRestrictionView::SpellManaValueAtLeastOrX(n)
        | ManaRestrictionView::CreatureSpellManaValueAtLeastOrX(n) => n,
        _ => 0,
    };
    let identity = |q: Quality| (q.producer, q.copy_source.map(|s| s.object), numeric(q));
    let mut order: Vec<_> = (0..keys.len()).collect();
    linear::order(&mut order, |&i| u128::from(numeric(keys[i])));
    linear::order(&mut order, |&i| linear::identity(keys[i].producer));
    linear::order(&mut order, |&i| {
        linear::identity(keys[i].copy_source.map(|s| s.object))
    });
    let mut groups: Vec<SpendingLot> = Vec::new();
    let mut first = legality_work::table(None, lots.len());
    let mut start = 0;
    let mut last = None;
    for index in order {
        let key = keys[index];
        if key == Quality::ORDINARY {
            continue;
        }
        let id = identity(key);
        if last != Some(id) {
            start = groups.len();
            last = Some(id);
        }
        let lot = &lots[index];
        if let Some(group) = groups[start..]
            .iter_mut()
            .find(|g| g.lot.quality.same_rules(key))
        {
            group.count += 1;
            for (total, amount) in group.lot.amounts.iter_mut().zip(lot.amounts) {
                *total += amount;
            }
            first[index] = Some(group.first);
        } else {
            first[index] = Some(index);
            groups.push(SpendingLot {
                first: index,
                count: 1,
                lot: Lot {
                    quality: key,
                    amounts: lot.amounts,
                },
            });
        }
    }
    linear::order(&mut groups, |g| g.first as u128);
    let mut positions = legality_work::table(0, lots.len());
    for (i, g) in groups.iter().enumerate() {
        positions[g.first] = i;
    }
    (
        groups,
        first.into_iter().map(|r| r.map(|i| positions[i])).collect(),
    )
}

/// Assign the payment of each group to real producer rows in stable order.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn lift_spending_allocation(
    lots: &[Lot],
    groups: &[Option<usize>],
    mut spent: Vec<[u128; 6]>,
    mut remaining: [u128; 6],
) -> Vec<[u64; 6]> {
    let mut allocation = legality_work::table([0; 6], lots.len());
    for (index, lot) in lots.iter().enumerate().rev() {
        let debit = match groups[index] {
            Some(group) => &mut spent[group],
            None => &mut remaining,
        };
        for (color, left) in debit.iter_mut().enumerate() {
            let used = (*left).min(lot.amounts[color]);
            allocation[index][color] = u64::try_from(used).capacity("funding payment bound");
            *left -= used;
        }
    }
    debug_assert_eq!(remaining, [0; 6]);
    debug_assert!(spent.iter().all(|amount| *amount == [0; 6]));
    allocation
}

#[cfg(feature = "test-support")]
/// Produce one deterministic allocation. Live debits remain player choices.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn visit_allocations(
    game: &Game,
    pool: [u128; 6],
    lots: &[Lot],
    purpose: Purpose,
    payment: [u64; 6],
    emit: impl FnMut(Vec<[u64; 6]>),
) {
    visit_cost_allocations(game, pool, lots, purpose, payment, None, emit);
}

#[cfg(feature = "test-support")]
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn visit_cost_allocations(
    _game: &Game,
    pool: [u128; 6],
    lots: &[Lot],
    purpose: Purpose,
    payment: [u64; 6],
    cost: Option<payment_symbols::Cost>,
    mut emit: impl FnMut(Vec<[u64; 6]>),
) {
    if lots.is_empty() {
        if !purpose.treasure_only() || payment == [0; 6] {
            emit(Vec::new());
        }
        return;
    }
    if available(pool, lots, purpose)
        .iter()
        .zip(payment)
        .any(|(held, paid)| *held < u128::from(paid))
    {
        return;
    }
    let mut left = payment.map(u128::from);
    let mut selected = legality_work::table([0; 6], lots.len());
    let mut supply = payment_symbols::Allocation::new(
        payable_ordinary(pool, lots, purpose),
        lots.iter(),
        purpose,
    );
    for (row, lot) in lots.iter().enumerate() {
        if !lot.quality.eligible(purpose) {
            continue;
        }
        for color in 0..6 {
            let Some((lo, hi)) = supply.bounds(lot, color, left, cost) else {
                return;
            };
            if lo != hi && auto_tap::limits::active() {
                auto_tap::limits::hand_off();
            }
            selected[row][color] = u64::try_from(lo).capacity("funding payment bound");
            supply.commit(lot, color, lo);
            left[color] -= lo;
        }
    }
    emit(selected);
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn guided_payment_mana_purpose(&self, pending: &Pending) -> Purpose {
        match pending {
            Pending::FaceUpPayment { .. } => {
                self.face_up_payment().map_or(Purpose::Other, |request| {
                    Purpose::face_up(self, request.object, request.method)
                })
            }
            Pending::RoomUnlockPayment { .. } => Purpose::UnlockDoor,
            Pending::PlotPayment { .. } if self.plot_payment().is_some_and(|p| p.foretell) => {
                Purpose::Foretell
            }
            _ => Purpose::Other,
        }
    }

    pub(super) fn funding_purpose(&self, goal: &FundingGoal) -> Purpose {
        if let Some((source, ability, _, definition, slot, ..)) = &goal.source {
            if let Some(item) = self
                .state
                .announcing
                .as_ref()
                .map(|a| &a.item)
                .into_iter()
                .chain(
                    self.state
                        .mana_announcement_stack
                        .iter()
                        .flat_map(|frames| frames.iter().rev())
                        .map(|frame| &frame.announcement.item),
                )
                .find(|item| {
                    item.source.is_some_and(|identity| {
                        identity.object == *source && identity.card == *definition
                    }) && item.controller == goal.actor
                        && item.kind == StackKind::ActivatedAbility { ability: *ability }
                        && item.borrowed_slot == *slot
                })
            {
                return self.purpose_for_item(item);
            }
            return if self.object_ref(source.card) == *source
                && self.state.objects[source.card as usize].zone
                    == definition.activation(*ability).source_zone()
            {
                Purpose::Activation(
                    Source::in_world(self, source.card)
                        .with_activation(definition.activation(*ability))
                        .with_activation_slot(*slot),
                )
            } else {
                Purpose::Other
            };
        }
        self.state
            .announcing
            .as_ref()
            .filter(|a| a.item.controller == goal.actor)
            .map_or_else(
                || self.guided_payment_mana_purpose(&self.state.pending),
                |a| self.purpose_for_item(&a.item),
            )
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn compact_mana_lots(&mut self) {
        if self.state.mana_lots.as_ref().is_some_and(|state| {
            state.pools.iter().all(|pool| pool.is_empty())
                && state.retained_colors_until_cleanup == [0; 2]
                && state.inert_copy_sources.is_none()
                && state.trace.is_none()
                && state.prepared.is_none()
                && state.replay.is_none()
                && state.choice.is_none()
                && state.tap_bonus.is_none()
                && state.tap_production.is_none()
                && state.effect_quality.is_none()
                && state.announcement_quality.is_none()
        }) {
            self.state.mana_lots = None
        }
    }
    pub(super) fn mana_lot_bytes(&self) -> usize {
        let Some(state) = &self.state.mana_lots else {
            return 0;
        };
        std::mem::size_of::<ManaState>()
            + state
                .tap_bonus
                .as_ref()
                .map_or(0, |choice| choice.owned_bytes())
            + state
                .tap_production
                .as_ref()
                .map_or(0, |choice| choice.owned_bytes())
            + state.inert_copy_sources.as_ref().map_or(0, |roots| {
                std::mem::size_of::<Vec<ObjectRef>>()
                    + roots.len() * std::mem::size_of::<ObjectRef>()
            })
            + 2 * std::mem::size_of::<Vec<Lot>>()
            + state
                .pools
                .iter()
                .map(|pool| pool.len() * std::mem::size_of::<Lot>())
                .sum::<usize>()
            + state
                .prepared
                .as_ref()
                .map_or(0, |costs| std::mem::size_of_val(costs.as_slice()))
            + state
                .replay
                .as_ref()
                .map_or(0, |plan| plan.len() * std::mem::size_of::<Mana>())
            + state.choice.as_ref().map_or(0, |choice| {
                std::mem::size_of::<SpendChoice>()
                    + choice.spent.len() * std::mem::size_of::<Mana>()
                    + choice.request.groups.len() * std::mem::size_of::<SpendingLot>()
                    + choice.request.group_by_lot.len() * std::mem::size_of::<Option<usize>>()
                    + choice.request.lots.len() * std::mem::size_of::<Lot>()
                    + std::mem::size_of_val(choice.request.costs.as_slice())
                    + match &choice.action {
                        Action::Activate {
                            counter_payment, ..
                        }
                        | Action::ActivateMana {
                            counter_payment, ..
                        }
                        | Action::ActivateBorrowedMana {
                            counter_payment, ..
                        }
                        | Action::ActivateGraveyardBorrowedMana {
                            counter_payment, ..
                        }
                        | Action::ActivateInheritedMana {
                            counter_payment, ..
                        }
                        | Action::AnnounceBorrowedMana {
                            counter_payment, ..
                        }
                        | Action::AnnounceGraveyardBorrowedMana {
                            counter_payment, ..
                        }
                        | Action::AnnounceInheritedMana {
                            counter_payment, ..
                        }
                        | Action::AnnounceBorrowedAbility {
                            counter_payment, ..
                        }
                        | Action::AnnounceGraveyardBorrowedAbility {
                            counter_payment, ..
                        }
                        | Action::AnnounceInheritedAbility {
                            counter_payment, ..
                        }
                        | Action::BeginActivate {
                            counter_payment, ..
                        }
                        | Action::AnnounceActivate {
                            counter_payment, ..
                        }
                        | Action::AnnounceMana {
                            counter_payment, ..
                        } => counter_payment.owned_bytes(),
                        _ => 0,
                    }
                    + choice.pending.owned_bytes()
            })
    }
}
