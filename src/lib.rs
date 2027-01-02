//! Deterministic in-process Magic engine. Consumers need only this crate.
mod catalogue;
mod ffi;

// Keep the planner's runtime types out of the card definition dependency graph.
// SAFETY: this assembly supplies the sole immutable Planner expected by core.
#[unsafe(export_name = "__rustmage_funding_v1_0_1_0")]
static LINKED_PLANNER: rustmage_core::engine::funding::planner::Planner = rustmage_funding::PLANNER;

pub use cards::{
    BasicLandType, CREATURE_TYPES, Card, CardInfo, ChoiceColor, CounterKind, Counters,
    CreatureType, DayNight, EffectChoiceKind, EmblemInfo, EntryChoiceKind, EntryChoiceValue,
    GiftKind, Keywords, LiveStatCondition, LiveStatRecipients, LiveStatValue, LiveStaticEffect,
    Mana, ManaCost, ManaRetention, MilledDestination, MilledFilter, NoncreatureCardType,
    PlaneswalkerType, PlayerCounterKind, PlayerCounterSplit, PlayerCounters, RecoveryFilter,
    SearchDestination, SearchFilter, TokenInfo, TurnCallbackEvent, is_creature_type,
};
pub use catalogue::CATALOGUE_VERSION;
use rustmage_core::cards;
pub use rustmage_core::cards::{RetainedCopyActivation, RoomDoor, SplitHalf};
pub use rustmage_core::draft;
pub use rustmage_core::engine::ActivationTapPaymentView;
pub use rustmage_core::engine::AdditionalCostRoute;
pub use rustmage_core::engine::AuraPlayerAttachmentView;
pub use rustmage_core::engine::ChosenCreatureLinkView;
pub use rustmage_core::engine::CombinedSearchSource;
pub use rustmage_core::engine::FaceDownCause;
pub use rustmage_core::engine::FaceDownExileCountersView;
pub use rustmage_core::engine::IncarnationTriggerUse;
pub use rustmage_core::engine::InheritedAbilityView;
pub use rustmage_core::engine::LinkedCardName;
pub use rustmage_core::engine::NongenericPaymentConstraint;
pub use rustmage_core::engine::OwnerCastProhibitionView;
pub use rustmage_core::engine::StackPaymentView;
pub use rustmage_core::engine::combat_allocations::{
    BlockerPowerLimitView, PlayerCombatDamageView,
};
pub use rustmage_core::engine::effect_choices::PowerDifferenceView;
pub use rustmage_core::engine::exhaust::GrantedExhaustUseView;
pub use rustmage_core::engine::replacements::CreatureDamageShieldView;
pub use rustmage_core::engine::return_links::PlayerDamageShieldView;
pub use rustmage_core::engine::temporary_copy::RetainedActivationOrigin;
pub use rustmage_core::engine::turn_cast_grants::{
    ColoredSpellReductionView, KindSpellReductionView, NextSubtypeSpellReductionView,
};
pub use rustmage_core::engine::{
    AbilityAvailabilityView, AbilityResolutionView, AbilitySourceTimestampView, Action,
    ActivationCostRoute, AdditionalCostView, AdditionalEndStepsView, AdventurePermission,
    AnimationView, AttachmentTriggerView, AttackDeclaration, AttackPaymentView, AuraAttachmentView,
    AuraEntryView, BaseStatsEffectView, BattlefieldPile, BattlefieldPilesView, BlockPaymentView,
    BorrowedAbilityView, BoundTarget, CardId, CascadeView, CastCostClause, CastCostRow,
    CastCostTransaction, CastCreatureSubjectsView, CastEntryCounterView, CastFace, CastInfo,
    CastMethod, CastPaymentEvent, CasualtyDeclaration, CasualtyGrant, CombatDamagePlayerView,
    CombatDefender, Config, ConniveChoiceView, ConniverView, ConspireDeclaration, ConspireGrant,
    ControlledPlayer, ConvokeChoiceView, ConvokeContribution, ConvokePaymentView, CopyDeadline,
    CopyEvent, CopyExceptions, CopyLayerView, CopyOverrides, CopyRecipe, CopyTypes,
    CounterPlacementHistoryView, CounterRemovalDomain, CreatedTokenChoiceView,
    CreatureCombatEventView, CreatureComparisonFacts, CreatureDamageHistoryView,
    CreatureEntryHistoryView, CreatureTypeChoiceView, CrewChoiceView, CrewContext, CrewHistory,
    DamageAssignmentRange, DamageEvent, DamageEventOrderView, DamageFacts, DamagePreventionKind,
    DamagePreventionView, DamageReceivedView, DamageSource, DamageTriggerView, DeckRules,
    DeclaredAttackHistoryView, DefilerOffer, DelayedReturnView, DelayedSacrificeView,
    DelayedTargetTriggerView, DelayedWarpExileView, DiscardTriggerView, DrawReplacementView,
    DrawTriggerView, DreamExileView, EarthbendReturnView, EffectChoiceView, EmbalmAbilityView,
    EndureChoiceView, EnlistChoiceView, EntryBatchCopyView, EntryChoiceView, EntryCopyChoiceView,
    EntryDevourChoiceView, EntryExileChoiceView, EntryLifeSelection, EntryLifeView,
    EntryRiotChoiceView, EntryTapEffect, EntryTapKind, EntryTapView, EntryTimestampObjectView,
    EntryTimestampView, EntryTransformChoiceView, EntryTributeChoiceView, EntryUnleashChoiceView,
    EquipmentAttachmentView, Error, EventObjectFacts, EventObjectView, EvidenceEventView,
    EvidenceView, ExertionView, ExileDeathReplacementView, ExileLink, ExilePlayExpiry,
    ExilePlayPermission, ExploreChoiceView, ExploreEventView, ExplorerView, ExtraTurnView,
    FaceDownPermanentView, FaceUpPaymentView, FaceView, ForageRoute, ForageView, Game, GiftContext,
    GiftDeclaration, GrantedAbilityView, GrantedStaticRule, GrantedSubtypes,
    GraveyardBorrowedAbilityView, GraveyardCastKind, GraveyardCastPermissionView, GraveyardTypeUse,
    HandChoiceKind, HandChoiceView, HandDeploymentView, HandLibrarySearchView, HandSizeSourceView,
    HandSizeTimelineView, ImproviseChoiceView, KeepTypesView, KeywordChoiceView,
    KeywordEffectOrigin, KeywordEffectView, LegalActionSpace, LegendGroupView, LibraryCastLookView,
    LibraryChoiceView, LibraryDestination, LibraryPile, LibraryPilesView, LibraryRevealEvent,
    LibrarySelectionView, LibraryTopCastPermission, LibraryTopCastUse, LifeTriggerView,
    LinkedExileView, LinkedFreeCastApprovalView, LinkedFreeCastUseView, LiveStaticSourceView,
    MainPhaseCombatView, ManaAnnouncementView, ManaCopySource, ManaLotSpendRange, ManaLotView,
    ManaPaymentDomain, ManaRestrictionView, ManaRollbackView, ManaSpellBonusView, ManaTapBonus,
    ManaValueGuessView, ManaValueParity, ManifestChoiceView, ManifestDreadEvent,
    MilledSelectionView, MiracleChoiceView, MobilizeChoiceView, ModalHistoryView, ModeChoiceView,
    NextTurnControlExpiry, OBSERVATION_SCHEMA, ObjectRef, ObjectView, Observation,
    OptionalSearchSequence, Outcome, OutsideEntryDestination, OutsideEntryProviderView,
    OutsideEntryReplacementView, OutsideEntrySelfEffectView, OutsideGameConfig, OutsideGameMode,
    OwnTurnDeadline, PaidAdditionalCostView, PaidGraveyardCastPermission, ParadigmView,
    PaymentRequestView, PendingPaymentView, PermanentDamageHistoryView, Player,
    PlayerCastGrantsView, PlayerControlView, PlayerCounterAmountView, PlayerCounterChoiceView,
    PlayerCounterPlacementView, PlayerCounterRemovalDomain, PlayerView, PlotPaymentView,
    PlottedCard, PowerUpUseView, PreparationView, PreviousCreatureEntries,
    ProliferateReplacementView, RecoveryChoiceView, ReflexiveSubjectView, ReplacementChoiceView,
    ReplacementEffectView, ResolutionCostView, ResolutionFreeCasts, ResolutionPaidCast,
    ResolutionPaymentView, ResolvedAbilityModificationView, ResolvedSpellNameView,
    ResolvedStatSubjectView, RetargetView, ReturnCardView, ReturnLinkView, RevealedLibraryCard,
    RoleGroupView, RoleTimestampView, RoomChange, RoomChoiceView, RoomDoors, RoomOperation,
    RoomUnlockPaymentView, SacrificePilesView, SaddleChoiceView, ScheduledCombatPosition,
    ScheduledCombatTriggerView, SearchChoiceView, SearchDestinationChoiceView,
    SearchDistributionView, SelfGrantedAbilityKind, SelfGrantedAbilityView,
    SelfGrantedActivationContext, SelfPlayerCounterReplacement, Snapshot, SnowPaymentConstraint,
    SourceCounterChoiceView, SourceCounterPaymentView, SourceCounterQuantityView, SourceLessRule,
    SourceLinkedEffectKind, SourceLinkedEffectView, SourceQuantityView, SpellCharacteristicsView,
    SpellCostChoiceView, SpellView, StackKind, StackLink, StackSourceView, Step, Target,
    TargetAllocation, TargetAmountChoiceView, TargetCounterRemovalView, TargetLibraryMovement,
    TargetLibraryView, TargetPlayerCounterRemovalView, TeamworkChoiceView, TemporaryAbilityView,
    TemporaryControlView, TemporaryCopyView, TokenGroupView, TriggerSourceMoveView, TriggerUse,
    TurnCallbackView, TurnFactsView, TurnScheduleView, UntilNextTurnStatsView, WarpedCard,
    WaterbendChoiceView, WebSlingingOrigin, XChoiceView, XInterval, Zone, ZoneChange,
    ZoneReplacementChoiceView, ZoneReplacementKind, ZoneReplacementPickView, ZoneRevealView,
    ZoneSearchView,
};
pub use rustmage_core::engine::{
    AttemptOutcome, AttemptOutcomeView, AttemptStage, AttemptView, ManaPaymentAction,
    ManaPaymentChoice,
};
pub use rustmage_core::engine::{AutoTapFollowUp, AutoTapOptions, AutoTapResult, AutoTapStatus};
pub use rustmage_core::engine::{
    ControlledDamageDoublerView, CopiedSagaLoreView, DamageDoublerView, LifeGainReplacement,
    LifeGainReplacementChoice, LifeGainReplacementEffect, ManaCombinationChoiceView,
    ManaSplitChoiceView, MeldDepartureOrder, MeldOrderingChoice, MeldedPermanentView,
    NoncombatDamageIncreaseView, PlayerOrBattleDamageIncreaseView,
};
pub use rustmage_core::engine::{
    DecisionEvidence, DecisionKind, ForkError, Hypothesis, SEARCH_POSITION_VERSION, SearchGame,
    SearchPosition, SearchReplay, SearchSnapshot,
};
pub use rustmage_core::engine::{
    ExileZeroOrigin, ExileZeroUseView, LandPlayPermission, PaidCastOrigin, PaidExileAllowance,
    SneakPermission, SourcePlayKind,
};
pub use rustmage_core::policy;
pub use rustmage_core::protocol;
pub use rustmage_core::{CapacityExceeded, CardName, PermanentType};

/// Immutable slice-like view returned by `Card::ALL`.
pub use rustmage_core::cards::generated::SupportedCards;
