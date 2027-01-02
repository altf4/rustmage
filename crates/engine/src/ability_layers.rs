//! Immutable static-effect provenance; shared fragments retain one source identity.
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum AbilityLayer {
    Control = 2,
    Text = 3,
    Type = 4,
    #[allow(
        dead_code,
        reason = "Layer-five source identities are retained for typed legacy definitions"
    )]
    Color = 5,
    Ability = 6,
    Cda = 70,
    Base = 71,
    Modify = 72,
    Rule = 100,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug)]
pub struct StaticAbilityGroup {
    /// Stable source-local ability identity; legacy projections use printed lines.
    #[allow(
        dead_code,
        reason = "Immutable origin identity is retained for typed definition migration and diagnostics"
    )]
    pub line: u16,
    pub first_layer: AbilityLayer,
    pub fragments: &'static [StaticAbilityFragment],
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivationReductionAmount {
    Fixed(u32),
    /// This player's first activation of an artifact permanent in the current turn.
    FirstArtifactActivation(u32),
    /// Sample this discount provider's live power before the cost is locked.
    ProviderPower,
}

/// Qualifications belong to the ability's actual permanent source, not the
/// immutable card which supplied a granted program.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdditionalTriggerScope {
    /// A triggered ability of a permanent this provider's controller controls.
    ControlledPermanent,
    /// Only a life-gain event by this provider's controller causing a controlled permanent's trigger.
    ControlledPermanentLifeGain,
    ControlledSubtype(&'static str),
    ControlledCreatureSubtype(&'static str),
    /// Controlled creature sources whose effective power meets the bound.
    ControlledCreaturePowerAtMost(i128),
    ControlledLegendaryCreature,
    OtherControlledSubtype(&'static str),
    /// Abilities of another creature with this provider's active entry choice.
    OtherControlledCreatureOfChosenType,
    EquippedCreature,
    /// Abilities of this equipped source or of any Equipment attached to it.
    SourceAndAttachedEquipment,
    /// A land entering under any player's control caused a controlled permanent's trigger.
    ControlledLandEntry,
    /// A land or this subtype entering caused a controlled permanent's trigger.
    ControlledLandOrSubtypeEntry(&'static str),
    /// A controlled entrant with this creature subtype caused a controlled permanent's trigger.
    ControlledCreatureTypeEntry(CreatureType),
    /// Any permanent entering caused a controlled permanent's ability to trigger.
    ControlledPermanentEntry,
    /// A creature dying causes the triggered ability of a permanent you control.
    ControlledPermanentCreatureDeath,
    /// Grant the bearer a multiplier for death triggers of itself and emblems it owns.
    EquippedCreatureAndOwnedEmblemDeath,
    /// Only abilities triggered by a creature attacking, never other events.
    ControlledPermanentAttack,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug)]
#[allow(
    dead_code,
    reason = "Complete immutable typed origin payloads are preserved while legacy fast tables supply some values; do not discard during direct-definition migration"
)]
pub enum StaticAbilityFragment {
    /// Qualifies this entire immutable static ability group by its source's
    /// active as-entry choice. Checked definitions restrict this to integrated
    /// consumers. An in-place copy has no inherited choice.
    EntryMode(u16),
    /// A printed activated template present only in this source's chosen mode.
    SourceEntryModeActivation {
        mode: u16,
        ability: u16,
    },
    /// Cast the exact card exiled by this source's linked hand-reveal ability at threshold.
    CastLinkedExileAtThreshold,
    /// Play cards exiled by this source during your turn, using life to cast spells.
    PlayLinkedExileOnOwnTurnForLife,
    /// Play cards exiled with this source during its controller's turn.
    PlayLinkedExileOnOwnTurn,
    /// Play the face-up cards linked to this source on your turn after an opponent lost life.
    PlayLinkedExileOnOwnTurnAfterOpponentLifeLoss,
    /// One play among all cards exiled with this source on each of its controller’s turns.
    PlayLinkedExileFreeOnceOnOwnTurn,
    /// Play face-up linked lands normally and cast one linked spell per player per turn.
    PlayLinkedExileWithOneSpellEachTurn,
    /// While this Class has the required level, its controller may play linked cards using any color.
    PlayLinkedExileAnyColorAtClassLevel(u8),
    /// Instants and sorceries without this subtype gain printed-cost flashback.
    /// Instant and sorcery spell faces may be cast from your graveyard for their mana costs.
    GraveyardInstantSorceryFlashback,
    OwnTurnGraveyardFlashbackExceptSubtype(&'static str),
    OwnTurnGraveyardSubtypeFlashback {
        subtype: &'static str,
        cost: ManaCost,
    },
    /// An optional {0} alternative for a spell independently authorized from exile.
    ExileCastForZeroOncePerTurn,
    /// Optional fixed mana base for spells the controller can already cast.
    SpellAlternativeManaCost(ManaCost),
    /// Once per exact provider per turn, use zero for a spell whose mana value
    /// is no greater than the provider's current number of these counters.
    CounterLimitedZeroCast(CounterKind),
    /// Independently authorized spells of this subtype may use the fixed mana base.
    SubtypeSpellAlternativeManaCost {
        subtype: &'static str,
        cost: ManaCost,
    },
    /// This spell may be cast for the specified fixed alternative mana cost.
    SelfAlternativeManaCost(ManaCost),
    /// A printed alternative after the caster's first spell this turn. Its
    /// variable component is independent of the printed mana value.
    Surge {
        mana: ManaCost,
        x_symbols: u8,
    },
    /// An intrinsic alternative price, checked when declaring the spell.
    /// The nonmana payment is additional to taxes and other cost modifiers.
    /// Sacrifice one controlled creature and reduce this alternative's generic cost by its mana value.
    Emerge(ManaCost),
    SelfAlternativeWithPayment {
        mana: ManaCost,
        guard: &'static StepGuard,
        payment: &'static AdditionalCost,
    },
    /// In place of the mana cost, reveal the hand if it contains no card
    /// of the excluded kinds. The casting player may have an empty hand.
    SelfAlternativeRevealHand {
        mana: ManaCost,
        excluded_kinds: u16,
    },
    /// This fixed base also requires tapping the specified group of untapped permanents.
    SelfAlternativeManaAndTapPermanents {
        mana: ManaCost,
        count: u16,
        filter: SacrificeFilter,
    },
    /// This fixed base also requires exiling one qualifying card from the caster's graveyard.
    SelfAlternativeManaAndGraveyardExile {
        mana: ManaCost,
        kinds: u8,
    },
    /// While in its owner's graveyard, this card may return instead of learning.
    ReturnFromGraveyardInsteadOfLearn,
    /// This permanent's controller cannot cast permanent spells.
    ControllerCannotCastPermanentSpells,
    /// This spell may be cast for this cost using only mana produced by Treasures.
    SelfTreasureManaAlternative(ManaCost),
    /// You may collect evidence for the specified amount instead of paying a spell's mana cost.
    SpellAlternativeEvidenceCost(u64),
    /// During your main phase, owned instant and sorcery cards in your graveyard
    /// may be cast for their printed mana cost by returning another creature.
    GrantGraveyardBeamMeUp,
    /// The permanent enchanted by this Aura cannot pay a Beam Me Up return cost.
    AttachedCannotBeBeamedUp,
    /// Initiates its controller's persistent speed designation as a state-based action.
    StartYourEngines,
    /// No player can draw cards while this rule ability is active.
    CantDrawCards,
    /// Each opponent may complete at most this many draws each turn.
    OpponentDrawLimit(u64),
    /// Applies to every player, including the controller.
    DrawLimit(u64),
    /// Add one die to each numerical roll by the controller and ignore one lowest result.
    RollExtraDieIgnoreLowest,
    /// Phased-out permanents cannot return while this permanent's rule is active.
    PermanentsCantPhaseIn,
    /// Skip a draw for this source's controller if their library is empty.
    SkipEmptyLibraryDraws,
    /// Replace a draw from this controller's empty library with a win attempt.
    WinInsteadOfEmptyLibraryDraw,
    /// Each individual draw becomes a public batch exile with ordinary play rights this turn.
    ReplaceDrawWithTopExilePlay(u16),
    /// Replace each individual draw by exiling the library top face down, linked to this exact source.
    ReplaceDrawWithLinkedFaceDownExile,
    /// Replace each draw by looking at the top three, keeping one and putting the rest in the graveyard.
    ReplaceDrawWithTopThreeChooseHandRestGraveyard,
    /// Replace a nonland cycling draw with a matching-type exile and optional free cast.
    ReplaceCyclingDrawWithSharedTypeCast,
    LinkedExileFreeCastBySubtypeUnion(&'static [&'static str]),
    LinkedExileCreatureCounterCasting(u16),
    /// This permanent has the activated and triggered abilities of its chosen linked card.
    GrantChosenLinkedCreatureAbilities,
    /// This permanent has the specified abilities of its face-up linked exile cards.
    LinkedExileKeywords(Keywords),
    /// The source has these abilities from creature cards exiled for its delve payment.
    DelvedCreatureKeywords(Keywords),
    /// The equipped creature inherits the specified keywords from cards exiled with this source.
    AttachedLinkedExileKeywords(Keywords),
    /// Cast owned cards linked to this permanent using ordinary mana costs.
    LinkedExilePaidCast {
        filter: CastFilter,
        entry_counter: Option<CounterKind>,
    },
    /// The source's current controller may pay to cast its linked cards, regardless of ownership.
    LinkedExilePaidCastAnyOwner(CastFilter),
    /// Cast linked cards on your turn as though they had flash, spending mana of any type.
    LinkedExilePaidCastOnOwnTurnWithFlash,
    /// Play an eligible card exiled by one of your abilities once each turn.
    PlayCollectedExileOnceEachTurn,
    /// Ordinary land and spell play for each owned exiled card bearing this counter.
    PlayOwnedExileWithCounter(CounterKind),
    /// Cast opponents' ice-marked exile cards, spending snow mana as any color.
    CastOpponentsIceExileWithSnowMana,
    /// Use live toughness rather than power when paying Crew or Saddle costs.
    CrewSaddleWithToughness,
    /// Substitute toughness when this creature contributes to crew on a Vehicle.
    CrewVehiclesWithToughness,
    /// A layer-six activated-ability template granted to this source at max speed.
    SourceMaxSpeedActivation(u16),
    /// Give this permanent an activation while a condition on the provider holds.
    SourceConditionalActivation {
        condition: StatValue,
        ability: u16,
    },
    /// Generic increase for activations whose actual source has this chosen name.
    NamedActivationGenericIncrease(u32),
    /// Increase every activation of the bearer, including mana abilities.
    AttachedActivationGenericIncrease(u32),
    /// Increase loyalty activation costs on opposing planeswalkers.
    OpponentPlaneswalkerLoyaltyActivationTax(u32),
    /// Prohibit loyalty abilities of permanents that are currently planeswalkers.
    PlaneswalkerLoyaltyActivationsProhibited,
    /// Each mana ability of the source costs this much additional life.
    SourceManaActivationAdditionalLife(u16),
    /// Generic increase for nonmana activations of sources with the chosen name.
    NamedNonmanaActivationGenericIncrease(u32),
    /// During this permanent's controller's turn, opposing nonmana activations cost more.
    OpponentNonmanaActivationTaxDuringOwnTurn(u32),
    /// During own turn, ignore spent exhaust use before the first exhaust activation.
    ReuseExhaustBeforeFirstActivationOwnTurn,
    /// Generic reduction for exhaust abilities of other controlled permanents.
    OtherControlledExhaustGenericReduction(u32),
    /// This controller’s creatures may use each boast twice during their own turn.
    BoastTwiceOnOwnTurn,
    /// Reduce the generic cost of each boast its controller activates for each matching permanent.
    BoastReductionPerControlledSubtype(&'static str),
    /// Reduce the generic portion of ninjutsu abilities activated by this controller.
    NinjutsuActivationReduction(u32),
    ArtifactTokenActivationReduction(u32),
    /// Reduce mana for activations of matching battlefield permanents you control.
    ControlledActivationReduction {
        kinds: u16,
        amount: ActivationReductionAmount,
        leave_one_mana: bool,
    },
    /// Reduce the generic cost of nonmana abilities this player activates,
    /// independent of source controller and zone, including cycling.
    ControllerNonmanaActivationReduction {
        generic: u32,
        leave_one_mana: bool,
    },
    /// Reduce activations of creature cards in this controller's graveyard.
    GraveyardCreatureActivationReduction(u32),
    ControlledLandTapManaBonus(Mana),
    ControlledLandSubtypeTapManaBonus {
        land_type: BasicLandType,
        mana: Mana,
    },
    /// Triggered mana when the controller taps a creature for mana.
    ControlledCreatureTapManaBonus(Mana),
    /// Add one {C} when a controlled land's tap ability produces {C}.
    ControlledLandColorlessTapManaBonus,
    /// Add one {C} when a controlled permanent is tapped for mana and produces {C}.
    ControlledPermanentColorlessTapManaBonus,
    /// Add one mana of a type actually produced by a controlled artifact token tapped for mana.
    ControlledArtifactTokenTapManaBonus,
    /// Add one mana of a type actually produced by a nonland tapped for mana.
    ControlledNonlandTapManaBonus,
    /// When the controller taps a land for mana, add one type it actually produced.
    ControlledLandProducedTypeTapManaBonus,
    AttachedChosenColor,
    AttachmentManaBonus(ManaProduction),
    BasicLandTapManaBonus(u16),
    /// The tapping player adds mana of a type their land actually produced.
    LandTapManaBonus(u16),
    /// Multiply the original output when the controller taps a basic land for mana.
    ControlledBasicLandManaMultiplier(u16),
    /// Replace a land ability's production of at least two mana with one colorless mana.
    LimitLandManaToOneColorless,
    /// Multiply base mana from a tap ability without multiplying triggered additions.
    ControlledTapManaMultiplier(u16),
    /// Controlled instant and sorcery spells have split second.
    ControlledInstantSorcerySplitSecond,
    /// Grant keywords to controlled instant and sorcery spells on the stack.
    ControlledInstantSorceryKeywords(Keywords),
    /// Grant the keywords to controlled instant and sorcery spells of any of these colors.
    ControlledInstantSorceryColorKeywords {
        colors: u8,
        keywords: Keywords,
    },
    /// Grant keywords to controlled instant and sorcery spells of this subtype.
    ControlledInstantSorcerySubtypeKeywords {
        subtype: &'static str,
        keywords: Keywords,
    },
    /// Permanents controlled by this source's controller cannot be sacrificed.
    ControlledPermanentsCannotBeSacrificed,
    /// Treasure tokens controlled by this source's controller cannot be sacrificed.
    ControlledTreasureTokensCannotBeSacrificed,
    /// No player may activate abilities of matching battlefield permanent kinds.
    ActivatedPermanentKindsProhibited(u16),
    /// Permanents of matching kinds controlled by an opponent cannot activate any ability.
    OpponentActivatedPermanentKindsProhibited(u16),
    /// The exact attached permanent's activated abilities cannot be activated.
    AttachedActivationsProhibited,
    /// Prohibit activating abilities of the exact permanent selected as this enters.
    EntryChosenPermanentActivationsProhibited,
    /// No player may activate abilities of sources with the chosen name,
    /// including mana abilities and abilities in zones other than the battlefield.
    NamedActivationsProhibited,
    /// The exact attached permanent can still activate mana abilities.
    AttachedNonmanaActivationsProhibited,
    /// The attached permanent cannot contribute to a Vehicle's crew cost.
    AttachedCannotCrewVehicles,
    /// The exact attached permanent cannot be turned face up.
    AttachedFaceUpProhibited,
    /// During your turn, opposing permanents cannot be turned face up.
    OpponentFaceUpProhibitedOnOwnTurn,
    /// The exact attached permanent cannot become suspected.
    AttachedSuspectProhibited,
    /// This source's controller may look at opposing face-down creatures.
    LookAtOpponentFaceDownCreatures,
    /// Cards in graveyards cannot be exiled by any player.
    GraveyardCardsCannotBeExiled,
    /// Cards in all graveyards cannot be targets of spells or abilities.
    GraveyardCardsCannotBeTargeted,
    /// Opposing spells and abilities cannot target battlefield lands or graveyard land cards.
    OpponentLandTargetingProhibited,
    OpponentOwnLibrarySearchProhibited,
    /// Opponents search only the top four cards of any library they search.
    OpponentLibrarySearchTopFour,
    OpponentCausedDiscardAndSacrificeProhibited,
    /// You may reveal a card an opposing effect discarded and put it on top of your library.
    OpponentCausedDiscardMayRevealToLibraryTop,
    /// Give owned Vampire creature cards outside the battlefield Madness for their mana cost.
    GrantMadnessToOwnedVampireCreatures,
    /// No opposing player can play a land from any graveyard.
    OpponentGraveyardLandPlaysProhibited,
    /// Prevent land plays from every zone, without preventing land entries.
    ControllerLandPlaysProhibited,
    /// Permanent cards cannot move directly from any graveyard to the battlefield.
    GraveyardPermanentEntryProhibited,
    /// Creature cards cannot move directly from graveyards to the battlefield.
    GraveyardCreatureEntryProhibited,
    /// Prohibit casts from graveyards, including noncreature spells.
    CastFromGraveyardProhibited,
    /// No player can activate an ability of a card in any graveyard.
    GraveyardActivationsProhibited,
    /// Nonland permanent cards from a graveyard or library cannot enter directly.
    NonlandEntryFromGraveyardOrLibraryProhibited,
    /// Creature cards in a graveyard or library cannot enter directly.
    CreatureEntryFromGraveyardOrLibraryProhibited,
    /// Exile an entering nontoken creature unless this exact object was cast.
    ExileUncastCreatureEntries,
    CastFromGraveyardOrLibraryProhibited,
    /// Opponents can cast only from their own hands. Playing lands is unaffected.
    OpponentNonhandCastProhibited,
    /// While this source is attacking, its defending player cannot cast spells.
    AttackingSourceProhibitsDefenderCasting,
    /// This permanent’s controller cannot cast spells or play lands from hand.
    ControllerHandPlayProhibited,
    /// Noncreature spells may not be cast from either named public zone.
    NoncreatureGraveyardOrExileCastsProhibited,
    /// Replace a controlled permanent's move to a graveyard with no move.
    PreventControlledPermanentGraveyardMove,
    /// Replace this controller's life payments with top-library exile when possible.
    ReplaceLifePaymentWithLibraryExile,
    /// During combat no spells or nonmana activated abilities may be started.
    NoSpellsOrNonmanaDuringCombat,
    /// Opponents who declared an attack on this controller or their planeswalker this turn can't cast.
    OpponentsWhoAttackedControllerOrPlaneswalkerCannotCast,
    /// Opposing spells can only be cast with priority in their own main phase and no stack.
    OpponentSorceryTimingOnly,
    /// A noncreature spell's mana value cannot exceed its opposing caster's land count.
    OpponentNoncreatureSpellManaValueLimitedByLands,
    /// An opposing spell must have at least this mana value after declaration.
    OpponentSpellMinimumManaValue(u64),
    /// An opposing spell must have odd mana value after declaration.
    OpponentSpellsMustHaveOddManaValue,
    /// This permanent's controller cannot cast noncreature spells.
    ControllerCannotCastNoncreatureSpells,

    /// Only effects of a spell with this name count this graveyard card
    /// as another copy. It keeps its actual name for every other purpose.
    GraveyardCountsAsForSpell(&'static str),

    /// Cast this exact owned graveyard card normally while the live predicate holds.
    /// This grants neither land plays nor flashback's alternative cost/destination.
    SelfGraveyardCastIf(StatValue),

    /// A separate permission to cast this card from its owner's graveyard.
    /// Only a spell cast using this permission enters with the counter.
    SelfGraveyardCastIfWithCounter {
        condition: StatValue,
        counter: CounterKind,
    },

    /// This exact owned graveyard card has a separate ordinary-mana casting route.
    SelfGraveyardCastWithAdditionalCosts {
        life: u32,
        additional: crate::cards::AdditionalCost,
    },

    /// Grants its controller the permanent enduring-story designation at threshold.
    Storied,
    /// Grants its current controller the city's blessing at ten permanents.
    Ascend,
    /// This source continuously acquires activations from matching cards in its controller graveyard.
    BorrowGraveyardActivations(&'static str),
    BorrowAllGraveyardLandActivations,
    /// Gain the activated abilities of controlled creatures with no name in common.
    InheritControlledCreatureActivations,
    /// Gain the activations of your revealed library top if it has this subtype.
    InheritLibraryTopActivations(&'static str),
    /// Other controlled planeswalkers gain each currently effective loyalty ability of this source.
    GrantOtherPlaneswalkersSourceLoyaltyAbilities,
    /// Gain the current loyalty abilities of each other battlefield planeswalker.
    InheritOtherPlaneswalkerLoyaltyAbilities,
    /// Gain opposing creatures' activations and spend mana as any color on those instances.
    InheritOpposingCreatureActivationsWithAnyColor,
    /// Gain the chosen exact permanent's nonloyalty activations, with flexible colors.
    InheritChosenPermanentNonloyaltyActivationsWithAnyColor,
    /// Controlled creatures with this counter gain activated abilities from linked exiled creatures.
    GrantLinkedExileCreatureActivationsWithCounter(CounterKind),
    /// Check a live battlefield guard for this permanent's defender permission.
    AttackWithoutDefenderWhen(StepGuard),
    /// Controlled creatures may attack despite defender.
    ControlledAttackWithoutDefender,
    ControlledModifiedAttackWithoutDefender,
    /// This source cannot be attacked while attached to a creature.
    AttachedCreaturePreventsSourceAttack,
    /// The Aura’s current recipient cannot transform while this restriction applies.
    EnchantedCreatureCannotTransform,
    /// Creatures attack the attached creature’s controller each combat if able.
    RequireAttacksAgainstAttachedController,
    /// At least one creature attacks this source's controller or their planeswalker if able.
    RequireAnAttackAgainstControllerOrPlaneswalker,
    /// The exact attached creature attacks each combat if able.
    AttachedCreatureAttacksEachCombat,
    /// A requirement imposed by the attachment on its current bearer.
    AttachedCreatureBlocksEachCombat,
    AttachedCreatureCantAttackAlone,
    /// Controlled creatures with greater toughness assign combat damage using toughness.
    ControlledCombatDamageByGreaterToughness,
    /// Controlled creatures assign combat damage using toughness even if lower than power.
    ControlledCombatDamageByToughness,
    ControlledCombatDamageByToughnessWithKeyword(Keywords),
    /// Controlled attackers may assign their combat damage as though unblocked.
    ControlledCombatDamageAsUnblocked {
        excluded_subtype: Option<&'static str>,
    },
    /// Controlled creatures with greater toughness use it when station resolves.
    ControlledStationWithGreaterToughness,
    /// Attached creature assigns combat damage with toughness only when greater.
    AttachmentCombatToughnessIfGreater,
    /// Use toughness for the exact attachment recipient while it has this ability.
    AttachmentCombatToughnessWithKeyword(Keywords),
    /// Raise the minimum blocker count of a creature that currently has menace.
    ControlledMenaceRequiresThreeBlockers,
    /// Lethal damage on controlled creatures is measured against power.
    ControlledCreaturesLethalByPower,
    /// Add one independent blocking requirement for this creature.
    MustBeBlocked,
    /// This source assigns combat damage using the magnitude of negative power.
    SourceNegativePowerCombatDamage,
    /// Replace each nonexempt controller draw with two draws.
    DoubleDrawExceptFirst,
    /// Replace each individual draw with two draws for this controller.
    DoubleDraw,
    /// Each draw from an empty hand becomes two draws followed by losing one life.
    DoubleDrawAndLoseOneLifeWithEmptyHand,
    /// Draw in place of an opponent, except for their first draw in their draw step.
    ReplaceOpponentDrawExceptFirstWithOwnDraw,
    /// Add one scry before each explore by a creature this player controls.
    ScryBeforeControlledCreatureExplores,
    /// Double each controller draw, including their normal draw-step draw, while true.
    ConditionalDoubleDraw(StatValue),
    /// Add one to a controller draw instruction while their hand has at most one card.
    AdditionalDrawWithAtMostOneCard,
    /// Increase opponents' noncreature spell costs by generic mana.
    OpponentNoncreatureSpellTax(u32),
    /// Check the proposed spell face and its declared mana value, including X.
    OpponentNoncreatureSpellTaxAtManaValue {
        minimum: u64,
        generic: u32,
    },
    /// Increase opposing spell costs during the source controller’s turn.
    OpponentSpellTaxDuringOwnTurn(u32),
    /// Increase an opponent's spell cost once if its effective kinds intersect this mask.
    /// A generic increase on creature spells its source's controller casts.
    ControllerCreatureSpellTax(u32),
    OpponentSpellKindTax {
        kinds: u16,
        generic: u32,
    },
    /// Increase the cost of every noncreature spell independently of its controller.
    NoncreatureSpellTax(u32),
    /// Increase each caster's cost for every spell they completed earlier this turn.
    SpellTaxPerPriorCast,
    /// Generic increase for opposing spells with the source's chosen name.
    OpponentNamedSpellTax(u32),
    /// Generic reduction for the controller's spells sharing the chosen name.
    NamedSpellReduction(u32),
    /// An opponent cannot cast a spell sharing a name with a linked exiled card.
    OpponentCannotCastLinkedNames,
    OpponentCannotCastChosenName,
    /// Restrict names from the specified ability link on this exact source.
    OpponentCannotCastAbilityLinkedNames(u16),
    EnchantedPlayerNamedSpellTax(u32),
    /// Optional payment of 2 life to subtract one strictly colored mana.
    OptionalLifeForColoredPermanent(crate::cards::ChoiceColor),
    /// Generic cost increase on opposing casts from a graveyard or exile.
    OpponentGraveyardOrExileSpellTax(u32),
    /// Each player can cast at most this many spells per turn.
    SpellCastLimit(u64),
    /// Each player can cast at most this many noncreature spells per turn.
    NoncreatureSpellCastLimit(std::num::NonZeroU64),
    /// Restrict only this source's controller, counting earlier casts this turn.
    ControllerOwnTurnSpellCastLimit(u64),
    /// Each player can cast only this many spells without the stated creature type.
    SpellCastLimitExceptCreatureType {
        maximum: std::num::NonZeroU64,
        subtype: &'static str,
    },
    /// Each opponent spell targeting this permanent costs an additional life payment.
    OpponentSpellsTargetingSourceLifeCost(u32),
    /// Opposing spells pay this generic increase once for targeting this permanent.
    OpponentSpellsTargetingSourceGenericCost(u32),
    /// Opposing spells targeting this permanent cost less once per spell.
    OpponentSpellsTargetingSourceReduction(u32),
    /// Spells you cast targeting the player enchanted by this Aura cost less.
    ControlledSpellsTargetingEnchantedPlayerReduction(u32),
    /// Each controlled creature with the specified keyword adds this tax
    /// once to an opposing spell that targets it, even across target groups.
    OpposingSpellTaxPerControlledKeywordCreature {
        keyword: Keywords,
        generic: u32,
    },
    /// Grant each controlled permanent of any indicated type an opposing
    /// spell cost increase for targeting that individual permanent.
    ControlledPermanentTargetTax {
        kinds: u16,
        generic: u32,
    },
    /// Charge once even if the opposing spell targets both the player and their permanents.
    OpponentSpellTargetingControllerOrPermanentTax(u32),
    /// Tax an opponent's spell once if it targets any controlled permanent of these kinds.
    OpponentSpellTargetBundleTax {
        kinds: u16,
        generic: u32,
    },
    /// Tax an opponent's spell or nonmana activation once when any target
    /// is a permanent of this effective creature type the source controls.
    OpponentTargetSubtypeBundleTax {
        subtype: CreatureType,
        generic: u16,
    },
    /// Reduce a controlled spell's generic cost once if any target is a creature permanent.
    ControlledSpellsTargetingCreatureReduction(u32),
    /// Reduce each controlled instant or sorcery for every distinct creature permanent targeted.
    ControlledInstantSorceryReductionPerTargetCreature(u32),
    /// Signed change in the spell's generic cost for every distinct target chosen.
    SpellCostPerTarget {
        caster: CastRelation,
        change: i32,
    },
    /// Increase both players' spell costs for the type chosen as this source entered.
    ChosenCardTypeSpellTax(u32),
    /// Generic cost per creature declared attacking this source's controller.
    AttackControllerTax {
        amount: u32,
        condition: StatValue,
    },
    /// Generic cost per creature declared attacking this source's controller or their planeswalker.
    AttackControllerOrPlaneswalkerTax {
        amount: u32,
        condition: StatValue,
    },
    /// Generic cost per declared blocker while this permanent is attacking.
    BlockTaxWhileAttacking(u32),
    /// Generic cost charged once when declaring this permanent as an attacker or blocker.
    SourceCombatDeclarationTax(u32),
    /// An additional declaration cost, only when attacking.
    AttackReturnControlledEnchantment,
    /// The bearer pays once per declaration, even when blocking several creatures.
    AttachedCombatDeclarationTax(u32),
    /// Optional attack cost linked only to this static ability’s own trigger.
    AttackExert {
        trigger: Option<u16>,
    },
    /// Optional attack exert available only before the exact permanent has exerted this turn.
    AttackExertOncePerTurn {
        trigger: Option<u16>,
    },
    /// An unlimited permission has no numerical bonus.
    BlockAdditionalAttackers(Option<u16>),
    /// Extra blocker capacity while a condition on this source is true.
    BlockAdditionalAttackersWhen {
        amount: u16,
        condition: StatValue,
    },
    /// Each creature its controller controls can block this many extra attackers.
    ControlledAdditionalBlocks(u16),
    /// The permanent bearing this attachment can block additional attackers.
    AttachedAdditionalBlocks(u16),
    AdditionalTriggers {
        scope: AdditionalTriggerScope,
        condition: StatValue,
    },
    FreeHandCast,
    /// An alternative mana cost only; the card needs an independent legal origin.
    FreeSpellCast(CastFilter),
    /// Both players may take this alternative for their first spell of their turn.
    FreeFirstSpellOnOwnTurn,
    /// Mana value on the proposed face, with X = 0 for the free alternative.
    FreeSpellCastAtMostControlledLands,
    /// This card offers an alternative cost for the caster's first spell of the game.
    SelfFreeFirstSpellThisGame,
    GrantHandWarp {
        filter: CastFilter,
        cost: ManaCost,
    },
    FreeHandCastAtMostControlledCreatures,
    GrantInstantSorceryStorm {
        ability: u16,
    },
    OwnTurnFreeHandInstantSorcery,
    /// One spell across hand and library top each own turn, per permanent.
    OwnTurnFreeHandOrLibraryTop,
    /// The controller may reveal their first actual draw of the turn.
    RevealFirstDraw {
        trigger: u16,
    },
    /// Reveal the first actual draw on the controller's turn, triggering by its type.
    RevealFirstOwnTurnDraw {
        land: u16,
        nonland: u16,
    },
    HandMiracle {
        filter: CastFilter,
        ability: u16,
    },
    CascadeFromHand {
        ability: u16,
    },
    LookAtLibraryTop,
    RevealLibraryTop,
    LookAtLibraryTopIf(StatValue),
    /// Nonland cards on top of this controller's library may be plotted, including for their mana cost.
    PlotFromLibraryTop,
    CastCreatureFromLibraryTop,
    /// Creature spells matching the live choice on this exact provider.
    CastCreatureOfChosenTypeFromLibraryTop,
    /// An ordinary cast from the current top, using the chosen spell face.
    CastFromLibraryTop(CastFilter),
    CastFromLibraryTopIf {
        filter: CastFilter,
        value: StatValue,
        minimum: i128,
    },
    /// Cast from the top of the library by also removing a counter from a
    /// controlled creature. Each qualifying spell can use this permission.
    CastFromLibraryTopByRemovingCreatureCounter,
    /// Each controller may use this exact ability for one library-top spell per turn.
    CastInstantSorceryFromLibraryTopOnceEachTurn,
    CastFromLibraryTopSharingLinkedTypeOnceEachTurn,
    /// One matching spell from the top during each of this source controller's turns.
    CastFromLibraryTopOnceEachOwnTurn(CastFilter),
    /// Cast a qualifying creature spell from the top once per turn per source.
    CastCreaturePowerAtMostFromLibraryTopOnceEachTurn(i128),
    /// Ordinary land plays and spell casts after this exact source attacked.
    PlayFromLibraryTopAfterAttacking,
    /// The source's controller may play lands and cast spells while the source is attached to a creature.
    PlayFromLibraryTopWhileAttachedToCreature,
    CastSubtypesFromLibraryTopWithCounter(&'static [&'static str]),
    PlayLandFromLibraryTop,
    /// Land plays and an alternative cost of the proposed face's mana value in life.
    PlayFromLibraryTopForLife,
    PlayLandFromGraveyard,
    PlayFromGraveyardDuringOwnTurn,
    CastCyclingSpellsFromGraveyard,
    /// This command-zone emblem lets its controller play their graveyard lands
    /// and cast their permanent spells subject to ordinary timing and costs.
    EmblemPlayPermanentFromGraveyard,
    /// Ordinary instant/sorcery casts from the emblem owner's graveyard. A resulting
    /// spell bound to that origin is exiled only if it would enter a graveyard.
    EmblemCastOwnGraveyardInstantSorcery,
    /// Its controller may play cards exiled by its linked source with normal timing.
    EmblemPlaySourceExilesAnyColor,
    /// One artifact creature spell from this source controller's graveyard each own turn;
    /// the cast permanent enters with a finality counter.
    CastArtifactCreatureFromGraveyardOnceEachTurnWithFinality,
    /// One Aura or Equipment spell from this source controller's graveyard each own turn.
    CastAuraOrEquipmentFromGraveyardOnceEachOwnTurn,
    /// One permanent card owned by this source controller may be played from
    /// their graveyard or outside-game pool each own turn.
    PlayPermanentFromGraveyardOrOutsideOnceEachTurn,
    /// Use this source once on each of its controller's turns for a graveyard play.
    PlayFromGraveyardOnceEachOwnTurn {
        spells: CastFilter,
        maximum_mana_value: Option<u64>,
        lands: bool,
        granted_trigger: Option<u16>,
    },
    /// Cast one matching spell from your graveyard on each of your turns.
    /// Sacrificing a creature is an additional cost, and the spell is exiled
    /// if it would enter the graveyard.
    CastFromGraveyardOnceEachOwnTurnBySacrificingCreature(CastFilter),
    /// Eligible nonland faces in your graveyard have Mayhem for their mana cost.
    GrantManaCostMayhem,
    /// Matching instant and sorcery faces in your graveyard have jump-start.
    GrantGraveyardJumpStartForColorCount(u8),
    /// An optional replacement adding cards to one positive surveil before any look.
    OptionalAdditionalSurveilCards(u16),
    /// Nonland cards in your graveyard gain escape for their mana cost plus
    /// exile this many other cards in your graveyard.
    GrantGraveyardEscape(u16),
    /// Cast a matching spell from your graveyard with an additional life cost.
    /// The permanent enters with the specified counter if cast this way.
    CastFromGraveyardWithLife {
        filter: CastFilter,
        life: u32,
        entry_counter: CounterKind,
    },
    /// Cast a matching spell from your graveyard on your turn with additional life payment.
    CastFromGraveyardWithLifeDuringOwnTurn {
        filter: CastFilter,
        life: u32,
    },
    SpendAnyManaForCreatures,
    /// Spend mana as though it were any color for all payments.
    SpendManaAsAnyColor,
    /// Spend mana as any color when casting a spell with a listed card type.
    SpendAnyColorForSpellKinds(u16),
    /// Spend any mana as a color when casting a spell with this effective subtype.
    SpendAnyColorForSpellSubtype(&'static str),
    /// Actual mana can meet WUBRG requirements of controlled creatures' activations.
    SpendAnyColorForCreatureActivations,
    SpellImprovise(CastFilter),
    /// The controller may remove a loyalty counter instead of tapping Crew contributors.
    CrewLoyaltyAlternative,
    /// Controlled matching spells have delve while this provider's rule is available.
    SpellDelve(CastFilter),
    GraveyardPermanentTypes,
    /// Play qualifying creature spells from your graveyard during your turn.
    GraveyardSmallCreaturesWithFinality,
    GrantGraveyardCreatureSneak {
        minimum_class_level: u8,
        cost: ManaCost,
    },
    CastGraveyardCreaturesUsingSneak {
        minimum_class_level: u8,
    },
    ForeignStashPlay,
    ControlAttached,
    AttachedCharacteristics(&'static AttachedCharacteristics),
    /// Set the attached permanent’s base stats only while it is a creature.
    AttachedCreatureBase(i128, i128),
    ChosenCreatureType,
    /// Layer-four type grant supplied by an attached permanent.
    AttachedAllCreatureTypes,
    /// Add this source’s type to controlled creatures, optionally of a required subtype.
    ControlledCreatureSubtype {
        grant: CreatureSubtypeGrant,
        required_subtype: Option<&'static str>,
    },
    /// Add the named creature subtype to each creature an opponent controls.
    OpposingCreatureSubtype(&'static str),
    /// A controlled creature with the indicated counter gains an additional subtype.
    ControlledCreatureWithCounterSubtype {
        counter: CounterKind,
        subtype: &'static str,
    },
    /// Add the source's chosen type to controlled creatures and creature spells, and owned creature cards.
    ChosenCreatureSubtypeAcrossZones,
    /// All creature types for controlled creatures and creature spells, and owned creature cards elsewhere.
    AllCreatureSubtypesAcrossZones,
    /// Add this subtype to controlled creatures owned by another player.
    ControlledForeignOwnedCreatureSubtype(&'static str),
    /// This source adds artifact and creature during another player’s turn.
    SourceOffTurnCreature,
    /// Remove the creature type in layer four below the indicated WUBRG threshold.
    SourceNoncreatureBelowDevotion {
        colors: u8,
        minimum: u16,
    },
    /// Apply once per color or combination after copy and control changes (CR 700.5a).
    DevotionIncrease(u16),
    /// This land is the chosen basic land type (CR305.7).
    ChosenBasicLandType,
    /// Add the chosen basic land type without removing existing subtypes or abilities.
    ChosenBasicLandTypeInAddition,
    /// Add all five basic land subtypes to each controlled land in layer four.
    ControlledLandsAllBasicTypes,
    /// Add all five basic land subtypes to the attached land of either player.
    AttachedLandAllBasicTypes,
    /// Add one basic land subtype to all lands without removing any other types.
    AllLandsGainBasicType(BasicLandType),
    /// This controller’s nontoken artifacts are also lands.
    ControlledNontokenArtifactsAreLands,
    /// Add Land and this basic land subtype to controlled nontoken creatures.
    ControlledNontokenCreaturesGainLandType(BasicLandType),
    /// Add artifact to controlled nonland permanents, their permanent spells,
    /// and owned nonland permanent cards in other zones.
    ControlledNonlandPermanentsAreArtifacts,
    NonbasicLandsEnterTapped,
    OpponentNonbasicLandsEnterTapped,
    OpponentSnowLandsEnterTapped,
    /// Set all nonbasic land subtypes while the source has the specified counter.
    NonbasicLandTypeWhileCounter {
        kind: BasicLandType,
        counter: CounterKind,
    },
    /// Set every controlled nonland permanent's color to all five colors.
    ControlledNonlandAllColors,
    OtherSubtypeEntryCounters(&'static str),
    /// A fixed addition from a provider already present before the entry event.
    ControlledCreatureSubtypeEntryCounters {
        subtypes: &'static [&'static str],
        kind: CounterKind,
        amount: u64,
    },
    ControlledSubtypeEntryCounters {
        subtype: &'static str,
        kind: CounterKind,
        amount: u64,
    },
    /// Additional counter on other controlled entrants of the subtype if an opponent lost life this turn.
    OtherSubtypeEntryCountersAfterOpponentLifeLoss {
        subtype: &'static str,
        kind: CounterKind,
        amount: u64,
    },
    /// Controlled creatures enter with an additional +1/+1 counter per land
    /// that previously entered under this provider controller this turn.
    ControlledCreatureEntryCountersForLandsEntered,
    /// Each other controlled creature enters with a +1/+1 counter for each Treasure mana spent to cast it.
    OtherControlledCreatureEntryCountersForTreasureMana,
    /// Additional +1/+1 counter for a creature with an Adventure.
    ControlledAdventureCreatureEntryCounter,
    /// Additional +1/+1 counter for each other non-Human creature.
    OtherControlledNonHumanEntryCounter,
    /// Each other controlled creature of this provider's chosen type enters with one extra +1/+1 counter.
    OtherControlledChosenCreatureEntryCounter,
    /// One additional counter on each controlled creature entering as legendary.
    ControlledLegendaryCreatureEntryCounter(CounterKind),
    /// Each controlled planeswalker enters with one additional loyalty counter.
    ControlledPlaneswalkerEntryLoyalty,
    /// Add a live quantity of counters to other controlled creatures as they enter.
    OtherControlledCreatureEntryCountersByStat {
        kind: CounterKind,
        amount: StatValue,
    },
    /// Additional counters on other controlled entrants, selected by effective mana value.
    OtherControlledEntryCountersByManaValue {
        filter: ReplacementFilter,
        kind: CounterKind,
        maximum: u64,
        at_most: u16,
        above: u16,
    },
    ChosenModifier(ChosenModifier),
    /// Modify the exact permanent chosen by this as-entry ability.
    EntryChosenPermanentBonus(Stats),
    /// Grant keywords to the exact permanent chosen by this as-entry ability.
    EntryChosenPermanentKeywords(Keywords),
    /// Layer-six protection determined by this ability's own as-entry choice.
    ProtectionFromChosenManaValueParity,
    /// Protection from each mana value except the one chosen for this ability.
    ProtectionExceptChosenManaValue,
    /// Grant keywords to creatures of the source's chosen creature type.
    ChosenTypeKeywords(Keywords),
    /// Grant keywords to the chosen creature type while the source controller is blessed.
    ChosenTypeKeywordsWithCitysBlessing(Keywords),
    /// Any creature attacking an opponent player of this source controller.
    OpponentPlayerAttackerKeywords(Keywords),
    /// Creatures attacking the player enchanted by this Aura.
    EnchantedPlayerAttackerKeywords(Keywords),
    /// Replace destruction of another controlled creature with a +1/+1 counter.
    SaveOtherPlusOneCreatureFromDestruction,
    /// Replace destruction of the attached permanent with sacrificing this Aura and granting indestructible.
    SacrificeToProtectAttached,
    /// Live grant to equipped creatures, independent of the Equipment controller.
    ControlledEquippedCreatureKeywords(Keywords),
    ConditionalEquippedCreatureKeywords {
        condition: StatValue,
        keywords: Keywords,
    },
    /// Live grant to tapped controlled creatures, including virtual payment taps.
    ControlledTappedKeywords {
        other: bool,
        keywords: Keywords,
    },
    /// Live grant to untapped controlled creatures, including virtual payment taps.
    ControlledUntappedCreatureKeywords {
        other: bool,
        keywords: Keywords,
    },
    OtherControlledLegendaryCreatureKeywords(Keywords),
    /// Continuous layer-six grant using each recipient's current colors.
    ControlledMulticoloredCreatureKeywords(Keywords),
    /// Live grant to other tapped legendary creatures while the provider qualifies.
    ControlledOtherTappedLegendaryCreatureKeywords {
        condition: StatValue,
        keywords: Keywords,
    },
    /// Controlled planeswalkers of the chosen entry subtype have hexproof.
    ChosenPlaneswalkerHexproof,
    /// Damage can't remove the final loyalty counter from a controlled walker of
    /// the chosen entry subtype while its controller controls a creature.
    ChosenPlaneswalkerDamageLoyaltyFloor,
    /// Layer four changes each planeswalker with loyalty to a creature, then
    /// layers six and seven remove its abilities and set base P/T to its loyalty.
    LoyaltyPlaneswalkerCreature,
    /// Grant the immutable activated template to controlled planeswalkers.
    ControlledPlaneswalkerActivation(u16),
    /// Planeswalkers this permanent's controller controls survive zero loyalty.
    ControlledPlaneswalkersSurviveZeroLoyalty,
    /// Grant controlled planeswalkers the one-attacker restriction.
    ControlledPlaneswalkerAttackLimit,
    /// Only one creature may be declared attacking this source per combat.
    SourcePlaneswalkerAttackLimit,
    /// Its controller may activate loyalty abilities of this permanent twice each turn.
    SourceLoyaltyTwice,
    /// This permanent's controller may activate each controlled planeswalker's loyalty abilities twice.
    ControlledPlaneswalkerLoyaltyTwice,
    /// Its controller may activate this permanent's loyalty abilities at instant speed.
    SourceLoyaltyAtInstantSpeed,
    /// Effective on this exact permanent from its most recent entry until the end of that turn.
    SourceEntryTurnLoyaltyAtInstantSpeed,
    /// One continuous effect starts in layer six and modifies the same attackers in layer seven.
    ControlledAttackersWithoutSubtype {
        subtype: &'static str,
        keywords: Keywords,
        stats: Stats,
    },
    /// Grant to controlled creatures of this subtype with live Equipment attached.
    ControlledEquippedSubtypeKeywords {
        subtype: &'static str,
        keywords: Keywords,
    },
    /// Each other controlled permanent of this subtype has an instance of Riot.
    /// Give other controlled creatures of this subtype one Toxic instance each.
    OtherControlledSubtypeToxic {
        subtype: &'static str,
        amount: u32,
    },
    /// Give the exact attached creature one Toxic instance.
    AttachmentToxic(u32),
    ControlledToxicCreatureKeywords {
        condition: StatValue,
        keywords: Keywords,
    },
    GrantRiotToOtherControlledSubtype(&'static str),
    /// Live layer-six grant; virtual taps and control/subtype changes requalify recipients.
    ControlledUntappedSubtypeKeywords {
        subtype: &'static str,
        keywords: Keywords,
    },
    PlayerHexproof,
    /// Grant the current controller hexproof only during their own turn.
    PlayerHexproofOnYourTurn,
    OpponentsVentureOncePerTurn,
    AdditionalOwnedDungeonRoomTrigger,
    PlayerProtectionFromOpponents,
    /// The current controller has protection from this exact source's selected card name.
    PlayerProtectionFromChosenName,
    /// This permanent has protection from sources with the specified effective subtype.
    ProtectionFromSubtype(&'static str),
    /// The source must also be a creature at the relevant rules event.
    ProtectionFromCreatureSubtype(&'static str),
    /// Protection against the source's effective characteristics at each rules event.
    ProtectionFrom(ProtectionQuality),
    /// Grant a separate instance to the exact enchanted or equipped permanent.
    AttachmentProtectionFromSubtype(&'static str),
    /// Protection from each color with an exception for enchanting, but not Aura spell targets.
    AttachmentColorProtectionPreservingAuras,
    /// Other controlled permanents of this subtype have protection from the source subtype.
    OtherControlledSubtypeProtection {
        subtype: &'static str,
        from: &'static str,
    },
    ActivateControlledCreaturesAsHaste,
    PlayerHexproofIfSourceCounter {
        kind: CounterKind,
        minimum: u64,
    },
    /// Real immutable trigger template, present only on the harnessed source.
    HarnessedTrigger(u16),
    /// Grant this source a separate self-attack trigger while the condition holds.
    SourceConditionalAttackTrigger {
        condition: StatValue,
        ability: u16,
    },
    /// Grant this source a self-death or creature-death observer while its condition holds.
    SourceConditionalDeathTrigger {
        condition: StatValue,
        ability: u16,
    },
    /// The controller does not lose, without restricting other players from winning.
    CantLoseGame,
    /// Replace the controller's loss with exiling this permanent and setting starting life.
    ReplaceGameLossWithExileAndStartingLife,
    /// An emblem protects its controller while they control a planeswalker of this subtype.
    EmblemCantLoseGameAndOpponentsCantWinWhileControlsPlaneswalkerSubtype(&'static str),
    /// An emblem prohibits every opposing noncreature cast.
    EmblemOpponentsCannotCastNoncreatureSpells,
    CantLoseGameAndOpponentsCantWin,
    /// The controller does not lose the state-based action for life at or below zero.
    CantLoseFromNonpositiveLife,
    QualifiedHexproof(SourceCharacteristicFilter),
    /// This permanent cannot be the target of an ability from an artifact source
    /// controlled by an opponent; this is not hexproof and cannot be disabled as such.
    CannotBeTargetedByOpposingArtifactAbilities,
    /// Spells and abilities controlled by this permanent's controller may still target it.
    CannotBeTargetedByOpposingAbilities,
    /// Restrict the opposing spell itself, including Aura spells and multicolored spells.
    CannotBeTargetedByOpposingSpellsOfColors(u8),
    /// Opposing spells or opposing ability sources must have this color to target the permanent.
    CannotBeTargetedByOpposingSourcesWithoutColor(ChoiceColor),
    /// Any spell or ability source must have this color to target the permanent.
    CannotBeTargetedBySourcesWithoutColor(ChoiceColor),
    CannotBeBlockedByArtifactCreatures,
    CannotBlockArtifactCreatures,
    /// This source cannot block an attacker at or above the live power floor.
    CannotBlockAttackersWithPowerAtLeast(i128),
    /// Check the attacker's power only when declaring this source as a blocker.
    CannotBlockAttackersWithPowerAtMost(i128),
    /// Opposing creatures with even mana values cannot be declared as blockers.
    OpponentBlockersMustHaveOddManaValue,
    /// Opponents' creatures can be targeted through hexproof and their ward doesn't trigger.
    OpposingCreatureHexproofAndWardDisabled,
    /// Opponents and permanents they control can be targeted through hexproof.
    IgnoreOpposingHexproof,
    ControlledSpellsUncounterable(u16),
    /// Check the original caster and declared X. Copying a stack spell is not casting it.
    SpellsCastByControllerUncounterableAtLeast(u64),
    /// Reevaluate the actual spell on the stack at the counter event.
    ControlledKeywordSpellsUncounterable(Keywords),
    /// A rule restriction on explicit counters, independent of stack target legality.
    StackItemsCannotBeCountered,
    /// All spells, regardless of controller, cannot be countered.
    SpellsCannotBeCountered,
    /// Noncreature spells controlled by this source's controller cannot be countered.
    ControlledNoncreatureSpellsCannotBeCountered,
    /// Colored legendary spells you cast have this Web-slinging alternative.
    ColoredLegendaryWebSlinging(ManaCost),
    /// Each instance grants a distinct optional paired-tap copy cost.
    NoncreatureConspire,
    ConvokeCreatureSpells,
    ConvokeArtifactSpells,
    ConvokeNoncreatureSpells,
    ConvokeSpellsFromExile,
    ControlledSpellsCasualty {
        kinds: u16,
        minimum: u16,
    },
    LifeGainAdditional(u16),
    LifeGainDouble,
    OpponentLifeGainBecomesLoss,
    OpponentLifeLossDoubleOnOwnTurn,
    /// Replace a reduction to zero or less by transforming this source and
    /// setting its controller's life total. A failed transform loses the game.
    TransformOnLethalLifeLoss {
        life: u16,
    },
    /// Add to an opponent's positive mill event.
    OpponentMillAdditional(u16),
    /// The controller's first positive batch of coin flips comes up heads and is won.
    FirstCoinFlipsHeads,
    /// Each player skips extra turns when they would begin.
    SkipExtraTurns,
    CantGainLife,
    CantPayLifeForSpellsOrNonmanaAbilities,
    /// No player may pay life or sacrifice nonland permanents to cast spells or activate abilities.
    CantPayLifeOrSacrificeNonlandsForSpellsOrAbilities,
    OpponentsCantGainLife,
    EnchantedPlayerCantGainLife,
    EnchantedPlayerNonmanaNonloyaltyActivationsProhibited,
    DamageCantBePrevented,
    /// Combat damage from any source ignores prevention.
    CombatDamageCantBePrevented,
    /// Only combat damage assigned by creatures this provider's controller controls.
    ControlledCreatureCombatDamageCantBePrevented,
    /// This exact permanent keeps marked damage as the cleanup step removes other damage.
    RetainDamageDuringCleanup,
    /// This ability's controller keeps mana of the specified color at boundaries.
    RetainManaColor(ChoiceColor),
    /// This controller's mana that would expire becomes red.
    ExpiringManaBecomesRed,
    /// This controller's mana that would expire becomes black.
    ExpiringManaBecomesBlack,
    /// Convert only unspent mana this player would lose, retaining its spending rules.
    ExpiringManaBecomesColorless,
    NoMaximumHandSize,
    PlayersNoMaximumHandSize,
    MaximumHandSize(u16),
    /// Set the controller's maximum hand size to the live source counter count.
    MaximumHandSizeBySourceCounters(CounterKind),
    /// Increase or reduce the live maximum, following its current controller.
    AdjustMaximumHandSize {
        opponent: bool,
        amount: i16,
    },
    /// While the controller has at least this many card types in their graveyard,
    /// the opponent's maximum is the base minus the live count, floored at zero.
    OpponentMaximumHandSizeByGraveyardTypes {
        base: u16,
        minimum: u16,
    },
    AdditionalLandPlays(u16),
    /// Each player can play this many additional lands during their own turns.
    AdditionalLandPlaysForEachPlayer(u16),
    /// A live earlier-layer condition; allowance consumption stays turn-wide.
    ConditionalAdditionalLandPlays {
        condition: StatValue,
        amount: u16,
    },
    Changeling,
    /// A characteristic-defining ability that adds these creature subtypes in every zone.
    IntrinsicCreatureSubtypes(&'static [&'static str]),
    /// Predefined Cursed Role sets both axes in layer 7b.
    PredefinedRoleBase,
    RemoveAttachedAbilities,
    /// Remove all land subtypes from the exact attached permanent in layer four.
    ClearAttachedLandSubtypes,
    /// Clear land subtypes in layer four and abilities in layer six from
    /// opposing lands whose current name matches this source's entry choice.
    BlankOpposingNamedLands,
    /// All battlefield lands lose their nonmana abilities in layer six.
    LandsLoseNonmanaAbilities,
    /// Layer six of a continuous effect whose layer-seven recipients use the same live clause.
    RemoveLiveAbilities(LiveStaticEffect),
    RemoveAttachedKeywords(Keywords),
    /// Remove the listed abilities in layer six while an earlier-layer condition holds.
    RemoveAttachedKeywordsIf {
        condition: StatValue,
        keywords: Keywords,
    },
    AttachedUntap(UntapRestriction),
    /// Prevent counters on the enchanted/equipped permanent.
    AttachedCounterProhibition,
    /// Prevent counters on all permanents matching these card-type bits.
    CounterProhibition(u16),
    /// Matching permanents cannot receive this counter kind, regardless of the placer.
    PermanentCounterKindProhibition {
        kinds: u16,
        kind: crate::cards::CounterKind,
        relation: crate::cards::CastRelation,
    },
    /// Players matching this relation cannot receive the specified counter kind.
    PlayerCounterProhibition {
        kind: crate::cards::PlayerCounterKind,
        relation: crate::cards::CastRelation,
    },
    SelfUntap(UntapRestriction),
    /// Its current controller may omit this permanent from their untap action.
    MaySkipOwnUntap,
    /// Cap the number of permanents an opponent chooses to untap in their untap step.
    OpponentUntapStepLimit(u16),
    /// Include this permanent in the turn-based action on another player's turn.
    UntapDuringOtherUntapSteps,
    /// Include creatures this source's controller controls in other players' untap steps.
    UntapControlledCreaturesDuringOtherUntapSteps,
    /// Include both kinds in the same untap action, even if a permanent is both.
    UntapControlledCreaturesAndLandsDuringOtherUntapSteps,
    /// Sample controlled creatures with a +1/+1 counter at each other player's untap.
    UntapControlledCreaturesWithPlusOneCountersDuringOtherUntapSteps,
    UntapControlledPermanentsDuringOtherUntapSteps,
    DrawDuringOtherDrawSteps,
    /// Uses exact-object +1/+1 placement history for the source's current controller.
    SourcePlusOnePlacedKeywords(Keywords),
    /// Current matching recipients with exact +1/+1 placement history by this controller.
    PlusOnePlacedKeywords {
        filter: CountFilter,
        keywords: Keywords,
    },
    SourceCounterSubtype {
        kind: CounterKind,
        minimum: u64,
        subtype: &'static str,
        keywords: Keywords,
    },
    /// Add the creature card type and these creature subtypes to the source,
    /// retaining its other types. Pair a base setter in the same type-layer group.
    SourceAdditionalCreature {
        subtypes: &'static [&'static str],
        keywords: Keywords,
    },
    /// Add card types to this battlefield source while retaining its other characteristics.
    SourceAdditionalCardTypes(u16),
    /// While controlling enough enchantments, animate each other non-Aura enchantment
    /// and set its base power and toughness to its mana value.
    OtherNonAuraEnchantmentsBecomeCreatures {
        minimum: u16,
    },
    /// Add artifact and creature while controlling enough permanents with this name.
    SourceArtifactCreatureWhileControlNamed {
        name: &'static str,
        minimum: u16,
    },
    /// This source becomes a creature with these subtypes and keywords while it
    /// has the required counters, optionally only on its controller's turn. Its type change
    /// starts in layer four; the same ability's base stats are a separate
    /// BaseStatSetter fragment in its group.
    SourceCounterCreature {
        own_turn: bool,
        kind: CounterKind,
        minimum: u64,
        form: SourceCreatureForm,
        subtypes: &'static [&'static str],
        keywords: Keywords,
    },
    /// On celebration, replace creature subtypes and grant a battlefield activation
    /// and keywords to this source. Pair its base setter in the same type-layer group.
    SourceCelebrationCreatureForm {
        subtypes: &'static [&'static str],
        keywords: Keywords,
        activation: u16,
    },
    /// One source-local conditional effect may span type and stat layers.
    SourceGraveyardAllTypes {
        kind: u16,
        minimum: u16,
    },
    /// Replace creature subtypes while tapped, at this ability's existing timestamp.
    SourceTappedCreatureTypes(&'static [&'static str]),
    SourceControllerTurnCreatureTypes(&'static [&'static str]),
    AttachedSubtype(&'static str),
    AttachedLegendary,
    AttachedSnow,
    /// This Equipment can attach only to a creature at or above this live toughness.
    EquipmentRecipientToughnessAtLeast(i32),
    AttachmentStats(Stats),
    /// +1/+1 for each other creature the attachment controller controls
    /// that shares one or more creature types with the recipient.
    AttachmentBonusForSharedCreatureTypes,
    AttachmentKeywords(Keywords),
    /// Evaluate the earlier-layer condition for the attachment and its controller.
    AttachmentConditionalBonus {
        condition: StatValue,
        bonus: EquipmentSpec,
    },
    /// Give enchanted Equipment a static ability modifying the creature it equips.
    EnchantedEquipmentGrantsBonus(EquipmentSpec),
    /// The equipped creature has a static ability granting itself these keywords while untapped.
    EquippedCreatureGrantsSelfKeywordsWhileUntapped(Keywords),
    AttachmentEntryTurnKeywords(Keywords),
    AttachmentAttackingKeywords(Keywords),
    AttachedAttackerMustBeBlocked,
    /// Each creature able to block the bearer must do so.
    AttachedAttackerMustBeBlockedByAll,
    /// At least one blocker must have this creature type if able.
    AttachedAttackerMustBeBlockedByType(CreatureType),
    /// The attached creature cannot be blocked while it is the only attacker.
    AttachedCreatureUnblockableWhileAttackingAlone,
    /// No creature can block the equipped attacker while its current power is at most this amount.
    AttachedCreatureUnblockableWithPowerAtMost(i128),
    /// The bearer can't be blocked by creatures matching all these characteristics.
    AttachedForbiddenBlocker(&'static [TargetPredicate]),
    /// A rule imposed by the attachment, retained if the bearer loses abilities.
    AttachmentRule(Keywords),
    /// Stable index into the granting definition's immutable trigger array.
    AttachmentTrigger(u16),
    /// Grant the indexed trigger to the attached permanent while this condition holds.
    AttachmentConditionalTrigger {
        condition: StatValue,
        ability: u16,
    },
    /// The attached permanent's controller may privately view their library top.
    AttachmentLookAtLibraryTop,
    /// The recipient's owner must control the source. The recipient's
    /// controller, including an opponent, controls the granted trigger.
    OwnedCommanderCreatureTrigger {
        ability: u16,
    },
    /// Each matching creature owns the indexed granted trigger template.
    /// Scope is evaluated in layer six. Cast triggers sample the committed
    /// battlefield; departure triggers retain the pre-move instance.
    ControlledCreatureTrigger {
        ability: u16,
        other: bool,
        nontoken: bool,
    },
    /// Each controlled permanent with both the artifact and creature types
    /// owns this indexed trigger in layer six, including artifact tokens.
    ControlledArtifactCreatureTrigger {
        ability: u16,
    },
    /// Other controlled creatures with any listed color gain the self-tap trigger.
    OtherControlledColoredCreatureTapTrigger {
        colors: u8,
        ability: u16,
    },
    /// Each controlled creature of this subtype owns the indexed self-entry trigger.
    ControlledCreatureSubtypeEntryTrigger {
        subtype: &'static str,
        ability: u16,
    },
    /// Each controlled creature of this subtype owns the indexed attack trigger.
    ControlledCreatureSubtypeAttackTrigger {
        subtype: &'static str,
        ability: u16,
    },
    /// A creature controlled by an opponent owns the indexed self-target trigger.
    OpposingCreatureTargetTrigger {
        ability: u16,
    },
    /// Each controlled permanent of this subtype owns the indexed cast trigger.
    ControlledSubtypeCastTrigger {
        ability: u16,
        other: bool,
        subtype: &'static str,
    },
    /// A separate Ward instance on this exact permanent while its condition holds.
    SourceConditionalWard {
        condition: StatValue,
        ability: u16,
    },
    /// A real Ward instance granted by a live conditional static ability.
    ConditionalWard {
        condition: StatValue,
        filter: CountFilter,
        ability: u16,
    },
    /// Grant one instance of the indexed ward to each matching controlled permanent.
    ControlledPermanentWard {
        filter: ControlledPermanentFilter,
        other: bool,
        ability: u16,
    },
    /// Grant the indexed ward to controlled permanents with at least one counter of any kind.
    CounterBearingPermanentWard {
        condition: StatValue,
        ability: u16,
    },
    /// During the provider's turn, grant both abilities to it and controlled creatures of these kinds.
    OwnTurnSourceAndKindCreatureWard {
        kinds: u16,
        keywords: Keywords,
        ward: u16,
    },
    /// Grant keywords and one indexed ward to each matching back-face-up permanent.
    ControlledTransformedKeywordsAndWard {
        other: bool,
        keywords: Keywords,
        ward: u16,
    },
    /// Grant a creature the indexed ordinary activation template. Tapping the
    /// distinct attachment is an additional cost only when printed explicitly.
    AttachmentActivation {
        ability: u16,
        tap_attachment: bool,
    },
    /// Grant this activation only while the attachment satisfies the condition.
    AttachmentConditionalActivation {
        ability: u16,
        condition: StatValue,
    },
    /// Give each other enchantment the indexed step trigger.
    OtherEnchantmentStepTrigger(u16),
    /// Grant the exact attached permanent an indexed tap mana ability with its printed costs.
    AttachmentManaActivation(u16),
    /// A tap ability on the exact attached object. Zero accepts any kind.
    AttachmentMana {
        kinds: u16,
        sacrifice: bool,
        production: ManaProduction,
    },
    /// A separate tap ability on each matching permanent while the source condition holds.
    TapMana {
        recipients: ManaRecipients,
        condition: Option<StatValue>,
        production: ManaProduction,
    },
    /// Other controlled permanents of this subtype gain the indexed mana ability.
    OtherControlledSubtypeTapManaActivation {
        subtype: &'static str,
        ability: u16,
    },
    /// In layer four add Food to controlled artifacts. In layer six grant them
    /// this indexed activation template as part of the same continuous effect.
    ControlledArtifactFood(u16),
    /// In layer four add the artifact type and Food subtype to every other
    /// creature. In layer six grant each the indexed activation template.
    OtherCreaturesFood(u16),
    /// In layer six grant this indexed activation to controlled artifacts.
    ControlledArtifactActivation(u16),
    /// In layer six, grant this indexed nonmana activation to controlled lands.
    ControlledLandActivation(u16),
    /// The provider's controller owns the artifact card in their graveyard.
    GraveyardArtifactActivation(u16),
    /// Grant the indexed scavenge template at each owned graveyard creature card's own mana cost.
    GraveyardCreatureScavenge(u16),
    /// Grant a hand-origin activated ability to creature cards in your hand.
    HandCreatureActivation(u16),
    /// Grant a nonmana activation to every creature this provider controls.
    ControlledCreatureActivation(u16),
    /// A layer-six dependency on the recipient's effective abilities.
    ControlledCreatureKeywordActivation {
        keyword: Keywords,
        ability: u16,
    },
    ControlledCreatureKeywordGrant {
        keyword: Keywords,
        grant: Keywords,
    },
    /// Grant an ability to other controlled creatures with the specified live keyword.
    OtherControlledCreatureKeywordGrant {
        keyword: Keywords,
        grant: Keywords,
    },
    /// One grant to each matching controlled permanent in the subtype union.
    ControlledSubtypeUnionKeywords {
        subtypes: &'static [&'static str],
        creature_only: bool,
        legendary: bool,
        other: bool,
        keywords: Keywords,
    },
    /// Layer six gives each controlled permanent of this subtype an indexed activation.
    ControlledSubtypeActivation {
        subtype: &'static str,
        ability: u16,
    },
    /// Grant an activation to matching permanents on one or both sides. Evaluate
    /// the condition on the provider and the type restrictions on the recipient.
    SubtypeActivation {
        subtype: &'static str,
        creatures_only: bool,
        controlled_only: bool,
        condition: StatValue,
        ability: u16,
    },
    /// In layer six, grant this indexed nonmana activation to controlled nontoken creatures.
    ControlledNontokenCreatureActivation(u16),
    /// Grant the provider's activation template to its controller's face-down creatures.
    ControlledFaceDownCreatureActivation(u16),
    KeywordGrant(KeywordGrant),
    /// Opposing creatures lose these abilities and cannot have or gain them.
    OpposingCreatureKeywordProhibition(Keywords),
    StaticRuleGrant(KeywordGrant),
    /// A removable ability such as trample.
    CounterKeywords(CounterGrant),
    /// A direct restriction such as a limit on the number of blockers.
    CounterRule(CounterGrant),
    /// Choose the live layer-seven modifier using the recipient's current tap status.
    CreatureGroupTapStateBonus {
        filters: &'static [CreatureFilter],
        tapped: Stats,
        untapped: Stats,
    },
    /// One layer-7c effect applies once to the union of its live creature groups.
    CreatureGroupBonus {
        filters: &'static [CreatureFilter],
        stats: Stats,
    },
    /// A live creature anthem using the recipient's effective mana value.
    ControlledCreaturesWithManaValueAtMostBonus {
        maximum: u64,
        stats: Stats,
    },
    ControlledCreaturesWithCounterBonus {
        kind: CounterKind,
        stats: Stats,
    },
    /// A layer-7c bonus determined by face-down status, regardless of the hidden face.
    ControlledFaceDownCreatureBonus(Stats),
    /// Evaluate the same quantity separately for each matching creature.
    CreatureGroupRecipientScaling {
        filters: &'static [CreatureFilter],
        value: StatValue,
        stats: Stats,
    },
    /// Evaluate the quantity on the provider once for the union of its groups.
    CreatureGroupScaling {
        filters: &'static [CreatureFilter],
        value: StatValue,
        stats: Stats,
    },
    /// Each controlled creature without the specified subtype gets +1/+1 per
    /// effective creature subtype, up to the cap.
    ControlledCreatureBonusPerSubtype {
        exclude: &'static str,
        maximum: u8,
    },
    /// A layer-7c bonus to the source controller's current legendary creatures.
    ControlledLegendaryCreatureBonus(Stats),
    /// Each controlled legendary creature counts all the others, excluding itself.
    ControlledLegendaryCreatureBonusPerOther(Stats),
    /// A layer-7c bonus to other legendary creatures controlled by this source's controller.
    OtherControlledLegendaryCreatureBonus(Stats),
    /// A layer-7c bonus to other creatures of this controller with no effective colors.
    OtherControlledColorlessCreatureBonus(Stats),
    /// A layer-7c bonus to the source controller's multicolored creatures.
    ControlledMulticoloredCreatureBonus {
        other: bool,
        stats: Stats,
    },
    /// Each controlled nontoken creature gets +1/+1 per other controlled creature sharing a name.
    NontokenCreatureBonusPerSameName,
    /// A layer-7c bonus to controlled legendary creatures, scaled by a live quantity.
    ControlledLegendaryCreatureScaling {
        value: StatValue,
        stats: Stats,
    },
    ScalingModifier(ScalingModifier),
    /// One union effect: Skeletons and other Zombies, never twice for changeling.
    DeathBaronLord,
    DynamicStats(DynamicStats),
    BaseStatSetter(BaseStatSetter),
    LiveBase(u16, LiveStaticEffect),
    LiveBonus(u16, LiveStaticEffect),
    LiveKeywords(u16, LiveStaticEffect),
    LiveBlockRestriction(u16, LiveStaticEffect),
    /// The ordinal is the printed ability identity stored in replacement
    /// choices. It must match traversal order, including identical effects.
    Replacement(u16, ReplacementSpec),
    CastTiming(CastFilter),
    CostReduction(SpellReduction),
    /// Generic reduction for plotting a card from hand.
    PlotCostReduction(u32),
    /// The controller can foretell during any turn and pays less for the special action.
    ForetellAnyTurnWithReduction(u32),
    /// Nonland cards without foretell in this controller's hand gain it.
    HandNonlandsGainForetell {
        generic_reduction: u32,
    },
    RoomUnlockReduction(u32),
    /// Generic reduction for equip activations targeting this exact permanent.
    EquipTargetReduction(u32),
    /// Generic reduction for a controlled Equipment's activation targeting this permanent.
    EquipmentAbilityTargetReduction(u32),
    /// Generic reduction for equip activations of other Equipment by this source's controller.
    OtherEquipActivationReduction(u32),
    /// Reduce the generic equip cost while this provider meets its condition.
    EquipActivationReductionIf {
        amount: u32,
        condition: StatValue,
    },
    /// With at least this many cards in hand, the controller may waive cycling mana.
    CyclingZeroManaAtHandSize(u16),
    /// Optional replacement of the first equip activation's whole cost.
    FirstEquipZeroCost {
        condition: StatValue,
    },
    TargetCostReduction(TargetSpellReduction),
    CombatRestriction(CombatRestriction),
    /// The source cannot be the sole declared attacker; blocking is unrestricted.
    CantAttackAlone,
    /// This source may be the only creature declared attacking.
    CanAttackOnlyAlone,
    /// Optional additional +1/+1 counter on entry. No blocking while one is present.
    Unleash,
    /// The defending player must control an enchantment or an enchanted permanent.
    AttackRequiresDefenderEnchantment,
    /// The defending player must control a land of this basic land type.
    AttackRequiresDefenderLandType(BasicLandType),
    /// Applies to a declaration, never to a creature put into play attacking.
    CannotAttackDuringExtraTurns,
    /// The source cannot be the sole declared blocking creature.
    CantBlockAlone,
    /// Source attacks every combat when independently able to attack.
    AttacksEachCombat,
    /// Source must attack unless the live controller condition holds.
    AttacksEachCombatUnless(StatValue),
    /// Controlled creatures lacking the specified subtype cannot attack.
    ControlledAttacksRequireSubtype(&'static str),
    BlocksEachCombat,
    /// Each creature able to block this source has a separate requirement to do so.
    MustBeBlockedByAll,
    /// Blocking is optional, but the whole defending army must participate.
    MustBeBlockedByEachDefenderOrNone,
    ControlledSubtypeAttacksEachCombat(&'static str),
    OtherControlledSubtypeAttacksEachCombat(&'static str),
    /// Creatures controlled by this permanent's controller attack each combat if able.
    ControlledCreaturesAttackEachCombat,
    /// Flying creatures cannot attack this controller or block their creatures.
    FlyingCombatRestriction,
    /// Flying creatures cannot attack this controller or their planeswalkers.
    FlyingCannotAttackControllerOrPlaneswalkers,
    /// Every attacking creature must have flying or islandwalk.
    AttackersRequireFlyingOrIslandwalk,
    /// Landwalk checks the defending player's current lands on declaration of blockers.
    Landwalk(BasicLandType),
    /// This creature can be blocked only by artifact creatures or creatures sharing a color.
    Intimidate,
    /// A layer-six grant to the current bearer, removable with its abilities.
    AttachedIntimidate,
    /// Creatures enchanted by an Aura you control cannot attack you or your planeswalkers.
    AuraEnchantedCantAttackController,
    /// The source's evasion ability excludes blockers with an effective subtype.
    CannotBeBlockedBySubtype(&'static str),
    /// The source can block or be blocked only by creatures of this effective subtype.
    CanOnlyBlockOrBeBlockedBySubtype(&'static str),
    ControlledSubtypeCannotBeBlockedByKeyword {
        subtype: &'static str,
        blocker_keyword: Keywords,
    },
    /// An attacker with any listed subtype may be blocked only by a member of this group.
    ControlledSubtypesBlockedOnlyByGroup(&'static [&'static str]),
    ControlledSubtypeCannotBeBlockedBySubtype {
        attacker: &'static str,
        blocker: &'static str,
    },
    SubtypeCannotBeBlockedBySubtype {
        attacker: &'static str,
        blocker: &'static str,
    },
    ControlledPermanentsIgnoreLegendRule,
    /// The legend rule ignores controlled permanents with this subtype.
    ControlledSubtypeIgnoresLegendRule(&'static str),
    /// Rules restriction evaluated after all derived power modifications.
    CannotBeBlockedIfSourcePowerAtMost(i128),
    CannotBeBlockedAfterHistoricCast,
    CannotBeBlockedByCreaturesWithLessPower,
    CannotBeBlockedByNamelessCreatures,
    CannotBeBlockedByEnchantedOrEnchantmentCreatures,
    CannotBeBlockedByCreaturesWithPowerAtLeast(i128),
    CannotBeBlockedByCreaturesWithPowerAtMost(i128),
    CannotBeBlockedByCreaturesWithPowerBelow(StatValue),
    /// Block restriction supplied by this attachment; the bearer need not retain abilities.
    AttachedCannotBeBlockedByPowerAtLeast(i128),
    /// This attachment prevents all combat damage dealt by its bearer.
    PreventAttachedCombatDamage,
    /// Prevent all preventable damage dealt by the attached permanent.
    PreventDamageByAttached,
    /// Prevent damage dealt by the bearer while it lacks every listed card type.
    PreventDamageByAttachedUnlessKinds(u16),
    /// Prevent all preventable damage dealt to the attached permanent.
    PreventDamageToAttached,
    CannotBeBlockedByCreaturesWithKeyword(Keywords),
    CannotBeBlockedByCreaturesOfColor(u8),
    OnlyBlockedByCreaturesOfSubtype(&'static str),
    /// This attacker can't be blocked by creatures matching all these characteristics.
    ForbiddenBlocker(&'static [TargetPredicate]),
    /// This permanent can block only attacking creatures with flying.
    CanBlockOnlyFlying,
    /// This permanent can block attackers of the specified subtype as though it had reach.
    CanBlockSubtypeAsThoughReach(&'static str),
    /// This attachment restricts its bearer to blocking attacking creatures with flying.
    AttachedCanBlockOnlyFlying,
    /// Controlled creatures meeting either live stat bound cannot be blocked.
    ControlledCreaturesCannotBeBlockedIfPowerOrToughnessAtMost(i128),
    /// A source-owned blocking restriction on controlled creatures with +1/+1 counters.
    ControlledCreaturesWithPlusOneCountersCannotBeBlocked,
    ControlledCreaturesWithPowerAtLeastMaxOneBlocker(i128),
    /// A controlled attacker and its proposed blocker must both meet these
    /// effective power bounds for the restriction to apply.
    ControlledCreaturesCannotBeBlockedByPower {
        attacker_maximum: i128,
        blocker_minimum: i128,
    },
    EntryTriggerSuppression(u16),
    /// A creature dying cannot cause abilities to trigger (CR 603.10a).
    CreatureDeathTriggerSuppression,
    /// Permanents entering cannot cause opposing permanents' abilities to trigger.
    OpponentPermanentEntryTriggersProhibited,
    /// Artifacts or creatures entering cause controlled permanents to trigger an additional time.
    AdditionalArtifactOrCreatureEntryTriggers,
    OpponentEntryTapped(u16),
    /// Creatures enter tapped for either player unless they have this subtype.
    CreaturesEnterTappedExceptSubtype(&'static str),
    /// Effective creatures entering under the enchanted player’s control enter tapped.
    EnchantedPlayerCreaturesEnterTapped,
    ControlledEntryUntapped(u16),
    /// Controlled creatures enter tapped and attacking while you control an attacker.
    ControlledCreatureEntryTappedAttacking,
    StaticCastRestriction(u8),
}

impl StaticAbilityFragment {
    #[doc(hidden)]
    pub fn inherits_activations(&self) -> bool {
        matches!(
            self,
            Self::InheritControlledCreatureActivations
                | Self::InheritLibraryTopActivations(_)
                | Self::InheritOtherPlaneswalkerLoyaltyAbilities
                | Self::InheritOpposingCreatureActivationsWithAnyColor
                | Self::InheritChosenPermanentNonloyaltyActivationsWithAnyColor
        )
    }

    pub const ATTACHED_CANT_ATTACK_OR_BLOCK: Self = Self::CombatRestriction(CombatRestriction {
        subject: Subject::Attached,
        attack: true,
        block: true,
        unless: None,
    });
    pub const ATTACHED_CANT_ATTACK: Self = Self::CombatRestriction(CombatRestriction {
        subject: Subject::Attached,
        attack: true,
        block: false,
        unless: None,
    });
    pub const ATTACHED_CANT_BLOCK: Self = Self::CombatRestriction(CombatRestriction {
        subject: Subject::Attached,
        attack: false,
        block: true,
        unless: None,
    });

    pub const fn attachment_stats(power: i128, toughness: i128) -> Self {
        Self::AttachmentStats(Stats { power, toughness })
    }

    #[doc(hidden)]
    pub fn controlled_subtype_mana_template(
        self,
        provider: Card,
        other: bool,
    ) -> Option<(&'static str, u16)> {
        match self {
            Self::OtherControlledSubtypeTapManaActivation { subtype, ability } if other => {
                Some((subtype, ability))
            }
            Self::ControlledSubtypeActivation { subtype, ability }
            | Self::SubtypeActivation {
                subtype, ability, ..
            } if provider.activation(ability).mana_production().is_some() => {
                Some((subtype, ability))
            }
            _ => None,
        }
    }
    #[doc(hidden)]
    pub fn controlled_subtype_entry_counters(
        self,
        opponent_lost_life: impl FnOnce() -> bool,
    ) -> Option<(&'static str, CounterKind, u64, bool)> {
        match self {
            Self::ControlledSubtypeEntryCounters {
                subtype,
                kind,
                amount,
            } => Some((subtype, kind, amount, false)),
            Self::OtherSubtypeEntryCountersAfterOpponentLifeLoss {
                subtype,
                kind,
                amount,
            } if opponent_lost_life() => Some((subtype, kind, amount, true)),
            _ => None,
        }
    }

    pub const fn tap_mana(recipients: ManaRecipients, production: ManaProduction) -> Self {
        Self::TapMana {
            recipients,
            condition: None,
            production,
        }
    }

    pub const fn attached_mana(kinds: u16, production: ManaProduction) -> Self {
        Self::AttachmentMana {
            kinds,
            sacrifice: false,
            production,
        }
    }

    #[doc(hidden)]
    pub fn attachment_mana(self) -> Option<ManaProduction> {
        match self {
            Self::AttachmentMana { production, .. } => Some(production),
            _ => None,
        }
    }
}

/// An immutable named creature subtype or the exact source’s as-entry choice.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreatureSubtypeGrant {
    Named(&'static str),
    OtherNamed(&'static str),
    Chosen,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UntapRestriction {
    All,
    ControllerStep,
    ControllerStepUnless(StatValue),
    ControllerStepIf(StatValue),
}

/// One printed Aura effect, shared across its earlier characteristic layers.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug)]
pub enum PermanentForm {
    /// Replace only creature subtypes while retaining all card types and, for
    /// an empty color list, the existing colors.
    Preserve,
    /// Retain card types but set colors, including an explicit colorless result.
    PreserveWithColors,
    Creature,
    Land,
    /// Set enchantment as the only card type, preserving its existing subtypes and colors.
    Enchantment,
    /// Replace card types with artifact and add Food, keeping artifact subtypes.
    FoodArtifact,
    /// Become an artifact with only the Treasure subtype; retain existing colors.
    TreasureArtifact,
    /// Add creature type without removing other card or creature types.
    AddCreature,
    /// Add creature type only while the attached permanent has the Vehicle subtype.
    AddCreatureIfVehicle,
    /// Add creature and remove planeswalker without changing other types.
    CreatureWithoutPlaneswalker,
    /// Add creature subtypes without changing card types or colors.
    AddCreatureSubtypes,
    /// Add the listed creature subtypes and colors, preserving existing colors.
    AddCreatureSubtypesAndColors,
    /// Add the given card types and the named creature subtypes.
    AddCardTypes(u16),
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug)]
pub enum SourceCreatureForm {
    /// Set the card type and creature subtypes for a plain creature form.
    Creature,
    /// Becoming an artifact creature retains other card types (CR 205.1b).
    ArtifactCreature,
    /// Add only the creature type, as a Station threshold does (CR 721.2b).
    AddCreature,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug)]
pub struct AttachedCharacteristics {
    pub name: Option<&'static str>,
    pub form: PermanentForm,
    pub creature_types: &'static [&'static str],
    pub colors: &'static [ChoiceColor],
    pub base: Option<(i128, i128)>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManaRecipients {
    Source,
    Controlled(u16),
    OtherControlled,
    OtherControlledLegendaryCreatures,
    ControlledTokens(u16),
    ControlledCreaturesWithCounter(Option<CounterKind>),
    ControlledSubtype(&'static str),
    ControlledKindOrSubtype { kinds: u16, subtype: &'static str },
    ControlledKindAndSubtype { kinds: u16, subtype: &'static str },
    NamedLands,
    OpposingNamedLands,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimationTypeMode {
    AddCreature,
    AddCreatureWithoutEquipment,
    AddCreatureWithManaValueBase,
    /// Always change types. Test the exception in layer 7b when setting base stats.
    AddCreatureWithBaseExceptSubtype(&'static str),
    AddCreatureAndLand,
    PreserveCardTypes,
    ReplaceWithCreature,
    AddLegendary,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimationDuration {
    EndOfTurn,
    Permanent,
}
/// Layer-four and layer-five additions to the same exact permanent.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CharacteristicAddition {
    pub card_types: u16,
    pub creature_types: &'static [&'static str],
    pub colors: u8,
    pub duration: AnimationDuration,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimationCreatureTypes {
    Unchanged,
    Named(&'static [&'static str]),
    /// Add creature types while retaining existing subtypes.
    Additional(&'static [&'static str]),
    All,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AnimationSpec {
    pub artifact: bool,
    pub creature_types: AnimationCreatureTypes,
    pub base: Option<(i128, i128)>,
    pub keywords: Keywords,
    pub duration: AnimationDuration,
}

impl AnimationSpec {
    /// Leave subtypes and base stats alone unless the effect specifies them.
    pub const UNTIL_END_OF_TURN: Self = Self {
        artifact: false,
        creature_types: AnimationCreatureTypes::Unchanged,
        base: None,
        keywords: Keywords::NONE,
        duration: AnimationDuration::EndOfTurn,
    };
    pub const PERMANENT: Self = Self {
        duration: AnimationDuration::Permanent,
        ..Self::UNTIL_END_OF_TURN
    };

    /// “Becomes an artifact creature” uses the Vehicle's own power and toughness.
    pub const fn artifact(duration: AnimationDuration) -> Self {
        Self {
            artifact: true,
            duration,
            ..Self::UNTIL_END_OF_TURN
        }
    }
}
