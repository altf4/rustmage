#[path = "engine_decision_kind.rs"]
pub mod decision_kind;
pub use decision_kind::DecisionKind;
#[path = "engine_search_game.rs"]
pub mod search_game;
pub use search_game::{
    DecisionEvidence, ForkError, Hypothesis, SEARCH_POSITION_VERSION, SearchGame, SearchPosition,
    SearchReplay, SearchSnapshot,
};
#[doc(hidden)]
#[path = "engine_creature_type_tokens.rs"]
pub mod creature_type_tokens;
#[doc(hidden)]
#[path = "engine_upkeep_tokens.rs"]
pub mod upkeep_tokens;
pub use creature_type_tokens::{CreatureTypeChoiceView, SecretCreatureTypeView};
#[doc(hidden)]
#[path = "engine_hand_library_search.rs"]
pub mod hand_library_search;
pub use hand_library_search::HandLibrarySearchView;
#[doc(hidden)]
#[path = "engine_zone_search.rs"]
pub mod zone_search;
pub use zone_search::{CombinedSearchSource, ZoneSearchView};
#[doc(hidden)]
#[path = "engine_library_cast_look.rs"]
pub mod library_cast_look;
pub use library_cast_look::LibraryCastLookView;
#[doc(hidden)]
#[path = "engine_simultaneous_scry.rs"]
pub mod simultaneous_scry;
pub use simultaneous_scry::SimultaneousScryView;
#[path = "engine_library_life.rs"]
pub mod library_life;
pub use library_life::RevealedLibraryLifeView;
#[doc(hidden)]
#[path = "engine_player_control.rs"]
pub mod player_control;
pub use player_control::{ControlledPlayer, PlayerControlView};
#[doc(hidden)]
#[path = "engine_library_hand_exchange.rs"]
pub mod library_hand_exchange;
pub use library_hand_exchange::HandDeploymentView;
#[doc(hidden)]
#[path = "engine_behold.rs"]
pub mod behold;
#[doc(hidden)]
#[path = "engine_hand_choices.rs"]
pub mod hand_choices;
pub use behold::BeholdCostView;
pub use hand_choices::{HandChoiceKind, HandChoiceView, ManaValueGuessView};
#[doc(hidden)]
#[path = "engine_self_granted.rs"]
pub mod self_granted;
pub use self_granted::{SelfGrantedAbilityKind, SelfGrantedAbilityView, SourceControlDuration};
#[doc(hidden)]
#[path = "engine_embalm.rs"]
pub mod embalm;
#[doc(hidden)]
#[path = "engine_entry_exiles.rs"]
pub mod entry_exiles;
pub use embalm::EmbalmAbilityView;
#[doc(hidden)]
#[path = "engine_retained_copy_activations.rs"]
pub mod retained_copy_activations;
pub use entry_exiles::EntryExileChoiceView;
#[doc(hidden)]
#[path = "engine_entry_devour.rs"]
pub mod entry_devour;
pub use entry_devour::{EntryDevourChoiceView, EntryReplacementOrderView};
#[doc(hidden)]
#[path = "engine_riot.rs"]
pub mod riot;
pub use riot::{EntryRiotChoiceView, EntryUnleashChoiceView};
#[path = "engine_tribute.rs"]
pub mod tribute;
pub use tribute::EntryTributeChoiceView;
#[doc(hidden)]
#[path = "engine_entry_copies.rs"]
pub mod entry_copies;
pub use entry_copies::EntryCopyChoiceView;
#[doc(hidden)]
#[path = "engine_next_entry_copies.rs"]
pub mod next_entry_copies;
pub use next_entry_copies::NextEntryCopyView;
#[doc(hidden)]
#[path = "engine_entering_copies.rs"]
pub mod entering_copies;
#[doc(hidden)]
#[path = "engine_linked_copies.rs"]
pub mod linked_copies;
#[doc(hidden)]
#[path = "engine_self_granted_activations.rs"]
pub mod self_granted_activations;
pub use self_granted_activations::SelfGrantedActivationContext;
#[doc(hidden)]
#[path = "engine_cast_subjects.rs"]
pub mod cast_subjects;
pub use cast_subjects::CastCreatureSubjectsView;
#[doc(hidden)]
#[path = "engine_hand_exile.rs"]
pub mod hand_exile;
#[doc(hidden)]
#[path = "engine_mana_announcements.rs"]
pub mod mana_announcements;
#[doc(hidden)]
#[path = "engine_mana_tap_bonus.rs"]
mod mana_tap_bonus;
pub use mana_tap_bonus::{ManaProductionReplacementView, ManaTapBonus};
#[cfg(feature = "test-support")]
pub use mana_tap_bonus::{
    ManaTapReceipt, TapProductionChoice, TapProductionReplacement, TapProductionReplacementKind,
};
#[path = "engine_mana_output.rs"]
pub mod mana_output;
#[path = "engine_reflected_mana.rs"]
mod reflected_mana;
pub use mana_output::{ManaCombinationChoiceView, ManaSplitChoiceView};
#[doc(hidden)]
#[path = "engine_investigate.rs"]
pub mod investigate;
#[doc(hidden)]
#[path = "engine_turn_facts.rs"]
pub mod turn_facts;
pub use turn_facts::TurnFactsView;
#[doc(hidden)]
#[path = "engine_day_night.rs"]
pub mod day_night;
#[doc(hidden)]
#[path = "engine_dungeons.rs"]
pub mod dungeons;
pub use dungeons::{DungeonChoiceView, DungeonPlayerView, DungeonPosition};
#[doc(hidden)]
#[path = "engine_turn_schedule.rs"]
pub mod turn_schedule;
pub use turn_schedule::{AdditionalEndStepsView, ExtraTurnView, TurnScheduleView};
#[doc(hidden)]
#[path = "engine_turn_skips.rs"]
pub mod turn_skips;
pub use mana_announcements::ManaAnnouncementView;
#[doc(hidden)]
#[path = "engine_cascade.rs"]
pub mod cascade;
#[doc(hidden)]
#[path = "engine_miracle.rs"]
pub mod miracle;
#[doc(hidden)]
#[path = "engine_storm.rs"]
pub mod storm;
pub use cascade::CascadeView;
pub use miracle::{DrawReplacementView, FirstDrawRevealView, MiracleChoiceView};
#[doc(hidden)]
#[path = "engine_paradigm.rs"]
pub mod paradigm;
pub use paradigm::{ParadigmView, ResolvedSpellNameView};
#[doc(hidden)]
#[path = "engine_endgame.rs"]
pub mod endgame;
#[doc(hidden)]
#[path = "engine_library_entry_counter.rs"]
pub mod library_entry_counter;
#[doc(hidden)]
#[path = "engine_meld.rs"]
pub mod meld;
pub use meld::{MeldDepartureOrder, MeldOrderingChoice, MeldedPermanentView};
pub use mutate::{MergeDepartureOrder, MergeOrderingChoice};
#[doc(hidden)]
#[path = "engine_mutate.rs"]
pub mod mutate;
pub use mutate::{MergedComponentView, MergedPermanentView, MutationPlacement};
#[path = "engine_assimilate.rs"]
pub mod assimilate;
#[doc(hidden)]
#[path = "engine_life_gain.rs"]
pub mod life_gain;
#[path = "engine_life_loss.rs"]
pub mod life_loss;
#[doc(hidden)]
#[path = "engine_limited_exile.rs"]
pub mod limited_exile;
#[doc(hidden)]
#[path = "engine_linked_choices.rs"]
pub mod linked_choices;
#[doc(hidden)]
#[path = "engine_linked_exile_effects.rs"]
pub mod linked_exile_effects;
pub use life_gain::{LifeGainReplacement, LifeGainReplacementChoice, LifeGainReplacementEffect};
pub use life_loss::{DamageLifeFloorView, LifeLossChoice, LifeLossEffect, LifeLossReplacement};
#[doc(hidden)]
#[path = "engine_zone_replacements.rs"]
pub mod zone_replacements;
pub use emblems::EntryEmblemLink;
pub use linked_choices::{
    AbilityExileLinkView, BattlefieldPile, BattlefieldPilesView, KeepTypesView, LibraryPile,
    LibraryPilesView, LinkedCardName, LinkedExileView, SacrificePilesView,
};
pub use zone_replacements::GameLossReplacementChoice;
pub use zone_replacements::{
    ZoneReplacementChoiceView, ZoneReplacementKind, ZoneReplacementPickView, ZoneRevealView,
};
#[doc(hidden)]
#[path = "engine_mana_lots.rs"]
pub mod mana_lots;
#[doc(hidden)]
#[path = "engine_mana_symbols.rs"]
pub mod payment_symbols;
pub use mana_lots::{
    ManaCopySource, ManaLotSpendRange, ManaLotView, ManaRestrictionView, ManaSourcePayment,
    ManaSpellBonusView,
};
pub use payment_symbols::NongenericPaymentConstraint;
#[doc(hidden)]
#[path = "engine_card_copies.rs"]
pub mod card_copies;
#[doc(hidden)]
#[path = "engine_card_type_assignment.rs"]
pub mod card_type_assignment;
#[doc(hidden)]
#[path = "engine_copies.rs"]
pub mod copies;
#[doc(hidden)]
#[path = "engine_prepared.rs"]
pub mod prepared;
#[doc(hidden)]
#[path = "engine_rebound.rs"]
pub mod rebound;
#[doc(hidden)]
#[path = "engine_stack_copies.rs"]
pub mod stack_copies;
#[doc(hidden)]
#[path = "engine_suspend.rs"]
pub mod suspend;
use copies::CopyFaces;
pub use copies::CopyRecipe;
#[doc(hidden)]
#[path = "engine_copied_triggers.rs"]
mod copied_triggers;
pub use copied_triggers::{CopiedTriggerKind, CopiedTriggerTemplate, CopiedTriggersView};
#[doc(hidden)]
#[path = "engine_copy_grant_origins.rs"]
pub mod copy_grant_origins;
#[doc(hidden)]
#[path = "engine_temporary_copy.rs"]
pub mod temporary_copy;
pub use prepared::PreparationView;
pub use temporary_copy::{
    CopyDeadline, CopyLayerView, CopyOverrides, CopyTypes, TemporaryCopyView,
};
#[doc(hidden)]
#[path = "engine_ability_target_events.rs"]
pub mod ability_target_events;
#[doc(hidden)]
#[path = "engine_copy_batches.rs"]
pub mod copy_batches;
#[doc(hidden)]
#[path = "engine_copy_characteristics.rs"]
pub mod copy_characteristics;
#[doc(hidden)]
#[path = "engine_return_events.rs"]
pub mod return_events;
pub use crate::cards::CopyExceptions;
#[doc(hidden)]
#[path = "engine_target_allocations.rs"]
pub mod target_allocations;
pub use stack_copies::{CopyEvent, RetargetView};
pub use target_allocations::{TargetAllocation, TargetAmountChoiceView};
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
const STARTING_LIFE: i128 = 20;
#[path = "engine_transaction.rs"]
mod transaction;
use crate::capacity::{CapacityExt, CapacitySignal};
use crate::cards::{
    ActivatedAbility, ActivationCost, ActivationGuard, ActivationOrigin, AdditionalCost,
    AmountValue, BattlefieldFilter, CastRelation, ChoiceColor, CostTurn, CountFilter, CountZone,
    CounterAmounts, CounterCostRequirement, CounterKind, CounterSubject, Counters, CreatureFilter,
    DamageQualification, DamageSubject, Effect, EffectChoiceKind, EmblemInfo, EntryChoiceKind,
    EntryChoiceValue, EntryCounterAmount, EntryTapped, InitialCounters, Instruction, ManaCost,
    ManaProduction, MillAmount, MilledCount, MilledDestination, MilledFilter, MilledSelectionSpec,
    ModeSelection, NamedCounters, ObjectTarget, PaymentRows, PlayerSet, RecoveryFilter,
    ResolvedStatValue, ReturnKind, RoomDoor, SacrificeFilter, SaddleRiderEffect, SearchSpec,
    SpellMode, StatExpr, StatValue, Stats, StepGuard, Subject, TargetGroupConstraint, TargetPlan,
    TargetPredicate, TargetRelation, TargetRule, TargetSpec, TargetZone, TriggerCondition,
    TriggerStep,
};
use transaction::Rollback;
#[doc(hidden)]
#[path = "engine_milled_selection.rs"]
pub mod milled_selection;
pub use milled_selection::MilledSelectionView;
#[doc(hidden)]
#[path = "engine_adventure.rs"]
pub mod adventure;
#[doc(hidden)]
#[path = "engine_cast_origins.rs"]
pub mod cast_origins;
use crate::PermanentType;
#[doc(hidden)]
#[path = "engine_linked_source_casts.rs"]
pub mod linked_source_casts;
pub use linked_source_casts::{LinkedFreeCastApprovalView, LinkedFreeCastUseView};
#[doc(hidden)]
#[path = "engine_exile_allowances.rs"]
pub mod exile_allowances;
pub use exile_allowances::PaidExileAllowance;
#[doc(hidden)]
#[path = "engine_dream_exile.rs"]
pub mod dream_exile;
pub use cast_origins::{GraveyardTypeUse, ResolutionFreeCasts, ResolutionPaidCast};
#[doc(hidden)]
#[path = "engine_source_permissions.rs"]
pub mod source_permissions;
pub use dream_exile::DreamExileView;
use source_permissions::SourcePlayRules;
pub use source_permissions::{ExiledCopyGrant, SourcePlayKind, SourcePlayUse};
#[doc(hidden)]
#[path = "engine_cast_permissions.rs"]
pub mod cast_permissions;
#[doc(hidden)]
#[path = "engine_graveyard_paid_casts.rs"]
pub mod graveyard_paid_casts;
pub use graveyard_paid_casts::PaidGraveyardCastPermission;
#[doc(hidden)]
#[path = "engine_cast_route_costs.rs"]
pub mod cast_route_costs;
#[doc(hidden)]
#[path = "engine_turn_cast_grants.rs"]
pub mod turn_cast_grants;
pub use turn_cast_grants::{
    ColoredSpellReductionView, KindSpellReductionView, NextSubtypeSpellReductionView,
    PlayerCastGrantsView,
};
#[doc(hidden)]
#[path = "engine_cast_timing.rs"]
pub mod cast_timing;
#[doc(hidden)]
#[path = "engine_equip_costs.rs"]
pub mod equip_costs;
pub use crate::cards::GraveyardCastKind;
pub use cast_permissions::GraveyardCastPermissionView;
#[doc(hidden)]
#[path = "engine_crew.rs"]
pub mod crew;
#[doc(hidden)]
#[path = "engine_crew_participants.rs"]
pub mod crew_participants;
#[doc(hidden)]
#[path = "engine_exert.rs"]
pub mod exert;
#[doc(hidden)]
#[path = "engine_saddle.rs"]
pub mod saddle;
pub use adventure::{AdventurePermission, SpellCharacteristicsView};
pub use crew::{CrewChoiceView, CrewContext, CrewHistory};
pub use exert::{AttackExertChoiceView, ExertionView};
pub use saddle::SaddleChoiceView;
pub use teamwork::TeamworkChoiceView;
#[doc(hidden)]
#[path = "engine_blight.rs"]
pub mod blight;
#[doc(hidden)]
#[path = "engine_gift.rs"]
pub mod gift;
#[doc(hidden)]
#[path = "engine_teamwork.rs"]
pub mod teamwork;
pub use gift::{GiftContext, GiftDeclaration};
/// Public observations, including Plot/Warp permissions and captured subtype grants.
#[doc(hidden)]
#[path = "observation_schema.rs"]
pub mod observation_schema;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub const OBSERVATION_SCHEMA: u32 = observation_schema::VERSION;
#[doc(hidden)]
#[path = "engine_attack_trigger_observers.rs"]
pub mod attack_trigger_observers;
#[doc(hidden)]
#[path = "engine_defilers.rs"]
pub mod defilers;
pub use defilers::DefilerOffer;
#[doc(hidden)]
#[path = "engine_enlist.rs"]
pub mod enlist;
pub use enlist::EnlistChoiceView;
#[doc(hidden)]
#[path = "engine_bending.rs"]
pub mod bending;
#[doc(hidden)]
#[path = "engine_blitz.rs"]
mod blitz;
#[doc(hidden)]
#[path = "engine_cast_payments.rs"]
pub mod cast_payments;
#[doc(hidden)]
#[path = "engine_earthbend.rs"]
pub mod earthbend;
#[doc(hidden)]
#[path = "engine_mobilize.rs"]
pub mod mobilize;
#[doc(hidden)]
#[path = "engine_plot.rs"]
pub mod plot;
#[doc(hidden)]
#[path = "engine_tiered.rs"]
pub mod tiered;
#[doc(hidden)]
#[path = "engine_warp.rs"]
pub mod warp;
pub use cast_payments::{CastPaymentEvent, ManaPaymentDomain, SnowPaymentConstraint};
pub use earthbend::EarthbendReturnView;
pub use mobilize::{DelayedSacrificeView, MobilizeChoiceView, OwnTurnDeadline};
pub use plot::{ForetoldCardView, PlotPaymentView, PlottedCard};
pub use return_links::{DelayedReturnView, ReturnCardView, ReturnLinkView};
pub use warp::{DelayedWarpExileView, WarpedCard};

#[doc(hidden)]
#[path = "engine_characteristic_layers.rs"]
pub mod characteristic_layers;
pub use characteristic_layers::AnimationView;

#[doc(hidden)]
#[path = "engine_subtypes.rs"]
pub mod subtypes;
pub use subtypes::GrantedSubtypes;

#[path = "engine_text_changes.rs"]
mod text_changes;
pub use text_changes::TextChanges;

#[doc(hidden)]
#[path = "engine_battles.rs"]
pub mod battles;
#[doc(hidden)]
#[path = "engine_player_counter_events.rs"]
pub mod player_counter_events;
#[doc(hidden)]
#[path = "engine_replacements.rs"]
pub mod replacements;
#[doc(hidden)]
#[path = "engine_sagas.rs"]
pub mod sagas;
#[doc(hidden)]
#[path = "engine_shield_harness.rs"]
pub mod shield_harness;
pub use replacements::{
    ColorDamageIncreaseView, ControlledDamageDoublerView, CopiedSagaLoreView,
    CreatedTokenChoiceView, CreatureCounterIncreaseView, CreatureDamageRedirectionView,
    CreatureDamageShieldScope, CreatureDamageShieldView, DamageDoublerView, DamageEventOrderView,
    DamagePreventionKind, DamagePreventionView, DamageSourceCounterView,
    NoncombatDamageIncreaseView, PermanentCounterIncreaseView, PlayerCounterPlacementView,
    PlayerOrBattleDamageIncreaseView, PreventionDamageShieldView, ProliferateReplacementView,
    ReplacementChoiceView, ReplacementEffectView, SelfPlayerCounterReplacement, TokenDoublerView,
    TokenGroupView, TokenRedirectionView,
};

use crate::shared_vec::SharedVec;
#[doc(hidden)]
#[path = "engine_declared_attack_history.rs"]
pub mod declared_attack_history;
pub use declared_attack_history::DeclaredAttackHistoryView;
#[path = "engine_entry_history.rs"]
pub mod entry_history;
pub use entry_history::{CreatureEntryHistoryView, PreviousCreatureEntries};
#[path = "engine_delayed_target_events.rs"]
pub mod delayed_target_events;
pub use delayed_target_events::DelayedTargetTriggerView;
#[path = "engine_variable_costs.rs"]
pub mod variable_costs;
pub use variable_costs::PaidAdditionalCostView;
#[doc(hidden)]
#[path = "engine_additional_costs.rs"]
pub mod additional_costs;
#[doc(hidden)]
#[path = "engine_bargain.rs"]
pub mod bargain;
#[doc(hidden)]
#[path = "engine_cast_costs.rs"]
pub mod cast_costs;
#[doc(hidden)]
#[path = "engine_casualty.rs"]
pub mod casualty;
pub use cast_costs::{CastCostClause, CastCostRow, CastCostTransaction};
pub use casualty::{CasualtyDeclaration, CasualtyGrant};
#[doc(hidden)]
#[path = "engine_conspire.rs"]
pub mod conspire;
#[doc(hidden)]
pub use conspire::{ConspireDeclaration, ConspireGrant};
#[doc(hidden)]
#[path = "engine_cast_mana_recording.rs"]
pub mod cast_mana_recording;
#[doc(hidden)]
#[path = "engine_cast_rollback_mana.rs"]
pub mod cast_rollback_mana;
pub use cast_rollback_mana::ManaRollbackView;
#[path = "engine_cloak_shuffle.rs"]
mod cloak_shuffle;
#[doc(hidden)]
#[path = "engine_manifest.rs"]
pub mod manifest;
pub use manifest::{
    FaceDownCause, FaceDownPermanentView, FaceUpPaymentView, ManifestChoiceView, ManifestDreadEvent,
};
#[doc(hidden)]
#[path = "engine_evidence.rs"]
pub mod evidence;
pub use evidence::{EvidenceEventView, EvidenceView};
#[doc(hidden)]
#[path = "engine_library_selection.rs"]
pub mod library_selection;
pub use library_selection::{EntryTransformChoiceView, LibrarySelectionView};
#[doc(hidden)]
#[path = "engine_return_attachment.rs"]
pub mod return_attachment;
#[doc(hidden)]
#[path = "engine_returned_auras.rs"]
mod returned_auras;
pub use return_attachment::EquipmentAttachmentView;

#[doc(hidden)]
#[path = "engine_expend.rs"]
pub mod expend;
#[doc(hidden)]
#[path = "engine_exploit.rs"]
mod exploit;
#[path = "engine_forage.rs"]
pub mod forage;
#[doc(hidden)]
#[path = "engine_mana_value_parity.rs"]
pub mod mana_value_parity;
#[doc(hidden)]
#[path = "engine_target_library.rs"]
pub mod target_library;
use forage::ForageCost;
pub use forage::{ForageRoute, ForageView};
pub use mana_value_parity::ManaValueParity;
pub use target_library::{TargetLibraryMovement, TargetLibraryView};
#[doc(hidden)]
#[path = "engine_combat_allocations.rs"]
pub mod combat_allocations;
pub use combat_allocations::{
    BlockerColorProhibitionView, BlockerKeywordRequirementView, BlockerPowerLimitView,
    BlockerRestrictionView, BlockerSubtypeProhibitionView, CombatDamagePlayerView,
    PlaneswalkerAttackRequirementView, PlayerCombatDamageView,
};
#[doc(hidden)]
#[path = "engine_combat_schedule.rs"]
pub mod combat_schedule;
#[doc(hidden)]
#[path = "engine_temporary_tokens.rs"]
pub mod temporary_tokens;
#[doc(hidden)]
#[path = "engine_turn_callbacks.rs"]
pub mod turn_callbacks;
pub use combat_schedule::{
    AfterCombatPhaseView, MainPhaseCombatView, ScheduledCombatPosition, ScheduledCombatTriggerView,
};
pub use turn_callbacks::{TurnCallbackExpiry, TurnCallbackView};
#[doc(hidden)]
#[path = "engine_nonmana_x.rs"]
pub mod nonmana_x;
#[doc(hidden)]
#[path = "engine_scalar_x.rs"]
pub mod scalar_x;
#[doc(hidden)]
#[path = "engine_spell_costs.rs"]
pub mod spell_costs;
#[doc(hidden)]
#[path = "engine_target_costs.rs"]
pub mod target_costs;
pub use additional_costs::AdditionalCostView;
#[doc(hidden)]
#[path = "engine_activation_observers.rs"]
pub mod activation_observers;
#[doc(hidden)]
#[path = "engine_activation_target_costs.rs"]
pub mod activation_target_costs;
#[doc(hidden)]
#[path = "engine_activations.rs"]
pub mod activations;
#[doc(hidden)]
#[path = "engine_exhaust.rs"]
pub mod exhaust;
#[doc(hidden)]
#[path = "engine_power_up.rs"]
pub mod power_up;
pub use power_up::PowerUpUseView;
#[doc(hidden)]
#[path = "engine_connive.rs"]
pub mod connive;
#[doc(hidden)]
#[path = "engine_convoke.rs"]
pub mod convoke;
#[doc(hidden)]
#[path = "engine_delve.rs"]
pub mod delve;
#[doc(hidden)]
#[path = "engine_harmonize.rs"]
pub mod harmonize;
#[doc(hidden)]
#[path = "engine_improvise.rs"]
pub mod improvise;
pub use delve::DelveChoiceView;
#[doc(hidden)]
#[path = "engine_continuous_designations.rs"]
pub mod continuous_designations;
#[doc(hidden)]
#[path = "engine_proliferate.rs"]
pub mod proliferate;
#[doc(hidden)]
#[path = "engine_trigger_multiplicity.rs"]
pub mod trigger_multiplicity;
#[doc(hidden)]
#[path = "engine_waterbend.rs"]
pub mod waterbend;
pub use improvise::ImproviseChoiceView;
#[path = "engine_auto_tap.rs"]
mod auto_tap;
#[path = "engine_linear.rs"]
mod linear;
#[path = "engine_ordinary_mana.rs"]
mod ordinary_mana;
#[path = "engine_payment_attempt.rs"]
mod payment_attempt;
#[path = "engine_special_mana_payments.rs"]
mod special_mana_payments;
pub use payment_attempt::{AttemptOutcome, AttemptOutcomeView, AttemptStage, AttemptView};
use special_mana_payments::special_mana_payments;
pub use special_mana_payments::{ManaPaymentAction, ManaPaymentChoice};
#[path = "engine_damage_assignment.rs"]
mod damage_assignment;
#[doc(hidden)]
#[path = "engine_damage_triggers.rs"]
pub mod damage_triggers;
#[doc(hidden)]
#[path = "engine_discard_events.rs"]
pub mod discard_events;
#[doc(hidden)]
#[path = "engine_draw_events.rs"]
pub mod draw_events;
#[doc(hidden)]
#[path = "engine_endure.rs"]
pub mod endure;
#[doc(hidden)]
#[path = "engine_funding.rs"]
pub mod funding;
pub use auto_tap::{AutoTapFollowUp, AutoTapOptions, AutoTapResult, AutoTapStatus};
#[doc(hidden)]
#[path = "engine_keyword_counters.rs"]
pub mod keyword_counters;
#[doc(hidden)]
#[path = "engine_live_counters.rs"]
pub mod live_counters;
pub use convoke::{ConvokeChoiceView, ConvokeContribution, ConvokePaymentView};
pub use waterbend::{ActivationTapPaymentView, WaterbendChoiceView};
#[doc(hidden)]
#[path = "engine_resolution_mana.rs"]
pub mod resolution_mana;
use funding::FundingGoal;
#[doc(hidden)]
#[path = "engine_battlefield_groups.rs"]
pub mod battlefield_groups;
#[doc(hidden)]
#[path = "engine_blocking.rs"]
pub mod blocking;
#[path = "engine_combat_menu.rs"]
mod combat_menu;
#[doc(hidden)]
#[path = "engine_combat_restrictions.rs"]
pub mod combat_restrictions;
#[path = "engine_legality_work.rs"]
pub(crate) mod legality_work;
pub use combat_restrictions::AttackPaymentView;
use combat_restrictions::CombatDeclaration;
pub type BlockPaymentView = AttackPaymentView;
#[doc(hidden)]
#[path = "engine_effect_choices.rs"]
pub mod effect_choices;
#[doc(hidden)]
#[path = "engine_processor.rs"]
pub mod processor;
pub use processor::{ProcessorChoiceView, ProcessorPileView};
#[doc(hidden)]
#[path = "engine_exile.rs"]
pub mod exile;
#[doc(hidden)]
#[path = "engine_exile_life.rs"]
pub mod exile_life;
#[doc(hidden)]
#[path = "engine_exile_zero.rs"]
pub mod exile_zero;
pub use exile_zero::{ExileZeroOrigin, ExileZeroUseView};
#[doc(hidden)]
#[path = "engine_outcome_effects.rs"]
pub mod outcome_effects;
#[doc(hidden)]
#[path = "engine_target_exile_play.rs"]
pub mod target_exile_play;
pub use exile::{ExilePlayExpiry, ExilePlayPermission};
#[path = "engine_craft.rs"]
pub mod craft;
#[doc(hidden)]
#[path = "engine_delayed_steps.rs"]
pub mod delayed_steps;
#[doc(hidden)]
#[path = "engine_dice.rs"]
pub mod dice;
#[path = "engine_exiled_type_replacements.rs"]
mod exiled_type_replacements;
pub use dice::{DiceRollView, DiceTriggerView};
#[doc(hidden)]
#[path = "engine_explore.rs"]
pub mod explore;
#[doc(hidden)]
#[path = "engine_fight.rs"]
pub mod fight;
#[doc(hidden)]
#[path = "engine_milling.rs"]
pub mod milling;
#[doc(hidden)]
#[path = "engine_return_links.rs"]
pub mod return_links;
#[doc(hidden)]
#[path = "engine_roles.rs"]
pub mod roles;
#[doc(hidden)]
#[path = "engine_sba.rs"]
pub mod sba;
pub use roles::{OwnerCastProhibitionView, RoleGroupView, RoleTimestampView};
#[doc(hidden)]
#[path = "engine_faces.rs"]
pub mod faces;
#[doc(hidden)]
#[path = "engine_rooms.rs"]
pub mod rooms;
pub use rooms::{
    RoomChange, RoomChoiceView, RoomDoors, RoomOperation, RoomSelection, RoomUnlockPaymentView,
};
#[doc(hidden)]
#[path = "engine_modal_history.rs"]
pub mod modal_history;
pub use faces::FaceView;
pub use modal_history::ModalHistoryView;
#[doc(hidden)]
#[path = "engine_ability_evaluation.rs"]
pub mod ability_evaluation;
#[doc(hidden)]
#[path = "engine_characteristic_query.rs"]
pub mod characteristic_query;
#[doc(hidden)]
#[path = "engine_growth_cost.rs"]
pub mod growth_cost;
#[path = "engine_phasing.rs"]
pub mod phasing;
#[doc(hidden)]
#[path = "engine_source_counter_cost.rs"]
pub mod source_counter_cost;
#[doc(hidden)]
#[path = "engine_untap_rules.rs"]
pub mod untap_rules;
pub use ability_evaluation::{AbilityAvailabilityView, GrantedAbilityView, GrantedStaticRule};
#[doc(hidden)]
#[path = "engine_ability_order.rs"]
pub mod ability_order;
#[doc(hidden)]
#[path = "engine_ability_timeline.rs"]
pub mod ability_timeline;
#[doc(hidden)]
#[path = "engine_return_ability_modification.rs"]
pub mod return_ability_modification;
#[doc(hidden)]
#[path = "engine_source_linked_effects.rs"]
pub mod source_linked_effects;
pub use return_ability_modification::ResolvedAbilityModificationView;
#[path = "engine_emerge.rs"]
mod emerge;
#[doc(hidden)]
#[path = "engine_sneak.rs"]
pub mod sneak;
#[path = "engine_web_slinging.rs"]
pub mod web_slinging;
pub use source_linked_effects::{SourceLinkedEffectKind, SourceLinkedEffectView};
use web_slinging::PaidCastAlternative;
pub use web_slinging::{PaidCastOrigin, WebSlingingOrigin};
#[doc(hidden)]
#[path = "engine_source_prevention.rs"]
pub mod source_prevention;
pub use source_prevention::{
    ChosenSourceShieldView, DamageSourceChoiceView, DamageSourceRef, SourceDamageLimitView,
    SourcePreventionFollowUp,
};
#[doc(hidden)]
#[path = "engine_counter_removal.rs"]
pub mod counter_removal;
use counter_removal::TargetCounterRemoval;
pub use counter_removal::{
    CounterRemovalDomain, DistributedCounterRemovalView, PlayerCounterRemovalDomain,
    TargetPlayerCounterRemovalView,
};
#[doc(hidden)]
#[path = "engine_entry_batch_triggers.rs"]
pub mod entry_batch_triggers;
pub use entry_batch_triggers::EntryBatchCopyView;
#[doc(hidden)]
#[path = "engine_ability_world.rs"]
pub mod ability_world;
pub use ability_timeline::{AbilitySourceTimestampView, KeywordEffectOrigin, KeywordEffectView};
#[doc(hidden)]
#[path = "engine_base_power.rs"]
pub mod base_power;
#[doc(hidden)]
#[path = "engine_base_stats.rs"]
pub mod base_stats;
pub use base_stats::{BaseStatsEffectView, ResolvedStatSubjectView, UntilNextTurnStatsView};
#[doc(hidden)]
#[path = "engine_live_static_stats.rs"]
pub mod live_static_stats;
pub use live_static_stats::LiveStaticSourceView;
#[doc(hidden)]
#[path = "engine_color_sequences.rs"]
pub mod color_sequences;
#[path = "engine_search.rs"]
pub mod search;
pub use explore::{ExploreChoiceView, ExploreEventView, ExplorerView, RevealedLibraryCard};
#[doc(hidden)]
#[path = "engine_sos_tokens.rs"]
pub mod sos_tokens;
#[doc(hidden)]
#[path = "engine_stat_values.rs"]
pub mod stat_values;
#[doc(hidden)]
#[path = "engine_stats.rs"]
pub mod stats;
#[doc(hidden)]
#[path = "engine_steps.rs"]
pub mod steps;

#[doc(hidden)]
#[path = "engine_tokens.rs"]
pub mod tokens;
// Implementations that query live game state belong to the runtime.
#[cfg(not(feature = "test-support"))]
use self::{ability_timeline::CardLayers, ability_world::ManaInWorld};
#[cfg(feature = "test-support")]
pub use self::{ability_timeline::CardLayers, ability_world::ManaInWorld};
use self::{
    battlefield_departures::DepartureMatch,
    blitz::BlitzCard,
    cast_route_costs::GraveyardCastCosts,
    entry_batch_triggers::EntryProhibition,
    escape::EscapeCard,
    hand_size::HandSizeCard,
    mana_output::ManaAtStart,
    nonmana_x::{NonmanaActivation, NonmanaSpell},
    scalar_x::ScalarXFilter,
};
use crate::rng::Rng;
use crate::{Card, Keywords, Mana, TokenInfo};
pub(crate) use continuous_control::AttachmentControl;
use serde::{Deserialize, Serialize};

pub use rustmage_card_types::engine::{CardId, ObjectRef, Player, Zone};

/// Actual entry controller, retained even after control of the permanent changes.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct EntryTurnFact {
    pub object: ObjectRef,
    pub controller: Player,
    pub zombie: bool,
    pub equipment_or_spacecraft: bool,
    creature_types: entry_history::EntryCreatureTypes,
}

#[doc(hidden)]
#[path = "engine_ability_resolutions.rs"]
pub mod ability_resolutions;
#[doc(hidden)]
#[path = "engine_big_core.rs"]
pub mod big_core;
#[doc(hidden)]
#[path = "engine_boast.rs"]
pub mod boast;
#[doc(hidden)]
#[path = "engine_borrowed_activations.rs"]
pub mod borrowed_activations;
#[doc(hidden)]
#[path = "engine_companions.rs"]
pub mod companions;
#[doc(hidden)]
#[path = "engine_inherited_activations.rs"]
pub mod inherited_activations;
#[doc(hidden)]
#[path = "engine_legendary_split_search.rs"]
pub mod legendary_split_search;
pub use companions::CompanionView;
#[doc(hidden)]
#[path = "engine_outside_choices.rs"]
pub mod outside_choices;
use borrowed_activations::Descriptor as BorrowedDescriptor;
pub use borrowed_activations::{
    AcquiredTriggersView, BorrowedAbilityView, GraveyardBorrowedAbilityView,
};
pub use inherited_activations::InheritedAbilityView;
pub use legendary_split_search::LegendarySplitSearchView;
pub use outside_choices::{
    OutsideEntryDestination, OutsideEntryProviderView, OutsideEntryReplacementView,
    OutsideEntrySelfEffectView,
};
#[doc(hidden)]
pub use rustmage_card_types::engine::outside_names;
#[doc(hidden)]
#[path = "engine_graveyard_borrowing.rs"]
pub mod graveyard_borrowing;

pub use ability_resolutions::{AbilityResolutionView, ActivationOrdinalView};
#[doc(hidden)]
#[path = "engine_programs.rs"]
pub mod programs;
use programs::Resolution;
#[doc(hidden)]
#[path = "engine_targeting.rs"]
pub mod targeting;
use targeting::{Announcement, LimitedCastPermission};
#[path = "engine_mandatory_loops.rs"]
mod mandatory_loops;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Step {
    Pregame,
    Untap,
    Upkeep,
    Draw,
    Main1,
    BeginCombat,
    Attackers,
    Blockers,
    FirstStrikeDamage,
    CombatDamage,
    EndCombat,
    Main2,
    End,
    Cleanup,
}

#[cfg(feature = "test-support")]
pub use rustmage_actions::deserialize_damage_amount;
pub use rustmage_actions::{Action, LandPlayPermission, Target};

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct BoundTarget {
    pub group: u16,
    pub target: Target,
    pub object: Option<ObjectRef>,
}

pub use rustmage_actions::LibraryDestination;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Outcome {
    Winner(Player),
    Draw,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    CapacityExceeded(crate::CapacityExceeded),
    /// A required continuation or rules record was missing. No action committed.
    InvalidState(&'static str),
    IllegalAction,
    WrongActor,
    GameOver,
    InvalidDeck(String),
    StaleRevision,
    StepLimitExceeded,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidState(reason) => write!(f, "InvalidState: {reason}"),
            Self::CapacityExceeded(error) => write!(f, "CapacityExceeded: {}", error.resource),
            _ => write!(f, "{self:?}"),
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl std::error::Error for Error {}

/// Freeform is deliberately explicit: useful for training, not tournament deck legality.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum DeckRules {
    #[default]
    Constructed,
    Freeform,
    /// Standard pool frozen at the compiled catalogue version, not host time.
    Standard,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Config {
    pub decks: [Vec<Card>; 2],
    pub seed: u64,
    #[serde(default = "first_player")]
    pub starting_player: Player,
    #[serde(default)]
    pub deck_rules: DeckRules,
}
/// Explicit owned cards available to outside-game effects.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum OutsideGameMode {
    ConstructedSideboard,
    LimitedSideboard,
    CasualCollection,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutsideGameConfig {
    pub mode: OutsideGameMode,
    pub pools: [Vec<Card>; 2],
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct OutsideGameState {
    companions: companions::Companions,
    mode: OutsideGameMode,
    pools: [legality_work::Rows<Card>; 2],
    choice: Option<outside_choices::Choice>,
    pending_entry: Option<outside_choices::OutsideHandEvent>,
    pool_versions: [u64; 2],
    plays_remaining: [u64; 2],
    next_choice_id: u64,
    known: [legality_work::Rows<u16>; 2],
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn first_player() -> Player {
    Player::P0
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
enum CopyKind {
    None,
    Token,
    Spell,
    Card,
    /// Physical card with an effective definition that may itself be synthetic.
    Physical,
}

/// The alternative cost an exact object remembers. CR 601.2b permits
/// at most one such cost for a spell, even if several are available.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CastMarker {
    Warp,
    Blitz,
    Dash,
    Escape,
    Impending,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Object {
    card: Card,
    copy_kind: CopyKind,
    owner: Player,
    controller: Player,
    zone: Zone,
    generation: u64,
    /// Controller at the direct phasing event; determines the untap step for return.
    phased_out_under: Option<Player>,
    /// An attachment phased out with its host and returns only with that host.
    phased_out_indirectly: bool,
    tapped: bool,
    // True until this creature's controller begins their next turn.
    summoning_sick: bool,
    // The exact stack incarnation is exiled if it would move anywhere else.
    flashback: bool,
    entered_from_cast_spell: bool,
    /// Paid kicker on the spell that became this exact permanent, including spell copies.
    entered_kicked: bool,
    cast_marker: Option<CastMarker>,
    damage: i128,
    damaged_this_turn: bool,
    damage_dealt_this_turn: DamageDealtThisTurn,
    // Seats whose spells or abilities have targeted this exact permanent this turn.
    targeted_this_turn_by: u8,
    /// Committed exert this turn, independent of the current untap obligation.
    exerted_this_turn: bool,
    incarnation_history: IncarnationHistory,
    deathtouch_since_sba: bool,
    growth: Stats,
    gained_keywords: Keywords,
    text_changes: TextChanges,
    counters: InitialCounters,
    used_abilities: u64,
    // Loyalty use belongs to the permanent incarnation, independent of copied abilities.
    loyalty_usage: LoyaltyUsage,
    // Class levels belong to this permanent incarnation, not its copiable values.
    class_level: u8,
    attached_to: Option<ObjectRef>,
    attached_to_player: Option<Player>,
}

/// These facts belong to the exact zone incarnation and persist across turns.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct IncarnationHistory(u8);

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl IncarnationHistory {
    const EMPTY: Self = Self(0);
    const DEALT_DAMAGE: u8 = 1;
    const DEALT_COMBAT_DAMAGE: u8 = 1 << 1;
    const RENOWNED: u8 = 1 << 2;
    const MONSTROUS: u8 = 1 << 3;

    fn dealt_damage(self) -> bool {
        self.0 & Self::DEALT_DAMAGE != 0
    }

    fn dealt_combat_damage(self) -> bool {
        self.0 & Self::DEALT_COMBAT_DAMAGE != 0
    }

    fn renowned(self) -> bool {
        self.0 & Self::RENOWNED != 0
    }

    fn record_damage(&mut self, combat: bool) {
        self.0 |= Self::DEALT_DAMAGE;
        if combat {
            self.0 |= Self::DEALT_COMBAT_DAMAGE;
        }
    }

    fn monstrous(self) -> bool {
        self.0 & Self::MONSTROUS != 0
    }

    fn mark_monstrous(&mut self) {
        self.0 |= Self::MONSTROUS;
    }

    fn mark_renowned(&mut self) {
        self.0 |= Self::RENOWNED;
    }
}

/// Combat damage to a creature also satisfies the general damage fact.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DamageDealtThisTurn {
    None,
    Damage,
    CombatToCreature,
}

/// Keep the ordinary zero, one or two uses and both seats' permissions inline.
/// The third use marks an exact count in the turn history for this incarnation.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct LoyaltyUsage(u8);

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl LoyaltyUsage {
    const UNUSED: Self = Self(0);
    // The low two bits belong to nonadditive twice-per-turn permissions.
    const PERMISSIONS: u8 = 0b11;
    const USE: u8 = Self::PERMISSIONS + 1;

    fn can_activate(self, game: &Game, source: ObjectRef, player: Player, additional: u64) -> bool {
        let second = u64::from(self.0 & Self::permission(player) != 0);
        self.count(game, source).saturating_sub(additional) <= second
    }

    fn count(self, game: &Game, source: ObjectRef) -> u64 {
        match self.0 / Self::USE {
            3 => game.repeated_loyalty_uses(source),
            count => u64::from(count),
        }
    }

    fn used(self) -> bool {
        self.0 >= Self::USE
    }

    fn permission(player: Player) -> u8 {
        1 << player.index()
    }

    fn enable_two(&mut self, player: Player) {
        self.0 |= Self::permission(player);
    }

    /// Returns true when the turn history also needs to record this use.
    fn record_use(&mut self) -> bool {
        if self.0 / Self::USE < 3 {
            self.0 += Self::USE;
        }
        self.0 / Self::USE == 3
    }

    fn uses_with_extra_permission(self) -> Option<u8> {
        (self.0 & Self::PERMISSIONS != 0).then(|| (self.0 / Self::USE).min(2))
    }

    fn twice_allowed_for(self) -> Option<[bool; 2]> {
        self.uses_with_extra_permission()
            .map(|_| [Player::P0, Player::P1].map(|player| self.0 & Self::permission(player) != 0))
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Object {
    fn dealt_damage_this_turn(&self) -> bool {
        self.damage_dealt_this_turn != DamageDealtThisTurn::None
    }
    fn dealt_combat_damage_to_creature_this_turn(&self) -> bool {
        self.damage_dealt_this_turn == DamageDealtThisTurn::CombatToCreature
    }
    fn record_dealt_damage_this_turn(&mut self, combat_to_creature: bool) {
        if combat_to_creature {
            self.damage_dealt_this_turn = DamageDealtThisTurn::CombatToCreature;
        } else if !self.dealt_damage_this_turn() {
            self.damage_dealt_this_turn = DamageDealtThisTurn::Damage;
        }
    }
    fn is_attached(&self) -> bool {
        self.attached_to.is_some() || self.attached_to_player.is_some()
    }
    fn is_copy_token(&self) -> bool {
        self.copy_kind == CopyKind::Token
    }
    fn is_spell_copy(&self) -> bool {
        matches!(self.copy_kind, CopyKind::Spell | CopyKind::Card)
    }
    fn is_token(&self) -> bool {
        self.copy_kind != CopyKind::Physical && (self.is_copy_token() || self.card.is_token())
    }
    /// True only for physical cards; spell/card copies and tokens are objects
    /// but are not cards, including during the interval before state-based cleanup.
    fn is_card(&self) -> bool {
        !self.is_token() && !self.is_spell_copy() && !self.card.is_emblem()
    }
    /// CR 400.7. A physical card starts a new object without battlefield
    /// copy effects. A runtime token's creation recipe defines the token.
    fn loses_copy_recipe_on_move(&self, from: Zone) -> bool {
        from == Zone::Battlefield && self.is_card()
    }
    /// CR 608.3f/707.10f. A resolving permanent-spell copy becomes a token
    /// on entry. This does not create a token or apply creation replacements.
    fn resolve_spell_copy(&mut self, from: Zone, to: Zone) {
        if from == Zone::Stack && to == Zone::Battlefield && self.is_spell_copy() {
            self.copy_kind = CopyKind::Token;
        }
    }
    fn untap(&mut self) -> bool {
        if !self.tapped {
            return false;
        }
        if self.counters.stun > 0 {
            self.counters.stun -= 1;
            return false;
        }
        self.tapped = false;
        true
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct PlayerState {
    /// The private physical slot and the public starting card persist across zone changes.
    commander: Option<(CardId, Card)>,
    /// Actual begun turns, capped after the first three; skipped turns do not count.
    turns_started: u8,
    /// Scheduled or skipped extra turns do not satisfy this public history fact.
    has_begun_extra_turn_this_game: bool,
    /// Persistent public designation; never reset by turn or zone changes.
    enduring_story: bool,
    /// Public designation retained for the rest of the game.
    citys_blessing: bool,
    cannot_gain_life_for_game: bool,
    cannot_gain_life_until_cleanup: bool,
    speed: u8,
    speed_triggered_this_turn: bool,
    turn_facts: TurnFactsView,
    hexproof_until_end_turn: bool,
    hexproof_colors_until_end_turn: u8,
    ignore_opposing_player_and_creature_hexproof: bool,
    token_creation_attempted_this_turn: bool,
    mountain_mana_bonus: u32,
    jace_loyalty_anytime: bool,
    planeswalker_loyalty_prohibited: bool,
    library_top_life_play: bool,
    library_top_play: bool,
    opposing_library_top_play: bool,
    exile_opposing_creature_deaths: bool,
    /// Presence of a lasting grant; its authoritative order is in HandSizeState.
    no_maximum_hand_size: bool,
    extra_land_plays_remaining: u64,
    extra_land_plays_granted: u64,
    nonland_permanents_entered_this_turn: u64,
    lands_entered_this_turn: u64,
    mount_or_vehicle_entries_this_turn: u64,
    spells_cast_this_turn: u64,
    dilemmas_faced_this_turn: u64,
    /// Persistent across turns; failed announcements and spell copies do not set it.
    has_cast_spell_this_game: bool,
    /// Turn-independent count, capped once a second Approach has been cast.
    approach_casts: u8,
    spell_mana_spent_this_turn: u64,
    instant_sorcery_cast_this_turn: u64,
    multicolored_cast_count: u8,
    creature_spells_cast_this_turn: u64,
    equip_activated_this_turn: bool,
    cards_drawn_this_turn: u64,
    scried_or_surveilled_this_turn: bool,
    surveilled_this_turn: bool,
    committed_crime_this_turn: bool,
    loyalty_ability_activated_this_turn: bool,
    planeswalker_loyalty_activated_this_turn: bool,
    legend_rule_ignored_this_turn: bool,
    damage_received_this_turn: u128,
    noncombat_damage_last_turn: bool,
    combat_damage_since_last_own_turn: bool,
    noncombat_damage_dealt_by_color_this_turn: [u128; 5],
    drew_in_own_draw_step: bool,
    cards_discarded_this_turn: u64,
    permanents_sacrificed_this_turn: u64,
    cards_library_to_graveyard_this_turn: u64,
    descended_this_turn: u64,
    cards_left_graveyard_this_turn: u64,
    cards_entered_graveyard_this_turn: u64,
    food_sacrificed_this_turn: bool,
    controlled_creature_died_this_turn: bool,
    controlled_creatures_died_this_turn: u64,
    controlled_creature_departures_this_turn: u64,
    controlled_creatures_exiled_this_turn: u64,
    life_gain_events_this_turn: u64,
    life_gained_this_turn: u128,
    life_lost_this_turn: u128,
    lost_life_last_turn: bool,
    attacked_this_turn: bool,
    /// Provider-independent history, not a once-per-source trigger-use flag.
    greatest_declared_attack_power_this_turn: Option<i128>,
    life: i128,
    poison_counters: u64,
    poison_counters_prohibited_until_cleanup: bool,
    /// Sparse non-poison counters; poison keeps its existing public fast path.
    other_player_counters: Option<Box<[u64; 4]>>,
    mana: Mana,
    library: SharedVec<CardId>, // top is last, bottom is first
    mulligans: u8,
    kept: bool,
    attempted_empty_draw: bool,
    // Subset of mana[3], retained across steps until this combat ends.
    combat_red_mana: u32,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl PlayerState {
    fn player_counter(&self, kind: crate::cards::PlayerCounterKind) -> u64 {
        if kind == crate::cards::PlayerCounterKind::Poison {
            return self.poison_counters;
        }
        self.other_player_counters
            .as_ref()
            .map_or(0, |c| c[kind.index() - 1])
    }
    fn player_counters(&self) -> crate::cards::PlayerCounters {
        let mut counters = crate::cards::PlayerCounters::default();
        for kind in crate::cards::PlayerCounterKind::ALL {
            counters.set(kind, self.player_counter(kind));
        }
        counters
    }

    fn can_pay_counter_cost(&self, cost: crate::cards::PlayerCounterCost) -> bool {
        self.player_counter(cost.kind) >= cost.amount
    }

    fn try_pay_counter_cost(&mut self, cost: crate::cards::PlayerCounterCost) -> bool {
        if !self.can_pay_counter_cost(cost) {
            return false;
        }
        let mut spent = crate::cards::PlayerCounters::default();
        spent.set(cost.kind, cost.amount);
        self.remove_player_counters(spent);
        true
    }

    fn remove_player_counters(&mut self, counters: crate::cards::PlayerCounters) {
        self.poison_counters = self
            .poison_counters
            .checked_sub(counters.poison)
            .or_rollback("chosen poison counters are present");
        if let Some(nonpoison) = &mut self.other_player_counters {
            let mut empty = true;
            for kind in crate::cards::PlayerCounterKind::ALL.into_iter().skip(1) {
                let amount = &mut nonpoison[kind.index() - 1];
                *amount = amount
                    .checked_sub(counters.get(kind))
                    .or_rollback("chosen player counters are present");
                empty &= *amount == 0;
            }
            if empty {
                self.other_player_counters = None;
            }
        }
    }

    fn add_player_counter(&mut self, kind: crate::cards::PlayerCounterKind, amount: u64) {
        if amount == 0 {
            return;
        }
        let slot = if kind == crate::cards::PlayerCounterKind::Poison {
            &mut self.poison_counters
        } else {
            &mut self
                .other_player_counters
                .get_or_insert_with(|| Box::new([0; 4]))[kind.index() - 1]
        };
        *slot = slot
            .checked_add(amount)
            .capacity("player counter quantity exhausted");
    }
}

fn is_zero_u32(value: &u32) -> bool {
    *value == 0
}

pub use rustmage_actions::CastFace;
pub use rustmage_actions::CastMethod;
pub use rustmage_actions::SneakPermission;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(untagged)]
pub enum CastColorPaymentSource {
    Collection {
        object: ObjectRef,
        #[serde(skip_serializing_if = "Option::is_none")]
        ability_origin: Option<u64>,
    },
    LinkedClass {
        object: ObjectRef,
        #[serde(skip_serializing_if = "Option::is_none")]
        ability_origin: Option<u64>,
        minimum_class_level: u8,
    },
    /// A resolution-created allowance survives loss of the printed ability.
    ControlledAllowance { object: ObjectRef, allowance: u64 },
}
impl CastColorPaymentSource {
    fn object(self) -> ObjectRef {
        match self {
            Self::Collection { object, .. }
            | Self::LinkedClass { object, .. }
            | Self::ControlledAllowance { object, .. } => object,
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct CastInfo {
    /// Captured permission to spend mana of any type on this particular spell.
    pub spend_any_mana: bool,
    /// The exact exiled card can spend any color, while explicit {C} still requires colorless.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub spend_any_color: bool,
    /// The chosen alternative requires every mana unit to come from a Treasure.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub treasure_mana_only: bool,
    /// The intrinsic fixed alternative chosen during casting, before cost modifiers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub printed_mana_alternative: Option<ManaCost>,
    /// Actual sacrifices for the spell's printed ranged cost, independent of other payments.
    #[serde(skip_serializing_if = "mana_lots::is_zero")]
    pub ranged_sacrifices: u64,
    /// Exact provider of the color-only spending permission for this spell.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_payment_source: Option<CastColorPaymentSource>,
    /// Exact spell replacement: only a stack-to-graveyard move becomes exile.
    pub exile_on_graveyard: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub permission_enters_tapped: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub bottom_on_graveyard: bool,
    /// Bound at successful cast, independent of subsequent control changes.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub return_to_hand_on_resolution: bool,
    /// Player who cast this exact spell; stack control changes do not alter history.
    pub caster: Player,
    /// Historical cast fact retained by this packet; copies are never cast.
    #[serde(skip)]
    pub first_spell_cast_this_game: bool,
    /// One-based cast sequence for this caster during the casting turn.
    #[serde(skip)]
    pub cast_ordinal: u64,
    #[serde(skip)]
    pub cast_from_own_hand: bool,
    /// This spell was the exact exiled foretold card immediately before it was cast.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub was_foretold: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub cast_during_casters_main_phase: bool,
    /// A non-targeted promise, declared before targets; absent until chosen.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gift: Option<GiftDeclaration>,
    /// The creature type declared while choosing this spell's targets.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chosen_creature_type: Option<crate::cards::CreatureType>,
    /// Chosen characteristics, independent of payment/permission method.
    pub face: CastFace,
    /// Canonical physical identity, distinct from the chosen inset definition.
    pub physical_card: Option<Card>,
    /// Actual mana spent on this cast, including additional mana costs.
    pub payment: Mana,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub treasure_mana_spent: bool,
    /// Number of mana units actually paid from sources that were Treasures at production.
    #[serde(skip_serializing_if = "mana_lots::is_zero")]
    pub treasure_mana_units: u64,
    /// Whether the caster controlled a permanent of the requested subtype after costs.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub controlled_subtype_at_cast: bool,
    /// Count at completion of the original cast; it is not a copied casting choice.
    #[serde(skip_serializing_if = "is_zero_u32")]
    pub modified_creatures_at_cast: u32,
    pub origin: Zone,
    /// Counter qualification captured before the exile-to-stack transition.
    pub stash_origin: bool,
    /// The spell came from an opponent-owned card carrying an ice counter in exile.
    #[serde(skip)]
    pub opposing_ice_exile: bool,
    pub method: CastMethod,
    /// A granted warp ability follows the original spell onto the stack, but is not copiable.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub granted_warp: bool,
    /// A fee captured from the exact origin permission chosen for this cast.
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub exile_play_surcharge: u32,
    /// The paid alternative-cost declaration; spell copies retain this fact.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub evoked: bool,
    /// The alternative mana base was declared through Spectacle.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub spectacle: bool,
    /// A spell copy retains the alternative-cost decision of its original.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub impending: bool,
    /// Life selected for Phyrexian symbols on this exact cast.
    #[serde(skip)]
    pub phyrexian_life: u16,
    /// The chosen branch of an independent mandatory additional cost.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_cost_route: Option<AdditionalCostRoute>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beheld_type: Option<crate::cards::CreatureType>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub behold_type_declared: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub behold_exiled: Option<ObjectRef>,
    /// Defender captured before the non-targeted Sneak return is paid.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sneak_defender: Option<CombatDefender>,
    /// Mana value of the exact creature returned as the Web-slinging cost, including zero.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub web_slinging_return_mana_value: Option<u64>,
    /// Optional additional mana paid to obtain this spell's flash timing.
    pub flash_surcharge: bool,
    /// Explicit optional additional cost, declared before targets; None until chosen.
    pub offspring: Option<bool>,
    /// Whether at least one optional kicker cost was chosen.
    pub kicker: Option<bool>,
    /// A bit per independently declared kicker cost, in printed order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kicker_slots: Option<u8>,
    /// The optional printed waterbend cost, retained by copies.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waterbend: Option<bool>,
    /// Whether this cast declared the optional teamwork cost. Copied with the spell.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub teamwork: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blight: Option<bool>,
    /// Exact cast declaration; its reserved sacrifice is held by the announcement.
    pub bargain: Option<bool>,
    pub evidence: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beheld: Option<bool>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CastInfo {
    pub(super) fn revealed_or_controlled_subtype(self) -> bool {
        self.beheld == Some(true) || self.controlled_subtype_at_cast
    }

    pub(super) fn choose_kicker(&mut self, slots: u8, independent: bool) {
        self.kicker = Some(slots != 0);
        self.kicker_slots = independent.then_some(slots);
    }

    pub(super) fn kicker_count(&self) -> u8 {
        self.kicker_slots
            .map_or(u8::from(self.kicker == Some(true)), |slots| {
                u8::try_from(slots.count_ones()).capacity("u8 has at most eight set bits")
            })
    }
}

/// One static effect granting a trigger template. Reattaching the provider
/// creates a new effect with a new timestamp, even for the same bearer.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct StaticTriggerOrigin {
    pub provider: ObjectRef,
    pub line: u16,
    pub fragment: u16,
    pub timestamp: u64,
    /// The fragment's template slot, also present in the enclosing trigger or use.
    #[serde(skip)]
    pub(super) ability: u16,
}

/// Frozen recipient and immutable program provenance, independent of later attachments.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct AttachmentTriggerView {
    pub grantor: ObjectRef,
    pub granting_card: Card,
    pub recipient: ObjectRef,
    /// The defending player captured for an attack or its combat damage.
    pub defender: Option<Player>,
    /// True when the actual creature owns an ability granted by the Equipment.
    pub granted: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub static_origin: Option<StaticTriggerOrigin>,
    /// For granted abilities, the copied static grantor or grant effect.
    /// For becomes-attached triggers, the uninterrupted attachment's origin.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<u64>,
}

/// Exact public source movement observed by a zone-change trigger (CR400.7e).
/// The packet's original `object` and source facts remain its last-known source.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TriggerSourceMoveView {
    pub before: ObjectRef,
    /// Ownership at departure, including when a token's slot is later reused.
    #[serde(skip)]
    pub(crate) owner: Player,
    pub after: ObjectRef,
    pub origin: Zone,
    pub destination: Zone,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub melded_after: Option<[ObjectRef; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merged_after: Option<Box<Vec<ObjectRef>>>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl TriggerSourceMoveView {
    pub(super) fn objects_after(&self) -> impl Iterator<Item = ObjectRef> {
        mutate::arrivals(
            &self.after,
            self.melded_after.as_ref(),
            self.merged_after.as_deref(),
        )
    }
}

/// A successful action's non-targeted subject, separate from source LKI.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ReflexiveSubjectView {
    pub object: ObjectRef,
    /// A newly performed action, rather than the originating trigger's event.
    #[serde(skip_serializing_if = "is_false")]
    pub action: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub additional_objects: Vec<ObjectRef>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn is_false(value: &bool) -> bool {
    !*value
}

fn serialize_tap_mana_bonus<S: serde::Serializer>(
    bonus: &Option<Box<ManaTapBonus>>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match bonus.as_deref() {
        Some(ManaTapBonus {
            fixed: [0, 0, 0, red, 0, 0],
            amount: 0,
            colorless: 0,
            land_at_tap: None,
            artifact_token_at_tap: false,
            creature_at_tap: false,
            ..
        }) => serializer.serialize_u32(*red),
        Some(ManaTapBonus {
            fixed,
            amount: 0,
            colorless: 0,
            land_at_tap: None,
            artifact_token_at_tap: false,
            creature_at_tap: false,
            ..
        }) => fixed.serialize(serializer),
        Some(bonus) => bonus.serialize(serializer),
        None => serializer.serialize_none(),
    }
}

/// An inherent game-rule ability has no object or card as its source.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum SourceLessRule {
    Radiation,
    Speed,
    InitiativeUpkeep,
    InitiativeCombatDamage,
    InitiativeTaken,
}

/// Cold last-known facts for a relational target that changed zones.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TargetTypeLki {
    kinds: u16,
    creature_types: subtypes::CreatureTypeSet,
}

/// A source that changed name or mana value after the ability was created.
/// Keep the pair together so both use the same last-known characteristics.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SourceDetailsLki {
    name: &'static str,
    mana_value: u64,
}

/// Rare targeting facts that survive the referenced objects leaving.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct TargetingLki {
    source_details: Option<SourceDetailsLki>,
    source_combat_opponents: Option<SharedVec<SourceCombatOpponent>>,
    target_types: legality_work::Rows<(ObjectRef, TargetTypeLki)>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SourceCombatOpponent {
    reference: ObjectRef,
    blocking: bool,
}

impl SourceCombatOpponent {
    fn capture(
        source: CardId,
        blocks: &legality_work::Rows<(CardId, CardId)>,
        objects: &legality_work::object_store::Table,
    ) -> SharedVec<Self> {
        let mut rows = Vec::new();
        for &(blocker, attacker) in blocks {
            let (other, blocking) = if attacker == source {
                (blocker, true)
            } else if blocker == source {
                (attacker, false)
            } else {
                continue;
            };
            rows.push(SourceCombatOpponent {
                reference: ObjectRef {
                    card: other,
                    generation: objects[other as usize].generation,
                },
                blocking,
            });
        }
        linear::order(&mut rows, |row| linear::identity(Some(row.reference)));
        SharedVec::from(rows)
    }
}

impl SpellView {
    fn needs_combat_opponents(&self) -> bool {
        self.program().is_some_and(|(targets, program)| {
            program.contains(&Instruction::ShuffleSourceAndCombatOpponents)
                || targets.visit_target_predicates(|predicate| {
                    matches!(
                        predicate,
                        TargetPredicate::CombatOpponentOfSource | TargetPredicate::BlockedBySource
                    )
                })
        })
    }
}

/// Last controlled characteristics of an ability source when it leaves the
/// battlefield. The packet's event-time DamageFacts remain unchanged.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SourceTargetLki {
    owner: Player,
    controller: Player,
    kinds: u16,
    colors: u8,
}

/// Object-backed stack source, absent for inherent game-rule abilities.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct StackSourceView {
    /// Rules text frozen when this instance of the ability was created (CR 113.7a).
    #[serde(skip_serializing_if = "TextChanges::is_empty")]
    pub text_changes: TextChanges,
    pub id: CardId,
    pub object: ObjectRef,
    pub card: Card,
    pub facts: DamageFacts,
    #[serde(skip)]
    pub(crate) target_lki: Option<SourceTargetLki>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SpellView {
    /// Owned source identity and last-known facts; inherent rules have no source.
    pub(crate) source: Option<StackSourceView>,
    /// Present only for an inherent rule ability; its legacy source fields are
    /// not authoritative. This field is owned by stack copies and snapshots.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) source_less_rule: Option<SourceLessRule>,
    // Number of additional instances, zero for ordinary/published packets.
    // Frozen mana-event packets and typed snapshots retain this owned witness;
    // the JSON control plane restores opaque snapshot handles, never packets.
    #[serde(skip)]
    pub(crate) additional_triggers: usize,
    /// Actual loyalty counters removed during the committed activation cost.
    #[serde(skip)]
    pub(crate) loyalty_counters_paid: u64,
    /// Frozen source-wide addition to a mana activation's life cost.
    #[serde(skip)]
    pub(crate) mana_activation_life_increase: u64,
    /// Declared nonmana counter cost; paid is set only by the committed cost executor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_counter_payment: Option<SourceCounterPaymentView>,
    /// Successful exact exile results paid by this ability's printed-symbol cost.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[allow(
        clippy::box_collection,
        reason = "Rare owned cost results use one pointer in ordinary packets"
    )]
    pub exiled_symbol_cards: Option<Box<Vec<ObjectRef>>>,
    /// Exact exile incarnations paid as materials of this craft activation.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[allow(clippy::box_collection)]
    pub craft_materials: Option<Box<Vec<ObjectRef>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paid_additional_cost: Option<Box<PaidAdditionalCostView>>,
    /// Exact public card incarnations captured by an exile-batch trigger.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[allow(clippy::box_collection)]
    pub exiled_trigger_cards: Option<Box<Vec<ObjectRef>>>,
    /// Exact pre-stack exile links retained only through this casting proposal (CR 601.2i).
    #[serde(skip)]
    #[allow(clippy::box_collection)]
    pub(crate) proposed_play_links: Option<Box<Vec<LinkedExileView>>>,
    /// Last battlefield controllers of exact targets or attachment bearers used by this packet.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[allow(clippy::box_collection)]
    pub target_controller_lki: Option<Box<Vec<(ObjectRef, Player)>>>,
    /// Exact departure facts for changed source details or relational target constraints.
    #[serde(skip)]
    pub(crate) targeting_lki: Option<Box<TargetingLki>>,
    /// Public card-type or color slots retained through copying and retargeting.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[allow(clippy::box_collection)]
    pub target_type_slots: Option<Box<Vec<u16>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gift: Option<Box<GiftContext>>,
    pub reflexive_subject: Option<Box<ReflexiveSubjectView>>,
    pub source_move: Option<Box<TriggerSourceMoveView>>,
    pub borrowed_slot: Option<u64>,
    /// Paired acquired abilities share a link cohort even when their use slots differ.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acquired_link_cohort: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub self_granted_activation: Option<Box<SelfGrantedActivationContext>>,
    pub crew: Option<Box<CrewContext>>,
    pub cast_event: Option<Box<CastPaymentEvent>>,
    /// Exact non-target subjects fixed when the triggering spell was cast.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cast_creature_subjects: Option<Box<CastCreatureSubjectsView>>,
    pub copy_event: Option<Box<stack_copies::CopyEvent>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_copy_recipe: Option<Box<CopyRecipe>>,
    /// A newly acquired copied ability is independent even for an identical
    /// blueprint. Printed abilities retain None through removal and restoration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_ability_origin: Option<u64>,
    #[serde(skip)]
    pub(crate) backup: Option<Box<backup::BackupSnapshot>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub captured_artifact_copy: Option<Box<CopyRecipe>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[allow(clippy::box_collection)]
    pub target_allocations: Option<Box<Vec<TargetAllocation>>>,
    /// Public resolving division frozen at announcement, not source-departure LKI.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub announced_division: Option<Box<u64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[allow(clippy::box_collection)]
    pub mana_copy_sources: Option<Box<Vec<(ManaCopySource, u64)>>>,
    #[serde(skip)]
    mana_provenance: Option<Box<mana_lots::SpellManaProvenance>>,
    #[serde(skip)]
    activation_mana_payment: activations::ActivationManaPayment,
    /// Frozen before paying any costs, independently of later source last-known facts.
    #[serde(skip)]
    activation_began_as_artifact: bool,
    pub is_copy: bool,
    /// Defender of the unblocked attacker returned for a hand activation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ninjutsu_defender: Option<CombatDefender>,
    pub delayed_sacrifice: Option<Box<DelayedSacrificeView>>,
    pub delayed_warp_exile: Option<Box<DelayedWarpExileView>>,
    #[serde(serialize_with = "ReturnLinkView::serialize_private_return")]
    pub return_link: Option<Box<ReturnLinkView>>,
    /// Chosen X, retained independently by a spell and its own entry-trigger packets.
    pub x: Option<u32>,
    /// Full-width X for loyalty costs, retained by ability copies and snapshots.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loyalty_x: Option<u64>,
    /// Frozen stat limit while announcing a modal trigger, independent of a spell's X.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modal_choice_limit: Option<u8>,
    /// Number of objects available to a quantity-bound reflexive trigger.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reflexive_target_limit: Option<u32>,
    pub attachment_trigger: Option<Box<AttachmentTriggerView>>,
    /// Immutable triggered program supplied by an exact linked acquisition.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acquired_trigger_definition: Option<Card>,
    pub cast: Option<CastInfo>,
    /// The exact event object; this is a non-targeted reference, never rebound.
    pub entering_object: Option<ObjectRef>,
    /// Paid kicker count on this exact source's entry event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_kicker_count: Option<std::num::NonZeroU8>,
    /// Spectacle choice carried by the spell that supplied this exact entrant.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub entry_spectacle: bool,
    /// Private latest battlefield facts for an exact entrant instructed to explore.
    #[serde(skip)]
    pub(crate) entering_explorer: Option<Box<ExplorerView>>,
    /// Historical qualification of an entry trigger; never inherited by reincarnations.
    pub evidence_collected: bool,
    pub id: u64,
    pub kind: StackKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_transform: Option<u64>,
    /// Current split second on a spell, computed for public views.
    #[serde(skip_serializing_if = "is_false")]
    pub split_second: bool,
    pub source_keywords: Keywords,
    pub source_tapped: bool,
    /// Unrestricted triggered mana frozen when this mana ability's source was tapped.
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "serialize_tap_mana_bonus"
    )]
    pub mana_tap_bonus: Option<Box<ManaTapBonus>>,
    pub source_attachment: Option<ObjectRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_attached_player: Option<Player>,
    pub damage_event: Option<DamageTriggerView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub damage_received: Option<Box<DamageReceivedView>>,
    pub creature_combat_event: Option<Box<CreatureCombatEventView>>,
    pub discard_event: Option<DiscardTriggerView>,
    pub draw_event: Option<DrawTriggerView>,
    pub life_event: Option<LifeTriggerView>,
    /// Number chosen for the bottom during the scry that created this trigger.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scried_to_bottom: Option<std::num::NonZeroU32>,
    /// Roll that caused this trigger; subsequent rolls do not change its result.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dice_event: Option<Box<DiceTriggerView>>,
    /// Non-targeted player captured when an ability triggered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_player: Option<Player>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counter_placement: Option<Box<CounterPlacementView>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[allow(clippy::box_collection)]
    pub source_counter_lki: Option<Box<Vec<SourceCounterQuantityView>>>,
    /// Selected public source facts; refreshed before its complete departure batch.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_quantity_lki: Option<Box<SourceQuantityView>>,
    /// Exact independent event object and selected public departure facts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_object: Option<Box<EventObjectView>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manifest_event: Option<Box<ManifestDreadEvent>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sacrificed_toughness: Option<Box<i128>>,
    /// Mana value frozen before an additional sacrifice cost changes the object.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sacrificed_mana_value: Option<Box<u64>>,
    /// Last-known power of the successfully sacrificed permanent for a reflexive ability.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sacrificed_power: Option<Box<i128>>,
    pub related_stack: Option<StackLink>,
    pub targets: Vec<BoundTarget>,
    pub mode: Option<u16>,
    pub controller: Player,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SpellView {
    /// The original exile identity is needed to dispatch linked triggers when a cast commits.
    /// Neither player receives that receipt in an observation of the proposed spell.
    pub(super) fn observation_copy(&self, game: &Game, viewer: Player) -> Self {
        let mut view = self.clone();
        view.proposed_play_links = None;
        if let Some(link) = &mut view.return_link
            && link.private
        {
            if game.can_observe_private_return(viewer, link) {
                // The serializer suppresses private links on all raw packets.
                // This copy belongs only to the authorized viewer.
                link.private = false;
            } else {
                view.return_link = None;
            }
        }
        view
    }

    fn tap_mana_bonus<W: ability_world::CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
    ) -> mana_tap_bonus::ManaTapReceipt {
        let source = self.mana_activation_key().and_then(|key| {
            key.definition
                .activation(key.ability)
                .cost
                .tap
                .then_some(key.source)
        });
        self.mana_tap_bonus
            .as_deref()
            .copied()
            .unwrap_or_default()
            .with_event_effects(world, self.controller, source)
    }

    pub(super) fn remember_source_types_at_departure(&mut self, before: &ObjectView) -> bool {
        if let Some(source) = &mut self.source
            && source.object == before.reference
        {
            source.facts.kinds = before.kinds;
            source.facts.card = before.card;
            source.facts.granted_subtypes = before.granted_subtypes;
            true
        } else {
            false
        }
    }

    pub(super) fn remember_source_target_lki_at_departure(&mut self, before: &ObjectView) {
        if before.zone == Zone::Stack
            && let Some(event) = &mut self.cast_event
            && event.object == before.reference
        {
            event.colors = before.colors;
            // This effect compares the spell as it last existed on the stack.
            // Other cast events still describe the type at commitment.
            if self.program().is_some_and(|(_, program)| {
                program.contains(&Instruction::ExileCastSpellThenCastSharedType)
            }) {
                self.cast_event.as_mut().or_rollback("matched cast").kinds = before.kinds;
            }
        }
        if let Some(source) = &mut self.source
            && source.object == before.reference
            && self.kind != StackKind::Spell
        {
            source.target_lki = Some(SourceTargetLki {
                owner: before.owner,
                controller: before.controller,
                kinds: before.kinds,
                colors: before.colors,
            });
            // Most sources leave with their original name and mana value.
            // Avoid adding a full-width value to every spell and ability.
            if before.name != source.facts.name
                || before.source_mana_value != source.facts.source_mana_value
            {
                self.targeting_lki.get_or_insert_default().source_details =
                    Some(SourceDetailsLki {
                        name: before.name,
                        mana_value: before.source_mana_value,
                    });
            } else if let Some(facts) = &mut self.targeting_lki {
                facts.source_details = None;
                if facts.target_types.is_empty() && facts.source_combat_opponents.is_none() {
                    self.targeting_lki = None;
                }
            }
        }
    }

    /// Keep uncommitted targets and cost reveals private in viewer projections.
    pub(super) fn redact_uncommitted_targets(&mut self) {
        self.targets.clear();
        self.target_type_slots = None;
        self.target_allocations = None;
        self.target_controller_lki = None;
        self.clear_target_type_lki();
        if self.event_object.as_ref().is_some_and(|event| {
            matches!(
                event.facts,
                EventObjectFacts::RevealedCostCreature { .. }
                    | EventObjectFacts::RevealedCreatureType(_)
            )
        }) {
            self.event_object = None;
        }
    }
    // Legacy triggered and activated packets can lack a typed ability entry.
    fn has_typed_ability(&self) -> bool {
        match self.kind {
            StackKind::TriggeredAbility { ability } => self
                .trigger_definition()
                .triggers()
                .get(usize::from(ability))
                .is_some(),
            StackKind::ActivatedAbility { ability } => self.source.is_some_and(|source| {
                source
                    .card
                    .activations()
                    .get(usize::from(ability))
                    .is_some()
            }),
            _ => true,
        }
    }

    fn attachment_reference(
        &self,
        objects: &legality_work::object_store::Table,
    ) -> Option<ObjectRef> {
        equipment::current_or_last_attachment(objects, self.source?.object, self.source_attachment)
    }

    fn reads_attached_controller(&self) -> bool {
        if !self.has_typed_ability() {
            return false;
        }
        let reads = |body: &[Instruction]| {
            body.iter()
                .any(|op| matches!(op, Instruction::RememberAttachedController { .. }))
        };
        self.program().is_some_and(|(_, body)| reads(body))
            || self
                .modes()
                .is_some_and(|modes| modes.iter().any(|mode| reads(mode.program)))
    }

    fn remember_departed_controller(&mut self, before: &ObjectView) {
        let history = self
            .target_controller_lki
            .get_or_insert_with(|| Box::new(Vec::new()));
        if !history
            .iter()
            .any(|(reference, _)| *reference == before.reference)
        {
            history.push((before.reference, before.controller));
        }
    }

    pub(super) fn departed_controller(&self, object: ObjectRef) -> Option<Player> {
        self.target_controller_lki
            .as_ref()?
            .iter()
            .find_map(|(reference, player)| (*reference == object).then_some(*player))
    }

    fn needs_source_copy_lki(&self) -> bool {
        if !self.has_typed_ability() {
            return false;
        }
        let copies_source =
            |program: &[Instruction]| program.iter().any(|op| op.copies_subject(Subject::Source));
        // A trigger can be waiting for its mode choice when its source leaves.
        self.program()
            .is_some_and(|(_, program)| copies_source(program))
            || self
                .modes()
                .is_some_and(|modes| modes.iter().any(|mode| copies_source(mode.program)))
    }
    fn needs_target_controller_lki(&self) -> bool {
        self.reads_target_relation(|constraint| {
            matches!(
                constraint,
                TargetGroupConstraint::DifferentControllers
                    | TargetGroupConstraint::ControllerOfPlayerGroup(_)
            )
        })
    }
    pub(super) fn source_details_lki(&self) -> Option<SourceDetailsLki> {
        self.targeting_lki.as_ref()?.source_details
    }
    pub(super) fn clear_target_type_lki(&mut self) {
        if let Some(facts) = &mut self.targeting_lki {
            if facts.source_details.is_some() || facts.source_combat_opponents.is_some() {
                facts.target_types = Default::default();
            } else {
                self.targeting_lki = None;
            }
        }
    }
    pub(super) fn target_type_lki(&self, object: ObjectRef) -> Option<TargetTypeLki> {
        self.targeting_lki
            .as_ref()?
            .target_types
            .iter()
            .find_map(|(reference, facts)| (*reference == object).then_some(*facts))
    }
    fn needs_target_relation_lki(&self, required: TargetGroupConstraint) -> bool {
        self.reads_target_relation(|constraint| constraint == required)
    }

    fn reads_target_relation(&self, matches: impl Fn(TargetGroupConstraint) -> bool) -> bool {
        if !self.has_typed_ability() {
            return false;
        }
        let needs = |spec: TargetSpec| spec.rule.group_constraint().is_some_and(&matches);
        self.program().is_some_and(|(plan, _)| match plan {
            TargetPlan::Single(spec) => needs(spec),
            TargetPlan::Random(rule) => needs(TargetSpec::one(rule)),
            TargetPlan::Groups(groups) => groups.iter().copied().any(needs),
        })
    }
    /// Heap-owned continuation payloads; inline packet storage is counted by its container.
    pub(super) fn owned_bytes(&self) -> usize {
        self.exiled_trigger_cards.as_ref().map_or(0, |r| {
            std::mem::size_of::<Vec<ObjectRef>>() + r.len() * std::mem::size_of::<ObjectRef>()
        }) + self.exiled_symbol_cards.as_ref().map_or(0, |r| {
            std::mem::size_of::<Vec<ObjectRef>>() + r.len() * std::mem::size_of::<ObjectRef>()
        }) + self.proposed_play_links.as_ref().map_or(0, |links| {
            std::mem::size_of::<Vec<LinkedExileView>>() + std::mem::size_of_val(links.as_slice())
        }) + self.craft_materials.as_ref().map_or(0, |r| {
            std::mem::size_of::<Vec<ObjectRef>>() + r.len() * std::mem::size_of::<ObjectRef>()
        }) + self
            .self_granted_activation
            .as_ref()
            .map_or(0, |_| std::mem::size_of::<SelfGrantedActivationContext>())
            + self
                .backup
                .as_ref()
                .map_or(0, |_| std::mem::size_of::<backup::BackupSnapshot>())
            + self.cast_creature_subjects.as_ref().map_or(0, |event| {
                std::mem::size_of::<CastCreatureSubjectsView>()
                    + event.objects.len() * std::mem::size_of::<ObjectRef>()
            })
            + self
                .event_object
                .as_ref()
                .map_or(0, |event| event.owned_bytes())
            + self.dice_event.as_deref().map_or(0, std::mem::size_of_val)
            + self
                .counter_placement
                .as_ref()
                .map_or(0, |_| std::mem::size_of::<CounterPlacementView>())
            + self.manifest_event.as_ref().map_or(0, |event| {
                std::mem::size_of::<ManifestDreadEvent>()
                    + event.graveyard_cards.len() * std::mem::size_of::<ObjectRef>()
            })
            + self
                .captured_artifact_copy
                .as_ref()
                .map_or(0, |_| std::mem::size_of::<CopyRecipe>())
            + self.mana_copy_sources.as_ref().map_or(0, |sources| {
                std::mem::size_of::<Vec<(ManaCopySource, u64)>>()
                    + sources.len() * std::mem::size_of::<(ManaCopySource, u64)>()
            })
            + self
                .mana_provenance
                .as_ref()
                .map_or(0, |provenance| provenance.owned_bytes())
            + self.copy_event.as_ref().map_or(0, |event| {
                std::mem::size_of::<stack_copies::CopyEvent>() + event.spell.owned_bytes()
            })
            + self.source_quantity_lki.as_ref().map_or(0, |facts| {
                std::mem::size_of::<SourceQuantityView>()
                    + facts.attached_equipment.as_ref().map_or(0, |equipment| {
                        equipment.len() * std::mem::size_of::<ObjectRef>()
                    })
            })
            + self.source_counter_lki.as_ref().map_or(0, |facts| {
                std::mem::size_of::<Vec<SourceCounterQuantityView>>()
                    + facts.len() * std::mem::size_of::<SourceCounterQuantityView>()
            })
            + self.target_type_slots.as_ref().map_or(0, |v| {
                std::mem::size_of::<Vec<u16>>() + v.len() * std::mem::size_of::<u16>()
            })
            + self.targeting_lki.as_ref().map_or(0, |facts| {
                std::mem::size_of::<TargetingLki>()
                    + facts.target_types.len() * std::mem::size_of::<(ObjectRef, TargetTypeLki)>()
                    + facts.source_combat_opponents.as_ref().map_or(0, |rows| {
                        std::mem::size_of::<Vec<SourceCombatOpponent>>()
                            + rows.len() * std::mem::size_of::<SourceCombatOpponent>()
                    })
            })
            + self.target_controller_lki.as_ref().map_or(0, |v| {
                std::mem::size_of::<Vec<(ObjectRef, Player)>>()
                    + v.len() * std::mem::size_of::<(ObjectRef, Player)>()
            })
            + self
                .gift
                .as_ref()
                .map_or(0, |_| std::mem::size_of::<GiftContext>())
            + self
                .mana_tap_bonus
                .as_ref()
                .map_or(0, |_| std::mem::size_of::<ManaTapBonus>())
            + self
                .source_move
                .as_ref()
                .map_or(0, |_| std::mem::size_of::<TriggerSourceMoveView>())
            + self.reflexive_subject.as_ref().map_or(0, |v| {
                std::mem::size_of::<ReflexiveSubjectView>()
                    + v.additional_objects.len() * std::mem::size_of::<ObjectRef>()
            })
            + self
                .cast_event
                .as_ref()
                .map_or(0, |_| std::mem::size_of::<CastPaymentEvent>())
            + self
                .source_copy_recipe
                .as_ref()
                .map_or(0, |_| std::mem::size_of::<CopyRecipe>())
            + self.return_link.as_ref().map_or(0, |link| {
                std::mem::size_of::<ReturnLinkView>() + link.companions_bytes()
            })
            + self
                .damage_received
                .as_ref()
                .map_or(0, |_| std::mem::size_of::<DamageReceivedView>())
            + self
                .creature_combat_event
                .as_ref()
                .map_or(0, |_| std::mem::size_of::<CreatureCombatEventView>())
            + self
                .paid_additional_cost
                .as_ref()
                .map_or(0, |_| std::mem::size_of::<PaidAdditionalCostView>())
            + self.delayed_sacrifice.as_ref().map_or(0, |d| d.bytes())
            + self.crew.as_ref().map_or(0, |c| c.bytes())
            + self
                .delayed_warp_exile
                .as_ref()
                .map_or(0, |_| std::mem::size_of::<DelayedWarpExileView>())
            + self
                .sacrificed_toughness
                .as_ref()
                .map_or(0, |_| std::mem::size_of::<i128>())
            + self
                .sacrificed_mana_value
                .as_ref()
                .map_or(0, |_| std::mem::size_of::<u64>())
            + self
                .sacrificed_power
                .as_ref()
                .map_or(0, |_| std::mem::size_of::<i128>())
            + self
                .announced_division
                .as_ref()
                .map_or(0, |_| std::mem::size_of::<u64>())
            + self.target_allocations.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<TargetAllocation>>()
                    + rows.len() * std::mem::size_of::<TargetAllocation>()
            })
            + self.targets.len() * std::mem::size_of::<BoundTarget>()
            + self
                .attachment_trigger
                .as_ref()
                .map_or(0, |_| std::mem::size_of::<AttachmentTriggerView>())
    }
    /// Source-relative targets refer to the tracked public incarnation, without
    /// rebinding a later departure/reentry or replacing source LKI.
    pub(crate) fn target_source(&self) -> ObjectRef {
        self.source_move
            .as_ref()
            .map(|event| event.after)
            .unwrap_or_else(|| {
                self.source
                    .or_rollback("source-relative operation needs an object source")
                    .object
            })
    }

    /// The inherent rule responsible for a source-less ability, if any.
    pub fn source_less_rule(&self) -> Option<SourceLessRule> {
        self.source_less_rule
    }

    /// Return real source data, or None for an inherent player ability.
    pub fn source(&self) -> Option<StackSourceView> {
        self.source
    }

    /// Change the definition of a physical-source packet during face or grant selection.
    pub(crate) fn set_source_definition(&mut self, definition: Card) {
        assert!(
            self.source_less_rule.is_none(),
            "inherent rules have no source definition"
        );
        self.source
            .as_mut()
            .or_rollback("inherent rules have no source definition")
            .card = definition;
    }

    /// Source identity for consumers that can also encounter inherent rules.
    pub fn source_identity(&self) -> Option<(ObjectRef, Card)> {
        self.source().map(|source| (source.object, source.card))
    }

    /// Characteristics of this stack spell, independent of actual mana paid.
    pub fn mana_value(&self) -> u64 {
        if self
            .source_copy_recipe
            .as_ref()
            .is_some_and(|r| r.exceptions.has_no_mana_cost())
        {
            return 0;
        }
        let Some(source) = self.source() else {
            return 0;
        };
        // A transforming back-face spell, including a transforming spell copy,
        // derives its mana value from the physical front face (CR 202.3b).
        let mana_face = self
            .cast
            .filter(|cast| cast.face == CastFace::Back)
            .and_then(|cast| cast.physical_card)
            .filter(|front| front.transforming_double_face())
            .unwrap_or(source.card);
        mana_face.fixed_mana_value()
            + if self.kind == StackKind::Spell {
                u64::from(mana_face.x_symbols()) * u64::from(self.x.unwrap_or(0))
            } else {
                0
            }
    }
    pub(crate) fn trigger_definition(&self) -> Card {
        self.acquired_trigger_definition.unwrap_or_else(|| {
            self.attachment_trigger
                .as_ref()
                .filter(|event| event.granted)
                .map_or(
                    self.source.or_rollback("object-backed stack kind").card,
                    |event| event.granting_card,
                )
        })
    }

    fn triggered_ability(&self) -> &'static crate::cards::TriggeredAbility {
        let StackKind::TriggeredAbility { ability } = self.kind else {
            panic!("expected a triggered ability packet")
        };
        &self.trigger_definition().triggers()[usize::from(ability)]
    }

    pub(crate) fn modes(&self) -> Option<&'static [SpellMode]> {
        match self.kind {
            StackKind::Spell => match self.source?.card.effect() {
                Effect::Modal(modes) => Some(modes),
                _ => None,
            },
            StackKind::TriggeredAbility { ability } => match self.trigger_definition().triggers()
                [ability as usize]
                .program
                .first()
            {
                Some(Instruction::Modal { modes, .. }) => Some(modes),
                _ => None,
            },
            StackKind::ActivatedAbility { ability } => {
                self.source?.card.activation(ability).modes()
            }
            StackKind::DelayedSacrifice
            | StackKind::DelayedWarpExile
            | StackKind::SiegeDefeat
            | StackKind::DecayedAttack
            | StackKind::SuspendTick
            | StackKind::SuspendCast
            | StackKind::ExileCounterTick { .. }
            | StackKind::ExileLandfallReturn { .. }
            | StackKind::ExileCounterCast { .. }
            | StackKind::ReboundCast
            | StackKind::GrantedMadness
            | StackKind::CopyEndStepSacrifice
            | StackKind::CopyEndStepConditionalSacrifice
            | StackKind::CasualtyCopy
            | StackKind::ConspireCopy
            | StackKind::DelayedReturn
            | StackKind::DelayedTokenCreation { .. } => None,
            StackKind::DelayedManifestDread | StackKind::InherentRule { .. } => None,
        }
    }
    pub(crate) fn mode_count_and_limit(&self, mode: usize) -> Option<(u8, u32)> {
        if !matches!(self.kind, StackKind::TriggeredAbility { .. }) {
            return None;
        }
        let Instruction::Modal { selection, .. } = self.triggered_ability().program.first()? else {
            return None;
        };
        match selection {
            ModeSelection::MayDecline if mode == 0 => Some((0, 0)),
            ModeSelection::UpToX(counts) => Some((counts[mode], self.x.unwrap_or(0))),
            ModeSelection::UpToStat { counts, .. } => Some((
                counts[mode],
                self.modal_choice_limit
                    .map(u32::from)
                    .or(self.x)
                    .unwrap_or(0),
            )),
            _ => None,
        }
    }
    pub(crate) fn program(&self) -> Option<(TargetPlan, &'static [Instruction])> {
        if self.kind != StackKind::Spell
            && let Some(modes) = self.modes()
        {
            return self
                .mode
                .and_then(|mode| modes.get(usize::from(mode)))
                .map(|mode| (mode.targets, mode.program));
        }
        match self.kind {
            StackKind::TriggeredAbility { ability } => {
                let a = &self.trigger_definition().triggers()[ability as usize];
                let targets = match a.targets {
                    TargetPlan::Single(mut spec)
                        if matches!(
                            spec.rule,
                            TargetRule::GraveCreaturePower { maximum: None, .. }
                        ) =>
                    {
                        let TargetRule::GraveCreaturePower {
                            excluded_subtype, ..
                        } = spec.rule
                        else {
                            unreachable!()
                        };
                        spec.rule = TargetRule::GraveCreaturePower {
                            excluded_subtype,
                            maximum: Some(self.source?.facts.power),
                        };
                        TargetPlan::Single(spec)
                    }
                    plan => plan,
                };
                Some((targets, a.program))
            }
            StackKind::ActivatedAbility { ability } => {
                let a = &self.source?.card.activation(ability);
                Some((a.targets, a.program))
            }
            StackKind::Spell
                if self
                    .cast
                    .is_some_and(|cast| cast.method == CastMethod::Mutate) =>
            {
                Some((mutate::TARGET, &[]))
            }
            StackKind::Spell
                if self
                    .cast
                    .is_some_and(|cast| cast.method == CastMethod::Overload) =>
            {
                Some((TargetPlan::NONE, self.source?.card.overload()?.program))
            }
            StackKind::Spell => self
                .cast
                .filter(|cast| cast.method == CastMethod::Cleave)
                .and_then(|_| self.source?.card.cleave())
                .map(|spec| (spec.targets, spec.program))
                .or_else(|| self.awakened().map(|spec| (spec.targets, spec.program)))
                .or_else(|| self.source?.card.spell_program(self.mode))
                .map(|(plan, program)| {
                    let promised = self
                        .cast
                        .is_some_and(|c| matches!(c.gift, Some(GiftDeclaration::Promised { .. })));
                    let plan = if promised {
                        self.source
                            .or_rollback("object-backed stack kind")
                            .card
                            .gift()
                            .map_or(plan, |gift| gift.promised_targets)
                    } else {
                        plan
                    };
                    let plan = if self.cast.is_some_and(|c| c.teamwork == Some(true)) {
                        self.source
                            .or_rollback("object-backed stack kind")
                            .card
                            .teamwork()
                            .and_then(|s| s.paid_targets)
                            .unwrap_or(plan)
                    } else {
                        plan
                    };
                    let plan = if self.cast.is_some_and(|c| c.kicker == Some(true)) {
                        self.source
                            .or_rollback("object-backed stack kind")
                            .card
                            .kicked_targets()
                            .unwrap_or(plan)
                    } else {
                        plan
                    };
                    let plan = if self.cast.is_some_and(|c| c.bargain == Some(true)) {
                        self.source
                            .or_rollback("spell has a source")
                            .card
                            .bargain_targets()
                            .unwrap_or(plan)
                    } else {
                        plan
                    };
                    (plan, program)
                }),
            StackKind::CasualtyCopy => Some((TargetPlan::NONE, &[Instruction::CopyCasualtySpell])),
            StackKind::ConspireCopy => Some((TargetPlan::NONE, &[Instruction::COPY_SPELL])),
            StackKind::ExileCounterTick { .. } => {
                Some((TargetPlan::NONE, &[Instruction::ResolveExileCounterTick]))
            }
            StackKind::ExileLandfallReturn { .. } => Some((
                TargetPlan::NONE,
                &[
                    Instruction::OfferExileLandfallCounter,
                    Instruction::ApplyExileLandfallCounter {
                        return_source: false,
                    },
                    Instruction::Skip(2),
                    Instruction::ApplyExileLandfallCounter {
                        return_source: true,
                    },
                    Instruction::Draw(PlayerSet::Controller, AmountValue::MovedCount),
                ],
            )),
            StackKind::ExileCounterCast { .. } => {
                Some((TargetPlan::NONE, &[Instruction::ResolveExileCounterCast]))
            }
            StackKind::SuspendTick => Some((TargetPlan::NONE, &[Instruction::ResolveSuspendTick])),
            StackKind::SuspendCast => Some((TargetPlan::NONE, &[Instruction::ResolveSuspendCast])),
            StackKind::ReboundCast => Some((TargetPlan::NONE, &[Instruction::ResolveReboundCast])),
            StackKind::GrantedMadness => {
                Some((TargetPlan::NONE, &[Instruction::OfferGrantedMadnessCast]))
            }
            StackKind::DecayedAttack => {
                Some((TargetPlan::NONE, &[Instruction::SacrificeSourceAtEndCombat]))
            }
            StackKind::CopyEndStepSacrifice => {
                Some((TargetPlan::NONE, &[Instruction::SacrificeSource]))
            }
            StackKind::CopyEndStepConditionalSacrifice => Some((
                TargetPlan::NONE,
                &[Instruction::SacrificeSourceIfNoPlaneswalker],
            )),
            StackKind::DelayedTokenCreation { .. } => Some((
                TargetPlan::NONE,
                &[Instruction::ResolveDelayedTokenCreation],
            )),
            StackKind::DelayedManifestDread => {
                Some((TargetPlan::NONE, &[Instruction::ManifestDread]))
            }
            StackKind::DelayedReturn => {
                Some((TargetPlan::NONE, &[Instruction::ResolveDelayedReturn]))
            }
            StackKind::DelayedSacrifice => {
                Some((TargetPlan::NONE, &[Instruction::SacrificeDelayedTokens]))
            }
            StackKind::DelayedWarpExile => {
                Some((TargetPlan::NONE, &[Instruction::ExileWarpedPermanent]))
            }
            StackKind::SiegeDefeat => Some((TargetPlan::NONE, &[Instruction::ResolveSiegeDefeat])),
            StackKind::InherentRule {
                rule: SourceLessRule::Radiation,
                ..
            } => Some((TargetPlan::NONE, &[Instruction::ResolveRadiation])),
            StackKind::InherentRule {
                rule: SourceLessRule::Speed,
                ..
            } => Some((TargetPlan::NONE, &[Instruction::IncreaseSpeed])),
            StackKind::InherentRule {
                rule:
                    SourceLessRule::InitiativeUpkeep
                    | SourceLessRule::InitiativeCombatDamage
                    | SourceLessRule::InitiativeTaken,
                ..
            } => Some((TargetPlan::NONE, &[Instruction::ResolveInitiative])),
        }
    }
}

/// Exact stack identity and its controller, retained after that item leaves.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct StackLink {
    pub id: u64,
    pub controller: Player,
}

/// Frozen public context for a player-damage trigger. Aggregated 'one or more'
/// events have no single dealer. These references never follow later incarnations.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct CreatureCombatEventView {
    pub dealer: ObjectRef,
    pub amount: u128,
}

/// Frozen actual damage to one exact permanent; its recipient is not a target.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DamageReceivedView {
    pub recipient: ObjectRef,
    pub amount: u128,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct DamageTriggerView {
    pub dealer: Option<ObjectRef>,
    pub player: Player,
    pub amount: u128,
    pub combat: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum StackKind {
    Spell,
    InherentRule {
        rule: SourceLessRule,
        affected_player: Player,
    },
    TriggeredAbility {
        ability: u16,
    },
    ActivatedAbility {
        ability: u16,
    },
    DelayedSacrifice,
    DelayedWarpExile,
    SiegeDefeat,
    CopyEndStepSacrifice,
    DecayedAttack,
    SuspendTick,
    SuspendCast,
    ExileCounterTick {
        counter: CounterKind,
    },
    ExileLandfallReturn {
        counter: CounterKind,
    },
    ExileCounterCast {
        generic_reduction: u32,
    },
    ReboundCast,
    GrantedMadness,
    CopyEndStepConditionalSacrifice,
    CasualtyCopy,
    ConspireCopy,
    DelayedReturn,
    DelayedTokenCreation {
        token: Card,
        amount: u64,
    },
    DelayedManifestDread,
}

pub use rustmage_actions::CombatDefender;

/// A selected or committed attack. A departed defender becomes `None` while
/// the creature stays attacking and may still exchange damage with blockers.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AttackDeclaration {
    pub card: CardId,
    pub defender: Option<CombatDefender>,
    pub blocked: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
type Attacker = AttackDeclaration;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct DamageChoice {
    source: DamageSource,
    defender: Option<CombatDefender>,
    recipients: legality_work::Rows<DamageRecipient>,
    next_recipient: usize,
    remaining: i128,
    reserved: i128,
    trample: bool,
    tracks_other_damage: bool,
    prior_blockers_lethal: bool,
    as_unblocked_available: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DamageRecipient {
    card: CardId,
    lethal: i128,
    minimum: i128,
}

/// Damage-relevant characteristics captured while a source exists in its zone.
/// Battlefield status stays true for last-known battlefield sources, not cards
/// that deal damage from their hand or as spells.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct DamageFacts {
    /// Includes X for a stack spell and survives the source changing zones.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub odd_mana_value: bool,
    #[serde(skip)]
    pub(crate) source_mana_value: u64,
    /// Effective rules name at the event, retained when its source pays a
    /// sacrifice cost before committed activation observers run.
    pub name: &'static str,
    pub token: bool,
    pub controller: Player,
    pub kinds: u16,
    pub colors: u8,
    pub power: i128,
    pub power_above_base: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub legendary_creature: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub snow: bool,
    pub granted_subtypes: GrantedSubtypes,
    pub card: Card,
    pub battlefield: bool,
    /// Source was a spell, including a copy, during the event or in its last known zone.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub spell: bool,
    pub counter: bool,
    pub plus_one: bool,
    pub modified: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub enchanted_or_equipped: bool,
    #[serde(skip_serializing_if = "crate::cards::is_zero_counter")]
    pub toxic: u64,
    pub attacking: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl DamageFacts {
    pub(super) fn is_token(&self) -> bool {
        self.token
    }
    /// Effective colors frozen with the source's other last-known characteristics.
    pub(super) fn colors(&self) -> u8 {
        self.colors
    }
    pub(super) fn has_color(&self, color: crate::cards::ChoiceColor) -> bool {
        self.colors() & (1 << color.index()) != 0
    }
    pub(super) fn instant_or_sorcery_spell(&self) -> bool {
        self.spell && self.kinds & (crate::cards::INSTANT_KIND | crate::cards::SORCERY_KIND) != 0
    }
    /// Use the actual dealer's current or last known characteristics. A card
    /// dealing damage from another zone is neither a spell nor a permanent.
    pub(super) fn instant_sorcery_spell_or_planeswalker(&self) -> bool {
        self.instant_or_sorcery_spell()
            || (self.battlefield && self.kinds & crate::cards::PLANESWALKER_KIND != 0)
    }
    fn from_view(view: &ObjectView) -> Self {
        Self {
            odd_mana_value: ManaValueParity::Odd.matches(view.source_mana_value),
            source_mana_value: view.source_mana_value,
            name: view.name,
            controller: view.controller,
            kinds: view.kinds,
            colors: view.colors,
            power: view.power,
            power_above_base: view.power_above_base,
            legendary_creature: view.zone == Zone::Battlefield
                && view.kinds & 1 != 0
                && view.is_legendary(),
            snow: view.snow,
            granted_subtypes: view.granted_subtypes,
            card: view.card,
            token: view.is_token(),
            battlefield: view.zone == Zone::Battlefield,
            spell: view.zone == Zone::Stack,
            counter: view.counters.has_any(),
            plus_one: view.counters.plus_one > 0,
            modified: view.modified,
            enchanted_or_equipped: view.enchanted_or_equipped,
            attacking: view.attacking,
            toxic: view.toxic,
        }
    }
}

/// Source characteristics captured when a damage event is constructed. Damage
/// need not originate from a permanent that survives the simultaneous batch.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct DamageSource {
    /// This exact damage-dealing packet installs a death replacement on actual recipients.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub exile_damaged_if_dies_this_turn: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub exile_damaged_creatures_only: bool,
    pub facts: DamageFacts,
    pub object: CardId,
    pub reference: ObjectRef,
    pub controller: Player,
    pub keywords: Keywords,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct DamageEvent {
    /// False for damage explicitly made unpreventable by its event or effect.
    pub preventable: bool,
    pub source: DamageSource,
    pub target: Target,
    pub amount: i128,
    pub combat: bool,
}

/// Receipt for the completed placement of one or more counters on one recipient.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum CounterRecipient {
    Permanent(ObjectRef),
    Player(Player),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct CounterPlacementView {
    pub recipient: CounterRecipient,
    pub placed_by: Player,
    pub amount: u128,
}

/// Damage facts that must survive any replacement choices for its results.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct DamageResults {
    gains: legality_work::Rows<life_gain::DamageLifelink>,
    from_white_spell: bool,
    excess_recipients: legality_work::Rows<ExcessDamageRecipient>,
    excess_damage_controllers: u8,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ExcessDamageRecipient {
    object: ObjectRef,
    total: u128,
    noncombat: u128,
}

/// The actual results of a damage event on its exact permanent. Damage can
/// mark a creature and remove both loyalty and defense from that same object.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PermanentDamageResult {
    recipient: ObjectRef,
    was_creature: bool,
    mark_damage: bool,
    deathtouch: bool,
    loyalty_removed: u64,
    defense_removed: u64,
}

/// A public life-gain or life-loss event captured when an observer triggers.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct LifeTriggerView {
    pub player: Player,
    pub amount: i128,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
enum Pending {
    CompanionChoice {
        player: Player,
        minimum: u16,
    },
    CompanionPayment {
        player: Player,
    },
    Dungeon {
        player: Player,
        choices: &'static [Card],
    },
    DungeonRoom {
        player: Player,
    },
    AsTransform {
        player: Player,
    },
    OutsideSourcePlay {
        player: Player,
    },
    UntapStepChoice(Box<untap_rules::UntapStepChoice>),
    UntapStepSelection(Box<untap_rules::UntapStepSelection>),
    Proliferate {
        player: Player,
    },
    EntryBatchCopy {
        player: Player,
    },
    TargetCounterRemoval {
        player: Player,
    },
    AttackPayment {
        player: Player,
    },
    Enlist {
        player: Player,
    },
    AttackExert {
        player: Player,
    },
    BlockPayment {
        player: Player,
    },
    SourceCounterAmount {
        player: Player,
    },
    PlayerCounterAmount {
        player: Player,
        kind: crate::cards::PlayerCounterKind,
        maximum: u64,
        skip_to: usize,
    },
    ManaRollback {
        player: Player,
    },
    LinkedChoice {
        player: Player,
    },
    MiracleReveal {
        player: Player,
    },
    ResolutionCasts {
        player: Player,
    },
    ResolutionX {
        player: Player,
    },
    TargetAmount {
        player: Player,
    },
    ZoneReplacement {
        player: Player,
    },
    GameLossReplacement {
        player: Player,
    },
    LifeLossReplacement {
        player: Player,
    },
    LifeGainReplacement {
        player: Player,
    },
    /// Choose which replacement skips this extra turn. Accept spends
    /// a one-shot skip, decline uses the ongoing extra-turn prohibition.
    SpendTurnSkip {
        player: Player,
    },
    ManaExpiryReplacement {
        player: Player,
    },
    ManaProductionReplacement {
        player: Player,
    },
    MeldOrdering {
        player: Player,
    },
    MergeOrdering {
        player: Player,
    },
    MutationPlacement {
        choice: Box<MutationPlacement>,
    },
    Retarget {
        player: Player,
    },
    SpellCopyOrder {
        player: Player,
    },
    ManaLotSpend {
        player: Player,
    },
    Replacement {
        player: Player,
    },
    CreatedToken {
        player: Player,
    },
    CopiedSagaLore {
        player: Player,
    },
    Endure {
        player: Player,
        source: ObjectRef,
        amount: u128,
        token: Card,
        uses_sampled_size: bool,
    },
    PlotX {
        player: Player,
    },
    PlotPayment {
        player: Player,
    },
    FaceUpPayment {
        player: Player,
    },
    RoomUnlockPayment {
        player: Player,
    },
    RoomChoice {
        player: Player,
    },
    Improvise {
        player: Player,
    },
    Delve {
        player: Player,
    },
    Waterbend {
        player: Player,
    },
    CreatureTapPayment {
        player: Player,
    },
    Convoke {
        player: Player,
    },
    Harmonize {
        player: Player,
    },
    EvidenceIntent {
        player: Player,
    },
    Evidence {
        player: Player,
    },
    Mobilize {
        player: Player,
    },
    BlightIntent {
        player: Player,
    },
    BlightPayment {
        player: Player,
    },
    SneakReturnCost {
        player: Player,
    },
    WebSlingingReturnCost {
        player: Player,
    },
    BeamMeUpReturnCost {
        player: Player,
    },
    TeamworkIntent {
        player: Player,
    },
    TeamworkPayment {
        player: Player,
    },
    Saddle {
        player: Player,
    },
    Crew {
        player: Player,
    },
    Explore {
        player: Player,
    },
    Manifest {
        player: Player,
    },
    TargetLibrary {
        player: Player,
    },
    ManaValueParity {
        player: Player,
    },
    LinkedExile {
        player: Player,
    },
    DamageSource {
        player: Player,
    },
    ForageMethod {
        player: Player,
    },
    Forage {
        player: Player,
    },
    Casualty {
        player: Player,
    },
    BeholdType {
        player: Player,
    },
    Conspire {
        player: Player,
    },
    ConspirePayment {
        player: Player,
        instance: u16,
    },
    CastCosts {
        player: Player,
    },
    CasualtyPayment {
        player: Player,
        instance: u16,
    },
    Bargain {
        player: Player,
    },
    X {
        player: Player,
    },
    Kicker {
        player: Player,
    },
    Defiler {
        player: Player,
    },
    WaterbendCost {
        player: Player,
    },
    LibraryCastPermission {
        player: Player,
    },
    Gift {
        player: Player,
    },
    Offspring {
        player: Player,
    },
    SpellCost {
        player: Player,
    },
    ActivationCost {
        player: Player,
    },
    ConniveOrder {
        player: Player,
    },
    ResolutionMana {
        player: Player,
    },
    ResolutionLife {
        player: Player,
    },
    RevealedLibraryLifeChoice {
        player: Player,
    },
    MilledSelection {
        player: Player,
    },
    HandCardChoice {
        player: Player,
    },
    GuessManaValue {
        player: Player,
        chosen: ObjectRef,
        greater_than: u64,
    },
    RevealedDiscard {
        player: Player,
        victim: Player,
        excluded_kinds: u16,
        minimum: u64,
        maximum: Option<u64>,
    },
    RecoverMilled {
        player: Player,
        filter: RecoveryFilter,
    },
    EntryTimestamp {
        player: Player,
    },
    EntryReplacementEntrant {
        player: Player,
    },
    EntryReplacement {
        player: Player,
    },
    EntryCopy {
        player: Player,
    },
    EntryExile {
        player: Player,
    },
    EntryDevour {
        player: Player,
    },
    ProcessExile {
        player: Player,
        selection: Box<processor::Selection>,
    },
    EntryRiot {
        player: Player,
    },
    EntryUnleash {
        player: Player,
    },
    EntryTributeOrder {
        player: Player,
    },
    EntryTribute {
        player: Player,
    },
    EntryValue {
        player: Player,
    },
    EntryAttackingDefender {
        player: Player,
    },
    LandCardName {
        player: Player,
    },
    CardName {
        player: Player,
        kind: crate::cards::EntryChoiceKind,
    },
    EntryLife {
        player: Player,
    },
    EntryBehold {
        player: Player,
    },
    CastBehold {
        player: Player,
    },
    BeholdCost {
        player: Player,
    },
    AuraEntry {
        player: Player,
    },
    OpeningHand {
        player: Player,
        eligible: Box<[legality_work::Rows<ObjectRef>; 2]>,
    },
    OptionalSearch(Player),
    Mulligan(Player),
    Bottom {
        player: Player,
        remaining: u8,
    },
    Priority,
    Role {
        player: Player,
    },
    Legend {
        player: Player,
    },
    EquipmentAttachment {
        player: Player,
    },
    EffectLibrarySelection {
        player: Player,
    },
    EffectLibrary {
        player: Player,
    },
    SurveilIncrease {
        player: Player,
    },
    EffectSearch {
        player: Player,
    },
    CreatureTypeChoice {
        player: Player,
    },
    CastCreatureTypeChoice {
        player: Player,
    },
    HandLibrarySearch {
        player: Player,
    },
    LibraryGraveyardSearch {
        player: Player,
    },
    EffectMana {
        player: Player,
        production: ManaProduction,
        recipients: [bool; 2],
    },
    Targets {
        player: Player,
    },
    Modes {
        player: Player,
    },
    AdditionalCost {
        player: Player,
    },
    PayCosts {
        player: Player,
    },
    OrderTriggers {
        player: Player,
    },
    EffectOptional {
        player: Player,
        skip_to: usize,
    },
    TokenChoice {
        player: Player,
        tokens: &'static [Card],
    },
    ResolutionCardType {
        player: Player,
        choices: Option<&'static [crate::cards::CardTypeChoice]>,
    },
    ResolutionColor {
        player: Player,
    },
    ResolutionColors {
        player: Player,
    },
    ResolutionBasicLandType {
        player: Player,
        replace: bool,
    },
    ResolutionTextChange {
        player: Player,
        recipient: ObjectRef,
    },
    ResolutionPermanentType {
        player: Player,
    },
    SacrificeNumber {
        player: Player,
        minimum: u16,
        maximum: u16,
    },
    RevealedLinkedPlay {
        player: Player,
        source: ObjectRef,
        object: ObjectRef,
    },
    PowerThreshold {
        player: Player,
        minimum: u16,
        maximum: u16,
    },
    KeywordChoice {
        player: Player,
        // Keep the common Pending value compact; the collection exists only during this choice.
        recipients: Box<legality_work::Rows<ObjectRef>>,
        choices: &'static [Keywords],
    },
    SourceCounterKind {
        player: Player,
        source: ObjectRef,
        choices: &'static [CounterKind],
    },
    TargetCounterKindToPut {
        player: Player,
        target: ObjectRef,
        choice: &'static crate::cards::CounterPlacementChoice,
    },
    AdjustTargetCounters {
        player: Player,
        target: ObjectRef,
        choices: Box<live_counters::CounterAdjustments>,
    },
    EntrantCounterKind {
        player: Player,
        object: ObjectRef,
        kinds: &'static [CounterKind],
    },
    TargetExistingCounterKindToPut {
        player: Player,
        target: CounterRecipient,
    },
    EffectChoice {
        player: Player,
    },
    HandDefender {
        player: Player,
    },
    EffectDiscard {
        player: Player,
        remaining: usize,
    },
    OutsideGameChoice {
        player: Player,
    },
    LegendarySplitSearch {
        player: Player,
    },
    OutsideEntryReplacement {
        player: Player,
    },
    Attackers,
    Blockers,
    Damage,
    Discard,
    Terminal,
}

/// All mutable rules state, including every suspended choice and future randomness.
/// Card definitions are enum/static data, never cloned object graphs or trait objects.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Pending {
    fn owned_bytes(&self) -> usize {
        match self {
            Self::UntapStepChoice(choice) => choice.owned_bytes(),
            Self::UntapStepSelection(choice) => choice.owned_bytes(),
            Self::ProcessExile { selection, .. } => selection.owned_bytes(),
            Self::AdjustTargetCounters { .. } => {
                std::mem::size_of::<live_counters::CounterAdjustments>()
            }
            Self::OpeningHand { eligible, .. } => {
                std::mem::size_of::<[legality_work::Rows<ObjectRef>; 2]>()
                    + eligible
                        .iter()
                        .map(|v| v.len() * std::mem::size_of::<ObjectRef>())
                        .sum::<usize>()
            }
            _ => 0,
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct State {
    outside_game: Option<Box<OutsideGameState>>,
    library_top: Option<Box<library_top::LibraryTopState>>,
    cast_rollback: Option<Box<cast_rollback::CastRollback>>,
    emerge_caster: Option<Player>,
    paradigm: Option<Box<paradigm::ParadigmState>>,
    linked_choices: Option<Box<linked_choices::ChoiceState>>,
    combat_rules: Option<Box<combat_allocations::CombatRulesState>>,
    combat_payment: Option<Box<combat_restrictions::CombatPayment>>,
    attack_enlist: Option<Box<enlist::AttackEnlist>>,
    attack_exert: Option<Box<exert::AttackExert>>,
    ending_turn: bool,
    turn_skips: Option<Box<[u64; 2]>>,
    untap_skips: Option<Box<[u64; 2]>>,
    player_control: Option<Box<player_control::PlayerControlState>>,
    turn_schedule: Option<Box<TurnScheduleView>>,
    day_night: Option<crate::cards::DayNight>,
    previous_turn_casts: turn_facts::PreviousTurnCasts,
    dungeons: Option<Box<dungeons::DungeonState>>,
    bound_sources: Option<SharedVec<CardId>>,
    zone_rules: Option<Box<zone_replacements::ZoneState>>,
    // Public facts from one action do not register any zone replacements.
    zone_reveals: Option<SharedVec<ZoneRevealView>>,
    mana_lots: Option<Box<mana_lots::ManaState>>,
    controls: Option<Box<continuous_control::ControlState>>,
    #[allow(clippy::box_collection)]
    temporary_controls: Option<Box<legality_work::Rows<TemporaryControlView>>>,
    casting_prohibited: bool,
    noncreature_casting_prohibited: bool,
    /// Remaining spells under resolved effects. Static rules are evaluated live.
    spell_allowance_until_cleanup: [Option<u8>; 2],
    damage_prevention_prohibited: bool,
    #[allow(clippy::box_collection)]
    temporary_abilities: Option<Box<legality_work::Rows<TemporaryAbilityView>>>,
    adapt_counter_overrides: Option<Box<legality_work::Rows<ObjectRef>>>,
    #[allow(clippy::box_collection)]
    self_granted_abilities: Option<Box<legality_work::Rows<self_granted::Row>>>,
    #[allow(clippy::box_collection)]
    suspected: Option<Box<legality_work::Rows<ObjectRef>>>,
    #[allow(clippy::box_collection)]
    solved_cases: Option<Box<legality_work::Rows<ObjectRef>>>,
    #[allow(clippy::box_collection)]
    death_exile_replacements: Option<Box<legality_work::Rows<ExileDeathReplacementView>>>,
    roles: Option<Box<roles::RoleState>>,
    hand_size: Option<Box<hand_size::HandSizeState>>,
    replacements: Option<Box<replacements::ReplacementState>>,
    activation_payment: Option<Box<activations::ActivationPayment>>,
    // Sparse registry: keep an eight-byte pointer in the common empty state
    // rather than an inline Vec header for games with no delayed obligation.
    #[allow(clippy::box_collection)]
    delayed_sacrifices: Option<Box<legality_work::Rows<mobilize::DelayedBatch>>>,
    // Cold pointer keeps games without delayed returns allocation-free.
    #[allow(clippy::box_collection)]
    delayed_returns: Option<Box<legality_work::Rows<return_links::DelayedReturn>>>,
    // Sparse delayed obligations keep the common state compact.
    #[allow(clippy::box_collection)]
    earthbend_returns: Option<Box<legality_work::Rows<earthbend::EarthbendReturn>>>,
    mobilize: Option<Box<mobilize::MobilizePlan>>,
    exertions: exert::Rows,
    saddle_history: legality_work::Rows<saddle::SaddleHistory>,
    saddle_payment: Option<Box<saddle::SaddlePayment>>,
    crew: Option<Box<crew::CrewState>>,
    objects: legality_work::object_store::ObjectStore,
    named_counters: Option<SharedVec<live_counters::NamedCounterRow>>,
    battle_protectors: Option<SharedVec<(ObjectRef, Player)>>,
    battle_combat_types: Option<SharedVec<(ObjectRef, bool)>>,
    combat_defender_types: Option<SharedVec<(ObjectRef, u16)>>,
    permanent_damage_history: Option<SharedVec<event_counter_core::PermanentDamageRecord>>,
    /// Seats controlling a creature or planeswalker when it took excess damage.
    excess_damage_controllers: u8,
    turn_event_history: Option<std::sync::Arc<turn_facts::TurnEventHistory>>,
    tap_history: tap_history::Rows,
    counter_placement_history: counter_placement_history::Rows,
    /// Sparse exact-object, counter-kind facts independent of whether a trigger existed.
    first_counter_kind_events: Option<SharedVec<(ObjectRef, CounterKind)>>,
    cast_entry_counters: cast_entry_counters::Rows,
    entry_values: entry_choices::Rows,
    noted_life: Option<Box<legality_work::Rows<(ObjectRef, i128)>>>,
    entered_this_turn: Option<SharedVec<EntryTurnFact>>,
    entered_creature_types: Option<std::sync::Arc<[subtypes::CreatureTypeSet; 2]>>,
    creature_entry_history: Option<SharedVec<CreatureEntryHistoryView>>,
    power_up_uses: power_up::Rows,
    copy_recipes: copies::Rows,
    temporary_copies: temporary_copy::Rows,
    copy_grant_origins: copy_grant_origins::Rows,
    graveyard_entries: Option<SharedVec<ObjectRef>>,
    combat_graveyard_entries: Option<SharedVec<ObjectRef>>,
    mayhem_discards: Option<SharedVec<ObjectRef>>,
    battlefield_graveyard_entries: Option<SharedVec<ObjectRef>>,
    nightmare_cull: Option<Box<copy_characteristics::NightmareCull>>,
    stack_copy_data: Option<Box<stack_copies::CopyState>>,
    #[allow(clippy::box_collection)]
    delayed_artifact_copies: Option<Box<legality_work::Rows<SpellView>>>,
    #[allow(clippy::box_collection)]
    delayed_attack_this_turn: Option<Box<legality_work::Rows<SpellView>>>,
    declared_attack_history: Option<Box<declared_attack_history::DeclaredAttackHistory>>,
    #[allow(clippy::box_collection)]
    delayed_target_events: Option<Box<legality_work::Rows<DelayedTargetTriggerView>>>,
    // Keep this rarely used state out of the hot State allocation.
    #[allow(clippy::box_collection)]
    delayed_opponent_attack_until_next_turn: Option<Box<legality_work::Rows<SpellView>>>,
    #[allow(
        clippy::box_collection,
        reason = "Rare delayed main-phase packets use one pointer in ordinary states"
    )]
    delayed_main_mana: Option<Box<legality_work::Rows<SpellView>>>,
    #[allow(
        clippy::box_collection,
        reason = "Rare delayed upkeep packets use one pointer in ordinary states"
    )]
    delayed_upkeep_tokens: Option<Box<legality_work::Rows<SpellView>>>,
    modal_history: modal_history::Rows,
    cycling_history: Option<SharedVec<CyclingHistoryView>>,
    face_changes: faces::Rows,
    transform_choices: Option<Box<faces::TransformBatch>>,
    room_state: Option<std::sync::Arc<rooms::RoomState>>,
    ability_resolutions: ability_resolutions::Rows,
    activation_ordinals: Option<SharedVec<ActivationOrdinalView>>,
    attacked_this_turn: SharedVec<ObjectRef>,
    cards_exiled_this_turn: bool,
    void_active_this_turn: bool,
    creatures_died_this_turn: u64,
    nontoken_creatures_died_this_turn: u64,
    non_zombie_creature_died_this_turn: bool,
    free_tokens: legality_work::Rows<CardId>,
    static_sources: legality_work::Rows<CardId>,
    token_replacement_sources: stats::SparseSources,
    cast_sources: legality_work::Rows<CardId>,
    expend_sources: expend::Sources,
    bend_sources: bending::Sources,
    activation_observers: Option<SharedVec<CardId>>,
    attack_sources: legality_work::Rows<CardId>,
    tap_sources: legality_work::Rows<CardId>,
    damage_sources: legality_work::Rows<CardId>,
    discard_sources: stats::SparseSources,
    // Indexed draw, search and discover observers.
    draw_sources: legality_work::Rows<CardId>,
    cleanup_discards: legality_work::Rows<CardId>,
    triggered_this_turn: legality_work::Rows<TriggerUse>,
    counted_resolutions: Option<SharedVec<AbilityResolutionCount>>,
    creature_type_casts: Option<SharedVec<turn_facts::CreatureTypeCast>>,
    step_sources: legality_work::Rows<CardId>,
    life_sources: legality_work::Rows<CardId>,
    scry_sources: stats::SparseSources,
    renown_sources: stats::SparseSources,
    investigate_sources: stats::SparseSources,
    entry_observers: stats::SparseSources,
    counter_sources: legality_work::Rows<CardId>,
    death_sources: legality_work::Rows<CardId>,
    ability_target_sources: ability_target_events::Sources,
    attachment_sources: legality_work::Rows<CardId>,
    exile_links: legality_work::Rows<ExileLink>,
    exile_permissions: legality_work::Rows<ExilePlayPermission>,
    #[allow(
        clippy::box_collection,
        reason = "Cold rule state keeps one pointer in games without this mechanic"
    )]
    hand_play_bans: Option<Box<legality_work::Rows<Player>>>,
    #[allow(
        clippy::box_collection,
        reason = "Cold rule state keeps one pointer in games without this mechanic"
    )]
    borrowed_links: Option<Box<legality_work::Rows<borrowed_activations::Link>>>,
    graveyard_borrowing: graveyard_borrowing::Rows,
    borrowed_slots: borrowed_activations::SlotRows,
    #[allow(
        clippy::box_collection,
        reason = "Cold rule state keeps one pointer in games without this mechanic"
    )]
    borrowed_uses: Option<Box<legality_work::Rows<borrowed_activations::Use>>>,
    granted_exhaust_uses: exhaust::GrantUses,
    used_free_hand_permissions: Option<SharedVec<ObjectRef>>,
    graveyard_cast_permissions: cast_permissions::Rows,
    embalm_abilities: embalm::Rows,
    turn_cast_grants: Option<Box<[turn_cast_grants::PlayerTurnCastGrants; 2]>>,
    /// Exact stack item IDs protected by resolved next-spell effects.
    #[allow(clippy::box_collection)]
    uncounterable_spell_ids: Option<Box<legality_work::Rows<u64>>>,
    graveyard_type_uses: Option<SharedVec<GraveyardTypeUse>>,
    source_play_uses: Option<SharedVec<SourcePlayUse>>,
    outside_play: Option<source_permissions::OutsidePlay>,
    exiled_copy_grants: Option<SharedVec<ExiledCopyGrant>>,
    resolution_free_casts: Option<Box<ResolutionFreeCasts>>,
    suspend: Option<Box<suspend::SuspendState>>,
    miracle: Option<Box<miracle::MiracleState>>,
    preparations: prepared::Rows,
    adventures: Option<Box<adventure::AdventureState>>,
    plot: Option<Box<plot::PlotState>>,
    warp: Option<Box<warp::WarpState>>,
    // Shared reveal evidence keeps checkpoint clones small.
    known_hand: SharedVec<ObjectRef>,
    explore_data: Option<Box<explore::ExploreState>>,
    last_dice_roll: Option<Box<DiceRollView>>,
    copied_trigger_groups: Option<SharedVec<CopiedTriggersView>>,
    manifest: Option<Box<manifest::ManifestState>>,
    evidence_data: Option<Box<evidence::EvidenceState>>,
    library_movements: Option<Box<target_library::LibraryMovementHistory>>,
    players: [PlayerState; 2],
    rng: Rng,
    search_chance: Option<Box<search_game::SearchChance>>,
    active: Player,
    priority: Player,
    starting: Player,
    turn: u32,
    step: Step,
    pending: Pending,
    sba_batch: Option<Box<sba::SbaBatch>>,
    entry_batch: Option<Box<entries::EntryBatch>>,
    mulligan_round: [bool; 2],
    // Priority checks, branches and rollback checkpoints can share the
    // complete stack until an action actually mutates it.
    stack: SharedVec<SpellView>,
    resolving: Option<Resolution>,
    announcing: Option<Announcement>,
    #[allow(
        clippy::box_collection,
        reason = "Cold nested mana frames keep ordinary states sparse"
    )]
    mana_announcement_stack: Option<Box<legality_work::Rows<mana_announcements::ManaAnnouncement>>>,
    payment_sequence: [u64; 2],
    last_attempt_outcome: [Option<AttemptOutcomeView>; 2],
    pending_triggers: legality_work::Rows<SpellView>,
    trigger_multiplicity: Option<Box<trigger_multiplicity::TriggerMultiplicityState>>,
    ordering_triggers: legality_work::Rows<SpellView>,
    next_stack_id: u64,
    passes: u8,
    land_played: bool,
    continuous_land_plays_used: u64,
    // A declaration or an attacking entry keeps the blockers step.
    // Raid and attack triggers use the declaration history separately.
    attack_declared: bool,
    attackers: legality_work::Rows<Attacker>,
    blocking: legality_work::Rows<CardId>, // Remains blocking even after its attacker leaves combat.
    blocks: legality_work::Rows<(CardId, CardId)>, // blocker, attacker
    selected_attackers: legality_work::Rows<Attacker>,
    selected_blocks: legality_work::Rows<(CardId, CardId)>,
    hits: legality_work::Rows<DamageEvent>,
    damage_choices: legality_work::Rows<DamageChoice>,
    first_strikers: legality_work::Rows<CardId>,
    outcome: Option<Outcome>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot(State);

/// Cloning produces an independent search branch. Restore accepts a typed complete
/// snapshot and advances the external revision, so old action indices stay invalid.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug)]
pub struct Game {
    state: State,
    revision: u64,
    // One-shot proof for the next priority handoff. Never part of a snapshot.
    settled_handoff: Option<std::sync::Arc<State>>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct EndureChoiceView {
    pub source: ObjectRef,
    pub amount: u128,
    pub token: Card,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_size: Option<u128>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ObjectView {
    /// Temporary text changes on the permanent, independent of its layer-one recipe.
    #[serde(skip_serializing_if = "TextChanges::is_empty")]
    pub text_changes: TextChanges,
    /// Whether this object contains its owner's designated commander.
    #[serde(skip_serializing_if = "is_false")]
    pub commander: bool,
    /// Effective value, including declared X on the stack, retained on departure.
    #[serde(skip)]
    pub(crate) source_mana_value: u64,
    /// Trigger-time witness for conditional printed abilities, qualified by
    /// this exact ability acquisition rather than a dormant raw copy choice.
    #[serde(skip)]
    pub(crate) active_entry_mode: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub room_doors: Option<RoomDoors>,
    // Internal trigger-time witness. Observations are output-only (Serialize,
    // never Deserialize); supported snapshots own State and retain this value.
    #[serde(skip)]
    pub(crate) additional_triggers: usize,
    #[serde(skip)]
    pub(crate) additional_creature_death_triggers: usize,
    pub prepared: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub harnessed: Option<bool>,
    /// Frozen effective nonkeyword abilities only while a removal effect exists.
    /// None is the allocation-free complete printed/default-grant case.
    pub abilities: Option<Box<AbilityAvailabilityView>>,
    /// Exact linked donor whose triggered abilities this view owns.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acquired_triggers: Option<Box<AcquiredTriggersView>>,
    /// Immutable templates installed as copiable abilities on this object.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub copied_triggers: Option<CopiedTriggersView>,
    /// Current card-type bits; Card is the effective immutable rules definition.
    /// A temporary copy retains its physical identity in `temporary_copy`.
    pub kinds: u16,
    pub colors: u8,
    /// Frozen layer-four supertype change, absent when the recipe is sufficient.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effective_legendary: Option<bool>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub snow: bool,
    pub granted_subtypes: GrantedSubtypes,
    pub entry_choice: Option<EntryChoiceValue>,
    pub saddled: bool,
    pub id: CardId,
    pub reference: ObjectRef,
    pub card: Card,
    /// Frozen effective rules name; independent of lookup/serialization identity.
    pub name: &'static str,
    pub owner: Player,
    pub controller: Player,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub battle_protector: Option<Player>,
    pub zone: Zone,
    /// Public battlefield status. Phasing does not change a permanent's game zone.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub phased_out: bool,
    pub tapped: bool,
    pub summoning_sick: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub entered_from_cast_spell: bool,
    /// This spell was cast with escape, or this is the permanent it became.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub escaped: bool,
    pub cast_for_warp: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub cast_for_impending: bool,
    /// An external replacement exiles this exact permanent if it would leave for another zone.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub exile_on_exit: bool,
    pub damage: i128,
    pub damaged_this_turn: bool,
    pub dealt_damage_this_turn: bool,
    pub dealt_combat_damage_this_incarnation: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub renowned: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub monstrous: bool,
    pub counters: Counters,
    pub used_abilities: u64,
    /// Loyalty use is shared by all of this exact permanent's abilities.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub loyalty_activated_this_turn: bool,
    /// Number of the ordinary two uses consumed when permitted to activate twice.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loyalty_uses_with_two_allowed: Option<u8>,
    /// Exact use count beyond the first, retained even if a permission ends.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub multiple_loyalty_uses: Option<u64>,
    /// P0/P1 permissions to activate twice, each still subject to the shared use count.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loyalty_twice_allowed_for: Option<[bool; 2]>,
    /// Current Class level on the battlefield.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class_level: Option<u8>,
    /// Exhaust uses persist across turns for this exact permanent incarnation.
    pub exhausted_abilities: u64,
    pub entered_this_turn: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_controller_this_turn: Option<Player>,
    pub power_up_uses: Vec<PowerUpUseView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub face: Option<faces::FaceView>,
    pub attached_to: Option<ObjectRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attached_to_player: Option<Player>,
    pub modified: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub enchanted_or_equipped: bool,
    pub attacking: bool,
    pub power: i128,
    pub toughness: i128,
    /// Frozen effective power exceeds its CR208.4b base, before damage/departure.
    pub power_above_base: bool,
    pub keywords: Keywords,
    /// Current sum of Toxic instances on this battlefield object.
    #[serde(skip_serializing_if = "crate::cards::is_zero_counter")]
    pub toxic: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub copy_recipe: Option<CopyRecipe>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temporary_copy: Option<Box<TemporaryCopyView>>,
    /// Identity of a provided ability acquired through copying or restoration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provided_ability_origin: Option<u64>,
    pub token: Option<TokenInfo>,
    pub emblem: Option<&'static EmblemInfo>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ObjectView {
    /// Owned initialized data; the containing object accounts for the inline view.
    pub(super) fn owned_bytes(&self) -> usize {
        self.counters.owned_bytes()
            + self.temporary_copy_bytes()
            + self.abilities.as_ref().map_or(0, |a| {
                std::mem::size_of::<AbilityAvailabilityView>()
                    + a.grants.len() * std::mem::size_of::<GrantedAbilityView>()
            })
            + self
                .acquired_triggers
                .as_ref()
                .map_or(0, |_| std::mem::size_of::<AcquiredTriggersView>())
            + self.power_up_uses.len() * std::mem::size_of::<PowerUpUseView>()
    }
    pub(super) fn copied_grant_origin(&self) -> Option<u64> {
        self.provided_ability_origin
    }
    pub(super) fn temporary_copy_bytes(&self) -> usize {
        self.temporary_copy.as_ref().map_or(0, |view| {
            std::mem::size_of::<TemporaryCopyView>()
                + view.layers.len() * std::mem::size_of::<CopyLayerView>()
        })
    }
    pub fn is_token(&self) -> bool {
        self.token.is_some()
    }
    pub fn is_legendary(&self) -> bool {
        self.effective_legendary.unwrap_or_else(|| {
            self.copy_recipe
                .and_then(|recipe| recipe.overrides)
                .and_then(|value| value.legendary)
                .unwrap_or_else(|| self.card.is_legendary())
        })
    }
    /// Captured rules name, retained even after this object changes or leaves play.
    pub fn name(&self) -> &'static str {
        self.name
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Default)]
struct EntryIdentity {
    tribute: Option<tribute::Outcome>,
    kicked: bool,
    establishes_day: bool,
    entry_emblem: Option<Card>,
    controller: Option<Player>,
    face: Option<Card>,
    copy: Option<CopyRecipe>,
    choice: Option<EntryChoiceValue>,
    meld: Option<meld::MeldEntry>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Default)]
struct ZoneObservers {
    graveyard: Option<std::sync::Arc<[ObjectView]>>,
    returned_hand: Option<std::sync::Arc<[ObjectView]>>,
    battlefield_departure: Option<std::sync::Arc<battlefield_departures::DepartureObservers>>,
    library_arrangement: Option<Player>,
    library_top_witnesses: Option<LibraryTopWitnesses>,
    private_library_hand_pick: bool,
    stack_departures_prepared: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy)]
struct LibraryTopWitnesses {
    public: Option<ObjectRef>,
    opponent: Option<ObjectRef>,
}

#[derive(Clone, Copy)]
enum BatchMoveCause {
    Ordinary,
    ExileLibraryPrefix,
    ExileStackSpells,
    BottomExiledCards,
    PrivateLibraryHandPick,
    SbaDeathsAndExiles([Option<CardId>; 2]),
    Discard {
        cause: Option<Player>,
        cycled: Option<ObjectRef>,
    },
    PutOnLibrary {
        insertion_from_bottom: usize,
        first_highest: bool,
    },
}

/// A single zone transition with the departing object's last-known characteristics.
/// Engine internals consume this value; observations do not expose hidden transitions.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZoneChange {
    /// Whether the departing object was represented by a physical card.
    pub(super) was_card: bool,
    pub(super) was_face_down: bool,
    /// Additional life gain from the exact chosen death replacement.
    pub(super) linked_exile_life: Option<(Player, u8)>,
    replacement_token: Option<(Player, Card, replacements::FrozenTokenSources)>,
    /// Physical result cards of one battlefield object, in chosen zone order.
    pub(super) melded_after: Option<[ObjectRef; 2]>,
    pub(super) merged_after: Option<Box<Vec<ObjectRef>>>,
    /// Only an actual token-creation instruction marks this event (CR 701.6).
    pub(super) token_created: bool,
    /// An attempted library departure was replaced by revealing and shuffling
    /// the same card into that library; no zone change occurred.
    pub(super) shuffled_in_place: bool,
    /// The replacement that moved this object also revealed its identity.
    pub(super) revealed_by_move: bool,
    pub(super) cast_event: Option<Box<CastPaymentEvent>>,
    pub(super) cast_with_revealed_or_controlled_subtype: bool,
    pub(super) convokers: Option<SharedVec<ObjectRef>>,
    /// CR122.6a: intrinsic entry counters are put on by the incoming controller.
    pub(super) entry_counter_player: Option<Player>,
    tribute: Option<tribute::Outcome>,
    pub(super) graveyard_observers: Option<std::sync::Arc<[ObjectView]>>,
    pub(super) returned_hand_observers: Option<std::sync::Arc<[ObjectView]>>,
    battlefield_departure_observers:
        Option<std::sync::Arc<battlefield_departures::DepartureObservers>>,
    pub gift: Option<Box<GiftContext>>,
    pub was_cast: bool,
    pub(super) cast_origin: Option<Zone>,
    pub evoked: bool,
    pub(super) spectacle: bool,
    pub(super) surged: bool,
    pub before: ObjectView,
    pub after: ObjectRef,
    pub destination: Zone,
    pub moved: bool,
    /// Explicit cause for an actual sacrifice; never inferred from the destination.
    pub sacrificed_by: Option<Player>,
    /// Historical casting qualification, frozen for this single entry incarnation.
    pub offspring_paid: bool,
    /// Paid qualification belongs only to this exact entry event.
    pub kicked: bool,
    pub(super) kicker_count: u8,
    pub bargained: bool,
    pub x: u32,
    pub evidence_collected: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ZoneChange {
    pub(super) fn source_movement(&self) -> TriggerSourceMoveView {
        TriggerSourceMoveView {
            before: self.before.reference,
            owner: self.before.owner,
            after: self.after,
            origin: self.before.zone,
            destination: self.destination,
            melded_after: self.melded_after,
            merged_after: self.merged_after.clone(),
        }
    }
    pub(super) fn objects_after(&self) -> impl Iterator<Item = ObjectRef> {
        mutate::arrivals(
            &self.after,
            self.melded_after.as_ref(),
            self.merged_after.as_deref(),
        )
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct PlayerCounterAmountView {
    pub kind: crate::cards::PlayerCounterKind,
    pub count: u64,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn is_zero_u8(value: &u8) -> bool {
    *value == 0
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn is_zero_u64(value: &u64) -> bool {
    *value == 0
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn no_colored_damage(value: &[u128; 5]) -> bool {
    *value == [0; 5]
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct PlayerView {
    /// Public designation, without a private object slot or zone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commander: Option<Card>,
    pub enduring_story: bool,
    pub citys_blessing: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub cannot_gain_life_for_game: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub cannot_gain_life_until_cleanup: bool,
    #[serde(skip_serializing_if = "is_zero_u8")]
    pub speed: u8,
    #[serde(skip_serializing_if = "is_false")]
    pub speed_triggered_this_turn: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn_cast_grants: Option<PlayerCastGrantsView>,
    #[serde(skip_serializing_if = "is_zero_u64")]
    pub next_enchantment_creature_entry_counters: u64,
    #[serde(skip_serializing_if = "is_zero_u64")]
    pub creature_flash_and_entry_counters: u64,
    /// Additional +1/+1 counters on creatures entering under this player until cleanup.
    #[serde(skip_serializing_if = "is_zero_u64")]
    pub creature_entry_counters_this_turn: u64,
    /// Current-turn card types of permanents put into this player’s graveyard from the battlefield.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permanent_types_put_into_graveyard: Option<u16>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub colored_spell_reductions: Vec<ColoredSpellReductionView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub kind_spell_reductions: Vec<KindSpellReductionView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub next_subtype_spell_reductions: Vec<NextSubtypeSpellReductionView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub flash_subtypes_until_cleanup: Vec<&'static str>,
    pub hexproof_until_end_turn: bool,
    /// Colors of opposing sources from which this player has temporary hexproof.
    #[serde(skip_serializing_if = "is_zero_u8")]
    pub hexproof_colors_until_end_turn: u8,
    #[serde(skip_serializing_if = "is_false")]
    pub ignore_opposing_player_and_creature_hexproof: bool,
    /// Names protected by this player's active battlefield sources.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub protection_from_card_names: Vec<crate::CardName>,
    pub token_creation_attempted_this_turn: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mountain_mana_bonus: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jace_loyalty_anytime: Option<bool>,
    #[serde(skip_serializing_if = "is_false")]
    pub planeswalker_loyalty_prohibited: bool,
    pub turns_to_skip: u64,
    #[serde(skip_serializing_if = "is_zero_u64")]
    pub untap_steps_to_skip: u64,
    /// Actual turns begun, capped at four (four means four or more).
    pub turns_started: u8,
    /// True after this player actually begins an extra turn, including a later skipped turn.
    #[serde(skip_serializing_if = "is_false")]
    pub has_begun_extra_turn_this_game: bool,
    /// Additional land plays granted until the current turn ends.
    pub extra_land_plays_remaining: u64,
    pub no_maximum_hand_size: bool,
    /// Historical actual entries this turn; departures do not remove them.
    pub nonland_permanents_entered_this_turn: u64,
    #[serde(skip_serializing_if = "is_zero_u64")]
    pub lands_entered_this_turn: u64,
    #[serde(skip_serializing_if = "is_zero_u64")]
    pub mount_or_vehicle_entries_this_turn: u64,
    pub spells_cast_this_turn: u64,
    /// Remaining spells permitted by resolved effects this turn, if limited.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spell_allowance_until_cleanup: Option<u8>,
    /// Public count of actual positive modal choices during this turn.
    #[serde(skip_serializing_if = "is_zero_u64")]
    pub dilemmas_faced_this_turn: u64,
    pub cards_drawn_this_turn: u64,
    /// Whether this player completed a positive scry or surveil this turn.
    pub scried_or_surveilled_this_turn: bool,
    /// Whether this player completed a positive surveil this turn.
    #[serde(skip_serializing_if = "is_false")]
    pub surveilled_this_turn: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub committed_crime_this_turn: bool,
    pub loyalty_ability_activated_this_turn: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub planeswalker_loyalty_activated_this_turn: bool,
    pub legend_rule_ignored_this_turn: bool,
    pub noncombat_damage_this_turn: bool,
    /// All settled damage to this player this turn, including spell and emblem sources.
    pub damage_received_this_turn: u128,
    pub noncombat_damage_last_turn: bool,
    /// Actual noncombat damage dealt by this player's sources, in WUBRG order.
    #[serde(skip_serializing_if = "no_colored_damage")]
    pub noncombat_damage_dealt_by_color_this_turn: [u128; 5],
    pub cards_discarded_this_turn: u64,
    #[serde(skip_serializing_if = "is_zero_u64")]
    pub permanents_sacrificed_this_turn: u64,
    /// Number of actual library-to-graveyard moves this turn, without card identities.
    pub cards_library_to_graveyard_this_turn: u64,
    /// Number of actual permanent card arrivals in this player's graveyard this turn.
    #[serde(skip_serializing_if = "is_zero_u64")]
    pub descended_this_turn: u64,
    /// Physical card arrivals in this player’s graveyard, including repeated arrivals.
    #[serde(skip_serializing_if = "is_zero_u64")]
    pub cards_entered_graveyard_this_turn: u64,
    pub card_left_graveyard_this_turn: bool,
    pub controlled_creature_died_this_turn: bool,
    #[serde(skip_serializing_if = "is_zero_u64")]
    pub controlled_creatures_died_this_turn: u64,
    #[serde(skip_serializing_if = "is_zero_u64")]
    pub controlled_nontoken_creatures_died_this_turn: u64,
    #[serde(skip_serializing_if = "is_zero_u64")]
    pub controlled_creature_departures_this_turn: u64,
    #[serde(skip_serializing_if = "is_zero_u64")]
    pub controlled_creatures_exiled_this_turn: u64,
    pub life_gain_events_this_turn: u64,
    pub life_gained_this_turn: u128,
    pub life_lost_this_turn: u128,
    #[serde(skip_serializing_if = "is_false")]
    pub lost_life_last_turn: bool,
    pub attacked_this_turn: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub cannot_attack_this_turn: bool,
    pub life: i128,
    pub poison_counters: u64,
    #[serde(skip_serializing_if = "is_false")]
    pub poison_counters_prohibited_until_cleanup: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub other_counters: Vec<PlayerCounterAmountView>,
    pub mana: Mana,
    pub combat_red_mana: u32,
    /// Color mask of duration-based mana retention, in pool order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retained_mana_colors_until_cleanup: Option<u8>,
    pub library_count: usize,
    #[serde(skip_serializing_if = "is_false")]
    pub opposing_library_top_play: bool,
    #[serde(skip_serializing_if = "is_zero_u64")]
    pub outside_plays_remaining: u64,
    pub hand_count: usize,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PaymentRequestView {
    pub required: Mana,
    pub generic: u32,
    #[serde(skip_serializing_if = "mana_lots::is_zero")]
    pub additional_generic: u64,
    pub counters: Counters,
    pub production: Option<Mana>,
}

/// The choosing player's uncommitted announcement costs.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PendingPaymentView {
    pub mana: Mana,
    pub counters: Counters,
}

/// The selected payment obligation, independent of its resulting mana amount.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ActivationCostRoute {
    Printed,
    PhyrexianLife,
    FirstEquipZero,
    DiscardCard,
    PhyrexianMultipleLife(u16),
    ZeroCycling,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ActivationCostRoute {
    fn replaces_printed_cost(self) -> bool {
        matches!(self, Self::FirstEquipZero | Self::DiscardCard)
    }

    fn waives_printed_mana(self) -> bool {
        self.replaces_printed_cost() || self == Self::ZeroCycling
    }

    fn extra_life(self) -> u16 {
        match self {
            Self::PhyrexianLife => 2,
            Self::PhyrexianMultipleLife(life) => life,
            _ => 0,
        }
    }
}

/// The two branches of a mandatory additional object-or-mana payment.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AdditionalCostRoute {
    Nonmana,
    Mana,
}

/// Legal payment choices for the current spell or activation announcement.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct SpellCostChoiceView {
    pub index: u16,
    pub cost: ManaCost,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activation_route: Option<ActivationCostRoute>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_cost_route: Option<AdditionalCostRoute>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phyrexian_life: Option<u32>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub impending: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub spectacle: bool,
}

/// Legal modes of the currently announced modal spell.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct ModeChoiceView {
    pub mode: u16,
    pub text: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_mana: Option<ManaCost>,
}

/// Public terms of an optional increase, offered before any cards are inspected.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct SurveilIncreaseView {
    pub source: ObjectRef,
    pub additional_cards: u16,
    pub current_look: usize,
}

/// Private cards and partial order of a resolving scry/surveil choice.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct LibraryChoiceView {
    pub surveil: bool,
    pub remaining: Vec<ObjectView>,
    pub top: Vec<ObjectView>,
    pub bottom: Vec<ObjectView>,
    pub graveyard: Vec<ObjectView>,
}

/// Private library contents and still-uncommitted selections of a search.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct SearchChoiceView {
    pub filter: crate::SearchFilter,
    /// Optional distinct WUBRG roles for this private search selection.
    #[serde(skip_serializing_if = "is_zero_u8")]
    pub distinct_colors: u8,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub distinct_powers: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub include_graveyard: bool,
    pub minimum: u64,
    pub maximum: u64,
    pub destination: crate::SearchDestination,
    pub tapped: bool,
    pub reveal: bool,
    pub cards: Vec<ObjectView>,
    pub selected: Vec<CardId>,
}

/// Selected cards with an open destination choice, visible to their chooser or when revealed.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct SearchDestinationChoiceView {
    pub player: Player,
    pub cards: Vec<ObjectView>,
    pub destinations: Vec<crate::SearchDestination>,
}

/// Search results whose split destinations are being assigned.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct SearchDistributionView {
    pub player: Player,
    pub battlefield_count: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hand_count: Option<u16>,
    pub candidates: Vec<ObjectView>,
    pub battlefield: Vec<CardId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub graveyard_count: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub graveyard: Option<Vec<CardId>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shuffle_count: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shuffled: Option<Vec<ObjectRef>>,
}

/// All milled identities and legal recovery candidates are public graveyard facts.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct RecoveryChoiceView {
    pub player: Player,
    pub filter: RecoveryFilter,
    pub milled: Vec<ObjectRef>,
    pub candidates: Vec<ObjectRef>,
}

/// Owned object choices suspended during resolution.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct EffectChoiceView {
    pub kind: EffectChoiceKind,
    pub amount: u32,
    pub optional: bool,
    pub required: [u32; 2],
    pub selected: [Vec<ObjectRef>; 2],
    pub candidates: Vec<ObjectRef>,
    pub defender_choice: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inspected_cards: Option<Vec<ObjectView>>,
}

/// Public state-based choices; earlier APNAP choices stay visible to later players.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct LegendGroupView {
    pub controller: Player,
    pub name: &'static str,
    pub objects: Vec<ObjectRef>,
    pub keep: Option<ObjectRef>,
}

/// Public face-up exile relation, bound to both exact incarnations.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ExileLink {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ability_origin: Option<u64>,
    pub source: ObjectRef,
    pub exiled: ObjectRef,
    pub return_zone: Zone,
}

/// Public pile identity for a face-down card exiled by a linked ability.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct FaceDownExileLinkView {
    pub marker: u64,
    pub source: ObjectRef,
    pub owner: Player,
}

/// Public counters on a face-down card without disclosure of its physical identity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FaceDownExileCountersView {
    /// Public identity for this stay in exile, unrelated to the physical card identifier.
    pub marker: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object: Option<ObjectRef>,
    pub owner: Player,
    pub counters: Counters,
}

/// Resolution history for an ability that explicitly uses this count.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct AbilityResolutionCount {
    pub source: ObjectRef,
    pub definition: Card,
    pub ability: u16,
    pub origin: Option<u64>,
    pub borrowed_slot: Option<u64>,
    pub count: u64,
}

/// A public triggered-ability limit consumed by an exact source incarnation.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct TriggerUse {
    pub source: ObjectRef,
    pub ability: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acquired_link_cohort: Option<u64>,
    /// Separate static grantors give the recipient independent instances.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grantor: Option<ObjectRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub static_origin: Option<StaticTriggerOrigin>,
    /// The resolving player for a player-specific optional use.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub controller: Option<Player>,
    /// A resolution choice consumed for the ability regardless of its controller.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub per_ability_optional: bool,
}

/// The trigger limit consumed by one ability on an exact source incarnation.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct IncarnationTriggerUse {
    pub source: ObjectRef,
    pub definition: Card,
    pub ability: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acquired_link_cohort: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub static_origin: Option<StaticTriggerOrigin>,
}

/// Every integer in this inclusive range is a legal damage assignment.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct DamageAssignmentRange {
    pub source: ObjectRef,
    pub target: Target,
    pub minimum: i128,
    pub maximum: i128,
}
/// Inclusive endpoints. The containing X choice determines the stride.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct XInterval {
    pub minimum: u32,
    pub maximum: u32,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct XChoiceView {
    pub card: ObjectRef,
    pub intervals: Vec<XInterval>,
    /// Non-contiguous ranges, each stepping by two from its inclusive minimum.
    /// Used when the only legal targets require a particular mana-value parity.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub alternating: Vec<XInterval>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl XChoiceView {
    pub fn is_empty(&self) -> bool {
        self.intervals.is_empty() && self.alternating.is_empty()
    }
    pub fn contains(&self, value: u32) -> bool {
        self.intervals
            .iter()
            .any(|r| value >= r.minimum && value <= r.maximum)
            || self.alternating.iter().any(|r| {
                value >= r.minimum && value <= r.maximum && (value - r.minimum).is_multiple_of(2)
            })
    }
}

/// A declared/paid amount is independent of all later source characteristics.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct SourceCounterPaymentView {
    pub kind: CounterKind,
    pub amount: u64,
    pub paid: bool,
}
/// Bounds and any discrete values for a source counter payment. Large mana
/// payments can also depend on the suspended spell or ability's funding.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SourceCounterChoiceView {
    pub source: ObjectRef,
    pub kind: CounterKind,
    /// Lower bound after the current target and cost requirements.
    pub minimum: u64,
    pub maximum: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<u64>>,
}
impl SourceCounterChoiceView {
    pub fn contains(&self, amount: u64) -> bool {
        self.minimum <= amount
            && amount <= self.maximum
            && self
                .values
                .as_ref()
                .is_none_or(|values| values.binary_search(&amount).is_ok())
    }
}
/// An optional player-counter payment. Zero declines the effect.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct PlayerCounterChoiceView {
    pub kind: crate::cards::PlayerCounterKind,
    pub maximum: u64,
}

/// Incremental, owned selection; counters change together when the player finishes.
/// These intermediate steps are an implementation of one rules choice. Only the
/// decision-making player and players sharing their information see the partial
/// selection; every player sees the resulting public counters after commitment.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TargetCounterRemovalView {
    pub target: ObjectRef,
    #[serde(skip_serializing_if = "crate::cards::is_zero_counter")]
    pub minimum: u64,
    pub maximum: Option<u64>,
    pub selected: Counters,
}
/// Complete action space: concrete choices and full numeric payment/damage domains.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct LegalActionSpace {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_amount: Option<TargetAmountChoiceView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counter_removal: Option<CounterRemovalDomain>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub player_counter_removal: Option<PlayerCounterRemovalDomain>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_counter_choice: Option<SourceCounterChoiceView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub player_counter_choice: Option<PlayerCounterChoiceView>,
    pub mana_lot_spend: Option<ManaLotSpendRange>,
    pub mana_payment: Option<ManaPaymentDomain>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub special_mana_payments: Vec<ManaPaymentChoice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mana_split: Option<ManaSplitChoiceView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mana_combination: Option<ManaCombinationChoiceView>,
    /// Indexed suggestions may be incomplete. Callers can submit a
    /// specific raw action for independent validation.
    #[serde(skip_serializing_if = "is_false")]
    pub manual_actions: bool,
    pub choices: Vec<Action>,
    pub x_choice: Option<XChoiceView>,
    pub damage_assignment: Option<DamageAssignmentRange>,
}

/// Public alternatives for a resolution-time keyword grant, in action-index order.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct KeywordChoiceView {
    pub player: Player,
    pub recipients: Vec<ObjectRef>,
    pub choices: Vec<Keywords>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct Observation {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outside_choice: Option<outside_choices::OutsideChoiceView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub legendary_split_search: Option<LegendarySplitSearchView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub draw_replacement: Option<DrawReplacementView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outside_entry_replacement: Option<OutsideEntryReplacementView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owned_outside: Option<[Option<Vec<Card>>; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub known_outside: Option<[Vec<Card>; 2]>,
    /// Public designation, independent of any later hidden-zone movement.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub companions: Option<[Option<CompanionView>; 2]>,
    /// Tournament players may count their opponents' physical sideboards.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sideboard_counts: Option<[usize; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyword_choice: Option<KeywordChoiceView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_counter_removal: Option<TargetCounterRemovalView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_player_counter_removal: Option<TargetPlayerCounterRemovalView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distributed_counter_removal: Option<DistributedCounterRemovalView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub entry_batch_copy: Vec<EntryBatchCopyView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub face_down_permanents: Vec<FaceDownPermanentView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub face_down_spells: Vec<FaceDownPermanentView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manifest_choice: Option<ManifestChoiceView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creature_type_choice: Option<CreatureTypeChoiceView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub secret_creature_types: Vec<SecretCreatureTypeView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attack_payment: Option<AttackPaymentView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enlist_choice: Option<EnlistChoiceView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attack_exert_choice: Option<AttackExertChoiceView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub defiler_offer: Option<DefilerOffer>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_payment: Option<BlockPaymentView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub player_control: Option<PlayerControlView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub library_cast_look: Option<LibraryCastLookView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zone_search: Option<ZoneSearchView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hand_library_search: Option<HandLibrarySearchView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_counter_choice: Option<SourceCounterChoiceView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub player_counter_choice: Option<PlayerCounterChoiceView>,
    /// Frozen relevant public events; present only with a public historical observer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn_facts: Option<[TurnFactsView; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_library_reveal: Option<LibraryRevealEvent>,
    pub paradigms: Vec<ParadigmView>,
    pub resolved_spell_names: Vec<ResolvedSpellNameView>,
    pub preparations: Vec<PreparationView>,
    pub casualty_declarations: Vec<CasualtyDeclaration>,
    pub conspire_declarations: Vec<ConspireDeclaration>,
    pub cast_costs: Option<CastCostTransaction>,
    pub mana_rollback: Option<ManaRollbackView>,
    pub library_piles: Option<LibraryPilesView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub battlefield_piles: Option<BattlefieldPilesView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sacrifice_piles: Option<Box<SacrificePilesView>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hand_choice: Option<HandChoiceView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mana_value_guess: Option<ManaValueGuessView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hand_deployment: Option<HandDeploymentView>,
    pub keep_types: Option<KeepTypesView>,
    pub linked_exile: Vec<LinkedExileView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub ability_exile_links: Vec<AbilityExileLinkView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub linked_card_names: Vec<LinkedCardName>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub entry_emblems: Vec<EntryEmblemLink>,
    /// Public counter markers on face-down exiled cards, without their card identities.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub face_down_exile_counters: Vec<FaceDownExileCountersView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub face_down_exile_links: Vec<FaceDownExileLinkView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub chosen_creature_links: Vec<ChosenCreatureLinkView>,
    pub dream_exiles: Vec<DreamExileView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub plot_on_resolution: Vec<ObjectRef>,
    pub linked_free_cast_uses: Vec<LinkedFreeCastUseView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub exile_zero_uses: Vec<ExileZeroUseView>,
    pub linked_free_cast_approvals: Vec<LinkedFreeCastApprovalView>,
    pub mana_lots: Vec<ManaLotView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub inert_mana_copy_sources: Vec<ObjectRef>,
    pub mana_lot_spend: Option<ManaLotSpendRange>,
    pub creature_damage_history: Vec<CreatureDamageHistoryView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub permanent_damage_history: Vec<PermanentDamageHistoryView>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub player_damage_history: Vec<PlayerDamageHistoryView>,
    /// Public per-seat receipt for combat damage from at least three distinct Pirates this turn.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub players_combat_damaged_by_three_pirates: Option<[bool; 2]>,
    pub counter_placement_history: Vec<CounterPlacementHistoryView>,
    pub cast_entry_counters: Vec<CastEntryCounterView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub toughness_combat_damage: Option<[bool; 2]>,
    /// Source of the public uncast creature entry replacement through cleanup.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uncast_creature_entry_exile: Option<ObjectRef>,
    /// Source of the public entry replacement that also covers creature tokens.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uncast_creature_token_entry_exile: Option<ObjectRef>,
    pub additional_combats: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after_main_combats: Option<MainPhaseCombatView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inserted_phases: Option<Vec<Step>>,
    /// Pending inserted phases in execution order, with any phase-specific restriction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after_combat_phases: Option<Vec<AfterCombatPhaseView>>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub land_creature_attackers_only: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_end_steps: Option<AdditionalEndStepsView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn_callbacks: Option<Vec<TurnCallbackView>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attack_without_defender: Option<Vec<ObjectRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delayed_begin_combat: Option<Vec<SpellView>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduled_combat_triggers: Option<Vec<ScheduledCombatTriggerView>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn_schedule: Option<TurnScheduleView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub day_night: Option<crate::cards::DayNight>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dungeons: Option<[DungeonPlayerView; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dungeon_choice: Option<DungeonChoiceView>,
    /// Extra attacks this exact permanent can block through cleanup. None is unlimited.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub extra_blocks: Vec<(ObjectRef, Option<u64>)>,
    pub must_be_blocked: Vec<ObjectRef>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub all_blockers_required: Vec<ObjectRef>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub blocker_power_limits: Vec<BlockerPowerLimitView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub blocker_power_ceilings: Vec<(ObjectRef, i32)>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub blocker_color_prohibitions: Vec<BlockerColorProhibitionView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub blocker_subtype_prohibitions: Vec<BlockerSubtypeProhibitionView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub blocker_keyword_requirements: Vec<BlockerKeywordRequirementView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub blocker_restrictions: Vec<BlockerRestrictionView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub controlled_creatures_unblockable: Option<[bool; 2]>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sneak_entries: Vec<ObjectRef>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub must_attack_this_combat: Vec<ObjectRef>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cannot_attack_this_combat: Vec<ObjectRef>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cannot_block_this_combat: Vec<ObjectRef>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub no_combat_damage_assignment: Vec<ObjectRef>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub must_attack_next_combat: Vec<ObjectRef>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub planeswalker_attack_requirements: Vec<PlaneswalkerAttackRequirementView>,
    /// Resolving-controller counts, expiring at each controller's next turn.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_all_attack_until_next_turn: Option<[usize; 2]>,
    /// Resolving-controller counts applying to current creatures of their opponents.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_opposing_attack_until_next_turn: Option<[usize; 2]>,
    /// All-creature attack requirements by affected controller, through cleanup.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_attack_until_cleanup: Option<[usize; 2]>,
    /// Turn-duration requirements per defending seat. Its opponent chooses the blocks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opposing_block_choices: Option<[usize; 2]>,
    /// Per-attacker generic costs by defender seat, expiring on each defender's next turn.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attack_taxes_until_next_turn: Option<[u32; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cannot_block_this_turn: Option<[bool; 2]>,
    /// Frozen until-cleanup blocker power ceilings, indexed by current controller.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocker_power_ceiling_by_controller_this_turn: Option<[Option<u128>; 2]>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub nonflying_cannot_block_this_turn: bool,
    /// Until cleanup, indexed by the current controller of the blocker.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nonflying_block_prohibited_by_controller: Option<[bool; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocker_colors_prohibited_this_turn: Option<u8>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub monocolored_cannot_block_this_turn: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub greater_toughness_cannot_block_this_turn: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub blocker_subtypes_prohibited_this_turn: Vec<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocker_keywords_prohibited_this_turn: Option<Keywords>,
    pub combat_damaged_players: Vec<combat_allocations::CombatDamagePlayerView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub player_combat_damage_this_turn: Option<PlayerCombatDamageView>,
    pub animations: Vec<AnimationView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub power_toughness_switches: Vec<ObjectRef>,
    pub temporary_controls: Vec<TemporaryControlView>,
    pub casting_prohibited: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub noncreature_casting_prohibited: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prohibit_opponent_nonhand_casts: Option<[bool; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opposing_noncreature_tax_until_next_turn: Option<[u64; 2]>,
    /// Values disallowed for opponents, indexed by the player whose next turn expires them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prohibited_opponent_cast_values: Option<Box<[Vec<u64>; 2]>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub prohibited_opponent_cast_names: Vec<(Player, crate::CardName)>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub owner_cast_prohibitions: Vec<OwnerCastProhibitionView>,
    pub damage_prevention_prohibited: bool,
    /// Both players are barred from gaining life until cleanup.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub life_gain_prohibited: bool,
    pub death_exile_replacements: Vec<ExileDeathReplacementView>,
    /// Which players' opponents have their creature deaths exiled until cleanup.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exile_opposing_creature_deaths: Option<[bool; 2]>,
    pub temporary_abilities: Vec<TemporaryAbilityView>,
    /// Exact battlefield objects whose next Adapt ignores counters until cleanup.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub adapt_counter_overrides: Vec<ObjectRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub granted_exhaust_uses: Option<Vec<exhaust::GrantedExhaustUseView>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub self_granted_abilities: Option<Vec<SelfGrantedAbilityView>>,
    pub suspected: Vec<ObjectRef>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub solved_cases: Vec<ObjectRef>,
    pub replacement_choice: Option<ReplacementChoiceView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mana_production_replacement: Option<ManaProductionReplacementView>,
    pub zone_replacement_choice: Option<ZoneReplacementChoiceView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub game_loss_replacement: Option<GameLossReplacementChoice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub life_gain_replacement_choice: Option<LifeGainReplacementChoice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub life_loss_replacement_choice: Option<LifeLossChoice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meld_ordering_choice: Option<MeldOrderingChoice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merge_ordering_choice: Option<MergeOrderingChoice>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub merge_departure_orders: Vec<MergeDepartureOrder>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub melded_permanents: Vec<MeldedPermanentView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub merged_permanents: Vec<MergedPermanentView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mutation_placement: Option<MutationPlacement>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub meld_departure_orders: Vec<MeldDepartureOrder>,
    pub zone_reveals: Vec<ZoneRevealView>,
    /// Library cards already publicly revealed while further choices are pending.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub revealed_library_batch: Vec<ObjectView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revealed_library_life: Option<RevealedLibraryLifeView>,
    pub created_token_choice: Option<CreatedTokenChoiceView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub copied_saga_lore: Option<CopiedSagaLoreView>,
    /// Complete exact numeric cost-payment space, visible only to its actor.
    pub mana_payment: Option<ManaPaymentDomain>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub special_mana_payments: Vec<ManaPaymentChoice>,
    pub endure_choice: Option<EndureChoiceView>,
    pub convoke_choice: Option<ConvokeChoiceView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub improvise_choice: Option<ImproviseChoiceView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delve_choice: Option<DelveChoiceView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waterbend_choice: Option<WaterbendChoiceView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creature_tap_payment: Option<ActivationTapPaymentView>,
    pub delayed_sacrifices: Vec<DelayedSacrificeView>,
    pub delayed_artifact_copies: Vec<SpellView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub delayed_attack_this_turn: Vec<SpellView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub declared_attack_history: Option<Vec<DeclaredAttackHistoryView>>,
    /// Public exact (blocker, attacker) declarations in turn order. Entering blocking is excluded.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub declared_block_pairs_this_turn: Vec<(ObjectRef, ObjectRef)>,
    /// Live exact creatures that blocked or were blocked by a Zombie this turn.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub zombie_block_opponents_this_turn: Vec<ObjectRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creature_entry_history: Option<Vec<CreatureEntryHistoryView>>,
    pub previous_creature_entries: [PreviousCreatureEntries; 2],
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delayed_target_events: Option<Vec<DelayedTargetTriggerView>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub delayed_opponent_attack_until_next_turn: Vec<SpellView>,
    pub delayed_main_mana: Vec<SpellView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delayed_upkeep_tokens: Option<Vec<SpellView>>,
    pub delayed_returns: Vec<DelayedReturnView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delayed_steps: Option<Vec<delayed_steps::DelayedStep>>,
    pub earthbend_returns: Vec<EarthbendReturnView>,
    /// Exact public exile objects awaiting immediate return after departure events.
    pub immediate_blink_return: Option<Vec<ReturnLinkView>>,
    pub mobilize_choice: Option<MobilizeChoiceView>,
    pub saddle_choice: Option<SaddleChoiceView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub teamwork_choice: Option<TeamworkChoiceView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub behold_cost: Option<BeholdCostView>,
    /// Complete scalar domain, visible only to its choosing actor.
    pub x_choice: Option<XChoiceView>,
    pub schema: u32,
    /// Number of distinct declared attacker objects this turn, including departures.
    pub creatures_attacked_this_turn: usize,
    pub cards_exiled_this_turn: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub void_active_this_turn: bool,
    /// Actual battlefield-to-graveyard creature transitions this turn, including tokens.
    pub creatures_died_this_turn: u64,
    #[serde(skip_serializing_if = "crate::cards::is_zero_counter")]
    pub nontoken_creatures_died_this_turn: u64,
    /// Names shared by every creature that died this turn, from public last-known information.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub names_shared_by_dead_creatures: Vec<&'static str>,
    /// Whether any such creature lacked the Zombie subtype when it died.
    #[serde(skip_serializing_if = "is_false")]
    pub non_zombie_creature_died_this_turn: bool,
    pub graveyard_entries_this_turn: Vec<ObjectRef>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub mayhem_discards_this_turn: Vec<ObjectRef>,
    pub catalogue: &'static str,
    pub viewer: Player,
    pub revision: u64,
    pub actor: Option<Player>,
    pub active: Player,
    pub turn: u32,
    pub step: Step,
    pub decision: &'static str,
    /// The exact permanent whose controller can choose whether to untap it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub untap_choice: Option<ObjectRef>,
    pub players: [PlayerView; 2],
    pub objects: Vec<ObjectView>,
    /// Public modes already chosen for exact source incarnations.
    pub modal_history: Vec<ModalHistoryView>,
    /// Committed cycling activations by player and rules name.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cycling_history: Vec<CyclingHistoryView>,
    pub exile_links: Vec<ExileLink>,
    pub exile_permissions: Vec<ExilePlayPermission>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub paid_exile_allowances: Vec<PaidExileAllowance>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limited_exile_plays: Option<Vec<limited_exile::LimitedExilePlay>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub library_cast_with_entry_counter: Option<bool>,
    pub borrowed_abilities: Vec<BorrowedAbilityView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub graveyard_borrowed_abilities: Option<Vec<GraveyardBorrowedAbilityView>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub inherited_abilities: Vec<InheritedAbilityView>,
    pub graveyard_cast_permissions: Vec<GraveyardCastPermissionView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub paid_graveyard_cast_permissions: Vec<PaidGraveyardCastPermission>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embalm_abilities: Option<Vec<EmbalmAbilityView>>,
    pub graveyard_type_uses: Vec<GraveyardTypeUse>,
    pub source_play_uses: Vec<SourcePlayUse>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub collected_exiles: Vec<linked_choices::CollectedExile>,
    pub exiled_copy_grants: Vec<ExiledCopyGrant>,
    pub resolution_free_casts: Option<ResolutionFreeCasts>,
    /// Exact public exile cards that have gained suspend, including cards with no time counters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suspend_cards: Option<Vec<ObjectRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exile_countdowns: Option<Vec<suspend::ExileCountdownView>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exile_landfall_returns: Option<Vec<suspend::ExileLandfallReturnView>>,
    pub cascade: Option<CascadeView>,
    pub miracle: Option<MiracleChoiceView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_draw_reveal: Option<FirstDrawRevealView>,
    pub adventures: Vec<AdventurePermission>,
    pub spell_characteristics: Vec<SpellCharacteristicsView>,
    pub plotted_cards: Vec<PlottedCard>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub foretold_cards: Vec<ForetoldCardView>,
    pub crew_choice: Option<CrewChoiceView>,
    pub crewed_vehicles: Vec<CrewHistory>,
    /// Public exact permanents that will skip the indicated player's next untap.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exertions: Option<Vec<ExertionView>>,
    /// Exact public permanents exerted since the current turn began.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub exerted_this_turn: Vec<ObjectRef>,
    /// Exact permanents that will skip their current controller's next untap.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    /// Sorted by permanent. One entry per remaining controller untap step.
    pub next_controller_untap_locks: Vec<ObjectRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_players_untap_locks: Option<[Vec<ObjectRef>; 2]>,
    /// The live kinds each player's next untap step will leave tapped.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_untap_kind_locks: Option<[u16; 2]>,
    pub warped_cards: Vec<WarpedCard>,
    pub delayed_warp_exiles: Vec<DelayedWarpExileView>,
    pub plot_payment: Option<PlotPaymentView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub face_up_payment: Option<FaceUpPaymentView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub room_unlock_payment: Option<RoomUnlockPaymentView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub room_choice: Option<RoomChoiceView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_manifest_dread: Option<ManifestDreadEvent>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_turned_face_up: Option<ObjectRef>,
    pub triggered_this_turn: Vec<TriggerUse>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub counted_resolutions: Vec<AbilityResolutionCount>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub triggered_this_incarnation: Vec<IncarnationTriggerUse>,
    pub ability_resolutions: Vec<AbilityResolutionView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub activation_ordinals: Vec<ActivationOrdinalView>,
    pub role_choices: Vec<RoleGroupView>,
    pub role_timestamps: Vec<RoleTimestampView>,
    pub base_stat_effects: Vec<BaseStatsEffectView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub until_next_turn_stats: Vec<UntilNextTurnStatsView>,
    pub live_static_sources: Vec<LiveStaticSourceView>,
    pub resolved_stat_subjects: Vec<ResolvedStatSubjectView>,
    pub ability_source_timestamps: Vec<AbilitySourceTimestampView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hand_size_timeline: Option<HandSizeTimelineView>,
    pub keyword_effects: Vec<KeywordEffectView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_linked_effects: Option<Vec<SourceLinkedEffectView>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub damage_source_choice: Option<DamageSourceChoiceView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chosen_source_shields: Option<Vec<ChosenSourceShieldView>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub damage_life_floors: Vec<DamageLifeFloorView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub regeneration_shields: Vec<shield_harness::RegenerationShieldView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub regeneration_prohibited_this_turn: Vec<ObjectRef>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub player_damage_shields: Vec<return_links::PlayerDamageShieldView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub creature_damage_shields: Vec<CreatureDamageShieldView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub prevention_damage_shields: Vec<PreventionDamageShieldView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub damage_doublers: Vec<DamageDoublerView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub controlled_damage_doublers: Vec<ControlledDamageDoublerView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub creature_damage_redirections: Vec<CreatureDamageRedirectionView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub token_doublers: Vec<TokenDoublerView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub token_redirections: Vec<TokenRedirectionView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub noncombat_damage_increases: Vec<NoncombatDamageIncreaseView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub color_damage_increases: Vec<ColorDamageIncreaseView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub player_or_battle_damage_increases: Vec<PlayerOrBattleDamageIncreaseView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub creature_counter_increases: Vec<CreatureCounterIncreaseView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub permanent_counter_increases: Vec<PermanentCounterIncreaseView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolved_ability_modifications: Option<Vec<ResolvedAbilityModificationView>>,
    pub legend_choices: Vec<LegendGroupView>,
    pub stack: Vec<SpellView>,
    /// Public IDs of spells protected by next-spell effects.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub uncounterable_spell_ids: Vec<u64>,
    pub resolving: Option<SpellView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power_difference: Option<effect_choices::PowerDifferenceView>,
    pub retarget: Option<RetargetView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spell_copy_order: Option<Vec<stack_copies::SpellCopyOrderView>>,
    pub target_amount: Option<TargetAmountChoiceView>,
    pub delayed_spell_copies: Vec<SpellView>,
    pub group_move_count: Option<u64>,
    pub optional_search_sequence: Option<OptionalSearchSequence>,
    pub announcing: Option<SpellView>,
    pub announcing_free_hand_permission: Option<ObjectRef>,
    pub used_free_hand_permissions: Vec<ObjectRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub announcing_library_top_cast_permission: Option<LibraryTopCastPermission>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub announcing_exile_allowance: Option<u64>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub used_library_top_cast_permissions: Vec<LibraryTopCastUse>,
    pub suspended_mana_announcements: Vec<ManaAnnouncementView>,
    pub announcing_payment: Option<PendingPaymentView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mana_split: Option<ManaSplitChoiceView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mana_combination: Option<ManaCombinationChoiceView>,
    pub mana_choices: Vec<Mana>,
    /// Exact public provider of the current triggered mana choice.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mana_tap_bonus_source: Option<ObjectRef>,
    pub mode_choices: Vec<ModeChoiceView>,
    pub cost_choices: Vec<SpellCostChoiceView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub spell_reduction_choices: Vec<ManaCost>,
    pub announcing_cost: Option<ManaCost>,
    pub targeting_group: Option<u16>,
    /// Public APNAP choices already made for an optional wheel; None means undecided.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub optional_wheel_choices: Option<[Option<bool>; 2]>,
    pub library_choice: Option<LibraryChoiceView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub simultaneous_scry: Option<SimultaneousScryView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surveil_increase: Option<SurveilIncreaseView>,
    pub library_selection: Option<LibrarySelectionView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolution_card_type: Option<crate::cards::CardTypeChoice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_transform: Option<EntryTransformChoiceView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub equipment_attachment: Option<EquipmentAttachmentView>,
    pub target_library: Option<TargetLibraryView>,
    pub last_target_library_move: Option<TargetLibraryMovement>,
    /// Most recent public attacker destinations, by pre-move object in declaration
    /// order. This record contains no information about private library ordering.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub last_attacker_placements: Vec<(ObjectRef, LibraryDestination)>,
    pub recovery_choice: Option<RecoveryChoiceView>,
    pub milled_choice: Option<MilledSelectionView>,
    pub search_choice: Option<SearchChoiceView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub revealed_search_cards: Vec<ObjectView>,
    pub search_distribution: Option<SearchDistributionView>,
    pub search_destination_choice: Option<SearchDestinationChoiceView>,
    pub effect_choice: Option<EffectChoiceView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub processor_choice: Option<ProcessorChoiceView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chosen_card_name: Option<crate::CardName>,
    pub entry_value: Option<entry_choices::EntryChoiceView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub noted_life: Option<Box<Vec<(ObjectRef, i128)>>>,
    pub aura_entry: Option<entries::AuraEntryView>,
    /// The public transforming permanent whose controller currently chooses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_transform: Option<ObjectRef>,
    pub entry_life: Option<entries::EntryLifeView>,
    pub entry_replacement: Option<entry_tap::EntryTapView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_replacement_order: Option<EntryReplacementOrderView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_replacement_entrants: Option<Vec<ObjectRef>>,
    pub entry_timestamps: Option<entries::EntryTimestampView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_copy: Option<EntryCopyChoiceView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub next_entry_copies: Vec<NextEntryCopyView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_exile: Option<EntryExileChoiceView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_devour: Option<EntryDevourChoiceView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_riot: Option<EntryRiotChoiceView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_unleash: Option<EntryUnleashChoiceView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub entry_unleash_answers: Vec<EntryUnleashChoiceView>,
    pub entry_tribute: Option<EntryTributeChoiceView>,
    /// Public Tribute choices in the current entry event, in decision order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub entry_tribute_answers: Vec<EntryTributeChoiceView>,
    pub additional_cost: Option<AdditionalCostView>,
    pub forage: Option<ForageView>,
    pub evidence: Option<EvidenceView>,
    pub last_evidence: Option<EvidenceEventView>,
    pub connive_choice: Option<connive::ConniveChoiceView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proliferate_choice: Option<proliferate::ProliferateView>,
    pub known_hand: Vec<ObjectRef>,
    pub explore_choice: Option<ExploreChoiceView>,
    pub last_explore: Option<ExploreEventView>,
    /// Most recent roll, including natural, modified, and ignored results. Public to both players.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_dice_roll: Option<DiceRollView>,
    /// One-based groups referred to by copiable token and last-known recipes.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub copied_trigger_groups: Vec<CopiedTriggersView>,
    pub known_library_top: [Option<RevealedLibraryCard>; 2],
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attempt: Option<AttemptView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_attempt_outcome: Option<AttemptOutcomeView>,
    pub payment_request: Option<PaymentRequestView>,
    pub resolution_payment: Option<resolution_mana::ResolutionPaymentView>,
    pub waiting_triggers: Vec<SpellView>,
    pub effect_discards: Vec<CardId>,
    /// Whether each player has chosen to discard in an optional APNAP batch.
    /// Only that player's information set includes the chosen card's identity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub optional_effect_discards: Option<[Option<bool>; 2]>,
    pub attackers: Vec<CardId>,
    pub attack_declarations: Vec<AttackDeclaration>,
    pub blocking: Vec<CardId>,
    pub blocks: Vec<(CardId, CardId)>,
    pub damage_assigned: Vec<DamageEvent>,
    pub damage_source: Option<CardId>,
    pub damage_assignment: Option<DamageAssignmentRange>,
    pub outcome: Option<Outcome>,
    /// Indexed suggestions may be incomplete. Callers can submit a
    /// specific raw action for independent validation.
    #[serde(skip_serializing_if = "is_false")]
    pub manual_actions: bool,
    pub actions: Vec<Action>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub fn new(config: Config) -> Result<Self, Error> {
        Self::new_inner(config, None, false, None)
    }

    /// Register one public commander per seat for Freeform card effects. Each
    /// designation selects a unique physical legendary card in the shuffled
    /// deck. Ordinary Freeform starting zones, deck rules and life totals apply.
    pub fn new_with_commanders(
        config: Config,
        commanders: [Option<Card>; 2],
    ) -> Result<Self, Error> {
        let rules = config.deck_rules;
        let mut game = Self::new(config)?;
        game.register_commanders(rules, commanders)?;
        Ok(game)
    }

    fn register_commanders(
        &mut self,
        rules: DeckRules,
        commanders: [Option<Card>; 2],
    ) -> Result<(), Error> {
        for (seat, card) in commanders.into_iter().enumerate() {
            let Some(card) = card else { continue };
            if rules != DeckRules::Freeform
                || card.index() >= Card::catalogue_len()
                || !card.is_legendary()
            {
                return Err(Error::InvalidDeck(
                    "commander designations require legendary cards in Freeform".into(),
                ));
            }
            let mut slots = self.state.objects.iter().enumerate().filter(|(_, object)| {
                object.owner.index() == seat && object.card == card && object.is_card()
            });
            let id = match (slots.next(), slots.next()) {
                (Some((index, _)), None) => index as CardId,
                _ => {
                    return Err(Error::InvalidDeck(
                        "each designated commander must occur exactly once in its owner's deck"
                            .into(),
                    ));
                }
            };
            self.state.players[seat].commander = Some((id, card));
        }
        Ok(())
    }

    /// The immutable starting identity is independent of the commander's
    /// current face, controller, current zone and copiable characteristics.
    pub fn commander(&self, owner: Player) -> Option<Card> {
        self.state.players[owner.index()]
            .commander
            .map(|(_, card)| card)
    }

    fn is_commander(&self, owner: Player, object: ObjectRef) -> bool {
        self.state.players[owner.index()]
            .commander
            .is_some_and(|(slot, _)| {
                slot == object.card
                    || self.merged_permanent(object).is_some_and(|row| {
                        row.components.iter().any(|part| part.object.card == slot)
                    })
                    || self
                        .melded_permanent(object)
                        .is_some_and(|row| row.companion.card == slot)
            })
    }

    /// Register a private outside-game pool alongside public Freeform commanders.
    /// Only the main deck is eligible for commander designation.
    pub fn new_with_outside_and_commanders(
        config: Config,
        outside: OutsideGameConfig,
        commanders: [Option<Card>; 2],
        invite_companions: bool,
    ) -> Result<Self, Error> {
        let rules = config.deck_rules;
        let mut game = Self::new_inner(config, Some(outside), invite_companions, None)?;
        game.register_commanders(rules, commanders)?;
        Ok(game)
    }

    pub fn new_with_outside(config: Config, outside: OutsideGameConfig) -> Result<Self, Error> {
        Self::new_inner(config, Some(outside), false, None)
    }

    /// Invite both seats to declare a companion before shuffling. The ordinary
    /// outside constructor records that both already declined this optional step.
    pub fn new_with_companions(config: Config, outside: OutsideGameConfig) -> Result<Self, Error> {
        Self::new_inner(config, Some(outside), true, None)
    }

    fn validate_outside(config: &Config, outside: &OutsideGameConfig) -> Result<(), Error> {
        if outside.mode == OutsideGameMode::ConstructedSideboard
            && config.deck_rules == DeckRules::Freeform
        {
            return Err(Error::InvalidDeck(
                "constructed sideboards require constructed rules".into(),
            ));
        }
        if outside.mode == OutsideGameMode::LimitedSideboard
            && config.deck_rules != DeckRules::Freeform
        {
            return Err(Error::InvalidDeck(
                "limited sideboards require Freeform deck rules".into(),
            ));
        }
        for (deck, pool) in config.decks.iter().zip(&outside.pools) {
            if outside.mode == OutsideGameMode::LimitedSideboard && deck.len() < 40 {
                return Err(Error::InvalidDeck("limited needs at least 40 cards".into()));
            }
            if pool.len() > 65_535
                || (outside.mode == OutsideGameMode::ConstructedSideboard && pool.len() > 15)
            {
                return Err(Error::InvalidDeck(
                    "outside-game pool exceeds its mode's limit".into(),
                ));
            }
            for &card in pool {
                if card.index() >= Card::catalogue_len() {
                    return Err(Error::InvalidDeck("unknown outside card identity".into()));
                }
                if card.is_token()
                    || card.is_emblem()
                    || card.is_dungeon()
                    || card.inset_parent().is_some()
                    || card.room_parent().is_some()
                    || card.split_parent().is_some()
                    || card.prototype_parent().is_some()
                    || card.bestow_parent().is_some()
                    || card.face_parent().is_some()
                    || card.is_meld_face()
                    || !card.is_supported()
                    || outside_names::names(card).is_none()
                {
                    return Err(Error::InvalidDeck(
                        "outside-game pool requires supported physical front cards".into(),
                    ));
                }
                if outside.mode == OutsideGameMode::ConstructedSideboard
                    && config.deck_rules == DeckRules::Standard
                    && !card.is_standard_legal()
                {
                    return Err(Error::InvalidDeck(format!(
                        "not Standard legal in this catalogue: {}",
                        card.name()
                    )));
                }
            }
            if outside.mode == OutsideGameMode::ConstructedSideboard {
                let mut counts = std::collections::HashMap::<&str, (usize, u8)>::new();
                for &card in deck.iter().chain(pool) {
                    if let Some(limit) = card.info().deck_limit {
                        let names = outside_names::names(card).ok_or_else(|| {
                            Error::InvalidDeck(format!(
                                "missing structured Oracle names for {}",
                                card.name()
                            ))
                        })?;
                        for name in names {
                            let entry = counts
                                .entry(crate::card_names::comparison_key(name))
                                .or_insert((0, limit));
                            entry.0 += 1;
                            entry.1 = entry.1.min(limit);
                            if entry.0 > usize::from(entry.1) {
                                return Err(Error::InvalidDeck(format!(
                                    "more than {} {} across deck and sideboard",
                                    entry.1, name
                                )));
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn new_inner(
        config: Config,
        outside: Option<OutsideGameConfig>,
        companions: bool,
        search_chance: Option<Box<search_game::SearchChance>>,
    ) -> Result<Self, Error> {
        transaction::attempt(|| Self::build_game(config, outside, companions, search_chance))?
    }

    fn build_game(
        config: Config,
        outside: Option<OutsideGameConfig>,
        companions: bool,
        search_chance: Option<Box<search_game::SearchChance>>,
    ) -> Result<Self, Error> {
        for deck in &config.decks {
            // Explicit representation bound, never silent truncation.
            if deck.len() < 7 || deck.len() > 65_535 {
                return Err(Error::InvalidDeck(
                    "supported deck size is 7..=65535".into(),
                ));
            }
            if deck
                .iter()
                .any(|card| card.index() >= Card::catalogue_len())
            {
                return Err(Error::InvalidDeck("unknown card identity".into()));
            }
            if config.deck_rules != DeckRules::Freeform {
                if deck.len() < 60 {
                    return Err(Error::InvalidDeck("constructed needs 60 cards".into()));
                }
                let mut counts = legality_work::table(0u8, Card::catalogue_len());
                for &card in deck {
                    if let Some(limit) = card.info().deck_limit {
                        counts[card.index()] = counts[card.index()].saturating_add(1);
                        if counts[card.index()] > limit {
                            return Err(Error::InvalidDeck(format!(
                                "more than {limit} {}",
                                card.name()
                            )));
                        }
                    }
                }
            }
            for &card in deck {
                if card.is_token()
                    || card.is_emblem()
                    || card.is_dungeon()
                    || card.inset_parent().is_some()
                    || card.room_parent().is_some()
                    || card.split_parent().is_some()
                    || card.prototype_parent().is_some()
                    || card.bestow_parent().is_some()
                    || card.face_parent().is_some()
                    || card.is_meld_face()
                {
                    return Err(Error::InvalidDeck(
                        if card.face_parent().is_some() || card.is_meld_face() {
                            "back face definitions cannot be submitted in decks"
                        } else if card.inset_parent().is_some() {
                            "inset spell definitions cannot be submitted in decks"
                        } else if card.bestow_parent().is_some() {
                            "bestow characteristics cannot be submitted separately in decks"
                        } else if card.prototype_parent().is_some() {
                            "prototype characteristics cannot be submitted separately in decks"
                        } else if card.room_parent().is_some() {
                            "Room door definitions cannot be submitted in decks"
                        } else if card.split_parent().is_some() {
                            "split half definitions cannot be submitted in decks"
                        } else if card.is_dungeon() {
                            "dungeons cannot be submitted in decks"
                        } else if card.is_emblem() {
                            "emblems cannot be submitted in decks"
                        } else {
                            "tokens cannot be submitted in decks"
                        }
                        .into(),
                    ));
                }
                if config.deck_rules == DeckRules::Standard && !card.is_standard_legal() {
                    return Err(Error::InvalidDeck(format!(
                        "not Standard legal in this catalogue: {}",
                        card.name()
                    )));
                }
                if !card.is_supported() {
                    return Err(Error::InvalidDeck(format!(
                        "rules not implemented: {}",
                        card.name()
                    )));
                }
            }
        }
        // Combined deck limits read characteristics from both lists.
        // Validate every main deck ID before looking at the sideboards.
        if let Some(outside) = &outside {
            Self::validate_outside(&config, outside)?;
        }
        let mut objects = Vec::with_capacity(config.decks.iter().map(Vec::len).sum());
        let mut players = std::array::from_fn(|_| PlayerState {
            commander: None,
            turns_started: 0,
            has_begun_extra_turn_this_game: false,
            enduring_story: false,
            citys_blessing: false,
            cannot_gain_life_for_game: false,
            cannot_gain_life_until_cleanup: false,
            speed: 0,
            speed_triggered_this_turn: false,
            turn_facts: TurnFactsView::default(),
            hexproof_until_end_turn: false,
            hexproof_colors_until_end_turn: 0,
            ignore_opposing_player_and_creature_hexproof: false,
            token_creation_attempted_this_turn: false,
            mountain_mana_bonus: 0,
            jace_loyalty_anytime: false,
            planeswalker_loyalty_prohibited: false,
            library_top_life_play: false,
            library_top_play: false,
            opposing_library_top_play: false,
            exile_opposing_creature_deaths: false,
            no_maximum_hand_size: false,
            extra_land_plays_remaining: 0,
            extra_land_plays_granted: 0,
            nonland_permanents_entered_this_turn: 0,
            lands_entered_this_turn: 0,
            mount_or_vehicle_entries_this_turn: 0,
            spells_cast_this_turn: 0,
            dilemmas_faced_this_turn: 0,
            has_cast_spell_this_game: false,
            approach_casts: 0,
            spell_mana_spent_this_turn: 0,
            instant_sorcery_cast_this_turn: 0,
            multicolored_cast_count: 0,
            creature_spells_cast_this_turn: 0,
            equip_activated_this_turn: false,
            cards_drawn_this_turn: 0,
            scried_or_surveilled_this_turn: false,
            surveilled_this_turn: false,
            committed_crime_this_turn: false,
            loyalty_ability_activated_this_turn: false,
            planeswalker_loyalty_activated_this_turn: false,
            legend_rule_ignored_this_turn: false,
            damage_received_this_turn: 0,
            noncombat_damage_last_turn: false,
            combat_damage_since_last_own_turn: false,
            noncombat_damage_dealt_by_color_this_turn: [0; 5],
            drew_in_own_draw_step: false,
            cards_discarded_this_turn: 0,
            permanents_sacrificed_this_turn: 0,
            cards_library_to_graveyard_this_turn: 0,
            descended_this_turn: 0,
            cards_left_graveyard_this_turn: 0,
            cards_entered_graveyard_this_turn: 0,
            food_sacrificed_this_turn: false,
            controlled_creature_died_this_turn: false,
            controlled_creatures_died_this_turn: 0,
            controlled_creature_departures_this_turn: 0,
            controlled_creatures_exiled_this_turn: 0,
            life_gain_events_this_turn: 0,
            life_gained_this_turn: 0,
            life_lost_this_turn: 0,
            lost_life_last_turn: false,
            attacked_this_turn: false,
            greatest_declared_attack_power_this_turn: None,
            life: STARTING_LIFE,
            poison_counters: 0,
            poison_counters_prohibited_until_cleanup: false,
            other_player_counters: None,
            mana: [0; 6],
            library: SharedVec::default(),
            mulligans: 0,
            kept: false,
            attempted_empty_draw: false,
            combat_red_mana: 0,
        });
        let rng = Rng(config.seed);
        let pending = if companions {
            let minimum = match (
                config.deck_rules,
                outside.as_ref().ok_or(Error::InvalidState("outside"))?.mode,
            ) {
                (_, OutsideGameMode::LimitedSideboard) => 40,
                (DeckRules::Freeform, _) => 7,
                _ => 60,
            };
            Pending::CompanionChoice {
                player: config.starting_player,
                minimum,
            }
        } else {
            Pending::Mulligan(config.starting_player)
        };
        for (p, deck) in [Player::P0, Player::P1].into_iter().zip(config.decks) {
            for card in deck {
                let id = objects.len() as CardId;
                objects.push(Object {
                    card,
                    copy_kind: CopyKind::None,
                    owner: p,
                    controller: p,
                    zone: Zone::Library,
                    generation: 0,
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
                    damage_dealt_this_turn: DamageDealtThisTurn::None,
                    targeted_this_turn_by: 0,
                    exerted_this_turn: false,
                    incarnation_history: IncarnationHistory::EMPTY,
                    deathtouch_since_sba: false,
                    growth: Stats::default(),
                    gained_keywords: Keywords::NONE,
                    text_changes: Default::default(),
                    counters: InitialCounters::default(),
                    used_abilities: 0,
                    loyalty_usage: LoyaltyUsage::UNUSED,
                    class_level: 1,
                    attached_to: None,
                    attached_to_player: None,
                });
                players[p.index()].library.push(id);
            }
        }
        let mut game = Self {
            revision: 0,
            settled_handoff: None,
            state: State {
                outside_game: outside.map(|value| {
                    Box::new(OutsideGameState {
                        companions: Default::default(),
                        mode: value.mode,
                        pools: value.pools.map(Into::into),
                        choice: None,
                        pending_entry: None,
                        pool_versions: [0; 2],
                        plays_remaining: [0; 2],
                        next_choice_id: 0,
                        known: Default::default(),
                    })
                }),
                library_top: None,
                cast_rollback: None,
                emerge_caster: None,
                paradigm: None,
                ending_turn: false,
                turn_skips: None,
                untap_skips: None,
                player_control: None,
                turn_schedule: None,
                day_night: None,
                previous_turn_casts: Default::default(),
                dungeons: None,
                bound_sources: None,
                mana_lots: None,
                linked_choices: None,
                zone_rules: None,
                zone_reveals: None,
                controls: None,
                temporary_controls: None,
                casting_prohibited: false,
                noncreature_casting_prohibited: false,
                spell_allowance_until_cleanup: [None; 2],
                damage_prevention_prohibited: false,
                replacements: None,
                objects: objects.into(),
                named_counters: None,
                battle_protectors: None,
                battle_combat_types: None,
                combat_defender_types: None,
                combat_rules: None,
                combat_payment: None,
                attack_enlist: None,
                attack_exert: None,
                permanent_damage_history: None,
                excess_damage_controllers: 0,
                turn_event_history: None,
                tap_history: None,
                counter_placement_history: None,
                first_counter_kind_events: None,
                cast_entry_counters: None,
                entry_values: None,
                noted_life: None,
                entered_this_turn: None,
                entered_creature_types: None,
                creature_entry_history: None,
                power_up_uses: None,
                copy_recipes: None,
                temporary_copies: None,
                copy_grant_origins: None,
                graveyard_entries: None,
                combat_graveyard_entries: None,
                mayhem_discards: None,
                battlefield_graveyard_entries: None,
                nightmare_cull: None,
                stack_copy_data: None,
                delayed_artifact_copies: None,
                delayed_attack_this_turn: None,
                declared_attack_history: None,
                delayed_target_events: None,
                delayed_opponent_attack_until_next_turn: None,
                delayed_main_mana: None,
                delayed_upkeep_tokens: None,
                modal_history: None,
                cycling_history: None,
                face_changes: None,
                transform_choices: None,
                room_state: None,
                ability_resolutions: None,
                activation_ordinals: None,
                attacked_this_turn: Vec::new().into(),
                cards_exiled_this_turn: false,
                void_active_this_turn: false,
                creatures_died_this_turn: 0,
                nontoken_creatures_died_this_turn: 0,
                non_zombie_creature_died_this_turn: false,
                free_tokens: Default::default(),
                static_sources: Default::default(),
                token_replacement_sources: Default::default(),
                cast_sources: Default::default(),
                expend_sources: None,
                bend_sources: None,
                activation_observers: None,
                attack_sources: Default::default(),
                tap_sources: Default::default(),
                damage_sources: Default::default(),
                discard_sources: Default::default(),
                draw_sources: Default::default(),
                cleanup_discards: Default::default(),
                triggered_this_turn: Default::default(),
                counted_resolutions: None,
                creature_type_casts: None,
                step_sources: Default::default(),
                life_sources: Default::default(),
                scry_sources: Default::default(),
                renown_sources: Default::default(),
                investigate_sources: Default::default(),
                entry_observers: Default::default(),
                counter_sources: Default::default(),
                death_sources: Default::default(),
                ability_target_sources: None,
                attachment_sources: Default::default(),
                exile_links: Default::default(),
                exile_permissions: Default::default(),
                hand_play_bans: None,
                borrowed_links: None,
                graveyard_borrowing: None,
                borrowed_slots: None,
                borrowed_uses: None,
                granted_exhaust_uses: None,
                used_free_hand_permissions: None,
                graveyard_cast_permissions: None,
                embalm_abilities: None,
                turn_cast_grants: None,
                uncounterable_spell_ids: None,
                graveyard_type_uses: None,
                source_play_uses: None,
                outside_play: None,
                exiled_copy_grants: None,
                resolution_free_casts: None,
                suspend: None,
                miracle: None,
                temporary_abilities: None,
                adapt_counter_overrides: None,
                self_granted_abilities: None,
                suspected: None,
                solved_cases: None,
                death_exile_replacements: None,
                roles: None,
                hand_size: None,
                preparations: None,
                adventures: None,
                plot: None,
                warp: None,
                known_hand: SharedVec::default(),
                explore_data: None,
                last_dice_roll: None,
                copied_trigger_groups: None,
                manifest: None,
                evidence_data: None,
                delayed_sacrifices: None,
                delayed_returns: None,
                earthbend_returns: None,
                mobilize: None,
                exertions: None,
                saddle_history: Default::default(),
                saddle_payment: None,
                crew: None,
                library_movements: None,
                players,
                rng,
                search_chance,
                active: config.starting_player,
                priority: config.starting_player,
                starting: config.starting_player,
                turn: 1,
                step: Step::Pregame,
                pending,
                sba_batch: None,
                entry_batch: None,
                stack: Default::default(),
                resolving: None,
                announcing: None,
                activation_payment: None,
                mana_announcement_stack: None,
                payment_sequence: [0; 2],
                last_attempt_outcome: [None; 2],
                pending_triggers: Default::default(),
                trigger_multiplicity: None,
                ordering_triggers: Default::default(),
                next_stack_id: 0,
                passes: 0,
                mulligan_round: [false; 2],
                land_played: false,
                continuous_land_plays_used: 0,
                attack_declared: false,
                attackers: Default::default(),
                blocking: Default::default(),
                blocks: Default::default(),
                selected_attackers: Default::default(),
                selected_blocks: Default::default(),
                hits: Default::default(),
                damage_choices: Default::default(),
                first_strikers: Default::default(),
                outcome: None,
            },
        };
        if !companions {
            game.deal_opening_hands();
        }
        Ok(game)
    }

    fn deal_opening_hands(&mut self) {
        for (seat, player) in self.state.players.iter_mut().enumerate() {
            self.state.rng.shuffle(&mut player.library);
            if let Some(chance) = &mut self.state.search_chance {
                chance.opening(seat, &mut player.library);
            }
        }
        for p in [Player::P0, Player::P1] {
            for _ in 0..7 {
                self.draw(p);
            }
        }
        if self.state.objects.iter().any(|o| {
            o.card.zone_replacement().is_some()
                || zone_replacements::card_provides_prevention(o.card)
                || life_gain::can_double(o.card)
        }) {
            self.state.zone_rules = Some(Box::default());
        }
        self.state.pending = Pending::Mulligan(self.state.starting);
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }
    pub fn outcome(&self) -> Option<Outcome> {
        self.state.outcome
    }
    pub fn snapshot(&self) -> Snapshot {
        Snapshot(self.state.clone())
    }
    pub fn restore(&mut self, snapshot: &Snapshot) -> Result<(), Error> {
        let revision = self.revision.checked_add(1).ok_or(Error::CapacityExceeded(
            crate::CapacityExceeded {
                resource: "revision exhausted",
            },
        ))?;
        self.state.clone_from(&snapshot.0);
        self.settled_handoff = None;
        self.revision = revision;
        Ok(())
    }

    /// Player whose game decisions must currently be made. Resources and
    /// object controllers continue to belong to this semantic player.
    pub fn semantic_actor(&self) -> Option<Player> {
        match self.state.pending {
            Pending::OpeningHand { player: p, .. }
            | Pending::OptionalSearch(p)
            | Pending::CompanionChoice { player: p, .. }
            | Pending::CompanionPayment { player: p }
            | Pending::Mulligan(p)
            | Pending::Bottom { player: p, .. } => Some(p),
            Pending::Priority => Some(self.state.priority),
            Pending::MutationPlacement { ref choice } => Some(choice.player),
            Pending::MiracleReveal { player }
            | Pending::ResolutionCasts { player }
            | Pending::ZoneReplacement { player }
            | Pending::GameLossReplacement { player }
            | Pending::LifeLossReplacement { player }
            | Pending::LifeGainReplacement { player }
            | Pending::SpendTurnSkip { player }
            | Pending::ManaExpiryReplacement { player }
            | Pending::ManaProductionReplacement { player }
            | Pending::MeldOrdering { player }
            | Pending::MergeOrdering { player }
            | Pending::ManaLotSpend { player }
            | Pending::Replacement { player }
            | Pending::CreatedToken { player }
            | Pending::CopiedSagaLore { player }
            | Pending::PlotX { player }
            | Pending::PlotPayment { player }
            | Pending::FaceUpPayment { player }
            | Pending::RoomUnlockPayment { player }
            | Pending::RoomChoice { player }
            | Pending::EvidenceIntent { player }
            | Pending::Evidence { player }
            | Pending::Dungeon { player, .. }
            | Pending::DungeonRoom { player }
            | Pending::Endure { player, .. }
            | Pending::Harmonize { player }
            | Pending::Convoke { player }
            | Pending::Improvise { player }
            | Pending::Delve { player }
            | Pending::Waterbend { player }
            | Pending::CreatureTapPayment { player }
            | Pending::Mobilize { player }
            | Pending::BlightIntent { player }
            | Pending::BlightPayment { player }
            | Pending::SneakReturnCost { player }
            | Pending::WebSlingingReturnCost { player }
            | Pending::BeamMeUpReturnCost { player }
            | Pending::TeamworkIntent { player }
            | Pending::TeamworkPayment { player }
            | Pending::Saddle { player }
            | Pending::Crew { player }
            | Pending::Explore { player }
            | Pending::Manifest { player }
            | Pending::Bargain { player }
            | Pending::CastBehold { player }
            | Pending::BeholdCost { player }
            | Pending::ResolutionX { player }
            | Pending::SourceCounterAmount { player }
            | Pending::PlayerCounterAmount { player, .. }
            | Pending::EntryBatchCopy { player }
            | Pending::TargetCounterRemoval { player }
            | Pending::X { player }
            | Pending::Casualty { player }
            | Pending::Conspire { player }
            | Pending::BeholdType { player }
            | Pending::ConspirePayment { player, .. }
            | Pending::ManaRollback { player }
            | Pending::CastCosts { player }
            | Pending::CasualtyPayment { player, .. }
            | Pending::Kicker { player }
            | Pending::Defiler { player }
            | Pending::WaterbendCost { player }
            | Pending::LibraryCastPermission { player }
            | Pending::Gift { player }
            | Pending::Offspring { player }
            | Pending::SpellCost { player }
            | Pending::ActivationCost { player }
            | Pending::ConniveOrder { player }
            | Pending::ResolutionLife { player }
            | Pending::RevealedLibraryLifeChoice { player }
            | Pending::ResolutionMana { player }
            | Pending::AttackPayment { player }
            | Pending::Enlist { player }
            | Pending::AttackExert { player }
            | Pending::BlockPayment { player }
            | Pending::AdditionalCost { player }
            | Pending::EntryTimestamp { player }
            | Pending::EntryReplacementEntrant { player }
            | Pending::EntryReplacement { player }
            | Pending::LinkedChoice { player }
            | Pending::CreatureTypeChoice { player }
            | Pending::CastCreatureTypeChoice { player }
            | Pending::EntryValue { player }
            | Pending::EntryAttackingDefender { player }
            | Pending::EntryCopy { player }
            | Pending::EntryExile { player }
            | Pending::EntryDevour { player }
            | Pending::ProcessExile { player, .. }
            | Pending::EntryRiot { player }
            | Pending::EntryUnleash { player }
            | Pending::EntryTributeOrder { player }
            | Pending::EntryTribute { player }
            | Pending::LandCardName { player }
            | Pending::CardName { player, .. }
            | Pending::EntryLife { player }
            | Pending::EntryBehold { player }
            | Pending::AsTransform { player }
            | Pending::AuraEntry { player }
            | Pending::TokenChoice { player, .. }
            | Pending::KeywordChoice { player, .. }
            | Pending::SourceCounterKind { player, .. }
            | Pending::TargetCounterKindToPut { player, .. }
            | Pending::EntrantCounterKind { player, .. }
            | Pending::TargetExistingCounterKindToPut { player, .. }
            | Pending::AdjustTargetCounters { player, .. }
            | Pending::ResolutionCardType { player, .. }
            | Pending::ResolutionColor { player }
            | Pending::ResolutionColors { player }
            | Pending::ResolutionBasicLandType { player, .. }
            | Pending::ResolutionTextChange { player, .. }
            | Pending::ResolutionPermanentType { player }
            | Pending::PowerThreshold { player, .. }
            | Pending::SacrificeNumber { player, .. }
            | Pending::RevealedLinkedPlay { player, .. }
            | Pending::Proliferate { player }
            | Pending::EffectChoice { player }
            | Pending::HandDefender { player }
            | Pending::Role { player }
            | Pending::Legend { player }
            | Pending::MilledSelection { player }
            | Pending::HandCardChoice { player }
            | Pending::GuessManaValue { player, .. }
            | Pending::RevealedDiscard { player, .. }
            | Pending::RecoverMilled { player, .. }
            | Pending::EffectSearch { player }
            | Pending::HandLibrarySearch { player }
            | Pending::LibraryGraveyardSearch { player }
            | Pending::EquipmentAttachment { player }
            | Pending::EffectLibrarySelection { player }
            | Pending::EffectLibrary { player }
            | Pending::SurveilIncrease { player }
            | Pending::EffectMana { player, .. }
            | Pending::PayCosts { player }
            | Pending::Modes { player }
            | Pending::Retarget { player }
            | Pending::SpellCopyOrder { player }
            | Pending::TargetAmount { player }
            | Pending::Targets { player }
            | Pending::OrderTriggers { player }
            | Pending::TargetLibrary { player }
            | Pending::ManaValueParity { player }
            | Pending::LinkedExile { player }
            | Pending::DamageSource { player }
            | Pending::ForageMethod { player }
            | Pending::Forage { player }
            | Pending::EffectOptional { player, .. }
            | Pending::EffectDiscard { player, .. }
            | Pending::OutsideGameChoice { player }
            | Pending::OutsideSourcePlay { player }
            | Pending::LegendarySplitSearch { player }
            | Pending::OutsideEntryReplacement { player } => Some(player),
            Pending::UntapStepChoice(_)
            | Pending::UntapStepSelection(_)
            | Pending::Attackers
            | Pending::Discard => Some(self.state.active),
            // Keep the phase's actor even if a corrupt checkpoint lost its
            // choice. The shared action visitor must report the missing data.
            Pending::Damage => Some(
                self.state
                    .damage_choices
                    .last()
                    .map_or(self.state.active, |choice| choice.source.controller),
            ),
            Pending::Blockers => Some(self.block_declaration_chooser()),
            Pending::Terminal => None,
        }
    }

    /// External decision maker, including a player controlling another player.
    pub fn actor(&self) -> Option<Player> {
        self.semantic_actor().map(|p| self.decision_controller(p))
    }

    /// Report failures in either the indexed menu or a numeric domain.
    pub fn try_legal_action_space(&self) -> Result<LegalActionSpace, Error> {
        transaction::attempt(|| self.legal_action_space())
    }

    /// Indexed suggestions and numeric domains. If manual_actions is set,
    /// a raw proposal can name a source or pair outside the indexed rows.
    pub fn legal_action_space(&self) -> LegalActionSpace {
        let mut choices = Vec::new();
        let manual = self.collect_actions(&mut choices);
        self.action_space_with_choices(choices, manual)
    }

    fn action_space_with_choices(
        &self,
        choices: Vec<Action>,
        manual_actions: bool,
    ) -> LegalActionSpace {
        LegalActionSpace {
            target_amount: self.target_amount_choice(),
            counter_removal: self.counter_removal_domain(),
            player_counter_removal: self.player_counter_removal_domain(),
            source_counter_choice: self.source_counter_choice(),
            player_counter_choice: self.player_counter_choice(),
            mana_lot_spend: self.mana_lot_spend_range(),
            mana_payment: self.mana_payment_domain(),
            special_mana_payments: special_mana_payments(&choices),
            mana_split: self.mana_split_choice(),
            mana_combination: self.mana_combination_choice(),
            manual_actions,
            choices,
            x_choice: self.x_choice(),
            damage_assignment: self.damage_assignment_range(),
        }
    }
    /// Exact bounds without allocating or enumerating numeric damage amounts.
    pub fn damage_assignment_range(&self) -> Option<DamageAssignmentRange> {
        self.choice_hint(|| self.read_damage_assignment_range())
    }
    fn read_damage_assignment_range(&self) -> Option<DamageAssignmentRange> {
        if self.state.pending != Pending::Damage {
            return None;
        }
        self.combat_damage_range()
    }
    /// Reuse the caller's buffer. See legal_action_space for partial
    /// menus and numeric domains.
    pub fn legal_actions_into(&self, out: &mut Vec<Action>) {
        self.collect_actions(out);
    }
    fn collect_actions(&self, out: &mut Vec<Action>) -> bool {
        out.clear();
        if self.semantic_actor().is_none() {
            return false;
        }
        let mut partial = false;
        match transaction::advisory(|| {
            self.check_work(|| {
                self.visit_actions_at(None, 0, &mut partial, |a| {
                    out.push(a);
                    false
                })
            })
        }) {
            Ok(visited) => {
                visited.is_none()
                    || partial
                    || self.manual_combat()
                    || matches!(
                        self.state.pending,
                        Pending::EffectMana {
                            production: ManaProduction::Combination { amount: 6.., .. },
                            ..
                        }
                    )
            }
            Err(_) => {
                // Only work exhaustion permits a partial menu. Do not offer
                // a speculative index or imply that a raw action is available.
                out.clear();
                false
            }
        }
    }

    /// A failed rules query is distinct from an empty menu or a work limit.
    pub fn try_legal_actions(&self) -> Result<Vec<Action>, Error> {
        transaction::attempt(|| self.legal_actions())
    }

    /// Concrete indexed suggestions in deterministic order.
    pub fn legal_actions(&self) -> Vec<Action> {
        let mut actions = Vec::new();
        self.legal_actions_into(&mut actions);
        actions
    }

    /// Mutation happens only after complete validation. Rejected actions leave state
    /// and revision unchanged. No user-supplied IDs are used to index before validation.
    pub fn apply(&mut self, actor: Player, action: Action) -> Result<(), Error> {
        self.apply_primitive(actor, action, None, &mut |_, _| {})
    }

    fn apply_primitive(
        &mut self,
        actor: Player,
        action: Action,
        taps: Option<&funding::TapTrace<'_>>,
        before: &mut dyn FnMut(&Game, &Action),
    ) -> Result<(), Error> {
        let checkpoint = self.state.clone();
        let revision = self.revision;
        let result = transaction::capture(|| {
            self.try_primitive(actor, action, taps, before, &checkpoint, revision)
        });
        if !matches!(result, Ok(Ok(()))) {
            // Restore before classifying an unwind, even if it belongs to the caller.
            self.state = checkpoint;
            self.settled_handoff = None;
            self.revision = revision;
        }
        result.map_err(transaction::recover)?
    }

    fn try_primitive(
        &mut self,
        actor: Player,
        action: Action,
        taps: Option<&funding::TapTrace<'_>>,
        before: &mut dyn FnMut(&Game, &Action),
        checkpoint: &State,
        revision: u64,
    ) -> Result<(), Error> {
        // Conceding is always the caller's own choice, even while controlled.
        if action != Action::Concede && self.state.outcome.is_none() && self.actor() != Some(actor)
        {
            return Err(Error::WrongActor);
        }
        let actor = if action == Action::Concede {
            actor
        } else {
            self.semantic_actor().unwrap_or(actor)
        };
        let defer_mana = self.state.mana_lots.is_some();
        // A live static replacement can request a choice during an action even
        // before any zone-rule state exists (including during the SBA pass).
        let zone_action = action.clone();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if matches!(self.state.pending, Pending::ManaLotSpend { .. }) {
                self.apply_mana_lot_choice(actor, action, before)?;
            } else {
                self.apply_transaction_with_taps(actor, action, taps, before)?;
            }
            self.remember_opposing_face_down_creatures();
            // Suspended programs defer SBAs, but every committed observation must
            // still have representable derived values. Ordinary resolutions have
            // already checked battlefield stats in the SBA pass.
            if (self.state.resolving.is_some()
                || self.miracle_choice_pending()
                || self.plot_payment().is_some()
                || self.face_up_payment().is_some()
                || self.state.room_unlock_payment().is_some()
                || self.state.combat_payment.is_some()
                || self.state.attack_enlist.is_some()
                || self.state.attack_exert.is_some()
                || self.state.announcing.is_some()
                || self.state.entry_batch.is_some())
                && (!self.state.objects.ptr_eq(&checkpoint.objects)
                    || !live_counters::same_storage(
                        &self.state.named_counters,
                        &checkpoint.named_counters,
                    )
                    || self.state.active != checkpoint.active
                    || self.state.attackers != checkpoint.attackers
                    || self.state.static_sources != checkpoint.static_sources
                    || self
                        .state
                        .players
                        .iter()
                        .zip(&checkpoint.players)
                        .any(|(now, old)| {
                            now.life != old.life
                                || (now.life_gained_this_turn > 0)
                                    != (old.life_gained_this_turn > 0)
                        }))
            {
                ability_evaluation::during_visit(self, || {
                    let query = self.characteristic_query().with_stat_provider_index();
                    for (id, _) in self.state.objects.battlefield() {
                        let _ = query.stats(id as CardId);
                    }
                });
            }
            if self.prove_mandatory_exile_loop() || self.prove_mandatory_damage_loop() {
                self.state.outcome = Some(Outcome::Draw);
                self.state.pending = Pending::Terminal;
            }
            self.record_payment_transition(checkpoint);
            Ok(())
        }));
        match result {
            Ok(Ok(())) => {
                if defer_mana {
                    self.defer_mana_allocation(actor, zone_action, checkpoint, revision);
                }
                Ok(())
            }
            Ok(Err(error)) => Err(error),
            Err(payload) => match payload.downcast::<zone_replacements::Request>() {
                Ok(request) => {
                    if self
                        .state
                        .mana_lots
                        .as_ref()
                        .is_some_and(|r| r.trace.is_some())
                    {
                        self.defer_mana_allocation(
                            actor,
                            zone_action.clone(),
                            checkpoint,
                            revision,
                        );
                        if matches!(self.state.pending, Pending::ManaLotSpend { .. }) {
                            return Ok(());
                        }
                    }
                    self.suspend_zone_replacement(
                        *request,
                        checkpoint.clone(),
                        actor,
                        zone_action,
                        revision,
                    )
                }
                Err(payload) => std::panic::resume_unwind(payload),
            },
        }
    }
    fn apply_transaction(&mut self, actor: Player, action: Action) -> Result<(), Error> {
        self.apply_transaction_with_taps(actor, action, None, &mut |_, _| {})
    }

    fn apply_transaction_with_taps(
        &mut self,
        actor: Player,
        action: Action,
        taps: Option<&funding::TapTrace<'_>>,
        before: &mut dyn FnMut(&Game, &Action),
    ) -> Result<(), Error> {
        let mut handoff = self.settled_handoff.take().filter(|_| {
            action == Action::Pass
                && self.state.pending == Pending::Priority
                && self.state.passes == 0
                && !legality_work::metered()
                && !auto_tap::limits::active()
        });
        if self.state.outcome.is_some() {
            return Err(Error::GameOver);
        }
        if action == Action::Concede {
            before(self, &action);
            let mut lost = [false; 2];
            lost[actor.index()] = true;
            self.chosen_player_loss_triggers(lost);
            self.commit_game_losses(lost);
        } else {
            if self.semantic_actor() != Some(actor) {
                return Err(Error::WrongActor);
            }
            let legal = self
                .check_work(|| {
                    if let Some(taps) = taps {
                        taps.validates(self, &action)
                    } else if let Action::PayCosts { payment } = &action {
                        self.state.announcing.is_some()
                            && !matches!(
                                self.state.pending,
                                Pending::AttackPayment { .. } | Pending::BlockPayment { .. }
                            )
                            && self
                                .mana_payment_domain()
                                .is_some_and(|d| d.contains(*payment))
                    } else if let Action::PayAttackCost { payment }
                    | Action::PayBlockCost { payment } = &action
                    {
                        self.state.combat_payment.as_ref().is_some_and(|context| {
                            self.state.pending == context.pending()
                                && action == context.payment_action(*payment)
                                && self
                                    .mana_payment_domain()
                                    .is_some_and(|d| d.contains(*payment))
                        })
                    } else if let Action::ChooseCounterRemoval { counters } = &action {
                        self.counter_removal_domain()
                            .is_some_and(|domain| domain.contains(counters))
                    } else if let Action::ChoosePlayerCounterRemoval { counters } = &action {
                        self.player_counter_removal_domain()
                            .is_some_and(|domain| domain.contains(counters))
                    } else if let Action::ChooseSourceCounterAmount { amount } = &action {
                        self.source_counter_amount_legal(*amount)
                    } else if let Action::ChoosePlayerCounterAmount { amount } = &action {
                        self.player_counter_choice()
                            .is_some_and(|domain| *amount <= domain.maximum)
                    } else if let Action::AllocateTargetAmount { amount } = &action {
                        self.target_amount_choice()
                            .is_some_and(|d| *amount >= d.minimum && *amount <= d.maximum)
                    } else if let Action::ChooseX { value } = &action {
                        self.x_choice()
                            .is_some_and(|domain| domain.contains(*value))
                    } else if let Action::ChooseMana { production } = &action
                        && matches!(
                            self.state.pending,
                            Pending::EffectMana {
                                production: ManaProduction::Split(_),
                                ..
                            }
                        )
                    {
                        self.mana_split_production_legal(*production)
                    } else if let Action::AssignDamage { target, amount } = &action {
                        self.damage_assignment_range().is_some_and(|range| {
                            *target == range.target
                                && *amount >= range.minimum
                                && *amount <= range.maximum
                        })
                    } else {
                        self.visit_requested_actions(Some(&action), |a| a == action)
                    }
                })
                .unwrap_or(false);
            if !legal {
                return Err(Error::IllegalAction);
            }
            // A replay frame owns the entire pre-action menu. Only collect
            // it after the proposal passed validation and before mutation.
            before(self, &action);
            self.prepare_cast_rollback(actor, &action);
            self.capture_cast_mana_action(actor, &action);
            self.clear_zone_reveals();
            self.prepare_symbol_allocations(actor, &action);
            self.prepare_library_visibility(&action);
            let finishing_blocks = matches!(action, Action::FinishBlockers);
            self.apply_legal(actor, action)?;
            // Resolution is atomic with respect to SBAs and priority, even when
            // a program is suspended for an optional effect or discard choice.
            loop {
                auto_tap::limits::charge();
                if self.state.outcome.is_some() {
                    self.state.pending = Pending::Terminal;
                    break;
                }
                if self.miracle_choice_pending() {
                    break;
                }
                if self.advance_replacements(true) {
                    break;
                }
                if self.state.transform_choices.is_some() && self.advance_transform_choices() {
                    break;
                }
                if self.advance_entries() {
                    break;
                }
                if self.advance_tap_production_replacement() || self.advance_mana_tap_bonus() {
                    break;
                }
                // A return cost can restore a permanent with as-entry
                // choices. Only the settled board sees the attack event.
                if let Pending::AttackPayment { player } = self.state.pending
                    && self.state.combat_payment.as_ref().is_some_and(|payment| {
                        payment.generic == 0 && payment.return_enchantments == 0
                    })
                {
                    if self.state.entry_batch.is_some()
                        || self.state.transform_choices.is_some()
                        || self.state.replacements.is_some()
                    {
                        continue;
                    }
                    // An as-entry choice can invalidate a reserved contributor.
                    // Keep the declaration reversible if a cost is now impossible.
                    if !self.enlist_payable_in(self, player)
                        || !self.attack_exertions_payable_in(self)
                    {
                        break;
                    }
                    self.finish_combat_payment(player);
                }
                // A cost can return a permanent whose trigger needs targets. Settle
                // the payment before priority can reuse the announcement slot.
                self.finish_cast_mana_action();
                // The chooser cannot learn whether the defender has a private
                // mana source. Always hand over the proposal, even if the
                // defender can only decline. Later mana actions settle normally.
                if finishing_blocks
                    && matches!(self.state.pending, Pending::BlockPayment { player } if player != actor)
                {
                    break;
                }
                if self.settle_cast_rollback() {
                    break;
                }
                if self.state.resolving.is_none()
                    && self.state.replacements.is_none()
                    && self.state.announcing.is_none()
                    && self.plot_payment().is_none()
                    && self.face_up_payment().is_none()
                    && self.state.room_unlock_payment().is_none()
                    && !self.companion_payment_pending()
                    && self.state.combat_payment.is_none()
                    && self.state.attack_enlist.is_none()
                    && self.state.attack_exert.is_none()
                    // The successive mana choices still reverse one casting proposal.
                    // No player would receive priority between retained payments.
                    && !matches!(self.state.pending, Pending::ManaRollback { .. })
                {
                    self.check_priority_boundary(handoff.take().as_deref());
                    if self.state.entry_batch.is_some()
                        || self.state.transform_choices.is_some()
                        || self.state.replacements.is_some()
                    {
                        continue;
                    }
                    if self.continue_ending_turn() {
                        break;
                    }
                    self.prepare_triggers();
                    // An automatic announcement can target a permanent with
                    // ward. Put the next batch on the stack after the whole
                    // current batch, before either player receives priority.
                    if self.state.pending == Pending::Priority
                        && !self.state.pending_triggers.is_empty()
                        && self.state.outcome.is_none()
                    {
                        continue;
                    }
                }
                break;
            }
        }
        if self.state.outcome.is_some() {
            self.state.cast_rollback = None;
            self.state.emerge_caster = None;
        }
        self.finish_library_visibility();
        self.refresh_copy_grant_availability();
        self.state.borrowed_slots = borrowed_activations::refreshed_slots(self);
        self.prune_modal_history();
        self.revision = self.revision.checked_add(1).capacity("revision exhausted");
        Ok(())
    }

    pub fn apply_index(&mut self, actor: Player, revision: u64, index: usize) -> Result<(), Error> {
        self.apply(actor, self.indexed_action(actor, revision, index)?)
    }

    fn indexed_action(&self, actor: Player, revision: u64, index: usize) -> Result<Action, Error> {
        if revision != self.revision {
            return Err(Error::StaleRevision);
        }
        if self.actor() != Some(actor) {
            return Err(Error::WrongActor);
        }
        let mut found = None;
        transaction::attempt(|| {
            self.check_work(|| {
                self.visit_actions_at(None, index, &mut false, |a| {
                    found = Some(a);
                    true
                });
            })
        })?
        .ok_or(Error::IllegalAction)?;
        found.ok_or(Error::IllegalAction)
    }

    // Direct permissions and alternative costs must narrow to the same
    // physical grant. This is only a filter. The ordinary visitor checks
    // the full action, including the incarnation, face and type.
    fn priority_origin(action: Option<&Action>) -> Option<PaidCastOrigin> {
        Some(match *action? {
            Action::PlayGraveyardPermanent {
                permission,
                permanent_type,
                ..
            }
            | Action::AnnounceGraveyardBack {
                permission,
                permanent_type,
                ..
            }
            | Action::AnnounceGraveyardRoom {
                permission,
                permanent_type,
                ..
            }
            | Action::AnnounceDisguiseGraveyard {
                permission,
                permanent_type,
                ..
            }
            | Action::AnnounceMorphGraveyard {
                permission,
                permanent_type,
                ..
            }
            | Action::AnnounceSneak {
                permission: Some(SneakPermission::GraveyardType(permission, permanent_type)),
                ..
            } => PaidCastOrigin::GraveyardType {
                permission,
                permanent_type,
            },
            Action::PlayPermittedLandBack {
                permission: LandPlayPermission::GraveyardType { source },
                ..
            } => PaidCastOrigin::GraveyardType {
                permission: source,
                permanent_type: PermanentType::Land,
            },
            Action::AnnounceSourceGraveyard {
                source,
                play_kind: kind,
                ..
            }
            | Action::AnnounceSourceGraveyardDisguise {
                source,
                play_kind: kind,
                ..
            }
            | Action::AnnounceSourceGraveyardMorph {
                source,
                play_kind: kind,
                ..
            }
            | Action::PlaySourceGraveyardLand {
                source,
                play_kind: kind,
                ..
            }
            | Action::PlayPermittedLandBack {
                permission: LandPlayPermission::GraveyardSource { source, kind },
                ..
            }
            | Action::AnnounceSneak {
                permission: Some(SneakPermission::Source { source, kind }),
                ..
            } => PaidCastOrigin::SourcePlay {
                source,
                kind,
                outside: false,
            },
            Action::AnnounceLibraryTop { permission, .. } => {
                PaidCastOrigin::LibraryTop { permission }
            }
            Action::AnnounceGraveyardFace { origin, .. }
            | Action::AnnounceFreeWithOrigin { origin, .. }
            | Action::AnnounceBlitzWithOrigin { origin, .. }
            | Action::AnnounceDash { origin, .. }
            | Action::AnnounceCleave { origin, .. }
            | Action::AnnounceOverload { origin, .. }
            | Action::AnnounceMutate { origin, .. }
            | Action::AnnounceWebSlinging { origin, .. }
            | Action::AnnounceCounterLimitedZeroCast { origin, .. }
            | Action::AnnounceCastWithManaAlternative { origin, .. }
            | Action::AnnounceCastWithEvidenceAlternative { origin, .. }
            | Action::AnnouncePrintedManaAndGraveyardExile { origin, .. }
            | Action::AnnounceEmerge { origin, .. }
            | Action::AnnouncePrintedManaAlternative { origin, .. }
            | Action::AnnounceCastWithTreasureAlternative { origin, .. } => origin,
            _ => PaidCastOrigin::Ordinary,
        })
    }

    // Each permission sees the same ordered set of candidates. Check object
    // bounds before dereferencing a raw CardId supplied by a client.
    pub(super) fn priority_graveyard_cards(
        &self,
        actor: Player,
        proposed: Option<&Action>,
    ) -> Vec<CardId> {
        let eligible = |object: &Object| {
            object.zone == Zone::Graveyard && object.owner == actor && object.is_card()
        };
        if let Some(action) = proposed {
            return Self::priority_card(action)
                .filter(|&id| self.state.objects.get(id as usize).is_some_and(eligible))
                .into_iter()
                .collect();
        }
        self.state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(i, o)| eligible(o).then_some(i as CardId))
            .collect()
    }

    /// For a raw priority action, inspect only the object named by the
    /// proposal. An attached ability is enumerated from its grantor.
    fn priority_card(proposal: &Action) -> Option<CardId> {
        Some(match *proposal {
            Action::AnnounceCounterGraveyard { card }
            | Action::AnnounceGraveyardAdditionalCosts { card }
            | Action::AnnounceGraveyardFinality { card, .. }
            | Action::AnnounceSourceGraveyard { card, .. }
            | Action::AnnounceSourceGraveyardDisguise { card, .. }
            | Action::AnnounceSourceGraveyardMorph { card, .. }
            | Action::PlaySourceGraveyardLand { card, .. }
            | Action::AnnounceLinkedFree { card, .. }
            | Action::AnnounceLinkedExileCounterCost { card, .. }
            | Action::PlayLand { card, .. }
            | Action::PlayLandBack { card }
            | Action::TapMana { card, .. }
            | Action::TapGrantedMana { card, .. }
            | Action::AnnounceGrantedMana { card, .. }
            | Action::AnnounceCast { card, .. }
            | Action::PlayGraveyardPermanent { card, .. }
            | Action::AnnounceGraveyardBack { card, .. }
            | Action::AnnounceGraveyardRoom { card, .. }
            | Action::AnnounceFree { card, .. }
            | Action::AnnounceFreeCounterGraveyard { card, .. }
            | Action::AnnounceFreeGraveyardAdditionalCosts { card, .. }
            | Action::AnnounceFreeGraveyardPermanent { card, .. }
            | Action::AnnounceExileFree { card, .. }
            | Action::AnnounceExileFreeWithBottomReplacement { card, .. }
            | Action::AnnounceFreeFromPermission { card, .. }
            | Action::AnnounceGrantedFlashback { card, .. }
            | Action::AnnounceGrantedZeroFlashback { card, .. }
            | Action::AnnounceFaceFlashback { card, .. }
            | Action::AnnounceGrantedFixedFlashback { card, .. }
            | Action::AnnounceExile { card, .. }
            | Action::AnnounceExileLife { card, .. }
            | Action::AnnounceLibraryLife { card, .. }
            | Action::AnnounceAirbend { card, .. }
            | Action::AnnounceFlashSurcharge { card }
            | Action::AnnounceGraveyardFlashSurcharge { card }
            | Action::AnnounceWarp { card }
            | Action::AnnounceGrantedWarp { card, .. }
            | Action::AnnounceDisguise { card }
            | Action::AnnounceMorph { card }
            | Action::AnnounceDisguiseGraveyard { card, .. }
            | Action::AnnounceMorphGraveyard { card, .. }
            | Action::AnnounceSneak { card, .. }
            | Action::AnnounceAdventure { card }
            | Action::AnnounceCleave { card, .. }
            | Action::AnnounceOverload { card, .. }
            | Action::AnnounceMutate { card, .. }
            | Action::AnnounceWebSlinging { card, .. }
            | Action::AnnounceBeamMeUp { card, .. }
            | Action::AnnounceOmen { card }
            | Action::AnnounceRoom { card, .. }
            | Action::AnnounceSplit { card, .. }
            | Action::AnnounceBack { card }
            | Action::AnnouncePrototype { card, .. }
            | Action::AnnouncePlot { card }
            | Action::AnnouncePlotted { card }
            | Action::AnnouncePlottedFace { card, .. }
            | Action::AnnounceFlashback { card, .. }
            | Action::AnnounceHarmonize { card }
            | Action::AnnounceGrantedHarmonize { card, .. }
            | Action::AnnounceMayhem { card }
            | Action::AnnounceGrantedMayhem { card, .. }
            | Action::AnnounceGraveyardBorrowedAbility { card, .. }
            | Action::AnnounceGraveyardBorrowedMana { card, .. }
            | Action::ActivateGraveyardBorrowedMana { card, .. }
            | Action::AnnounceBorrowedAbility { card, .. }
            | Action::AnnounceBorrowedMana { card, .. }
            | Action::ActivateBorrowedMana { card, .. }
            | Action::AnnounceActivate { card, .. }
            | Action::AnnounceMana { card, .. }
            | Action::Cast { card, .. }
            | Action::BeginCast { card, .. }
            | Action::Activate { card, .. }
            | Action::ActivateMana { card, .. }
            | Action::BeginActivate { card, .. } => card,
            Action::AnnounceGraveyardFace { object, .. }
            | Action::AnnounceGraveyardPaid { object, .. }
            | Action::PlayGrantedGraveyardLand { object, .. }
            | Action::AnnounceJumpStart { object, .. }
            | Action::AnnounceEscape { object, .. }
            | Action::AnnounceGraveyardWithLife { object, .. }
            | Action::AnnounceSelfGraveyardWithCounter { object, .. }
            | Action::AnnounceLinkedPaid { object, .. }
            | Action::AnnounceExileAllowance { object, .. }
            | Action::AnnounceExileAllowanceBlitz { object, .. }
            | Action::AnnounceExileAllowanceAlternative { object, .. }
            | Action::PlayPermittedLandBack { object, .. }
            | Action::PlayExileAllowanceLand { object, .. }
            | Action::PlayCollectedExileLand { object, .. }
            | Action::PlayLinkedFreeLand { object, .. }
            | Action::PlayLinkedPaidLand { object, .. }
            | Action::AnnounceLinkedWaterbend { object, .. }
            | Action::AnnounceTaxedExile { object, .. }
            | Action::PlayTaxedExileLand { object }
            | Action::AnnounceExileForZero { object, .. }
            | Action::AnnounceFreeWithOrigin { object, .. }
            | Action::AnnounceCounterLimitedZeroCast { object, .. }
            | Action::AnnounceCastWithManaAlternative { object, .. }
            | Action::AnnouncePrintedManaAndGraveyardExile { object, .. }
            | Action::AnnounceEmerge { object, .. }
            | Action::AnnouncePrintedManaAlternative { object, .. }
            | Action::AnnounceCastWithTreasureAlternative { object, .. }
            | Action::AnnounceCastWithEvidenceAlternative { object, .. }
            | Action::AnnounceLibraryTop { object, .. }
            | Action::AnnounceBlitz { object }
            | Action::AnnounceBlitzWithOrigin { object, .. }
            | Action::AnnounceDash { object, .. }
            | Action::AnnounceLinkedAlternative { object, .. }
            | Action::BeginRoomUnlock { object, .. }
            | Action::AnnounceForetell { object }
            | Action::AnnounceSuspend { object }
            | Action::AnnounceDisturb { object, .. }
            | Action::AnnounceForetold { object, .. }
            | Action::AnnounceLibraryTopPlot { object, .. }
            | Action::BeginFaceUp { object, .. }
            | Action::BeginFaceUpX { object, .. }
            | Action::BeginMorphFaceUp { object, .. }
            | Action::TurnFaceUpRevealing { object, .. } => object.card,
            Action::AnnounceSourceGrant { source, .. }
            | Action::AnnounceExiledCopyGrant { source }
            | Action::AnnouncePlaneswalkerGrant { source, .. }
            | Action::AnnounceArtifactFood { source, .. }
            | Action::AnnounceGraveyardGrant { source, .. }
            | Action::AnnounceCreatureGrant { source, .. }
            | Action::AnnounceLandGrant { source, .. }
            | Action::AnnounceSubtypeGrant { source, .. }
            | Action::AnnounceRetainedCopyAbility { source }
            | Action::AnnounceEmbalm { source, .. }
            | Action::AnnounceSelfGrantedAbility { source, .. }
            | Action::AnnounceManaWithSacrifice { source, .. }
            | Action::AnnounceSelfGrantedMana { source, .. }
            | Action::AttemptHiddenLinkedPlay { source, .. }
            | Action::AttemptHiddenLinkedDisguise { source, .. }
            | Action::AttemptHiddenLinkedMorph { source, .. }
            | Action::AnnounceGrantedManaTemplate { source, .. }
            | Action::AnnounceInheritedAbility { source, .. }
            | Action::AnnounceInheritedMana { source, .. }
            | Action::ActivateInheritedMana { source, .. } => source.card,
            Action::AnnounceAttachedAbility { grantor, .. }
            | Action::AnnounceReturnedAuraAbility { grantor } => grantor.card,
            _ => return None,
        })
    }
    fn visit_actions(&self, emit: impl FnMut(Action) -> bool) -> bool {
        self.visit_requested_actions(None, emit)
    }

    // A raw request constrains the same generator before expensive checks.
    // Listing and indexed lookup retain their original order and early exit.
    fn visit_requested_actions(
        &self,
        proposed: Option<&Action>,
        emit: impl FnMut(Action) -> bool,
    ) -> bool {
        self.visit_actions_at(proposed, 0, &mut false, emit)
    }
    fn visit_actions_at(
        &self,
        proposed: Option<&Action>,
        index: usize,
        partial: &mut bool,
        mut emit: impl FnMut(Action) -> bool,
    ) -> bool {
        let skip = std::cell::Cell::new(index);
        let mut pool = None;
        let _emerge = emerge::ActionScope::enter(proposed);
        ability_evaluation::during_visit(self, || {
            // Entry choices use the current, concrete batch. Never play out
            // other choices to determine the outcome of a pending declaration.
            self.visit_unfiltered_actions(&skip, proposed, partial, &mut |action| {
                // Charge the same prefix for listing and indexed lookup.
                // A whole combat or conspire row is skippable by index.
                // Raw validation never gets credit for output.
                if proposed.is_some()
                    || !matches!(
                        action,
                        Action::Attack { .. }
                            | Action::AttackBattle { .. }
                            | Action::AttackPlaneswalker { .. }
                            | Action::Block { .. }
                            | Action::PayConspire { .. }
                    )
                {
                    legality_work::charge(1);
                }
                if self.state.mana_lots.is_some()
                    && (proposed.is_some_and(|a| *a != action)
                        || !self.mana_action_payable(&action, &mut pool))
                {
                    return false;
                }
                if skip.get() != 0 {
                    skip.set(skip.get() - 1);
                    return false;
                }
                emit(action)
            })
        })
    }

    fn visit_unfiltered_actions(
        &self,
        skip: &std::cell::Cell<usize>,
        proposed: Option<&Action>,
        partial: &mut bool,
        mut emit: &mut dyn FnMut(Action) -> bool,
    ) -> bool {
        let s = &self.state;
        let Some(actor) = self.semantic_actor() else {
            return false;
        };
        if emit(Action::Concede) {
            return true;
        }
        // A proposed X may be inside a payable interval without appearing in
        // its abbreviated menu. Check only that value, as in raw application.
        if let Some(&Action::ChooseX { value }) = proposed {
            return self.x_choice().is_some_and(|domain| domain.contains(value))
                && emit(Action::ChooseX { value });
        }
        match s.pending {
            Pending::OutsideEntryReplacement { .. } => {
                if self.visit_outside_entry_replacements(&mut emit) {
                    return true;
                }
            }
            Pending::LegendarySplitSearch { .. } => {
                return self.visit_legendary_split_search(&mut emit);
            }
            Pending::OutsideGameChoice { .. } => {
                if self.visit_outside_choices(&mut emit) {
                    return true;
                }
            }
            Pending::OutsideSourcePlay { .. } => {
                let cast_alternatives = self.source_cast_alternatives(actor);
                return self.visit_selected_outside_source_play(&cast_alternatives, &mut emit);
            }
            Pending::EntryBatchCopy { .. } => {
                return self
                    .entry_batch_copy_options()
                    .iter()
                    .any(|row| emit(Action::ChooseEntryBatchCopy { object: row.object }));
            }
            Pending::TargetCounterRemoval { player } => {
                let choice = s
                    .active_resolution()
                    .target_counter_removal
                    .as_ref()
                    .or_rollback("target counter removal");
                let choice = match choice.as_ref() {
                    TargetCounterRemoval::Permanent(choice) => choice,
                    TargetCounterRemoval::Player(choice) => {
                        return self.visit_player_counter_removal(choice, emit);
                    }
                    TargetCounterRemoval::Distributed(choice) => {
                        return self
                            .visit_distributed_counter_removal(player, choice, proposed, emit);
                    }
                };
                if choice.selected.total() >= u128::from(choice.minimum)
                    && emit(Action::FinishTargetCounterRemoval)
                {
                    return true;
                }
                if choice.maximum.is_none() {
                    return self
                        .counter_removal_domain()
                        .or_rollback("counter removal domain")
                        .representatives(&mut |counters| {
                            emit(Action::ChooseCounterRemoval { counters })
                        });
                }
                if choice.selected.total() < u128::from(choice.maximum.or_rollback("maximum")) {
                    for counter in CounterKind::ALL {
                        if choice.selected.get(counter)
                            < self.counter_count(choice.target.card, counter)
                            && emit(Action::SelectTargetCounter { counter })
                        {
                            return true;
                        }
                    }
                }
            }
            Pending::CreatureTypeChoice { .. } => {
                return self.visit_creature_type_tokens(&mut emit);
            }
            Pending::CastCreatureTypeChoice { .. } => {
                return self.visit_cast_creature_type_choices(proposed, &mut emit);
            }
            Pending::HandLibrarySearch { .. } => {
                return self.visit_hand_library_search(proposed, &mut emit);
            }
            Pending::LibraryGraveyardSearch { .. } => {
                return self.visit_zone_search(proposed, &mut emit);
            }
            Pending::MutationPlacement { .. } => {
                return emit(Action::ChooseMutationPlacement { on_top: true })
                    || emit(Action::ChooseMutationPlacement { on_top: false });
            }
            Pending::ZoneReplacement { .. }
            | Pending::GameLossReplacement { .. }
            | Pending::LifeLossReplacement { .. }
            | Pending::LifeGainReplacement { .. }
            | Pending::ManaExpiryReplacement { .. }
            | Pending::MeldOrdering { .. }
            | Pending::MergeOrdering { .. } => {
                if self.ordered_event_choice_actions(&mut emit) {
                    return true;
                }
            }
            Pending::ManaProductionReplacement { .. } => {
                return self.visit_tap_production_replacements(&mut emit);
            }
            Pending::ManaLotSpend { .. } => {
                if let Some(range) = self.mana_lot_spend_range() {
                    if let Some(values) = &range.values {
                        for &amount in values.iter().take(64) {
                            if emit(Action::ChooseManaLotSpend { amount }) {
                                return true;
                            }
                        }
                    } else if range.maximum - range.minimum <= 64 {
                        for amount in range.minimum..=range.maximum {
                            if emit(Action::ChooseManaLotSpend { amount }) {
                                return true;
                            }
                        }
                    } else {
                        for amount in [
                            range.minimum,
                            range.minimum + (range.maximum - range.minimum) / 2,
                            range.maximum,
                        ] {
                            if emit(Action::ChooseManaLotSpend { amount }) {
                                return true;
                            }
                        }
                    }
                }
            }
            Pending::Replacement { .. } => {
                if self.visit_replacement_actions(proposed, &mut emit) {
                    return true;
                }
            }
            Pending::CreatedToken { .. } => {
                if self.visit_created_token_actions(&mut emit) {
                    return true;
                }
            }
            Pending::CopiedSagaLore { .. } => {
                let choice = self
                    .copied_saga_lore_choice()
                    .or_rollback("copied saga lore choice");
                if let Some(a) = proposed {
                    return matches!(*a, Action::ChooseCopiedSagaLore { object, amount }
                        if object == choice.object && amount <= choice.maximum)
                        && emit(a.clone());
                }
                for amount in 0..=choice.maximum {
                    if emit(Action::ChooseCopiedSagaLore {
                        object: choice.object,
                        amount,
                    }) {
                        return true;
                    }
                }
            }
            Pending::Dungeon { choices, .. } => {
                for &dungeon in choices {
                    if emit(Action::ChooseDungeon { dungeon }) {
                        return true;
                    }
                }
            }
            Pending::DungeonRoom { player } => {
                for &room in self.dungeon_exits(player) {
                    if emit(Action::ChooseDungeonRoom { room }) {
                        return true;
                    }
                }
            }
            Pending::Endure { .. } => {
                if emit(Action::ChooseEndure { put_counters: true })
                    || emit(Action::ChooseEndure {
                        put_counters: false,
                    })
                {
                    return true;
                }
            }
            Pending::Harmonize { .. } => {
                if self.visit_harmonize_actions(&mut emit) {
                    return true;
                }
            }
            Pending::Convoke { .. }
            | Pending::Improvise { .. }
            | Pending::Delve { .. }
            | Pending::Waterbend { .. }
            | Pending::CreatureTapPayment { .. } => {
                if self.visit_convoke_actions(proposed, &mut emit) {
                    return true;
                }
            }
            Pending::Mobilize { .. } => {
                if self.visit_mobilize_actions(&mut emit) {
                    return true;
                }
            }
            Pending::Crew { .. } => {
                if self.visit_crew_actions(proposed, emit) {
                    return true;
                }
            }
            Pending::BlightIntent { .. } => {
                for pay in [false, true] {
                    if proposed
                        .is_none_or(|a| matches!(a, Action::ChooseBlight{pay:want} if *want==pay))
                        && self.blight_intent_fundable(pay)
                        && emit(Action::ChooseBlight { pay })
                    {
                        return true;
                    }
                }
            }
            Pending::BlightPayment { .. } => {
                return self.visit_blight_payments(proposed, &mut emit);
            }
            Pending::SneakReturnCost { .. } => {
                return self.visit_sneak_return_cost(proposed, &mut emit);
            }
            Pending::WebSlingingReturnCost { .. } => {
                return self.visit_web_slinging_return_cost(proposed, &mut emit);
            }
            Pending::BeamMeUpReturnCost { .. } => {
                return self.visit_beam_me_up_return_cost(proposed, &mut emit);
            }
            Pending::TeamworkIntent { .. } => {
                let a = s.active_announcement();
                for pay in [false, true] {
                    if self.teamwork_intent_fundable(a, pay) && emit(Action::ChooseTeamwork { pay })
                    {
                        return true;
                    }
                }
            }
            Pending::TeamworkPayment { .. } => {
                return self.visit_teamwork_payments(proposed, &mut emit);
            }
            Pending::Saddle { .. } => {
                if self.visit_saddle_actions(proposed, emit) {
                    return true;
                }
            }
            Pending::DamageSource { .. } => {
                for &source in self.damage_source_choices() {
                    if emit(Action::ChooseDamageSource { source }) {
                        return true;
                    }
                }
                for &id in self.damage_stack_source_choices() {
                    if emit(Action::ChooseStackDamageSource { id }) {
                        return true;
                    }
                }
            }
            Pending::LinkedExile { .. } => {
                let Some(source) = s
                    .resolving
                    .as_ref()
                    .and_then(|r| r.item.source)
                    .map(|s| s.object)
                else {
                    return false;
                };
                for object in self.resolution_linked_exile_candidates(source) {
                    if emit(Action::ChooseLinkedExile { object }) {
                        return true;
                    }
                }
                if self.may_decline_linked_exile_copy()
                    && emit(Action::ChooseOptional { accept: false })
                {
                    return true;
                }
            }
            Pending::ManaValueParity { .. } => {
                for parity in [ManaValueParity::Odd, ManaValueParity::Even] {
                    if emit(Action::ChooseManaValueParity { parity }) {
                        return true;
                    }
                }
            }
            Pending::TargetLibrary { .. } => {
                let choice = s
                    .active_resolution()
                    .target_library
                    .as_ref()
                    .or_rollback("target library");
                if choice.visit_destinations(emit) {
                    return true;
                }
            }
            Pending::EvidenceIntent { .. } => {
                for collect in [false, true] {
                    if self.evidence_intent_fundable(collect)
                        && emit(Action::ChooseCollectEvidence { collect })
                    {
                        return true;
                    }
                }
            }
            Pending::Evidence { .. } => {
                if self.visit_evidence_actions(proposed, &mut emit) {
                    return true;
                }
            }
            Pending::ForageMethod { .. } | Pending::Forage { .. } => {
                if self.visit_forage_actions(proposed, &mut emit) {
                    return true;
                }
            }
            Pending::RevealedLibraryLifeChoice { player } => {
                return self.visit_revealed_library_life_cards(player, &mut *emit);
            }
            Pending::ResolutionLife { .. } => {
                if emit(Action::DeclineResolutionLife)
                    || self.can_pay_resolution_life() && emit(Action::PayResolutionLife)
                {
                    return true;
                }
            }
            Pending::ResolutionMana { .. } => {
                if self.visit_resolution_payment(proposed, &mut emit) {
                    return true;
                }
            }
            Pending::EntryTimestamp { .. } => {
                for object in self.entry_timestamp_candidates() {
                    if emit(Action::ChooseEntryTimestamp { object }) {
                        return true;
                    }
                }
            }
            Pending::EntryReplacementEntrant { .. } => {
                let batch = self.state.entry_batch.as_ref().or_rollback("entry batch");
                for &index in self.entry_replacement_entrant_indices() {
                    let object = batch.moves[index].before.reference;
                    if emit(Action::ChooseEntryReplacementEntrant { object }) {
                        return true;
                    }
                }
            }
            Pending::EntryReplacement { .. } => {
                if let Some((_, order)) = self.current_entry_replacement_order() {
                    if order.effects.iter().any(|effect| {
                        emit(Action::ChooseEntryReplacement {
                            source: effect.source,
                            intrinsic: effect.intrinsic,
                        })
                    }) {
                        return true;
                    }
                } else {
                    for effect in self.entry_tap_candidates() {
                        if emit(Action::ChooseEntryReplacement {
                            source: effect.source,
                            intrinsic: effect.intrinsic,
                        }) {
                            return true;
                        }
                    }
                }
            }
            Pending::LinkedChoice { .. } => {
                if self.visit_linked_choices(proposed, &mut emit) {
                    return true;
                }
            }
            Pending::EntryTributeOrder { .. } => {
                for tribute_first in [true, false] {
                    if emit(Action::ChooseEntryTributeOrder { tribute_first }) {
                        return true;
                    }
                }
            }
            Pending::EntryTribute { .. } => {
                for pay in [true, false] {
                    if emit(Action::ChooseEntryTribute { pay }) {
                        return true;
                    }
                }
            }
            Pending::EntryUnleash { .. } => {
                for counter in [true, false] {
                    if emit(Action::ChooseEntryUnleash { counter }) {
                        return true;
                    }
                }
            }
            Pending::EntryRiot { .. } => {
                for counter in [true, false] {
                    if emit(Action::ChooseEntryRiot { counter }) {
                        return true;
                    }
                }
            }
            Pending::ProcessExile {
                player,
                ref selection,
            } => {
                return self.visit_processor_choices(player, selection, &mut emit);
            }
            Pending::EntryDevour { .. } => {
                if emit(Action::FinishEntryDevour) {
                    return true;
                }
                for object in self.entry_devour_candidates() {
                    if emit(Action::ChooseEntryDevour { object }) {
                        return true;
                    }
                }
            }
            Pending::EntryExile { .. } => {
                if self.can_finish_entry_exile() && emit(Action::FinishEntryExile) {
                    return true;
                }
                for object in self.entry_exile_candidates() {
                    if emit(Action::ChooseEntryExile { object }) {
                        return true;
                    }
                }
            }
            Pending::EntryCopy { .. } => {
                let (index, external) = self.entry_copy_offer().or_rollback("entry copy offer");
                let movement = &self
                    .state
                    .entry_batch
                    .as_ref()
                    .or_rollback("entry batch")
                    .moves[index];
                if proposed.is_none_or(|a| matches!(a, Action::ChooseEntryCopy { object: None }))
                    && entry_copies::needs_copy(self, movement)
                    && movement
                        .before
                        .card
                        .entry_copy()
                        .or_rollback("entry copy")
                        .optional
                    && emit(Action::ChooseEntryCopy { object: None })
                {
                    return true;
                }
                if proposed.is_none_or(|a| matches!(a, Action::ChooseNextEntryCopy { .. })) {
                    for &effect in external {
                        if emit(Action::ChooseNextEntryCopy { effect }) {
                            return true;
                        }
                    }
                }
                let only = match proposed {
                    Some(Action::ChooseEntryCopy { object: Some(r) }) => Some(*r),
                    Some(_) => return false,
                    None => None,
                };
                for object in self.entry_copy_candidates(index, only) {
                    if emit(Action::ChooseEntryCopy {
                        object: Some(object),
                    }) {
                        return true;
                    }
                }
            }
            Pending::EntryAttackingDefender { player } => {
                if self.visit_entry_attacking_defenders(player, &mut |defender| {
                    emit(Action::ChooseEntryAttackingDefender { defender })
                }) {
                    return true;
                }
            }
            Pending::EntryValue { .. }
            | Pending::LandCardName { .. }
            | Pending::CardName { .. } => {
                if self
                    .visit_entry_values(proposed, |value| emit(Action::ChooseEntryValue { value }))
                {
                    return true;
                }
            }
            Pending::EntryBehold { .. } => {
                if emit(Action::ChooseEntryBehold { object: None }) {
                    return true;
                }
                for object in self.entry_behold_candidates() {
                    if emit(Action::ChooseEntryBehold {
                        object: Some(object),
                    }) {
                        return true;
                    }
                }
            }
            Pending::EntryLife { .. } => {
                if emit(Action::ChooseEntryLife { pay: false })
                    || self.can_pay_entry_life() && emit(Action::ChooseEntryLife { pay: true })
                {
                    return true;
                }
            }
            Pending::AsTransform { .. } => return self.visit_transform_actions(&mut emit),
            Pending::AuraEntry { .. } => {
                let host = match proposed {
                    Some(Action::ChooseAuraAttachment { object }) => Some(*object),
                    Some(Action::ChooseAuraPlayerAttachment { player }) => {
                        return self.entry_player_candidate(*player)
                            && emit(Action::ChooseAuraPlayerAttachment { player: *player });
                    }
                    Some(_) => return false,
                    None => {
                        for player in [Player::P0, Player::P1] {
                            if self.entry_player_candidate(player)
                                && emit(Action::ChooseAuraPlayerAttachment { player })
                            {
                                return true;
                            }
                        }
                        None
                    }
                };
                for object in self.aura_entry_candidates(host) {
                    if emit(Action::ChooseAuraAttachment { object }) {
                        return true;
                    }
                }
            }
            Pending::HandDefender { .. } => {
                if self.visit_hand_defenders(&mut emit) {
                    return true;
                }
            }
            Pending::RevealedLinkedPlay {
                player,
                source,
                object,
            } => {
                if self.visit_revealed_linked_play(player, source, object, &mut emit) {
                    return true;
                }
            }
            Pending::SacrificeNumber {
                minimum, maximum, ..
            } => {
                if let Some(a) = proposed {
                    return matches!(*a, Action::ChooseSacrificeNumber { value }
                        if (minimum..=maximum).contains(&value))
                        && emit(a.clone());
                }
                if skip.get() != 0 {
                    return u16::try_from(skip.replace(0))
                        .ok()
                        .and_then(|offset| minimum.checked_add(offset))
                        .filter(|&value| value <= maximum)
                        .is_some_and(|value| emit(Action::ChooseSacrificeNumber { value }));
                }
                if (minimum..=maximum).any(|value| emit(Action::ChooseSacrificeNumber { value })) {
                    return true;
                }
            }
            Pending::PowerThreshold {
                minimum, maximum, ..
            } => {
                if let Some(a) = proposed {
                    return matches!(*a, Action::ChoosePowerThreshold { value }
                        if (minimum..=maximum).contains(&value))
                        && emit(a.clone());
                }
                if skip.get() != 0 {
                    return u16::try_from(skip.replace(0))
                        .ok()
                        .and_then(|offset| minimum.checked_add(offset))
                        .filter(|&value| value <= maximum)
                        .is_some_and(|value| emit(Action::ChoosePowerThreshold { value }));
                }
                for value in minimum..=maximum {
                    if emit(Action::ChoosePowerThreshold { value }) {
                        return true;
                    }
                }
            }
            Pending::ResolutionCardType { choices, .. } => {
                for card_type in crate::cards::CardTypeChoice::all() {
                    if choices
                        .is_some_and(|allowed| !legality_work::rows(allowed).contains(&card_type))
                    {
                        continue;
                    }
                    if emit(Action::ChooseResolutionCardType { card_type }) {
                        return true;
                    }
                }
            }
            Pending::ResolutionColor { .. } => {
                for color in crate::cards::ChoiceColor::ALL {
                    if emit(Action::ChooseResolutionColor { color }) {
                        return true;
                    }
                }
            }
            Pending::ResolutionColors { .. } => {
                // There are five colors and a fixed 31 nonempty subsets.
                for colors in 1..32 {
                    if emit(Action::ChooseResolutionColors { colors }) {
                        return true;
                    }
                }
            }
            Pending::ResolutionTextChange { .. } => {
                return text_changes::visit_substitutions(emit);
            }
            Pending::ResolutionBasicLandType { .. } => {
                for land_type in crate::cards::BasicLandType::ALL {
                    if emit(Action::ChooseBasicLandType { land_type }) {
                        return true;
                    }
                }
            }
            Pending::ResolutionPermanentType { .. } => {
                let resolution = s
                    .resolving
                    .as_ref()
                    .or_rollback("permanent type choice resolution");
                let Instruction::DestroyAllOfChosenPermanentType(types) =
                    resolution.program[resolution.pc - 1]
                else {
                    unreachable!("permanent type choice instruction");
                };
                for &kind in types {
                    if emit(Action::ChoosePermanentType {
                        permanent_type: kind,
                    }) {
                        return true;
                    }
                }
            }
            Pending::KeywordChoice { choices, .. } => {
                for index in 0..choices.len() {
                    if emit(Action::ChooseKeyword {
                        index: u16::try_from(index).capacity("keyword choice count"),
                    }) {
                        return true;
                    }
                }
            }
            Pending::SourceCounterKind { choices, .. } => {
                for &counter in choices {
                    if emit(Action::ChooseSourceCounterKind { counter }) {
                        return true;
                    }
                }
            }
            Pending::TargetCounterKindToPut { target, choice, .. } => {
                if self.object_ref(target.card) == target && self.on_battlefield(target.card) {
                    for &counter in choice.options {
                        if emit(Action::ChooseTargetCounterKindToPut { counter }) {
                            return true;
                        }
                    }
                }
            }
            Pending::AdjustTargetCounters {
                target,
                ref choices,
                ..
            } => {
                if let Some(counter) = choices.next() {
                    if emit(Action::AdjustTargetCounter {
                        target,
                        counter,
                        add: false,
                    }) {
                        return true;
                    }
                    if !replacements::counter_kind_prohibited(self, target, counter)
                        && emit(Action::AdjustTargetCounter {
                            target,
                            counter,
                            add: true,
                        })
                    {
                        return true;
                    }
                }
            }
            Pending::EntrantCounterKind { object, kinds, .. } => {
                for &counter in kinds {
                    if emit(Action::ChooseEntrantCounterKind { object, counter }) {
                        return true;
                    }
                }
            }
            Pending::TargetExistingCounterKindToPut { target, .. } => {
                return self.visit_existing_counter_kinds(target, proposed, emit);
            }
            Pending::TokenChoice { tokens, .. } => {
                for &token in tokens {
                    if emit(Action::ChooseToken { token }) {
                        return true;
                    }
                }
            }
            Pending::Proliferate { player } => {
                let sequence = s
                    .active_resolution()
                    .proliferate
                    .as_ref()
                    .or_rollback("proliferate");
                let selected = linear::IdSet::objects(&sequence.permanents);
                let counters = live_counters::Index::new(&s.named_counters, s.objects.len());
                for (id, current) in s.objects.iter().enumerate() {
                    let object = self.object_ref(id as CardId);
                    if self.on_battlefield(object.card)
                        && counters.amounts(object, current.counters).has_any()
                        && !selected.contains(linear::identity(Some(object)))
                        && emit(Action::ProliferatePermanent { object })
                    {
                        return true;
                    }
                }
                for candidate in [Player::P0, Player::P1] {
                    if crate::cards::PlayerCounterKind::ALL
                        .into_iter()
                        .any(|kind| s.players[candidate.index()].player_counter(kind) > 0)
                        && sequence.players & (1 << candidate.index()) == 0
                        && emit(Action::ProliferatePlayer { player: candidate })
                    {
                        return true;
                    }
                }
                if emit(Action::FinishProliferate) {
                    return true;
                }
                let _ = player;
            }
            Pending::EffectChoice { player } => {
                let choice = s
                    .active_resolution()
                    .choice
                    .as_ref()
                    .or_rollback("pending choice");
                if choice.has_exile_search()
                    && let Some(&Action::SelectResolutionExile { object }) = proposed
                {
                    return self.effect_choice_candidate(choice, player, object)
                        && emit(Action::SelectResolutionExile { object });
                }
                if choice.kind == EffectChoiceKind::ReturnGraveyardSourceFaceUpOrDown {
                    return emit(Action::ChooseGraveyardSourceReturn { face_down: false })
                        || emit(Action::ChooseGraveyardSourceReturn { face_down: true })
                        || emit(Action::FinishEffectChoice);
                }
                if choice.kind == EffectChoiceKind::OrderExiledTypeReplacements {
                    return self
                        .exiled_type_candidates(player)
                        .any(|object| emit(Action::ChooseEffectObject { object }));
                }
                if matches!(
                    choice.kind,
                    EffectChoiceKind::SacrificeUnlessLoseLife {
                        required: false,
                        ..
                    }
                ) && emit(Action::DeclineEffectPayment)
                {
                    return true;
                }
                if let Some(bearer_kinds) = choice.kind.resolution_counter_kinds() {
                    return choice.skip_to.is_some() && emit(Action::DeclineEffectPayment)
                        || self.visit_resolution_counter_payments(player, bearer_kinds, &mut emit);
                }
                if matches!(
                    choice.kind,
                    EffectChoiceKind::CoverUpSearch { .. } | EffectChoiceKind::NamedSearch { .. }
                ) && emit(Action::FinishSearch)
                {
                    return true;
                }
                if (choice.kind.any_number_selection()
                    || self.can_finish_ordered_permanent_choice(choice, player)
                    || matches!(choice.kind, EffectChoiceKind::HandCreatures { .. })
                    || choice.kind
                        == EffectChoiceKind::SaddleRider(SaddleRiderEffect::BlinkSourceAndUpToOne))
                    && emit(Action::FinishEffectChoice)
                {
                    return true;
                }
                if (matches!(choice.kind, EffectChoiceKind::GraveyardCreatures { .. })
                    && choice.skip_to.is_some()
                    || matches!(
                        choice.kind,
                        EffectChoiceKind::ReturnUpToGraveyardToHand { .. }
                            | EffectChoiceKind::TargetGraveyardPermanentToBattlefield { .. }
                    ))
                    && emit(Action::FinishGraveyardReturn)
                {
                    return true;
                }
                if matches!(
                    choice.kind,
                    EffectChoiceKind::LandCards { .. }
                        | EffectChoiceKind::UntapLands { .. }
                        | EffectChoiceKind::DiscardedLand { .. }
                ) && !self.graveyard_land_return_required()
                    && emit(Action::FinishLandSelection)
                {
                    return true;
                }
                if choice.skip_to.is_some()
                    && !matches!(
                        choice.kind,
                        EffectChoiceKind::GraveyardCreatures { .. }
                            | EffectChoiceKind::TargetGraveyardPermanentToBattlefield { .. }
                            | EffectChoiceKind::LandCards { .. }
                            | EffectChoiceKind::UntapLands { .. }
                            | EffectChoiceKind::DiscardedLand { .. }
                    )
                    && emit(if choice.kind == EffectChoiceKind::HandCreatureAndLand {
                        Action::FinishHandSelection
                    } else if matches!(
                        choice.kind,
                        EffectChoiceKind::HandExileCopy
                            | EffectChoiceKind::HandCreature
                            | EffectChoiceKind::HandCreatureAttacking { .. }
                            | EffectChoiceKind::HandCreatureHasteSacrifice { .. }
                            | EffectChoiceKind::HandPermanent { .. }
                            | EffectChoiceKind::HandLand { .. }
                    ) {
                        Action::DeclineHandEntry
                    } else if matches!(
                        choice.kind,
                        EffectChoiceKind::ReturnToHand
                            | EffectChoiceKind::ReturnCombatDamageContributor
                            | EffectChoiceKind::ExileBlockingOpponentLinked(_)
                            | EffectChoiceKind::MoveFaceUpExileToGraveyard { .. }
                            | EffectChoiceKind::MoveExiledAdventureToGraveyard { .. }
                            | EffectChoiceKind::DamageChosenPermanent(_)
                            | EffectChoiceKind::MoveOwnedGraveyardCard { .. }
                            | EffectChoiceKind::PutOwnedGraveyardCardOnTop { .. }
                            | EffectChoiceKind::ExileDiscardBatchForCast
                            | EffectChoiceKind::ReturnOwnedCounteredExileToHand(_)
                            | EffectChoiceKind::ReturnGraveyardToHand { .. }
                            | EffectChoiceKind::ReturnGraveyardToHandMatching(_)
                            | EffectChoiceKind::ReturnGraveyardToHandAsCost(_)
                            | EffectChoiceKind::CountersOnChosenPermanent { .. }
                            | EffectChoiceKind::CountersOnTarget { .. }
                            | EffectChoiceKind::CounterDistribution { .. }
                            | EffectChoiceKind::CounterDistributionForPlayer { .. }
                            | EffectChoiceKind::ReflexiveEquipmentRecipient { .. }
                            | EffectChoiceKind::ControlledAttachmentRecipient(_)
                            | EffectChoiceKind::RememberedEquipmentRecipient
                            | EffectChoiceKind::EnteringAuraRecipient { .. }
                            | EffectChoiceKind::AttachedEquipmentToDestroy { .. }
                            | EffectChoiceKind::ReturnCraftedCreatureAttacking
                            | EffectChoiceKind::DeployFromHandOrGraveyard { .. }
                            | EffectChoiceKind::DeployFromHandOrGraveyardAtMost { .. }
                            | EffectChoiceKind::DeployAttachmentToSource
                            | EffectChoiceKind::ExileCardFromAnyGraveyardRemember
                            | EffectChoiceKind::RememberPermanents { .. }
                            | EffectChoiceKind::RememberPermanentsMatching(_)
                            | EffectChoiceKind::RememberAnyPermanents
                            | EffectChoiceKind::TransferSuspectToEventCreature
                            | EffectChoiceKind::CopyControlledNonlegendaryPermanent { .. }
                            | EffectChoiceKind::Cipher { .. }
                    ) {
                        Action::ChooseOptional { accept: false }
                    } else {
                        Action::DeclineEffectPayment
                    })
                {
                    return true;
                }
                for object in self.effect_candidates(choice, player) {
                    let action = match choice.kind.payment_kind() {
                        EffectChoiceKind::ExileGraveyard
                            if matches!(
                                choice.kind,
                                EffectChoiceKind::ExileGraveyardLinked
                                    | EffectChoiceKind::ExileGraveyardCreatureForZombieCopy
                            ) =>
                        {
                            Action::SelectResolutionExile { object }
                        }
                        EffectChoiceKind::KeepSharedCreatureTypes => {
                            Action::ChooseSharedCreature { object }
                        }
                        EffectChoiceKind::GraveyardCreatures { .. }
                        | EffectChoiceKind::GraveyardPermanentFromEachPlayer { .. }
                        | EffectChoiceKind::TargetGraveyardPermanentToBattlefield { .. }
                        | EffectChoiceKind::GraveyardTargetForHand
                        | EffectChoiceKind::ReturnDifferentNamedPermanents
                        | EffectChoiceKind::ControllerGraveyardNonlegendaryCreature { .. }
                        | EffectChoiceKind::ReturnRememberedCreature
                        | EffectChoiceKind::ReturnGraveyardToHand { .. } => {
                            Action::SelectGraveyardReturn { object }
                        }
                        EffectChoiceKind::ReturnToHand
                        | EffectChoiceKind::ReturnCombatDamageContributor
                        | EffectChoiceKind::ReturnUnchosenGraveyardTargetsToHand { .. }
                        | EffectChoiceKind::ExileFromHandOrControlledPermanent
                        | EffectChoiceKind::ExileFromHandGraveyardOrControlledPermanent
                        | EffectChoiceKind::Cipher { .. }
                        | EffectChoiceKind::DrawChosenCreatureToxic
                        | EffectChoiceKind::GrowEquippedOrControlledNamedByHand(_)
                        | EffectChoiceKind::UnattachEquipmentTapBearer(_)
                        | EffectChoiceKind::CountersOnChosenPermanent { .. }
                        | EffectChoiceKind::CountersOnTarget { .. }
                        | EffectChoiceKind::CounterDistribution { .. }
                        | EffectChoiceKind::CounterDistributionForPlayer { .. }
                        | EffectChoiceKind::RememberedEntrantCounter(_)
                        | EffectChoiceKind::EnteringAuraRecipient { .. }
                        | EffectChoiceKind::DeployRevealedSearchResult { .. }
                        | EffectChoiceKind::KeepCreaturesByPowerForEachPlayer(_)
                        | EffectChoiceKind::KeepOneCreatureForEachPlayerThenSacrifice
                        | EffectChoiceKind::KeepGraveyardCardsThenExileOthers
                        | EffectChoiceKind::ChooseCreatureForOpponentToControl
                        | EffectChoiceKind::KeepOneOfKindsThenSacrificeOthers(_)
                        | EffectChoiceKind::KeepNonlandTypesThenSacrifice { .. }
                        | EffectChoiceKind::KeepNonlandThenReturnOthers
                        | EffectChoiceKind::KeepCreaturesWithinTotalPower(_)
                        | EffectChoiceKind::KeepUpToCreaturesThenSacrificeOthers { .. }
                        | EffectChoiceKind::ExileOpposingPermanentsByEachPlayer(_)
                        | EffectChoiceKind::DestroyNonbasicLandsForEachPlayer
                        | EffectChoiceKind::DamageAmongTargetGroup { .. }
                        | EffectChoiceKind::AttachedEquipmentToDestroy { .. }
                        | EffectChoiceKind::RemoveLoreForSourceCounters(_)
                        | EffectChoiceKind::ReturnCraftedCreatureAttacking
                        | EffectChoiceKind::DeployFromHandOrGraveyard { .. }
                        | EffectChoiceKind::DeployFromHandOrGraveyardAtMost { .. }
                        | EffectChoiceKind::DeployAttachmentToSource
                        | EffectChoiceKind::RememberPermanents { .. }
                        | EffectChoiceKind::RememberPermanentsMatching(_)
                        | EffectChoiceKind::RememberOpposingPermanentsWithoutKinds(_)
                        | EffectChoiceKind::RememberAnyPermanents
                        | EffectChoiceKind::TransferSuspectToEventCreature
                        | EffectChoiceKind::ExileFaceUpDisguiseCreatures
                        | EffectChoiceKind::SaddleRider(_)
                        | EffectChoiceKind::ReturnAttachmentRecipient { .. }
                        | EffectChoiceKind::ReturnDiscardedByManaValue { .. }
                        | EffectChoiceKind::BlinkControlledCreatures
                        | EffectChoiceKind::TransformAnyControlledWithSubtypes(_)
                        | EffectChoiceKind::ExileControlledPermanentsRemember
                        | EffectChoiceKind::ExileOwnedControlledPermanentsRemember
                        | EffectChoiceKind::ShuffleFromEachGraveyard
                        | EffectChoiceKind::CopyDifferentNamedPermanents
                        | EffectChoiceKind::ExileControlledUntilSourceLeaves { .. }
                        | EffectChoiceKind::CloakFromHand
                        | EffectChoiceKind::TurnControlledCreatureFaceUp
                        | EffectChoiceKind::TransformPermanent(_)
                        | EffectChoiceKind::AttemptTransformPermanent(_)
                        | EffectChoiceKind::OrderTransformations(_)
                        | EffectChoiceKind::OrderExiledTypeReplacements
                        | EffectChoiceKind::ReturnToHandCounting
                        | EffectChoiceKind::ReturnToHandCountingOtherSubtype(_)
                        | EffectChoiceKind::MoveFaceUpExileToGraveyard { .. }
                        | EffectChoiceKind::MoveExiledAdventureToGraveyard { .. }
                        | EffectChoiceKind::OrderOwnGraveyardTargetsOnTop
                        | EffectChoiceKind::OrderOwnGraveyardTargetsOnBottom
                        | EffectChoiceKind::DamageChosenPermanent(_)
                        | EffectChoiceKind::MoveOwnedGraveyardCard { .. }
                        | EffectChoiceKind::PutOwnedGraveyardCardOnTop { .. }
                        | EffectChoiceKind::ExileDiscardBatchForCast
                        | EffectChoiceKind::ReturnOwnedCounteredExileToHand(_)
                        | EffectChoiceKind::CopyOtherControlledCastTarget
                        | EffectChoiceKind::CopyCastSpellToOtherCreature
                        | EffectChoiceKind::CopyCastSpellToEachOtherCreature
                        | EffectChoiceKind::GrantChosenGraveyardSpellCast
                        | EffectChoiceKind::GraveyardCreaturesOnePerManaValue { .. }
                        | EffectChoiceKind::CopyControlledNonlegendaryPermanent { .. }
                        | EffectChoiceKind::CopyRememberedExileCastFree { .. }
                        | EffectChoiceKind::CopyRememberedExileCastFreeRepeated { .. }
                        | EffectChoiceKind::ReturnRememberedExileToLibrary
                        | EffectChoiceKind::DeployRememberedExileUnderChooser
                        | EffectChoiceKind::DeployAnyRememberedExiles { .. }
                        | EffectChoiceKind::ExcludeExiledCardFromCast { .. }
                        | EffectChoiceKind::TapAnyUntappedPermanents
                        | EffectChoiceKind::PhaseOutControlledPermanents { .. }
                        | EffectChoiceKind::MeldPartner(_)
                        | EffectChoiceKind::OwnedMeldPartner(..) => {
                            Action::ChooseEffectObject { object }
                        }
                        EffectChoiceKind::ColorCounter { .. } => {
                            Action::ChooseColorCounter { object }
                        }
                        EffectChoiceKind::Blight(_) | EffectChoiceKind::BlightCost(_) => {
                            Action::Blight { object }
                        }
                        EffectChoiceKind::AmassArmy { .. } => Action::ChooseArmy { object },
                        EffectChoiceKind::EmpowerJace(_) => Action::ChooseJace { object },
                        EffectChoiceKind::PowerDifferenceBoost => {
                            Action::ChoosePowerDifferenceCreature { object }
                        }
                        EffectChoiceKind::EquipmentRecipient
                        | EffectChoiceKind::ControlledAttachmentRecipient(_)
                        | EffectChoiceKind::RememberedEquipmentRecipient
                        | EffectChoiceKind::ReflexiveEquipmentRecipient { .. } => {
                            Action::ChooseEquipmentRecipient { recipient: object }
                        }
                        EffectChoiceKind::LinkedCreature { .. } => {
                            Action::ChooseLinkedCreature { object }
                        }
                        EffectChoiceKind::HandExileCopy
                        | EffectChoiceKind::HandCreature
                        | EffectChoiceKind::HandCreatureAttacking { .. }
                        | EffectChoiceKind::HandCreatureHasteSacrifice { .. }
                        | EffectChoiceKind::HandCreatures { .. } => {
                            Action::PutHandCreature { object }
                        }
                        EffectChoiceKind::HandCreatureAndLand
                        | EffectChoiceKind::HandPermanent { .. } => {
                            Action::PutHandPermanent { object }
                        }
                        EffectChoiceKind::HandLand { .. } => Action::PutHandLand { object },
                        EffectChoiceKind::LandCards { .. }
                        | EffectChoiceKind::ReturnOwnGraveyardLands
                        | EffectChoiceKind::DiscardedLand { .. }
                        | EffectChoiceKind::UntapLands { .. } => Action::SelectLand { object },
                        EffectChoiceKind::Sacrifice
                        | EffectChoiceKind::ExileGreatestManaValue
                        | EffectChoiceKind::SacrificeGreatestManaValue
                        | EffectChoiceKind::ExileGraveyard
                        | EffectChoiceKind::TapPermanents(_)
                        | EffectChoiceKind::HandToTop => Action::Sacrifice { object },
                        EffectChoiceKind::ExileGraveyardCards(_)
                        | EffectChoiceKind::ExileSourceAndNamed { .. }
                        | EffectChoiceKind::ExileCardFromAnyGraveyard
                        | EffectChoiceKind::ExileCreatureAndGraveyard
                        | EffectChoiceKind::ExileControlled
                        | EffectChoiceKind::ExileControlledLinked
                        | EffectChoiceKind::ExileBlockingOpponentLinked(_)
                        | EffectChoiceKind::CoverUpGraveyardCard
                        | EffectChoiceKind::CoverUpSearch { .. }
                        | EffectChoiceKind::ExileRevealedNonlands { .. }
                        | EffectChoiceKind::NamedSearch { .. }
                        | EffectChoiceKind::CopyExiledTriggerCreature
                        | EffectChoiceKind::ExileGraveyardCreaturesReflexive { .. } => {
                            Action::SelectResolutionExile { object }
                        }
                        EffectChoiceKind::HandPlot { .. } | EffectChoiceKind::ExileFromHand => {
                            Action::SelectResolutionExile { object }
                        }
                        EffectChoiceKind::BottomHand => Action::BottomHandCard { object },
                        EffectChoiceKind::Discard => Action::Discard { card: object.card },
                        EffectChoiceKind::SacrificeOrDiscard { .. } => {
                            if s.objects[object.card as usize].zone == Zone::Hand {
                                Action::Discard { card: object.card }
                            } else {
                                Action::Sacrifice { object }
                            }
                        }
                        _ => unreachable!("forage has its own choice"),
                    };
                    if emit(action) {
                        return true;
                    }
                }
            }
            Pending::Role { player } => {
                for group in &s.sba_batch.as_ref().or_rollback("sba batch").roles {
                    if group.controller == player && group.keep.is_none() {
                        for &object in &group.objects {
                            if emit(Action::KeepRole { object }) {
                                return true;
                            }
                        }
                    }
                }
            }
            Pending::Legend { player } => {
                if self.visit_legend_choices(player, &mut emit) {
                    return true;
                }
            }
            Pending::AdditionalCost { .. } => {
                if s.active_announcement().paying_escape().is_some() {
                    return self.visit_escape_exiles(proposed, &mut emit);
                }
                if let Some(done) = self.visit_compound_cost_choices(proposed, &mut emit) {
                    return done;
                }
                if let Some(clause) = s.active_announcement().ordered_origin_object_cost() {
                    return self.visit_origin_object_cost(clause, proposed, &mut emit);
                }
                if proposed.is_none_or(|a| matches!(a, Action::FinishAdditionalCostGroup))
                    && self.variable_cost_selection_complete()
                    && emit(Action::FinishAdditionalCostGroup)
                {
                    return true;
                }
                if proposed.is_none_or(|a| matches!(a, Action::FinishCraftMaterials))
                    && self.craft_material_selection_complete()
                    && emit(Action::FinishCraftMaterials)
                {
                    return true;
                }
                if proposed.is_none_or(|a| matches!(a, Action::ChooseAdditionalLife))
                    && self.additional_life_available()
                    && emit(Action::ChooseAdditionalLife)
                {
                    return true;
                }
                if proposed.is_none_or(|a| matches!(a, Action::FinishGraveyardSymbolCost))
                    && self.graveyard_symbol_selection_complete()
                    && emit(Action::FinishGraveyardSymbolCost)
                {
                    return true;
                }
                if self
                    .state
                    .announcing
                    .as_ref()
                    .or_rollback("active announcement")
                    .counter_cost_spec()
                    .is_some()
                {
                    return self.visit_distributed_counter_cost(proposed, &mut emit)
                        || self.optional_counter_cost_mana(s.active_announcement())
                            && emit(Action::BeginOrderedCosts);
                }
                if let Some(done) = self.visit_nested_sacrifice_cost(proposed, &mut emit) {
                    return done;
                }
                if let Some(done) = self.visit_independent_sacrifice_count_choices(proposed, emit) {
                    return done;
                }
                if let Some(done) = self.visit_cast_material_choices(proposed, emit) {
                    return done;
                }
                for (id, _) in s.objects.iter().enumerate() {
                    let object = self.object_ref(id as CardId);
                    if proposed.is_some_and(|a| !matches!(a, Action::ChooseAdditionalCost {object:wanted} if *wanted == object)) {continue;}
                    if self.additional_choice_available(object)
                        && emit(Action::ChooseAdditionalCost { object })
                    {
                        return true;
                    }
                }
            }
            Pending::PlotPayment { .. } => {
                if self.visit_plot_payment(proposed, &mut emit) {
                    return true;
                }
            }
            Pending::FaceUpPayment { .. } => {
                if emit(Action::AbortFaceUpPayment) {
                    return true;
                }
                let variable = self
                    .face_up_payment()
                    .is_some_and(|request| request.x_symbols.is_some());
                if (variable && self.visit_x_actions(&mut emit))
                    || (!variable && self.visit_face_up_payment(proposed, &mut emit))
                {
                    return true;
                }
            }
            Pending::RoomUnlockPayment { .. } => {
                if emit(Action::AbortRoomUnlock)
                    || self.visit_room_unlock_payment(proposed, &mut emit)
                {
                    return true;
                }
            }
            Pending::RoomChoice { .. } => {
                if self.visit_room_choices(s.room_choice().or_rollback("Room choice"), &mut emit) {
                    return true;
                }
            }
            Pending::PayCosts { .. } => {
                if self.visit_cost_payment(proposed, &mut emit) {
                    return true;
                }
            }
            Pending::EffectMana { .. } => {
                if self.visit_effect_mana_choices(proposed, |production| {
                    emit(Action::ChooseMana { production })
                }) {
                    return true;
                }
            }
            Pending::OpeningHand {
                player,
                ref eligible,
            } => {
                if emit(Action::FinishOpeningHand) {
                    return true;
                }
                for &object in &eligible[player.index()] {
                    let card = &s.objects[object.card as usize];
                    if self.object_ref(object.card) == object
                        && card.zone == Zone::Hand
                        && (card.card.opening_hand_battlefield()
                            && emit(Action::BeginOnBattlefield { object })
                            || card.card.opening_hand_upkeep_trigger().is_some()
                                && emit(Action::RevealOpeningHand { object }))
                    {
                        return true;
                    }
                }
            }
            Pending::OptionalSearch(_) => {
                if emit(Action::ChooseOptional { accept: true })
                    || emit(Action::ChooseOptional { accept: false })
                {
                    return true;
                }
            }
            Pending::CompanionChoice { player, minimum } => {
                return self.visit_companion_choices(player, minimum, emit);
            }
            Pending::CompanionPayment { player } => {
                return emit(Action::AbortCompanion)
                    || self.visit_companion_payment(player, proposed, emit);
            }
            Pending::Mulligan(p) => {
                if emit(Action::Keep) {
                    return true;
                }
                if s.players[p.index()].mulligans < 7 && emit(Action::Mulligan) {
                    return true;
                }
            }
            Pending::Bottom { .. } | Pending::Discard | Pending::EffectDiscard { .. } => {
                if self.optional_effect_discards().is_some()
                    && emit(Action::ChooseOptional { accept: false })
                {
                    return true;
                }
                let chosen = match s.pending {
                    Pending::EffectDiscard { .. } => {
                        s.active_resolution().selected_discards[actor.index()].as_slice()
                    }
                    Pending::Discard => s.cleanup_discards.as_slice(),
                    _ => &[],
                };
                let selected = linear::card_ids(chosen);
                let requested = match proposed {
                    Some(Action::Bottom { card } | Action::Discard { card }) => Some(*card),
                    None => None,
                    _ => return false,
                };
                for (i, obj) in s.objects.iter().enumerate() {
                    if obj.owner == actor && obj.zone == Zone::Hand && obj.is_card() {
                        if requested.is_some_and(|id| id != i as CardId)
                            || selected.contains(i as CardId)
                        {
                            continue;
                        }
                        let a = if matches!(s.pending, Pending::Bottom { .. }) {
                            Action::Bottom { card: i as CardId }
                        } else {
                            Action::Discard { card: i as CardId }
                        };
                        if emit(a) {
                            return true;
                        }
                    }
                }
            }
            Pending::MiracleReveal { player } => {
                if let Some(order) = self.draw_replacement_view() {
                    for source in order
                        .additional_sources
                        .into_iter()
                        .chain(order.doubling_sources)
                    {
                        if emit(Action::ChooseDrawReplacement { source }) {
                            return true;
                        }
                    }
                    for source in order.empty_hand_sources {
                        if emit(Action::ChooseEmptyHandDrawReplacement { source }) {
                            return true;
                        }
                    }
                    for source in order.redirect_sources {
                        if emit(Action::ChooseDrawRedirect { source }) {
                            return true;
                        }
                    }
                    for source in order.exile_sources {
                        if emit(Action::ChooseDrawExileReplacement { source }) {
                            return true;
                        }
                    }
                    for (source, amount) in order.persistent_exile_sources {
                        if emit(Action::ChoosePersistentDrawExile { source, amount }) {
                            return true;
                        }
                    }
                    for source in order.face_down_exile_sources {
                        if emit(Action::ChooseFaceDownDrawExile { source }) {
                            return true;
                        }
                    }
                    for source in order.look_sources {
                        if emit(Action::ChooseDrawLookReplacement { source }) {
                            return true;
                        }
                    }
                    for (source, kinds) in order.cycling_exile_sources {
                        if emit(Action::ChooseCyclingDrawExile { source, kinds }) {
                            return true;
                        }
                    }
                    for source in order.skip_empty_sources {
                        if emit(Action::ChooseSkipEmptyDrawReplacement { source }) {
                            return true;
                        }
                    }
                    for source in order.win_empty_sources {
                        if emit(Action::ChooseWinEmptyDrawReplacement { source }) {
                            return true;
                        }
                    }
                    return false;
                }
                if self.draw_look_pending() {
                    return self.visit_draw_look_actions(&mut emit);
                }
                if self.first_draw_reveal_view(player).is_some() {
                    return emit(Action::RevealDrawnCard) || emit(Action::DeclineDrawnCardReveal);
                }
                if self
                    .miracle_choice_view(player)
                    .is_some_and(|v| v.can_reveal)
                    && emit(Action::RevealMiracle)
                {
                    return true;
                }
                if emit(Action::DeclineMiracle) {
                    return true;
                }
            }
            Pending::ResolutionCasts { player } => {
                if self.visit_resolution_casts(player, &mut emit) {
                    return true;
                }
            }
            Pending::Priority => {
                if emit(Action::Pass) {
                    return true;
                }
                let sorcery = actor == s.active
                    && matches!(s.step, Step::Main1 | Step::Main2)
                    && s.stack.is_empty();
                let requested = proposed.and_then(Self::priority_card);
                if matches!(proposed, None | Some(Action::BeginCompanion))
                    && sorcery
                    && self.can_take_companion(actor)
                    && emit(Action::BeginCompanion)
                {
                    return true;
                }
                if self.visit_once_linked_plays(actor, proposed, &mut emit) {
                    return true;
                }
                if matches!(proposed, None | Some(Action::AnnounceLibraryTopPlot { .. }))
                    && sorcery
                    && self.visit_library_top_plots(actor, &mut emit)
                {
                    return true;
                }
                let casting_prohibited = self.casting_prohibited_for(actor);
                let mut hand_play_prohibited = None;
                let nonhand_casting_prohibited =
                    casting_prohibited || self.nonhand_cast_prohibited(actor);
                let opposing_graveyard_casts = !nonhand_casting_prohibited
                    && s.linked_choices.as_ref().is_some_and(|data| {
                        data.graveyard_paid_permissions.iter().any(|grant| {
                            grant.instant_sorcery_any_graveyard
                                && grant.player == actor
                                && grant.turn == s.turn
                        })
                    });
                let mut exile_zero = None;
                let mut jump_start = None;
                let mut morph_reveals = None;
                let mut graveyard_finality = None;
                let mut escape_grants = None;
                let cast_alternatives = if casting_prohibited {
                    Vec::new()
                } else {
                    self.source_cast_alternatives(actor)
                };
                let foretell_permissions = Self::foretell_permissions_in(self, actor);
                let free_hand_cast = self.free_hand_cast_available(actor);
                let limited_hand_casts = self.limited_free_hand_permissions(actor);
                let controlled_activation_grantors =
                    self.controlled_activation_grantors(actor, proposed);
                let warp_grants = if casting_prohibited {
                    Vec::new()
                } else {
                    self.hand_warp_grants(actor)
                };
                let graveyard_life_casts = if nonhand_casting_prohibited {
                    Vec::new()
                } else {
                    self.graveyard_life_cast_rules(actor)
                };
                if self.visit_graveyard_permanent_plays(
                    actor,
                    proposed,
                    sorcery,
                    nonhand_casting_prohibited,
                    &cast_alternatives,
                    &mut emit,
                ) {
                    return true;
                }
                if self.visit_source_graveyard_plays(
                    actor,
                    proposed,
                    sorcery,
                    nonhand_casting_prohibited,
                    &cast_alternatives,
                    &mut emit,
                ) {
                    return true;
                }
                if self.visit_source_outside_plays(
                    actor,
                    proposed,
                    nonhand_casting_prohibited,
                    &cast_alternatives,
                    &mut emit,
                ) {
                    return true;
                }
                if self.visit_exiled_copy_grants(actor, proposed, &mut emit) {
                    return true;
                }
                if !nonhand_casting_prohibited
                    && self.visit_limited_library_top_casts(
                        actor,
                        proposed,
                        sorcery,
                        &cast_alternatives,
                        &mut emit,
                    )
                {
                    return true;
                }
                if matches!(proposed, None | Some(Action::AnnounceLibraryLife { .. }))
                    && self.can_play_library_top_for_life(actor)
                    && !nonhand_casting_prohibited
                    && let Some(card) = self.top_library_card(actor)
                    && self.visit_mana_value_life_casts(
                        actor,
                        card,
                        CastMethod::LibraryLife,
                        sorcery,
                        &mut emit,
                    )
                {
                    return true;
                }
                // The actor and game are fixed for this visit. Equal costs can still
                // have different mana restrictions or linked spending permissions.
                #[derive(Clone, Copy, PartialEq, Eq)]
                struct SpellFundingKey {
                    cost: ManaCost,
                    purpose: mana_lots::Purpose,
                }
                let mut spell_funding_cache: Vec<(SpellFundingKey, bool)> = Vec::new();
                // The work cutoff is observable. Resolve origin permissions and
                // the physical top once, before consulting any hidden face.
                let own_top = std::cell::OnceCell::new();
                let foreign_top = std::cell::OnceCell::new();
                let foreign_shared_activation_counters = std::cell::LazyCell::new(|| {
                    borrowed_activations::shared_any_player_activation_counters(self, actor.other())
                });
                for (i, obj) in s.objects.iter().enumerate() {
                    let card = i as CardId;
                    if proposed.is_some() && requested != Some(card) {
                        continue;
                    }
                    if obj.zone == Zone::Library {
                        let top = if obj.owner == actor {
                            own_top.get_or_init(|| {
                                let top = self.top_library_card(actor)?;
                                (limited_hand_casts
                                    .iter()
                                    .any(|&(_, hand_or_top)| hand_or_top)
                                    || self.library_top_play_origin(actor))
                                .then_some(top)
                            })
                        } else {
                            foreign_top.get_or_init(|| {
                                s.players[actor.index()]
                                    .opposing_library_top_play
                                    .then(|| self.top_library_card(actor.other()))
                                    .flatten()
                            })
                        };
                        if *top != Some(card) {
                            continue;
                        }
                    }
                    if obj.zone == Zone::Exile
                        && !self.can_view_hideaway(actor, self.object_ref(card))
                    {
                        continue;
                    }
                    // An opposing attachment can grant an ability to this
                    // actor's permanent. The grant checks the recipient's
                    // controller; ordinary source actions keep their own filter.
                    if obj.zone == Zone::Battlefield
                        && obj.controller != actor
                        && (self.visit_attached_activations(card, actor, sorcery, &mut emit)
                            || obj
                                .card
                                .activations()
                                .iter()
                                .any(|ability| match ability.origin {
                                    ActivationOrigin::BattlefieldAnyPlayer => true,
                                    ActivationOrigin::OpponentBattlefieldAsSorcery => sorcery,
                                    _ => false,
                                })
                                && self
                                    .visit_activations(card, actor, sorcery, proposed, &mut emit))
                    {
                        return true;
                    }
                    if obj.zone == Zone::Exile {
                        if self.visit_exile_allowance_lands(actor, card, sorcery, &mut emit)
                            || self.visit_collected_exile_lands(actor, card, sorcery, &mut emit)
                        {
                            return true;
                        }
                        if !nonhand_casting_prohibited
                            && self.visit_foretold_casts(actor, card, sorcery, &mut emit)
                        {
                            return true;
                        }
                        let providers = if nonhand_casting_prohibited {
                            &[][..]
                        } else {
                            exile_zero
                                .get_or_insert_with(|| self.exile_zero_providers(actor))
                                .as_slice()
                        };
                        if (!nonhand_casting_prohibited
                            && (self.visit_linked_source_casts(
                                actor,
                                card,
                                sorcery,
                                providers,
                                &cast_alternatives,
                                &mut emit,
                            ) || self.visit_exile_allowance_casts(
                                actor,
                                card,
                                sorcery,
                                providers,
                                &cast_alternatives,
                                &mut emit,
                            ) || self
                                .visit_linked_waterbend_casts(actor, card, sorcery, &mut emit)
                                || self.visit_ordinary_exile_zero_casts(
                                    actor, card, sorcery, providers, &mut emit,
                                )))
                            || self.visit_taxed_exile_plays(
                                actor,
                                card,
                                sorcery,
                                casting_prohibited,
                                providers,
                                &cast_alternatives,
                                &mut emit,
                            )
                        {
                            return true;
                        }
                    }
                    if obj.zone == Zone::Graveyard
                        && obj.owner == actor
                        && sorcery
                        && self.visit_granted_graveyard_lands(actor, card, &mut emit)
                    {
                        return true;
                    }
                    if obj.zone == Zone::Graveyard
                        && !nonhand_casting_prohibited
                        && obj.owner == actor
                        && self.visit_escape_casts(
                            actor,
                            card,
                            sorcery,
                            escape_grants.get_or_insert_with(|| self.escape_grants(actor)),
                            &mut emit,
                        )
                    {
                        return true;
                    }
                    if obj.zone == Zone::Graveyard
                        && !nonhand_casting_prohibited
                        && (obj.owner == actor || opposing_graveyard_casts)
                        && (self.visit_paid_graveyard_casts(
                            actor,
                            card,
                            sorcery,
                            &cast_alternatives,
                            &mut emit,
                        ) || obj.owner == actor
                            && self.visit_jump_start_casts(
                                actor,
                                card,
                                sorcery,
                                *jump_start
                                    .get_or_insert_with(|| self.jump_start_color_counts(actor)),
                                &cast_alternatives,
                                &mut emit,
                            ))
                    {
                        return true;
                    }
                    let mut plotted = false;
                    if matches!(obj.zone, Zone::Exile | Zone::Library | Zone::Graveyard)
                        && self.can_play_modal_land_back(actor, obj.card)
                        && if obj.zone == Zone::Exile {
                            !self.exiled_face_down(self.object_ref(card))
                                && self.can_play_exiled_land_independently(actor, card)
                        } else {
                            obj.card.back_face().is_some_and(|back| {
                                self.can_play_static_land_face(actor, card, back)
                            })
                        }
                        && emit(Action::PlayLandBack { card })
                    {
                        return true;
                    }
                    let authorized_origin = match obj.zone {
                        Zone::Battlefield => obj.controller == actor,
                        Zone::Hand | Zone::Graveyard => obj.owner == actor,
                        Zone::Command => {
                            if obj.controller == actor
                                && obj.card.is_emblem()
                                && self.visit_activations(card, actor, sorcery, proposed, &mut emit)
                            {
                                return true;
                            }
                            false
                        }
                        Zone::Library => {
                            self.has_library_spell_face(actor, card)
                                || self.can_play_static_land(actor, card)
                                || (limited_hand_casts
                                    .iter()
                                    .any(|&(_, hand_or_top)| hand_or_top)
                                    && self.top_library_card(actor) == Some(card))
                        }
                        Zone::Exile => {
                            if obj.owner == actor
                                && obj
                                    .card
                                    .activations()
                                    .iter()
                                    .any(|a| a.origin == crate::cards::ActivationOrigin::Exile)
                                && self.is_exact_face_up_exile_card(self.object_ref(card))
                                && self.visit_activations(card, actor, sorcery, proposed, &mut emit)
                            {
                                return true;
                            }
                            plotted = sorcery && self.has_plotted_permission(actor, card);
                            self.can_play_exiled(actor, card)
                                || (obj.card.is_land() && self.can_play_exiled_land(actor, card))
                                || self.has_filtered_exile_permission(actor, card, None)
                                || self.has_exile_life_permission(actor, card)
                                || self.has_exile_free_permission(actor, card)
                                || self.has_airbend_permission(actor, card)
                                || plotted
                        }
                        _ => false,
                    };
                    if !authorized_origin {
                        if obj.zone == Zone::Battlefield
                            && (obj.card.borrows_activations()
                                || inherited_activations::has_local_inheritance(self, card)
                                || (foreign_shared_activation_counters
                                    .iter()
                                    .any(|&kind| self.counter_count(card, kind) != 0)
                                    && self.is_creature(card)))
                            && self.visit_borrowed_activations(
                                card, actor, sorcery, proposed, &mut emit,
                            )
                        {
                            return true;
                        }
                        continue;
                    }
                    if obj.zone == Zone::Graveyard
                        && self.visit_embalm_activations(card, actor, sorcery, &mut emit)
                    {
                        return true;
                    }
                    if obj.zone == Zone::Battlefield
                        && self.visit_intrinsic_mana(card, actor, &mut emit)
                    {
                        return true;
                    }
                    if obj.zone == Zone::Battlefield
                        && self.visit_granted_mana(card, actor, &mut emit)
                    {
                        return true;
                    }
                    if obj.zone == Zone::Battlefield
                        && self
                            .visit_borrowed_activations(card, actor, sorcery, proposed, &mut emit)
                    {
                        return true;
                    }
                    if obj.zone == Zone::Battlefield
                        && self.visit_retained_copy_activation(card, actor, sorcery, &mut emit)
                    {
                        return true;
                    }
                    if obj.zone == Zone::Battlefield
                        && self.visit_self_granted_activations(card, actor, sorcery, &mut emit)
                    {
                        return true;
                    }
                    if obj.zone == Zone::Battlefield
                        && self.visit_attached_activations(card, actor, sorcery, &mut emit)
                    {
                        return true;
                    }
                    if matches!(obj.zone, Zone::Battlefield | Zone::Hand | Zone::Graveyard)
                        && !self.nonmana_actions_prohibited()
                        && self.visit_source_grants(card, actor, sorcery, &mut emit)
                    {
                        return true;
                    }
                    if matches!(obj.zone, Zone::Battlefield | Zone::Hand | Zone::Graveyard)
                        && !controlled_activation_grantors.is_empty()
                        && !self.nonmana_actions_prohibited()
                        && self.visit_controlled_activation_grants(
                            card,
                            actor,
                            sorcery,
                            &controlled_activation_grantors,
                            &mut emit,
                        )
                    {
                        return true;
                    }
                    if matches!(obj.zone, Zone::Battlefield | Zone::Hand | Zone::Graveyard)
                        && self.visit_activations(card, actor, sorcery, proposed, &mut emit)
                    {
                        return true;
                    }
                    if obj.zone == Zone::Hand
                        && self.visit_foretell(actor, card, foretell_permissions, &mut emit)
                    {
                        return true;
                    }
                    if sorcery
                        && obj.zone == Zone::Hand
                        && !obj.is_token()
                        && obj.card.plot_cost().is_some_and(|cost| {
                            self.plot_can_fund(actor, self.reduced_plot_cost(actor, cost))
                        })
                        && emit(Action::AnnouncePlot { card })
                    {
                        return true;
                    }
                    if obj.zone == Zone::Battlefield && obj.controller == actor {
                        let object = self.object_ref(card);
                        if sorcery && self.visit_room_unlocks(actor, object, &mut emit) {
                            return true;
                        }
                        if self.visit_face_up_actions(
                            actor,
                            object,
                            proposed,
                            &mut morph_reveals,
                            &mut emit,
                        ) {
                            return true;
                        }
                    }
                    // All permanent actions have been offered. A battlefield
                    // object cannot be the origin of any remaining play, so
                    // do not resolve spell permissions for every permanent.
                    if obj.zone == Zone::Battlefield {
                        continue;
                    }
                    if obj.zone == Zone::Hand
                        && *hand_play_prohibited
                            .get_or_insert_with(|| self.hand_play_prohibited(actor))
                    {
                        continue;
                    }
                    if obj.zone == Zone::Hand
                        && obj.is_card()
                        && self.can_play_modal_land_back(actor, obj.card)
                        && emit(Action::PlayLandBack { card })
                    {
                        return true;
                    }
                    if casting_prohibited || (obj.zone != Zone::Hand && nonhand_casting_prohibited)
                    {
                        if obj.card.is_land()
                            && sorcery
                            && (obj.zone == Zone::Hand
                                || self.can_play_exiled_land(actor, card)
                                || self.has_graveyard_cast(actor, card, GraveyardCastKind::Play)
                                || self.can_play_static_land(actor, card))
                            && self.land_play_available(actor)
                            && emit(Action::PlayLand { card })
                        {
                            return true;
                        }
                        // Plot and activated abilities were offered above; every
                        // casting method/face below remains prohibited.
                        continue;
                    }
                    if obj.zone == Zone::Graveyard
                        && obj.card.disturb_cost().is_some()
                        && [false, true].into_iter().any(|flash_surcharge| {
                            self.permitted_cast_available(
                                actor,
                                card,
                                CastMethod::Disturb,
                                CastFace::Back,
                                sorcery,
                                flash_surcharge,
                            ) && emit(Action::AnnounceDisturb {
                                object: self.object_ref(card),
                                flash_surcharge,
                            })
                        })
                    {
                        return true;
                    }
                    if plotted && self.visit_plotted_casts(actor, card, &mut emit) {
                        return true;
                    }
                    if self.visit_warp_casts(actor, card, sorcery, &warp_grants, &mut emit)
                        || self.visit_blitz_cast(actor, card, sorcery, &mut emit)
                    {
                        return true;
                    }
                    if !casting_prohibited
                        && obj.card.disguise_spec().is_some()
                        && (sorcery
                            || self.cast_timing_granted(
                                actor,
                                self.object_ref(card),
                                Card::from_name("@face-down/disguise")
                                    .or_rollback("pinned catalogue identity"),
                            ))
                        && self.face_down_cast_fundable(actor, card, CastMethod::Disguise)
                        && emit(Action::AnnounceDisguise { card })
                    {
                        return true;
                    }
                    if !casting_prohibited
                        && obj.card.morph_cost().is_some()
                        && (sorcery
                            || self.cast_timing_granted(
                                actor,
                                self.object_ref(card),
                                manifest::FaceDownCause::Morph.definition(),
                            ))
                        && self.face_down_cast_fundable(actor, card, CastMethod::Morph)
                        && emit(Action::AnnounceMorph { card })
                    {
                        return true;
                    }
                    if self.visit_graveyard_life_casts(
                        actor,
                        card,
                        sorcery,
                        &graveyard_life_casts,
                        &cast_alternatives,
                        &mut emit,
                    ) {
                        return true;
                    }
                    if !nonhand_casting_prohibited
                        && obj.zone == Zone::Graveyard
                        && self.visit_mayhem_casts(actor, card, sorcery, &mut emit)
                    {
                        return true;
                    }
                    if self.visit_paid_cast_alternatives(
                        actor,
                        card,
                        sorcery,
                        &cast_alternatives,
                        &mut emit,
                    ) {
                        return true;
                    }
                    if self.visit_graveyard_finality_cast(
                        actor,
                        card,
                        sorcery,
                        &mut graveyard_finality,
                        &cast_alternatives,
                        &mut emit,
                    ) {
                        return true;
                    }
                    // This check follows face-down disguise: the face-down spell
                    // has no printed restriction from its underlying card.
                    let front_allowed = self.spell_cast_requirements_hold(actor, card, obj.card);
                    if obj.zone != Zone::Library && !front_allowed {
                        continue;
                    }
                    if !casting_prohibited
                        && self.visit_exile_free_casts(actor, card, sorcery, &mut emit)
                    {
                        return true;
                    }
                    if !casting_prohibited
                        && self.visit_airbend_casts(actor, card, sorcery, &mut emit)
                    {
                        return true;
                    }
                    if self.visit_exile_life_casts(actor, card, sorcery, &mut emit) {
                        return true;
                    }
                    if self.sneak_cast_available(actor, card)
                        && emit(Action::AnnounceSneak {
                            card,
                            permission: None,
                        })
                    {
                        return true;
                    }
                    if self.alternate_cast_available(actor, card, sorcery, CastFace::Adventure)
                        && emit(Action::AnnounceAdventure { card })
                    {
                        return true;
                    }
                    if obj.card.back_face().is_some()
                        && self.back_cast_available(actor, card, sorcery)
                        && emit(Action::AnnounceBack { card })
                    {
                        return true;
                    }
                    if self.alternate_cast_available(actor, card, sorcery, CastFace::Omen)
                        && emit(Action::AnnounceOmen { card })
                    {
                        return true;
                    }
                    if !casting_prohibited
                        && self.visit_turn_free_casts(
                            actor,
                            card,
                            sorcery,
                            free_hand_cast,
                            &mut emit,
                        )
                    {
                        return true;
                    }
                    if !casting_prohibited
                        && obj.is_card()
                        && obj.zone == Zone::Hand
                        && (!free_hand_cast || obj.card.is_land())
                    {
                        for face in obj.cast_faces(actor) {
                            let definition = face.definition(obj.card);
                            let Some(definition) = definition else {
                                continue;
                            };
                            if !self.creature_count_free_hand_cast_available(actor, definition)
                                || self
                                    .turn_or_filtered_free_cast_available(actor, card, definition)
                            {
                                continue;
                            }
                            for flash_surcharge in [false, true] {
                                if self.permitted_cast_available(
                                    actor,
                                    card,
                                    CastMethod::Free,
                                    face,
                                    sorcery,
                                    flash_surcharge,
                                ) && emit(Action::AnnounceFree {
                                    card,
                                    face,
                                    flash_surcharge,
                                }) {
                                    return true;
                                }
                            }
                        }
                    }
                    if !casting_prohibited
                        && !obj.is_token()
                        && !obj.card.is_land()
                        && free_hand_cast
                        && obj.zone == Zone::Hand
                        && obj.is_card()
                    {
                        for face in obj.cast_faces(actor) {
                            for flash_surcharge in [false, true] {
                                if self.permitted_cast_available(
                                    actor,
                                    card,
                                    CastMethod::Free,
                                    face,
                                    sorcery,
                                    flash_surcharge,
                                ) && emit(Action::AnnounceFree {
                                    card,
                                    face,
                                    flash_surcharge,
                                }) {
                                    return true;
                                }
                            }
                        }
                    }
                    if !limited_hand_casts.is_empty()
                        && self.visit_limited_free_casts(
                            actor,
                            card,
                            sorcery,
                            &limited_hand_casts,
                            &mut emit,
                        )
                    {
                        return true;
                    }
                    if !casting_prohibited && !obj.is_token() && !obj.card.is_land() {
                        if self.self_graveyard_cost_route_available(actor, card, sorcery)
                            && emit(Action::AnnounceGraveyardAdditionalCosts { card })
                        {
                            return true;
                        }
                        if obj.zone == Zone::Graveyard
                            && self.visit_self_graveyard_counter_casts(
                                actor,
                                card,
                                sorcery,
                                &cast_alternatives,
                                &mut emit,
                            )
                        {
                            return true;
                        }
                        if obj.zone == Zone::Graveyard
                            && obj.card.graveyard_counter_cost().is_some()
                            && self.permitted_cast_available(
                                actor,
                                card,
                                CastMethod::GraveyardCounterCost,
                                CastFace::Normal,
                                sorcery,
                                false,
                            )
                            && emit(Action::AnnounceCounterGraveyard { card })
                        {
                            return true;
                        }
                        if !obj.card.is_land()
                            && self.has_graveyard_cast(actor, card, GraveyardCastKind::Cast)
                        {
                            for flash_surcharge in [false, true] {
                                if self.permitted_cast_available(
                                    actor,
                                    card,
                                    CastMethod::Normal,
                                    CastFace::Normal,
                                    sorcery,
                                    flash_surcharge,
                                ) && emit(if flash_surcharge {
                                    Action::AnnounceGraveyardFlashSurcharge { card }
                                } else {
                                    Action::AnnounceCast { card }
                                }) {
                                    return true;
                                }
                            }
                        }
                    }
                    if obj.zone == Zone::Graveyard
                        && !nonhand_casting_prohibited
                        && self.visit_granted_flashback_casts(actor, card, sorcery, true, &mut emit)
                    {
                        return true;
                    }
                    if !nonhand_casting_prohibited
                        && obj.zone == Zone::Graveyard
                        && self.has_graveyard_cast(actor, card, GraveyardCastKind::Harmonize)
                    {
                        for face in CastFace::choices(obj.card) {
                            if self.permitted_cast_available(
                                actor,
                                card,
                                CastMethod::GrantedHarmonize,
                                face,
                                sorcery,
                                false,
                            ) && emit(Action::AnnounceGrantedHarmonize { card, face })
                            {
                                return true;
                            }
                        }
                    }
                    if obj.zone == Zone::Graveyard
                        && obj.card.harmonize_cost().is_some()
                        && self.permitted_cast_available(
                            actor,
                            card,
                            CastMethod::Harmonize,
                            CastFace::Normal,
                            sorcery,
                            false,
                        )
                        && emit(Action::AnnounceHarmonize { card })
                    {
                        return true;
                    }
                    if !front_allowed {
                        continue;
                    }
                    if let Some(definition) = obj.card.prototype()
                        && self.ordinary_cast_face_origin_allowed(
                            actor,
                            card,
                            CastFace::Prototype,
                            definition,
                        )
                    {
                        for flash_surcharge in [false, true] {
                            if self.permitted_cast_available(
                                actor,
                                card,
                                CastMethod::Normal,
                                CastFace::Prototype,
                                sorcery,
                                flash_surcharge,
                            ) && emit(Action::AnnouncePrototype {
                                card,
                                flash_surcharge,
                            }) {
                                return true;
                            }
                        }
                    }
                    if obj.card.split_faces().is_some() {
                        if self.visit_split_casts(actor, card, sorcery, &mut emit) {
                            return true;
                        }
                        continue;
                    }
                    if obj.card.room().is_some() {
                        if self.visit_room_casts(actor, card, sorcery, &mut emit) {
                            return true;
                        }
                        continue;
                    }
                    let flashback = self.self_flashback_available(actor, card);
                    if flashback && obj.card.flashback_additional().is_some() {
                        if self.permitted_cast_available(
                            actor,
                            card,
                            CastMethod::Flashback,
                            CastFace::Normal,
                            sorcery,
                            false,
                        ) && emit(Action::AnnounceFlashback { card })
                        {
                            return true;
                        }
                        continue;
                    }
                    let exile = obj.zone == Zone::Exile
                        && (self.can_cast_exiled_face(actor, card, CastFace::Normal, obj.card)
                            || (obj.card.is_land() && self.can_play_exiled_land(actor, card)));
                    let library = self.can_cast_library_top(actor, card)
                        || (obj.zone == Zone::Library && self.can_play_static_land(actor, card));
                    let graveyard_land = obj.card.is_land()
                        && (self.has_graveyard_cast(actor, card, GraveyardCastKind::Play)
                            || (obj.zone == Zone::Graveyard
                                && self.can_play_static_land(actor, card)));
                    if (obj.zone != Zone::Hand
                        && !flashback
                        && !exile
                        && !library
                        && !graveyard_land)
                        || obj.is_token()
                    {
                        continue;
                    }
                    if obj.card.is_land() {
                        if obj.zone == Zone::Exile && !self.can_play_exiled_land(actor, card) {
                            continue;
                        }
                        if sorcery
                            && self.land_play_available(actor)
                            && emit(Action::PlayLand { card })
                        {
                            return true;
                        }
                        continue;
                    }
                    if self.spell_origin_prohibited(actor, card, obj.card)
                        || !self.spell_creature_type_limit_allows(actor, obj.card, || {
                            subtypes::initial_subtypes(self, card)
                        })
                    {
                        continue;
                    }
                    // CR 702.62 checks whether the spell could begin to be cast.
                    // Only restrictions and timing apply before targeting and costing.
                    if obj.zone == Zone::Hand
                        && obj.owner == actor
                        && obj.is_card()
                        && let Some(spec) = obj.card.suspend_cost()
                        && self
                            .spell_cast_timing(
                                actor,
                                self.object_ref(card),
                                obj.card,
                                sorcery,
                                false,
                                &[],
                            )
                            .available()
                        && self.plot_payment_fundable(self.suspend_request(
                            actor,
                            self.object_ref(card),
                            spec,
                        ))
                        && emit(Action::AnnounceSuspend {
                            object: self.object_ref(card),
                        })
                    {
                        return true;
                    }
                    if obj.card.flash_surcharge().is_some()
                        && self.flash_surcharge_cast_fundable(actor, card, flashback)
                        && emit(Action::AnnounceFlashSurcharge { card })
                    {
                        return true;
                    }
                    if obj.card.behold_cast().is_some()
                        || !sorcery && obj.card.as_though_flash_maximum_x().is_some()
                        || obj.card.has_phyrexian_spell_cost()
                        || obj.card.spectacle_cost().is_some()
                        || obj.card.spell_nonmana_x()
                        || obj.card.waterbend_additional().is_some()
                        || obj.card.explicit_additional_mana().is_some()
                        || obj.card.modal_material_cost().is_some()
                        || obj.card.has_kicker()
                        || obj.card.bargain_targets().is_some()
                        || self.cast_requires_target_payment(actor, obj.card)
                        || self.library_counter_choice_available(actor, card)
                        || self.has_defiler_offer(actor, card, obj.card)
                    {
                        let method = if flashback {
                            CastMethod::Flashback
                        } else {
                            CastMethod::Normal
                        };
                        if self.permitted_cast_available(
                            actor,
                            card,
                            method,
                            CastFace::Normal,
                            sorcery,
                            false,
                        ) && emit(if flashback {
                            Action::AnnounceFlashback { card }
                        } else if exile {
                            Action::AnnounceExile { card }
                        } else {
                            Action::AnnounceCast { card }
                        }) {
                            return true;
                        }
                        continue;
                    }
                    if !sorcery
                        && !obj.card.is_instant()
                        && !self.keywords(card).contains(Keywords::FLASH)
                        && !self.cast_timing_granted(actor, self.object_ref(card), obj.card)
                    {
                        continue;
                    }
                    let completable = match obj.card.effect() {
                        Effect::Modal(modes) => {
                            self.any_cast_mode(actor, self.object_ref(card), modes, |_| true)
                        }
                        Effect::Spell(spec, _) | Effect::Aura(spec) => {
                            self.cast_targets_available(spec, actor, self.object_ref(card))
                                || obj.card.gift().is_some_and(|gift| {
                                    self.cast_targets_available(
                                        gift.promised_targets,
                                        actor,
                                        self.object_ref(card),
                                    )
                                })
                                || obj
                                    .card
                                    .teamwork()
                                    .and_then(|s| s.paid_targets)
                                    .is_some_and(|plan| {
                                        self.cast_targets_available(
                                            plan,
                                            actor,
                                            self.object_ref(card),
                                        )
                                    })
                        }
                        _ => true,
                    };
                    if obj.card.x_symbols() > 0 {
                        // The currently typed printed flashback costs are fixed mana costs.
                        // Their alternative cost has no X, so the spell's declared X is zero.
                        if flashback {
                            if completable
                                && self.permitted_cast_available(
                                    actor,
                                    card,
                                    CastMethod::Flashback,
                                    CastFace::Normal,
                                    sorcery,
                                    false,
                                )
                                && emit(Action::AnnounceFlashback { card })
                            {
                                return true;
                            }
                            continue;
                        }
                        if completable
                            && !self.scalar_x_intervals(actor, card).is_empty()
                            && emit(if exile {
                                Action::AnnounceExile { card }
                            } else {
                                Action::AnnounceCast { card }
                            })
                        {
                            return true;
                        }
                        continue;
                    }
                    let target_cost = obj.card.has_target_cost_modifier();
                    let costs = if flashback {
                        obj.card.flashback_cost_options()
                    } else {
                        obj.card.cost_options()
                    };
                    let impending_cost = (!flashback)
                        .then(|| obj.card.impending_spec().map(|spec| spec.cost))
                        .flatten();
                    let costs = costs.chain(impending_cost);
                    let purpose = std::cell::LazyCell::new(|| {
                        self.spell_mana_purpose_for_card(actor, card, obj.card)
                    });
                    let reduction = if completable {
                        let has_generic = costs.clone().any(|cost| cost.generic != 0);
                        self.direct_spell_reduction(actor, card, has_generic)
                    } else {
                        Default::default()
                    };
                    if completable {
                        let can_fund = costs.into_iter().any(|cost| {
                            if !self.spell_cost_option_available(actor, card, cost) {
                                return false;
                            }
                            if obj.card.blight().is_some() {
                                return self.blight_initial_fundable(actor, card, cost);
                            }
                            if obj.card.teamwork().is_some() {
                                return self.teamwork_initial_fundable(actor, card, cost);
                            }
                            if obj.card.tiered_costs().is_some() {
                                return self.tiered_initial_fundable(actor, card, cost);
                            }
                            if target_cost {
                                return self.initial_target_cost_fundable(actor, card, cost);
                            }
                            if obj.card.collect_evidence_cost().is_some() {
                                return self.evidence_cast_fundable(actor, card, cost, false)
                                    || self.evidence_cast_fundable(actor, card, cost, true);
                            }
                            if obj.card.has_bargain() {
                                return self.initial_bargain_fundable(actor, card, cost);
                            }
                            // Keep the full cost and payment checks for special casts.
                            let exile = self.exile_cast_modifiers(actor, card);
                            if self.spell_generic_tax(actor, card, self.effective_spell_card(card))
                                != 0
                                || self.foreign_stash(actor, card)
                                || (obj.zone == Zone::Library
                                    && (cast_origins::foreign_library_top(self, actor, card)
                                        || inherited_activations::has_provider(self)))
                                || exile.any_type
                                || exile.any_color
                                || self.opposing_ice_exile(actor, card)
                                || self.copy_recipe(self.object_ref(card)).is_some()
                                || convoke::potential(self, obj.card, obj.zone == Zone::Exile)
                                || improvise::potential(self, obj.card)
                                || delve::potential(self, obj.card)
                                || obj.card.additional_cost().is_some()
                            {
                                return self.spell_can_fund(actor, card, cost);
                            }
                            let key = SpellFundingKey {
                                cost: reduction.apply_to_printed(cost),
                                purpose: *purpose,
                            };
                            if let Some((_, result)) = legality_work::rows(&spell_funding_cache)
                                .iter()
                                .find(|(cached, _)| *cached == key)
                            {
                                return *result;
                            }
                            let result = self.can_fund_for(
                                FundingGoal {
                                    reserve: None,
                                    actor,
                                    required: key.cost.colored,
                                    generic: key.cost.generic,
                                    source: None,
                                },
                                key.purpose,
                            );
                            if spell_funding_cache.len() < 64 {
                                spell_funding_cache.push((key, result));
                            }
                            result
                        });
                        if can_fund
                            && emit(if flashback {
                                Action::AnnounceFlashback { card }
                            } else if exile {
                                Action::AnnounceExile { card }
                            } else {
                                Action::AnnounceCast { card }
                            })
                        {
                            return true;
                        }
                    }
                    if self.cave_payment_requires_announcement(actor, obj.card)
                        || impending_cost.is_some()
                    {
                        continue;
                    }
                    let requested_payment = match proposed {
                        None => None,
                        Some(Action::Cast { payment, .. } | Action::BeginCast { payment, .. }) => {
                            Some(*payment)
                        }
                        Some(_) => continue,
                    };
                    let purpose = *purpose;
                    // Generate the union of candidate payments here. The exact
                    // route is checked by mana_action_payable before emission.
                    let pool_purpose = if !self.mana_lots(actor).is_empty()
                        && obj.card.cost_options().any(|cost| cost.colored[5] != 0)
                    {
                        purpose.with_colorless_cost(true)
                    } else {
                        purpose
                    };
                    let pool = self.available_mana(actor, pool_purpose);
                    let payment_cost = |cost: ManaCost| {
                        let adjusted = cast_origins::payment_requirements(
                            self,
                            actor,
                            purpose,
                            cost.colored,
                            cost.generic,
                        );
                        (adjusted.required, adjusted.generic)
                    };
                    if target_cost
                        && self.spell_generic_tax(actor, card, self.effective_spell_card(card)) == 0
                        && obj.zone == Zone::Hand
                        && obj.card.offspring_cost().is_none()
                        && !obj.card.has_kicker()
                        && obj.card.gift().is_none()
                        && obj.card.collect_evidence_cost().is_none()
                        && !self.has_casualty(actor, obj.card)
                        && !self.has_conspire(actor, obj.card)
                        && !obj.card.has_bargain()
                        && obj.card.additional_cost().is_none()
                        && obj.card.blight().is_none()
                    {
                        let plan = match obj.card.effect() {
                            Effect::Spell(plan, _) | Effect::Aura(plan) => Some(plan),
                            _ => None,
                        };
                        if let Some(spec) = plan.and_then(|p| p.single()).filter(|s| s.max <= 1) {
                            let mut done = false;
                            let mut offer = |target: Option<Target>| {
                                if proposed.is_some_and(
                                    |a| !matches!(a, Action::Cast {target:t,..} if *t==target),
                                ) {
                                    return false;
                                }
                                let mut rows = PaymentRows::new(pool, requested_payment);
                                let bound = target.map(|t| self.bind_target(t));
                                let targets = bound.as_slice();
                                let routes = self
                                    .direct_cast_routes(actor, card, targets, purpose, reduction);
                                for base in obj.card.cost_options() {
                                    let Some(total) =
                                        self.target_spell_cost(actor, card, base, targets)
                                    else {
                                        continue;
                                    };
                                    let (required, generic) = payment_cost(total);
                                    done = rows.visit(required, generic, |payment| {
                                        routes.as_ref().is_none_or(|r| r.choice(payment).is_some())
                                            && emit(Action::Cast {
                                                card,
                                                target,
                                                payment,
                                            })
                                    });
                                    if done {
                                        break;
                                    }
                                }
                                done
                            };
                            if spec.min == 0 && offer(None) {
                                return true;
                            }
                            if spec.max > 0
                                && self.visit_cast_targets(
                                    spec.rule,
                                    actor,
                                    self.object_ref(card),
                                    obj.card,
                                    |t| offer(Some(t)),
                                )
                            {
                                return true;
                            }
                        }
                    }
                    if flashback
                        || exile
                        || self.spell_generic_tax(actor, card, self.effective_spell_card(card)) != 0
                        || target_cost
                        || obj.card.offspring_cost().is_some()
                        || obj.card.teamwork().is_some()
                        || obj.card.has_kicker()
                        || obj.card.gift().is_some()
                        || obj.card.collect_evidence_cost().is_some()
                        || convoke::potential(self, obj.card, obj.zone == Zone::Exile)
                        || improvise::potential(self, obj.card)
                        || self.has_casualty(actor, obj.card)
                        || self.has_conspire(actor, obj.card)
                        || obj.card.has_bargain()
                        || obj.card.additional_cost().is_some()
                        || obj.card.blight().is_some()
                        || obj.card.cost_alternative_guard().is_some()
                        || matches!(obj.card.effect(), Effect::Modal(_))
                    {
                        // Modal spells use the staged path: mode, targets, payment.
                        continue;
                    }
                    let routes = self.direct_cast_routes(actor, card, &[], purpose, reduction);
                    let mut rows = PaymentRows::new(pool, requested_payment);
                    for cost in obj.card.cost_options() {
                        let (required, generic) = payment_cost(reduction.apply_to_printed(cost));
                        if rows.visit(required, generic, |payment| {
                            // A payment shared by normal and alternative casts
                            // needs the explicit AnnounceCast choice above.
                            if routes.as_ref().is_some_and(|r| r.choice(payment).is_none()) {
                                return false;
                            }
                            let plan = match obj.card.effect() {
                                Effect::Spell(plan, _) | Effect::Aura(plan) => plan,
                                _ => TargetPlan::NONE,
                            };
                            let Some(spec) = plan.single() else {
                                return self.cast_targets_available(
                                    plan,
                                    actor,
                                    self.object_ref(card),
                                ) && emit(Action::BeginCast { card, payment });
                            };
                            let source = self.object_ref(card);
                            if spec.max > 1 {
                                return self.cast_targets_available(plan, actor, source)
                                    && emit(Action::BeginCast { card, payment });
                            }
                            (spec.min == 0
                                && emit(Action::Cast {
                                    card,
                                    target: None,
                                    payment,
                                }))
                                || (spec.max > 0
                                    && self.visit_cast_targets(
                                        spec.rule,
                                        actor,
                                        source,
                                        obj.card,
                                        |target| {
                                            emit(Action::Cast {
                                                card,
                                                target: Some(target),
                                                payment,
                                            })
                                        },
                                    ))
                        }) {
                            return true;
                        }
                    }
                }
            }
            Pending::Attackers => {
                if proposed.is_none_or(|a| matches!(a, Action::FinishAttackers))
                    && self.attack_declaration_complete(actor)
                    && self.attack_declaration_fundable(actor)
                    && emit(Action::FinishAttackers)
                {
                    return true;
                }
                if proposed.is_none_or(|a| matches!(a, Action::CancelAttackDeclaration))
                    && !s.selected_attackers.is_empty()
                    && (self.manual_combat()
                        || !self.attack_declaration_has_company(&s.selected_attackers)
                        || self.has_global_attack_requirement(actor)
                        || self.has_player_attack_requirements(actor)
                        || self.defender_attack_requirements(actor) != 0
                        || self.has_attack_tax_provider()
                        || self.has_planeswalker_attack_limit_provider())
                    && emit(Action::CancelAttackDeclaration)
                {
                    return true;
                }
                return self.visit_attack_pairs(actor, proposed, skip, emit);
            }
            Pending::AttackExert { .. } => {
                self.attack_exert_choice_view().or_rollback("attack exert");
                return emit(Action::ChooseAttackExert { exert: false })
                    || emit(Action::ChooseAttackExert { exert: true });
            }
            Pending::Enlist { player } => {
                if self.visit_enlist_actions(player, proposed, partial, &mut emit) {
                    return true;
                }
            }
            Pending::AttackPayment { .. } | Pending::BlockPayment { .. } => {
                if self.visit_combat_tax_payment(proposed, partial, &mut emit) {
                    return true;
                }
            }
            Pending::Blockers => {
                // The defending player alone can opt into paying for their blockers.
                let defender = self.state.active.other();
                let taxes = self.block_taxes();
                let selected_cost = self.block_declaration_tax(&taxes);
                let mut funding = linear::IdMap::default();
                let mut fundable = |cost: u32| {
                    // An external chooser proposes blocks. Funding can depend
                    // on a private hand ability, so only the defender's later
                    // payment menu may distinguish refusal from inability.
                    if cost == 0 || actor != defender {
                        return true;
                    }
                    let key = u128::from(cost);
                    if let Some(&result) = funding.get(key) {
                        return result;
                    }
                    let result = self.combat_tax_fundable(defender, cost);
                    *funding.entry(key) = result;
                    result
                };
                if self.blocks_complete(&taxes)
                    && fundable(selected_cost)
                    && emit(Action::FinishBlockers)
                {
                    return true;
                }
                if self.can_restart_blocks(&taxes) && emit(Action::CancelBlockDeclaration) {
                    return true;
                }
                let pair = match proposed {
                    Some(Action::Block { blocker, attacker }) => Some((*blocker, *attacker)),
                    Some(_) => return false,
                    None => None,
                };
                return self.visit_block_pairs(
                    pair,
                    &taxes,
                    selected_cost,
                    &mut fundable,
                    skip,
                    emit,
                );
            }
            Pending::Damage => {
                let choice = s.damage_choices.last().or_rollback("damage choice");
                if choice.as_unblocked_available {
                    return [false, true].into_iter().any(|accept| {
                        emit(Action::ChooseDamageAsUnblocked {
                            source: choice.source.reference,
                            accept,
                        })
                    });
                }
                let range = self
                    .damage_assignment_range()
                    .or_rollback("damage assignment range");
                if range.maximum - range.minimum <= 64 {
                    for amount in range.minimum..=range.maximum {
                        if emit(Action::AssignDamage {
                            target: range.target,
                            amount,
                        }) {
                            return true;
                        }
                    }
                } else {
                    let lethal = self
                        .combat_damage_lethal_hint(choice)
                        .clamp(range.minimum, range.maximum);
                    let mut prior = None;
                    for amount in [range.minimum, lethal, range.maximum] {
                        if prior != Some(amount)
                            && emit(Action::AssignDamage {
                                target: range.target,
                                amount,
                            })
                        {
                            return true;
                        }
                        prior = Some(amount);
                    }
                }
            }
            Pending::Explore { .. } => {
                let choice = s
                    .resolving
                    .as_ref()
                    .and_then(|r| r.explore.as_ref())
                    .and_then(|explore| explore.choice.as_ref())
                    .or_rollback("pending explore choice");
                for graveyard in [false, true] {
                    if emit(Action::ChooseExplore {
                        object: choice.revealed.object,
                        graveyard,
                    }) {
                        return true;
                    }
                }
            }
            Pending::Manifest { .. } => {
                let choice = self
                    .state
                    .manifest
                    .as_ref()
                    .or_rollback("manifest")
                    .pending_choice()
                    .or_rollback("pending choice");
                for &object in &choice.candidates {
                    if emit(Action::ChooseManifest { object }) {
                        return true;
                    }
                }
            }
            Pending::BeholdType { .. } => return self.visit_behold_types(proposed, emit),
            Pending::Conspire { .. } => {
                for pay in [false, true] {
                    if self.conspire_intent_fundable(pay) && emit(Action::ChooseConspire { pay }) {
                        return true;
                    }
                }
            }
            Pending::ConspirePayment { .. } => {
                return self.visit_conspire_payments(proposed, skip, &mut emit);
            }
            Pending::Casualty { .. } => {
                for pay in [false, true] {
                    if self.casualty_intent_fundable(pay) && emit(Action::ChooseCasualty { pay }) {
                        return true;
                    }
                }
            }
            Pending::ManaRollback { .. } => {
                return self.visit_mana_rollback_actions(&mut emit);
            }
            Pending::CastCosts { .. } => {
                return self.visit_cast_cost_clauses(&mut emit);
            }
            Pending::CasualtyPayment { .. } => {
                return self.visit_casualty_payments(proposed, &mut emit);
            }
            Pending::Bargain { .. } => {
                if let Some(a) = proposed {
                    let Action::ChooseBargain { sacrifice } = *a else {
                        return false;
                    };
                    return self.bargain_choice_fundable(s.active_announcement(), sacrifice)
                        && emit(a.clone());
                }
                return self.visit_bargain_choices(s.active_announcement(), |sacrifice| {
                    emit(Action::ChooseBargain { sacrifice })
                });
            }
            Pending::CastBehold { .. } => {
                let a = s.active_announcement();
                for pay in [false, true] {
                    if self.behold_intent_fundable(a, pay) && emit(Action::ChooseCastBehold { pay })
                    {
                        return true;
                    }
                }
            }
            Pending::BeholdCost { .. } => {
                for object in self.behold_cost_candidates(proposed) {
                    if emit(Action::ChooseBeholdCost { object }) {
                        return true;
                    }
                }
            }
            Pending::SourceCounterAmount { .. } => {
                if let Some(domain) = self.source_counter_choice() {
                    if let Some(values) = domain.values {
                        for amount in values {
                            if emit(Action::ChooseSourceCounterAmount { amount }) {
                                return true;
                            }
                        }
                    } else if domain.maximum - domain.minimum <= 64 {
                        for amount in domain.minimum..=domain.maximum {
                            if emit(Action::ChooseSourceCounterAmount { amount }) {
                                return true;
                            }
                        }
                    } else if let Some(done) = self
                        .visit_fundable_mana_counter_amounts(None, &mut |amount| {
                            emit(Action::ChooseSourceCounterAmount { amount })
                        })
                    {
                        return done;
                    } else {
                        for amount in [
                            domain.minimum,
                            domain.minimum + (domain.maximum - domain.minimum) / 2,
                            domain.maximum,
                        ] {
                            if emit(Action::ChooseSourceCounterAmount { amount }) {
                                return true;
                            }
                        }
                    }
                }
            }
            Pending::PlayerCounterAmount { maximum, .. } => {
                if let Some(Action::ChoosePlayerCounterAmount { amount }) = proposed {
                    return *amount <= maximum
                        && emit(Action::ChoosePlayerCounterAmount { amount: *amount });
                }
                if maximum <= 64 {
                    for amount in 0..=maximum {
                        if emit(Action::ChoosePlayerCounterAmount { amount }) {
                            return true;
                        }
                    }
                } else {
                    for amount in [0, maximum / 2, maximum] {
                        if emit(Action::ChoosePlayerCounterAmount { amount }) {
                            return true;
                        }
                    }
                }
            }
            Pending::X { .. } | Pending::ResolutionX { .. } | Pending::PlotX { .. } => {
                if matches!(s.pending, Pending::ResolutionX { .. })
                    && self.can_decline_variable_resolution_mana()
                    && emit(Action::DeclineResolutionMana)
                {
                    return true;
                }
                if self.visit_x_actions(&mut emit) {
                    return true;
                }
            }
            Pending::LibraryCastPermission { .. } => {
                if emit(Action::ChooseLibraryCastPermission { with_counter: true })
                    || emit(Action::ChooseLibraryCastPermission {
                        with_counter: false,
                    })
                {
                    return true;
                }
            }
            Pending::Defiler { .. } => {
                let a = s.active_announcement();
                for pay in [false, true] {
                    if self.defiler_choice_fundable(a, pay) && emit(Action::ChooseDefiler { pay }) {
                        return true;
                    }
                }
            }
            Pending::Kicker { .. } => {
                let a = s.active_announcement();
                let card = a
                    .item
                    .source
                    .or_rollback("cost announcement has object source")
                    .card;
                let independent = card.independent_kicker_costs().is_some();
                for slots in card.kicker_selections() {
                    if self.kicker_choice_fundable(a, slots)
                        && emit(if independent {
                            Action::ChooseKickerCosts { slots }
                        } else {
                            Action::ChooseKicker { pay: slots != 0 }
                        })
                    {
                        return true;
                    }
                }
            }
            Pending::WaterbendCost { .. } => {
                let a = s.active_announcement();
                for pay in [false, true] {
                    if self.waterbend_cost_fundable(a, pay)
                        && emit(Action::ChooseWaterbendCost { pay })
                    {
                        return true;
                    }
                }
            }
            Pending::Gift { .. } => {
                let a = s.active_announcement();
                for beneficiary in [None, Some(actor.other())] {
                    if self.gift_choice_fundable(a, beneficiary)
                        && emit(Action::ChooseGift { beneficiary })
                    {
                        return true;
                    }
                }
            }
            Pending::Offspring { player: _ } => {
                let a = s.active_announcement();
                for pay in [false, true] {
                    if self.offspring_choice_fundable(a, pay)
                        && emit(Action::ChooseOffspring { pay })
                    {
                        return true;
                    }
                }
            }
            Pending::SpellCost { player: _ } | Pending::ActivationCost { player: _ } => {
                let a = s.active_announcement();
                if let Some(costs) = &a.spell_order_costs {
                    return costs.iter().any(|cost| {
                        emit(Action::ChooseSpellReductionOrder {
                            generic: cost.generic,
                        })
                    });
                }
                for (index, _) in a.cost_choices().enumerate() {
                    if self.announcement_cost_choice_fundable(a, index)
                        && emit(if a.item.kind == StackKind::Spell {
                            Action::ChooseSpellCost { cost: index as u16 }
                        } else {
                            Action::ChooseActivationCost { cost: index as u16 }
                        })
                    {
                        return true;
                    }
                }
            }
            Pending::Modes { .. } => {
                let item = &s.active_announcement().item;
                let modes = item.modes().or_rollback("modal announcement");
                for (index, _) in modes.iter().enumerate() {
                    if self.mode_choice_fundable(s.active_announcement(), index)
                        && emit(Action::ChooseMode { mode: index as u16 })
                    {
                        return true;
                    }
                }
            }
            Pending::TargetAmount { .. } => {
                let choice = self
                    .target_amount_choice()
                    .or_rollback("target amount choice");
                if choice.maximum - choice.minimum <= 64 {
                    for amount in choice.minimum..=choice.maximum {
                        if emit(Action::AllocateTargetAmount { amount }) {
                            return true;
                        }
                    }
                } else {
                    for amount in [
                        choice.minimum,
                        choice.minimum + (choice.maximum - choice.minimum) / 2,
                        choice.maximum,
                    ] {
                        if emit(Action::AllocateTargetAmount { amount }) {
                            return true;
                        }
                    }
                }
            }
            Pending::Retarget { .. } => return self.visit_retarget_actions(proposed, &mut emit),
            Pending::SpellCopyOrder { .. } => {
                for copy in self.spell_copy_order() {
                    if emit(Action::ChooseSpellCopyOrder {
                        original: copy.original,
                    }) {
                        return true;
                    }
                }
            }
            Pending::Targets { .. } => {
                let announcement = s.active_announcement();
                let requested = match proposed {
                    None | Some(Action::FinishTargets) => None,
                    Some(
                        Action::ChooseTarget { target }
                        | Action::ChooseTargetCardType { target, .. }
                        | Action::ChooseTargetColor { target, .. },
                    ) => Some(*target),
                    _ => return false,
                };
                if matches!(requested, Some(Target::Card(id)|Target::Spell(id)) if id as usize >= s.objects.len())
                {
                    return false;
                }
                let mut count = 0;
                let mut taken = linear::IdSet::default();
                let mut used = 0u16;
                let slots = announcement.item.target_type_slots.as_deref();
                for (i, bound) in legality_work::rows(&announcement.item.targets)
                    .iter()
                    .enumerate()
                {
                    if bound.group == announcement.group {
                        count += 1;
                        taken.insert(linear::target(bound.target));
                        if let Some(slot) = slots.and_then(|s| s.get(i)) {
                            used |= *slot;
                        }
                    }
                }
                let pairs = self.disjoint_announcement_pools(announcement);
                let remaining_power = self.target_power_remaining(announcement);
                let price_targets = self.prepare_target_pricing(announcement, None, None, None);
                // The target plan supplies the minimum even for a positive division.
                if requested.is_none()
                    && count >= usize::from(announcement.spec.min)
                    && remaining_power.is_none_or(|left| left >= 0)
                    && self
                        .exact_x_targets(&announcement.item, announcement.group)
                        .is_none_or(|required| count == required)
                    && pairs.iter().all(|pair| pair.fits(None))
                    && self.exact_x_targets_fundable(announcement, None, true)
                    && price_targets(None, true)
                    && emit(Action::FinishTargets)
                {
                    return true;
                }
                if count < announcement.spec.max && (proposed.is_none() || requested.is_some()) {
                    let Some(eligible) =
                        self.next_targets(announcement, count, &taken, remaining_power)
                    else {
                        return false;
                    };
                    return self.visit_requested_item_targets(
                        &announcement.item,
                        announcement.spec.rule,
                        requested,
                        |target| {
                            if !eligible(target)
                                || !legality_work::rows(&pairs)
                                    .iter()
                                    .all(|pair| pair.fits(Some((announcement.group, target))))
                            {
                                return false;
                            }
                            if let Some(mask) =
                                self.target_slot_mask(announcement.spec.rule, target)
                            {
                                if !price_targets(Some(target), false) {
                                    return false;
                                }
                                let color_slots = announcement.spec.rule.group_constraint()
                                    == Some(TargetGroupConstraint::DistinctColorSlots);
                                let mut available = mask & !used;
                                while available != 0 {
                                    let index = available.trailing_zeros();
                                    let slot = 1u16 << index;
                                    available &= !slot;
                                    let action = if color_slots {
                                        Action::ChooseTargetColor {
                                            target,
                                            color: ChoiceColor::ALL[index as usize],
                                        }
                                    } else {
                                        Action::ChooseTargetCardType {
                                            target,
                                            type_mask: slot,
                                        }
                                    };
                                    if emit(action) {
                                        return true;
                                    }
                                }
                                return false;
                            }
                            price_targets(Some(target), false)
                                && emit(Action::ChooseTarget { target })
                        },
                    );
                }
            }
            Pending::ConniveOrder { player } => {
                for conniver in &s
                    .active_resolution()
                    .connive
                    .as_ref()
                    .or_rollback("connive")
                    .remaining
                {
                    if conniver.controller == player
                        && emit(Action::ChooseConniver {
                            object: conniver.object,
                        })
                    {
                        return true;
                    }
                }
            }
            Pending::MilledSelection { .. } => {
                if self.can_finish_milled_selection() && emit(Action::FinishMilledSelection) {
                    return true;
                }
                for object in self.milled_candidates() {
                    if emit(Action::SelectMilled { object }) {
                        return true;
                    }
                }
            }
            Pending::HandCardChoice { .. } => {
                return self.visit_hand_card_choices(proposed, &mut emit);
            }
            Pending::RevealedDiscard {
                victim,
                excluded_kinds,
                minimum,
                maximum,
                ..
            } => {
                for (id, object) in s.objects.iter().enumerate() {
                    if object.zone == Zone::Hand
                        && object.owner == victim
                        && object.is_card()
                        && self.revealed_discard_eligible(
                            id as CardId,
                            excluded_kinds,
                            minimum,
                            maximum,
                        )
                        && emit(Action::ChooseRevealedDiscard {
                            object: self.object_ref(id as CardId),
                        })
                    {
                        return true;
                    }
                }
            }
            Pending::RecoverMilled { player, filter } => {
                if emit(Action::RecoverMilled { object: None }) {
                    return true;
                }
                for object in self.recovery_candidates(player, filter) {
                    if emit(Action::RecoverMilled {
                        object: Some(object),
                    }) {
                        return true;
                    }
                }
            }
            Pending::EffectSearch { player } => {
                let choice = s.active_resolution().search.as_ref().or_rollback("search");
                if choice.destination_pending {
                    for destination in choice.destinations(self, player) {
                        if emit(Action::ChooseSearchDestination { destination }) {
                            return true;
                        }
                    }
                } else if let Some(selected) = &choice.distributed {
                    let distributed = linear::card_ids(selected);
                    if let Some(cohort) = &choice.partition_cohort {
                        let to_hand = choice.partitions_to_hand();
                        let searcher = choice.partition_searcher(player);
                        let mut has_candidate = false;
                        for &object in cohort.iter() {
                            if choice.exact_partition_card(self, searcher, object)
                                && !distributed.contains(object.card)
                            {
                                has_candidate = true;
                                let action = if to_hand {
                                    Action::ChooseSearchHand { object }
                                } else {
                                    Action::ChooseSearchShuffle { object }
                                };
                                if emit(action) {
                                    return true;
                                }
                            }
                        }
                        return to_hand && !has_candidate && emit(Action::FinishSearch);
                    }
                    for &card in &choice.selected {
                        let action = match choice.spec.destination {
                            crate::SearchDestination::BattlefieldAndOpponentChosenGraveyard {
                                ..
                            } => Action::ChooseSearchGraveyard { card },
                            _ => Action::ChooseSearchBattlefield { card },
                        };
                        if !distributed.contains(card) && emit(action) {
                            return true;
                        }
                    }
                } else {
                    let selected = u64::try_from(choice.selected.len()).capacity("search length");
                    if choice.can_finish(self, player, selected) && emit(Action::FinishSearch) {
                        return true;
                    }
                    if selected < choice.spec.maximum {
                        let available = choice.remaining_cards(self, player);
                        for card in choice.searchable_cards(self, player) {
                            if s.objects[card as usize].is_card()
                                && available(card)
                                && choice.colors_allow(self, card)
                                && emit(Action::ChooseSearch { card })
                            {
                                return true;
                            }
                        }
                    }
                }
            }
            Pending::EquipmentAttachment { player } => {
                return self.visit_return_attachment_actions(player, proposed, emit);
            }
            Pending::EffectLibrarySelection { .. } => {
                let f = s
                    .active_resolution()
                    .selection
                    .as_ref()
                    .or_rollback("selection");
                if f.ordering {
                    if matches!(
                        f.spec.remainder,
                        crate::cards::LibraryRemainder::OptionalGraveyard
                            | crate::cards::LibraryRemainder::OptionalBottom
                    ) && emit(Action::FinishLibrarySelection)
                    {
                        return true;
                    }
                    for r in &f.remaining {
                        if emit(Action::OrderLibraryBottom { card: r.card }) {
                            return true;
                        }
                    }
                } else {
                    if (f.random || f.selected.len() >= f.minimum)
                        && emit(Action::FinishLibrarySelection)
                    {
                        return true;
                    }
                    if !f.random && f.selected.len() < f.maximum {
                        for r in self.library_candidates(f) {
                            if emit(Action::SelectLibrary { card: r.card }) {
                                return true;
                            }
                        }
                    }
                }
            }
            Pending::EffectLibrary { .. } => {
                let choice = s
                    .active_resolution()
                    .library
                    .as_ref()
                    .or_rollback("library");
                for &card in &choice.remaining {
                    for destination in [
                        LibraryDestination::Top,
                        if choice.surveil() {
                            LibraryDestination::Graveyard
                        } else {
                            LibraryDestination::Bottom
                        },
                    ] {
                        if emit(Action::ArrangeLibrary { card, destination }) {
                            return true;
                        }
                    }
                }
            }
            Pending::OrderTriggers { player } => {
                let observers = s.ordering_triggers.iter().all(SpellView::observes_trigger);
                for item in &s.ordering_triggers {
                    if item.controller == player
                        && item.observes_trigger() == observers
                        && emit(Action::PutTrigger { id: item.id })
                    {
                        return true;
                    }
                }
            }
            Pending::UntapStepSelection(ref choice) => {
                let selected = linear::IdSet::objects(&choice.selected);
                for &object in &choice.candidates {
                    if !selected.contains(linear::identity(Some(object)))
                        && emit(Action::ChooseEffectObject { object })
                    {
                        return true;
                    }
                }
            }
            Pending::EffectOptional { .. }
            | Pending::GuessManaValue { .. }
            | Pending::SurveilIncrease { .. }
            | Pending::SpendTurnSkip { .. }
            | Pending::UntapStepChoice(_) => {
                if emit(Action::ChooseOptional { accept: true })
                    || emit(Action::ChooseOptional { accept: false })
                {
                    return true;
                }
            }
            Pending::Terminal => {}
        }
        false
    }

    fn apply_legal(&mut self, actor: Player, action: Action) -> Result<(), Error> {
        if let Action::AnnounceSourceGraveyard {
            source, play_kind, ..
        } = &action
            && !play_kind.consumed_on_cast_commit()
        {
            self.use_source_play(actor, *source, *play_kind);
        }
        if let Action::PlayGraveyardPermanent {
            permission,
            permanent_type,
            ..
        }
        | Action::AnnounceGraveyardBack {
            permission,
            permanent_type,
            ..
        }
        | Action::AnnounceGraveyardRoom {
            permission,
            permanent_type,
            ..
        }
        | Action::AnnounceFreeGraveyardPermanent {
            permission,
            permanent_type,
            ..
        }
        | Action::AnnounceDisguiseGraveyard {
            permission,
            permanent_type,
            ..
        }
        | Action::AnnounceMorphGraveyard {
            permission,
            permanent_type,
            ..
        } = &action
            && *permanent_type != PermanentType::Land
        {
            self.consume_graveyard_type(*permission, *permanent_type);
        }
        match action {
            Action::SelectOutsideSourcePlay { source, selection } => {
                self.select_outside_source_play(actor, Some(source), selection);
            }
            Action::SelectGrantedOutsidePlay { selection } => {
                self.select_outside_source_play(actor, None, selection);
            }
            Action::CancelOutsideSourcePlay => self.cancel_outside_source_play(),
            Action::AnnounceExiledCopyGrant { source } => {
                self.announce_exiled_copy_grant(actor, source);
            }
            Action::AnnounceSelectedOutsidePermanent {
                face,
                flash_surcharge,
            }
            | Action::AnnounceSelectedOutsideSpell {
                face,
                flash_surcharge,
            } => {
                let card = self.commit_outside_source_play();
                let mut item = self.cast_item(actor, card, [0; 6]);
                self.set_cast_face(&mut item, face);
                item.cast
                    .as_mut()
                    .ok_or(Error::InvalidState("cast record"))?
                    .flash_surcharge = flash_surcharge;
                self.open_payment_announcement(item, Counters::default(), None);
            }
            Action::ChooseLegendarySearchZones { library, outside } => {
                self.choose_legendary_search_zones(library, outside);
            }
            Action::ChooseLegendaryFound { index } => self.choose_legendary_found(index),
            Action::ChooseOutsideCard { index }
                if matches!(self.state.pending, Pending::LegendarySplitSearch { .. }) =>
            {
                self.choose_legendary_outside_card(index);
            }
            Action::ChooseOutsideCard { index } => {
                self.choose_outside_card(outside_choices::Selection::Pool(index))
            }
            Action::ChooseOutsideBasic { card } => {
                self.choose_outside_card(outside_choices::Selection::Basic(card))
            }
            Action::CancelOutsideCard => self.cancel_outside_card(),
            Action::DeclineOutsideCards => self.decline_outside_cards(),
            Action::ChooseOutsideRevealed { index } => self.choose_outside_revealed(index),
            Action::ChooseOutsideEntryReplacement { source, ability } => {
                self.choose_outside_provider(source, ability)
            }
            Action::ChooseOutsideSelfReplacement { effect } => self.choose_outside_self(effect),
            Action::ChooseZoneReplacement { effect } => self.choose_zone_replacement(effect)?,
            Action::OrderDiscardedLibraryTop { object } => {
                self.choose_discard_library_order(object)?
            }
            Action::ChooseManaExpiryReplacement { color } => {
                self.choose_mana_expiry_replacement(color.index())?
            }
            Action::ChooseColorlessManaExpiryReplacement => {
                self.choose_mana_expiry_replacement(ChoiceColor::ALL.len())?
            }
            Action::ChooseMeldOrder { first } => self.choose_meld_order(first)?,
            Action::ChooseMergeOrder { first } => self.choose_meld_order(first)?,
            Action::ChooseMutationPlacement { on_top } => self.merge_mutating_spell(on_top),
            Action::ChooseDrawReplacement { source } => self.choose_draw_replacement(source),
            Action::ChooseEmptyHandDrawReplacement { source } => {
                self.choose_draw_change(miracle::DrawChange::EmptyHand(source));
            }
            Action::ChooseDrawRedirect { source } => {
                self.choose_draw_change(miracle::DrawChange::Redirect(source));
            }
            Action::ChooseDrawExileReplacement { source } => {
                self.choose_draw_substitution(miracle::DrawSubstitution::Next(source));
            }
            Action::ChoosePersistentDrawExile { source, amount } => {
                self.choose_draw_substitution(miracle::DrawSubstitution::Each { source, amount });
            }
            Action::ChooseFaceDownDrawExile { source } => {
                self.choose_draw_substitution(miracle::DrawSubstitution::LinkedFaceDown(source));
            }
            Action::ChooseDrawLookReplacement { source } => {
                self.choose_draw_substitution(miracle::DrawSubstitution::Look(source));
            }
            Action::ChooseCyclingDrawExile { source, kinds } => {
                self.choose_draw_substitution(miracle::DrawSubstitution::Cycling { source, kinds });
            }
            Action::ChooseSkipEmptyDrawReplacement { .. } => {
                self.choose_skip_empty_draw_replacement();
            }
            Action::ChooseWinEmptyDrawReplacement { source } => {
                self.choose_win_empty_draw_replacement(source);
            }
            Action::ChooseGameLossReplacement { source } => self.choose_game_loss_source(source)?,
            Action::ChooseGameLossDestination { exile } => {
                self.choose_game_loss_destination(exile)?
            }
            Action::ChooseReplacement { source, ability } => {
                if matches!(
                    self.state.pending,
                    Pending::ManaProductionReplacement { .. }
                ) {
                    self.choose_tap_production_replacement(source, ability);
                } else if matches!(
                    self.state.pending,
                    Pending::LifeGainReplacement { .. } | Pending::LifeLossReplacement { .. }
                ) {
                    self.choose_life_replacement(source, ability)?;
                } else {
                    self.choose_replacement(source, ability);
                }
            }
            Action::ChooseResolvedDamageReplacement { effect } => {
                self.choose_resolved_damage_replacement(effect)
            }
            Action::ChooseResolvedTokenReplacement { effect } => {
                self.choose_resolved_token_replacement(effect)
            }
            Action::ChooseResolvedCounterReplacement { effect } => {
                self.choose_resolved_counter_replacement(effect);
            }
            Action::ChooseSelfCounterReplacement { effect } => {
                self.choose_self_counter_replacement(effect)
            }
            Action::ChooseDamagePrevention { source, prevention } => {
                self.choose_damage_prevention(source, prevention)
            }
            Action::ChooseDamageEvent { index } => self.choose_damage_event(index),
            Action::ChooseDamageSource { source } => {
                self.finish_source_prevention_choice(DamageSourceRef::Object(source))
            }
            Action::ChooseStackDamageSource { id } => self
                .finish_source_prevention_choice(DamageSourceRef::StackObject { stack_object: id }),
            Action::ChooseCreatedToken { object } => self.choose_created_token(object),
            Action::ChooseCopiedSagaLore { object, amount } => {
                self.choose_copied_saga_lore(object, amount)
            }
            Action::ChooseLibraryDestination {
                object,
                destination,
            } => self.choose_library_destination(object, destination),
            Action::ChooseManaValueParity { parity } => self.choose_mana_value_parity(parity),
            Action::ChooseLinkedExile { object } => self.choose_linked_exile(object),
            Action::ChooseForageRoute { route } => self.choose_forage_route(route),
            Action::ChooseForage { object } => self.choose_forage(object),
            Action::DeclineForage => self.decline_forage(),
            Action::ChooseConniver { object } => {
                self.choose_conniver(object);
                self.try_run_program().map_err(Error::InvalidState)?;
            }
            Action::SelectStackPayment { id } => self.select_stack_payment(Some(id)),
            Action::ConfirmStackPayments => self.select_stack_payment(None),
            Action::PayResolutionMana { payment } => self.finish_resolution_payment(Some(payment)),
            Action::DeclineResolutionMana
                if matches!(self.state.pending, Pending::ResolutionX { .. }) =>
            {
                self.decline_variable_resolution_mana()
            }
            Action::DeclineResolutionMana => self.finish_resolution_payment(None),
            Action::PayResolutionLife => self.finish_resolution_life(true),
            Action::DeclineResolutionLife => self.finish_resolution_life(false),
            Action::ChooseCreatureCounterCost {
                object,
                counter: kind,
            } => {
                if matches!(self.state.pending, Pending::EffectChoice { .. }) {
                    self.pay_resolution_counter(object, kind);
                } else {
                    self.choose_distributed_counter_cost(object, kind);
                }
            }
            Action::AnnounceGraveyardAdditionalCosts { card } => {
                let mut item = self.cast_item(actor, card, [0; 6]);
                let cast = item
                    .cast
                    .as_mut()
                    .ok_or(Error::InvalidState("cast record"))?;
                cast.method = CastMethod::GraveyardAdditionalCosts;
                if let Some(rule) = self.state.objects[card as usize]
                    .card
                    .guarded_graveyard_alternative()
                {
                    cast.exile_on_graveyard |= rule.exile_on_graveyard;
                }
                self.open_payment_announcement(item, Counters::default(), None);
            }
            Action::AnnounceCounterGraveyard { card } => {
                let mut item = self.cast_item(actor, card, [0; 6]);
                item.cast
                    .as_mut()
                    .ok_or(Error::InvalidState("cast record"))?
                    .method = CastMethod::GraveyardCounterCost;
                self.open_payment_announcement(item, Counters::default(), None);
            }
            Action::AnnounceSelfGrantedMana {
                source,
                grant_timestamp,
                counter_payment,
                production,
            } => {
                let row = *self
                    .state
                    .self_granted_abilities
                    .as_ref()
                    .ok_or(Error::InvalidState("self granted abilities"))?
                    .iter()
                    .find(|row| row.recipient == source && row.timestamp == grant_timestamp)
                    .ok_or(Error::InvalidState("apply legal"))?;
                let mut item = self.self_granted_activation_packet(row);
                item.id = self.next_stack_id();
                self.open_payment_announcement(item, counter_payment, Some(production));
            }
            Action::AnnounceEmbalm {
                source,
                acquisition,
            } => self.announce_embalm(source, acquisition),
            Action::AnnounceRetainedCopyAbility { source } => {
                self.announce_retained_copy_ability(source)
            }
            Action::AnnounceSelfGrantedAbility {
                source,
                grant_timestamp,
                counter_payment,
            } => {
                self.announce_self_granted_ability(source, grant_timestamp, counter_payment);
            }
            Action::AnnounceReturnedAuraAbility { grantor } => {
                self.announce_returned_aura_ability(grantor)
            }
            Action::AnnounceAttachedAbility { grantor, ability } => {
                self.announce_attached_ability(grantor, ability)
            }
            Action::AnnouncePlaneswalkerGrant {
                source,
                grantor,
                ability,
            }
            | Action::AnnounceGraveyardGrant {
                source,
                grantor,
                ability,
            }
            | Action::AnnounceArtifactFood {
                source,
                grantor,
                ability,
            }
            | Action::AnnounceCreatureGrant {
                source,
                grantor,
                ability,
            }
            | Action::AnnounceLandGrant {
                source,
                grantor,
                ability,
            }
            | Action::AnnounceSubtypeGrant {
                source,
                grantor,
                ability,
            } => self.announce_controlled_activation_grant(source, grantor, ability),
            Action::ChooseResolutionCost { index } => self.choose_resolution_cost(index),
            Action::ChooseAdditionalCost { object }
                if matches!(self.state.pending, Pending::Crew { .. }) =>
            {
                self.choose_crew_loyalty(object)
            }
            Action::ChooseAdditionalCost { object }
                if matches!(self.state.pending, Pending::ResolutionMana { .. }) =>
            {
                self.choose_resolution_cost_object(object)
            }
            Action::ChooseAdditionalCost { object } => {
                if let Some(amount) = self
                    .state
                    .announcing
                    .as_ref()
                    .ok_or(Error::InvalidState("active announcement"))?
                    .paying_escape()
                {
                    self.choose_escape_exile(object, amount);
                } else if let Some(clause) = self
                    .state
                    .announcing
                    .as_ref()
                    .ok_or(Error::InvalidState("active announcement"))?
                    .ordered_origin_object_cost()
                {
                    self.pay_origin_object_clause(object, clause);
                } else {
                    self.choose_additional_cost(object);
                }
            }
            Action::FinishAdditionalCostGroup => self.finish_additional_cost_group(),
            Action::FinishCraftMaterials => self.finish_craft_materials(),
            Action::ChooseAdditionalLife => self.choose_additional_life(),
            Action::FinishGraveyardSymbolCost => self.finish_graveyard_symbol_cost(),
            Action::ChooseEntryTimestamp { object } => self.choose_entry_timestamp(object),
            Action::ChooseEntryReplacementEntrant { object } => {
                let batch = self
                    .state
                    .entry_batch
                    .as_mut()
                    .ok_or(Error::InvalidState("entry batch"))?;
                batch
                    .moves
                    .iter_mut()
                    .find(|m| m.before.reference == object)
                    .ok_or(Error::InvalidState("eligible replacement entrant"))?
                    .entry_replacement_selected = true;
            }
            Action::ChooseEntryReplacement { source, intrinsic } => {
                if let Some((index, order)) = self.current_entry_replacement_order() {
                    if intrinsic {
                        self.choose_intrinsic_entry_first(index, order.effects[0].kind);
                    } else {
                        self.apply_uncast_creature_entry_exile(index);
                    }
                } else {
                    self.choose_entry_tap_effect(source, intrinsic);
                }
            }
            Action::AssignLibraryPile { object, pile } => {
                self.assign_linked_pile(object, pile.index())
            }
            Action::ChooseLibraryPile { pile } => self.choose_linked_pile(pile.index()),
            Action::AssignBattlefieldPile { object, pile } => {
                self.assign_linked_pile(object, pile.index())
            }
            Action::ChooseBattlefieldPile { pile } => self.choose_linked_pile(pile.index()),
            Action::KeepPermanentType { object } => self.choose_kept_type(object),
            Action::ChooseCreatureType { creature_type }
                if matches!(self.state.pending, Pending::CastCreatureTypeChoice { .. }) =>
            {
                self.state
                    .active_announcement_mut()
                    .item
                    .cast
                    .as_mut()
                    .ok_or(Error::InvalidState("cast record"))?
                    .chosen_creature_type = Some(creature_type);
                self.continue_announcement_choices(false);
            }
            Action::ChooseCreatureType { creature_type } => {
                self.choose_type_for_tokens(creature_type)
            }
            Action::ChooseEntryValue { value } => self.choose_entry_value(value),
            Action::ChooseEntryAttackingDefender { defender } => {
                self.choose_entry_attacking_defender(defender)
            }
            Action::ChooseEntryCopy { object } => self.choose_entry_copy(object),
            Action::ChooseNextEntryCopy { effect } => {
                let (index, ..) = self
                    .entry_copy_offer()
                    .ok_or(Error::InvalidState("entry copy offer"))?;
                self.apply_next_entry_copy(index, effect);
            }
            Action::ChooseEntryExile { object } => self.choose_entry_exile(object),
            Action::FinishEntryExile => self.finish_entry_exile(),
            Action::ChooseEntryDevour { object } => self.choose_entry_devour(object),
            Action::FinishEntryDevour => self.finish_entry_devour(),
            Action::ProcessExiledCard { object } => {
                self.choose_processor_payment(Some(processor::Pick::Card(object)));
            }
            Action::ProcessExiledPile { pile } => {
                self.choose_processor_payment(Some(processor::Pick::Pile(pile)));
            }
            Action::DeclineProcessing => self.choose_processor_payment(None),
            Action::ChooseEntryTributeOrder { tribute_first } => {
                self.choose_entry_tribute_order(tribute_first)
            }
            Action::ChooseEntryTribute { pay } => self.choose_entry_tribute(pay),
            Action::ChooseEntryRiot { counter } => self.choose_entry_riot(counter),
            Action::ChooseEntryUnleash { counter } => self.choose_entry_unleash(counter),
            Action::ChooseEntryLife { pay } => self.choose_entry_life(pay),
            Action::ChooseEntryBehold { object } => self.choose_entry_behold(object),
            Action::ChooseAuraAttachment { object } => self.choose_aura_attachment(object),
            action @ Action::ChooseTransformCopy { .. } => self.finish_transform_choice(action),
            action @ Action::ChooseAuraPlayerAttachment { .. }
                if matches!(self.state.pending, Pending::AsTransform { .. }) =>
            {
                self.finish_transform_choice(action)
            }
            Action::ChooseAuraPlayerAttachment { player } => {
                self.choose_aura_player_attachment(player)
            }
            Action::ChooseCompanion { index } => self.choose_companion(actor, index),
            Action::BeginCompanion => self.begin_companion(actor),
            Action::PayCompanion { payment } => self.pay_companion(actor, payment),
            Action::AbortCompanion => self.finish_cast_rollback(false),
            Action::Keep => {
                self.state.players[actor.index()].kept = true;
                self.next_mulligan(actor);
            }
            Action::Mulligan => {
                // Mulligan decisions for both players precede the actual redraw.
                // Flag the choice using kept=false; next_mulligan executes the round.
                let mulligans = &mut self.state.players[actor.index()].mulligans;
                *mulligans = mulligans
                    .checked_add(1)
                    .capacity("mulligan count exhausted");
                self.state.mulligan_round[actor.index()] = true;
                self.next_mulligan(actor);
            }
            Action::Bottom { card } => {
                // Chosen first is put lowest. Subsequent choices go above prior ones.
                let already_bottomed = match self.state.pending {
                    Pending::Bottom { remaining, .. } => {
                        self.state.players[actor.index()].mulligans - remaining
                    }
                    _ => unreachable!(),
                } as usize;
                self.move_object_to_library_at(card, Some(already_bottomed));
                if let Pending::Bottom { remaining, .. } = &mut self.state.pending {
                    *remaining -= 1;
                    if *remaining == 0 {
                        self.next_bottom(actor);
                    }
                }
            }
            Action::Pass => {
                self.state.passes += 1;
                if self.state.passes == 1 {
                    self.state.priority = actor.other();
                } else {
                    self.state.passes = 0;
                    if self.state.stack.is_empty() {
                        self.advance_step();
                    } else {
                        self.resolve_top();
                    }
                }
            }
            Action::RevealMiracle | Action::RevealDrawnCard => self.choose_first_draw_reveal(true),
            Action::DeclineMiracle | Action::DeclineDrawnCardReveal => {
                self.choose_first_draw_reveal(false);
            }
            Action::CastExiledDuringResolution { object, face }
            | Action::CastRevealedDuringResolution { object, face } => {
                self.cast_during_resolution_with_cost(actor, object, face, None)
            }
            Action::CastFreeDuringResolution { object, face } => {
                // The hand action also carries fixed-cost offers such as miracle.
                // Only a separate free option alongside a paid cast overrides
                // the method already priced by the resolution offer.
                let method = self
                    .state
                    .resolution_free_casts
                    .as_ref()
                    .and_then(|offer| offer.paid.is_some().then_some(CastMethod::Free));
                self.cast_during_resolution_with_cost(actor, object, face, method)
            }
            Action::AnnounceLinkedFree {
                card,
                source,
                face,
                flash_surcharge,
            } => self.start_linked_free_cast(actor, card, source, face, flash_surcharge),
            Action::AnnounceExileForZero {
                object,
                provider,
                face,
                flash_surcharge,
                origin,
            } => self.start_exile_zero_cast(actor, object, provider, face, flash_surcharge, origin),
            Action::AnnounceFreeWithOrigin {
                object,
                face,
                flash_surcharge,
                origin,
            } => self.start_paid_cast_alternative(
                actor,
                object.card,
                face,
                PaidCastAlternative::Free,
                flash_surcharge,
                origin,
            ),
            Action::AnnounceCounterLimitedZeroCast {
                object,
                provider,
                face,
                flash_surcharge,
                origin,
            } => self.start_paid_cast_alternative(
                actor,
                object.card,
                face,
                PaidCastAlternative::CounterLimitedZero {
                    provider,
                    maximum: 0,
                },
                flash_surcharge,
                origin,
            ),
            Action::AnnounceCastWithManaAlternative {
                object,
                provider,
                face,
                cost,
                flash_surcharge,
                origin,
            } => self.start_paid_cast_alternative(
                actor,
                object.card,
                face,
                PaidCastAlternative::Source {
                    provider,
                    cost,
                    subtype: None,
                },
                flash_surcharge,
                origin,
            ),
            Action::AnnounceCastWithEvidenceAlternative {
                object,
                provider,
                face,
                threshold,
                flash_surcharge,
                origin,
            } => self.start_paid_cast_alternative(
                actor,
                object.card,
                face,
                PaidCastAlternative::Evidence {
                    provider,
                    threshold,
                },
                flash_surcharge,
                origin,
            ),
            Action::AnnouncePrintedManaAndGraveyardExile {
                object,
                face,
                cost,
                kinds,
                flash_surcharge,
                origin,
            } => self.start_paid_cast_alternative(
                actor,
                object.card,
                face,
                PaidCastAlternative::PrintedGraveyardExile { mana: cost, kinds },
                flash_surcharge,
                origin,
            ),
            Action::AnnounceEmerge {
                object,
                face,
                sacrifice,
                flash_surcharge,
                origin,
            } => {
                let choice = self
                    .selected_emerge_alternative(actor, object.card, face, sacrifice)
                    .or_rollback("selected emerge donor");
                self.start_paid_cast_alternative(
                    actor,
                    object.card,
                    face,
                    choice,
                    flash_surcharge,
                    origin,
                );
            }
            Action::AnnouncePrintedManaAlternative {
                object,
                face,
                cost,
                flash_surcharge,
                origin,
            } => self.start_paid_cast_alternative(
                actor,
                object.card,
                face,
                PaidCastAlternative::Printed(cost),
                flash_surcharge,
                origin,
            ),
            Action::AnnounceCastWithTreasureAlternative {
                object,
                face,
                cost,
                flash_surcharge,
                origin,
            } => self.start_paid_cast_alternative(
                actor,
                object.card,
                face,
                PaidCastAlternative::Treasure(cost),
                flash_surcharge,
                origin,
            ),
            Action::AnnounceLinkedPaid {
                object,
                source,
                face,
                flash_surcharge,
            } => self.start_linked_paid_cast(actor, object, source, face, flash_surcharge),
            Action::AnnounceExileAllowance {
                object,
                allowance,
                face,
                flash_surcharge,
            } => self.start_exile_allowance_cast(actor, object, allowance, face, flash_surcharge),
            Action::AnnounceExileAllowanceAlternative {
                object,
                allowance,
                method,
            } => {
                self.start_exile_allowance_alternative(actor, object, allowance, method);
            }
            Action::AnnounceExileAllowanceBlitz { object, allowance } => {
                self.start_exile_allowance_blitz(actor, object, allowance);
            }
            Action::AnnounceLinkedWaterbend {
                object,
                source,
                face,
                flash_surcharge,
            } => self.start_linked_waterbend_cast(actor, object, source, face, flash_surcharge),
            Action::AnnounceLinkedExileCounterCost {
                card,
                source,
                face,
                flash_surcharge,
            } => self.start_linked_counter_cast(actor, card, source, face, flash_surcharge),
            Action::FinishResolutionCasts => {
                if let Some(resolution) = self.state.resolving.as_mut()
                    && resolution.pc > 0
                    && matches!(
                        resolution.program[resolution.pc - 1],
                        Instruction::ExileTopMayCastPaid
                            | Instruction::ExileTopMayCastPaidFrom(_)
                            | Instruction::ExileTargetCopyCastPaid
                            | Instruction::CastHandPermanentFreeUpTo(_)
                            | Instruction::CastHandPermanentFreeAtManaValue(_)
                            | Instruction::CastHandFreeSharingCastType
                    )
                {
                    resolution.moved_count = Some(u64::from(
                        self.state
                            .resolution_free_casts
                            .as_ref()
                            .is_some_and(|offer| offer.casts_remaining == Some(0)),
                    ));
                }
                self.finish_suspend_offer();
                self.finish_paradigm_copy_offer();
                self.finish_resolution_free_casts();
                self.try_run_program().map_err(Error::InvalidState)?;
            }
            Action::AnnounceTaxedExile {
                object,
                face,
                method,
                flash_surcharge,
                surcharge,
            } => {
                self.start_taxed_exile_cast(actor, object, face, method, flash_surcharge, surcharge)
            }
            Action::AttemptHiddenLinkedPlay { source, marker } => {
                self.attempt_hidden_linked_play(actor, source, marker, None);
            }
            Action::AttemptHiddenLinkedDisguise { source, marker } => {
                self.attempt_hidden_linked_play(actor, source, marker, Some(CastMethod::Disguise));
            }
            Action::AttemptHiddenLinkedMorph { source, marker } => {
                self.attempt_hidden_linked_play(actor, source, marker, Some(CastMethod::Morph));
            }
            Action::PlayLand { .. }
            | Action::PlayResolutionLandBack { .. }
            | Action::PlayPermittedLandBack { .. }
            | Action::PlayLandBack { .. }
            | Action::PlayLinkedFreeLand { .. }
            | Action::PlayLinkedPaidLand { .. }
            | Action::PlaySourceGraveyardLand { .. }
            | Action::PlayGrantedGraveyardLand { .. }
            | Action::PlaySelectedOutsideLand
            | Action::PlayTaxedExileLand { .. }
            | Action::PlayExileAllowanceLand { .. }
            | Action::PlayCollectedExileLand { .. }
            | Action::PlayGraveyardPermanent {
                permanent_type: PermanentType::Land,
                ..
            } => {
                if !self.land_play_available(actor) {
                    return Err(Error::IllegalAction);
                }
                let (action, land_face) = match action {
                    Action::PlayPermittedLandBack { object, permission } => (
                        Self::permitted_land_play(object, permission, CastFace::Normal),
                        Some(CastFace::Back),
                    ),
                    Action::PlayLinkedFreeLand { face, .. }
                    | Action::PlayLinkedPaidLand { face, .. }
                    | Action::PlayGrantedGraveyardLand { face, .. } => (action, Some(face)),
                    Action::PlayLandBack { .. } | Action::PlayResolutionLandBack { .. } => {
                        (action, Some(CastFace::Back))
                    }
                    _ => (action, None),
                };
                let explicit_exile_permission = self.state.resolution_free_casts.is_some()
                    || matches!(
                        action,
                        Action::PlayExileAllowanceLand { .. }
                            | Action::PlayCollectedExileLand { .. }
                            | Action::PlayLinkedFreeLand { .. }
                            | Action::PlayLinkedPaidLand { .. }
                    );
                let (card, tapped) = match action {
                    Action::PlayGrantedGraveyardLand {
                        object, permission, ..
                    } => {
                        let tapped = self.consume_graveyard_land_grant(object, permission);
                        (object.card, tapped)
                    }
                    Action::PlayLand { card } => (card, false),
                    Action::PlayGraveyardPermanent {
                        card, permission, ..
                    } => {
                        self.consume_graveyard_type(permission, PermanentType::Land);
                        (card, false)
                    }
                    Action::PlayLandBack { card } => {
                        if self.state.outside_play.is_some() {
                            assert_eq!(card, self.commit_outside_source_play());
                        }
                        (card, false)
                    }
                    Action::PlaySourceGraveyardLand {
                        card,
                        source,
                        play_kind,
                    } => {
                        self.use_source_play(actor, source, play_kind);
                        if play_kind == SourcePlayKind::FilteredGraveyardPlay {
                            let play = self.graveyard_source_play(source);
                            self.grant_graveyard_source_play_trigger(
                                self.object_ref(card),
                                actor,
                                play,
                            );
                        }
                        (card, false)
                    }
                    Action::PlayResolutionLandBack { object } => (object.card, false),
                    Action::PlaySelectedOutsideLand => (self.commit_outside_source_play(), false),
                    Action::PlayTaxedExileLand { object } => (object.card, true),
                    Action::PlayExileAllowanceLand { object, allowance } => {
                        self.use_exile_allowance(allowance, actor);
                        (object.card, false)
                    }
                    Action::PlayLinkedPaidLand { object, .. } => {
                        self.reveal_hideaway_object(object);
                        self.state.pending = Pending::Priority;
                        (object.card, false)
                    }
                    Action::PlayLinkedFreeLand { object, source, .. } => {
                        self.commit_once_linked_land(actor, source, object);
                        (object.card, false)
                    }
                    Action::PlayCollectedExileLand { object, source } => {
                        self.use_source_play(actor, source, SourcePlayKind::CollectedExile);
                        (object.card, false)
                    }
                    _ => unreachable!("land play action"),
                };
                if !tapped && !explicit_exile_permission {
                    self.commit_linked_exile_land(actor, card);
                }
                let resume_after_land =
                    if let Some(free) = self.state.resolution_free_casts.as_mut() {
                        free.remaining.retain(|reference| reference.card != card);
                        self.reveal_hideaway_object(self.object_ref(card));
                        self.finish_committed_library_top_play()
                    } else {
                        false
                    };
                if self.state.objects[card as usize].zone == Zone::Library {
                    self.remember_library_top(
                        self.state.objects[card as usize].owner,
                        self.object_ref(card),
                    );
                }
                let mut movement = self.entry_move(card, Zone::Battlefield, tapped);
                movement.controller = actor;
                movement.public_origin = true;
                movement.played_land = true;
                if land_face == Some(CastFace::Back) {
                    movement.project_printed_face(
                        self.state.objects[card as usize]
                            .card
                            .back_face()
                            .ok_or(Error::InvalidState("back face"))?,
                    );
                }
                let played_face = movement.before.card;
                if matches!(
                    played_face.entry_tapped(),
                    EntryTapped::PayLife(_)
                        | EntryTapped::UnlessBehold(_)
                        | EntryTapped::UnlessRevealOrControlSubtype(_)
                        | EntryTapped::UnlessRevealEitherSubtype(..)
                ) || played_face.entry_choice().is_some()
                    || played_face.entry_copy().is_some()
                    || !next_entry_copies::rows(self).is_empty()
                    || self.has_entry_counter_replacements(played_face)
                    || self.may_have_entry_keyword_choice(played_face, false)
                {
                    // A land play is public even while its pre-entry choice is pending.
                    let reference = self.object_ref(card);
                    if self.state.objects[card as usize].zone == Zone::Hand
                        && !self.state.known_hand.contains(&reference)
                    {
                        self.state.known_hand.push(reference);
                    }
                }
                self.stage_entries(vec![movement], None);
                if self.state.land_played {
                    if self.state.players[actor.index()].extra_land_plays_remaining > 0 {
                        self.state.players[actor.index()].extra_land_plays_remaining -= 1;
                    }
                    self.state.continuous_land_plays_used += 1;
                } else {
                    self.state.land_played = true;
                }
                self.state.passes = 0;
                if resume_after_land && self.state.entry_batch.is_none() {
                    self.run_program();
                }
            }
            Action::AnnounceGrantedManaTemplate {
                source,
                grantor,
                ability,
                production,
            } => {
                let mut item = self.granted_mana_template_packet(actor, source, grantor, ability);
                item.id = self.next_stack_id();
                self.open_payment_announcement(item, Counters::default(), Some(production));
            }
            Action::AnnounceGrantedMana {
                card,
                grantor,
                production,
            } => {
                let mut item = self
                    .granted_mana_packet(actor, card, grantor, production)
                    .ok_or(Error::InvalidState("legal granted mana instance"))?;
                item.id = self.next_stack_id();
                self.open_payment_announcement(item, Counters::default(), Some(production));
            }
            Action::TapGrantedMana {
                card,
                grantor,
                production,
            } => {
                let grant = ability_world::CharacteristicWorld::granted_mana(self, card)
                    .into_iter()
                    .find(|g| {
                        g.source == grantor && g.production.accepts_at_start(self, card, production)
                    })
                    .ok_or(Error::InvalidState("legal granted mana ability"))?;
                if !matches!(grant.production.base(), ManaProduction::Fixed(_)) {
                    let mut item = self
                        .granted_mana_packet(actor, card, grantor, production)
                        .ok_or(Error::InvalidState("live grant"))?;
                    item.id = self.next_stack_id();
                    if self.start_direct_mana_output(item, Counters::default(), [0; 6], production)
                    {
                        return Ok(());
                    }
                }
                let quality = self.mana_quality(grant.production, card);
                let bonus = self.mana_tap_bonuses(actor, card, grant.sacrifice);
                let activated_object = self.object_ref(card);
                let kinds = self.current_kinds(card);
                let was_artifact = kinds & 16 != 0;
                let departing_planeswalker = (grant.sacrifice
                    && kinds & crate::cards::PLANESWALKER_KIND != 0
                    && self.state.activation_observers.is_some())
                .then(|| self.damage_facts(card));
                self.tap_objects_as(actor, &[card]);
                let creature = self.is_creature(card);
                if grant.sacrifice {
                    self.sacrifice_payment_batch(&[(actor, card)]);
                }
                let bonus = bonus.with_event_effects(self, actor, Some(activated_object));
                self.add_mana_tap_event(actor, activated_object, bonus, production, quality);
                self.record_artifact_activation(actor, activated_object, was_artifact);
                self.creature_ability_activated(actor, creature, activated_object, None);
                self.planeswalker_ability_activated(
                    actor,
                    activated_object,
                    departing_planeswalker,
                    None,
                );
                self.state.passes = 0;
            }
            Action::TapMana { card } => {
                let color = ability_world::CharacteristicWorld::intrinsic_mana_color(self, card)
                    .ok_or(Error::InvalidState("intrinsic mana color"))?;
                let mut production = [0; 6];
                production[color] = 1;
                let quality = self.mana_quality(ManaProduction::Fixed(production), card);
                let bonus = self.mana_tap_bonuses(actor, card, false);
                let source = self.object_ref(card);
                let was_artifact = self.current_kinds(card) & 16 != 0;
                self.tap_objects_as(actor, &[card]);
                let bonus = bonus.with_event_effects(self, actor, Some(source));
                self.add_mana_tap_event(actor, source, bonus, production, quality);
                self.record_artifact_activation(actor, source, was_artifact);
                if self.state.activation_observers.is_some() {
                    self.creature_ability_activated(actor, self.is_creature(card), source, None);
                    self.planeswalker_ability_activated(actor, source, None, None);
                }
                self.state.passes = 0;
            }
            Action::AnnounceFree {
                card,
                face,
                flash_surcharge,
            }
            | Action::AnnounceFreeCounterGraveyard {
                card,
                face,
                flash_surcharge,
            }
            | Action::AnnounceFreeGraveyardAdditionalCosts {
                card,
                face,
                flash_surcharge,
            }
            | Action::AnnounceFreeGraveyardPermanent {
                card,
                face,
                flash_surcharge,
                ..
            } => {
                let counter_origin = matches!(action, Action::AnnounceFreeCounterGraveyard { .. });
                let origin_additional_cost =
                    matches!(action, Action::AnnounceFreeGraveyardAdditionalCosts { .. })
                        .then(|| self.state.objects[card as usize].card);
                let mut item = self.cast_item(actor, card, [0; 6]);
                self.set_cast_face(&mut item, face);
                let origin_counter_cost = if counter_origin {
                    Some(
                        item.source
                            .and_then(|source| source.card.graveyard_counter_cost())
                            .ok_or(Error::InvalidState("graveyard counter cost"))?,
                    )
                } else {
                    None
                };
                item.cast
                    .as_mut()
                    .ok_or(Error::InvalidState("cast record"))?
                    .method = CastMethod::Free;
                item.cast
                    .as_mut()
                    .ok_or(Error::InvalidState("cast record"))?
                    .flash_surcharge = flash_surcharge;
                if item
                    .source
                    .ok_or(Error::InvalidState(
                        "cast or activated ability has a source",
                    ))?
                    .card
                    .x_symbols()
                    > 0
                {
                    item.x = Some(0);
                }
                self.open_payment_announcement_with_origin_rules(
                    item,
                    Counters::default(),
                    None,
                    origin_counter_cost,
                    origin_additional_cost,
                    None,
                );
            }
            Action::AnnounceExileFree {
                card,
                face,
                flash_surcharge,
            }
            | Action::AnnounceExileFreeWithBottomReplacement {
                card,
                face,
                flash_surcharge,
            } => {
                let bottom_on_graveyard = matches!(
                    action,
                    Action::AnnounceExileFreeWithBottomReplacement { .. }
                );
                let mut item = self.cast_item(actor, card, [0; 6]);
                self.set_cast_face(&mut item, face);
                Self::configure_exile_free_cast(&mut item, flash_surcharge);
                item.cast
                    .as_mut()
                    .ok_or(Error::InvalidState("cast record"))?
                    .bottom_on_graveyard = bottom_on_graveyard;
                self.open_payment_announcement(item, Counters::default(), None);
            }
            Action::AnnounceFreeFromPermission {
                card,
                face,
                flash_surcharge,
                permission,
            } => {
                let mut item = self.cast_item(actor, card, [0; 6]);
                self.set_cast_face(&mut item, face);
                item.cast
                    .as_mut()
                    .ok_or(Error::InvalidState("cast record"))?
                    .method = CastMethod::Free;
                item.cast
                    .as_mut()
                    .ok_or(Error::InvalidState("cast record"))?
                    .flash_surcharge = flash_surcharge;
                if item
                    .source
                    .ok_or(Error::InvalidState(
                        "cast or activated ability has a source",
                    ))?
                    .card
                    .x_symbols()
                    > 0
                {
                    item.x = Some(0);
                }
                self.open_payment_announcement(item, Counters::default(), None);
                self.state
                    .announcing
                    .as_mut()
                    .ok_or(Error::InvalidState("payment window"))?
                    .limited_cast_permission =
                    Some(Box::new(LimitedCastPermission::FreeHand(permission)));
            }
            Action::AnnounceGrantedFlashback {
                card,
                flash_surcharge,
            }
            | Action::AnnounceFaceFlashback {
                card,
                flash_surcharge,
                ..
            }
            | Action::AnnounceGrantedZeroFlashback {
                card,
                flash_surcharge,
            }
            | Action::AnnounceGrantedFixedFlashback {
                card,
                flash_surcharge,
                ..
            } => {
                let face = match action {
                    Action::AnnounceFaceFlashback { face, .. } => face,
                    _ => CastFace::Normal,
                };
                let method = match action {
                    Action::AnnounceGrantedZeroFlashback { .. } => CastMethod::GrantedZeroFlashback,
                    Action::AnnounceGrantedFixedFlashback { cost, .. } => {
                        CastMethod::GrantedFixedFlashback(cost)
                    }
                    _ => CastMethod::GrantedFlashback,
                };
                if matches!(self.state.pending, Pending::ResolutionCasts { .. }) {
                    self.cast_during_resolution_with_cost(
                        actor,
                        self.object_ref(card),
                        face,
                        Some(method),
                    );
                } else {
                    let mut item = self.cast_item(actor, card, [0; 6]);
                    self.set_cast_face(&mut item, face);
                    let cast = item
                        .cast
                        .as_mut()
                        .ok_or(Error::InvalidState("cast record"))?;
                    cast.method = method;
                    cast.flash_surcharge = flash_surcharge;
                    if method.fixed_granted_flashback()
                        && item
                            .source
                            .ok_or(Error::InvalidState("flashback spell has a source"))?
                            .card
                            .x_symbols()
                            > 0
                    {
                        item.x = Some(0);
                    }
                    self.state.objects[card as usize].flashback = true;
                    self.open_payment_announcement(item, Counters::default(), None);
                }
            }
            Action::AnnounceAirbend {
                card,
                face,
                flash_surcharge,
            } => {
                let mut item = self.cast_item(actor, card, [0; 6]);
                self.set_cast_face(&mut item, face);
                Self::configure_airbend_cast(&mut item, flash_surcharge);
                self.open_payment_announcement(item, Counters::default(), None);
            }
            Action::AnnounceExileLife {
                card,
                face,
                flash_surcharge,
            }
            | Action::AnnounceLibraryLife {
                card,
                face,
                flash_surcharge,
            } => {
                let mut item = self.cast_item(actor, card, [0; 6]);
                self.set_cast_face(&mut item, face);
                let method = match action {
                    Action::AnnounceLibraryLife { .. } => CastMethod::LibraryLife,
                    _ => CastMethod::ExileLife,
                };
                Self::configure_mana_value_life_cast(&mut item, method, flash_surcharge);
                self.open_payment_announcement(item, Counters::default(), None);
            }
            Action::AnnounceLibraryTop {
                object,
                face,
                method,
                flash_surcharge,
                permission,
            } => {
                let mut item = if method.is_face_down() {
                    self.cast_face_down_item(actor, object.card, method)
                } else {
                    let mut item = self.cast_item(actor, object.card, [0; 6]);
                    self.set_cast_face(&mut item, face);
                    item
                };
                let cast = item
                    .cast
                    .as_mut()
                    .ok_or(Error::InvalidState("cast record"))?;
                cast.method = method;
                cast.flash_surcharge = flash_surcharge;
                let definition = item
                    .source
                    .ok_or(Error::InvalidState("object source"))?
                    .card;
                if method == CastMethod::Sneak {
                    Self::configure_sneak(&mut item);
                } else if matches!(method, CastMethod::Cleave | CastMethod::Overload) {
                    Self::set_fixed_alternative_x(&mut item);
                }
                if matches!(method, CastMethod::Free | CastMethod::Blitz)
                    && definition.x_symbols() > 0
                {
                    item.x = Some(0);
                }
                self.open_payment_announcement_configured(
                    item,
                    Counters::default(),
                    None,
                    None,
                    |announcement| {
                        announcement.limited_cast_permission =
                            Some(Box::new(LimitedCastPermission::LibraryTop(permission)));
                        if method == CastMethod::Blitz
                            && let Some(spec) = definition.blitz_spec()
                            && spec.life > 0
                        {
                            announcement.add_origin_life_cost(spec.life);
                        }
                    },
                );
            }
            Action::AnnounceCast { card }
            | Action::AnnounceExile { card }
            | Action::PlayGraveyardPermanent { card, .. } => {
                let item = self.cast_item(actor, card, [0; 6]);
                self.open_payment_announcement(item, Counters::default(), None);
            }
            Action::AnnounceFlashSurcharge { card }
            | Action::AnnounceGraveyardFlashSurcharge { card } => {
                let flashback = matches!(action, Action::AnnounceFlashSurcharge { .. })
                    && self.state.objects[card as usize].zone == Zone::Graveyard;
                let mut item = self.cast_item(actor, card, [0; 6]);
                let cast = item
                    .cast
                    .as_mut()
                    .ok_or(Error::InvalidState("cast record"))?;
                cast.flash_surcharge = true;
                if flashback {
                    cast.method = CastMethod::Flashback;
                    self.state.objects[card as usize].flashback = true;
                }
                self.open_payment_announcement(item, Counters::default(), None);
            }
            Action::AnnounceDisturb {
                object,
                flash_surcharge,
            } => {
                let mut item = self.cast_item(actor, object.card, [0; 6]);
                self.set_cast_face(&mut item, CastFace::Back);
                let cast = item
                    .cast
                    .as_mut()
                    .ok_or(Error::InvalidState("Disturb announces a spell"))?;
                cast.method = CastMethod::Disturb;
                cast.flash_surcharge = flash_surcharge;
                self.open_payment_announcement(item, Counters::default(), None);
            }
            Action::AnnouncePrototype {
                card,
                flash_surcharge,
            } => {
                let mut item = self.cast_item(actor, card, [0; 6]);
                self.set_cast_face(&mut item, CastFace::Prototype);
                item.cast
                    .as_mut()
                    .ok_or(Error::InvalidState("cast record"))?
                    .flash_surcharge = flash_surcharge;
                self.open_payment_announcement(item, Counters::default(), None);
            }
            Action::AnnounceBack { card } | Action::AnnounceGraveyardBack { card, .. } => {
                let mut item = self.cast_item(actor, card, [0; 6]);
                self.set_cast_face(&mut item, CastFace::Back);
                self.open_payment_announcement(item, Counters::default(), None);
            }
            Action::AnnounceSplit {
                card,
                half,
                method,
                flash_surcharge,
            } => {
                let face = CastFace::from_split_half(half);
                if matches!(self.state.pending, Pending::ResolutionCasts { .. }) {
                    self.cast_during_resolution_with_cost(
                        actor,
                        self.object_ref(card),
                        face,
                        Some(method),
                    );
                } else {
                    let mut item = self.cast_item(actor, card, [0; 6]);
                    self.set_cast_face(&mut item, face);
                    let cast = item
                        .cast
                        .as_mut()
                        .ok_or(Error::InvalidState("cast record"))?;
                    cast.method = method;
                    cast.flash_surcharge = flash_surcharge;
                    if method.fixed_granted_flashback()
                        && item
                            .source
                            .ok_or(Error::InvalidState("split spell source"))?
                            .card
                            .x_symbols()
                            > 0
                    {
                        item.x = Some(0);
                    }
                    self.state.objects[card as usize].flashback = method.is_flashback();
                    self.open_payment_announcement(item, Counters::default(), None);
                }
            }
            Action::AnnounceRoom {
                card,
                door,
                flash_surcharge,
            }
            | Action::AnnounceGraveyardRoom {
                card,
                door,
                flash_surcharge,
                ..
            } => {
                let mut item = self.cast_item(actor, card, [0; 6]);
                let face = match door {
                    RoomDoor::Left => CastFace::RoomLeft,
                    RoomDoor::Right => CastFace::RoomRight,
                };
                self.set_cast_face(&mut item, face);
                item.cast
                    .as_mut()
                    .ok_or(Error::InvalidState("cast record"))?
                    .flash_surcharge = flash_surcharge;
                self.open_payment_announcement(item, Counters::default(), None);
            }
            Action::AnnounceAdventure { card } | Action::AnnounceOmen { card } => {
                let omen = matches!(action, Action::AnnounceOmen { .. });
                let physical = self.state.objects[card as usize].card;
                let definition = if omen {
                    physical.omen_spell()
                } else {
                    physical.adventure_spell()
                }
                .ok_or(Error::InvalidState("apply legal"))?;
                let mut item = self.cast_item(actor, card, [0; 6]);
                item.cast
                    .as_mut()
                    .ok_or(Error::InvalidState("cast record"))?
                    .face = if omen {
                    CastFace::Omen
                } else {
                    CastFace::Adventure
                };
                item.cast
                    .as_mut()
                    .ok_or(Error::InvalidState("cast record"))?
                    .physical_card = Some(self.state.objects[card as usize].card);
                item.set_source_definition(definition);
                item.source_keywords = definition.info().keywords;
                item.source
                    .as_mut()
                    .ok_or(Error::InvalidState("spell source exists"))?
                    .facts
                    .card = definition;
                item.source
                    .as_mut()
                    .ok_or(Error::InvalidState("spell source exists"))?
                    .facts
                    .colors = definition.colors();
                item.source
                    .as_mut()
                    .ok_or(Error::InvalidState("spell source exists"))?
                    .facts
                    .kinds = definition.kind_mask();
                item.source
                    .as_mut()
                    .ok_or(Error::InvalidState("spell source exists"))?
                    .facts
                    .power = 0;
                self.open_payment_announcement(item, Counters::default(), None);
            }
            Action::AnnounceGraveyardPaid {
                object,
                permission,
                method: CastMethod::Blitz,
                flash_surcharge,
                ..
            } => self.start_blitz_with_origin(
                actor,
                object,
                PaidCastOrigin::GraveyardPaid { object, permission },
                flash_surcharge,
            ),
            Action::AnnounceGraveyardPaid {
                object,
                permission,
                face,
                method,
                flash_surcharge,
            } => {
                self.start_paid_graveyard_cast(
                    actor,
                    object,
                    permission,
                    face,
                    method,
                    flash_surcharge,
                );
            }
            Action::AnnounceEscape {
                object,
                face,
                granted,
                flash_surcharge,
            } => self.start_escape(actor, object, face, granted, flash_surcharge),
            Action::AnnounceJumpStart {
                object,
                face,
                method,
                flash_surcharge,
            } => self.start_jump_start(actor, object, face, method, flash_surcharge),
            Action::AnnounceGraveyardWithLife {
                object,
                face,
                method,
                flash_surcharge,
                life,
                entry_counter,
            } => {
                self.start_graveyard_cast_with_terms(
                    actor,
                    object.card,
                    face,
                    method,
                    flash_surcharge,
                    (Some(life), entry_counter),
                );
            }
            Action::AnnounceSelfGraveyardWithCounter {
                object,
                method,
                flash_surcharge,
            } => {
                let counter = self
                    .self_graveyard_cast_entry_counter(actor, object)
                    .ok_or(Error::InvalidState(
                        "selected independent graveyard casting permission",
                    ))?;
                self.start_graveyard_cast_with_terms(
                    actor,
                    object.card,
                    CastFace::Normal,
                    method,
                    flash_surcharge,
                    (None, Some(counter)),
                );
            }
            Action::AnnounceGraveyardFace {
                object,
                face,
                flash_surcharge,
                origin,
            } => {
                let counter = match origin {
                    PaidCastOrigin::GraveyardFinality => Some(CounterKind::Finality),
                    PaidCastOrigin::GraveyardType {
                        permission,
                        permanent_type,
                    } => {
                        self.consume_graveyard_type(permission, permanent_type);
                        None
                    }
                    _ => unreachable!("validated graveyard face permission"),
                };
                self.start_graveyard_cast_with_terms(
                    actor,
                    object.card,
                    face,
                    CastMethod::Normal,
                    flash_surcharge,
                    (None, counter),
                );
            }
            Action::AnnounceGraveyardFinality { card, sneak } => {
                let mut item = self.cast_item(actor, card, [0; 6]);
                if sneak {
                    Self::configure_sneak(&mut item);
                }
                self.record_cast_entry_counters(
                    item.source
                        .ok_or(Error::InvalidState("object source"))?
                        .object,
                    CounterKind::Finality,
                    1,
                );
                self.open_payment_announcement(item, Counters::default(), None);
            }
            Action::AnnounceSourceGraveyard {
                card,
                source,
                play_kind,
                face,
                flash_surcharge,
            } => {
                let graveyard_source = self.deferred_graveyard_source_play(source, play_kind);
                let mut item = self.cast_item(actor, card, [0; 6]);
                self.set_cast_face(&mut item, face);
                item.cast
                    .as_mut()
                    .ok_or(Error::InvalidState("cast record"))?
                    .flash_surcharge = flash_surcharge;
                self.record_source_cast_finality(&item, play_kind);
                self.open_payment_announcement_configured(
                    item,
                    Counters::default(),
                    None,
                    None,
                    |announcement| {
                        announcement.limited_cast_permission = graveyard_source
                            .map(LimitedCastPermission::GraveyardSource)
                            .map(Box::new);
                    },
                );
            }
            Action::AnnounceMutate {
                card,
                face,
                cost,
                flash_surcharge,
                origin,
            } => self.start_paid_cast_alternative(
                actor,
                card,
                face,
                PaidCastAlternative::Mutate(cost),
                flash_surcharge,
                origin,
            ),
            Action::AnnounceCleave {
                card,
                face,
                flash_surcharge,
                origin,
            } => {
                let definition = face
                    .definition(self.state.objects[card as usize].card)
                    .ok_or(Error::InvalidState("selected cast face"))?;
                self.start_paid_cast_alternative(
                    actor,
                    card,
                    face,
                    PaidCastAlternative::Cleave(
                        definition
                            .cleave()
                            .ok_or(Error::InvalidState("printed cleave cost"))?
                            .mana,
                    ),
                    flash_surcharge,
                    origin,
                );
            }
            Action::AnnounceOverload {
                card,
                face,
                flash_surcharge,
                origin,
            } => {
                let definition = face
                    .definition(self.state.objects[card as usize].card)
                    .ok_or(Error::InvalidState("selected cast face"))?;
                self.start_paid_cast_alternative(
                    actor,
                    card,
                    face,
                    PaidCastAlternative::Overload(
                        definition
                            .overload()
                            .ok_or(Error::InvalidState("printed overload cost"))?
                            .mana,
                    ),
                    flash_surcharge,
                    origin,
                );
            }
            Action::AnnounceWebSlinging {
                card,
                face,
                cost,
                flash_surcharge,
                origin,
            } => self.start_paid_cast_alternative(
                actor,
                card,
                face,
                PaidCastAlternative::WebSlinging(cost),
                flash_surcharge,
                origin,
            ),
            Action::AnnounceBeamMeUp {
                card,
                face,
                cost,
                flash_surcharge,
                provider,
            } => self.start_paid_cast_alternative(
                actor,
                card,
                face,
                PaidCastAlternative::BeamMeUp(cost),
                flash_surcharge,
                provider.map_or(PaidCastOrigin::BeamMeUp, PaidCastOrigin::BeamMeUpGranted),
            ),
            Action::AnnounceSneak { card, permission } => {
                if self.state.outside_play.is_some() {
                    assert_eq!(self.commit_outside_source_play(), card);
                }
                let graveyard_source = match permission {
                    Some(SneakPermission::GraveyardType(source, kind)) => {
                        self.consume_graveyard_type(source, kind);
                        None
                    }
                    Some(SneakPermission::Source { source, kind }) => {
                        if !kind.consumed_on_cast_commit() {
                            self.use_source_play(actor, source, kind);
                        }
                        self.deferred_graveyard_source_play(source, kind)
                    }
                    None => None,
                };
                let mut item = self.cast_item(actor, card, [0; 6]);
                Self::configure_sneak(&mut item);
                if let Some(SneakPermission::Source { kind, .. }) = permission {
                    self.record_source_cast_finality(&item, kind);
                }
                self.open_payment_announcement_configured(
                    item,
                    Counters::default(),
                    None,
                    None,
                    |announcement| {
                        announcement.limited_cast_permission = graveyard_source
                            .map(LimitedCastPermission::GraveyardSource)
                            .map(Box::new);
                    },
                );
            }
            Action::AnnounceDisguise { card }
            | Action::AnnounceDisguiseGraveyard { card, .. }
            | Action::AnnounceSourceGraveyardDisguise { card, .. }
            | Action::AnnounceMorph { card }
            | Action::AnnounceMorphGraveyard { card, .. }
            | Action::AnnounceSourceGraveyardMorph { card, .. } => {
                let method = match action {
                    Action::AnnounceMorph { .. }
                    | Action::AnnounceMorphGraveyard { .. }
                    | Action::AnnounceSourceGraveyardMorph { .. } => CastMethod::Morph,
                    _ => CastMethod::Disguise,
                };
                if self.state.outside_play.is_some() {
                    assert_eq!(self.commit_outside_face_down(method), card);
                }
                let graveyard_source = match action {
                    Action::AnnounceSourceGraveyardDisguise {
                        source, play_kind, ..
                    }
                    | Action::AnnounceSourceGraveyardMorph {
                        source, play_kind, ..
                    } => {
                        if !play_kind.consumed_on_cast_commit() {
                            self.use_source_play(actor, source, play_kind);
                        }
                        self.deferred_graveyard_source_play(source, play_kind)
                    }
                    _ => None,
                };
                let during_resolution =
                    matches!(self.state.pending, Pending::ResolutionCasts { .. });
                if during_resolution {
                    let object = self.object_ref(card);
                    self.state
                        .resolution_free_casts
                        .as_mut()
                        .ok_or(Error::InvalidState("suspended cast"))?
                        .remaining
                        .retain(|r| *r != object);
                }
                let mut item = self.cast_face_down_item(actor, card, method);
                item.cast
                    .as_mut()
                    .ok_or(Error::InvalidState("cast record"))?
                    .method = method;
                if let Action::AnnounceSourceGraveyardDisguise { play_kind, .. }
                | Action::AnnounceSourceGraveyardMorph { play_kind, .. } = action
                {
                    self.record_source_cast_finality(&item, play_kind);
                }
                if during_resolution {
                    let free = self
                        .state
                        .resolution_free_casts
                        .as_mut()
                        .ok_or(Error::InvalidState("suspended cast"))?;
                    if free.casts_remaining.is_some() || free.remaining_mana_value.is_some() {
                        free.pending_cast = Some((
                            item.id,
                            item.source
                                .ok_or(Error::InvalidState("casting source"))?
                                .object,
                        ));
                    }
                    self.isolate_linked_paid_resolution_cast(&mut item);
                }
                self.open_payment_announcement_configured(
                    item,
                    Counters::default(),
                    None,
                    None,
                    |announcement| {
                        if let Some(play) = graveyard_source {
                            announcement.limited_cast_permission =
                                Some(Box::new(LimitedCastPermission::GraveyardSource(play)));
                        }
                    },
                );
            }
            Action::AnnounceLinkedAlternative {
                object,
                source,
                method,
            } => {
                self.start_linked_alternative(actor, object, source, method);
            }
            Action::AnnounceDash {
                object,
                face,
                origin,
                flash_surcharge,
            } => {
                let cost = face
                    .definition(self.state.objects[object.card as usize].card)
                    .and_then(Card::dash_cost)
                    .ok_or(Error::InvalidState("approved Dash cost"))?;
                self.start_paid_cast_alternative(
                    actor,
                    object.card,
                    face,
                    PaidCastAlternative::Dash(cost),
                    flash_surcharge,
                    origin,
                );
            }
            Action::AnnounceBlitzWithOrigin {
                object,
                origin,
                flash_surcharge,
            } => {
                self.start_blitz_with_origin(actor, object, origin, flash_surcharge);
            }
            Action::AnnounceBlitz { object } => {
                if self.state.outside_play.is_some() {
                    assert_eq!(self.commit_outside_source_play(), object.card);
                }
                if matches!(self.state.pending, Pending::ResolutionCasts { .. }) {
                    self.start_blitz_with_origin(
                        actor,
                        object,
                        PaidCastOrigin::PaidResolution,
                        false,
                    );
                } else {
                    self.start_blitz_cast(actor, object.card, None);
                }
            }
            Action::AnnounceWarp { card } => {
                self.start_warp_cast(actor, card, CastFace::Normal, false, None);
            }
            Action::AnnounceGrantedWarp {
                card,
                face,
                flash_surcharge,
                cost,
            } => {
                self.start_warp_cast(actor, card, face, flash_surcharge, Some(cost));
            }
            Action::AnnouncePlot { card } => self.begin_plot(actor, card),
            Action::AnnounceLibraryTopPlot {
                object,
                cost,
                phyrexian_life,
                x_symbols,
            } => {
                self.begin_library_top_plot(actor, object, cost, phyrexian_life, x_symbols);
            }
            Action::AnnounceForetell { object } => self.begin_foretell(actor, object),
            Action::AnnounceSuspend { object } => self.begin_suspend(actor, object),
            Action::PayPlot { payment }
            | Action::PayForetell { payment }
            | Action::PaySuspend { payment } => self.finish_plot(payment),
            Action::AnnounceForetold {
                object,
                face,
                flash_surcharge,
            } => {
                let definition = face
                    .definition(self.state.objects[object.card as usize].card)
                    .ok_or(Error::InvalidState("validated foretold face"))?;
                let granted = self
                    .foretold_face_cost(object, face, definition)
                    .ok_or(Error::InvalidState("validated foretell permission"))?;
                let mut item = self.cast_item(actor, object.card, [0; 6]);
                self.set_cast_face(&mut item, face);
                Self::configure_foretold_cast(&mut item, flash_surcharge, granted.is_some());
                self.open_payment_announcement_configured(
                    item,
                    Counters::default(),
                    None,
                    None,
                    |a| a.foretold_face = granted,
                );
            }
            Action::BeginFaceUp { object, cost } => {
                self.begin_face_up(actor, object, cost, None, false)
            }
            Action::BeginMorphFaceUp { object, cost } => {
                self.begin_face_up(actor, object, cost, None, true)
            }
            Action::TurnFaceUpRevealing { object, reveal } => {
                self.turn_face_up_revealing(actor, object, reveal);
            }
            Action::BeginFaceUpX {
                object,
                cost,
                x_symbols,
            } => self.begin_face_up(actor, object, cost, Some(x_symbols), false),
            Action::PayFaceUp { payment } => self.finish_face_up(payment),
            Action::AbortFaceUpPayment => self.finish_cast_rollback(false),
            Action::BeginRoomUnlock { object, door, cost } => {
                self.begin_room_unlock(actor, object, door, cost)
            }
            Action::PayRoomUnlock { payment } => self.finish_room_unlock(payment),
            Action::AbortRoomUnlock => self.finish_cast_rollback(false),
            Action::ChooseRoomDoor {
                object,
                door,
                change,
            } => self.choose_room_door(object, door, change),
            Action::AnnouncePlotted { card } | Action::AnnouncePlottedFace { card, .. } => {
                let mut item = self.cast_item(actor, card, [0; 6]);
                if let Action::AnnouncePlottedFace { face, .. } = action {
                    self.set_cast_face(&mut item, face);
                }
                item.cast
                    .as_mut()
                    .ok_or(Error::InvalidState("cast record"))?
                    .method = CastMethod::Plot;
                if item
                    .source
                    .ok_or(Error::InvalidState(
                        "cast or activated ability has a source",
                    ))?
                    .card
                    .x_symbols()
                    > 0
                {
                    item.x = Some(0);
                }
                self.open_payment_announcement(item, Counters::default(), None);
            }
            Action::AnnounceMayhem { card } | Action::AnnounceGrantedMayhem { card, .. } => {
                let (method, face, flash_surcharge) = match action {
                    Action::AnnounceGrantedMayhem {
                        face,
                        flash_surcharge,
                        ..
                    } => (CastMethod::GrantedMayhem, face, flash_surcharge),
                    _ => (CastMethod::Mayhem, CastFace::Normal, false),
                };
                if matches!(self.state.pending, Pending::ResolutionCasts { .. }) {
                    self.cast_during_resolution_with_cost(
                        actor,
                        self.object_ref(card),
                        face,
                        Some(method),
                    );
                } else {
                    let mut item = self.cast_item(actor, card, [0; 6]);
                    self.set_cast_face(&mut item, face);
                    let cast = item
                        .cast
                        .as_mut()
                        .ok_or(Error::InvalidState("cast record"))?;
                    cast.method = method;
                    cast.flash_surcharge = flash_surcharge;
                    if method == CastMethod::Mayhem
                        && item
                            .source
                            .ok_or(Error::InvalidState("Mayhem source"))?
                            .card
                            .x_symbols()
                            > 0
                    {
                        item.x = Some(0);
                    }
                    self.open_payment_announcement(item, Counters::default(), None);
                }
            }
            Action::AnnounceHarmonize { card } | Action::AnnounceGrantedHarmonize { card, .. } => {
                let (method, face) = match action {
                    Action::AnnounceGrantedHarmonize { face, .. } => {
                        (CastMethod::GrantedHarmonize, face)
                    }
                    _ => (CastMethod::Harmonize, CastFace::Normal),
                };
                if matches!(self.state.pending, Pending::ResolutionCasts { .. }) {
                    self.cast_during_resolution_with_cost(
                        actor,
                        self.object_ref(card),
                        face,
                        Some(method),
                    );
                } else {
                    let mut item = self.cast_item(actor, card, [0; 6]);
                    self.set_cast_face(&mut item, face);
                    self.configure_harmonize_cast(&mut item, method);
                    self.open_payment_announcement(item, Counters::default(), None);
                }
            }
            Action::AnnounceFlashback { card }
                if matches!(self.state.pending, Pending::ResolutionCasts { .. }) =>
            {
                self.cast_during_resolution_with_cost(
                    actor,
                    self.object_ref(card),
                    CastFace::Normal,
                    Some(CastMethod::Flashback),
                );
            }
            Action::AnnounceFlashback { card } => {
                let mut item = self.cast_item(actor, card, [0; 6]);
                item.cast
                    .as_mut()
                    .ok_or(Error::InvalidState("cast record"))?
                    .method = CastMethod::Flashback;
                if !item
                    .source
                    .ok_or(Error::InvalidState("object source"))?
                    .card
                    .flashback_uses_counter_x()
                    && item
                        .source
                        .ok_or(Error::InvalidState(
                            "cast or activated ability has a source",
                        ))?
                        .card
                        .x_symbols()
                        > 0
                {
                    item.x = Some(0);
                }
                self.state.objects[card as usize].flashback = true;
                self.open_payment_announcement(item, Counters::default(), None);
            }
            Action::AnnounceBorrowedAbility {
                card,
                exiled,
                ability,
                counter_payment,
            }
            | Action::AnnounceGraveyardBorrowedAbility {
                card,
                graveyard: exiled,
                ability,
                counter_payment,
            } => {
                let item = self.borrowed_activation_item(actor, card, exiled, ability);
                self.open_payment_announcement(item, counter_payment, None);
            }
            Action::AnnounceBorrowedMana {
                card,
                exiled,
                ability,
                counter_payment,
                production,
            }
            | Action::AnnounceGraveyardBorrowedMana {
                card,
                graveyard: exiled,
                ability,
                counter_payment,
                production,
            } => {
                let item = self.borrowed_activation_item(actor, card, exiled, ability);
                self.open_payment_announcement(item, counter_payment, Some(production));
            }
            Action::ActivateBorrowedMana {
                card,
                exiled,
                ability,
                counter_payment,
                payment,
                production,
            }
            | Action::ActivateGraveyardBorrowedMana {
                card,
                graveyard: exiled,
                ability,
                counter_payment,
                payment,
                production,
            } => {
                let item = self.borrowed_activation_item(actor, card, exiled, ability);
                self.activate_borrowed_mana(item, counter_payment, payment, production);
            }
            Action::AnnounceInheritedAbility {
                source,
                slot,
                counter_payment,
            } => {
                let item = self.inherited_activation_item(actor, source, slot);
                self.open_payment_announcement(item, counter_payment, None);
            }
            Action::AnnounceInheritedMana {
                source,
                slot,
                counter_payment,
                production,
            } => {
                let item = self.inherited_activation_item(actor, source, slot);
                self.open_payment_announcement(item, counter_payment, Some(production));
            }
            Action::ActivateInheritedMana {
                source,
                slot,
                counter_payment,
                payment,
                production,
            } => {
                let item = self.inherited_activation_item(actor, source, slot);
                self.activate_borrowed_mana(item, counter_payment, payment, production);
            }
            Action::AnnounceActivate {
                card,
                ability,
                counter_payment,
            } => {
                let item = self.activation_item(actor, card, ability);
                self.open_payment_announcement(item, counter_payment, None);
            }
            Action::AnnounceMana {
                card,
                ability,
                counter_payment,
                production,
            } => {
                let item = self.activation_item(actor, card, ability);
                self.open_payment_announcement(item, counter_payment, Some(production));
            }
            Action::AnnounceManaWithSacrifice {
                source,
                ability,
                sacrifice,
            } => self.announce_mana_with_sacrifice(actor, source, ability, sacrifice),
            Action::ChooseEndure { put_counters } => self.choose_endure(put_counters),
            Action::ChooseDungeon { dungeon } => self.choose_dungeon(dungeon),
            Action::ChooseDungeonRoom { room } => self.choose_dungeon_room(room),
            Action::BeginConvoke => self.begin_contributors(convoke::ContributorKind::Convoke),
            Action::ChooseHarmonizer { object } => self.choose_harmonizer(object),
            Action::BeginImprovise => self.begin_contributors(convoke::ContributorKind::Improvise),
            Action::BeginDelve => self.begin_contributors(convoke::ContributorKind::Delve),
            Action::BeginWaterbend | Action::BeginCreatureTapPayment => {
                self.begin_tap_payment();
            }
            Action::BeginOrderedCosts => self.begin_ordered_costs(),
            Action::ChooseImproviser { object } => self.choose_improviser(object),
            Action::ChooseDelver { object } => self.choose_delver(object),
            Action::ChooseWaterbender { object } | Action::ChooseCreatureTapPayment { object } => {
                self.choose_tap_payment_contributor(object);
            }
            Action::ChooseConvoker {
                object,
                contribution,
            } => self.choose_convoker(object, contribution),
            Action::ChooseManaRollback { keep } => self.choose_mana_rollback(keep),
            Action::PayCosts { payment } => {
                let a = self
                    .state
                    .announcing
                    .as_mut()
                    .ok_or(Error::InvalidState("active announcement"))?;
                a.payment = Some(payment);
                if let Some(c) = &mut a.cast_costs
                    && let Some(index) = c
                        .clauses
                        .iter()
                        .position(|r| r.clause == CastCostClause::Mana && !r.paid)
                {
                    c.active = Some(index as u16);
                }
                self.finish_announcement();
            }
            Action::Cast {
                card,
                target,
                payment,
            } => {
                let (mut item, purpose) = self.direct_cast_item(actor, card, target, payment)?;
                if let Some(target) = target {
                    let bound = self.bind_target(target);
                    self.target_becomes_bound(&item, bound);
                    item.targets.push(bound);
                }
                self.pay_spell_mana(&mut item, payment, purpose);
                self.push_stack_item(item);
                self.state.passes = 0;
            }
            Action::Activate {
                card,
                ability,
                target,
                payment,
                counter_payment,
            } => {
                let mut item = self.activation_item(actor, card, ability);
                self.begin_direct_activation_on_stack(&mut item);
                if let Some(target) = target {
                    let bound = self.bind_target(target);
                    self.state
                        .stack
                        .iter_mut()
                        .find(|entry| entry.id == item.id)
                        .ok_or(Error::InvalidState("direct activation on stack"))?
                        .targets
                        .push(bound);
                    self.target_becomes_bound(&item, bound);
                    item.targets.push(bound);
                }
                item.allocate_single_target();
                self.state
                    .stack
                    .iter_mut()
                    .find(|entry| entry.id == item.id)
                    .ok_or(Error::InvalidState("direct activation on stack"))?
                    .target_allocations = item.target_allocations.clone();
                if let Some(phase) = self.pay_activation(&mut item, payment, counter_payment) {
                    self.suspend_activation_payment(
                        item,
                        phase,
                        ActivationCostRoute::Printed,
                        activations::ActivationPaymentCompletion::DirectStack,
                    );
                } else {
                    self.finish_direct_activation_on_stack(item);
                    self.state.passes = 0;
                }
            }
            Action::ActivateMana {
                card,
                ability,
                payment,
                counter_payment,
                production,
            } => {
                let mut item = self.activation_item(actor, card, ability);
                if self.start_direct_mana_output(
                    item.clone(),
                    counter_payment.clone(),
                    payment,
                    production,
                ) {
                    return Ok(());
                }
                let definition = self.state.objects[card as usize]
                    .card
                    .activation(ability)
                    .mana_production()
                    .ok_or(Error::InvalidState("mana production"))?;
                let quality = self.mana_quality(definition, card);
                if let Some(phase) = self.pay_activation(&mut item, payment, counter_payment) {
                    self.suspend_activation_payment(
                        item,
                        phase,
                        ActivationCostRoute::Printed,
                        activations::ActivationPaymentCompletion::DirectMana {
                            actor,
                            card,
                            production,
                            quality,
                        },
                    );
                } else {
                    self.add_mana_tap_event(
                        actor,
                        item.source
                            .ok_or(Error::InvalidState("mana ability source"))?
                            .object,
                        item.tap_mana_bonus(self),
                        production,
                        quality,
                    );
                    self.committed_mana_followups(&item);
                    self.reopen_evidence_after_mana_sacrifice(card);
                }
            }
            Action::ChooseManaLotSpend { .. } => unreachable!("allocation handled transactionally"),
            Action::ChooseMana { production } => {
                if self.mana_tap_bonus_active() {
                    self.choose_mana_tap_bonus(production);
                    return Ok(());
                }
                if self
                    .state
                    .announcing
                    .as_ref()
                    .is_some_and(|a| a.mana_output.is_some())
                {
                    let mut a = self
                        .state
                        .announcing
                        .take()
                        .ok_or(Error::InvalidState("paid mana announcement"))?;
                    self.complete_mana_output(&mut a, production);
                    return Ok(());
                }
                let quality = self
                    .state
                    .mana_lots
                    .as_mut()
                    .and_then(|state| state.effect_quality.take());
                let Pending::EffectMana { recipients, .. } = self.state.pending else {
                    unreachable!("resolved mana choice");
                };
                for recipient in [Player::P0, Player::P1] {
                    if recipients[recipient.index()] {
                        self.add_quality_mana(recipient, production, quality);
                    }
                }
                self.finish_top_mana_offer();
                self.try_run_program().map_err(Error::InvalidState)?;
            }
            Action::BeginActivate {
                card,
                ability,
                payment,
                counter_payment,
            } => {
                let item = self.activation_item(actor, card, ability);
                if self.start_announcement(item, false) {
                    let announcement = self
                        .state
                        .announcing
                        .as_mut()
                        .ok_or(Error::InvalidState("active announcement"))?;
                    announcement.payment = Some(payment);
                    announcement.counter_payment = counter_payment;
                } else {
                    let mut item = self
                        .state
                        .stack
                        .last()
                        .ok_or(Error::InvalidState("stack item"))?
                        .clone();
                    if let Some(phase) = self.pay_activation(&mut item, payment, counter_payment) {
                        self.suspend_activation_payment(
                            item,
                            phase,
                            ActivationCostRoute::Printed,
                            activations::ActivationPaymentCompletion::AlreadyOnStack,
                        );
                    } else {
                        self.finish_direct_activation_on_stack(item);
                    }
                }
            }
            Action::BeginCast { card, payment } => {
                let (item, _) = self.direct_cast_item(actor, card, None, payment)?;
                if self.start_announcement(item, false) {
                    self.state
                        .announcing
                        .as_mut()
                        .ok_or(Error::InvalidState("active announcement"))?
                        .payment = Some(payment);
                } else {
                    let mut item = self
                        .state
                        .stack
                        .last()
                        .ok_or(Error::InvalidState("stack item"))?
                        .clone();
                    let purpose = self.purpose_for_item(&item);
                    self.pay_spell_mana(&mut item, payment, purpose);
                    *self
                        .state
                        .stack
                        .last_mut()
                        .ok_or(Error::InvalidState("stack item"))? = item;
                    self.record_cast(
                        actor,
                        self.state.objects[card as usize].card,
                        Some(self.state.stack.len() - 1),
                    );
                }
            }
            Action::KeepRole { object } => self.keep_role(object),
            Action::KeepLegend { object } => self.keep_legend(object),
            Action::ChooseCollectEvidence { collect } => {
                self.state
                    .announcing
                    .as_mut()
                    .ok_or(Error::InvalidState("active announcement"))?
                    .item
                    .cast
                    .as_mut()
                    .ok_or(Error::InvalidState("cast record"))?
                    .evidence = Some(collect);
                self.continue_announcement_choices(false);
            }
            Action::ChooseEvidence { object } => self.choose_evidence(object),
            Action::FinishEvidence => self.finish_evidence(),
            Action::DeclineEvidence => self.decline_evidence(),
            Action::ChooseExplore { graveyard, .. } => self.finish_explore(graveyard),
            Action::ChooseManifest { object } => self.choose_manifest(object),
            Action::ChooseCasualty { pay } => self.choose_casualty(pay),
            Action::ChooseConspire { pay } => self.choose_conspire(pay),
            Action::ChooseBeholdType {
                creature_type: kind,
            } => self.choose_behold_type(kind),
            Action::PayConspire { objects } => self.pay_conspire_clause(objects),
            Action::ChooseCastCost { clause } => self.choose_cast_cost(clause),
            Action::PayCasualty { object } => self.pay_casualty_clause(object),
            Action::ChooseBargain { sacrifice } => self.choose_bargain(sacrifice),
            Action::ChooseMobilizeDefender { defender } => self.choose_mobilize_defender(defender),
            Action::ChooseBlight { pay } => self.choose_blight(pay),
            Action::PayBlight { object } => self.pay_blight(object),
            Action::Blight { object } => self.choose_effect_object(actor, object),
            Action::PaySneakReturn { object } => self.pay_sneak_return(object),
            Action::PayWebSlingingReturn { object } => self.pay_web_slinging_return(object),
            Action::PayBeamMeUpReturn { object } => self.pay_beam_me_up_return(object),
            Action::ChooseTeamwork { pay } => self.choose_teamwork(pay),
            Action::ChooseTeammate { object } => self.choose_teammate(object),
            Action::FinishTeamwork => self.finish_teamwork(),
            Action::ChooseSaddler { object } => self
                .state
                .saddle_payment
                .as_mut()
                .ok_or(Error::InvalidState("saddle payment"))?
                .selected
                .push(object),
            Action::FinishSaddle => self.finish_saddle_payment(),
            Action::ChooseCrewer { object } => self.choose_crewer(object),
            Action::FinishCrew => self.finish_crew_payment(),
            Action::ChooseSourceCounterAmount { amount } => {
                self.choose_source_counter_amount(amount)
            }
            Action::ChoosePlayerCounterAmount { amount } => {
                self.complete_variable_player_counter_payment(amount);
            }
            Action::ChooseX { value }
                if matches!(self.state.pending, Pending::FaceUpPayment { .. }) =>
            {
                self.choose_face_up_x(value);
            }
            Action::ChooseX { value } if matches!(self.state.pending, Pending::PlotX { .. }) => {
                self.choose_plot_x(value);
            }
            Action::ChooseX { value }
                if matches!(self.state.pending, Pending::ResolutionX { .. }) =>
            {
                if self.choosing_evidence_x() {
                    self.choose_resolution_evidence_x(value);
                    return Ok(());
                }
                self.choose_variable_resolution_mana_amount(value);
            }
            Action::ChooseX { value }
                if self
                    .state
                    .announcing
                    .as_ref()
                    .is_some_and(Announcement::needs_cost_discount_count) =>
            {
                self.state
                    .announcing
                    .as_mut()
                    .ok_or(Error::InvalidState("active announcement"))?
                    .declare_cost_discount_count(value);
                self.continue_announcement_choices(false);
            }
            Action::ChooseX { value }
                if self
                    .state
                    .announcing
                    .as_ref()
                    .is_some_and(Announcement::needs_casualty_x) =>
            {
                self.state
                    .announcing
                    .as_mut()
                    .ok_or(Error::InvalidState("active announcement"))?
                    .choose_casualty_x(value);
                self.continue_announcement_choices(false);
            }
            Action::ChooseX { value } => {
                let a = self
                    .state
                    .announcing
                    .as_mut()
                    .ok_or(Error::InvalidState("active announcement"))?;
                a.declare_x(value);
                if a.item.pays_x_life() {
                    a.add_life_cost(value);
                }
                let a = self.state.active_announcement();
                let plan = self.chosen_x_target_plan(a, value);
                self.state
                    .announcing
                    .as_mut()
                    .ok_or(Error::InvalidState("active announcement"))?
                    .plan = plan;
                self.continue_announcement_choices(false);
            }
            Action::ChooseLibraryCastPermission { with_counter } => {
                self.select_library_entry_counter(with_counter)
            }
            Action::ChooseDefiler { pay } => self.choose_defiler(pay),
            Action::ChooseKicker { pay } => self.choose_kicker_costs(u8::from(pay), false),
            Action::ChooseKickerCosts { slots } => self.choose_kicker_costs(slots, true),
            Action::ChooseWaterbendCost { pay } => {
                self.state
                    .announcing
                    .as_mut()
                    .ok_or(Error::InvalidState("active announcement"))?
                    .item
                    .cast
                    .as_mut()
                    .ok_or(Error::InvalidState("cast record"))?
                    .waterbend = Some(pay);
                self.continue_announcement_choices(false);
            }
            Action::ChooseCastBehold { pay } => self.choose_cast_behold(pay),
            Action::ChooseBeholdCost { object } => self.pay_behold_cost(object),
            Action::ChooseGift { beneficiary } => self.choose_gift(beneficiary),
            Action::ChooseOffspring { pay } => {
                self.state
                    .announcing
                    .as_mut()
                    .ok_or(Error::InvalidState("active announcement"))?
                    .item
                    .cast
                    .as_mut()
                    .ok_or(Error::InvalidState("cast record"))?
                    .offspring = Some(pay);
                self.continue_announcement_choices(false);
            }
            Action::ChooseSpellCost { cost } | Action::ChooseActivationCost { cost } => {
                self.choose_mana_cost(cost)
            }
            Action::ChooseSpellReductionOrder { generic } => {
                let a = self
                    .state
                    .announcing
                    .as_mut()
                    .ok_or(Error::InvalidState("active announcement"))?;
                let costs = a
                    .spell_order_costs
                    .take()
                    .ok_or(Error::InvalidState("pending reduction order"))?;
                a.total_cost = Some(
                    *costs
                        .iter()
                        .find(|cost| cost.generic == generic)
                        .ok_or(Error::InvalidState("legal reduction order"))?,
                );
                self.state.pending = Pending::Targets {
                    player: a.item.controller,
                };
                self.finish_announcement();
            }
            Action::ChooseMode { mode } => self.choose_mode(mode),
            Action::FinishStackTargets => self.finish_stack_targets(),
            Action::ChooseSpellCopyOrder { original } => {
                self.choose_resolution_spell_copy(original);
            }
            Action::AllocateTargetAmount { amount } => self.choose_target_amount(amount),
            Action::SetStackTarget { index, target } => self.set_stack_target(index, target),
            Action::RestoreStackTarget { index } => self.restore_stack_target(index),
            Action::ChooseTargetCardType { target, type_mask } => {
                self.bind_announced_target(target, Some(type_mask));
            }
            Action::ChooseTargetColor { target, color } => {
                self.bind_announced_target(target, Some(1 << color.index()));
            }
            Action::ChooseTarget { target } => self.bind_announced_target(target, None),
            Action::FinishTargets => self.finish_target_group(),
            Action::Attack { card } => self.state.selected_attackers.push(Attacker {
                card,
                defender: Some(CombatDefender::Player(actor.other())),
                blocked: false,
            }),
            Action::AttackPlaneswalker { card, defender } => {
                self.state.selected_attackers.push(Attacker {
                    card,
                    defender: Some(CombatDefender::Planeswalker(defender)),
                    blocked: false,
                })
            }
            Action::AttackBattle { card, defender } => {
                self.state.selected_attackers.push(Attacker {
                    card,
                    defender: Some(CombatDefender::Battle(defender)),
                    blocked: false,
                })
            }
            Action::CancelAttackDeclaration => self.state.selected_attackers.clear(),
            Action::AbortAttackPayment | Action::AbortBlockPayment => {
                self.finish_cast_rollback(false)
            }
            Action::FinishAttackers => self.begin_attack_declaration(actor),
            Action::ChooseEnlist { contributor } => self.choose_enlist(actor, contributor),
            Action::ChooseAttackExert { exert } => self.choose_attack_exert(actor, exert),
            Action::PayAttackExert {
                attacker,
                ability_line,
            } => self.pay_one_attack_exertion(actor, attacker, ability_line),
            Action::PayEnlist { contributor } => {
                self.pay_one_enlist_contributor(actor, contributor)
            }
            Action::ChooseAttackReturn { object } => self.pay_attack_return(object),
            Action::PayAttackCost { payment } | Action::PayBlockCost { payment } => {
                self.pay_combat_tax(actor, payment)
            }
            Action::Block { blocker, attacker } => self.record_block(blocker, attacker),
            Action::CancelBlockDeclaration => self.clear_block_declaration(),
            Action::FinishBlockers => {
                let defender = self.state.active.other();
                let generic = self.block_declaration_tax(&self.block_taxes());
                if generic == 0 {
                    self.finish_block_declaration(defender);
                } else {
                    self.begin_combat_rollback(defender);
                    let blocks = self
                        .state
                        .selected_blocks
                        .iter()
                        .map(|&(blocker, attacker)| {
                            (self.object_ref(blocker), self.object_ref(attacker))
                        })
                        .collect();
                    self.start_combat_payment(defender, generic, CombatDeclaration::Block(blocks));
                }
            }
            Action::ChooseDamageAsUnblocked { accept, .. } => {
                if accept {
                    let choice = self
                        .state
                        .damage_choices
                        .pop_last()
                        .ok_or(Error::InvalidState("damage choices"))?;
                    if let Some(target) = self.combat_defender_target(choice.defender) {
                        self.queue_hit(choice.source, target, choice.remaining, true);
                    }
                } else {
                    let current = self.state.damage_choices.len() - 1;
                    self.state
                        .damage_choices
                        .get_mut(current)
                        .ok_or(Error::InvalidState("damage choices"))?
                        .as_unblocked_available = false;
                }
                self.advance_damage_choices();
            }
            Action::AssignDamage { target, amount } => {
                let Target::Card(recipient) = target else {
                    unreachable!()
                };
                self.commit_combat_damage_assignment(recipient, amount);
                self.advance_damage_choices();
            }
            Action::ChoosePermanentType {
                permanent_type: kind,
            } => {
                self.destroy_permanents_of_type(kind);
                self.try_run_program().map_err(Error::InvalidState)?;
            }
            Action::ChooseSacrificeNumber { value } => {
                let item = self
                    .state
                    .resolving
                    .as_ref()
                    .ok_or(Error::InvalidState("active resolution"))?
                    .item
                    .clone();
                if !self.start_program_choice(
                    &item,
                    EffectChoiceKind::Sacrifice,
                    PlayerSet::Each,
                    SacrificeFilter::CREATURE,
                    AmountValue::Fixed(value),
                    None,
                ) {
                    self.try_run_program().map_err(Error::InvalidState)?;
                }
            }
            Action::ChoosePowerThreshold { value } => {
                self.destroy_creatures_by_stats(|stats| stats.power >= i128::from(value));
                self.try_run_program().map_err(Error::InvalidState)?;
            }
            Action::ReplaceColorWord { .. } | Action::ReplaceLandWord { .. } => {
                self.apply_text_change(action)?;
                self.try_run_program().map_err(Error::InvalidState)?;
            }
            Action::ChooseBasicLandType { land_type } => {
                let Pending::ResolutionBasicLandType { replace, .. } = self.state.pending else {
                    return Err(Error::InvalidState("basic land type choice"));
                };
                self.choose_target_basic_land_type_until_cleanup(land_type, replace);
                self.try_run_program().map_err(Error::InvalidState)?;
            }
            Action::ChooseResolutionCardType { card_type } => {
                self.state
                    .resolving
                    .as_mut()
                    .ok_or(Error::InvalidState("active resolution"))?
                    .facts
                    .get_or_insert_default()
                    .card_type = Some(card_type);
                self.try_run_program().map_err(Error::InvalidState)?;
            }
            Action::ChooseResolutionColors { colors } => {
                let resolution = self
                    .state
                    .resolving
                    .as_ref()
                    .ok_or(Error::InvalidState("color choice resolution"))?;
                let targets = self.permanent_subjects(&resolution.item, Subject::Targets);
                self.set_color_effects(
                    &targets,
                    colors,
                    crate::cards::AnimationDuration::EndOfTurn,
                );
                self.try_run_program().map_err(Error::InvalidState)?;
            }
            Action::ChooseResolutionColor { color } => {
                let resolution = self
                    .state
                    .resolving
                    .as_mut()
                    .ok_or(Error::InvalidState("color choice resolution"))?;
                if resolution.pc > 0
                    && matches!(
                        resolution.program[resolution.pc - 1],
                        Instruction::ChooseColor
                    )
                {
                    resolution.chosen_color = Some(color);
                } else {
                    self.choose_source_color_and_hexproof(color);
                }
                self.try_run_program().map_err(Error::InvalidState)?;
            }
            Action::ChooseKeyword { index } => {
                let Pending::KeywordChoice {
                    recipients,
                    choices,
                    ..
                } = &self.state.pending
                else {
                    unreachable!()
                };
                let ids: Vec<_> = recipients
                    .iter()
                    .filter(|r| self.on_battlefield(r.card) && self.object_ref(r.card) == **r)
                    .map(|r| r.card)
                    .collect();
                let keywords = choices[usize::from(index)];
                let source = self
                    .state
                    .resolving
                    .as_ref()
                    .ok_or(Error::InvalidState("active resolution"))?
                    .item
                    .source
                    .ok_or(Error::InvalidState(
                        "cast or activated ability has a source",
                    ))?
                    .object;
                self.grant_keyword_effects(&ids, source, keywords);
                self.try_run_program().map_err(Error::InvalidState)?;
            }
            Action::ChooseSourceCounterKind { counter } => {
                let Pending::SourceCounterKind { source, .. } = self.state.pending else {
                    unreachable!()
                };
                self.effect_counters(
                    vec![(source, Counters::of(counter, 1))],
                    replacements::ResumeMode::Program,
                );
                self.try_run_program().map_err(Error::InvalidState)?;
            }
            Action::ChooseTargetCounterKindToPut { counter } => {
                let Pending::TargetCounterKindToPut { target, choice, .. } = self.state.pending
                else {
                    unreachable!()
                };
                let mut counters = Counters::of(counter, 1);
                for &(kind, amount) in choice.fixed {
                    counters.add(kind, amount);
                }
                self.effect_counters(vec![(target, counters)], replacements::ResumeMode::Program);
                self.try_run_program().map_err(Error::InvalidState)?;
            }
            Action::AdjustTargetCounter {
                target,
                counter,
                add,
            } => {
                self.choose_target_counter_adjustment(target, counter, add);
            }
            Action::ChooseEntrantCounterKind { object, counter } => {
                self.record_remembered_counter_recipient(counter, object);
                self.try_run_program().map_err(Error::InvalidState)?;
            }
            Action::ChooseTargetExistingCounterKindToPut { counter } => {
                let Pending::TargetExistingCounterKindToPut {
                    player,
                    target: CounterRecipient::Permanent(target),
                } = self.state.pending
                else {
                    unreachable!()
                };
                self.effect_counter_by(
                    target.card,
                    counter,
                    1,
                    player,
                    replacements::ResumeMode::Program,
                );
                self.try_run_program().map_err(Error::InvalidState)?;
            }
            Action::ChooseToken { token }
                if matches!(self.state.pending, Pending::Replacement { .. }) =>
            {
                self.choose_optional_replacement(true, Some(token));
            }
            Action::ChooseToken { token } => {
                self.create_tokens(actor, token, 1, false);
                self.try_run_program().map_err(Error::InvalidState)?;
            }
            Action::ProliferatePermanent { object } => {
                self.state
                    .resolving
                    .as_mut()
                    .ok_or(Error::InvalidState("active resolution"))?
                    .proliferate
                    .as_mut()
                    .ok_or(Error::InvalidState("proliferate"))?
                    .permanents
                    .push(object);
            }
            Action::ProliferatePlayer { player } => {
                self.state
                    .resolving
                    .as_mut()
                    .ok_or(Error::InvalidState("active resolution"))?
                    .proliferate
                    .as_mut()
                    .ok_or(Error::InvalidState("proliferate"))?
                    .players |= 1 << player.index();
            }
            Action::FinishProliferate => {
                self.finish_proliferate();
                self.try_run_program().map_err(Error::InvalidState)?;
            }
            Action::AnnounceSourceGrant { source, ability } => {
                self.announce_controlled_activation_grant(source, source, ability)
            }
            Action::SelectGraveyardReturn { object } if self.learning() => {
                self.state
                    .outside_game
                    .as_mut()
                    .ok_or(Error::InvalidState("outside game"))?
                    .choice = None;
                self.stage_entries(
                    vec![self.entry_move(object.card, Zone::Battlefield, false)],
                    None,
                );
                self.try_run_program().map_err(Error::InvalidState)?;
            }
            Action::ChooseEffectObject { object }
                if matches!(
                    self.state.pending,
                    Pending::RevealedLibraryLifeChoice { .. }
                ) =>
            {
                self.choose_revealed_library_life_card(object);
            }
            Action::ChooseEffectObject { object }
                if matches!(self.state.pending, Pending::UntapStepSelection(_)) =>
            {
                self.select_untap_step_permanent(object);
            }
            Action::ChooseEffectObject { object }
                if matches!(self.state.pending, Pending::TargetCounterRemoval { .. }) =>
            {
                self.select_distributed_counter_donor(object)?;
            }
            Action::PutHandCreature { object }
            | Action::PutHandPermanent { object }
            | Action::PutHandLand { object }
            | Action::ChooseColorCounter { object }
            | Action::ChooseArmy { object }
            | Action::ChooseJace { object }
            | Action::ChoosePowerDifferenceCreature { object }
            | Action::ChooseEquipmentRecipient { recipient: object }
            | Action::ChooseLinkedCreature { object }
            | Action::SelectGraveyardReturn { object }
            | Action::ChooseEffectObject { object }
            | Action::SelectLand { object }
            | Action::SelectResolutionExile { object }
            | Action::BottomHandCard { object } => self.choose_effect_object(actor, object),
            Action::ChooseGraveyardSourceReturn { face_down } => {
                self.finish_graveyard_source_return(Some(face_down));
                self.try_run_program().map_err(Error::InvalidState)?;
            }
            Action::FinishEffectChoice => {
                let choice = self
                    .state
                    .resolving
                    .as_ref()
                    .ok_or(Error::InvalidState("active resolution"))?
                    .choice
                    .as_ref()
                    .ok_or(Error::InvalidState("pending choice"))?;
                match choice.kind {
                    kind if kind.ordered_permanent_choice() => {
                        if self.finish_ordered_permanent_choice(actor) {
                            return Ok(());
                        }
                    }
                    EffectChoiceKind::ExileRevealedNonlands { owner } => {
                        if self.finish_revealed_nonland_selection(owner) {
                            return Ok(());
                        }
                    }
                    EffectChoiceKind::RemoveLoreForSourceCounters(_) => {
                        self.finish_lore_counter_selection();
                    }
                    EffectChoiceKind::SacrificeSelection
                    | EffectChoiceKind::SacrificeSelectionForPower => {
                        self.finish_sacrifice_selection()
                    }
                    EffectChoiceKind::TapAnyUntappedPermanents => self.finish_tap_selection(),
                    EffectChoiceKind::DeployAnyRememberedExiles { .. } => {
                        self.finish_exile_deployment()
                    }
                    EffectChoiceKind::ReturnDistinctManaValuesToHand
                    | EffectChoiceKind::ReturnUpToPermanentsToHand { .. } => {
                        self.finish_permanent_return_selection();
                    }
                    EffectChoiceKind::PhaseOutControlledPermanents { .. } => {
                        self.finish_phase_out_selection();
                    }
                    EffectChoiceKind::BottomHandRememberCount => self.finish_hand_library_choice(),
                    EffectChoiceKind::BlinkControlledCreatures => self.finish_repeat_blink_choice(),
                    EffectChoiceKind::TransformAnyControlledWithSubtypes(_) => {
                        self.finish_transform_chosen_permanents(actor)
                    }
                    EffectChoiceKind::ReturnDifferentNamedPermanents => {
                        self.finish_graveyard_return_selection();
                    }
                    EffectChoiceKind::ReturnGraveyardSourceFaceUpOrDown => {
                        self.finish_graveyard_source_return(None);
                    }
                    EffectChoiceKind::ExileControlledPermanentsRemember
                    | EffectChoiceKind::ExileOwnedControlledPermanentsRemember
                    | EffectChoiceKind::ExileControlledUntilSourceLeaves { .. }
                    | EffectChoiceKind::ExileOnePerGraveyardLinked { .. } => {
                        self.finish_selected_exile();
                    }
                    EffectChoiceKind::CopyDifferentNamedPermanents => {
                        self.finish_copy_different_named_permanents();
                    }
                    EffectChoiceKind::ExileFaceUpDisguiseCreatures => {
                        self.finish_exiling_face_up_disguise_creatures();
                    }
                    EffectChoiceKind::DestroyNonbasicLandsForEachPlayer => {
                        self.finish_destroy_nonbasic_lands_for_each_player();
                    }
                    EffectChoiceKind::ReturnDiscardedByManaValue { .. }
                    | EffectChoiceKind::HandCreatures { .. } => self.enter_selected_cards(),
                    EffectChoiceKind::SaddleRider(effect) => {
                        self.finish_saddle_rider_choice(effect)
                    }
                    EffectChoiceKind::ExileGraveyardCreaturesReflexive { ability } => {
                        self.finish_reflexive_graveyard_exile(ability);
                    }
                    _ => unreachable!("explicitly finished resolution selection"),
                }
                self.try_run_program().map_err(Error::InvalidState)?;
            }
            Action::FinishGraveyardReturn => {
                self.finish_graveyard_return_selection();
                self.try_run_program().map_err(Error::InvalidState)?;
            }
            Action::FinishLandSelection => {
                self.finish_land_selection();
                self.try_run_program().map_err(Error::InvalidState)?;
            }
            Action::DeclineHandEntry => self.decline_effect_payment(),
            Action::FinishHandSelection => {
                self.finish_creature_and_land_selection();
                self.try_run_program().map_err(Error::InvalidState)?;
            }
            Action::ChooseHandDefender { defender } => self.choose_hand_defender(defender),
            Action::Sacrifice { object } => self.choose_effect_object(actor, object),
            Action::DeclineEffectPayment => self.decline_effect_payment(),
            Action::Discard { card } if self.learning() => {
                self.state
                    .outside_game
                    .as_mut()
                    .ok_or(Error::InvalidState("outside game"))?
                    .choice = None;
                self.discard_batch_with_after(
                    &[card],
                    None,
                    Some(actor),
                    Some(discard_events::DiscardAfter::DrawFixed(actor, 1)),
                );
                self.try_run_program().map_err(Error::InvalidState)?;
            }
            Action::Discard { card } => {
                if matches!(self.state.pending, Pending::ResolutionMana { .. }) {
                    self.finish_ward_discard(card);
                } else if matches!(self.state.pending, Pending::EffectChoice { .. }) {
                    self.choose_effect_object(actor, self.object_ref(card));
                } else if matches!(self.state.pending, Pending::EffectDiscard { .. }) {
                    let resolution = self
                        .state
                        .resolving
                        .as_mut()
                        .ok_or(Error::InvalidState("active resolution"))?;
                    resolution.discards[actor.index()] -= 1;
                    resolution.selected_discards[actor.index()].push(card);
                    if let Some(discard_events::DiscardAfter::LoseLifeForDeclinedDiscard {
                        paid,
                        ..
                    }) = &mut resolution.discard_after
                    {
                        // CR 118.11–12: a legal payment remains paid when its
                        // discard event is modified by a replacement effect.
                        paid[actor.index()] = true;
                    }
                    self.try_run_program().map_err(Error::InvalidState)?;
                } else {
                    self.state.cleanup_discards.push(card);
                    if !self.above_hand_limit(actor, self.state.cleanup_discards.len()) {
                        let discarded = std::mem::take(&mut self.state.cleanup_discards);
                        self.discard_batch(&discarded, None);
                        self.finish_cleanup();
                    }
                }
            }
            Action::PutTrigger { id } => {
                let index = self
                    .state
                    .ordering_triggers
                    .iter()
                    .position(|item| item.id == id)
                    .ok_or(Error::InvalidState("apply legal"))?;
                let item = self.state.ordering_triggers.remove(index);
                if !self.start_announcement(item, true) {
                    self.continue_trigger_order();
                }
            }
            Action::SelectMilled { object } => self.select_milled(object),
            Action::FinishMilledSelection => self.finish_milled_selection(),
            Action::ChooseHandCard { object } => self.choose_hand_card(object),
            Action::ChooseEntryBatchCopy { object } => {
                self.choose_entry_batch_copy(object);
            }
            Action::ChooseSharedCreature { object } => {
                let choice = self
                    .state
                    .resolving
                    .as_ref()
                    .ok_or(Error::InvalidState("active resolution"))?
                    .choice
                    .as_ref()
                    .ok_or(Error::InvalidState("pending choice"))?;
                let player = self
                    .keep_shared_type_player(choice)
                    .ok_or(Error::InvalidState("keep shared type player"))?;
                self.choose_effect_object(player, object);
            }
            Action::ChooseCounterRemoval { counters } => {
                self.choose_permanent_counter_removal(counters)?;
            }
            Action::SelectTargetCounter { counter } => {
                let TargetCounterRemoval::Permanent(choice) = self.target_counter_removal_mut()?
                else {
                    return Err(Error::InvalidState("permanent counter removal"));
                };
                choice.selected.add(counter, 1);
            }
            Action::ChoosePlayerCounterRemoval { counters } => {
                let TargetCounterRemoval::Player(choice) = self.target_counter_removal_mut()?
                else {
                    return Err(Error::InvalidState("player counter removal"));
                };
                choice.selected = counters;
                self.finish_target_counter_removal();
            }
            Action::SelectTargetPlayerCounter { counter } => {
                if let Pending::TargetExistingCounterKindToPut {
                    player,
                    target: CounterRecipient::Player(target),
                } = self.state.pending
                {
                    let mut amounts = [[0; 5]; 2];
                    amounts[target.index()][counter.index()] = 1;
                    self.effect_counters_with_players(
                        Vec::new(),
                        amounts,
                        player,
                        replacements::ResumeMode::Program,
                    );
                    self.try_run_program().map_err(Error::InvalidState)?;
                } else {
                    let TargetCounterRemoval::Player(choice) = self.target_counter_removal_mut()?
                    else {
                        return Err(Error::InvalidState("player counter removal"));
                    };
                    let amount = choice.selected.get(counter);
                    choice.selected.set(counter, amount + 1);
                }
            }
            Action::FinishTargetCounterRemoval => self.finish_target_counter_removal(),
            Action::ChooseRevealedDiscard { object } => {
                let cause = self
                    .state
                    .resolving
                    .as_ref()
                    .ok_or(Error::InvalidState("active resolution"))?
                    .item
                    .controller;
                self.discard_batch_caused(&[object.card], None, Some(cause));
                self.try_run_program().map_err(Error::InvalidState)?;
            }
            Action::RecoverMilled { object } => self.recover_milled(object),
            Action::ChooseHandLibrarySearchZones { hand, library } => {
                self.choose_hand_library_zones(hand, library, false)
            }
            Action::ChooseGraveyardHandLibrarySearchZones {
                graveyard,
                hand,
                library,
            } => self.choose_hand_library_zones(hand, library, graveyard),
            Action::ChooseSearchZones { library, graveyard } => {
                self.choose_search_zones(library, graveyard)
            }
            Action::OpenCombinedSearchSource { source } => self.open_combined_search_source(source),
            Action::ChooseCombinedOutsideCard { index } => self.choose_combined_outside_card(index),
            Action::ChooseSearch { card } => {
                if matches!(self.state.pending, Pending::LegendarySplitSearch { .. }) {
                    self.choose_legendary_library_card(card)
                } else if self.has_hand_library_search() {
                    self.choose_hand_library_card(card)
                } else if self.has_zone_search() {
                    self.choose_zone_search_card(card)
                } else {
                    self.choose_search(card)
                }
            }
            Action::FinishSearch => {
                if matches!(self.state.pending, Pending::LegendarySplitSearch { .. }) {
                    self.finish_legendary_split_search();
                } else if matches!(self.state.pending, Pending::EffectChoice { .. }) {
                    self.finish_cover_up_search();
                } else if self.has_hand_library_search() {
                    self.finish_hand_library_search()
                } else if self.has_zone_search() {
                    self.finish_zone_search()
                } else {
                    self.finish_search(actor)
                }
            }
            Action::ChooseSearchBattlefield { card } | Action::ChooseSearchGraveyard { card } => {
                self.choose_search_distribution(actor, card);
            }
            Action::ChooseSearchShuffle { object } | Action::ChooseSearchHand { object } => {
                self.choose_search_distribution(actor, object.card);
            }
            Action::ChooseSearchDestination { destination } => {
                self.choose_search_destination(actor, destination)
            }
            Action::SelectLibrary { card } => {
                if self.draw_look_pending() {
                    self.choose_draw_look_card(card);
                } else {
                    self.choose_library_selection(card);
                }
            }
            Action::ChooseEquipmentAttachment { equipment } => {
                self.choose_equipment_attachment(actor, equipment)
            }
            Action::FinishLibrarySelection => self.finish_library_selection(),
            Action::OrderLibraryBottom { card } => self.order_library_bottom(card),
            Action::ArrangeLibrary { card, destination } => {
                if !self.arrange_simultaneous_scry(actor, card, destination) {
                    self.arrange_library(actor, card, destination);
                }
            }
            Action::BeginOnBattlefield { object } | Action::RevealOpeningHand { object } => {
                let Pending::OpeningHand { eligible, .. } = &mut self.state.pending else {
                    unreachable!()
                };
                eligible[actor.index()].retain(|&candidate| candidate != object);
                if matches!(action, Action::RevealOpeningHand { .. }) {
                    self.reveal_opening_hand_card(object);
                } else {
                    let movement = self.entry_move(object.card, Zone::Battlefield, false);
                    self.stage_entries(vec![movement], None);
                }
            }
            Action::FinishOpeningHand => {
                if actor == self.state.starting {
                    let Pending::OpeningHand { player, .. } = &mut self.state.pending else {
                        unreachable!()
                    };
                    *player = actor.other();
                } else {
                    self.begin_turn();
                }
            }
            Action::ChooseOptional { accept }
                if matches!(self.state.pending, Pending::GuessManaValue { .. }) =>
            {
                self.guess_hand_mana_value(accept);
            }
            Action::ChooseOptional { accept }
                if matches!(self.state.pending, Pending::SpendTurnSkip { .. }) =>
            {
                self.choose_turn_skip(accept);
            }
            Action::ChooseOptional { accept }
                if matches!(self.state.pending, Pending::UntapStepChoice(_)) =>
            {
                self.choose_untap_step(accept);
            }
            Action::ChooseOptional { accept: false }
                if matches!(self.state.pending, Pending::CreatedToken { .. }) =>
            {
                self.decline_created_attachment();
            }
            Action::ChooseOptional { accept }
                if matches!(self.state.pending, Pending::Replacement { .. }) =>
            {
                self.choose_optional_replacement(accept, None);
            }
            Action::ChooseOptional { accept: false }
                if matches!(self.state.pending, Pending::LinkedExile { .. }) =>
            {
                self.decline_linked_exile_copy();
            }
            Action::ChooseOptional { accept: false }
                if matches!(self.state.pending, Pending::EffectDiscard { .. }) =>
            {
                self.state
                    .resolving
                    .as_mut()
                    .ok_or(Error::InvalidState("active resolution"))?
                    .discards[actor.index()] = 0;
                self.try_run_program().map_err(Error::InvalidState)?;
            }
            Action::ChooseOptional { accept: false }
                if matches!(self.state.pending, Pending::EffectChoice { .. }) =>
            {
                self.decline_effect_payment();
            }
            Action::ChooseOptional { accept }
                if matches!(self.state.pending, Pending::OptionalSearch(_)) =>
            {
                self.choose_optional_search(actor, accept);
            }
            Action::ChooseOptional { accept }
                if matches!(self.state.pending, Pending::SurveilIncrease { .. }) =>
            {
                self.choose_surveil_increase(actor, accept);
            }
            Action::ChooseOptional { accept } => {
                if self.choose_simultaneous_scry(actor, accept) {
                    return Ok(());
                }
                if self.complete_dice_repeat(accept) {
                    return Ok(());
                }
                if self.complete_target_spell_controller_exile(accept) {
                    return Ok(());
                }
                if self.complete_optional_spell_copy(accept) {
                    return Ok(());
                }
                if self.complete_top_mana_offer(accept) {
                    return Ok(());
                }
                if self.complete_optional_library_destination(accept) {
                    return Ok(());
                }
                if self.complete_revealed_top_damage_offer(accept)
                    || self.complete_library_entry_transform(accept)
                {
                    self.try_run_program().map_err(Error::InvalidState)?;
                    return Ok(());
                }
                let Pending::EffectOptional { skip_to, .. } = self.state.pending else {
                    unreachable!()
                };
                if let Some(wheel) = self
                    .state
                    .resolving
                    .as_mut()
                    .and_then(|r| r.optional_wheel.as_mut())
                    && wheel.choices[actor.index()].is_none()
                {
                    wheel.choices[actor.index()] = Some(accept);
                    self.try_run_program().map_err(Error::InvalidState)?;
                    return Ok(());
                }
                if self.finish_ward_random_discard(accept) {
                    return Ok(());
                }
                if !accept {
                    self.state
                        .resolving
                        .as_mut()
                        .ok_or(Error::InvalidState("active resolution"))?
                        .pc = skip_to;
                } else {
                    self.complete_optional_source_tap();
                    self.complete_optional_source_counters(skip_to);
                    self.complete_optional_player_counters(skip_to);
                    self.complete_optional_discard_exile_play();
                    self.complete_optional_source_attachment(skip_to);
                }
                self.complete_optional_source_counter_cast(accept);
                self.complete_optional_remembered_exile_land(accept);
                self.try_run_program().map_err(Error::InvalidState)?;
            }
            Action::Concede => unreachable!(),
        }
        Ok(())
    }

    fn next_mulligan(&mut self, actor: Player) {
        let start = self.state.starting;
        if actor == start && !self.state.players[start.other().index()].kept {
            self.state.pending = Pending::Mulligan(start.other());
            return;
        }
        // Everyone who chose to mulligan shuffles and draws simultaneously.
        for p in [start, start.other()] {
            if self.state.mulligan_round[p.index()] {
                let hand: Vec<_> = self
                    .state
                    .objects
                    .iter()
                    .enumerate()
                    .filter(|(_, obj)| obj.owner == p && obj.zone == Zone::Hand)
                    .map(|(i, _)| i as CardId)
                    .collect();
                for id in hand {
                    self.move_object(id, Zone::Library);
                }
                self.shuffle_library_cards(p);
                for _ in 0..7 {
                    self.draw(p);
                }
            }
        }
        for p in [start, start.other()] {
            if self.state.mulligan_round[p.index()] {
                self.state.pending = Pending::Bottom {
                    player: p,
                    remaining: self.state.players[p.index()].mulligans,
                };
                return;
            }
        }
        self.begin_mulligan_round();
    }

    fn next_bottom(&mut self, actor: Player) {
        self.state.mulligan_round[actor.index()] = false;
        let other = self.state.starting.other();
        if actor == self.state.starting && self.state.mulligan_round[other.index()] {
            self.state.pending = Pending::Bottom {
                player: other,
                remaining: self.state.players[other.index()].mulligans,
            };
        } else {
            self.begin_mulligan_round();
        }
    }

    fn begin_mulligan_round(&mut self) {
        for p in [self.state.starting, self.state.starting.other()] {
            if self.state.players[p.index()].mulligans == 7 {
                self.state.players[p.index()].kept = true;
            }
            if !self.state.players[p.index()].kept {
                self.state.pending = Pending::Mulligan(p);
                return;
            }
        }
        let eligible = std::array::from_fn(|index| {
            self.state
                .objects
                .iter()
                .enumerate()
                .filter(|(_, object)| {
                    object.owner.index() == index
                        && object.zone == Zone::Hand
                        && (object.card.opening_hand_battlefield()
                            || object.card.opening_hand_upkeep_trigger().is_some())
                })
                .map(|(id, _)| self.object_ref(id as CardId))
                .collect()
        });
        self.state.pending = Pending::OpeningHand {
            player: self.state.starting,
            eligible: Box::new(eligible),
        };
    }

    /// CR 701.24a randomizes cards; a transient noncard keeps its object
    /// position until the next state-based action removes it.
    fn shuffle_library_cards(&mut self, p: Player) {
        self.shuffle_library_except(p, &[]);
    }

    fn shuffle_library_except(&mut self, p: Player, held: &[CardId]) {
        if held.is_empty() {
            // Zero or one physical card cannot acquire an unknown order.
            if self.library_card_position(p, 1).is_none() {
                return;
            }
            self.forget_library_top(p);
        } else {
            self.library_top_changed(p);
        }
        if self.replay_frozen_mana_shuffle(p) {
            return;
        }
        let library = &self.state.players[p.index()].library;
        if held.is_empty()
            && library
                .iter()
                .all(|&id| self.state.objects[id as usize].is_card())
        {
            self.state
                .rng
                .shuffle(&mut self.state.players[p.index()].library);
            if let Some(chance) = &mut self.state.search_chance {
                chance.shuffled(p, &mut self.state.players[p.index()].library);
            }
            self.record_cast_mana_shuffle(p);
            return;
        }
        let positions: Vec<_> = library
            .iter()
            .enumerate()
            .filter_map(|(i, &id)| {
                (self.state.objects[id as usize].is_card() && !held.contains(&id)).then_some(i)
            })
            .collect();
        let mut cards: Vec<_> = positions.iter().map(|&i| library[i]).collect();
        self.state.rng.shuffle(&mut cards);
        if let Some(chance) = &mut self.state.search_chance {
            chance.shuffled(p, &mut cards);
        }
        let library = &mut self.state.players[p.index()].library;
        for (position, card) in positions.into_iter().zip(cards) {
            library[position] = card;
        }
        self.record_cast_mana_shuffle(p);
    }
    fn library_card_count(&self, p: Player) -> usize {
        self.state.players[p.index()]
            .library
            .iter()
            .filter(|&&id| self.state.objects[id as usize].is_card())
            .count()
    }
    fn library_card_position(&self, p: Player, from_top: usize) -> Option<usize> {
        self.state.players[p.index()]
            .library
            .iter()
            .enumerate()
            .rev()
            .filter(|&(_, &id)| self.state.objects[id as usize].is_card())
            .nth(from_top)
            .map(|(index, _)| index)
    }
    fn top_library_card(&self, p: Player) -> Option<CardId> {
        self.state.players[p.index()]
            .library
            .iter()
            .rev()
            .copied()
            .find(|&id| self.state.objects[id as usize].is_card())
    }
    fn hand_count(&self, p: Player) -> usize {
        self.state.objects.hand_count(p)
    }

    fn draw(&mut self, p: Player) {
        self.draw_many_interruptible(p, 1);
    }
    #[cfg(feature = "test-support")]
    pub(super) fn draw_one_unreplaced(&mut self, player: Player) -> bool {
        !self.draws_prohibited(player) && self.draw_one_unreplaced_object(player).is_some()
    }
    pub(super) fn draw_one_unreplaced_object(&mut self, p: Player) -> Option<ObjectRef> {
        match self.top_library_card(p) {
            Some(id) => {
                let event = self.move_object(id, Zone::Hand);
                if event.moved && event.destination == Zone::Hand {
                    self.card_drawn(p, event.after);
                    self.offer_first_draw_reveal(p, id);
                    Some(event.after)
                } else {
                    None
                }
            }
            None => {
                if !self.skips_empty_library_draws(p) {
                    self.state.players[p.index()].attempted_empty_draw = true;
                }
                None
            }
        }
    }

    fn on_battlefield(&self, id: CardId) -> bool {
        self.state
            .objects
            .get(id as usize)
            .is_some_and(|o| o.zone == Zone::Battlefield)
    }

    fn object_ref(&self, card: CardId) -> ObjectRef {
        ObjectRef {
            card,
            generation: self.state.objects[card as usize].generation,
        }
    }

    fn object_view(&self, id: CardId) -> ObjectView {
        let view = || self.characteristic_query().object_view(id);
        if self
            .state
            .roles
            .as_ref()
            .is_some_and(|roles| !roles.characteristic_sources.is_empty())
        {
            ability_evaluation::during_visit(self, view)
        } else {
            view()
        }
    }

    /// Move an object to a zone, placing cards on top by default in the library.
    /// The returned event is owned so later trigger processing can retain LKI.
    fn move_object(&mut self, id: CardId, destination: Zone) -> ZoneChange {
        self.refresh_continuous_designations();
        let sources = if self.state.objects[id as usize].zone == Zone::Battlefield
            && destination == Zone::Graveyard
        {
            self.death_trigger_sources()
        } else {
            Vec::new()
        };
        let event = self.move_object_raw(id, destination);
        self.finish_zone_events(std::slice::from_ref(&event), &sources);
        event
    }

    fn move_object_to_library_at(&mut self, id: CardId, index: Option<usize>) -> ZoneChange {
        self.refresh_continuous_designations();
        let before = self.object_view(id);
        let control_watch = self.freeze_control_watch();
        let event = self.transition_object_configured(
            before,
            Zone::Library,
            false,
            Counters::default(),
            None,
            index,
            |_| {},
        );
        self.refresh_controllers_after(Some(control_watch));
        self.finish_zone_events(std::slice::from_ref(&event), &[]);
        event
    }

    fn move_object_as_exile_cost(&mut self, id: CardId, payer: Player) -> ZoneChange {
        self.refresh_continuous_designations();
        let before = self.object_view(id);
        let control_watch = self.freeze_control_watch();
        let event = self.transition_object_configured(
            before,
            Zone::Exile,
            false,
            Counters::default(),
            None,
            None,
            |rules| rules.meld_exiler = Some(payer),
        );
        self.refresh_controllers_after(Some(control_watch));
        self.finish_zone_events(std::slice::from_ref(&event), &[]);
        event
    }

    /// Sacrifices are an explicit action, including costs paid for mana abilities.
    /// Freeze every observer and departing object before the simultaneous batch.
    fn sacrifice_batch(&mut self, sacrifices: &[(Player, CardId)]) {
        self.sacrifice_effect_batch_outcome(sacrifices);
    }

    fn sacrifice_payment_batch(&mut self, sacrifices: &[(Player, CardId)]) {
        self.sacrifice_payment_batch_caused_by(sacrifices, false);
    }

    fn sacrifice_payment_batch_caused_by(
        &mut self,
        sacrifices: &[(Player, CardId)],
        from_white_spell: bool,
    ) {
        self.sacrifice_batch_caused(sacrifices, None, from_white_spell);
    }

    fn sacrifice_effect_batch_outcome(
        &mut self,
        sacrifices: &[(Player, CardId)],
    ) -> Vec<ZoneChange> {
        let cause = self
            .state
            .resolving
            .as_ref()
            .map(|resolution| resolution.item.controller);
        self.sacrifice_batch_caused(
            sacrifices,
            cause,
            self.resolving_white_spell_causes_life_gain(),
        )
    }

    fn sacrifice_batch_caused(
        &mut self,
        sacrifices: &[(Player, CardId)],
        cause: Option<Player>,
        from_white_spell: bool,
    ) -> Vec<ZoneChange> {
        // Effects do as much as possible; prohibited permanents remain put.
        // All permitted sacrifices still share one frozen replacement boundary.
        let permitted: Vec<_> = sacrifices
            .iter()
            .copied()
            .filter(|&(actor, id)| {
                let object = &self.state.objects[id as usize];
                assert_eq!(
                    object.zone,
                    Zone::Battlefield,
                    "sacrifice requires a permanent"
                );
                assert_eq!(object.controller, actor, "sacrifice requires control");
                !ability_world::CharacteristicWorld::sacrifice_prohibited(self, id)
                    && !discard_events::discard_or_sacrifice_prohibited(self, actor, cause)
            })
            .collect();
        if permitted.is_empty() {
            return Vec::new();
        }
        self.sacrifice_cost_batch_events_caused_by(&permitted, from_white_spell)
            .or_rollback("legal sacrifice batch")
    }

    /// Freeze and choose every replacement before committing a zone-change
    /// cost. Replacement-modified outcomes, including prevention, remain paid.
    /// The action checkpoint owns any replacement-choice continuation.
    fn plan_atomic_zone_cost(
        &mut self,
        moves: &[(ObjectRef, Zone)],
    ) -> Option<Vec<(ObjectView, zone_replacements::Plan)>> {
        let mut seen = linear::IdSet::default();
        if moves.iter().any(|&(reference, destination)| {
            self.state
                .objects
                .get(reference.card as usize)
                .is_none_or(|o| o.generation != reference.generation)
                || (moves.len() > 1 && !seen.insert(reference.card))
                || (destination == Zone::Exile
                    && ability_world::CharacteristicWorld::graveyard_exile_prohibited(
                        self,
                        reference.card,
                    ))
        }) {
            return None;
        }
        let frozen = moves
            .iter()
            .map(|&(reference, destination)| {
                let view = self.object_view(reference.card);
                let rules = self.freeze_zone_rules(&view, destination, None);
                (view, destination, rules, ())
            })
            .collect();
        Some(
            self.plan_zone_batch(frozen)
                .into_iter()
                .map(|(view, plan, ())| (view, plan))
                .collect(),
        )
    }

    /// Commit a previously planned nonbattlefield cost batch and return its
    /// actual events for the caller to dispatch. Entry replacements require
    /// the staged entry machinery and are deliberately excluded here.
    fn commit_atomic_zone_cost(
        &mut self,
        plans: Vec<(ObjectView, zone_replacements::Plan)>,
    ) -> Option<Vec<ZoneChange>> {
        if plans.iter().any(|(view, plan)| {
            self.state
                .objects
                .get(view.id as usize)
                .is_none_or(|object| {
                    object.generation != view.reference.generation || object.zone != view.zone
                })
                || (!plan.prevented && plan.destination == Zone::Battlefield)
        }) {
            return None;
        }
        let graveyard_observers = if plans.iter().any(|(view, _)| view.zone == Zone::Graveyard) {
            self.freeze_graveyard_observers()
        } else if plans.iter().any(|(view, _)| view.zone == Zone::Battlefield) {
            self.freeze_exile_batch_observers()
        } else {
            None
        };
        let returned_hand_observers = plans
            .iter()
            .any(|(view, plan)| view.zone == Zone::Battlefield && plan.destination == Zone::Hand)
            .then(|| self.freeze_returned_hand_observers())
            .flatten();
        self.capture_event_object_facts(plans.iter().map(|(view, _)| view));
        self.capture_source_quantities(plans.iter().map(|(view, _)| view));
        let battlefield_departure = plans
            .iter()
            .any(|(view, _)| view.zone == Zone::Battlefield)
            .then(|| {
                self.freeze_battlefield_departure_observers(
                    plans.iter().map(|(view, _)| view.reference),
                )
            })
            .flatten();
        let control_watch = self.freeze_control_watch();
        let events = plans
            .into_iter()
            .map(|(view, plan)| {
                self.commit_planned_zone_move(
                    view,
                    plan,
                    false,
                    Counters::default(),
                    EntryIdentity::default(),
                    ZoneObservers {
                        graveyard: graveyard_observers.clone(),
                        battlefield_departure: battlefield_departure.clone(),
                        returned_hand: returned_hand_observers.clone(),
                        ..ZoneObservers::default()
                    },
                )
            })
            .collect();
        self.refresh_controllers_after(Some(control_watch));
        Some(events)
    }

    /// Capture before replacement planning so failed entry decisions restore
    /// replacement choices and every other effect of this proposed payment.
    fn atomic_zone_cost_checkpoint(
        &self,
        failure_pc: Option<usize>,
    ) -> entries::AtomicCostCheckpoint {
        assert!(self.state.entry_batch.is_none());
        assert!(
            self.state.resolving.is_none() || failure_pc.is_some(),
            "resolving atomic cost requires an unpaid continuation"
        );
        entries::AtomicCostCheckpoint {
            before: Box::new(self.state.clone()),
            bytes: self.state_bytes(),
            failure_pc,
            components: Default::default(),
        }
    }

    /// Stage all nonprevented events as one owned transaction; prevention is
    /// paid but its component remains part of the exact-incarnation audit.
    fn stage_atomic_zone_cost(
        &mut self,
        plans: Vec<(ObjectView, zone_replacements::Plan)>,
        mut checkpoint: entries::AtomicCostCheckpoint,
    ) {
        checkpoint.components = plans
            .iter()
            .map(|(view, _)| (view.reference, view.zone))
            .collect();
        let moves: Vec<_> = plans
            .into_iter()
            .filter_map(|(view, plan)| {
                if plan.prevented {
                    return None;
                }
                let mut movement = entries::EntryMove::from_view(view, plan.destination, false);
                // Synthetic entry identity only for suspension/replay testing: no
                // supported effect redirects an Approach card to the battlefield.
                #[cfg(feature = "test-support")]
                if zone_replacements::TEST_FAKE_ENTRY_LIFE
                    .with(|target| target.get() == Some(movement.before.reference))
                {
                    movement.before.card =
                        Card::from_name("Watery Grave").or_rollback("stage atomic zone cost");
                }
                movement.zone_plan = Some(plan);
                Some(movement)
            })
            .collect();
        #[cfg(feature = "test-support")]
        if let Some(reference) =
            zone_replacements::TEST_INVALIDATE_STAGED_COST.with(|target| target.get())
            && self.object_ref(reference.card) == reference
        {
            self.state.objects[reference.card as usize].generation += 1;
        }
        if !moves.is_empty() {
            self.stage_atomic_cost_entries(moves, checkpoint);
        }
    }

    /// Pay simultaneous sacrifice costs only after every replacement outcome
    /// has been chosen and all proposed events remain possible. Redirected
    /// and prevented events are valid cost payments (CR 118.11).
    fn sacrifice_cost_batch_atomic(&mut self, sacrifices: &[(Player, CardId)]) -> bool {
        self.sacrifice_cost_batch_events(sacrifices).is_some()
    }
    fn sacrifice_cost_batch_outcome(
        &mut self,
        sacrifices: &[(Player, CardId)],
    ) -> Option<PaidAdditionalCostView> {
        self.sacrifice_cost_outcome_and_power_caused_by(
            sacrifices,
            None,
            self.resolving_white_spell_causes_life_gain(),
            None,
        )
    }

    fn sacrifice_cost_outcome_and_power_caused_by(
        &mut self,
        sacrifices: &[(Player, CardId)],
        total_power: Option<&mut i128>,
        from_white_spell: bool,
        payment: Option<&mut SpellView>,
    ) -> Option<PaidAdditionalCostView> {
        let suspected: Vec<_> = if self.state.suspected.is_some() {
            sacrifices
                .iter()
                .filter_map(|&(_, id)| {
                    let object = self.object_ref(id);
                    self.suspected_reference(object).then_some(object)
                })
                .collect()
        } else {
            Vec::new()
        };
        let events = self.sacrifice_cost_batch_events_caused_by(sacrifices, from_white_spell)?;
        let creature_types = payment
            .as_deref()
            .is_some_and(additional_costs::records_sacrificed_creature_types);
        if let Some(item) = payment {
            self.capture_sacrifice_cost_cards(item, &events);
        }
        if let Some(total) = total_power {
            *total = events
                .iter()
                .filter(|event| event.sacrificed_by.is_some() && event.before.is_creature())
                .try_fold(0i128, |sum, event| sum.checked_add(event.before.power))
                .capacity("sacrificed total power exhausted");
        }
        let (count, creatures) = events
            .iter()
            .filter(|event| event.sacrificed_by.is_some())
            .fold((0, 0), |(total, creatures), event| {
                (total + 1, creatures + u64::from(event.before.is_creature()))
            });
        Some(PaidAdditionalCostView {
            selected: sacrifices.len() as u64,
            total_mana_value: None,
            count,
            sacrificed_creatures: std::num::NonZeroU64::new(creatures),
            sacrificed_vehicle: events
                .iter()
                .any(|event| event.sacrificed_by.is_some() && event.before.has_subtype("Vehicle")),
            sacrificed_legendary: events
                .iter()
                .any(|event| event.sacrificed_by.is_some() && event.before.is_legendary()),
            sacrificed_creature_types: if creature_types {
                events
                    .iter()
                    .filter(|event| event.sacrificed_by.is_some() && event.before.is_creature())
                    .map(|event| {
                        event
                            .before
                            .granted_subtypes
                            .creature_type_set(event.before.card)
                    })
                    .reduce(|mut types, extra| {
                        types.union(extra);
                        types
                    })
            } else {
                None
            },
            sacrificed_characteristics: match events.as_slice() {
                [event] => Some((event.before.kinds, event.before.colors)),
                _ => None,
            },
            sacrificed_klingon: events.iter().any(|event| {
                event.sacrificed_by.is_some()
                    && event.before.is_creature()
                    && event.before.has_subtype("Klingon")
            }),
            discarded_kinds: None,
            discarded_creature_types: None,
            discarded_mana_value: None,
            sacrificed_suspected: events.iter().any(|event| {
                event.sacrificed_by.is_some() && suspected.contains(&event.before.reference)
            }),
            sacrificed_outlaw: events.iter().any(|event| {
                event.sacrificed_by.is_some()
                    && crate::cards::OUTLAW_SUBTYPES
                        .iter()
                        .any(|subtype| event.before.has_subtype(subtype))
            }),
        })
    }

    fn sacrifice_cost_batch_events(
        &mut self,
        sacrifices: &[(Player, CardId)],
    ) -> Option<Vec<ZoneChange>> {
        self.sacrifice_cost_batch_events_caused_by(
            sacrifices,
            self.resolving_white_spell_causes_life_gain(),
        )
    }

    fn sacrifice_cost_batch_events_caused_by(
        &mut self,
        sacrifices: &[(Player, CardId)],
        from_white_spell: bool,
    ) -> Option<Vec<ZoneChange>> {
        self.refresh_continuous_designations();
        if sacrifices.iter().any(|&(actor, id)| {
            let object = &self.state.objects[id as usize];
            object.zone != Zone::Battlefield
                || object.controller != actor
                || ability_world::CharacteristicWorld::sacrifice_prohibited(self, id)
        }) {
            return None;
        }
        let sources = self.death_trigger_sources();
        let moves: Vec<_> = sacrifices
            .iter()
            .map(|&(_, id)| (self.object_ref(id), Zone::Graveyard))
            .collect();
        let plans = self.plan_atomic_zone_cost(&moves)?;
        self.capture_event_object_facts(plans.iter().map(|(view, _)| view));
        self.capture_source_quantities(plans.iter().map(|(view, _)| view));
        let graveyard_observers = self.freeze_exile_batch_observers();
        let battlefield_departure = self
            .freeze_battlefield_departure_observers(plans.iter().map(|(view, _)| view.reference));
        let control_watch = self.freeze_control_watch();
        let mut events: Vec<_> = plans
            .into_iter()
            .map(|(before, plan)| {
                self.commit_planned_zone_move(
                    before,
                    plan,
                    false,
                    Counters::default(),
                    EntryIdentity::default(),
                    ZoneObservers {
                        graveyard: graveyard_observers.clone(),
                        battlefield_departure: battlefield_departure.clone(),
                        ..ZoneObservers::default()
                    },
                )
            })
            .collect();
        for (event, &(actor, _)) in events.iter_mut().zip(sacrifices) {
            if event.moved {
                event.sacrificed_by = Some(actor);
            }
        }
        self.refresh_controllers_after(Some(control_watch));
        self.capture_reflexive_zone_action(&events, roles::ReflexiveAction::Sacrifice);
        self.food_sacrifice_triggers(&events, &sources);
        self.record_own_sacrifices(&events);
        self.observe_emerge_sacrifices(&events);
        self.finish_zone_events_caused_by(&events, &sources, None, from_white_spell);
        Some(events)
    }

    /// Capture every pre-event characteristic before any simultaneous departure.
    fn move_objects_raw(&mut self, ids: &[CardId], destination: Zone) -> Vec<ZoneChange> {
        self.move_objects_raw_with_library_positions(ids, destination, None)
    }

    /// Preserve explicitly ordered library cards across simultaneous replacement
    /// shuffles, without removing them during replacement planning.
    fn move_objects_raw_with_library_positions(
        &mut self,
        ids: &[CardId],
        destination: Zone,
        positions: Option<(Player, &[CardId], &[CardId])>,
    ) -> Vec<ZoneChange> {
        self.move_objects_raw_configured(ids, destination, positions, BatchMoveCause::Ordinary)
    }

    fn move_sba_deaths_and_exiles(
        &mut self,
        ids: &[CardId],
        exiles: [Option<CardId>; 2],
    ) -> Vec<ZoneChange> {
        self.move_objects_raw_configured(
            ids,
            Zone::Graveyard,
            None,
            BatchMoveCause::SbaDeathsAndExiles(exiles),
        )
    }

    fn move_private_library_picks_to_hand(&mut self, ids: &[CardId]) -> Vec<ZoneChange> {
        self.move_objects_raw_configured(
            ids,
            Zone::Hand,
            None,
            BatchMoveCause::PrivateLibraryHandPick,
        )
    }

    /// Commit all arrivals at the bottom in the order specified for this batch.
    fn move_objects_to_library_bottom(
        &mut self,
        ids: &[CardId],
        first_highest: bool,
    ) -> Vec<ZoneChange> {
        self.move_objects_to_library_position(ids, 0, first_highest)
    }

    fn move_objects_to_library_position(
        &mut self,
        ids: &[CardId],
        insertion_from_bottom: usize,
        first_highest: bool,
    ) -> Vec<ZoneChange> {
        self.move_objects_raw_configured(
            ids,
            Zone::Library,
            None,
            BatchMoveCause::PutOnLibrary {
                insertion_from_bottom,
                first_highest,
            },
        )
    }

    pub(super) fn move_discard_batch_raw(
        &mut self,
        ids: &[CardId],
        cause: Option<Player>,
        cycled: Option<ObjectRef>,
    ) -> Vec<ZoneChange> {
        self.move_objects_raw_configured(
            ids,
            Zone::Graveyard,
            None,
            BatchMoveCause::Discard { cause, cycled },
        )
    }

    pub(super) fn exile_stack_spell_batch(&mut self, ids: &[CardId]) -> Vec<ZoneChange> {
        self.move_objects_raw_configured(ids, Zone::Exile, None, BatchMoveCause::ExileStackSpells)
    }

    fn move_objects_raw_configured(
        &mut self,
        ids: &[CardId],
        destination: Zone,
        positions: Option<(Player, &[CardId], &[CardId])>,
        cause: BatchMoveCause,
    ) -> Vec<ZoneChange> {
        self.refresh_continuous_designations();
        let returned_hand_observers =
            if destination == Zone::Hand && ids.iter().any(|&id| self.on_battlefield(id)) {
                self.freeze_returned_hand_observers()
            } else {
                None
            };
        let graveyard_observers = if ids
            .iter()
            .any(|&id| self.state.objects[id as usize].zone == Zone::Graveyard)
        {
            self.freeze_graveyard_observers()
        } else if ids.iter().any(|&id| self.on_battlefield(id)) {
            self.freeze_exile_batch_observers()
        } else {
            None
        };
        if destination == Zone::Battlefield {
            let count = ids
                .iter()
                .filter(|&&id| {
                    let o = &self.state.objects[id as usize];
                    o.zone != Zone::Battlefield
                        && !o.is_token()
                        && !o.card.is_emblem()
                        && (o.card.base_stat_setter().is_some()
                            || !o.card.live_static_effects().is_empty()
                            || o.card.role().is_some()
                            || o.card.has_layer6_provider())
                })
                .count();
            assert!(count <= 1, "simultaneous timestamp entry must be staged");
            if ids.iter().any(|&id| {
                self.state.objects[id as usize]
                    .card
                    .has_finite_hand_size_setting()
            }) {
                assert!(
                    ids.iter()
                        .filter(
                            |&&id| self.state.objects[id as usize].zone != Zone::Battlefield
                                && self.state.objects[id as usize]
                                    .card
                                    .hand_size_setting()
                                    .is_some()
                        )
                        .count()
                        <= 1,
                    "simultaneous hand timestamp entry must be staged"
                );
            }
        }
        let collect_before = || {
            let discard_providers = matches!(cause, BatchMoveCause::Discard { .. })
                .then(|| zone_replacements::hand_graveyard_providers(self));
            ids.iter()
                .map(|&id| {
                    let destination = match cause {
                        BatchMoveCause::SbaDeathsAndExiles(exiles)
                            if exiles.contains(&Some(id)) =>
                        {
                            Zone::Exile
                        }
                        _ => destination,
                    };
                    assert!(
                        destination != Zone::Battlefield
                            || !matches!(
                                self.state.objects[id as usize].card.entry_tapped(),
                                EntryTapped::PayLife(_)
                                    | EntryTapped::UnlessBehold(_)
                                    | EntryTapped::UnlessRevealOrControlSubtype(_)
                                    | EntryTapped::UnlessRevealEitherSubtype(..)
                            ),
                        "choice-bearing entry must be staged"
                    );
                    let view = self.object_view(id);
                    let counters = self.pre_entry_counters(&view, destination);
                    let rules = match cause {
                        BatchMoveCause::Ordinary
                        | BatchMoveCause::ExileLibraryPrefix
                        | BatchMoveCause::ExileStackSpells
                        | BatchMoveCause::BottomExiledCards
                        | BatchMoveCause::PrivateLibraryHandPick
                        | BatchMoveCause::SbaDeathsAndExiles(_)
                        | BatchMoveCause::PutOnLibrary { .. } => {
                            self.freeze_zone_rules(&view, destination, None)
                        }
                        BatchMoveCause::Discard { cause, cycled } => self.freeze_discard_rules(
                            &view,
                            cause,
                            cycled == Some(view.reference),
                            discard_providers
                                .as_deref()
                                .or_rollback("discard batch providers"),
                        ),
                    };
                    let controller = self.raw_entry_controller(&view, destination, None);
                    let tapped = destination == Zone::Battlefield
                        && self.enters_tapped_for(id, controller.unwrap_or(view.controller));
                    let (establishes_day, entry_emblem) =
                        self.raw_entry_designations(&view, destination, controller);
                    (
                        view,
                        destination,
                        rules,
                        (tapped, counters, establishes_day, entry_emblem, controller),
                    )
                })
                .collect::<Vec<_>>()
        };
        let stack_departures_prepared = matches!(cause, BatchMoveCause::ExileStackSpells);
        let before = if stack_departures_prepared {
            ability_evaluation::during_stack_spell_lookup(self, collect_before)
        } else if matches!(cause, BatchMoveCause::Discard { .. }) {
            ability_evaluation::during_visit(self, collect_before)
        } else {
            collect_before()
        };
        self.capture_event_object_facts(before.iter().map(|(view, _, _, _)| view));
        self.capture_source_quantities(before.iter().map(|(view, _, _, _)| view));
        let planned = self.plan_zone_batch(before);
        // A simultaneous move never shows an intermediate top as each card leaves.
        let mut library_top_witnesses = [None; 2];
        for (view, _, _) in &planned {
            if view.zone == Zone::Library && library_top_witnesses[view.owner.index()].is_none() {
                library_top_witnesses[view.owner.index()] =
                    Some(self.library_top_witnesses(view.owner));
            }
        }
        let arrangement = positions.map(|(owner, top, bottom)| {
            self.state.players[owner.index()]
                .library
                .retain(|card| !top.contains(card) && !bottom.contains(card));
            owner
        });
        let battlefield_departure = ids
            .iter()
            .any(|&id| self.on_battlefield(id))
            .then(|| {
                self.freeze_battlefield_departure_observers(
                    planned.iter().map(|(view, _, _)| view.reference),
                )
            })
            .flatten();
        // Layer two reads only battlefield control bases, attachments and
        // exact source links. An ordinary move from library to exile changes
        // none of those inputs. Preserve the full route for replacement plans.
        let plain_prefix_exile = matches!(cause, BatchMoveCause::ExileLibraryPrefix)
            && matches!(planned.as_slice(), [(before, plan, _)]
                if before.zone == Zone::Library
                    && *plan == zone_replacements::Plan::unreplaced(Zone::Exile));
        let control_watch = (!plain_prefix_exile).then(|| self.freeze_control_watch());

        // Commit ordered bottom arrivals into an empty segment and append the
        // untouched library once. Only plain, same-owner physical arrivals
        // qualify, so no replacement or linked completion can observe or
        // shuffle the detached segment between individual receipts.
        let bottom_suffix =
            if matches!(cause, BatchMoveCause::BottomExiledCards) && planned.len() > 1 {
                planned
                    .first()
                    .map(|(before, _, _)| before.owner)
                    .filter(|owner| {
                        planned.iter().all(|(before, plan, _)| {
                            before.owner == *owner
                                && before.zone == Zone::Exile
                                && self.state.objects[before.id as usize].is_card()
                                && *plan == zone_replacements::Plan::unreplaced(Zone::Library)
                        })
                    })
                    .map(|owner| {
                        let original_top = self.top_library_card(owner);
                        let suffix = std::mem::take(&mut self.state.players[owner.index()].library);
                        (owner, original_top, suffix)
                    })
            } else {
                None
            };
        let arrangement =
            arrangement.or_else(|| bottom_suffix.as_ref().map(|(owner, _, _)| *owner));
        let mut library_insertion = match cause {
            BatchMoveCause::PutOnLibrary {
                insertion_from_bottom,
                ..
            } => [Some(insertion_from_bottom); 2],
            BatchMoveCause::BottomExiledCards => [Some(0); 2],
            _ => [None; 2],
        };
        if stack_departures_prepared {
            self.prepare_stack_spell_departures(
                planned
                    .iter()
                    .filter(|(_, plan, _)| !plan.prevented)
                    .map(|(view, _, _)| view),
            );
        }
        let events = planned
            .into_iter()
            .map(
                |(
                    before,
                    mut plan,
                    (tapped, counters, establishes_day, entry_emblem, controller),
                )| {
                    let insertion = &mut library_insertion[before.owner.index()];
                    if insertion.is_some() {
                        plan.library_index = *insertion;
                    }
                    let witnesses = library_top_witnesses[before.owner.index()];
                    let event = self.commit_planned_zone_move(
                        before,
                        plan,
                        tapped,
                        counters,
                        EntryIdentity {
                            kicked: false,
                            establishes_day,
                            entry_emblem,
                            controller,
                            ..Default::default()
                        },
                        ZoneObservers {
                            graveyard: graveyard_observers.clone(),
                            battlefield_departure: battlefield_departure.clone(),
                            returned_hand: returned_hand_observers.clone(),
                            library_arrangement: arrangement,
                            library_top_witnesses: witnesses,
                            private_library_hand_pick: matches!(
                                cause,
                                BatchMoveCause::PrivateLibraryHandPick
                            ),
                            stack_departures_prepared,
                        },
                    );
                    if matches!(
                        cause,
                        BatchMoveCause::PutOnLibrary {
                            first_highest: false,
                            ..
                        } | BatchMoveCause::BottomExiledCards
                    ) && event.moved
                        && event.was_card
                        && event.destination == Zone::Library
                    {
                        *insertion.as_mut().or_rollback("ordered library insertion") +=
                            event.objects_after().count();
                    }
                    event
                },
            )
            .collect();
        if let Some((owner, original_top, suffix)) = bottom_suffix {
            #[cfg(feature = "test-support")]
            legality_work::library_bottom_slot_moves(suffix.len());
            self.state.players[owner.index()].library.extend(suffix);
            if self.top_library_card(owner) != original_top {
                self.forget_library_top(owner);
            }
        }
        // A surveil caller must first restore reserved library positions.
        if positions.is_none() {
            if plain_prefix_exile {
                self.refresh_copy_grant_availability();
                self.refresh_continuous_designations();
            } else {
                self.refresh_controllers_after(control_watch);
            }
        }
        events
    }

    pub(super) fn external_entry_requires_tapped(&self, card: Card, controller: Player) -> bool {
        let kinds = characteristic_layers::fast_entry_kinds(
            self,
            CardId::MAX,
            controller,
            card.kind_mask(),
            card.starting_loyalty(),
            true,
            card.has_subtype("Aura"),
        );
        self.external_entry_kinds_require_tapped(
            kinds,
            controller,
            card.is_basic_land(),
            card.is_snow(),
        )
    }

    pub(super) fn external_entry_kinds_require_tapped(
        &self,
        kinds: u16,
        controller: Player,
        basic: bool,
        snow: bool,
    ) -> bool {
        entry_tap::turn_land_tap_effects(self, controller, kinds)
            .next()
            .is_some()
            || self.state.static_sources.iter().any(|&id| {
                entry_tap::external_tap_provider(self, id, controller, kinds, basic, snow)
            })
    }

    fn enters_tapped(&self, id: CardId) -> bool {
        let object = &self.state.objects[id as usize];
        self.enters_tapped_for(id, object.controller)
    }

    fn enters_tapped_for(&self, id: CardId, controller: Player) -> bool {
        let object = &self.state.objects[id as usize];
        let kinds = if object.zone == Zone::Battlefield {
            self.current_kinds(id)
        } else {
            characteristic_layers::original_kinds(self, id, object)
        };
        let kinds = characteristic_layers::fast_entry_kinds(
            self,
            id,
            controller,
            kinds,
            object.card.starting_loyalty(),
            !object.is_token(),
            object.card.has_subtype("Aura"),
        );
        let basic = object.card.is_basic_land();
        if entry_tap::subtype_entry_tap_needed(self) {
            let mut movement = self.entry_move(id, Zone::Battlefield, false);
            movement.controller = controller;
            if self
                .ghost_entry_preview(&movement.replacement_preview())
                .is_some_and(|view| {
                    self.state.static_sources.iter().any(|&source| {
                        entry_tap::subtype_entry_tap_provider(self, source, Some(&view))
                    })
                })
            {
                return true;
            }
        }
        self.external_entry_kinds_require_tapped(
            kinds,
            controller,
            basic,
            ability_world::CharacteristicWorld::snow(self, id),
        ) || (!(kinds & 2 != 0
            && !basic
            && subtypes::nonbasic_land_type_setters(self).next().is_some())
            && self.self_entry_requires_tapped(id, controller)
            && !self.enchanted_player_blanks_entry(controller, || {
                self.entry_move(id, Zone::Battlefield, false)
            }))
    }

    fn self_entry_requires_tapped(&self, id: CardId, controller: Player) -> bool {
        self.self_entry_definition_requires_tapped(
            self.state.objects[id as usize].card,
            id,
            controller,
        )
    }
    fn self_entry_definition_requires_tapped(
        &self,
        card: Card,
        id: CardId,
        controller: Player,
    ) -> bool {
        match card.entry_tapped() {
            EntryTapped::Never
            | EntryTapped::PayLife(_)
            | EntryTapped::UnlessBehold(_)
            | EntryTapped::UnlessRevealOrControlSubtype(_)
            | EntryTapped::UnlessRevealEitherSubtype(..) => false,
            EntryTapped::UnlessPlainsOrIsland => {
                !self.state.objects.iter().enumerate().any(|(id, o)| {
                    o.zone == Zone::Battlefield
                        && o.controller == controller
                        && (self.has_subtype(id as CardId, "Plains")
                            || self.has_subtype(id as CardId, "Island"))
                })
            }
            EntryTapped::UnlessControlsEitherSubtype(first, second) => {
                !self.state.objects.iter().enumerate().any(|(id, object)| {
                    object.zone == Zone::Battlefield
                        && object.controller == controller
                        && (self.has_subtype(id as CardId, first)
                            || self.has_subtype(id as CardId, second))
                })
            }
            EntryTapped::UnlessControlsLegendaryCreatureOfColor(color) => {
                !(0..self.state.objects.len()).any(|id| {
                    entry_tap::qualifying_legendary_creature(self, id as CardId, controller, color)
                })
            }
            EntryTapped::UnlessControlsSubtypeCount { subtype, minimum } => {
                entry_tap::below_subtype_count(
                    self,
                    (0..self.state.objects.len()).map(|i| i as CardId),
                    id,
                    controller,
                    subtype,
                    minimum,
                )
            }
            EntryTapped::UnlessControlsSubtype(subtype) => {
                !self.state.objects.iter().enumerate().any(|(id, object)| {
                    object.zone == Zone::Battlefield
                        && object.controller == controller
                        && self.has_subtype(id as CardId, subtype)
                })
            }
            EntryTapped::UnlessPlaneswalker => {
                !self.state.objects.iter().enumerate().any(|(id, o)| {
                    o.zone == Zone::Battlefield
                        && o.controller == controller
                        && self.current_kinds(id as CardId) & 64 != 0
                })
            }
            EntryTapped::Always | EntryTapped::ChosenXAtMost(_) => true,
            EntryTapped::OpponentsTurn => controller != self.state.active,
            EntryTapped::DuringFirstThreeTurns => {
                controller != self.state.active
                    || !(1..=3).contains(&self.state.players[controller.index()].turns_started)
            }
            EntryTapped::UnlessLowLife => self.state.players.iter().all(|p| p.life > 13),
            entry @ (EntryTapped::UnlessBasic | EntryTapped::UnlessControlsBasicLands(_)) => {
                let minimum = match entry {
                    EntryTapped::UnlessControlsBasicLands(minimum) => usize::from(minimum),
                    _ => 1,
                };
                self.state
                    .objects
                    .rows()
                    .enumerate()
                    .filter(|&(other, object)| {
                        let other = other as CardId;
                        other != id
                            && object.zone == Zone::Battlefield
                            && object.controller == controller
                            && object.card.is_basic_land()
                            && !self.is_face_down(self.object_ref(other))
                            && self.current_kinds(other) & crate::cards::LAND_KIND != 0
                    })
                    .take(minimum)
                    .count()
                    < minimum
            }
            entry @ (EntryTapped::UnlessAtMostTwo
            | EntryTapped::UnlessAtLeastTwo
            | EntryTapped::IfOtherLandsAtLeast(_)) => {
                let lands = self
                    .state
                    .objects
                    .iter()
                    .enumerate()
                    .filter(|(other, o)| {
                        *other != id as usize
                            && o.zone == Zone::Battlefield
                            && o.controller == controller
                            && self.current_kinds(*other as CardId) & 2 != 0
                    })
                    .count();
                match entry {
                    EntryTapped::UnlessAtMostTwo => lands > 2,
                    EntryTapped::IfOtherLandsAtLeast(minimum) => lands >= usize::from(minimum),
                    _ => lands < 2,
                }
            }
        }
    }

    fn move_object_raw(&mut self, id: CardId, destination: Zone) -> ZoneChange {
        let tapped = destination == Zone::Battlefield
            && !self.state.objects[id as usize]
                .card
                .enters_under_opponent_control()
            && self.enters_tapped(id);
        self.move_object_raw_with_entry(id, destination, tapped)
    }

    fn move_object_raw_with_entry(
        &mut self,
        id: CardId,
        destination: Zone,
        tapped: bool,
    ) -> ZoneChange {
        self.refresh_continuous_designations();
        assert!(
            destination != Zone::Battlefield
                || !matches!(
                    self.state.objects[id as usize].card.entry_tapped(),
                    EntryTapped::PayLife(_)
                        | EntryTapped::UnlessBehold(_)
                        | EntryTapped::UnlessRevealOrControlSubtype(_)
                        | EntryTapped::UnlessRevealEitherSubtype(..)
                ),
            "choice-bearing entry must be staged"
        );
        let before = self.object_view(id);
        let control_watch = self.freeze_control_watch();
        let event = self.transition_object(before, destination, tapped);
        self.refresh_controllers_after(Some(control_watch));
        event
    }

    fn transition_object(
        &mut self,
        before: ObjectView,
        destination: Zone,
        tapped: bool,
    ) -> ZoneChange {
        let counters = self.pre_entry_counters(&before, destination);
        self.transition_object_with_counters(before, destination, tapped, counters)
    }

    fn transition_object_with_counters(
        &mut self,
        before: ObjectView,
        destination: Zone,
        tapped: bool,
        counters: Counters,
    ) -> ZoneChange {
        self.transition_object_under_control(before, destination, tapped, counters, None, false)
    }

    /// Waiting abilities may reach the stack after their exact sources leave.
    /// Preserve event facts while retaining source targeting LKI.
    pub(super) fn capture_waiting_source_types(&mut self, before: &ObjectView, phasing_out: bool) {
        self.capture_waiting_source_changes(Some(before), None, phasing_out);
    }

    fn capture_waiting_stack_source_types(
        &mut self,
        departures: &linear::IdMap<Option<&ObjectView>>,
    ) {
        self.capture_waiting_source_changes(None, Some(departures), false);
    }

    fn capture_waiting_source_changes<'a>(
        &mut self,
        single: Option<&'a ObjectView>,
        departures: Option<&linear::IdMap<Option<&'a ObjectView>>>,
        phasing_out: bool,
    ) {
        let source_view = |object: Option<ObjectRef>| {
            single.or_else(|| *departures?.get(linear::identity(object))?)
        };
        let update_delayed = |item: &mut SpellView| {
            if let Some(before) = source_view(item.source.map(|source| source.object)) {
                // Delayed spell damage uses the spell as it last existed
                // on the stack, including grants that changed since casting.
                if item.remember_source_types_at_departure(before) && before.zone == Zone::Stack {
                    item.source_keywords = before.keywords;
                }
                item.remember_source_target_lki_at_departure(before);
            }
            if departures.is_some()
                && let Some(event) = &item.cast_event
                && let Some(before) = source_view(Some(event.object))
            {
                item.remember_source_target_lki_at_departure(before);
            }
        };
        let state = &mut self.state;
        let blocks = &state.blocks;
        let objects = &state.objects;
        let combat_opponents = std::cell::LazyCell::new(|| {
            let before = single.or_rollback("a battlefield source's combat opponents");
            SourceCombatOpponent::capture(before.id, blocks, objects)
        });
        for item in state
            .stack
            .iter_mut()
            .chain(&mut state.pending_triggers)
            .chain(&mut state.ordering_triggers)
            .chain(state.resolving.iter_mut().map(|r| &mut r.item))
            .chain(state.announcing.iter_mut().map(|a| &mut a.item))
            .chain(state.activation_payment.iter_mut().map(|p| &mut p.item))
            .chain(
                state
                    .mana_announcement_stack
                    .iter_mut()
                    .flat_map(|frames| frames.iter_mut())
                    .map(|frame| &mut frame.announcement.item),
            )
        {
            item.visit_with_captured_copies_mut(|packet| {
                if departures.is_some()
                    && let Some(event) = &packet.cast_event
                    && let Some(before) = source_view(Some(event.object))
                {
                    packet.remember_source_target_lki_at_departure(before);
                }
                let Some(before) = source_view(packet.source.map(|source| source.object)) else {
                    return;
                };
                // Phasing skips the zone-change hooks that normally retain source types
                // and keywords. Capture them before any permanent in the batch phases out.
                if phasing_out && packet.remember_source_types_at_departure(before) {
                    packet.source_keywords = before.keywords;
                }
                packet.remember_source_target_lki_at_departure(before);
                if before.zone == Zone::Battlefield
                    && packet
                        .source
                        .is_some_and(|source| source.object == before.reference)
                    && packet.needs_combat_opponents()
                {
                    if !combat_opponents.is_empty() {
                        packet
                            .targeting_lki
                            .get_or_insert_default()
                            .source_combat_opponents = Some((*combat_opponents).clone());
                    } else if let Some(facts) = &mut packet.targeting_lki {
                        facts.source_combat_opponents = None;
                    }
                }
            });
        }
        for item in [
            state
                .delayed_artifact_copies
                .as_deref_mut()
                .map(|v| v.as_mut_slice()),
            state
                .delayed_attack_this_turn
                .as_deref_mut()
                .map(|v| v.as_mut_slice()),
            state
                .delayed_opponent_attack_until_next_turn
                .as_deref_mut()
                .map(|v| v.as_mut_slice()),
            state
                .delayed_main_mana
                .as_deref_mut()
                .map(|v| v.as_mut_slice()),
            state
                .delayed_upkeep_tokens
                .as_deref_mut()
                .map(|v| v.as_mut_slice()),
            state.combat_rules.as_mut().and_then(|rules| {
                rules
                    .begin_combat_this_turn
                    .as_deref_mut()
                    .map(|rows| rows.as_mut_slice())
            }),
        ]
        .into_iter()
        .flatten()
        .flatten()
        {
            update_delayed(item);
        }
        for item in state
            .combat_rules
            .as_mut()
            .and_then(|rules| rules.scheduled_combat_triggers.as_deref_mut())
            .into_iter()
            .flatten()
            .map(|row| &mut row.trigger)
        {
            update_delayed(item);
        }
        for item in state
            .delayed_target_events
            .as_deref_mut()
            .into_iter()
            .flatten()
            .map(|row| &mut row.packet)
            .chain(
                state
                    .delayed_returns
                    .as_deref_mut()
                    .into_iter()
                    .flatten()
                    .map(|row| &mut row.item),
            )
            .chain(
                state
                    .earthbend_returns
                    .as_deref_mut()
                    .into_iter()
                    .flatten()
                    .map(|row| &mut row.item),
            )
            .chain(
                state
                    .manifest
                    .iter_mut()
                    .flat_map(|data| &mut data.deaths)
                    .map(|row| &mut row.source),
            )
        {
            update_delayed(item);
        }
        if let Some(batches) = &mut state.delayed_sacrifices {
            for batch in batches.iter_mut() {
                if let Some(before) = source_view(Some(batch.view.source))
                    && batch.view.source == before.reference
                {
                    batch.facts.kinds = before.kinds;
                }
            }
        }
    }

    fn transition_object_under_control(
        &mut self,
        before: ObjectView,
        destination: Zone,
        tapped: bool,
        counters: Counters,
        entry_controller: Option<Player>,
        shuffle_instead_of_graveyard: bool,
    ) -> ZoneChange {
        self.transition_object_configured(
            before,
            destination,
            tapped,
            counters,
            entry_controller,
            None,
            |rules| rules.shuffle_spell = shuffle_instead_of_graveyard,
        )
    }

    fn raw_entry_designations(
        &self,
        before: &ObjectView,
        destination: Zone,
        controller: Option<Player>,
    ) -> (bool, Option<Card>) {
        if destination != Zone::Battlefield {
            return (false, None);
        }
        let day = self.state.day_night.is_none() && before.card.establishes_day_as_enters();
        if !day && before.card.linked_exile_emblem_as_enters().is_none() {
            return (false, None);
        }
        let mut entry = entries::EntryMove::from_view(before.clone(), destination, false);
        entry.controller = controller.unwrap_or(before.controller);
        (
            day && entry.establishes_day_on_entry(|entry| self.ghost_entry_preview(entry)),
            entry.emblem_on_entry(|entry| self.ghost_entry_preview(entry)),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn transition_object_configured(
        &mut self,
        before: ObjectView,
        destination: Zone,
        tapped: bool,
        counters: Counters,
        entry_controller: Option<Player>,
        library_index: Option<usize>,
        configure: impl FnOnce(&mut zone_replacements::FrozenRules),
    ) -> ZoneChange {
        self.capture_event_object_facts(std::iter::once(&before));
        self.capture_source_quantities(std::iter::once(&before));
        let mut rules = self.freeze_zone_rules(&before, destination, None);
        configure(&mut rules);
        let mut plan = self.plan_zone_move(&before, destination, rules);
        plan.library_index = library_index;
        let returned_hand_observers =
            if before.zone == Zone::Battlefield && destination == Zone::Hand {
                self.freeze_returned_hand_observers()
            } else {
                None
            };
        let graveyard_observers = if before.zone == Zone::Graveyard {
            self.freeze_graveyard_observers()
        } else if before.zone == Zone::Battlefield {
            self.freeze_exile_batch_observers()
        } else {
            None
        };
        let battlefield_departure = (before.zone == Zone::Battlefield)
            .then(|| self.freeze_battlefield_departure_observers([before.reference]))
            .flatten();
        let entry_controller =
            self.raw_entry_controller(&before, plan.destination, entry_controller);
        let tapped = tapped
            || (plan.destination == Zone::Battlefield
                && before.card.enters_under_opponent_control()
                && self
                    .enters_tapped_for(before.id, entry_controller.unwrap_or(before.controller)));
        let (establishes_day, entry_emblem) =
            self.raw_entry_designations(&before, plan.destination, entry_controller);
        self.commit_planned_zone_move(
            before,
            plan,
            tapped,
            counters,
            EntryIdentity {
                tribute: None,
                kicked: false,
                establishes_day,
                entry_emblem,
                controller: entry_controller,
                face: None,
                copy: None,
                choice: None,
                meld: None,
            },
            ZoneObservers {
                graveyard: graveyard_observers,
                returned_hand: returned_hand_observers,
                battlefield_departure,
                ..ZoneObservers::default()
            },
        )
    }

    fn library_top_witnesses(&self, owner: Player) -> LibraryTopWitnesses {
        LibraryTopWitnesses {
            public: self.public_library_top(owner),
            opponent: self.private_library_top(owner.other(), owner),
        }
    }

    fn commit_planned_zone_move(
        &mut self,
        before: ObjectView,
        mut plan: zone_replacements::Plan,
        tapped: bool,
        counters: Counters,
        entry: EntryIdentity,
        observers: ZoneObservers,
    ) -> ZoneChange {
        let EntryIdentity {
            tribute,
            kicked,
            controller: entry_controller,
            establishes_day,
            entry_emblem,
            face: entering_face,
            copy: entering_copy,
            choice: entering_choice,
            meld: entering_meld,
        } = entry;
        let ZoneObservers {
            graveyard: graveyard_observers,
            returned_hand: returned_hand_observers,
            battlefield_departure: battlefield_departure_observers,
            library_arrangement,
            library_top_witnesses,
            private_library_hand_pick,
            stack_departures_prepared,
        } = observers;
        let replacement_token = match plan.completion {
            Some(zone_replacements::ZoneMoveCompletion::ExileCreateToken(player, token)) => {
                let sources = plan
                    .token_sources
                    .take()
                    .unwrap_or_else(|| self.freeze_token_sources());
                Some((player, token, sources))
            }
            _ => None,
        };
        let id = before.id;
        let was_card = self.merged_permanent(before.reference).map_or_else(
            || self.state.objects[id as usize].is_card(),
            |row| {
                plan.card_destination() == plan.destination
                    && row.components.iter().any(|part| !part.token)
            },
        );
        if plan.prevented {
            if plan.destination == Zone::Battlefield
                && matches!(before.zone, Zone::Stack | Zone::Graveyard)
            {
                self.continue_entering_trigger_grants(
                    before.reference,
                    before.reference,
                    before.zone,
                );
            }
            return ZoneChange {
                was_card,
                was_face_down: false,
                linked_exile_life: None,
                replacement_token: None,
                melded_after: None,
                merged_after: None,
                token_created: false,
                shuffled_in_place: false,
                revealed_by_move: false,
                cast_event: None,
                convokers: None,
                tribute: None,
                entry_counter_player: None,
                graveyard_observers: None,
                returned_hand_observers: None,
                battlefield_departure_observers: None,
                was_cast: false,
                cast_with_revealed_or_controlled_subtype: false,
                cast_origin: None,
                evoked: false,
                spectacle: false,
                surged: false,
                gift: None,
                after: before.reference,
                destination: before.zone,
                before,
                moved: false,
                sacrificed_by: None,
                offspring_paid: false,
                kicked: false,
                kicker_count: 0,
                bargained: false,
                x: 0,
                evidence_collected: false,
            };
        }
        // A public exile can be followed by another move within this action.
        // Capture it before its exact exile reference and visibility are lost.
        if before.zone == Zone::Exile {
            self.capture_public_hand_exiles();
        }
        if !stack_departures_prepared {
            self.capture_mana_copy_source_departure(&before);
            if before.zone == Zone::Stack {
                self.capture_stack_copy_departure(id);
            }
        }
        let destination = plan.destination;
        let departing_meld = self.melded_permanent(before.reference);
        if before.zone == Zone::Graveyard
            && destination != Zone::Graveyard
            && !before.is_token()
            && !before.card.is_emblem()
            && !self.state.objects[id as usize].is_spell_copy()
        {
            let count =
                &mut self.state.players[before.owner.index()].cards_left_graveyard_this_turn;
            *count = count
                .checked_add(1)
                .capacity("graveyard departure history exhausted");
        }
        // Outside is an internal staging zone for newly allocated tokens. A
        // ceased token is on the free list and cannot move again (CR111.8).
        let fresh_token = before.zone == Zone::Outside && !self.state.free_tokens.contains(&id);
        if (self.state.objects[id as usize].is_spell_copy() && before.zone == Zone::Outside)
            || before.card.is_emblem()
            || (before.is_token() && before.zone != Zone::Battlefield && !fresh_token)
        {
            return ZoneChange {
                was_card,
                was_face_down: false,
                linked_exile_life: None,
                replacement_token: None,
                melded_after: None,
                merged_after: None,
                token_created: false,
                shuffled_in_place: false,
                revealed_by_move: false,
                cast_event: None,
                convokers: None,
                tribute: None,
                entry_counter_player: None,
                graveyard_observers: None,
                returned_hand_observers: None,
                battlefield_departure_observers: None,
                was_cast: false,
                cast_with_revealed_or_controlled_subtype: false,
                cast_origin: None,
                evoked: false,
                spectacle: false,
                surged: false,
                gift: None,
                after: before.reference,
                destination: before.zone,
                before,
                moved: false,
                sacrificed_by: None,
                offspring_paid: false,
                kicked: false,
                kicker_count: 0,
                bargained: false,
                x: 0,
                evidence_collected: false,
            };
        }
        if before.zone == Zone::Library
            && destination == Zone::Library
            && let Some(shuffle) = plan.shuffle
        {
            self.shuffle_zone_card(&before, shuffle);
            return ZoneChange {
                was_card,
                was_face_down: false,
                linked_exile_life: None,
                replacement_token: None,
                melded_after: None,
                merged_after: None,
                token_created: false,
                shuffled_in_place: true,
                revealed_by_move: shuffle == zone_replacements::ZoneShuffle::Reveal,
                cast_event: None,
                convokers: None,
                tribute: None,
                entry_counter_player: None,
                graveyard_observers: None,
                returned_hand_observers: None,
                battlefield_departure_observers: None,
                was_cast: false,
                cast_with_revealed_or_controlled_subtype: false,
                cast_origin: None,
                evoked: false,
                spectacle: false,
                surged: false,
                gift: None,
                after: before.reference,
                destination,
                before,
                moved: false,
                sacrificed_by: None,
                offspring_paid: false,
                kicked: false,
                kicker_count: 0,
                bargained: false,
                x: 0,
                evidence_collected: false,
            };
        }
        if before.zone == Zone::Battlefield && destination != Zone::Battlefield {
            self.capture_copiable_resolution_target(before.reference);
        }
        if before.zone == Zone::Library
            && destination == Zone::Graveyard
            && !self.state.objects[id as usize].is_spell_copy()
        {
            let count =
                &mut self.state.players[before.owner.index()].cards_library_to_graveyard_this_turn;
            *count = count
                .checked_add(1)
                .capacity("library-to-graveyard history exhausted");
        }
        // An undone public move cannot erase knowledge acquired during the cast.
        // Preserve the exact checkpoint incarnation. Irreversible changes to
        // library order are replayed separately.
        let exposes_hidden_card = match before.zone {
            Zone::Hand => matches!(
                destination,
                Zone::Graveyard | Zone::Battlefield | Zone::Stack
            ),
            Zone::Library => destination == Zone::Stack,
            _ => false,
        };
        if exposes_hidden_card
            && !(destination == Zone::Stack
                && manifest::FaceDownCause::is_creature_spell_definition(before.card))
            && let Some(rollback) = &mut self.state.cast_rollback
            && rollback
                .before
                .objects
                .get(id as usize)
                .is_some_and(|original| {
                    original.zone == before.zone
                        && original.generation == before.reference.generation
                })
            && !rollback.obscured_hand_cards.contains(&id)
            && !rollback.public_hand_cards.contains(&id)
        {
            rollback.public_hand_cards.push(id);
        }
        if destination == Zone::Library {
            self.obscure_rollback_hand_card(id);
            self.obscure_rollback_face_down(id);
        }
        if destination == Zone::Exile
            && !before.is_token()
            && !before.card.is_emblem()
            && !self.state.objects[id as usize].is_spell_copy()
        {
            self.state.cards_exiled_this_turn = true;
        }
        // CR400.8: re-exiling an exiled card creates a new incarnation even
        // though its zone stays exile. Clear exact links and permissions below.
        assert!(
            before.zone != destination || destination == Zone::Exile,
            "same-zone moves are ordering operations except re-exile"
        );
        if before.zone == Zone::Graveyard {
            self.unregister_graveyard_sources(id);
        }
        self.forget_suspend_card(before.reference);
        self.forget_borrowed_source(before.reference);
        self.forget_power_up_object(before.reference);
        if let Some(state) = &mut self.state.roles {
            state
                .harnessed
                .retain(|reference| *reference != before.reference);
            state
                .regeneration_shields
                .retain(|shield| shield.recipient != before.reference);
            if let Some(rows) = &mut state.regeneration_prohibited_this_turn
                && let Ok(index) = rows.search_ordered_key(&before.reference, |&object| object)
            {
                rows.remove(index);
                if rows.is_empty() {
                    state.regeneration_prohibited_this_turn = None;
                }
            }
            state
                .chosen_creature_links
                .retain(|link| link.source != before.reference);
        }
        self.forget_face_change(before.reference);
        self.forget_meld_departure_order(before.reference);
        self.forget_merge_departure_order(before.reference);
        self.forget_melded_permanent(before.reference);
        if let Some(state) = &mut self.state.roles {
            state.keyword_effects.retain(|row| {
                row.recipient != before.reference
                    || !(matches!(row.origin, KeywordEffectOrigin::Counter { .. })
                        || (before.zone == Zone::Battlefield
                            && row.expires_turn.is_none()
                            && matches!(row.origin, KeywordEffectOrigin::Resolution { .. })))
            });
        }
        let spell_return = self.forget_object_zone_replacements(
            before.reference,
            plan.completion,
            stack_departures_prepared,
        );
        self.forget_cast_entry_counters(before.reference);
        if !stack_departures_prepared {
            self.capture_turn_callback_source_departure(&before);
            self.capture_source_prevention_departure(&before);
            if before.zone == Zone::Battlefield {
                self.remember_damage_redirection_attachment(&before);
            }
            self.capture_source_counter_departure(&before);
        }
        self.capture_target_types_departure(&before);
        self.clear_entry_value(before.reference);
        if before.zone == Zone::Battlefield {
            self.forget_chosen_attachment_copy(before.reference);
        }
        if let Some(notes) = &mut self.state.noted_life {
            notes.retain(|(object, _)| *object != before.reference);
            if notes.is_empty() {
                self.state.noted_life = None;
            }
        }
        if before.zone == Zone::Battlefield {
            self.forget_prepared(before.reference);
            self.clear_suspected_reference(before.reference);
            self.forget_solved_case(before.reference);
            self.forget_secret_creature_type(before.reference);
            self.forget_graveyard_type_source(before.reference);
        }
        if before.zone == Zone::Battlefield && destination == Zone::Exile && before.is_creature() {
            let count = &mut self.state.players[before.controller.index()]
                .controlled_creatures_exiled_this_turn;
            *count = count
                .checked_add(1)
                .capacity("exiled creature history exhausted");
        }
        if before.zone == Zone::Battlefield
            && destination == Zone::Graveyard
            && before.is_creature()
        {
            self.state.players[before.controller.index()].controlled_creature_died_this_turn = true;
            let deaths = &mut self.state.players[before.controller.index()]
                .controlled_creatures_died_this_turn;
            *deaths = deaths
                .checked_add(1)
                .capacity("controlled creature death history exhausted");
            self.state.creatures_died_this_turn = self
                .state
                .creatures_died_this_turn
                .checked_add(1)
                .capacity("creature death history exhausted");
            if !before.is_token() {
                // One death per permanent, including a meld or merge with multiple cards.
                self.record_nontoken_death(before.controller);
                let count = &mut self.state.nontoken_creatures_died_this_turn;
                *count = count
                    .checked_add(1)
                    .capacity("nontoken creature death history exhausted");
            }
            self.state.non_zombie_creature_died_this_turn |= !before.has_subtype("Zombie");
        }
        if before.zone == Zone::Battlefield {
            if destination == Zone::Hand {
                self.state.players[before.owner.index()]
                    .turn_facts
                    .permanent_returned_to_your_hand = true;
            }
            let controller = &mut self.state.players[before.controller.index()];
            controller.turn_facts.permanent_left_battlefield = true;
            if before.is_creature() {
                let departures = &mut controller.controlled_creature_departures_this_turn;
                *departures = departures
                    .checked_add(1)
                    .capacity("controlled creature departure history exhausted");
            }
            self.state.void_active_this_turn |= before.kinds & 2 == 0;
            self.capture_stat_subject_battlefield_stats(&before);
            self.forget_vehicle_animation(before.reference);
            self.forget_exertions(before.reference);
            self.forget_next_untap_locks(before.reference);
        }
        self.forget_adventure(before.reference);
        let generation = before
            .reference
            .generation
            .checked_add(1)
            .capacity("object generation exhausted");
        if before.zone == Zone::Graveyard {
            self.forget_activation_observer(id);
            self.forget_graveyard_cast_permission(before.reference);
            self.forget_embalm(before.reference);
        }
        let library_index = plan.library_index.or_else(|| {
            (plan.completion == Some(zone_replacements::ZoneMoveCompletion::LibraryBottom))
                .then_some(0)
        });
        let arranged = library_arrangement == Some(before.owner);
        let (revealed_top, library_to_known_hand) = if before.zone == Zone::Library {
            let witnesses =
                library_top_witnesses.unwrap_or_else(|| self.library_top_witnesses(before.owner));
            let revealed_top = witnesses.public == Some(before.reference);
            (
                revealed_top,
                destination == Zone::Hand
                    && !private_library_hand_pick
                    && (revealed_top || witnesses.opponent == Some(before.reference)),
            )
        } else {
            (false, false)
        };
        // Compare the completed arrangement with its original top after reserved
        // cards are restored. Replacement shuffles still invalidate it directly.
        if !arranged {
            let changes_library_top = destination == Zone::Library
                && was_card
                && library_index.is_none_or(|index| {
                    self.library_card_position(before.owner, 0)
                        .is_none_or(|top| index > top)
                });
            if before.zone == Zone::Library && revealed_top || changes_library_top {
                self.forget_library_top(before.owner);
            } else if before.zone == Zone::Library
                && self.top_library_card(before.owner) == Some(id)
            {
                self.library_top_changed(before.owner);
            }
        }
        if before.zone == Zone::Hand && !self.state.known_hand.is_empty() {
            self.state
                .known_hand
                .retain(|&reference| reference != before.reference);
        }
        if before.zone == Zone::Library {
            let library = &mut self.state.players[before.owner.index()].library;
            let position = library
                .iter()
                .rposition(|&card| card == id)
                .or_rollback("library membership");
            library.remove(position);
        }
        if before.zone == Zone::Exile {
            self.forget_encoded_card(before.reference);
            self.remove_plot_and_foretell(before.reference);
            self.remove_warped(before.reference);
            self.state
                .exile_permissions
                .retain(|p| p.object != before.reference);
            self.state
                .exile_links
                .retain(|link| link.exiled != before.reference);
        }
        if before.zone == Zone::Stack && !stack_departures_prepared {
            self.capture_waiting_source_types(&before, false);
            if let Some(index) = self.state.stack.iter().position(|spell| {
                spell.kind == StackKind::Spell
                    && spell
                        .source
                        .is_some_and(|source| source.object == before.reference)
            }) {
                let departed = self.state.stack.remove(index);
                self.retain_departing_stack_for_triggers(&departed);
            }
        }
        if before.zone == Zone::Battlefield {
            self.capture_delayed_copy_source_departure(&before);
            self.capture_waiting_source_types(&before, false);
            self.forget_temporary_control(before.reference);
            self.consume_adapt_counter_override(before.reference);
            self.forget_role(before.reference);
            self.forget_attachment_origin(before.reference);
            self.forget_base_stats(before.reference);
            self.forget_animations(before.reference);
            self.forget_creature_types(before.reference);
            self.forget_live_static_source(before.reference);
            self.forget_ability_source(before.reference);
            self.forget_hand_size_source(before.reference);
            self.end_linked_hand_size_effects(&[before.reference]);
            if let Some(facts) = self
                .state
                .resolving
                .as_mut()
                .and_then(|resolution| resolution.facts.as_mut())
            {
                for target in facts
                    .targets
                    .iter_mut()
                    .filter(|fact| fact.object == Some(before.reference))
                {
                    target.controller = before.controller;
                }
            }
            // Abilities use the source's actual last-known keywords if it leaves,
            // including gains made after that ability was announced.
            for item in self
                .state
                .stack
                .iter_mut()
                .chain(&mut self.state.pending_triggers)
                .chain(&mut self.state.ordering_triggers)
                .chain(self.state.resolving.iter_mut().map(|r| &mut r.item))
                .chain(self.state.announcing.iter_mut().map(|a| &mut a.item))
                .chain(
                    self.state
                        .activation_payment
                        .iter_mut()
                        .map(|p| &mut p.item),
                )
                .chain(
                    self.state
                        .mana_announcement_stack
                        .iter_mut()
                        .flat_map(|v| v.iter_mut())
                        .map(|f| &mut f.announcement.item),
                )
            {
                item.visit_with_captured_copies_mut(|item| {
                    if (item.needs_target_controller_lki()
                        && item
                            .targets
                            .iter()
                            .any(|bound| bound.object == Some(before.reference)))
                        || (item.attachment_reference(&self.state.objects)
                            == Some(before.reference)
                            && item.reads_attached_controller())
                    {
                        item.remember_departed_controller(&before);
                    }
                    if item
                        .source
                        .is_some_and(|source| source.object == before.reference)
                    {
                        item.source_keywords = before.keywords;
                        item.source_tapped = before.tapped;
                        item.source_attachment = before.attached_to;
                        item.source_attached_player = before.attached_to_player;
                        item.source.as_mut().or_rollback("matched source").facts =
                            DamageFacts::from_view(&before);
                        // Opt-in copy continuations read the last battlefield blueprint,
                        // not the blueprint from when the ability originally triggered.
                        if item.needs_source_copy_lki() {
                            let recipe = before
                                .copy_recipe
                                .unwrap_or_else(|| CopyRecipe::new(before.card));
                            item.source_copy_recipe = (recipe.definition
                                != item.source.or_rollback("matched source").card
                                || recipe.needs_source_snapshot())
                            .then(|| Box::new(recipe));
                        }
                    }
                });
            }
            if let Some(data) = &mut self.state.evidence_data {
                data.sources.retain(|&source| source != id);
            }
            if let Some(data) = &mut self.state.explore_data {
                data.sources.retain(|&source| source != id);
            }
            self.forget_trigger_multiplier_source(id);
            self.state.static_sources.retain(|&source| source != id);
            self.state.token_replacement_sources.forget(id);
            self.state.cast_sources.retain(|&source| source != id);
            self.forget_expend_source(id);
            self.forget_bend_source(id);
            self.forget_bound_source(id);
            self.forget_activation_observer(id);
            self.state.attack_sources.retain(|&source| source != id);
            self.forget_control_change_source(id);
            self.forget_spell_counter_source(id);
            if let Some(roles) = &mut self.state.roles {
                roles.fight_sources.forget(id);
            }
            self.state.tap_sources.retain(|&source| source != id);
            self.state.damage_sources.retain(|&source| source != id);
            self.state.discard_sources.forget(id);
            self.state.draw_sources.retain(|&source| source != id);
            self.state.step_sources.retain(|&source| source != id);
            self.state.life_sources.retain(|&source| source != id);
            self.state.scry_sources.forget(id);
            self.state.renown_sources.forget(id);
            self.state.investigate_sources.forget(id);
            self.state.entry_observers.forget(id);
            self.state.counter_sources.retain(|&source| source != id);
            self.state.death_sources.retain(|&source| source != id);
            self.forget_ability_target_source(id);
            self.state.attachment_sources.retain(|&source| source != id);
            self.state.attackers.retain(|attacker| attacker.card != id);
            self.state.blocking.retain(|&blocker| blocker != id);
            self.state
                .blocks
                .retain(|&(blocker, attacker)| blocker != id && attacker != id);
            self.state.selected_attackers.retain(|a| a.card != id);
            for attack in self
                .state
                .attackers
                .iter_mut()
                .chain(&mut self.state.selected_attackers)
            {
                if matches!(attack.defender, Some(CombatDefender::Planeswalker(r) | CombatDefender::Battle(r)) if r == before.reference)
                {
                    attack.defender = None;
                }
            }
            self.state
                .selected_blocks
                .retain(|&(blocker, attacker)| blocker != id && attacker != id);
            self.state.first_strikers.retain(|&card| card != id);
            // A surviving attacker remains blocked after its last blocker leaves.
        }
        // Every departure observer above used the old complete layer-one facts.
        // The new incarnation carries the underlying physical definition only.
        let disguised_spell = if before.zone == Zone::Stack {
            self.take_face_down_spell(before.reference)
        } else {
            None
        };
        if let Some(row) = disguised_spell
            && destination != Zone::Battlefield
        {
            // A face-down spell that leaves the stack is publicly revealed.
            self.remember_revealed_disguise(before.id);
            self.record_zone_reveal(row.underlying, before.owner, Zone::Stack);
        }
        // A concealed lower component must be revealed on departure, but it
        // does not make the permanent itself face down (CR 731.2).
        let was_face_down = before.zone == Zone::Battlefield && self.is_face_down(before.reference);
        let departing_merge = self.take_merged_permanent(before.reference);
        let manifested_physical = if before.zone == Zone::Battlefield {
            // Consume the top's mask even when a different component
            // retains the battlefield slot as the merge splits.
            let top = self.take_face_down_physical(before.reference);
            departing_merge.as_ref().map_or(top, |row| {
                let anchor = row.anchor();
                anchor.face_down.then_some(anchor.card)
            })
        } else {
            None
        };
        if let Some(physical) = manifested_physical {
            // CR708.9: reveal the physical card even when its destination is
            // hidden (for example, a library).
            self.record_zone_reveal(physical, before.owner, Zone::Battlefield);
        }
        self.clear_battle_protector(before.reference);
        if let Some(roles) = &mut self.state.roles {
            roles.forget_delved_keywords(before.reference);
        }
        self.forget_room_doors(before.reference);
        self.forget_granted_exhaust_uses(before.reference);
        self.forget_temporary_copy(before.reference);
        if let Some(row) = &departing_merge {
            self.clear_copy_recipe(before.reference);
            let original = row.anchor();
            if let Some(recipe) = row.anchor_recipe.as_deref() {
                self.set_copy_recipe(before.reference, *recipe);
            }
            let obj = &mut self.state.objects[id as usize];
            obj.copy_kind = row.original_kind;
            obj.card = original.card;
        } else if self.state.objects[id as usize].loses_copy_recipe_on_move(before.zone) {
            // Departure observers already captured the old copiable values.
            self.clear_copy_recipe(before.reference);
        }
        self.forget_copy_grant_origin(before.reference);
        let anchor_destination = if plan.card_destination() != destination {
            self.state.cards_exiled_this_turn = true;
            if self.state.objects[id as usize].is_card() {
                plan.card_destination()
            } else {
                destination
            }
        } else {
            destination
        };
        let copy_physical_card =
            entering_meld.map_or(self.state.objects[id as usize].card, |meld| meld.combined);
        let obj = &mut self.state.objects[id as usize];
        obj.resolve_spell_copy(before.zone, destination);
        obj.card = if let Some(meld) = departing_meld {
            meld.front_cards[0]
        } else if let Some(physical) = manifested_physical {
            physical.front_face()
        } else if let Some(row) = disguised_spell
            && destination != Zone::Battlefield
        {
            row.underlying.front_face()
        } else if let Some(face) = entering_face
            && destination == Zone::Battlefield
        {
            face
        } else if destination == Zone::Battlefield && before.zone == Zone::Stack {
            before.card
        } else if !obj.is_token() && !obj.is_spell_copy() {
            obj.card
                .room_parent()
                .or_else(|| obj.card.split_parent())
                .unwrap_or_else(|| obj.card.front_face())
        } else {
            obj.card
        };
        obj.zone = anchor_destination;
        obj.phased_out_under = None;
        obj.phased_out_indirectly = false;
        // Only stack and battlefield objects have independent control.
        obj.controller = if matches!(destination, Zone::Battlefield | Zone::Stack) {
            entry_controller.unwrap_or(before.controller)
        } else {
            obj.owner
        };
        obj.flashback = false;
        obj.entered_from_cast_spell = false;
        obj.entered_kicked = destination == Zone::Battlefield && kicked;
        obj.cast_marker = None;
        obj.generation = generation;
        obj.tapped = tapped;
        obj.summoning_sick = destination == Zone::Battlefield;
        obj.damage = 0;
        obj.damaged_this_turn = false;
        obj.damage_dealt_this_turn = DamageDealtThisTurn::None;
        obj.targeted_this_turn_by = 0;
        obj.exerted_this_turn = false;
        obj.incarnation_history = IncarnationHistory::EMPTY;
        obj.deathtouch_since_sba = false;
        obj.growth = Stats::default();
        obj.gained_keywords = Keywords::NONE;
        obj.text_changes = Default::default();
        obj.counters = counters.hot();
        obj.used_abilities = 0;
        obj.loyalty_usage = LoyaltyUsage::UNUSED;
        obj.class_level = 1;
        obj.attached_to = None;
        obj.attached_to_player = None;
        // Preserve the zone order of physical cards and transient spell/card
        // copies until state-based cleanup. Card-only library operations filter
        // copies; tokens do not enter this ordered index.
        let library_insertion = if destination == Zone::Library && !obj.is_token() {
            let library = &mut self.state.players[obj.owner.index()].library;
            if let Some(index) = library_index.filter(|_| was_card) {
                #[cfg(feature = "test-support")]
                legality_work::library_bottom_slot_moves(library.len().saturating_sub(index));
                library.insert(index, id);
                Some(index)
            } else {
                let index = library.len();
                library.push(id);
                Some(index)
            }
        } else {
            None
        };
        let entry_identity = (obj.controller, obj.card);
        if before.zone == Zone::Battlefield && destination != Zone::Battlefield {
            self.departed_continuous_library_reveal_source(id);
        }
        if let Some(row) = disguised_spell
            && destination == Zone::Battlefield
        {
            self.state
                .manifest
                .get_or_insert_with(Default::default)
                .permanents
                .push(manifest::FaceDownPermanent {
                    object: ObjectRef {
                        card: id,
                        generation,
                    },
                    underlying: row.underlying,
                    cause: row.cause,
                    known: row.known,
                    known_to: row.known_to,
                });
        }
        self.advance_copy_recipe(
            before.reference,
            ObjectRef {
                card: id,
                generation,
            },
        );
        if destination == Zone::Battlefield
            && before.zone == Zone::Stack
            && let Some((_, door)) = before.card.room_half()
        {
            self.open_room_on_entry(self.object_ref(id), door);
        }
        if destination == Zone::Battlefield
            && let Some(recipe) = entering_copy
        {
            let physical_card = entering_face
                .filter(|face| face.front_face() == copy_physical_card.front_face())
                .unwrap_or(copy_physical_card);
            self.install_entry_copy(self.object_ref(id), physical_card, recipe);
        }
        if destination == Zone::Battlefield
            && let Some(factory) = entry_emblem
        {
            self.create_linked_entry_emblem(self.object_ref(id), factory);
        }
        if destination == Zone::Battlefield
            && self.state.objects[id as usize]
                .card
                .notes_controller_life_as_enters()
            && self.printed_abilities_available(id)
        {
            let player = self.state.objects[id as usize].controller;
            self.set_source_life_note(self.object_ref(id), self.state.players[player.index()].life);
        }
        if destination == Zone::Battlefield
            && let Some(value) =
                entering_choice.filter(|value| *value != EntryChoiceValue::Declined)
        {
            self.set_entry_value(self.object_ref(id), value);
        }
        if before.zone == Zone::Stack {
            self.continue_stack_characteristics(&before, self.object_ref(id), destination);
            self.continue_cast_creature_types(before.reference, self.object_ref(id), destination);
        }
        if destination == Zone::Battlefield
            && let Some(meld) = entering_meld
        {
            self.finish_meld_entry(self.object_ref(id), meld);
        }
        if destination == Zone::Battlefield && counters.has_any() {
            // Simultaneous entries establish creature membership as a batch.
            let reference = self.object_ref(id);
            let controller = self.state.objects[id as usize].controller;
            counter_placement_history::record_entry(
                &mut self.state.counter_placement_history,
                reference,
                controller,
                &counters,
                tribute,
                false,
            );
        }
        self.set_counters(id, counters);
        if destination == Zone::Battlefield {
            let (owner, _) = entry_identity;
            // Register the entrant before reading its continuous types.
            self.register_battlefield_sources(id);
            self.record_nonland_entry(owner, id, self.current_kinds(id));
        } else if anchor_destination == Zone::Graveyard {
            self.register_graveyard_sources(id);
            let card = &self.state.objects[id as usize];
            // Read the physical card after the move. Each meld component
            // follows this commit path and records its own arrival.
            if before.zone != Zone::Graveyard && card.is_card() {
                let is_permanent = card.card.kind_mask() & crate::cards::PERMANENT_KINDS != 0;
                let player = &mut self.state.players[card.owner.index()];
                player.cards_entered_graveyard_this_turn = player
                    .cards_entered_graveyard_this_turn
                    .checked_add(1)
                    .capacity("graveyard arrival history exhausted");
                if is_permanent {
                    player.descended_this_turn = player
                        .descended_this_turn
                        .checked_add(1)
                        .capacity("descended history exhausted");
                }
            }
            self.record_graveyard_arrival(id, &before);
        }
        if (manifested_physical.is_some() || disguised_spell.is_some()) && destination == Zone::Hand
        {
            let reference = self.object_ref(id);
            if !self.state.known_hand.contains(&reference) {
                self.state.known_hand.push(reference);
            }
        }
        if library_to_known_hand {
            let reference = self.object_ref(id);
            if !self.state.known_hand.contains(&reference) {
                self.state.known_hand.push(reference);
            }
        }
        let after = self.object_ref(id);
        if matches!(before.zone, Zone::Stack | Zone::Graveyard) {
            self.continue_entering_trigger_grants(before.reference, after, destination);
        }
        let merged_after = departing_merge.map(|row| {
            self.split_merged_permanent(
                after,
                row,
                departing_meld,
                &mut plan,
                library_insertion.or(library_index),
            )
        });
        let melded_after = departing_meld
            .filter(|_| merged_after.is_none())
            .map(|meld| {
                self.split_melded_permanent(
                    after,
                    meld,
                    destination,
                    plan.meld_companion_first,
                    library_insertion,
                )
            });
        if let Some(shuffle) = plan.shuffle {
            self.shuffle_zone_card(&before, shuffle);
        }
        // If the original slot is a token, use a surviving physical card for
        // the primary receipt, independent of its owner's private order.
        // The ordered arrivals are still available to the destination.
        let after = merged_after
            .as_ref()
            .and_then(|cards| {
                (!cards.contains(&after))
                    .then(|| cards.iter().min_by_key(|card| card.card).copied())
                    .flatten()
            })
            .unwrap_or(after);
        if let Some(entry) = spell_return
            && was_card
            && destination == Zone::Exile
        {
            self.schedule_delayed_step(
                &entry.trigger,
                TriggerStep::End,
                CastRelation::Any,
                entry.ability,
                [after],
                None,
            );
        }
        // This effect applies once to the departing permanent, including a
        // token or a single permanent that separates into several cards.
        if plan.completion == Some(zone_replacements::ZoneMoveCompletion::ExileForExtraTurn) {
            self.add_extra_turn(before.controller, false);
        }
        let linked_exile_life = plan.completion.and_then(|completion| {
            if let Some(cards) = &merged_after {
                let mut life = None;
                for &card in cards.iter() {
                    if completion == zone_replacements::ZoneMoveCompletion::LibraryBottom
                        && cards.len() > 1
                    {
                        if self.top_library_card(before.owner) == Some(card.card) {
                            self.remember_private_library_top(before.owner, before.owner, card);
                        }
                        continue;
                    }
                    life = self
                        .complete_special_zone_move(&before, card, completion, true)
                        .or(life);
                }
                return life;
            }
            let mut life = self.complete_special_zone_move(&before, after, completion, was_card);
            if let Some(companion) =
                melded_after.and_then(|cards| cards.into_iter().find(|&card| card != after))
            {
                // The linked replacement affects both physical results, but the
                // life gain belongs to the single permanent departure.
                life = self
                    .complete_special_zone_move(&before, companion, completion, was_card)
                    .or(life);
            }
            life
        });
        if destination == Zone::Battlefield && establishes_day && self.state.day_night.is_none() {
            self.state.day_night = Some(crate::cards::DayNight::Day);
        }
        self.copy_characteristic_zone_commit(&before, self.object_ref(id), destination);
        // A Siege's protector must be an opponent; this library is two-player.
        if destination == Zone::Battlefield
            && self.current_kinds(id) & crate::cards::BATTLE_KIND != 0
        {
            let controller = self.state.objects[id as usize].controller;
            let protector = if self.has_subtype(id, "Siege") {
                controller.other()
            } else {
                controller
            };
            self.set_battle_protector(self.object_ref(id), protector);
        }
        if let Some((ability, mut source)) = plan.reflexive {
            debug_assert_eq!(destination, Zone::Exile);
            // CR603.2d: an object's trigger multipliers do not apply to the
            // reflexive ability created by its replacement ability. Preserve
            // the real source and its ordinary triggers; this witness is owned.
            source.additional_triggers = 0;
            self.queue_trigger(&source, usize::from(ability));
        }
        ZoneChange {
            was_card,
            was_face_down,
            linked_exile_life,
            replacement_token,
            melded_after,
            merged_after,
            token_created: false,
            shuffled_in_place: false,
            revealed_by_move: plan.shuffle == Some(zone_replacements::ZoneShuffle::Reveal)
                || plan.completion
                    == Some(zone_replacements::ZoneMoveCompletion::RevealDiscardToLibraryTop),
            cast_event: None,
            convokers: None,
            tribute,
            entry_counter_player: (destination == Zone::Battlefield).then_some(entry_identity.0),
            graveyard_observers,
            returned_hand_observers,
            battlefield_departure_observers,
            was_cast: false,
            cast_with_revealed_or_controlled_subtype: false,
            cast_origin: None,
            evoked: false,
            spectacle: false,
            surged: false,
            gift: None,
            before,
            after,
            destination,
            moved: true,
            sacrificed_by: None,
            offspring_paid: false,
            kicked: false,
            kicker_count: 0,
            bargained: false,
            x: 0,
            evidence_collected: false,
        }
    }

    /// Complete the turn-based declaration before dispatching attack events.
    /// Keeping this boundary explicit also permits testing live trigger guards.
    fn finish_attack_declaration(&mut self, actor: Player, pre_tapped: bool) {
        self.pay_attack_exertions(actor);
        let first_attacks: Vec<_> = self
            .state
            .selected_attackers
            .iter()
            .filter(|a| {
                !self
                    .state
                    .attacked_this_turn
                    .contains(&self.object_ref(a.card))
            })
            .map(|a| a.card)
            .collect();
        let declared_count = self.state.selected_attackers.len();
        let declared_creature_tokens = self
            .state
            .selected_attackers
            .iter()
            .filter(|attack| self.state.objects[attack.card as usize].is_token())
            .count();
        self.commit_attackers_with(actor, pre_tapped, |game, attack, view, power_event| {
            game.attack_triggers_for_declaration(
                view,
                attack.defender,
                declared_count,
                declared_creature_tokens,
                power_event,
                first_attacks.contains(&attack.card),
            );
        });
        // Beginning-of-step triggers go on the stack only after the
        // declaration, even if no attackers were declared (CR 508.2).
        self.queue_delayed_steps(Step::Attackers);
        self.give_priority();
    }
    fn commit_attackers_with(
        &mut self,
        actor: Player,
        pre_tapped: bool,
        mut event: impl FnMut(&mut Self, &AttackDeclaration, &ObjectView, turn_facts::AttackPowerEvent),
    ) {
        self.state.attack_declared = !self.state.selected_attackers.is_empty();
        self.state.players[actor.index()].attacked_this_turn |= self.state.attack_declared;
        let declared = std::mem::take(&mut self.state.selected_attackers);
        let alone = (declared.len() == 1).then(|| self.object_ref(declared[0].card));
        // Determine vigilance before any simultaneous tap changes characteristics.
        let to_tap: Vec<_> = ability_evaluation::during_visit(self, || {
            let query =
                std::cell::LazyCell::new(|| self.characteristic_query().with_contributor_index());
            declared
                .iter()
                .filter(|a| !query.keywords(a.card).contains(Keywords::VIGILANCE))
                .map(|a| a.card)
                .collect()
        });
        for attack in &declared {
            let reference = self.object_ref(attack.card);
            if !self.state.attacked_this_turn.contains(&reference) {
                self.state.attacked_this_turn.push(reference);
            }
        }
        self.state.attackers.extend(declared.iter().cloned());
        if !pre_tapped {
            self.tap_attackers_as(actor, &to_tap);
        }
        let power_event = self.record_attack_turn_facts(actor, &declared);
        let first_attack_trigger = self.state.pending_triggers.len();
        let mut views = self.declared_attack_views(&declared);
        for (attack, view) in declared.iter().zip(&views.sources) {
            event(self, attack, view, power_event);
        }
        if self.state.attack_declared {
            self.declaration_triggers(actor, alone, &declared, &mut views, power_event);
            self.observe_attack_triggers(actor, &declared, &views, first_attack_trigger);
        }
    }

    fn give_priority(&mut self) {
        if self.miracle_choice_pending() {
            return;
        }
        self.prune_exile_grant_cast_history();
        self.state.pending = Pending::Priority;
        self.state.priority = self.state.active;
        self.state.passes = 0;
    }

    // Both normal zone moves and token batches record actual entry once. All
    // entries in a simultaneous batch are recorded before entry observers run.
    fn record_nonland_entry(&mut self, controller: Player, id: CardId, kinds: u16) {
        if self.has_subtype(id, "Mount") || self.has_subtype(id, "Vehicle") {
            let count =
                &mut self.state.players[controller.index()].mount_or_vehicle_entries_this_turn;
            *count = count
                .checked_add(1)
                .capacity("Mount/Vehicle entry history exhausted");
        }
        if kinds & 2 == 0 {
            let count =
                &mut self.state.players[controller.index()].nonland_permanents_entered_this_turn;
            *count = count
                .checked_add(1)
                .capacity("nonland entry history exhausted");
        }
    }

    fn begin_turn(&mut self) {
        self.begin_turn_after(None);
    }

    fn begin_turn_after(&mut self, previous_active_casts: Option<u64>) {
        if self
            .state
            .turn_schedule
            .as_ref()
            .is_some_and(|schedule| schedule.current.is_some())
        {
            self.state.players[self.state.active.index()].has_begun_extra_turn_this_game = true;
        }
        // This-turn delayed abilities still observe cleanup SBAs and any
        // priority cycles those actions create (CR 514.3a).
        self.expire_turn_delayed_target_events();
        self.state.delayed_attack_this_turn = None;
        self.begin_combat_rules_turn();
        self.expire_manifest_deaths();
        self.expire_spell_copies();
        if let Some(roles) = &mut self.state.roles {
            roles.prohibit_opponent_nonhand_casts[self.state.active.index()] = false;
            roles.opposing_noncreature_tax_until_next_turn[self.state.active.index()] = 0;
            if let Some(values) = &mut roles.prohibited_opponent_cast_values {
                values[self.state.active.index()].clear();
                if values.iter().all(|v| v.is_empty()) {
                    roles.prohibited_opponent_cast_values = None;
                }
            }
            if let Some(names) = &mut roles.prohibited_opponent_cast_names {
                names.retain(|(controller, _)| *controller != self.state.active);
                if names.is_empty() {
                    roles.prohibited_opponent_cast_names = None;
                }
            }
            if let Some(rows) = &mut roles.owner_cast_prohibitions {
                rows.retain(|row| row.until_next_turn_of != self.state.active);
                if rows.is_empty() {
                    roles.owner_cast_prohibitions = None;
                }
            }
            roles.creature_flash_and_entry_counters[self.state.active.index()] = 0;
            roles
                .player_damage_shields
                .retain(|shield| shield.controller != self.state.active);
            roles
                .damage_doublers
                .retain(|effect| effect.controller != self.state.active);
            roles.creature_damage_shields.retain(|shield| {
                !shield.scope.lasts_until_next_turn() || shield.controller != self.state.active
            });
            if let Some(rows) = &mut roles.creature_damage_redirections {
                rows.retain(|effect| effect.controller != self.state.active);
                if rows.is_empty() {
                    roles.creature_damage_redirections = None;
                }
            }
        }
        self.begin_turn_cast_rules(self.state.active);
        self.expire_next_turn_source_effects(self.state.active);
        self.expire_next_turn_stats(self.state.active);
        self.expire_next_turn_keywords(self.state.active);
        self.expire_next_turn_animations(self.state.active);
        self.expire_next_turn_self_grants(self.state.active);
        self.expire_next_turn_hand_size(self.state.active);
        let active = self.state.active.index();
        self.state.players[active].turns_started = self.state.players[active]
            .turns_started
            .saturating_add(1)
            .min(4);
        if let Some(rows) = &mut self.state.delayed_opponent_attack_until_next_turn {
            rows.retain(|item| item.controller != self.state.active);
            if rows.is_empty() {
                self.state.delayed_opponent_attack_until_next_turn = None;
            }
        }
        self.begin_player_control_turn();
        self.begin_delayed_sacrifice_turn();
        self.expire_temporary_copies(false);
        self.reset_copy_turn_uses();
        if let Some(data) = &mut self.state.linked_choices {
            data.card_names.retain(|link| {
                let o = &self.state.objects[link.source.card as usize];
                matches!(o.zone, Zone::Battlefield | Zone::PhasedOut)
                    && o.generation == link.source.generation
            });
            data.free_cast_uses.clear();
            data.free_cast_approvals.clear();
            data.exile_zero_uses = None;
            data.delayed_steps
                .retain(|row| row.expires_turn.is_none_or(|turn| turn == self.state.turn));
            for row in &mut data.delayed_steps {
                if row.wait_for_next_turn && row.active_player == Some(self.state.active) {
                    row.wait_for_next_turn = false;
                    row.expires_turn = Some(self.state.turn);
                }
            }
        }
        self.prune_modal_history();
        self.state.entered_this_turn = None;
        self.state.entered_creature_types = None;
        let completed_entries = self.state.creature_entry_history.take();
        let objects = &self.state.objects;
        let active_player = self.state.active;
        self.state
            .exile_permissions
            .retain(|permission| match permission.expiry {
                ExilePlayExpiry::StartOfNextTurn(player) => player != active_player,
                ExilePlayExpiry::SourceLoreTurns => permission.source.is_some_and(|source| {
                    objects.get(source.card as usize).is_some_and(|object| {
                        object.zone == Zone::Battlefield && object.generation == source.generation
                    })
                }),
                _ => true,
            });
        for permission in &mut self.state.exile_permissions {
            if permission.player == self.state.active {
                permission.expiry.reach_next_turn(self.state.turn);
            }
        }
        self.begin_exile_allowance_turn();
        self.begin_graveyard_cast_permission_turn();
        if let Some(bans) = &mut self.state.hand_play_bans {
            bans.retain(|&owner| owner != self.state.active);
            if bans.is_empty() {
                self.state.hand_play_bans = None;
            }
        }
        self.clear_crew_history();
        self.state.triggered_this_turn.clear();
        self.state.counted_resolutions = None;
        self.prune_incarnation_trigger_uses();
        self.state.creature_type_casts = None;
        self.state.ability_resolutions = None;
        self.state.activation_ordinals = None;
        self.state.used_free_hand_permissions = None;
        if let Some(top) = &mut self.state.library_top {
            top.cast_uses.clear();
        }
        self.state.permanent_damage_history = None;
        self.state.excess_damage_controllers = 0;
        let noncombat_damage_last_turn = self
            .state
            .turn_event_history
            .take()
            .map_or([false; 2], |history| {
                history.noncombat_damage_received.map(|amount| amount != 0)
            });
        // Only an actual turn boundary rotates this public history. Keep the
        // exact entrant when it was alone, even if it died or changed sides.
        if let Some(entries) = completed_entries {
            self.turn_event_history_mut().previous_creature_entries =
                PreviousCreatureEntries::summarize(&entries);
        }
        self.state.tap_history = None;
        self.state.counter_placement_history = None;
        self.state.first_counter_kind_events = None;
        self.state.cast_entry_counters = None;
        self.state.attacked_this_turn.clear();
        self.state.declared_attack_history = None;
        self.state.cards_exiled_this_turn = false;
        self.state.void_active_this_turn = false;
        self.state.creatures_died_this_turn = 0;
        self.state.nontoken_creatures_died_this_turn = 0;
        self.state.non_zombie_creature_died_this_turn = false;
        self.state.graveyard_entries = None;
        self.state.combat_graveyard_entries = None;
        self.state.mayhem_discards = None;
        self.state.battlefield_graveyard_entries = None;
        for (player, took_noncombat_damage) in self
            .state
            .players
            .iter_mut()
            .zip(noncombat_damage_last_turn)
        {
            player.turn_facts = TurnFactsView::default();
            player.nonland_permanents_entered_this_turn = 0;
            player.lands_entered_this_turn = 0;
            player.mount_or_vehicle_entries_this_turn = 0;
            player.spells_cast_this_turn = 0;
            player.dilemmas_faced_this_turn = 0;
            player.spell_mana_spent_this_turn = 0;
            player.token_creation_attempted_this_turn = false;
            player.instant_sorcery_cast_this_turn = 0;
            player.multicolored_cast_count = 0;
            player.creature_spells_cast_this_turn = 0;
            player.equip_activated_this_turn = false;
            player.cards_drawn_this_turn = 0;
            player.scried_or_surveilled_this_turn = false;
            player.surveilled_this_turn = false;
            player.committed_crime_this_turn = false;
            player.loyalty_ability_activated_this_turn = false;
            player.planeswalker_loyalty_activated_this_turn = false;
            player.noncombat_damage_last_turn = took_noncombat_damage;
            player.damage_received_this_turn = 0;
            player.noncombat_damage_dealt_by_color_this_turn = [0; 5];
            player.cards_discarded_this_turn = 0;
            player.permanents_sacrificed_this_turn = 0;
            player.cards_library_to_graveyard_this_turn = 0;
            player.descended_this_turn = 0;
            player.cards_left_graveyard_this_turn = 0;
            player.cards_entered_graveyard_this_turn = 0;
            player.food_sacrificed_this_turn = false;
            player.controlled_creature_died_this_turn = false;
            player.controlled_creatures_died_this_turn = 0;
            player.controlled_creature_departures_this_turn = 0;
            player.controlled_creatures_exiled_this_turn = 0;
            player.life_gain_events_this_turn = 0;
            player.life_gained_this_turn = 0;
            player.lost_life_last_turn = player.life_lost_this_turn != 0;
            player.life_lost_this_turn = 0;
            player.speed_triggered_this_turn = false;
            player.attacked_this_turn = false;
            player.greatest_declared_attack_power_this_turn = None;
        }
        self.state.land_played = false;
        self.state.continuous_land_plays_used = 0;
        self.state.attack_declared = false;
        self.state.attackers.clear();
        self.state.blocking.clear();
        self.state.blocks.clear();
        self.state.first_strikers.clear();
        if let Some(rows) = &mut self.state.borrowed_uses {
            rows.retain(|row| row.lifetime || row.turn == self.state.turn);
            if rows.is_empty() {
                self.state.borrowed_uses = None;
            }
        }
        for obj in self.state.objects.iter_mut() {
            obj.loyalty_usage = LoyaltyUsage::UNUSED;
            if obj.used_abilities != 0 {
                obj.used_abilities = obj.card.retain_lifetime_activation_uses(obj.used_abilities);
            }
            obj.damaged_this_turn = false;
            obj.damage_dealt_this_turn = DamageDealtThisTurn::None;
            obj.targeted_this_turn_by = 0;
            obj.exerted_this_turn = false;
            if obj.controller == self.state.active && obj.zone == Zone::Battlefield {
                obj.summoning_sick = false;
            }
        }
        if self.consume_untap_skip(self.state.active) {
            self.begin_step(Step::Upkeep);
            self.give_priority();
        } else {
            self.state.step = Step::Untap;
            self.phase_in_for_untap(self.state.active);
            self.update_day_night_at_untap(previous_active_casts);
        }
    }

    fn finish_untap_after_transforms(&mut self) {
        if !self.untap_active_player() {
            self.begin_step(Step::Upkeep);
            self.give_priority();
        }
    }

    fn advance_step(&mut self) {
        // Firebending's red remains through each combat step, including the
        // end-of-combat priority window, and expires when that combat ends.
        let keep_combat = matches!(
            self.state.step,
            Step::BeginCombat
                | Step::Attackers
                | Step::Blockers
                | Step::FirstStrikeDamage
                | Step::CombatDamage
        );
        self.clear_step_mana(keep_combat, self.state.step != Step::Cleanup);
        match self.state.step {
            Step::Upkeep => {
                if let Some(next) = self.step_after_inserted_upkeep() {
                    self.begin_step(next);
                } else if self.state.turn == 1 {
                    self.begin_step(Step::Main1);
                } else {
                    self.begin_step(Step::Draw);
                    self.draw_for_turn();
                }
                if self.state.outcome.is_none() {
                    self.give_priority();
                }
            }
            Step::Draw => {
                self.begin_step(Step::Main1);
                self.give_priority();
            }
            Step::Main1 => {
                let next = self.step_after_main();
                self.begin_step(next);
                self.give_priority();
            }
            Step::BeginCombat => {
                self.latch_planeswalker_attack_requirements();
                self.state.step = Step::Attackers;
                self.state.pending = Pending::Attackers;
            }
            Step::Attackers => {
                if !self.state.attack_declared {
                    self.begin_step(Step::EndCombat);
                    self.give_priority();
                } else {
                    self.state.step = Step::Blockers;
                    self.state.pending = Pending::Blockers;
                }
            }
            Step::Blockers => {
                let query = self.characteristic_query();
                self.state.first_strikers = self
                    .combatants()
                    .into_iter()
                    .filter(|&id| {
                        let keywords = query.keywords(id);
                        keywords.contains(Keywords::FIRST_STRIKE)
                            || keywords.contains(Keywords::DOUBLE_STRIKE)
                    })
                    .collect();
                self.state.step = if self.state.first_strikers.is_empty() {
                    Step::CombatDamage
                } else {
                    Step::FirstStrikeDamage
                };
                self.prepare_damage();
            }
            Step::FirstStrikeDamage => {
                self.state.step = Step::CombatDamage;
                self.prepare_damage();
            }
            Step::CombatDamage => {
                self.begin_step(Step::EndCombat);
                self.give_priority();
            }
            Step::EndCombat => {
                self.expire_combat_source_prevention();
                self.finish_declared_attack_combat();
                self.finish_declared_block_combat();
                self.end_player_control_combat();
                if let Some(rules) = &mut self.state.combat_rules {
                    rules.clear_combat_restrictions();
                    rules.creature_requirements.retain(|row| {
                        row.duration == crate::cards::CombatRequirementDuration::ThisTurn
                    });
                }
                self.state.attackers.clear();
                self.state.blocking.clear();
                self.state.attack_declared = false;
                self.state.blocks.clear();
                self.state.first_strikers.clear();
                let next = self.step_after_combat();
                self.begin_step(next);
                self.give_priority();
            }
            Step::Main2 => {
                let next = self.step_after_main();
                self.begin_step(next);
                self.give_priority();
            }
            Step::End | Step::Cleanup => {
                if self.state.step == Step::End && self.take_additional_end_step() {
                    self.begin_step(Step::End);
                    self.give_priority();
                    return;
                }
                self.state.step = Step::Cleanup;
                if self.above_hand_limit(self.state.active, 0) {
                    self.state.pending = Pending::Discard;
                } else {
                    self.finish_cleanup();
                }
            }
            Step::Pregame | Step::Untap => unreachable!(),
        }
    }

    fn finish_cleanup(&mut self) {
        self.expire_planeswalker_attack_requirements();
        let control_watch = self.freeze_control_watch();
        // CR 514.2: decide which abilities apply before damage removal and the
        // expiration of until-end-of-turn effects happen simultaneously.
        let retained_damage: Vec<_> = self
            .state
            .static_sources
            .iter()
            .copied()
            .filter(|&id| {
                self.state.objects[id as usize].damage > 0
                    && self.active_rule_fragment(id, |fragment| {
                        matches!(
                            fragment,
                            crate::cards::StaticAbilityFragment::RetainDamageDuringCleanup
                        )
                    })
            })
            .collect();
        if let Some(rules) = &mut self.state.combat_rules {
            rules.extra_blocks.clear();
            rules.must_be_blocked.clear();
            rules.all_blockers_required.clear();
            rules.creature_requirements.clear();
            rules.blocker_power_limits.clear();
            rules.blocker_power_ceilings.clear();
            rules.blocker_color_prohibitions.clear();
            rules.blocker_subtype_prohibitions.clear();
            rules.blocker_keyword_requirements.clear();
            rules.blocker_restrictions.clear();
            rules.controlled_creatures_unblockable = [false; 2];
            rules.clear_combat_restrictions();
            rules.clear_phase_schedule();
            rules.attack_without_defender.clear();
            rules.player_attack_prohibitions = [0; 2];
            rules.cannot_attack_this_turn = [false; 2];
            rules.require_attack_until_cleanup = [0; 2];
            rules.opposing_block_choices = [0; 2];
            rules.cannot_block_this_turn = [false; 2];
            rules.blocker_power_ceiling_by_controller_this_turn = [None; 2];
            rules.nonflying_cannot_block_this_turn = false;
            rules.nonflying_block_prohibited_by_controller = [false; 2];
            rules.blocker_colors_prohibited_this_turn = 0;
            rules.monocolored_cannot_block_this_turn = false;
            rules.greater_toughness_cannot_block_this_turn = false;
            rules.blocker_subtypes_prohibited_this_turn.clear();
            rules.blocker_keywords_prohibited_this_turn = None;
        }
        self.state.casting_prohibited = false;
        self.state.noncreature_casting_prohibited = false;
        self.state.spell_allowance_until_cleanup = [None; 2];
        if let Some(outside) = &mut self.state.outside_game {
            outside.plays_remaining = [0; 2];
        }
        self.state.damage_prevention_prohibited = false;
        self.expire_draw_exile_replacements();
        self.expire_source_prevention();
        if let Some(state) = &mut self.state.manifest {
            state.temporary_opposing_look = [false; 2];
        }
        self.expire_next_turn_callbacks();
        self.expire_phase_in_holds_at_cleanup();
        if let Some(roles) = &mut self.state.roles {
            roles.power_toughness_switches = None;
            roles.opponent_spell_targeting_colors_this_turn = [0; 2];
            roles.damage_life_floors.clear();
            roles.token_doublers.clear();
            roles.token_redirections.clear();
            roles.controlled_damage_doublers.clear();
            roles.noncombat_damage_increases.clear();
            roles.color_damage_increases = None;
            roles.player_or_battle_damage_increases.clear();
            roles.creature_counter_increases.clear();
            roles.permanent_counter_increases.clear();
            roles
                .player_damage_shields
                .retain(|shield| shield.expires_turn != Some(self.state.turn));
        }
        for player in &mut self.state.players {
            player.hexproof_until_end_turn = false;
            player.hexproof_colors_until_end_turn = 0;
            player.ignore_opposing_player_and_creature_hexproof = false;
            player.poison_counters_prohibited_until_cleanup = false;
            player.cannot_gain_life_until_cleanup = false;
            player.mountain_mana_bonus = 0;
            player.jace_loyalty_anytime = false;
            player.planeswalker_loyalty_prohibited = false;
            player.library_top_life_play = false;
            player.library_top_play = false;
            player.opposing_library_top_play = false;
            player.exile_opposing_creature_deaths = false;
        }
        // Until-end-of-turn effects expire before any cleanup-induced SBA death.
        self.expire_cleanup_source_effects();
        self.state.adapt_counter_overrides = None;
        self.expire_mana_color_retention();
        let expired_controls = self.expire_temporary_controls();
        if let Some(rows) = &mut self.state.self_granted_abilities {
            rows.retain(|row| row.expires_turn.is_none());
            if rows.is_empty() {
                self.state.self_granted_abilities = None;
            }
        }
        if let Some(grants) = &mut self.state.temporary_abilities {
            grants.retain(|grant| grant.permanent);
            if grants.is_empty() {
                self.state.temporary_abilities = None;
            }
        }
        self.expire_base_stats();
        let expired_animations = self.expire_animations();
        let expired_basic_land_types = self.expire_basic_land_types();
        let mut expired_text_changes = false;
        let expired_creature_types = self.expire_temporary_creature_types();
        self.expire_graveyard_cast_permissions();
        self.expire_paid_graveyard_permissions();
        self.expire_embalm();
        self.expire_cleanup_cast_grants();
        self.expire_linked_exile_plays();
        self.expire_exile_allowances();
        self.prune_uncounterable_spell_ids();
        self.expire_keyword_effects();
        if let Some(roles) = &mut self.state.roles {
            roles.toughness_combat_damage = [false; 2];
            roles.regeneration_shields.clear();
            roles.regeneration_prohibited_this_turn = None;
            roles.land_entry_tap_sources = None;
            roles.uncast_creature_entry_exile = None;
            roles.uncast_creature_token_entry_exile = None;
            roles.next_enchantment_creature_entry_counters = [0; 2];
            roles.creature_entry_counters_this_turn = [0; 2];
            roles.next_entry_copies = None;
            roles
                .creature_damage_shields
                .retain(|shield| shield.scope.lasts_until_next_turn());
            roles.nonhuman_source_damage_shields.clear();
            roles.prevention_damage_shields = None;
            if let Some(rows) = &mut roles.creature_damage_redirections {
                rows.retain(|effect| !effect.player_and_permanents_this_turn);
                if rows.is_empty() {
                    roles.creature_damage_redirections = None;
                }
            }
        }
        self.state.death_exile_replacements = None;
        for player in &mut self.state.players {
            player.extra_land_plays_remaining = 0;
            player.extra_land_plays_granted = 0;
        }
        let expired_vehicles = self.expire_vehicle_animation();
        self.state.saddle_history.clear();
        self.state
            .exile_permissions
            .retain(|p| !p.expiry.ends_in_cleanup(self.state.turn));
        // Damage removal and expiration of until-end-of-turn effects are simultaneous.
        for (index, obj) in self.state.objects.iter_mut().enumerate() {
            if !retained_damage.contains(&(index as CardId)) {
                obj.damage = 0;
            }
            obj.deathtouch_since_sba = false;
            obj.growth = Stats::default();
            expired_text_changes |= !obj.text_changes.is_empty();
            obj.gained_keywords = Keywords::NONE;
            obj.text_changes = Default::default();
        }
        let mut expired_legend_rule = false;
        for player in &mut self.state.players {
            expired_legend_rule |= std::mem::take(&mut player.legend_rule_ignored_this_turn);
        }
        let expired_copies = self.expire_temporary_copies(true);
        // All cleanup expirations and damage removal happen simultaneously.
        self.refresh_controllers_after(Some(control_watch));
        // Losing temporary growth can expose lethal negative counters. Apply
        // SBAs before advancing the turn; CR514.3 gives an extra priority cycle.
        if !self.state.pending_triggers.is_empty()
            || self.state_based_game_losses().into_iter().any(|lost| lost)
            || (expired_controls
                || expired_vehicles
                || expired_animations
                || expired_basic_land_types
                || expired_text_changes
                || expired_creature_types
                || expired_copies
                || expired_legend_rule
                || !retained_damage.is_empty())
                && self.sba_required()
            || self.state.objects.iter().enumerate().any(|(id, obj)| {
                obj.zone == Zone::Battlefield
                    && self.is_creature(id as CardId)
                    && self.stats(id as CardId).toughness <= 0
            })
        {
            self.give_priority();
            self.state_based_actions();
            return;
        }
        self.clear_step_mana(false, false);
        // A turn skipped by the scheduler has no cleanup boundary. Combat
        // damage through a repeated cleanup still belongs to the ending turn.
        self.state.players[self.state.active.index()].combat_damage_since_last_own_turn = false;
        if !self.extra_turns_replaced() || self.skip_pending_extra_turns() {
            self.finish_turn_transition();
        }
    }

    fn finish_turn_transition(&mut self) {
        let completed_turn_casts = self
            .state
            .players
            .each_ref()
            .map(|player| player.spells_cast_this_turn);
        let previous_active_casts = completed_turn_casts[self.state.active.index()];
        self.state.previous_turn_casts =
            turn_facts::PreviousTurnCasts::from_completed_turn(completed_turn_casts);
        self.advance_to_actual_turn();
        self.state.turn = self
            .state
            .turn
            .checked_add(1)
            .capacity("turn count exhausted");
        // Per-turn permissions persist through repeated cleanup priority, then reset
        // only when the turn actually advances (including an effect ending it).
        self.state.graveyard_type_uses = None;
        self.state.source_play_uses = None;
        self.begin_turn_after(Some(previous_active_casts));
    }

    fn damage_source(&self, object: CardId) -> DamageSource {
        self.characteristic_query().damage_source(object)
    }

    fn queue_hit(&mut self, source: DamageSource, target: Target, amount: i128, combat: bool) {
        if amount > 0 {
            self.state.hits.push(DamageEvent {
                preventable: true,
                source,
                target,
                amount,
                combat,
            });
        }
    }

    fn apply_damage_batch(&mut self, events: &[DamageEvent]) {
        self.apply_damage_batch_recording(events, None);
    }

    fn apply_damage_batch_recording(&mut self, events: &[DamageEvent], remembering: Option<u64>) {
        if self.damage_replacement_candidates_exist(events)
            || events.iter().any(|event| {
                event.amount > 0
                    && (event.source.keywords.contains(Keywords::WITHER)
                        && matches!(event.target, Target::Card(id) if self.is_creature(id))
                        || event.combat
                            && event.source.facts.toxic != 0
                            && matches!(event.target, Target::Player(_)))
            })
        {
            self.stage_damage_replacements(events, remembering);
        } else {
            self.commit_damage_batch(
                events,
                remembering,
                self.resolving_white_spell_causes_life_gain(),
            );
        }
    }

    fn damage_prevention_allowed(&self, event: &DamageEvent) -> bool {
        event.preventable && ability_evaluation::damage_prohibitions(self).allows_prevention(event)
    }

    /// Prevention supplied by an attachment remains an ability of that
    /// attachment, independent of the bearer’s own abilities.
    fn attached_damage_preventions(
        &self,
        event: &DamageEvent,
    ) -> impl Iterator<Item = CardId> + '_ {
        use crate::cards::StaticAbilityFragment;
        let recipient = match event.target {
            Target::Card(id) => Some(self.object_ref(id)),
            _ => None,
        };
        let dealer_kinds = event.source.facts.kinds;
        self.live_attachments_with(event.source.reference, move |fragment| match *fragment {
            StaticAbilityFragment::PreventDamageByAttached => true,
            StaticAbilityFragment::PreventDamageByAttachedUnlessKinds(mask) => {
                dealer_kinds & mask == 0
            }
            _ => false,
        })
        .chain(recipient.into_iter().flat_map(move |recipient| {
            self.live_attachments_with(recipient, |fragment| {
                matches!(fragment, StaticAbilityFragment::PreventDamageToAttached)
            })
        }))
    }

    fn damage_event_prevented(
        &self,
        event: &DamageEvent,
        rules: ability_evaluation::DamageProhibitions,
    ) -> bool {
        if !rules.allows_prevention(event) {
            return false;
        }
        if self.attached_damage_preventions(event).next().is_some() {
            return true;
        }
        if event.combat
            && (event.source.keywords.contains(Keywords::PREVENT_COMBAT_BY)
                || self
                    .live_attachments_with(event.source.reference, |f| {
                        matches!(
                            f,
                            crate::cards::StaticAbilityFragment::PreventAttachedCombatDamage
                        )
                    })
                    .next()
                    .is_some())
        {
            return true;
        }
        if let Target::Player(player) = event.target {
            return self.player_protected_from_everything(player)
                || ability_world::player_protected_from_source(
                    self,
                    player,
                    event.source.controller,
                    || event.source.facts.name,
                );
        }
        let Target::Card(id) = event.target else {
            return false;
        };
        let keywords = self.keywords(id);
        (event.combat && keywords.contains(Keywords::PREVENT_COMBAT_TO))
            || keywords.protects_from_controller(
                event.source.facts.colors,
                event.source.facts.kinds,
                self.state.objects[id as usize].controller != event.source.controller,
                || event.source.facts.odd_mana_value,
            )
            || ability_world::CharacteristicWorld::protection_exception(self, id)
                .is_some_and(|allowed| allowed != event.source.facts.source_mana_value)
            || ability_world::CharacteristicWorld::protections_from_source(
                self,
                id,
                || {
                    Some((
                        event.source.facts.colors,
                        event.source.facts.kinds,
                        event.source.controller,
                    ))
                },
                |subtype| event.source.facts.has_subtype(subtype),
            )
            .any()
    }

    /// Sample the final live prevention effects once, after any replacements
    /// or healing. Reuse the input when all hits survive unchanged.
    fn sample_damage_prevention(
        &self,
        events: &[DamageEvent],
        positive_only: bool,
    ) -> Option<Vec<DamageEvent>> {
        let sample = || {
            let rules = ability_evaluation::damage_prohibitions(self);
            let skip = |event: &DamageEvent| {
                positive_only && event.amount <= 0 || self.damage_event_prevented(event, rules)
            };
            let mut hits = legality_work::rows(events).iter();
            let first = hits.position(skip)?;
            let mut dealt = events[..first].to_vec();
            dealt.extend(hits.filter(|event| !skip(event)).copied());
            Some(dealt)
        };
        if events.len() > 1 {
            ability_evaluation::during_visit(self, sample)
        } else {
            sample()
        }
    }

    fn commit_damage_batch(
        &mut self,
        events: &[DamageEvent],
        remembering: Option<u64>,
        from_white_spell: bool,
    ) {
        let dealt = self.sample_damage_prevention(events, false);
        let events = dealt.as_deref().unwrap_or(events);
        let results = self.prepare_damage_results(events, from_white_spell);
        self.commit_unprevented_damage_batch(events, remembering, &results);
    }

    fn prepare_damage_results(
        &mut self,
        events: &[DamageEvent],
        from_white_spell: bool,
    ) -> DamageResults {
        // Lifelink is simultaneous with the other damage results. Freeze
        // per-source gains after prevention, and settle their replacement
        // choices before exposing any of the damage results.
        let mut gains = legality_work::Rows::<LifeTriggerView>::default();
        let mut indices = std::collections::BTreeMap::<DamageSource, usize>::new();
        for event in legality_work::rows(events) {
            if event.amount <= 0 || !event.source.keywords.contains(Keywords::LIFELINK) {
                continue;
            }
            if let Some(&index) = indices.get(&event.source) {
                gains[index].amount = gains[index]
                    .amount
                    .checked_add(event.amount)
                    .capacity("life gain representation exhausted");
            } else {
                indices.insert(event.source, gains.len());
                gains.push(LifeTriggerView {
                    player: event.source.controller,
                    amount: event.amount,
                });
            }
        }
        let mut pending = legality_work::table(None, gains.len());
        for player in [self.state.active, self.state.active.other()] {
            for (&event, slot) in gains.iter().zip(&mut pending) {
                if event.player == player {
                    *slot = Some(self.plan_damage_lifelink(event));
                }
            }
        }
        self.refresh_excess_threshold(events);
        self.source_damage_triggers(events);
        self.opposing_damage_to_you_or_permanent_triggers(events);
        self.source_combat_damage_recipient_triggers(events);
        self.attached_combat_damage_recipient_triggers(events);
        self.controlled_spell_target_damage_triggers(events);
        self.controlled_spell_damage_triggers(events);
        self.controlled_spell_or_planeswalker_damage_triggers(events);
        self.creature_toughness_damage_triggers(events);
        self.controlled_creature_damage_to_player_or_planeswalker_triggers(events);
        let excess = || self.excess_damage_results(events);
        let (excess_recipients, excess_damage_controllers) = if events.len() > 1 {
            ability_evaluation::during_visit(self, excess)
        } else {
            excess()
        };
        DamageResults {
            gains: pending
                .into_iter()
                .map(|result| result.or_rollback("settled damage lifelink"))
                .collect(),
            from_white_spell,
            excess_recipients: excess_recipients.into(),
            excess_damage_controllers,
        }
    }

    /// Prevention and pre-damage thresholds are already fixed, including when
    /// wither counter replacements suspend the damage event.
    fn commit_unprevented_damage_batch(
        &mut self,
        events: &[DamageEvent],
        remembering: Option<u64>,
        results: &DamageResults,
    ) {
        let mut losses = [0i128; 2];
        for event in events {
            if let Target::Player(player) = event.target
                && event.amount > 0
            {
                losses[player.index()] = losses[player.index()]
                    .checked_add(event.amount)
                    .capacity("damage life-loss batch exhausted");
            }
        }
        let mut plans = [
            life_loss::LossPlan::default(),
            life_loss::LossPlan::default(),
        ];
        let mut life_amounts: Vec<_> = results.gains.iter().map(|gain| gain.result).collect();
        for player in [self.state.active, self.state.active.other()] {
            let mut total_gain = 0i128;
            let mut converted = Vec::new();
            let mut applied = Vec::new();
            for (gain, amount) in results.gains.iter().zip(&mut life_amounts) {
                if gain.event.player != player {
                    continue;
                }
                match amount {
                    life_gain::LifeGainAmount::Gain(amount) => {
                        total_gain = total_gain
                            .checked_add(*amount)
                            .capacity("simultaneous life gains exhausted");
                    }
                    life_gain::LifeGainAmount::Lose(amount) => {
                        converted.push(amount);
                        applied.extend_from_slice(&gain.applied);
                    }
                }
            }
            plans[player.index()] = self.plan_damage_life_loss(
                player,
                losses[player.index()],
                total_gain,
                &mut converted,
                &mut applied,
            );
        }
        let capture_damage = self
            .state
            .cast_rollback
            .as_ref()
            .is_some_and(|r| r.capture.is_some());
        let mut loyalty_removed = std::collections::BTreeMap::<ObjectRef, u64>::new();
        let mut remembered_hits = None;
        for event in events {
            if event.amount <= 0 {
                continue;
            }
            let permanent = match event.target {
                Target::Card(id) => Some(self.permanent_damage_result(id, event)),
                _ => None,
            };
            if let Some(id) = remembering {
                let missing_colors = match event.target {
                    Target::Card(card) => {
                        !ability_world::CharacteristicWorld::colors(self, card) & 0x1f
                    }
                    _ => 0,
                };
                let matches_record = self
                    .state
                    .active_resolution()
                    .facts
                    .as_ref()
                    .and_then(|facts| facts.damage.as_ref())
                    .is_none_or(|receipt| match receipt.record {
                        crate::cards::DamageRecord::Creatures => {
                            permanent.is_some_and(|hit| hit.was_creature)
                        }
                        crate::cards::DamageRecord::ColorlessCreatures => {
                            missing_colors == 0x1f && permanent.is_some_and(|hit| hit.was_creature)
                        }
                        crate::cards::DamageRecord::PermanentSubtype(subtype) => {
                            matches!(event.target, Target::Card(card) if self.has_subtype(card, subtype))
                        }
                        _ => true,
                    });
                let resolution = self
                    .state
                    .resolving
                    .as_mut()
                    .or_rollback("remembered damage must have its resolution");
                assert_eq!(
                    resolution.item.id, id,
                    "damage belongs to a different resolution"
                );
                let receipt = resolution
                    .facts
                    .as_mut()
                    .and_then(|facts| facts.damage.as_mut())
                    .or_rollback("remembered damage result");
                receipt.missing_colors |= missing_colors;
                receipt.amount = receipt
                    .amount
                    .checked_add(event.amount as u128)
                    .capacity("remembered damage quantity exhausted");
                match event.target {
                    Target::Player(p) => receipt.players |= 1 << p.index(),
                    Target::Card(id) => {
                        if matches_record
                            && let Some(permanents) = &mut receipt.permanents
                            && let Some(permanent) = permanent
                            && self.state.objects[id as usize].zone == Zone::Battlefield
                        {
                            let seen = remembered_hits.get_or_insert_with(|| {
                                #[cfg(feature = "test-support")]
                                target_allocations::record_damage_membership_rows(
                                    0,
                                    permanents.len(),
                                );
                                linear::IdSet::objects(permanents)
                            });
                            #[cfg(feature = "test-support")]
                            target_allocations::record_damage_membership_rows(0, 1);
                            if seen.insert(linear::identity(Some(permanent.recipient))) {
                                permanents.push(permanent.recipient);
                            }
                        }
                    }
                    _ => {}
                }
            }
            if capture_damage {
                self.record_mana_damage_step(cast_rollback_mana::ManaDamageStep::Deal {
                    event: *event,
                    permanent,
                });
            }
            self.apply_settled_damage(event, permanent);
            if let Some(hit) = permanent
                && hit.loyalty_removed != 0
            {
                let amount = loyalty_removed.entry(hit.recipient).or_default();
                *amount = amount
                    .checked_add(hit.loyalty_removed)
                    .capacity("damage loyalty removed exhausted");
            }
        }
        if capture_damage && (losses != [0; 2] || !results.gains.is_empty()) {
            self.record_mana_damage_step(cast_rollback_mana::ManaDamageStep::LifeTotals {
                losses: plans.clone(),
                lifelink_events: results.gains.len(),
                order: [Player::P0, Player::P1],
            });
        }
        self.commit_and_observe_loss_plans_caused_by(
            &plans,
            [Player::P0, Player::P1],
            results.from_white_spell,
        );
        for (gain, amount) in results.gains.iter().zip(life_amounts) {
            let plan = match amount {
                life_gain::LifeGainAmount::Gain(amount) => life_gain::LifeGainPlan::Gain(amount),
                life_gain::LifeGainAmount::Lose(amount) => {
                    life_gain::LifeGainPlan::Converted(life_loss::LossPlan {
                        lost: amount,
                        ..life_loss::LossPlan::default()
                    })
                }
            };
            // The receipt must match commit order, even though replacement
            // decisions for the gain events were made in APNAP order.
            self.record_cast_mana_life_gain(gain.event.player, gain.event.amount, &plan);
            self.commit_life_gain_plan_caused_by(
                gain.event.player,
                &plan,
                results.from_white_spell,
            );
        }
        self.record_combat_and_excess_damage(events);
        // Cohort guards see the actual life lost to this completed damage batch.
        self.controlled_combat_damage_cohort_triggers(events);
        self.queue_initiative_combat_damage(events);
        self.state.excess_damage_controllers |= results.excess_damage_controllers;
        if capture_damage && results.excess_damage_controllers != 0 {
            self.record_mana_damage_step(cast_rollback_mana::ManaDamageStep::ExcessControllers(
                results.excess_damage_controllers,
            ));
        }
        self.excess_damage_triggers(&results.excess_recipients);
        for (object, amount) in loyalty_removed {
            self.self_loyalty_counters_removed(object, amount);
        }
        self.creature_damage_events(events);
        self.creature_received_damage_triggers(events);
        self.per_source_damage_received_triggers(events);
        self.player_damage_triggers(events);
        self.delayed_target_damage(events);
        // Trigger events are recorded before SBAs, after the whole damage batch.
    }

    fn permanent_damage_result(&self, id: CardId, event: &DamageEvent) -> PermanentDamageResult {
        let kinds = self.current_kinds(id);
        let was_creature = kinds & 1 != 0;
        let defense_removed = if kinds & crate::cards::BATTLE_KIND != 0 {
            event
                .amount
                .unsigned_abs()
                .min(u128::from(self.counter_count(id, CounterKind::Defense))) as u64
        } else {
            0
        };
        PermanentDamageResult {
            recipient: self.object_ref(id),
            was_creature,
            mark_damage: was_creature && !event.source.keywords.contains(Keywords::WITHER),
            deathtouch: was_creature && event.source.keywords.contains(Keywords::DEATHTOUCH),
            loyalty_removed: if kinds & 64 != 0 {
                self.loyalty_removed_by_damage(id, event.amount)
            } else {
                0
            },
            defense_removed,
        }
    }

    fn apply_settled_damage(
        &mut self,
        event: &DamageEvent,
        permanent: Option<PermanentDamageResult>,
    ) {
        self.register_damage_death_exile(event);
        let dealt_combat_damage_to_creature =
            event.combat && permanent.as_ref().is_some_and(|hit| hit.was_creature);
        match (event.target, permanent) {
            (Target::Player(player), None) => {
                let player = &mut self.state.players[player.index()];
                player.damage_received_this_turn = player
                    .damage_received_this_turn
                    .checked_add(event.amount.unsigned_abs())
                    .capacity("player damage total exhausted");
                if event.combat {
                    player.combat_damage_since_last_own_turn = true;
                }
            }
            (Target::Card(id), Some(hit)) => {
                let object = &mut self.state.objects[id as usize];
                object.counters.loyalty -= hit.loyalty_removed;
                if hit.mark_damage {
                    object.damage = object
                        .damage
                        .checked_add(event.amount)
                        .capacity("damage representation exhausted");
                }
                object.damaged_this_turn = true;
                object.deathtouch_since_sba |= hit.deathtouch;
                if hit.defense_removed != 0 {
                    self.pay_counters(id, &Counters::of(CounterKind::Defense, hit.defense_removed));
                }
                self.record_permanent_damage(
                    PermanentDamageHistoryView::from_hit(hit, event),
                    hit.was_creature,
                    !event.combat,
                );
            }
            _ => unreachable!("damage recipient and result disagree"),
        }
        self.record_damage_this_turn(event);
        self.record_noncombat_damage_dealt(event);
        // An ability can retain a departed source's last-known reference;
        // do not transfer this history to its new zone incarnation.
        if let Some(source) = self
            .state
            .objects
            .get_mut(event.source.reference.card as usize)
            && source.generation == event.source.reference.generation
        {
            source.record_dealt_damage_this_turn(dealt_combat_damage_to_creature);
            source.incarnation_history.record_damage(event.combat);
        }
    }

    fn combatants(&self) -> Vec<CardId> {
        self.state
            .attackers
            .iter()
            .map(|attacker| attacker.card)
            .chain(self.state.blocking.iter().copied())
            .filter(|&id| self.on_battlefield(id))
            .collect()
    }

    #[cfg(feature = "test-support")]
    fn lethal_assignment(&self, source: DamageSource, blocker: CardId) -> i128 {
        self.lethal_damage_to_creature(blocker, source.keywords.contains(Keywords::DEATHTOUCH))
    }

    /// Shared by trample, excess damage and state-based destruction.
    fn lethal_damage_limit(&self, recipient: CardId, stats: Stats) -> i128 {
        let controller = self.state.objects[recipient as usize].controller;
        if stats.power != stats.toughness
            && self.state.static_sources.iter().copied().any(|id| {
                self.state.objects[id as usize].controller == controller
                    && self.active_rule_fragment(id, |fragment| {
                        matches!(
                            fragment,
                            crate::cards::StaticAbilityFragment::ControlledCreaturesLethalByPower
                        )
                    })
            })
        {
            // CR 120.8, 704.5g. Zero damage marks nothing, even at nonpositive
            // power. Count the first point before subtracting existing marks.
            stats.power.max(1)
        } else {
            stats.toughness
        }
    }

    fn lethal_damage_to_creature(&self, recipient: CardId, deathtouch: bool) -> i128 {
        self.lethal_damage_to_creature_with_stats(recipient, deathtouch, self.stats(recipient))
    }

    fn lethal_damage_to_creature_with_stats(
        &self,
        recipient: CardId,
        deathtouch: bool,
        stats: Stats,
    ) -> i128 {
        let obj = &self.state.objects[recipient as usize];
        let remaining = self
            .lethal_damage_limit(recipient, stats)
            .max(0)
            .checked_sub(obj.damage)
            .capacity("damage assignment representation exhausted")
            .max(0);
        if deathtouch {
            remaining.min(1)
        } else {
            remaining
        }
    }

    /// The protector belongs to the Battle incarnation, not its controller.
    pub(super) fn battle_protector(&self, object: ObjectRef) -> Option<Player> {
        self.state
            .battle_protectors
            .as_ref()?
            .iter()
            .find(|(reference, _)| *reference == object)
            .map(|(_, player)| *player)
    }
    pub(super) fn clear_battle_protector(&mut self, object: ObjectRef) {
        if let Some(rows) = &mut self.state.battle_protectors {
            rows.retain(|(prior, _)| *prior != object);
            if rows.is_empty() {
                self.state.battle_protectors = None;
            }
        }
    }
    pub(super) fn set_battle_protector(&mut self, object: ObjectRef, player: Player) {
        if self
            .battle_protector(object)
            .is_some_and(|old| old != player)
        {
            self.remove_from_combat(object.card, object);
        }
        let rows = self.state.battle_protectors.get_or_insert_default();
        rows.retain(|(reference, _)| *reference != object);
        rows.push((object, player));
    }
    pub(super) fn battle_can_be_attacked_by(&self, object: ObjectRef, attacker: Player) -> bool {
        self.on_battlefield(object.card)
            && self.object_ref(object.card) == object
            && self.current_kinds(object.card) & crate::cards::BATTLE_KIND != 0
            && self.battle_protector(object) == Some(attacker.other())
    }

    /// A permanent can be attacked while simultaneously a planeswalker and battle.
    pub(super) fn is_battle_defender(&self, defender: Option<CombatDefender>) -> bool {
        let Some(CombatDefender::Battle(object) | CombatDefender::Planeswalker(object)) = defender
        else {
            return false;
        };
        self.on_battlefield(object.card)
            && self.object_ref(object.card) == object
            && self.current_kinds(object.card) & crate::cards::BATTLE_KIND != 0
    }

    pub(super) fn defending_player_for_attack(&self, defender: Option<CombatDefender>) -> Player {
        match defender {
            Some(CombatDefender::Player(player)) => player,
            Some(CombatDefender::Planeswalker(object)) => {
                self.state.objects[object.card as usize].controller
            }
            Some(CombatDefender::Battle(object)) => self
                .battle_protector(object)
                .unwrap_or(self.state.active.other()),
            None => self.state.active.other(),
        }
    }

    fn combat_defender_target(&self, defender: Option<CombatDefender>) -> Option<Target> {
        match defender? {
            CombatDefender::Player(player) => Some(Target::Player(player)),
            CombatDefender::Battle(reference) | CombatDefender::Planeswalker(reference) => self
                .state
                .objects
                .get(reference.card as usize)
                .filter(|o| {
                    o.zone == Zone::Battlefield
                        && o.generation == reference.generation
                        && self.current_kinds(reference.card) & (64 | crate::cards::BATTLE_KIND)
                            != 0
                })
                .map(|_| Target::Card(reference.card)),
        }
    }

    /// Assignment rule only. Actual characteristic power and noncombat damage are unchanged.
    pub(super) fn combat_assignment_amount(&self, id: CardId, keywords: Keywords) -> i128 {
        let stats = self.stats(id);
        if keywords.contains(Keywords::COMBAT_DAMAGE_BY_TOUGHNESS)
            || self.state.static_sources.iter().copied().any(|source| {
                let provider = &self.state.objects[source as usize];
                if provider.controller == self.state.objects[id as usize].controller
                    && self.active_rule_fragment(source, |fragment| match *fragment {
                        crate::cards::StaticAbilityFragment::ControlledCombatDamageByToughness => true,
                        crate::cards::StaticAbilityFragment::ControlledCombatDamageByToughnessWithKeyword(required) => {
                            keywords.contains(required)
                        }
                        _ => false,
                    })
                    && self.is_creature(id)
                {
                    return true;
                }
                provider.attached_to == Some(self.object_ref(id))
                    && !self.is_creature(source)
                    && self.active_rule_fragment(source, |fragment| matches!(*fragment,
                        crate::cards::StaticAbilityFragment::AttachmentCombatToughnessWithKeyword(required)
                            if keywords.contains(required)))
            })
        {
            return stats.toughness.max(0);
        }
        if (self.attachment_uses_greater_toughness(id) || self.state.roles.as_ref().is_some_and(|r| {
            r.toughness_combat_damage[self.state.objects[id as usize].controller.index()]
        }) || self.state.static_sources.iter().copied().any(|source| {
            self.on_battlefield(source)
                && self.state.objects[source as usize].controller == self.state.objects[id as usize].controller
                && self.is_creature(id)
                && self.active_rule_fragment(source, |fragment| {
                    matches!(fragment, crate::cards::StaticAbilityFragment::ControlledCombatDamageByGreaterToughness)
                })
        })) && stats.toughness > stats.power
        {
            stats.toughness.max(0)
        } else if stats.power < 0
            && self.state.objects[id as usize].card.static_fragments().any(|fragment| matches!(fragment,
                    crate::cards::StaticAbilityFragment::SourceNegativePowerCombatDamage))
            && self.continuous_fragment_available(id, |fragment| matches!(fragment,
                crate::cards::StaticAbilityFragment::SourceNegativePowerCombatDamage))
        {
            stats.power.checked_neg().capacity("combat damage assignment magnitude exhausted")
        } else {
            stats.power.max(0)
        }
    }
    fn prepare_damage(&mut self) {
        self.state.hits.clear();
        self.state.damage_choices.clear();
        let attackers = self.state.attackers.clone();
        let mut blockers_by_attacker = linear::IdMap::<Vec<CardId>>::default();
        for &(blocker, attacker) in &self.state.blocks {
            if self.on_battlefield(blocker) && self.on_battlefield(attacker) {
                blockers_by_attacker
                    .entry(u128::from(attacker))
                    .push(blocker);
            }
        }
        let mut attackers_by_blocker = linear::IdMap::<Vec<CardId>>::default();
        for attacker in &attackers {
            if let Some(blockers) = blockers_by_attacker.get(u128::from(attacker.card)) {
                for &blocker in blockers {
                    attackers_by_blocker
                        .entry(u128::from(blocker))
                        .push(attacker.card);
                }
            }
        }
        let mut lethal = linear::IdMap::default();
        let mut attacked_walkers = linear::IdSet::default();
        for attacker in &attackers {
            if let Some(CombatDefender::Planeswalker(reference)) = attacker.defender {
                attacked_walkers.insert(reference.card);
            }
        }
        // Restrictions on assignment apply in both damage steps, independently
        // of first strike, damage prevention and newly granted abilities.
        let first = linear::IdSet::cards(&self.state.first_strikers);
        let excluded = self
            .state
            .combat_rules
            .as_ref()
            .map_or_else(linear::IdSet::default, |rules| {
                linear::IdSet::objects(&rules.no_combat_damage_assignment)
            });
        let assigns = |game: &Game, id: CardId| {
            !excluded.contains(linear::identity(Some(game.object_ref(id))))
                && if game.state.step == Step::FirstStrikeDamage {
                    first.contains(id)
                } else {
                    !first.contains(id) || game.keywords(id).contains(Keywords::DOUBLE_STRIKE)
                }
        };
        // Choices are consumed from the end. The turn player must finish
        // assigning before the other player makes any allocations (CR 510.1).
        for &blocker in self.state.blocking.iter().rev() {
            let Some(opponents) = attackers_by_blocker.get(u128::from(blocker)) else {
                continue;
            };
            if opponents.len() < 2 || !assigns(self, blocker) {
                continue;
            }
            let source = self.damage_source(blocker);
            let amount = self.combat_assignment_amount(blocker, source.keywords);
            if amount > 0 {
                self.state.damage_choices.push(DamageChoice {
                    source,
                    defender: None,
                    recipients: self.combat_damage_recipients(opponents, &mut lethal),
                    next_recipient: 0,
                    remaining: amount,
                    reserved: 0,
                    trample: false,
                    tracks_other_damage: false,
                    prior_blockers_lethal: true,
                    as_unblocked_available: false,
                });
            }
        }
        for attacker in attackers {
            if !self.on_battlefield(attacker.card) {
                continue;
            }
            let blockers = blockers_by_attacker
                .get(u128::from(attacker.card))
                .map_or(&[][..], Vec::as_slice);
            for &blocker in blockers {
                if attackers_by_blocker
                    .get(u128::from(blocker))
                    .is_some_and(|opponents| opponents.len() == 1)
                    && assigns(self, blocker)
                {
                    let source = self.damage_source(blocker);
                    let amount = self.combat_assignment_amount(blocker, source.keywords);
                    self.queue_hit(source, Target::Card(attacker.card), amount, true);
                }
            }
            if !assigns(self, attacker.card) {
                continue;
            }
            let source = self.damage_source(attacker.card);
            let power = self.combat_assignment_amount(attacker.card, source.keywords);
            let defender = self.combat_defender_target(attacker.defender);
            let trample = source.keywords.contains(Keywords::TRAMPLE) && defender.is_some();
            if !attacker.blocked || (trample && blockers.is_empty()) {
                if let Some(target) = defender {
                    self.queue_hit(source, target, power, true);
                }
            } else if power > 0 {
                let as_unblocked_available = (defender.is_some() || !blockers.is_empty())
                    && self.may_assign_combat_damage_as_unblocked(attacker.card);
                let shared_blocker = blockers.iter().any(|&blocker| {
                    attackers_by_blocker
                        .get(u128::from(blocker))
                        .is_some_and(|attackers| attackers.len() > 1)
                });
                if shared_blocker && !trample && !as_unblocked_available && blockers.len() == 1 {
                    // This hit is compulsory and counts toward the other attacker's trample.
                    self.queue_hit(source, Target::Card(blockers[0]), power, true);
                } else if as_unblocked_available || !blockers.is_empty() {
                    self.state.damage_choices.push(DamageChoice {
                        source,
                        defender: attacker.defender,
                        recipients: self.combat_damage_recipients(blockers, &mut lethal),
                        next_recipient: 0,
                        remaining: power,
                        reserved: 0,
                        trample,
                        tracks_other_damage: shared_blocker
                            || blockers
                                .iter()
                                .any(|&blocker| attacked_walkers.contains(u128::from(blocker))),
                        prior_blockers_lethal: true,
                        as_unblocked_available,
                    });
                }
            }
        }
        self.advance_damage_choices();
    }

    fn advance_damage_choices(&mut self) {
        let mut index = None;
        while let Some(current) = self.state.damage_choices.len().checked_sub(1) {
            let choice = &mut self.state.damage_choices[current];
            if choice.as_unblocked_available && choice.reserved == 0 {
                self.state.pending = Pending::Damage;
                return;
            }
            choice.as_unblocked_available = false;
            // The only way to assign when every blocker has left is an optional
            // as-unblocked choice, or trample (already handled during preparation).
            if choice.next_recipient == choice.recipients.len() {
                self.state.damage_choices.pop_last();
                continue;
            }
            let range = self
                .combat_damage_range_with_index(&mut index)
                .or_rollback("damage assignment range");
            if range.minimum != range.maximum {
                self.state.pending = Pending::Damage;
                return;
            }
            let Target::Card(recipient) = range.target else {
                unreachable!()
            };
            self.commit_combat_damage_assignment(recipient, range.minimum);
        }
        self.deal_combat_damage();
    }

    fn deal_combat_damage(&mut self) {
        let hits = std::mem::take(&mut self.state.hits);
        self.give_priority();
        self.apply_damage_batch(&hits);
        self.advance_replacements(false);
    }

    // One pending decision supplies exactly one family of object choices.
    // Keep their emitted order. Multiple counter kinds on one object form
    // consecutive actions, but the object appears only once in its view.
    fn listed_objects(rows: &[Action]) -> Vec<ObjectRef> {
        let mut objects: Vec<_> = rows
            .iter()
            .filter_map(|row| match *row {
                Action::ChooseAdditionalCost { object }
                | Action::ChooseCreatureCounterCost { object, .. }
                | Action::ChooseEvidence { object }
                | Action::ChooseForage { object }
                | Action::ChooseBeholdCost { object }
                | Action::ChooseHandCard {
                    object: Some(object),
                }
                | Action::KeepPermanentType { object }
                | Action::ChooseEquipmentAttachment {
                    equipment: Some(object),
                } => Some(object),
                _ => None,
            })
            .collect();
        objects.dedup();
        objects
    }

    /// Player-facing information only. Unrevealed opponent hands and RNG state
    /// are absent. Explicit library looks/searches and partial declarations are
    /// projected only to their actor; known revealed hand incarnations are public.
    /// Use this for evidence capture or protocol replies which must fail
    /// atomically if a derived value cannot be represented.
    pub fn try_observe(&self, viewer: Player) -> Result<Observation, Error> {
        transaction::attempt(|| self.observe(viewer))
    }

    pub fn observe(&self, viewer: Player) -> Observation {
        let s = &self.state;
        let owns_choice = self
            .semantic_actor()
            .is_some_and(|p| self.shares_information(viewer, p));
        let makes_decision = self.actor() == Some(viewer);
        let choice_player = self.choice_information_player(viewer);
        // Concession ends the decision even if the resolving spell retains its search.
        let search_player = match s.pending {
            Pending::EffectSearch { player } => Some(player),
            _ => None,
        };
        // Keep observation indexes separate from the menu. The amount of work
        // available to a candidate must not depend on the viewer's knowledge.
        // Borrow once. The index excludes library and outside rows only.
        // Visibility, hand knowledge and ordered library lookups remain live.
        let rows = &*s.objects;
        let hand_counts = [rows.hand_count(Player::P0), rows.hand_count(Player::P1)];
        let mut exerted_this_turn = Vec::new();
        let mut show_turn_facts = self.turn_facts_public();
        let (query, visible, planeswalker_loyalty_blocked) =
            ability_evaluation::during_visit(self, || {
                let query = self.characteristic_query().with_stat_provider_index();
                let known_hand =
                    (!s.known_hand.is_empty()).then(|| linear::IdSet::objects(&s.known_hand));
                let viewers = self.information_mask(viewer);
                let objects = rows
                    .projected()
                    .filter(|(i, o)| {
                        if !show_turn_facts && o.zone == Zone::Battlefield {
                            show_turn_facts = self.observes_turn_facts(*i as CardId, o.card);
                        }
                        let reference = ObjectRef {
                            card: *i as CardId,
                            generation: o.generation,
                        };
                        if o.zone == Zone::Hand {
                            let owner = o.owner.index();
                            if viewers & (1 << owner) == 0
                                && known_hand.as_ref().is_none_or(|known| {
                                    !known.contains(linear::identity(Some(reference)))
                                })
                            {
                                return false;
                            }
                        }
                        self.can_view_hideaway(viewer, reference)
                    })
                    .map(|(i, row)| {
                        let mut object = query.observed_object_view(i as CardId);
                        if row.exerted_this_turn
                            && matches!(row.zone, Zone::Battlefield | Zone::PhasedOut)
                        {
                            exerted_this_turn.push(object.reference);
                        }
                        if let Some(top) = object.copy_recipe.and_then(|recipe| recipe.merged_top) {
                            // Expose the visible face. The copy recipe retains the
                            // original ability provider for clients inspecting actions.
                            object.card = top;
                        }
                        if object.phased_out {
                            object.zone = Zone::Battlefield;
                        }
                        object
                    })
                    .collect();
                let visible = (
                    objects,
                    self.borrowed_ability_views(),
                    self.graveyard_borrowed_ability_views(),
                    self.inherited_ability_views(viewer),
                );
                (
                    query,
                    visible,
                    ability_evaluation::planeswalker_loyalty_blocked(self),
                )
            });
        let (objects, borrowed_abilities, graveyard_borrowed_abilities, inherited_abilities) =
            visible;
        let attack_payment = s
            .combat_payment
            .as_ref()
            .is_some_and(|p| matches!(p.declaration, CombatDeclaration::Attack(_)));
        let block_payment = s
            .combat_payment
            .as_ref()
            .is_some_and(|p| matches!(p.declaration, CombatDeclaration::Block(_)));
        let payment_view = |p: &combat_restrictions::CombatPayment| AttackPaymentView {
            player: p.player,
            generic: p.generic,
            return_enchantments: p.return_enchantments,
        };
        let mut actions = Vec::new();
        let manual_actions = makes_decision && self.collect_actions(&mut actions);
        // Reuse the admitted prefix for prices, labels and object choices.
        // An opponent can see public choices, and a controlled player can
        // see private details, without receiving actions or the manual flag.
        let mut shared_rows = Vec::new();
        let detail_rows = if makes_decision {
            &actions
        } else {
            if matches!(
                s.pending,
                Pending::EquipmentAttachment { .. } | Pending::LinkedChoice { .. }
            ) || self.hand_choice_visible(viewer)
                || owns_choice
                    && matches!(
                        s.pending,
                        Pending::SpellCost { .. }
                            | Pending::ActivationCost { .. }
                            | Pending::Modes { .. }
                            | Pending::EffectMana { .. }
                            | Pending::AdditionalCost { .. }
                            | Pending::Evidence { .. }
                            | Pending::BeholdCost { .. }
                            | Pending::ForageMethod { .. }
                            | Pending::LegendarySplitSearch { .. }
                            | Pending::Forage { .. }
                    )
            {
                self.collect_actions(&mut shared_rows);
            }
            &shared_rows
        };
        let zone_history = self.zone_change_turn_history();
        Observation {
            special_mana_payments: special_mana_payments(&actions),
            outside_choice: self.outside_choice_view(viewer),
            legendary_split_search: self.legendary_split_view(viewer, detail_rows),
            outside_entry_replacement: self.outside_entry_replacement_view(viewer),
            owned_outside: self.owned_outside_view(viewer),
            known_outside: self.known_outside_view(),
            companions: self.companion_view(),
            sideboard_counts: self.sideboard_counts_view(),
            keyword_choice: match &s.pending {
                Pending::KeywordChoice {
                    player,
                    recipients,
                    choices,
                } => Some(KeywordChoiceView {
                    player: *player,
                    recipients: recipients.to_vec(),
                    choices: choices.to_vec(),
                }),
                _ => None,
            },
            target_counter_removal: match self.visible_target_counter_removal(owns_choice) {
                Some(TargetCounterRemoval::Permanent(choice)) => Some(choice.clone()),
                _ => None,
            },
            target_player_counter_removal: match self.visible_target_counter_removal(owns_choice) {
                Some(TargetCounterRemoval::Player(choice)) => Some(*choice),
                _ => None,
            },
            distributed_counter_removal: match self.visible_target_counter_removal(owns_choice) {
                Some(TargetCounterRemoval::Distributed(choice)) => Some(choice.view()),
                _ => None,
            },
            face_down_permanents: self.face_down_views(viewer),
            face_down_spells: self.face_down_spell_views(viewer),
            manifest_choice: self.manifest_choice_view(viewer),
            creature_type_choice: self.creature_type_tokens_view(),
            secret_creature_types: self.secret_creature_types_view(viewer),
            enlist_choice: owns_choice.then(|| self.enlist_choice_view()).flatten(),
            attack_exert_choice: owns_choice
                .then(|| self.attack_exert_choice_view())
                .flatten(),
            defiler_offer: owns_choice.then(|| self.defiler_offer_view()).flatten(),
            attack_payment: s
                .combat_payment
                .as_deref()
                .filter(|_| attack_payment)
                .map(payment_view),
            block_payment: s
                .combat_payment
                .as_deref()
                .filter(|_| block_payment)
                .map(payment_view),
            player_control: self.player_control_view(),
            library_cast_look: self.library_cast_look_view(viewer),
            zone_search: self.zone_search_view(viewer),
            hand_library_search: self.hand_library_search_view(viewer),
            turn_facts: show_turn_facts.then(|| std::array::from_fn(|i| s.players[i].turn_facts)),
            paradigms: self.paradigm_views(),
            resolved_spell_names: self.resolved_spell_name_views(),
            preparations: s
                .preparations
                .as_ref()
                .map_or_else(Vec::new, |rows| rows.to_vec()),
            library_piles: self.library_piles_view(viewer),
            battlefield_piles: self.battlefield_piles_view(),
            sacrifice_piles: self.sacrifice_piles_view(),
            mana_rollback: self.mana_rollback_view(viewer),
            cast_costs: self
                .state
                .announcing
                .as_ref()
                .filter(|a| self.shares_information(viewer, a.item.controller))
                .and_then(|a| a.cast_costs.as_deref())
                .cloned(),
            conspire_declarations: self
                .state
                .announcing
                .as_ref()
                .filter(|a| self.shares_information(viewer, a.item.controller))
                .and_then(|a| a.conspire.as_deref())
                .map(|rows| rows.to_vec())
                .unwrap_or_default(),
            casualty_declarations: self
                .state
                .announcing
                .as_ref()
                .filter(|a| self.shares_information(viewer, a.item.controller))
                .and_then(|a| a.casualty.as_deref())
                .map_or_else(Vec::new, |v| v.to_vec()),
            keep_types: self.keep_types_view(detail_rows),
            hand_choice: self.hand_choice_view(viewer, detail_rows),
            mana_value_guess: self.mana_value_guess_view(viewer),
            hand_deployment: self.public_hand_deployment_view(),
            dream_exiles: s
                .zone_rules
                .as_ref()
                .map_or_else(Vec::new, |s| s.dream_exiles.to_vec()),
            plot_on_resolution: s
                .zone_rules
                .as_ref()
                .map_or_else(Vec::new, |rules| rules.plot_spells.to_vec()),
            exile_zero_uses: self.exile_zero_uses(),
            linked_free_cast_uses: s
                .linked_choices
                .as_ref()
                .map_or_else(Vec::new, |s| s.free_cast_uses.to_vec()),
            linked_free_cast_approvals: s
                .linked_choices
                .as_ref()
                .map_or_else(Vec::new, |s| s.free_cast_approvals.to_vec()),
            face_down_exile_counters: self.face_down_exile_counters(viewer),
            face_down_exile_links: self.face_down_exile_links(),
            entry_emblems: s
                .linked_choices
                .as_ref()
                .map_or_else(Vec::new, |c| c.entry_emblems.to_vec()),
            linked_card_names: s
                .linked_choices
                .as_ref()
                .map_or_else(Vec::new, |c| c.card_names.to_vec()),
            ability_exile_links: s.linked_choices.as_ref().map_or_else(Vec::new, |state| {
                state
                    .ability_exile_links
                    .iter()
                    .copied()
                    .filter(|row| self.can_view_hideaway(viewer, row.exile.exiled))
                    .collect()
            }),
            linked_exile: s.linked_choices.as_ref().map_or_else(Vec::new, |c| {
                c.links
                    .iter()
                    .copied()
                    .chain(c.craft_links.iter().copied())
                    .chain(c.evidence_links.iter().map(|link| link.view))
                    .chain(
                        c.null_cast_links
                            .iter()
                            .filter(|link| s.objects[link.exiled.card as usize].zone == Zone::Exile)
                            .map(|link| LinkedExileView {
                                exiled_turn: link.exiled_turn,
                                source: link.source,
                                exiled: link.exiled,
                                ability_origin: link.ability_origin,
                                acquired_link_cohort: None,
                            }),
                    )
                    .filter(|link| self.can_view_hideaway(viewer, link.exiled))
                    .collect()
            }),
            chosen_creature_links: s
                .roles
                .as_ref()
                .map_or_else(Vec::new, |roles| roles.chosen_creature_links.to_vec()),
            casting_prohibited: self.casting_prohibited_for(viewer),
            noncreature_casting_prohibited: self.noncreature_casting_prohibited_for(viewer),
            prohibited_opponent_cast_values: s
                .roles
                .as_ref()
                .and_then(|roles| roles.prohibited_opponent_cast_values.as_deref())
                .map(|v| Box::new(v.each_ref().map(|rows| rows.to_vec()))),
            prohibited_opponent_cast_names: s
                .roles
                .as_ref()
                .and_then(|roles| roles.prohibited_opponent_cast_names.as_ref())
                .map_or_else(Vec::new, |names| names.to_vec()),
            owner_cast_prohibitions: s
                .roles
                .as_ref()
                .and_then(|roles| roles.owner_cast_prohibitions.as_ref())
                .map_or_else(Vec::new, |rows| rows.to_vec()),
            opposing_noncreature_tax_until_next_turn: s
                .roles
                .as_ref()
                .map(|roles| roles.opposing_noncreature_tax_until_next_turn)
                .filter(|tax| *tax != [0; 2]),
            prohibit_opponent_nonhand_casts: s.roles.as_ref().and_then(|roles| {
                roles
                    .prohibit_opponent_nonhand_casts
                    .iter()
                    .any(|&active| active)
                    .then_some(roles.prohibit_opponent_nonhand_casts)
            }),
            damage_prevention_prohibited: ability_evaluation::damage_prohibitions(self).all,
            life_gain_prohibited: s.players.iter().all(|p| p.cannot_gain_life_until_cleanup),
            replacement_choice: self.replacement_choice(viewer),
            mana_production_replacement: self.mana_production_replacement_view(),
            zone_replacement_choice: self.zone_choice_view(viewer),
            game_loss_replacement: self.game_loss_choice_view(viewer),
            life_loss_replacement_choice: self.life_loss_choice_view(viewer),
            life_gain_replacement_choice: self.life_gain_choice_view(viewer),
            meld_ordering_choice: self.meld_ordering_view(viewer),
            merge_ordering_choice: self.merge_ordering_view(viewer),
            merge_departure_orders: s
                .roles
                .as_ref()
                .map_or_else(Vec::new, |roles| roles.merge_departure_orders.to_vec()),
            melded_permanents: self.melded_views(),
            merged_permanents: self.merged_views(viewer),
            mutation_placement: match &self.state.pending {
                Pending::MutationPlacement { choice } => Some(**choice),
                _ => None,
            },
            meld_departure_orders: s
                .roles
                .as_ref()
                .map_or_else(Vec::new, |roles| roles.meld_departure_orders.to_vec()),
            zone_reveals: self.zone_reveals(),
            revealed_library_life: self.revealed_library_life_view(),
            revealed_library_batch: s
                .resolving
                .as_ref()
                .and_then(|r| {
                    r.exiled_type_replacements
                        .as_ref()
                        .filter(|sequence| !sequence.revealed.is_empty())
                        .map(|sequence| sequence.revealed.as_slice())
                        .or_else(|| r.selection.as_ref()?.earlier_public_reveal())
                        .or_else(|| {
                            r.facts
                                .as_ref()?
                                .revealed_library_batch
                                .as_ref()
                                .map(library_top::RevealedLibraryRemainder::cards)
                        })
                })
                .into_iter()
                .flatten()
                .filter(|reference| {
                    self.object_ref(reference.card) == **reference
                        && s.objects[reference.card as usize].zone == Zone::Library
                })
                .map(|reference| query.object_view(reference.card))
                .collect(),
            created_token_choice: self.created_token_choice(),
            copied_saga_lore: self.copied_saga_lore_choice(),
            mana_lots: self.mana_lot_views(),
            inert_mana_copy_sources: self.inert_mana_copy_source_views(),
            mana_lot_spend: owns_choice.then(|| self.mana_lot_spend_range()).flatten(),
            mana_payment: owns_choice.then(|| self.mana_payment_domain()).flatten(),
            endure_choice: if owns_choice {
                match s.pending {
                    Pending::Endure {
                        source,
                        amount,
                        token,
                        uses_sampled_size,
                        ..
                    } => Some(EndureChoiceView {
                        source,
                        amount,
                        token,
                        token_size: uses_sampled_size.then_some(amount),
                    }),
                    _ => None,
                }
            } else {
                None
            },
            improvise_choice: if owns_choice {
                self.improvise_choice()
            } else {
                None
            },
            delve_choice: if owns_choice {
                self.delve_choice()
            } else {
                None
            },
            waterbend_choice: if owns_choice {
                self.waterbend_choice()
            } else {
                None
            },
            creature_tap_payment: if owns_choice {
                self.creature_tap_payment()
            } else {
                None
            },
            convoke_choice: if owns_choice {
                self.convoke_choice()
            } else {
                None
            },
            immediate_blink_return: self.state.resolving.as_ref().and_then(|r| {
                match r.exile_continuation.as_deref()? {
                    return_links::ExileContinuation::Blink(blink) => Some(blink.rows.to_vec()),
                    return_links::ExileContinuation::Copy { .. } => None,
                }
            }),
            earthbend_returns: self.earthbend_views(),
            delayed_returns: self
                .state
                .delayed_returns
                .as_ref()
                .map_or_else(Vec::new, |rows| {
                    rows.iter().map(|r| r.view.clone()).collect()
                }),
            delayed_upkeep_tokens: self
                .state
                .delayed_upkeep_tokens
                .as_deref()
                .map(|rows| rows.to_vec()),
            delayed_steps: s
                .linked_choices
                .as_ref()
                .filter(|state| !state.delayed_steps.is_empty())
                .map(|state| state.delayed_steps.to_vec()),
            delayed_main_mana: self
                .state
                .delayed_main_mana
                .as_deref()
                .map(|rows| rows.to_vec())
                .unwrap_or_default(),
            declared_attack_history: self
                .state
                .declared_attack_history
                .as_ref()
                .and_then(|history| history.combat_view()),
            declared_block_pairs_this_turn: self.declared_block_pairs_this_turn().to_vec(),
            zombie_block_opponents_this_turn: s
                .turn_event_history
                .as_ref()
                .into_iter()
                .flat_map(|history| history.zombie_block_opponents.iter().copied())
                .filter(|object| {
                    self.object_ref(object.card) == *object
                        && matches!(
                            s.objects[object.card as usize].zone,
                            Zone::Battlefield | Zone::PhasedOut
                        )
                })
                .collect(),
            previous_creature_entries: self.previous_creature_entries(),
            creature_entry_history: self
                .state
                .creature_entry_history
                .as_ref()
                .map(|rows| rows.to_vec()),
            delayed_target_events: self.state.delayed_target_events.as_deref().map(|rows| {
                rows.iter()
                    .map(|row| row.observation_copy(self, viewer))
                    .collect()
            }),
            delayed_attack_this_turn: self
                .state
                .delayed_attack_this_turn
                .as_deref()
                .map(|rows| rows.to_vec())
                .unwrap_or_default(),
            delayed_opponent_attack_until_next_turn: self
                .state
                .delayed_opponent_attack_until_next_turn
                .as_deref()
                .map(|rows| rows.to_vec())
                .unwrap_or_default(),
            delayed_artifact_copies: self
                .state
                .delayed_artifact_copies
                .as_deref()
                .map(|rows| rows.to_vec())
                .unwrap_or_default(),
            delayed_sacrifices: self
                .state
                .delayed_sacrifices
                .as_ref()
                .map_or_else(Vec::new, |b| b.iter().map(|d| d.view.clone()).collect()),
            mobilize_choice: if owns_choice {
                self.mobilize_choice()
            } else {
                None
            },
            saddle_choice: if owns_choice {
                self.saddle_choice()
            } else {
                None
            },
            behold_cost: self.behold_cost_view(viewer, detail_rows),
            teamwork_choice: if owns_choice {
                self.teamwork_choice()
            } else {
                None
            },
            source_counter_choice: if owns_choice {
                self.source_counter_choice()
            } else {
                None
            },
            player_counter_choice: if owns_choice {
                self.player_counter_choice()
            } else {
                None
            },
            x_choice: if owns_choice { self.x_choice() } else { None },
            solved_cases: s
                .solved_cases
                .as_ref()
                .map_or_else(Vec::new, |v| v.to_vec()),
            suspected: s.suspected.as_ref().map_or_else(Vec::new, |v| v.to_vec()),
            temporary_controls: s
                .temporary_controls
                .as_ref()
                .map_or_else(Vec::new, |v| v.to_vec()),
            self_granted_abilities: self.self_granted_ability_views(),
            granted_exhaust_uses: s.granted_exhaust_uses.as_ref().map(|rows| rows.to_vec()),
            temporary_abilities: s
                .temporary_abilities
                .as_ref()
                .map_or_else(Vec::new, |grants| grants.to_vec()),
            adapt_counter_overrides: s
                .adapt_counter_overrides
                .as_ref()
                .map_or_else(Vec::new, |objects| objects.to_vec()),
            death_exile_replacements: s
                .death_exile_replacements
                .as_ref()
                .map_or_else(Vec::new, |rules| rules.to_vec()),
            exile_opposing_creature_deaths: {
                let flags = [Player::P0, Player::P1]
                    .map(|p| s.players[p.index()].exile_opposing_creature_deaths);
                flags.contains(&true).then_some(flags)
            },
            animations: s
                .roles
                .as_ref()
                .map_or_else(Vec::new, |r| r.animations.to_vec()),
            power_toughness_switches: s
                .roles
                .as_ref()
                .and_then(|roles| roles.power_toughness_switches.as_ref())
                .into_iter()
                .flat_map(|switches| switches.iter().flatten().copied())
                .filter(|object| self.object_ref(object.card) == *object)
                .collect(),
            cast_entry_counters: s
                .cast_entry_counters
                .as_ref()
                .map_or_else(Vec::new, |rows| rows.iter().copied().collect()),
            counter_placement_history: s
                .counter_placement_history
                .as_ref()
                .map_or_else(Vec::new, |rows| rows.iter().copied().collect()),
            creature_damage_history: s.permanent_damage_history.as_ref().map_or_else(
                Vec::new,
                |rows| {
                    rows.iter()
                        .filter(|row| row.was_creature)
                        .map(|row| CreatureDamageHistoryView {
                            source: row.view.source,
                            recipient: row.view.recipient,
                        })
                        .collect()
                },
            ),
            player_damage_history: self.damage_to_players_this_turn().to_vec(),
            players_combat_damaged_by_three_pirates: {
                let recipients = [Player::P0, Player::P1]
                    .map(|player| self.combat_damage_from_three_pirates(player));
                recipients.contains(&true).then_some(recipients)
            },
            permanent_damage_history: s
                .permanent_damage_history
                .as_ref()
                .map_or_else(Vec::new, |rows| rows.iter().map(|row| row.view).collect()),
            schema: OBSERVATION_SCHEMA,
            toughness_combat_damage: s.roles.as_ref().and_then(|r| {
                r.toughness_combat_damage
                    .iter()
                    .any(|x| *x)
                    .then_some(r.toughness_combat_damage)
            }),
            uncast_creature_entry_exile: s
                .roles
                .as_ref()
                .and_then(|r| r.uncast_creature_entry_exile),
            uncast_creature_token_entry_exile: s
                .roles
                .as_ref()
                .and_then(|r| r.uncast_creature_token_entry_exile),
            additional_combats: s.combat_rules.as_ref().map_or(0, |r| {
                r.after_combat
                    .iter()
                    .filter(|phase| phase.first_step == Step::BeginCombat)
                    .map(|phase| {
                        u64::try_from(phase.remaining).capacity("additional combat count exhausted")
                    })
                    .try_fold(
                        r.after_main.map_or(0, |schedule| schedule.remaining),
                        u64::checked_add,
                    )
                    .capacity("additional combat count exhausted")
            }),
            after_combat_phases: s.combat_rules.as_ref().and_then(|rules| {
                rules
                    .after_combat
                    .iter()
                    .any(|phase| {
                        phase.first_step == Step::Upkeep || phase.land_creature_attackers_only
                    })
                    .then(|| rules.after_combat.iter().rev().copied().collect())
            }),
            land_creature_attackers_only: s
                .combat_rules
                .as_ref()
                .is_some_and(|rules| rules.land_creature_attackers_only),
            inserted_phases: s.combat_rules.as_ref().and_then(|r| {
                (!r.inserted_phases.is_empty())
                    .then(|| r.inserted_phases.iter().rev().copied().collect())
            }),
            additional_end_steps: s.combat_rules.as_ref().and_then(|rules| {
                (s.step == Step::End && rules.end_steps != AdditionalEndStepsView::default())
                    .then_some(rules.end_steps)
            }),
            turn_callbacks: s
                .combat_rules
                .as_ref()
                .and_then(|r| (!r.turn_callbacks.is_empty()).then(|| r.turn_callbacks.to_vec())),
            attack_without_defender: s.combat_rules.as_ref().and_then(|r| {
                (!r.attack_without_defender.is_empty()).then(|| r.attack_without_defender.to_vec())
            }),
            after_main_combats: s.combat_rules.as_ref().and_then(|r| r.after_main),
            delayed_begin_combat: s.combat_rules.as_ref().and_then(|r| {
                r.begin_combat_this_turn
                    .as_deref()
                    .map(|rows| rows.to_vec())
            }),
            scheduled_combat_triggers: s.combat_rules.as_ref().and_then(|r| {
                r.scheduled_combat_triggers
                    .as_deref()
                    .map(|rows| rows.to_vec())
            }),
            turn_schedule: s.turn_schedule.as_deref().cloned(),
            day_night: s.day_night,
            dungeons: self.dungeons_view(),
            dungeon_choice: owns_choice.then(|| self.dungeon_choice_view()).flatten(),
            must_attack_this_combat: s.combat_rules.as_ref().map_or_else(Vec::new, |rules| {
                rules
                    .must_attack_this_combat
                    .iter()
                    .copied()
                    .filter(|r| self.on_battlefield(r.card) && self.object_ref(r.card) == *r)
                    .collect()
            }),
            cannot_attack_this_combat: s.combat_rules.as_ref().map_or_else(Vec::new, |rules| {
                rules
                    .cannot_attack_this_combat
                    .iter()
                    .copied()
                    .filter(|r| self.on_battlefield(r.card) && self.object_ref(r.card) == *r)
                    .collect()
            }),
            no_combat_damage_assignment: s.combat_rules.as_ref().map_or_else(Vec::new, |rules| {
                rules
                    .no_combat_damage_assignment
                    .iter()
                    .copied()
                    .filter(|r| self.on_battlefield(r.card) && self.object_ref(r.card) == *r)
                    .collect()
            }),
            cannot_block_this_combat: s.combat_rules.as_ref().map_or_else(Vec::new, |rules| {
                rules
                    .cannot_block_this_combat
                    .iter()
                    .copied()
                    .filter(|r| self.on_battlefield(r.card) && self.object_ref(r.card) == *r)
                    .collect()
            }),
            must_attack_next_combat: s.combat_rules.as_ref().map_or_else(Vec::new, |rules| {
                rules
                    .must_attack_next_combat
                    .iter()
                    .copied()
                    .filter(|r| {
                        self.object_ref(r.card) == *r
                            && matches!(
                                s.objects[r.card as usize].zone,
                                Zone::Battlefield | Zone::PhasedOut
                            )
                    })
                    .collect()
            }),
            planeswalker_attack_requirements: s.combat_rules.as_ref().map_or_else(
                Vec::new,
                |rules| {
                    rules
                        .planeswalker_attack_requirements
                        .iter()
                        .copied()
                        .filter(|&row| self.attack_requirement_pair_exists(row))
                        .collect()
                },
            ),
            require_all_attack_until_next_turn: s.combat_rules.as_ref().and_then(|rules| {
                (rules.require_all_attack_until_next_turn != [0; 2])
                    .then_some(rules.require_all_attack_until_next_turn)
            }),
            require_opposing_attack_until_next_turn: s.combat_rules.as_ref().and_then(|rules| {
                (rules.require_opposing_attack_until_next_turn != [0; 2])
                    .then_some(rules.require_opposing_attack_until_next_turn)
            }),
            opposing_block_choices: s.combat_rules.as_ref().and_then(|rules| {
                (rules.opposing_block_choices != [0; 2]).then_some(rules.opposing_block_choices)
            }),
            require_attack_until_cleanup: s.combat_rules.as_ref().and_then(|rules| {
                (rules.require_attack_until_cleanup != [0; 2])
                    .then_some(rules.require_attack_until_cleanup)
            }),
            attack_taxes_until_next_turn: s.combat_rules.as_ref().and_then(|rules| {
                (rules.attack_taxes_until_next_turn != [0; 2])
                    .then_some(rules.attack_taxes_until_next_turn)
            }),
            cannot_block_this_turn: s.combat_rules.as_ref().and_then(|rules| {
                (rules.cannot_block_this_turn != [false; 2]).then_some(rules.cannot_block_this_turn)
            }),
            blocker_power_ceiling_by_controller_this_turn: s.combat_rules.as_ref().and_then(
                |rules| {
                    let ceilings = rules.blocker_power_ceiling_by_controller_this_turn;
                    (ceilings != [None; 2]).then_some(ceilings)
                },
            ),
            blocker_colors_prohibited_this_turn: s
                .combat_rules
                .as_ref()
                .map(|r| r.blocker_colors_prohibited_this_turn)
                .filter(|&c| c != 0),
            greater_toughness_cannot_block_this_turn: s
                .combat_rules
                .as_ref()
                .is_some_and(|r| r.greater_toughness_cannot_block_this_turn),
            monocolored_cannot_block_this_turn: s
                .combat_rules
                .as_ref()
                .is_some_and(|r| r.monocolored_cannot_block_this_turn),
            blocker_subtypes_prohibited_this_turn: s
                .combat_rules
                .as_ref()
                .map_or_else(Vec::new, |r| {
                    r.blocker_subtypes_prohibited_this_turn.to_vec()
                }),
            nonflying_cannot_block_this_turn: s
                .combat_rules
                .as_ref()
                .is_some_and(|rules| rules.nonflying_cannot_block_this_turn),
            nonflying_block_prohibited_by_controller: s
                .combat_rules
                .as_ref()
                .map(|rules| rules.nonflying_block_prohibited_by_controller)
                .filter(|&seats| seats != [false; 2]),
            blocker_keywords_prohibited_this_turn: s
                .combat_rules
                .as_ref()
                .and_then(|rules| rules.blocker_keywords_prohibited_this_turn),
            extra_blocks: s.combat_rules.as_ref().map_or_else(Vec::new, |r| {
                r.extra_blocks
                    .iter()
                    .copied()
                    .filter(|(object, _)| self.object_ref(object.card) == *object)
                    .collect()
            }),
            must_be_blocked: s
                .combat_rules
                .as_ref()
                .map_or_else(Vec::new, |r| r.must_be_blocked.to_vec()),
            all_blockers_required: s
                .combat_rules
                .as_ref()
                .map_or_else(Vec::new, |r| r.all_blockers_required.to_vec()),
            blocker_power_limits: s.combat_rules.as_ref().map_or_else(Vec::new, |rules| {
                rules
                    .blocker_power_limits
                    .iter()
                    .copied()
                    .filter(|limit| {
                        self.on_battlefield(limit.attacker.card)
                            && self.object_ref(limit.attacker.card) == limit.attacker
                    })
                    .collect()
            }),
            blocker_power_ceilings: s.combat_rules.as_ref().map_or_else(Vec::new, |rules| {
                rules
                    .blocker_power_ceilings
                    .iter()
                    .copied()
                    .filter(|(attacker, _)| {
                        self.on_battlefield(attacker.card)
                            && self.object_ref(attacker.card) == *attacker
                    })
                    .collect()
            }),
            blocker_color_prohibitions: s.combat_rules.as_ref().map_or_else(Vec::new, |rules| {
                rules
                    .blocker_color_prohibitions
                    .iter()
                    .copied()
                    .filter(|row| {
                        self.on_battlefield(row.attacker.card)
                            && self.object_ref(row.attacker.card) == row.attacker
                    })
                    .collect()
            }),
            blocker_restrictions: s.combat_rules.as_ref().map_or_else(Vec::new, |rules| {
                rules
                    .blocker_restrictions
                    .iter()
                    .flatten()
                    .filter(|row| {
                        self.on_battlefield(row.attacker.card)
                            && self.object_ref(row.attacker.card) == row.attacker
                    })
                    .cloned()
                    .collect()
            }),
            controlled_creatures_unblockable: s.combat_rules.as_ref().and_then(|rules| {
                (rules.controlled_creatures_unblockable != [false; 2])
                    .then_some(rules.controlled_creatures_unblockable)
            }),
            blocker_keyword_requirements: s.combat_rules.as_ref().map_or_else(Vec::new, |rules| {
                rules
                    .blocker_keyword_requirements
                    .iter()
                    .flatten()
                    .copied()
                    .filter(|row| {
                        self.on_battlefield(row.attacker.card)
                            && self.object_ref(row.attacker.card) == row.attacker
                    })
                    .collect()
            }),
            blocker_subtype_prohibitions: s.combat_rules.as_ref().map_or_else(Vec::new, |rules| {
                rules
                    .blocker_subtype_prohibitions
                    .iter()
                    .copied()
                    .filter(|row| {
                        self.on_battlefield(row.attacker.card)
                            && self.object_ref(row.attacker.card) == row.attacker
                    })
                    .collect()
            }),
            sneak_entries: s
                .combat_rules
                .as_ref()
                .and_then(|rules| rules.sneak_entries.as_ref())
                .map_or_else(Vec::new, |rows| rows.iter().copied().collect()),
            combat_damaged_players: s
                .combat_rules
                .as_ref()
                .map_or_else(Vec::new, |r| r.damaged_players.to_vec()),
            player_combat_damage_this_turn: self.player_combat_damage_this_turn().copied(),
            creatures_attacked_this_turn: s.attacked_this_turn.len(),
            cards_exiled_this_turn: s.cards_exiled_this_turn,
            void_active_this_turn: s.void_active_this_turn,
            creatures_died_this_turn: s.creatures_died_this_turn,
            nontoken_creatures_died_this_turn: s.nontoken_creatures_died_this_turn,
            names_shared_by_dead_creatures: zone_history.death_names.shared().to_vec(),
            non_zombie_creature_died_this_turn: s.non_zombie_creature_died_this_turn,
            mayhem_discards_this_turn: s
                .mayhem_discards
                .as_ref()
                .map_or_else(Vec::new, |rows| rows.to_vec()),
            graveyard_entries_this_turn: s
                .graveyard_entries
                .as_ref()
                .map_or_else(Vec::new, |r| r.to_vec()),
            catalogue: crate::cards::generated::catalogue().version,
            viewer,
            revision: self.revision,
            actor: self.actor(),
            active: s.active,
            turn: s.turn,
            step: s.step,
            untap_choice: match &s.pending {
                Pending::UntapStepChoice(choice) if owns_choice => choice.remaining.last().copied(),
                _ => None,
            },
            decision: match s.pending {
                Pending::UntapStepChoice(_) => "untap_step_choice",
                Pending::UntapStepSelection(_) => "untap_step_selection",
                Pending::MiracleReveal { .. } if self.draw_replacement_view().is_some() => {
                    "draw_replacement"
                }
                Pending::MiracleReveal { .. } if self.draw_look_pending() => "library_selection",
                Pending::MiracleReveal { .. } if self.first_draw_reveal_pending() => {
                    "first_draw_reveal"
                }
                Pending::MiracleReveal { .. } => "miracle_reveal",
                Pending::ResolutionCasts { .. } => "resolution_casts",
                Pending::ManaLotSpend { .. } => "mana_lot_spend",
                Pending::ZoneReplacement { .. } => "zone_replacement",
                Pending::GameLossReplacement { .. } => "game_loss_replacement",
                Pending::LifeLossReplacement { .. } => "life_loss_replacement",
                Pending::LifeGainReplacement { .. } => "life_gain_replacement",
                Pending::SpendTurnSkip { .. } => "spend_turn_skip",
                Pending::ManaExpiryReplacement { .. } => "mana_expiry_replacement",
                Pending::ManaProductionReplacement { .. } => "mana_production_replacement",
                Pending::MeldOrdering { .. } => "meld_ordering",
                Pending::MergeOrdering { .. } => "merge_ordering",
                Pending::MutationPlacement { .. } => "mutation_placement",
                Pending::Replacement { .. } => "replacement",
                Pending::CreatedToken { .. } => "created_token",
                Pending::CopiedSagaLore { .. } => "copied_saga_lore",
                Pending::ResolutionMana { .. } => "resolution_mana",
                Pending::AttackPayment { .. } => "attack_payment",
                Pending::Enlist { .. } => "enlist",
                Pending::AttackExert { .. } => "attack_exert",
                Pending::BlockPayment { .. } => "block_payment",
                Pending::ResolutionLife { .. } => "resolution_life",
                Pending::RevealedLibraryLifeChoice { .. } => "revealed_library_life_choice",
                Pending::ConniveOrder { .. } => "connive_order",
                Pending::OpeningHand { .. } => "opening_hand",
                Pending::OptionalSearch(_) => "optional_search",
                Pending::CompanionChoice { .. } => "companion",
                Pending::CompanionPayment { .. } => "companion_payment",
                Pending::Mulligan(_) => "mulligan",
                Pending::Bottom { .. } => "bottom",
                Pending::Priority => "priority",
                Pending::PlotX { .. } => "plot_x",
                Pending::PlotPayment { .. }
                    if self.plot_payment().is_some_and(|request| request.foretell) =>
                {
                    "foretell_payment"
                }
                Pending::PlotPayment { .. }
                    if self
                        .plot_payment()
                        .is_some_and(|request| request.suspend_time.is_some()) =>
                {
                    "suspend_payment"
                }
                Pending::PlotPayment { .. } => "plot_payment",
                Pending::FaceUpPayment { .. } => "face_up_payment",
                Pending::RoomUnlockPayment { .. } => "room_unlock_payment",
                Pending::RoomChoice { .. } => "room_choice",
                Pending::Role { .. } => "role_rule",
                Pending::Legend { .. } => "legend_rule",
                Pending::Retarget { .. } => "retarget",
                Pending::SpellCopyOrder { .. } => "spell_copy_order",
                Pending::TargetAmount { .. } => "target_amount",
                Pending::Targets { .. } => "targets",
                Pending::Offspring { .. } => "offspring",
                Pending::Casualty { .. } => "casualty",
                Pending::Conspire { .. } => "conspire",
                Pending::BeholdType { .. } => "behold_type",
                Pending::ConspirePayment { .. } => "conspire_payment",
                Pending::ManaRollback { .. } => "mana_rollback",
                Pending::CastCosts { .. } => "cast_costs",
                Pending::CasualtyPayment { .. } => "casualty_payment",
                Pending::Bargain { .. } => "bargain",
                Pending::CastBehold { .. } => "cast_behold",
                Pending::BeholdCost { .. } => "behold_cost",
                Pending::Kicker { .. } => "kicker",
                Pending::Defiler { .. } => "defiler",
                Pending::WaterbendCost { .. } => "waterbend_cost",
                Pending::LibraryCastPermission { .. } => "library_cast_permission",
                Pending::Gift { .. } => "gift",
                Pending::Endure { .. } => "endure",
                Pending::Dungeon { .. } => "dungeon",
                Pending::DungeonRoom { .. } => "dungeon_room",
                Pending::Harmonize { .. } => "harmonize",
                Pending::Convoke { .. } => "convoke",
                Pending::Improvise { .. } => "improvise",
                Pending::Delve { .. } => "delve",
                Pending::Waterbend { .. } => "waterbend",
                Pending::CreatureTapPayment { .. } => "creature_tap_payment",
                Pending::Mobilize { .. } => "mobilize",
                Pending::BlightIntent { .. } => "blight_intent",
                Pending::BlightPayment { .. } => "blight_payment",
                Pending::SneakReturnCost { .. } => "sneak_return_cost",
                Pending::WebSlingingReturnCost { .. } => "web_slinging_return_cost",
                Pending::BeamMeUpReturnCost { .. } => "beam_me_up_return_cost",
                Pending::TeamworkIntent { .. } => "teamwork_intent",
                Pending::TeamworkPayment { .. } => "teamwork_payment",
                Pending::Saddle { .. } => "saddle",
                Pending::Crew { .. } => "crew",
                Pending::Explore { .. } => "explore",
                Pending::Manifest { .. } => "manifest",
                Pending::ResolutionX { .. } => "resolution_x",
                Pending::SourceCounterAmount { .. } => "source_counter_amount",
                Pending::PlayerCounterAmount { .. } => "player_counter_amount",
                Pending::TargetCounterRemoval { .. } => "target_counter_removal",
                Pending::EntryBatchCopy { .. } => "entry_batch_copy",
                Pending::X { .. } => "x",
                Pending::EvidenceIntent { .. } => "evidence_intent",
                Pending::Evidence { .. } => "evidence",
                Pending::SpellCost { .. } => "spell_cost",
                Pending::ActivationCost { .. } => "activation_cost",
                Pending::Modes { .. } => "spell_mode",
                Pending::AdditionalCost { .. } => "additional_cost",
                Pending::PayCosts { .. } => "pay_costs",
                Pending::OrderTriggers { .. } => "order_triggers",
                Pending::EffectOptional { .. } => "optional_effect",
                Pending::TargetLibrary { .. } => "target_library",
                Pending::ManaValueParity { .. } => "mana_value_parity",
                Pending::LinkedExile { .. } => "linked_exile",
                Pending::DamageSource { .. } => "damage_source",
                Pending::ForageMethod { .. } => "forage_method",
                Pending::Forage { .. } => "forage",
                Pending::EffectMana { .. } => "mana_choice",
                Pending::EffectLibrary { .. } => "library_choice",
                Pending::SurveilIncrease { .. } => "surveil_increase",
                Pending::EquipmentAttachment { .. } => "equipment_attachment",
                Pending::EffectLibrarySelection { .. } => "library_selection",
                Pending::HandCardChoice { .. } => "hand_card_choice",
                Pending::GuessManaValue { .. } => "guess_mana_value",
                Pending::RevealedDiscard { .. } => "revealed_discard",
                Pending::RecoverMilled { .. } => "recover_milled",
                Pending::MilledSelection { .. } => "milled_selection",
                Pending::CreatureTypeChoice { .. } => "creature_type_choice",
                Pending::CastCreatureTypeChoice { .. } => "cast_creature_type_choice",
                Pending::HandLibrarySearch { .. } => "hand_library_search",
                Pending::LibraryGraveyardSearch { .. } => "library_graveyard_search",
                Pending::EffectSearch { .. } => {
                    if s.resolving
                        .as_ref()
                        .and_then(|r| r.search.as_ref())
                        .is_some_and(|choice| choice.distributed.is_some())
                    {
                        "library_search_destination"
                    } else {
                        "library_search"
                    }
                }
                Pending::EffectDiscard { .. } => "effect_discard",
                Pending::OutsideGameChoice { .. } if self.learning() => "learn",
                Pending::OutsideGameChoice { .. } => "outside_game_choice",
                Pending::OutsideSourcePlay { .. } => "outside_source_play",
                Pending::LegendarySplitSearch { .. } => "legendary_split_search",
                Pending::OutsideEntryReplacement { .. } => "outside_entry_replacement",
                Pending::HandDefender { .. } => "hand_defender",
                Pending::TokenChoice { .. } => "token_choice",
                Pending::KeywordChoice { .. } => "keyword_choice",
                Pending::SourceCounterKind { .. } => "source_counter_kind",
                Pending::AdjustTargetCounters { .. } => "adjust_target_counters",
                Pending::TargetCounterKindToPut { .. } => "target_counter_kind_to_put",
                Pending::EntrantCounterKind { .. } => "entrant_counter_kind",
                Pending::TargetExistingCounterKindToPut { .. } => {
                    "target_existing_counter_kind_to_put"
                }
                Pending::ResolutionCardType { .. } => "resolution_card_type",
                Pending::ResolutionColor { .. } => "resolution_color",
                Pending::ResolutionColors { .. } => "resolution_colors",
                Pending::ResolutionBasicLandType { .. } => "resolution_basic_land_type",
                Pending::ResolutionTextChange { .. } => "resolution_text_change",
                Pending::ResolutionPermanentType { .. } => "resolution_permanent_type",
                Pending::SacrificeNumber { .. } => "sacrifice_number",
                Pending::RevealedLinkedPlay { .. } => "revealed_linked_play",
                Pending::PowerThreshold { .. } => "power_threshold",
                Pending::Proliferate { .. } => "proliferate",
                Pending::EffectChoice { .. } => "effect_choice",
                Pending::EntryTimestamp { .. } => "entry_timestamps",
                Pending::LinkedChoice { .. } => "linked_choice",
                Pending::EntryValue { .. } => "entry_value",
                Pending::EntryAttackingDefender { .. } => "entry_attacking_defender",
                Pending::EntryCopy { .. } => "entry_copy",
                Pending::EntryExile { .. } => "entry_exile",
                Pending::EntryDevour { .. } => "entry_devour",
                Pending::ProcessExile { .. } => "process_exile",
                Pending::EntryRiot { .. } if self.entry_riot_view(viewer).is_none() => {
                    "entry_choice"
                }
                Pending::EntryRiot { .. } => "entry_riot",
                Pending::EntryUnleash { .. } => "entry_unleash",
                Pending::EntryTributeOrder { .. } => "entry_tribute_order",
                Pending::EntryTribute { .. } => "entry_tribute",
                Pending::LandCardName { .. } => "land_card_name",
                Pending::CardName { .. } => "card_name",
                Pending::EntryLife { .. } => "entry_life",
                Pending::EntryBehold { .. } => "entry_behold",
                Pending::EntryReplacementEntrant { .. } => "entry_replacement_entrant",
                Pending::EntryReplacement { .. } => "entry_replacement",
                Pending::AuraEntry { .. } => "aura_entry",
                Pending::AsTransform { .. } => "as_transform",
                Pending::Attackers => "attackers",
                Pending::Blockers => "blockers",
                Pending::Damage => "damage",
                Pending::Discard => "discard",
                Pending::Terminal => "terminal",
            },
            players: std::array::from_fn(|i| PlayerView {
                enduring_story: s.players[i].enduring_story,
                citys_blessing: s.players[i].citys_blessing,
                cannot_gain_life_for_game: s.players[i].cannot_gain_life_for_game,
                cannot_gain_life_until_cleanup: s.players[i].cannot_gain_life_until_cleanup,
                speed: s.players[i].speed,
                speed_triggered_this_turn: s.players[i].speed_triggered_this_turn,
                turn_cast_grants: self.player_cast_grants_view(i),
                creature_flash_and_entry_counters: s
                    .roles
                    .as_ref()
                    .map_or(0, |r| r.creature_flash_and_entry_counters[i]),
                creature_entry_counters_this_turn: s
                    .roles
                    .as_ref()
                    .map_or(0, |r| r.creature_entry_counters_this_turn[i]),
                next_enchantment_creature_entry_counters: s
                    .roles
                    .as_ref()
                    .map_or(0, |r| r.next_enchantment_creature_entry_counters[i]),
                permanent_types_put_into_graveyard: {
                    let kinds = zone_history.owned_permanent_graveyard_types[i];
                    (kinds != 0).then_some(kinds)
                },
                colored_spell_reductions: self.colored_spell_reductions_view(i),
                kind_spell_reductions: self.kind_spell_reductions_view(i),
                next_subtype_spell_reductions: self.next_subtype_spell_reductions_view(i),
                flash_subtypes_until_cleanup: self.temporary_flash_subtypes(i).to_vec(),
                turns_to_skip: s.turn_skips.as_ref().map_or(0, |v| v[i]),
                untap_steps_to_skip: s.untap_skips.as_ref().map_or(0, |v| v[i]),
                turns_started: s.players[i].turns_started,
                has_begun_extra_turn_this_game: s.players[i].has_begun_extra_turn_this_game,
                hexproof_until_end_turn: s.players[i].hexproof_until_end_turn,
                hexproof_colors_until_end_turn: s.players[i].hexproof_colors_until_end_turn,
                ignore_opposing_player_and_creature_hexproof: s.players[i]
                    .ignore_opposing_player_and_creature_hexproof,
                protection_from_card_names: ability_world::player_protections(
                    self,
                    [Player::P0, Player::P1][i],
                )
                .filter_map(|(_, protection)| match protection {
                    ability_world::PlayerProtection::CardName(name) => Some(name),
                    ability_world::PlayerProtection::Opponents => None,
                })
                .collect(),
                token_creation_attempted_this_turn: s.players[i].token_creation_attempted_this_turn,
                mountain_mana_bonus: (s.players[i].mountain_mana_bonus > 0)
                    .then_some(s.players[i].mountain_mana_bonus),
                jace_loyalty_anytime: s.players[i].jace_loyalty_anytime.then_some(true),
                planeswalker_loyalty_prohibited: s.players[i].planeswalker_loyalty_prohibited
                    || planeswalker_loyalty_blocked,
                extra_land_plays_remaining: s.players[i].extra_land_plays_remaining,
                no_maximum_hand_size: self.no_maximum_hand_size(if i == 0 {
                    Player::P0
                } else {
                    Player::P1
                }),
                nonland_permanents_entered_this_turn: s.players[i]
                    .nonland_permanents_entered_this_turn,
                lands_entered_this_turn: s.players[i].lands_entered_this_turn,
                mount_or_vehicle_entries_this_turn: s.players[i].mount_or_vehicle_entries_this_turn,
                spells_cast_this_turn: s.players[i].spells_cast_this_turn,
                commander: s.players[i].commander.map(|(_, card)| card),
                spell_allowance_until_cleanup: s.spell_allowance_until_cleanup[i],
                opposing_library_top_play: s.players[i].opposing_library_top_play,
                outside_plays_remaining: s
                    .outside_game
                    .as_ref()
                    .map_or(0, |outside| outside.plays_remaining[i]),
                dilemmas_faced_this_turn: s.players[i].dilemmas_faced_this_turn,
                cards_drawn_this_turn: s.players[i].cards_drawn_this_turn,
                scried_or_surveilled_this_turn: s.players[i].scried_or_surveilled_this_turn,
                surveilled_this_turn: s.players[i].surveilled_this_turn,
                committed_crime_this_turn: s.players[i].committed_crime_this_turn,
                loyalty_ability_activated_this_turn: s.players[i]
                    .loyalty_ability_activated_this_turn,
                planeswalker_loyalty_activated_this_turn: s.players[i]
                    .planeswalker_loyalty_activated_this_turn,
                legend_rule_ignored_this_turn: s.players[i].legend_rule_ignored_this_turn,
                noncombat_damage_this_turn: s
                    .turn_event_history
                    .as_ref()
                    .is_some_and(|history| history.noncombat_damage_received[i] != 0),
                damage_received_this_turn: s.players[i].damage_received_this_turn,
                noncombat_damage_last_turn: s.players[i].noncombat_damage_last_turn,
                noncombat_damage_dealt_by_color_this_turn: s.players[i]
                    .noncombat_damage_dealt_by_color_this_turn,
                cards_discarded_this_turn: s.players[i].cards_discarded_this_turn,
                permanents_sacrificed_this_turn: s.players[i].permanents_sacrificed_this_turn,
                cards_library_to_graveyard_this_turn: s.players[i]
                    .cards_library_to_graveyard_this_turn,
                descended_this_turn: s.players[i].descended_this_turn,
                cards_entered_graveyard_this_turn: s.players[i].cards_entered_graveyard_this_turn,
                card_left_graveyard_this_turn: s.players[i].cards_left_graveyard_this_turn > 0,
                controlled_creature_died_this_turn: s.players[i].controlled_creature_died_this_turn,
                controlled_creatures_died_this_turn: s.players[i]
                    .controlled_creatures_died_this_turn,
                controlled_nontoken_creatures_died_this_turn: zone_history
                    .controlled_nontoken_creature_deaths[i],
                controlled_creature_departures_this_turn: s.players[i]
                    .controlled_creature_departures_this_turn,
                controlled_creatures_exiled_this_turn: s.players[i]
                    .controlled_creatures_exiled_this_turn,
                life_gain_events_this_turn: s.players[i].life_gain_events_this_turn,
                life_gained_this_turn: s.players[i].life_gained_this_turn,
                life_lost_this_turn: s.players[i].life_lost_this_turn,
                lost_life_last_turn: s.players[i].lost_life_last_turn,
                attacked_this_turn: s.players[i].attacked_this_turn,
                cannot_attack_this_turn: s
                    .combat_rules
                    .as_ref()
                    .is_some_and(|rules| rules.cannot_attack_this_turn[i]),
                life: s.players[i].life,
                poison_counters: s.players[i].poison_counters,
                poison_counters_prohibited_until_cleanup: s.players[i]
                    .poison_counters_prohibited_until_cleanup,
                other_counters: crate::cards::PlayerCounterKind::ALL
                    .into_iter()
                    .skip(1)
                    .filter_map(|kind| {
                        let count = s.players[i].player_counter(kind);
                        (count != 0).then_some(PlayerCounterAmountView { kind, count })
                    })
                    .collect(),
                mana: s.players[i].mana,
                combat_red_mana: s.players[i].combat_red_mana,
                retained_mana_colors_until_cleanup: s.mana_lots.as_ref().and_then(|state| {
                    let colors = state.retained_colors_until_cleanup[i];
                    (colors != 0).then_some(colors)
                }),
                library_count: s.players[i]
                    .library
                    .iter()
                    .filter(|&&id| rows[id as usize].is_card())
                    .count(),
                hand_count: hand_counts[i],
            }),
            milled_choice: self.milled_selection_view(viewer),
            recovery_choice: match (&s.pending, s.resolving.as_ref()) {
                (&Pending::RecoverMilled { player, filter }, Some(resolution)) => {
                    Some(RecoveryChoiceView {
                        player,
                        filter,
                        milled: resolution
                            .milled
                            .iter()
                            .copied()
                            .filter(|&object| self.public_milled_object(object))
                            .collect(),
                        candidates: self
                            .choice_hint(|| self.recovery_candidates(player, filter).collect()),
                    })
                }
                _ => None,
            },
            effect_choice: self.effect_choice_view(viewer),
            processor_choice: self.processor_choice_view(viewer),
            chosen_card_name: self
                .state
                .resolving
                .as_ref()
                .and_then(|r| r.chosen_card_name),
            entry_value: self.entry_choice_view(viewer),
            noted_life: self
                .state
                .noted_life
                .as_deref()
                .map(|rows| Box::new(rows.to_vec())),
            aura_entry: self.aura_entry_view(viewer),
            as_transform: self.current_transform_choice().map(|c| c.object),
            entry_life: self.entry_life_view(viewer),
            entry_replacement: self.entry_tap_view(viewer),
            entry_replacement_order: self.entry_replacement_order_view(viewer),
            entry_replacement_entrants: self.entry_replacement_entrant_view(viewer),
            entry_timestamps: self.entry_timestamp_view(viewer),
            entry_copy: self.entry_copy_view(viewer),
            next_entry_copies: self.next_entry_copy_view(),
            entry_exile: self.entry_exile_view(viewer),
            entry_devour: self.entry_devour_view(viewer),
            entry_riot: self.entry_riot_view(viewer),
            entry_unleash: self.entry_unleash_view(viewer),
            entry_unleash_answers: self.entry_unleash_answers(viewer),
            entry_tribute: self.entry_tribute_view(viewer),
            entry_tribute_answers: self.entry_tribute_answers(viewer),
            additional_cost: self.additional_cost_view(viewer, detail_rows),
            forage: self.forage_view(viewer, detail_rows),
            evidence: self.evidence_view(viewer, detail_rows),
            last_evidence: s.evidence_data.as_ref().and_then(|d| d.last.clone()),
            objects,
            cycling_history: s
                .cycling_history
                .as_ref()
                .map_or_else(Vec::new, |rows| rows.to_vec()),
            modal_history: s
                .modal_history
                .as_ref()
                .map_or_else(Vec::new, |rows| rows.to_vec()),
            exile_links: s.exile_links.to_vec(),
            limited_exile_plays: self.limited_exile_plays(),
            library_cast_with_entry_counter: s
                .announcing
                .as_ref()
                .and_then(|a| self.library_entry_counter_choice(&a.item)),
            spell_characteristics: self.spell_characteristics(),
            exile_permissions: s
                .exile_permissions
                .iter()
                .filter(|p| self.can_view_hideaway(viewer, p.object))
                .copied()
                .collect(),
            paid_exile_allowances: self.paid_exile_allowance_views(),
            borrowed_abilities,
            graveyard_borrowed_abilities,
            inherited_abilities,
            cascade: s
                .resolving
                .as_ref()
                .and_then(|r| r.cascade.as_deref()?.view().cloned()),
            miracle: self.miracle_choice_view(viewer),
            first_draw_reveal: self.first_draw_reveal_view(viewer),
            draw_replacement: self.draw_replacement_view(),
            resolution_free_casts: s
                .resolution_free_casts
                .as_deref()
                .filter(|f| {
                    self.shares_information(viewer, f.player)
                        || (f.origin == Zone::Library && self.public_library_cast_offer())
                        || (f.origin == Zone::Hand && self.public_draw_copy_cast_offer())
                        || !(matches!(f.origin, Zone::Hand | Zone::Library)
                            || f.alternative_cost.is_some())
                })
                .map(|offer| {
                    let mut view = offer.clone();
                    view.pending_cast = None;
                    view.hand_guess = None;
                    if let std::borrow::Cow::Owned(cards) = self.resolution_cast_candidates(offer) {
                        view.remaining = cards;
                    }
                    if view.origin == Zone::Exile {
                        view.remaining
                            .retain(|&object| self.can_view_hideaway(viewer, object));
                    }
                    view
                }),
            suspend_cards: self.suspend_views(),
            exile_countdowns: self.exile_countdown_views(),
            exile_landfall_returns: self.exile_landfall_return_views(),
            graveyard_type_uses: s
                .graveyard_type_uses
                .as_ref()
                .map_or_else(Vec::new, |rows| rows.iter().copied().collect()),
            source_play_uses: s
                .source_play_uses
                .as_ref()
                .map_or_else(Vec::new, |rows| rows.iter().copied().collect()),
            collected_exiles: s
                .linked_choices
                .as_ref()
                .map_or_else(Vec::new, |state| state.collected_exiles.to_vec()),
            exiled_copy_grants: s.exiled_copy_grants.as_ref().map_or_else(Vec::new, |rows| {
                rows.iter()
                    .copied()
                    .filter(|row| {
                        self.object_ref(row.recipient.card) == row.recipient
                            && self.state.objects[row.recipient.card as usize].zone == Zone::Exile
                            && self.can_view_hideaway(viewer, row.recipient)
                    })
                    .collect()
            }),
            embalm_abilities: self.embalm_views(),
            paid_graveyard_cast_permissions: s.linked_choices.as_ref().map_or_else(
                Vec::new,
                |state| {
                    state
                        .graveyard_paid_permissions
                        .iter()
                        .filter(|row| self.paid_graveyard_grant_active(row))
                        .chain(state.ordinary_graveyard_plays.iter().flat_map(|rows| {
                            rows.iter().filter(|row| {
                                row.exact_card.is_some_and(|object| {
                                    self.object_ref(object.card) == object
                                        && s.objects[object.card as usize].zone == Zone::Graveyard
                                })
                            })
                        }))
                        .copied()
                        .collect()
                },
            ),
            graveyard_cast_permissions: s.graveyard_cast_permissions.as_ref().map_or_else(
                Vec::new,
                |rows| {
                    rows.iter()
                        .copied()
                        .filter(|row| {
                            row.kind != GraveyardCastKind::SelfCast
                                || self.shares_information(viewer, row.player)
                        })
                        .collect()
                },
            ),
            adventures: s
                .adventures
                .as_ref()
                .map(|a| a.permissions.to_vec())
                .unwrap_or_default(),
            plotted_cards: s.plot.as_ref().map_or_else(Vec::new, |p| p.cards.to_vec()),
            foretold_cards: self.foretold_cards(viewer),
            crew_choice: self.crew_choice(viewer),
            exertions: s
                .exertions
                .as_ref()
                .map(|rows| rows.iter().copied().collect()),
            exerted_this_turn,
            next_controller_untap_locks: s
                .roles
                .as_ref()
                .map_or_else(Vec::new, |roles| roles.next_controller_untap_locks.to_vec()),
            next_players_untap_locks: s.roles.as_ref().and_then(|roles| {
                let view: [Vec<_>; 2] = std::array::from_fn(|seat| {
                    roles.next_players_untap_locks[seat]
                        .iter()
                        .flatten()
                        .copied()
                        .collect()
                });
                view.iter().any(|rows| !rows.is_empty()).then_some(view)
            }),
            next_untap_kind_locks: s.roles.as_ref().and_then(|roles| {
                (roles.next_untap_kind_locks != [0; 2]).then_some(roles.next_untap_kind_locks)
            }),
            crewed_vehicles: s
                .crew
                .as_ref()
                .map_or_else(Vec::new, |c| c.history.to_vec()),
            warped_cards: s.warp.as_ref().map_or_else(Vec::new, |w| w.cards.to_vec()),
            delayed_warp_exiles: s
                .warp
                .as_ref()
                .map_or_else(Vec::new, |w| w.delayed.iter().map(|d| d.view).collect()),
            plot_payment: self
                .plot_payment()
                .filter(|p| self.shares_information(viewer, p.controller))
                .copied(),
            face_up_payment: self
                .face_up_payment()
                .filter(|p| self.shares_information(viewer, p.controller))
                .copied(),
            room_unlock_payment: s.room_unlock_payment(),
            room_choice: s.room_choice(),
            last_manifest_dread: s.manifest.as_ref().and_then(|m| m.last_event.clone()),
            last_turned_face_up: s.manifest.as_ref().and_then(|m| m.last_face_up),
            triggered_this_turn: s.triggered_this_turn.to_vec(),
            counted_resolutions: s
                .counted_resolutions
                .as_ref()
                .map_or_else(Vec::new, |rows| rows.to_vec()),
            triggered_this_incarnation: self.incarnation_trigger_uses(),
            ability_resolutions: s
                .ability_resolutions
                .as_ref()
                .map_or_else(Vec::new, |rows| rows.to_vec()),
            activation_ordinals: s
                .activation_ordinals
                .as_ref()
                .map_or_else(Vec::new, |rows| rows.to_vec()),
            role_choices: s
                .sba_batch
                .as_ref()
                .map_or_else(Vec::new, |b| b.roles.to_vec()),
            base_stat_effects: s
                .roles
                .as_ref()
                .map_or_else(Vec::new, |r| r.base_stats.to_vec()),
            until_next_turn_stats: s
                .roles
                .as_ref()
                .map_or_else(Vec::new, |r| r.until_next_turn_stats.to_vec()),
            live_static_sources: self
                .state
                .roles
                .as_ref()
                .map_or_else(Vec::new, |r| r.live_static.to_vec()),
            resolved_stat_subjects: s
                .roles
                .as_ref()
                .map_or_else(Vec::new, |r| r.stat_subjects.to_vec()),
            hand_size_timeline: self.hand_size_timeline(),
            ability_source_timestamps: s
                .roles
                .as_ref()
                .map_or_else(Vec::new, |r| r.ability_timestamps.to_vec()),
            keyword_effects: self.keyword_effect_views(viewer),
            source_linked_effects: self.source_linked_effect_views(),
            damage_source_choice: self.damage_source_choice(viewer),
            entry_batch_copy: if matches!(self.state.pending, Pending::EntryBatchCopy { .. }) {
                self.entry_batch_copy_options()
            } else {
                Vec::new()
            },
            chosen_source_shields: self.chosen_source_shields(),
            regeneration_shields: s
                .roles
                .as_ref()
                .map_or_else(Vec::new, |roles| roles.regeneration_shields.to_vec()),
            regeneration_prohibited_this_turn: s
                .roles
                .as_ref()
                .and_then(|roles| roles.regeneration_prohibited_this_turn.as_ref())
                .map_or_else(Vec::new, |rows| rows.to_vec()),
            damage_life_floors: s
                .roles
                .as_ref()
                .map_or_else(Vec::new, |roles| roles.damage_life_floors.to_vec()),
            player_damage_shields: self
                .state
                .roles
                .as_ref()
                .map_or_else(Vec::new, |roles| roles.player_damage_shields.to_vec()),
            creature_damage_shields: s.roles.as_ref().map_or_else(Vec::new, |roles| {
                roles
                    .creature_damage_shields
                    .iter()
                    .chain(&roles.nonhuman_source_damage_shields)
                    .copied()
                    .collect()
            }),
            token_redirections: s
                .roles
                .as_ref()
                .map_or_else(Vec::new, |roles| roles.token_redirections.to_vec()),
            token_doublers: s
                .roles
                .as_ref()
                .map_or_else(Vec::new, |roles| roles.token_doublers.to_vec()),
            prevention_damage_shields: s
                .roles
                .as_ref()
                .and_then(|roles| roles.prevention_damage_shields.as_ref())
                .map_or_else(Vec::new, |rows| rows.to_vec()),
            creature_damage_redirections: s
                .roles
                .as_ref()
                .and_then(|roles| roles.creature_damage_redirections.as_ref())
                .map_or_else(Vec::new, |rows| rows.to_vec()),
            damage_doublers: s
                .roles
                .as_ref()
                .map_or_else(Vec::new, |roles| roles.damage_doublers.to_vec()),
            controlled_damage_doublers: s
                .roles
                .as_ref()
                .map_or_else(Vec::new, |roles| roles.controlled_damage_doublers.to_vec()),
            noncombat_damage_increases: s
                .roles
                .as_ref()
                .map_or_else(Vec::new, |roles| roles.noncombat_damage_increases.to_vec()),
            color_damage_increases: s
                .roles
                .as_ref()
                .and_then(|roles| roles.color_damage_increases.as_ref())
                .map_or_else(Vec::new, |rows| rows.to_vec()),
            player_or_battle_damage_increases: s.roles.as_ref().map_or_else(Vec::new, |roles| {
                roles.player_or_battle_damage_increases.to_vec()
            }),
            creature_counter_increases: s
                .roles
                .as_ref()
                .map_or_else(Vec::new, |roles| roles.creature_counter_increases.to_vec()),
            permanent_counter_increases: s
                .roles
                .as_ref()
                .map_or_else(Vec::new, |roles| roles.permanent_counter_increases.to_vec()),
            resolved_ability_modifications: self.resolved_ability_modification_views(),
            role_timestamps: s
                .roles
                .as_ref()
                .map_or_else(Vec::new, |r| r.attached.to_vec()),
            legend_choices: s
                .sba_batch
                .as_ref()
                .map(|batch| {
                    batch
                        .groups
                        .iter()
                        .map(|group| LegendGroupView {
                            controller: group.controller,
                            name: group.name,
                            objects: group.objects.to_vec(),
                            keep: group.keep,
                        })
                        .collect()
                })
                .unwrap_or_default(),
            stack: s
                .stack
                .iter()
                .map(|item| {
                    let mut view = self.spell_with_current_abilities(item, viewer);
                    if s.activation_payment.as_ref().is_some_and(|payment| {
                        payment.item.id == item.id
                            && !self.shares_information(viewer, payment.item.controller)
                    }) {
                        view.redact_uncommitted_targets();
                    }
                    view
                })
                .chain(
                    s.activation_payment
                        .iter()
                        .filter(|payment| {
                            matches!(
                                payment.completion,
                                activations::ActivationPaymentCompletion::Crew(_, _)
                                    | activations::ActivationPaymentCompletion::Saddle(_)
                            )
                        })
                        .map(|payment| {
                            let mut view = self.spell_with_current_abilities(&payment.item, viewer);
                            if !self.shares_information(viewer, payment.item.controller) {
                                view.redact_uncommitted_targets();
                            }
                            view
                        }),
                )
                .collect(),
            uncounterable_spell_ids: self.uncounterable_spell_ids_view(),
            retarget: self.retarget_view(),
            spell_copy_order: matches!(s.pending, Pending::SpellCopyOrder { .. })
                .then(|| self.spell_copy_order().to_vec()),
            target_amount: owns_choice.then(|| self.target_amount_choice()).flatten(),
            delayed_spell_copies: self.delayed_spell_copy_view(),
            resolving: s
                .resolving
                .as_ref()
                .map(|resolution| self.spell_with_current_abilities(&resolution.item, viewer)),
            power_difference: s
                .resolving
                .as_ref()
                .and_then(|resolution| resolution.power_difference.as_deref().cloned()),
            group_move_count: s
                .resolving
                .as_ref()
                .and_then(|resolution| resolution.moved_count),
            suspended_mana_announcements: self.mana_announcement_views(viewer),
            announcing_free_hand_permission: s.announcing.as_ref().and_then(|a| {
                match a.limited_cast_permission.as_deref() {
                    Some(LimitedCastPermission::FreeHand(source)) => Some(*source),
                    _ => None,
                }
            }),
            announcing_library_top_cast_permission: s
                .announcing
                .as_ref()
                .and_then(Announcement::library_top_cast_permission),
            announcing_exile_allowance: s.announcing.as_ref().and_then(|announcement| {
                match announcement.limited_cast_permission.as_deref() {
                    Some(LimitedCastPermission::LinkedExilePaid(permission)) => {
                        match permission.usage {
                            Some(
                                linked_source_casts::LinkedExilePaidUse::Allowance(id)
                                | linked_source_casts::LinkedExilePaidUse::ControlledAllowance(id),
                            ) => Some(id),
                            _ => None,
                        }
                    }
                    _ => None,
                }
            }),
            used_library_top_cast_permissions: s
                .library_top
                .as_ref()
                .map_or_else(Vec::new, |top| top.cast_uses.to_vec()),
            used_free_hand_permissions: s
                .used_free_hand_permissions
                .as_deref()
                .map_or_else(Vec::new, |rows| rows.clone()),
            announcing: s.announcing.as_ref().map(|announcement| {
                let mut item = self.spell_with_current_abilities(&announcement.item, viewer);
                if !self.shares_information(viewer, announcement.item.controller) {
                    item.redact_uncommitted_targets();
                }
                item
            }),
            announcing_payment: if owns_choice {
                s.announcing.as_ref().and_then(|announcement| {
                    announcement.payment.map(|mana| PendingPaymentView {
                        mana,
                        counters: announcement.counter_payment.clone(),
                    })
                })
            } else {
                None
            },
            resolution_payment: s
                .resolving
                .as_ref()
                .and_then(|r| r.mana_payment.as_deref())
                .map(|p| p.view(self.shares_information(viewer, p.payer))),
            attempt: self.attempt_view(viewer),
            last_attempt_outcome: self.last_attempt_outcome_view(viewer),
            payment_request: self.announcement_payment_request(viewer),
            targeting_group: if owns_choice && matches!(s.pending, Pending::Targets { .. }) {
                s.announcing.as_ref().map(|announcement| announcement.group)
            } else {
                None
            },
            announcing_cost: s.announcing.as_ref().and_then(|a| a.cost),
            spell_reduction_choices: if owns_choice {
                s.announcing
                    .as_ref()
                    .and_then(|a| a.spell_order_costs.as_deref())
                    .unwrap_or_default()
                    .to_vec()
            } else {
                Vec::new()
            },
            cost_choices: if owns_choice
                && let Some(a) = s.announcing.as_ref()
                && a.spell_order_costs.is_none()
                && matches!(
                    s.pending,
                    Pending::SpellCost { .. } | Pending::ActivationCost { .. }
                ) {
                let mut accepted = detail_rows
                    .iter()
                    .filter_map(|row| match *row {
                        Action::ChooseSpellCost { cost }
                        | Action::ChooseActivationCost { cost } => Some(usize::from(cost)),
                        _ => None,
                    })
                    .peekable();
                a.cost_choices()
                    .enumerate()
                    .filter(|(index, _)| accepted.next_if_eq(index).is_some())
                    .map(|(index, cost)| SpellCostChoiceView {
                        index: index as u16,
                        cost,
                        activation_route: (a.equip_zero_available
                            || a.cycling_zero_mana_available
                            || a.has_equip_discard_alternative()
                            || a.has_phyrexian_activation_cost())
                        .then(|| a.activation_route_for_index(index)),
                        additional_cost_route: a.additional_cost_route_for_index(index),
                        phyrexian_life: a.phyrexian_spell_life_for_index(index),
                        impending: a.impending_route_for_index(index),
                        spectacle: a.spectacle_route_for_index(index),
                    })
                    .collect()
            } else {
                Vec::new()
            },
            mode_choices: if owns_choice
                && matches!(s.pending, Pending::Modes { .. })
                && let Some(item) = s.announcing.as_ref().map(|a| &a.item)
                && let Some(modes) = item.modes()
            {
                detail_rows
                    .iter()
                    .filter_map(|row| {
                        let Action::ChooseMode { mode } = *row else {
                            return None;
                        };
                        let index = usize::from(mode);
                        Some((index, modes.get(index)?))
                    })
                    .map(|(index, mode)| ModeChoiceView {
                        mode: index as u16,
                        text: mode.text,
                        additional_mana: item
                            .source
                            .and_then(|source| source.card.tiered_costs()?.get(index).copied()),
                    })
                    .collect()
            } else {
                Vec::new()
            },
            mana_split: owns_choice.then(|| self.mana_split_choice()).flatten(),
            mana_combination: owns_choice
                .then(|| self.mana_combination_choice())
                .flatten(),
            mana_tap_bonus_source: self.mana_tap_bonus_source(),
            mana_choices: if owns_choice && matches!(s.pending, Pending::EffectMana { .. }) {
                detail_rows
                    .iter()
                    .filter_map(|row| match *row {
                        Action::ChooseMana { production } => Some(production),
                        _ => None,
                    })
                    .collect()
            } else {
                Vec::new()
            },
            library_selection: self.library_selection_view(viewer),
            resolution_card_type: self.resolution_card_type(),
            entry_transform: self.entry_transform_choice_view(),
            equipment_attachment: self.equipment_attachment_view(detail_rows),
            target_library: self.target_library_view(viewer),
            last_target_library_move: s
                .library_movements
                .as_ref()
                .and_then(|history| history.target),
            last_attacker_placements: s
                .library_movements
                .as_ref()
                .and_then(|history| history.attackers.as_ref())
                .map_or_else(Vec::new, |rows| rows.to_vec()),
            optional_wheel_choices: s
                .resolving
                .as_ref()
                .and_then(|r| r.optional_wheel.map(|w| w.choices)),
            surveil_increase: self.surveil_increase_view(),
            simultaneous_scry: self.simultaneous_scry_view(),
            library_choice: if owns_choice {
                s.resolving
                    .as_ref()
                    .and_then(|r| r.library.as_ref())
                    .filter(|choice| choice.increase.is_none())
                    .map(|choice| LibraryChoiceView {
                        surveil: choice.surveil(),
                        remaining: choice
                            .remaining
                            .iter()
                            .map(|&id| query.object_view(id))
                            .collect(),
                        top: choice.top.iter().map(|&id| query.object_view(id)).collect(),
                        bottom: choice
                            .bottom
                            .iter()
                            .map(|&id| query.object_view(id))
                            .collect(),
                        graveyard: choice
                            .graveyard
                            .iter()
                            .map(|&id| query.object_view(id))
                            .collect(),
                    })
            } else {
                None
            },
            optional_search_sequence: s
                .resolving
                .as_ref()
                .and_then(|r| r.optional_searches.as_deref())
                .cloned()
                .map(|mut sequence| {
                    if let Some(selected) = sequence.simultaneous.as_mut() {
                        for player in sequence.players {
                            if !self.shares_information(viewer, player) {
                                selected[player.index()] = None;
                            }
                        }
                    }
                    sequence
                }),
            revealed_search_cards: self
                .revealed_search_cards()
                .map(|r| query.object_view(r.card))
                .collect(),
            search_choice: if owns_choice && search_player.is_some() {
                s.resolving
                    .as_ref()
                    .and_then(|r| r.search.as_ref())
                    .filter(|choice| choice.distributed.is_none() && !choice.destination_pending)
                    .map(|choice| SearchChoiceView {
                        filter: choice.spec.filter,
                        distinct_colors: choice.distinct_colors,
                        distinct_powers: choice.distinct_powers,
                        include_graveyard: choice.include_graveyard,
                        minimum: choice.minimum,
                        maximum: choice.spec.maximum,
                        destination: choice.spec.destination,
                        tapped: choice.spec.tapped,
                        reveal: choice.spec.reveal,
                        cards: choice
                            .searchable_cards(self, choice_player)
                            .filter(|&id| s.objects[id as usize].is_card())
                            .map(|id| query.object_view(id))
                            .collect(),
                        selected: choice.selected.to_vec(),
                    })
            } else {
                None
            },
            search_destination_choice: s
                .resolving
                .as_ref()
                .and_then(|r| r.search.as_ref())
                .filter(|choice| choice.destination_pending && (choice.spec.reveal || owns_choice))
                .zip(search_player)
                .map(|(choice, player)| SearchDestinationChoiceView {
                    player,
                    cards: choice
                        .selected
                        .iter()
                        .map(|&id| query.object_view(id))
                        .collect(),
                    destinations: choice.destinations(self, player).collect(),
                }),
            search_distribution: s
                .resolving
                .as_ref()
                .and_then(|r| r.search.as_ref())
                .and_then(|choice| {
                    let player = search_player?;
                    let assigned = choice.distributed.as_ref()?;
                    if let Some(cohort) = &choice.partition_cohort {
                        if choice.private_hand_partition() && !owns_choice {
                            return None;
                        }
                        let searcher = choice.partition_searcher(player);
                        let candidates: Vec<_> = cohort
                            .iter()
                            .filter(|&&object| choice.exact_partition_card(self, searcher, object))
                            .map(|object| query.object_view(object.card))
                            .collect();
                        let shuffle = match choice.spec.destination {
                            crate::SearchDestination::OpponentChosenShuffleRestHand { shuffle }
                            | crate::SearchDestination::OpponentChosenShuffleRestBattlefield {
                                shuffle,
                            } => Some(shuffle),
                            crate::SearchDestination::ControllerChosenHandRestGraveyard
                            | crate::SearchDestination::OpponentChosenHandRestGraveyard => None,
                            _ => return None,
                        };
                        let graveyard_count = shuffle.is_none().then(|| {
                            u16::try_from(candidates.len().saturating_sub(1))
                                .capacity("search distribution count exhausted")
                        });
                        let hand_count = shuffle
                            .is_none()
                            .then_some(u16::from(!candidates.is_empty()));
                        let battlefield_count = match choice.spec.destination {
                            crate::SearchDestination::OpponentChosenShuffleRestBattlefield {
                                shuffle,
                            } => cohort.len().saturating_sub(usize::from(shuffle)) as u16,
                            _ => 0,
                        };
                        return Some(SearchDistributionView {
                            player,
                            battlefield_count,
                            hand_count,
                            candidates,
                            battlefield: Vec::new(),
                            graveyard_count,
                            graveyard: None,
                            shuffle_count: shuffle,
                            shuffled: shuffle.map(|_| {
                                cohort
                                    .iter()
                                    .copied()
                                    .filter(|object| assigned.contains(&object.card))
                                    .collect()
                            }),
                        });
                    }
                    let (battlefield_count, graveyard_count) = match choice.spec.destination {
                        crate::SearchDestination::BattlefieldThenHand { battlefield } => {
                            (battlefield, None)
                        }
                        crate::SearchDestination::BattlefieldAndOpponentChosenGraveyard {
                            graveyard,
                        } => (
                            u16::try_from(choice.selected.len() - usize::from(graveyard))
                                .capacity("search distribution count exhausted"),
                            Some(graveyard),
                        ),
                        _ => return None,
                    };
                    Some(SearchDistributionView {
                        player,
                        battlefield_count,
                        hand_count: None,
                        candidates: choice
                            .selected
                            .iter()
                            .map(|&id| query.object_view(id))
                            .collect(),
                        battlefield: if graveyard_count.is_none() {
                            assigned.to_vec()
                        } else {
                            Vec::new()
                        },
                        graveyard_count,
                        graveyard: graveyard_count.map(|_| assigned.to_vec()),
                        shuffle_count: None,
                        shuffled: None,
                    })
                }),
            connive_choice: s
                .resolving
                .as_ref()
                .and_then(|r| r.connive.as_ref())
                .map(|c| connive::ConniveChoiceView {
                    amount: c.amount,
                    remaining: c.remaining.to_vec(),
                    current: c.current,
                }),
            proliferate_choice: s
                .resolving
                .as_ref()
                .and_then(|r| r.proliferate.as_ref())
                .map(|p| p.view()),
            known_hand: s.known_hand.to_vec(),
            explore_choice: self.observe_explore_choice(viewer),
            last_library_reveal: self.observe_last_library_reveal(viewer),
            last_explore: self.observe_last_explore(viewer),
            last_dice_roll: s.last_dice_roll.as_deref().cloned(),
            copied_trigger_groups: s
                .copied_trigger_groups
                .as_ref()
                .map_or_else(Vec::new, |rows| rows.to_vec()),
            known_library_top: std::array::from_fn(|i| {
                self.observe_library_top(viewer, if i == 0 { Player::P0 } else { Player::P1 })
            }),
            waiting_triggers: s
                .ordering_triggers
                .iter()
                .map(|item| item.observation_copy(self, viewer))
                .collect(),
            optional_effect_discards: self.optional_effect_discards(),
            effect_discards: s
                .resolving
                .as_ref()
                .map(|resolution| {
                    [Player::P0, Player::P1]
                        .into_iter()
                        .filter(|&p| self.shares_information(viewer, p))
                        .flat_map(|p| resolution.selected_discards[p.index()].iter().copied())
                        .collect()
                })
                .unwrap_or_default(),
            attackers: if (owns_choice
                && matches!(
                    s.pending,
                    Pending::Attackers | Pending::Enlist { .. } | Pending::AttackExert { .. }
                ))
                || attack_payment
            {
                s.selected_attackers.iter().map(|a| a.card).collect()
            } else {
                s.attackers.iter().map(|a| a.card).collect()
            },
            attack_declarations: if (owns_choice
                && matches!(
                    s.pending,
                    Pending::Attackers | Pending::Enlist { .. } | Pending::AttackExert { .. }
                ))
                || attack_payment
            {
                s.selected_attackers.to_vec()
            } else {
                s.attackers.to_vec()
            },
            blocking: if (owns_choice && s.pending == Pending::Blockers) || block_payment {
                self.selected_blockers()
            } else {
                s.blocking.to_vec()
            },
            blocks: if (owns_choice && s.pending == Pending::Blockers) || block_payment {
                s.selected_blocks.to_vec()
            } else {
                s.blocks.to_vec()
            },
            damage_assigned: if owns_choice {
                s.hits.to_vec()
            } else {
                Vec::new()
            },
            damage_source: if owns_choice {
                s.damage_choices.last().map(|choice| choice.source.object)
            } else {
                None
            },
            damage_assignment: if owns_choice {
                self.damage_assignment_range()
            } else {
                None
            },
            outcome: s.outcome,
            manual_actions,
            actions,
        }
    }

    /// Bytes occupied by state structs plus initialized vector elements, excluding
    /// allocator overhead, spare capacity, snapshots, and static card definitions.
    pub fn state_bytes(&self) -> usize {
        let s = &self.state;
        std::mem::size_of::<State>()
            + s.search_chance.as_ref().map_or(0, |chance| chance.bytes())
            + s.dungeons.as_ref().map_or(0, |state| state.bytes())
            + s.activation_payment.as_ref().map_or(0, |payment| {
                std::mem::size_of::<activations::ActivationPayment>()
                    + payment.item.owned_bytes()
                    + match &payment.completion {
                        activations::ActivationPaymentCompletion::Crew(context, _) => {
                            context.contributors.len() * std::mem::size_of::<ObjectRef>()
                        }
                        activations::ActivationPaymentCompletion::Saddle(selected) => {
                            selected.len() * std::mem::size_of::<ObjectRef>()
                        }
                        _ => 0,
                    }
            })
            + s.outside_game.as_ref().map_or(0, |v| {
                std::mem::size_of::<OutsideGameState>()
                    + self.outside_entry_bytes()
                    + v.pools
                        .iter()
                        .map(|p| p.len() * std::mem::size_of::<Card>())
                        .sum::<usize>()
                    + v.known
                        .iter()
                        .map(|p| p.len() * std::mem::size_of::<u16>())
                        .sum::<usize>()
            })
            + s.players
                .iter()
                .filter(|p| p.other_player_counters.is_some())
                .count()
                * std::mem::size_of::<[u64; 4]>()
            + s.player_control.as_ref().map_or(0, |_| {
                std::mem::size_of::<player_control::PlayerControlState>()
            })
            + s.library_top
                .as_deref()
                .map_or(0, library_top::LibraryTopState::bytes)
            + s.cast_rollback.as_ref().map_or(0, |r| r.bytes())
            + self.mana_lot_bytes()
            + self.mana_announcement_bytes()
            + s.used_free_hand_permissions.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<ObjectRef>>()
                    + rows.len() * std::mem::size_of::<ObjectRef>()
            })
            + turn_schedule::owned_bytes(&s.turn_schedule)
            + s.turn_skips
                .as_ref()
                .map_or(0, |_| std::mem::size_of::<[u64; 2]>())
            + s.untap_skips
                .as_ref()
                .map_or(0, |_| std::mem::size_of::<[u64; 2]>())
            + s.combat_defender_types.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<(ObjectRef, u16)>>()
                    + rows.len() * std::mem::size_of::<(ObjectRef, u16)>()
            })
            + s.battle_combat_types.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<(ObjectRef, bool)>>()
                    + rows.len() * std::mem::size_of::<(ObjectRef, bool)>()
            })
            + s.battle_protectors.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<(ObjectRef, Player)>>()
                    + rows.len() * std::mem::size_of::<(ObjectRef, Player)>()
            })
            + s.zone_rules.as_ref().map_or(0, |r| r.bytes())
            + s.zone_reveals
                .as_ref()
                .map_or(0, |rows| rows.len() * std::mem::size_of::<ZoneRevealView>())
            + self.temporary_control_bytes()
            + self.control_bytes()
            + self_granted::owned_bytes(&s.self_granted_abilities)
            + self.temporary_ability_bytes()
            + exhaust::grant_use_bytes(&s.granted_exhaust_uses)
            + self.suspected_bytes()
            + self.state.solved_cases.as_ref().map_or(0, |v| {
                std::mem::size_of::<Vec<ObjectRef>>() + v.len() * std::mem::size_of::<ObjectRef>()
            })
            + self.death_exile_bytes()
            + self.mobilize_bytes()
            + self.earthbend_bytes()
            + self.return_links_bytes()
            + std::mem::size_of::<Vec<ObjectRef>>()
            + s.combat_rules.as_ref().map_or(0, |r| r.owned_bytes())
            + s.attacked_this_turn.len() * std::mem::size_of::<ObjectRef>()
            + s.saddle_history
                .iter()
                .map(saddle::SaddleHistory::owned_bytes)
                .sum::<usize>()
            + s.saddle_payment.as_ref().map_or(0, |f| {
                std::mem::size_of::<saddle::SaddlePayment>()
                    + f.selected.len() * std::mem::size_of::<ObjectRef>()
            })
            + 2 * std::mem::size_of::<Vec<CardId>>()
            + s.objects.owned_bytes()
            + s.linked_choices.as_ref().map_or(0, |c| c.bytes())
            + cast_entry_counters::owned_bytes(&s.cast_entry_counters)
            + s.adapt_counter_overrides.as_ref().map_or(0, |objects| {
                std::mem::size_of::<legality_work::Rows<ObjectRef>>()
                    + objects.len() * std::mem::size_of::<ObjectRef>()
            })
            + counter_placement_history::owned_bytes(&s.counter_placement_history)
            + s.first_counter_kind_events.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<(ObjectRef, CounterKind)>>()
                    + rows.len() * std::mem::size_of::<(ObjectRef, CounterKind)>()
            })
            + live_counters::owned_bytes(&s.named_counters)
            + entry_choices::owned_bytes(&s.entry_values)
            + s.noted_life.as_ref().map_or(0, |notes| {
                std::mem::size_of::<Vec<(ObjectRef, i128)>>()
                    + notes.capacity() * std::mem::size_of::<(ObjectRef, i128)>()
            })
            + power_up::owned_bytes(&s.power_up_uses)
            + exert::owned_bytes(&s.exertions)
            + tap_history::owned_bytes(&s.tap_history)
            + s.entered_this_turn.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<EntryTurnFact>>()
                    + rows.len() * std::mem::size_of::<EntryTurnFact>()
                    + rows
                        .iter()
                        .map(|entry| entry.creature_types.owned_bytes())
                        .sum::<usize>()
            })
            + s.entered_creature_types
                .as_ref()
                .map_or(0, |rows| std::mem::size_of_val(&**rows))
            + s.creature_entry_history.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<CreatureEntryHistoryView>>()
                    + rows.len() * std::mem::size_of::<CreatureEntryHistoryView>()
            })
            + s.pending.owned_bytes()
            + ability_resolutions::owned_bytes(&s.ability_resolutions)
            + s.activation_ordinals.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<ActivationOrdinalView>>()
                    + rows.len() * std::mem::size_of::<ActivationOrdinalView>()
            })
            + copies::owned_bytes(&s.copy_recipes)
            + temporary_copy::owned_bytes(&s.temporary_copies)
            + copy_grant_origins::owned_bytes(&s.copy_grant_origins)
            + s.mayhem_discards.as_ref().map_or(0, |r| {
                std::mem::size_of::<Vec<ObjectRef>>() + r.len() * std::mem::size_of::<ObjectRef>()
            })
            + s.graveyard_entries.as_ref().map_or(0, |r| {
                std::mem::size_of::<Vec<ObjectRef>>() + r.len() * std::mem::size_of::<ObjectRef>()
            })
            + s.combat_graveyard_entries.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<ObjectRef>>()
                    + rows.len() * std::mem::size_of::<ObjectRef>()
            })
            + s.battlefield_graveyard_entries.as_ref().map_or(0, |r| {
                std::mem::size_of::<Vec<ObjectRef>>() + r.len() * std::mem::size_of::<ObjectRef>()
            })
            + copy_characteristics::cull_bytes(&s.nightmare_cull)
            + stack_copies::owned_bytes(&s.stack_copy_data)
            + suspend::owned_bytes(&s.suspend)
            + s.turn_event_history
                .as_ref()
                .map_or(0, |history| history.owned_bytes())
            + declared_attack_history::owned_bytes(&s.declared_attack_history)
            + s.delayed_target_events
                .as_ref()
                .map_or(0, |rows| delayed_target_events::owned_bytes(rows))
            + s.delayed_artifact_copies.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<SpellView>>()
                    + rows
                        .iter()
                        .map(|row| std::mem::size_of::<SpellView>() + row.owned_bytes())
                        .sum::<usize>()
            })
            + s.delayed_opponent_attack_until_next_turn
                .as_ref()
                .map_or(0, |rows| {
                    std::mem::size_of::<Vec<SpellView>>()
                        + rows
                            .iter()
                            .map(|row| std::mem::size_of::<SpellView>() + row.owned_bytes())
                            .sum::<usize>()
                })
            + s.delayed_attack_this_turn.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<SpellView>>()
                    + rows
                        .iter()
                        .map(|row| std::mem::size_of::<SpellView>() + row.owned_bytes())
                        .sum::<usize>()
            })
            + s.delayed_main_mana.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<SpellView>>()
                    + rows
                        .iter()
                        .map(|row| std::mem::size_of::<SpellView>() + row.owned_bytes())
                        .sum::<usize>()
            })
            + s.delayed_upkeep_tokens.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<SpellView>>()
                    + rows
                        .iter()
                        .map(|row| std::mem::size_of::<SpellView>() + row.owned_bytes())
                        .sum::<usize>()
            })
            + paradigm::owned_bytes(&s.paradigm)
            + faces::owned_bytes(&s.face_changes)
            + s.transform_choices
                .as_ref()
                .map_or(0, |batch| batch.owned_bytes())
            + modal_history::owned_bytes(&s.modal_history)
            + s.cycling_history.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<CyclingHistoryView>>()
                    + rows.len() * std::mem::size_of::<CyclingHistoryView>()
            })
            + turn_cast_grants::owned_bytes(&s.turn_cast_grants)
            + s.uncounterable_spell_ids.as_ref().map_or(0, |ids| {
                std::mem::size_of::<Vec<u64>>() + ids.len() * std::mem::size_of::<u64>()
            })
            + cast_permissions::owned_bytes(&s.graveyard_cast_permissions)
            + embalm::owned_bytes(&s.embalm_abilities)
            + s.resolution_free_casts.as_ref().map_or(0, |f| {
                std::mem::size_of::<ResolutionFreeCasts>()
                    + f.remaining.len() * std::mem::size_of::<ObjectRef>()
            })
            + s.graveyard_type_uses.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<GraveyardTypeUse>>()
                    + rows.len() * std::mem::size_of::<GraveyardTypeUse>()
            })
            + s.source_play_uses.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<SourcePlayUse>>()
                    + rows.len() * std::mem::size_of::<SourcePlayUse>()
            })
            + s.outside_play.as_ref().map_or(0, |_| {
                std::mem::size_of::<source_permissions::OutsidePlay>()
            })
            + s.exiled_copy_grants.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<ExiledCopyGrant>>()
                    + rows.len() * std::mem::size_of::<ExiledCopyGrant>()
            })
            + s.announcing
                .as_ref()
                .and_then(|a| a.activation_reductions.as_ref())
                .map_or(0, |r| r.bytes())
            + s.announcing.as_ref().map_or(0, |a| {
                a.counter_payment.owned_bytes()
                    + a.foretold_face.as_ref().map_or(0, |cost| cost.bytes())
                    + a.spell_order_costs
                        .as_deref()
                        .map_or(0, std::mem::size_of_val)
                    + a.mana_output.as_ref().map_or(0, |o| o.bytes())
                    + a.activation_choice.as_ref().map_or(0, |_| {
                        std::mem::size_of::<targeting::ActivationCostChoice>()
                    })
                    + a.limited_cast_permission
                        .as_ref()
                        .map_or(0, |_| std::mem::size_of::<LimitedCastPermission>())
            })
            + s.combat_payment.as_ref().map_or(0, |p| p.bytes())
            + s.exile_links.len() * std::mem::size_of::<ExileLink>()
            + s.exile_permissions.len() * std::mem::size_of::<ExilePlayPermission>()
            + s.borrowed_uses.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<borrowed_activations::Use>>()
                    + rows.len() * std::mem::size_of::<borrowed_activations::Use>()
            })
            + graveyard_borrowing::owned_bytes(&s.graveyard_borrowing)
            + s.borrowed_slots.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<borrowed_activations::SlotRow>>()
                    + rows.len() * std::mem::size_of::<borrowed_activations::SlotRow>()
            })
            + s.borrowed_links.as_ref().map_or(0, |links| {
                std::mem::size_of::<Vec<borrowed_activations::Link>>()
                    + links.len() * std::mem::size_of::<borrowed_activations::Link>()
            })
            + s.hand_play_bans.as_ref().map_or(0, |bans| {
                std::mem::size_of::<Vec<Player>>() + bans.len() * std::mem::size_of::<Player>()
            })
            + ability_target_events::owned_bytes(&s.ability_target_sources)
            + expend::owned_bytes(&s.expend_sources)
            + bending::owned_bytes(&s.bend_sources)
            + bending::owned_bytes(&s.bound_sources)
            + miracle::owned_bytes(&s.miracle)
            + copied_triggers::owned_bytes(&s.copied_trigger_groups)
            + s.last_dice_roll
                .as_deref()
                .map_or(0, DiceRollView::owned_bytes)
            + prepared::owned_bytes(&s.preparations)
            + s.adventures.as_ref().map_or(0, |p| p.bytes())
            + s.plot.as_ref().map_or(0, |p| p.bytes())
            + s.crew.as_ref().map_or(0, |c| c.bytes())
            + s.warp.as_ref().map_or(0, |w| w.bytes())
            + s.triggered_this_turn.len() * std::mem::size_of::<TriggerUse>()
            + s.counted_resolutions.as_ref().map_or(0, |rows| {
                rows.len() * std::mem::size_of::<AbilityResolutionCount>()
            })
            + turn_facts::creature_type_cast_bytes(&s.creature_type_casts)
            + s.replacements.as_ref().map_or(0, |f| f.bytes())
            + s.roles.as_ref().map_or(0, |r| r.bytes())
            + s.trigger_multiplicity.as_ref().map_or(0, |r| r.bytes())
            + s.hand_size.as_ref().map_or(0, |r| r.bytes())
            + s.sba_batch.as_ref().map(|batch| batch.bytes()).unwrap_or(0)
            + s.entry_batch
                .as_ref()
                .map(|batch| batch.bytes())
                .unwrap_or(0)
            + s.library_movements.as_deref().map_or(0, |history| {
                std::mem::size_of_val(history)
                    + history.attackers.as_ref().map_or(0, SharedVec::len)
                        * std::mem::size_of::<(ObjectRef, LibraryDestination)>()
            })
            + s.known_hand.len() * std::mem::size_of::<ObjectRef>()
            + s.explore_data.as_ref().map_or(0, |d| d.bytes())
            + s.manifest.as_ref().map_or(0, |d| d.bytes())
            + s.room_state
                .as_deref()
                .map_or(0, rooms::RoomState::owned_bytes)
            + s.evidence_data.as_ref().map_or(0, |d| d.bytes())
            + s.token_replacement_sources.owned_bytes()
            + s.discard_sources.owned_bytes()
            + s.scry_sources.owned_bytes()
            + s.renown_sources.owned_bytes()
            + s.investigate_sources.owned_bytes()
            + s.entry_observers.owned_bytes()
            + (s.free_tokens.len()
                + s.static_sources.len()
                + s.cast_sources.len()
                + s.attack_sources.len()
                + s.tap_sources.len()
                + s.damage_sources.len()
                + s.draw_sources.len()
                + s.cleanup_discards.len()
                + s.step_sources.len()
                + s.life_sources.len()
                + s.counter_sources.len()
                + s.death_sources.len()
                + s.attachment_sources.len())
                * std::mem::size_of::<CardId>()
            + s.players
                .iter()
                .map(|p| p.library.len() * std::mem::size_of::<CardId>())
                .sum::<usize>()
            + s.activation_observers.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<CardId>>() + rows.len() * std::mem::size_of::<CardId>()
            })
            + std::mem::size_of::<Vec<SpellView>>()
            + (s.stack.len() + s.pending_triggers.len() + s.ordering_triggers.len())
                * std::mem::size_of::<SpellView>()
            + s.resolving
                .as_ref()
                .map(|resolution| {
                    resolution
                        .target_counter_removal
                        .as_ref()
                        .map_or(0, |choice| choice.owned_bytes())
                        + resolution
                            .sacrificed_power
                            .as_ref()
                            .map_or(0, |_| std::mem::size_of::<i128>())
                        + resolution
                            .exiled_type_replacements
                            .as_deref()
                            .map_or(0, exiled_type_replacements::Replacements::bytes)
                        + resolution.facts.as_deref().map_or(0, |facts| {
                            std::mem::size_of_val(facts)
                                + facts.excess.as_deref().map_or(0, std::mem::size_of_val)
                                + std::mem::size_of_val(facts.targets.as_slice())
                                + facts
                                    .creature_destruction_power
                                    .as_ref()
                                    .map_or(0, |capture| {
                                        std::mem::size_of::<programs::CreatureDestructionPower>()
                                            + std::mem::size_of_val(capture.cohort.as_slice())
                                    })
                                + facts.remembered_counter_distribution.as_ref().map_or(
                                    0,
                                    color_sequences::RememberedCounterDistribution::owned_bytes,
                                )
                                + facts
                                    .damage
                                    .as_ref()
                                    .and_then(|damage| damage.permanents.as_ref())
                                    .map_or(0, |cards| {
                                        cards.len() * std::mem::size_of::<ObjectRef>()
                                    })
                                + facts
                                    .revealed_library_life
                                    .as_ref()
                                    .map_or(0, |frame| frame.bytes())
                                + facts
                                    .revealed_library_batch
                                    .as_ref()
                                    .map_or(0, |remainder| {
                                        std::mem::size_of::<Vec<ObjectRef>>()
                                            + std::mem::size_of_val(remainder.cards())
                                    })
                        })
                        + resolution.power_difference.as_ref().map_or(0, |effect| {
                            std::mem::size_of::<effect_choices::PowerDifferenceView>()
                                + std::mem::size_of_val(&*effect.recipients)
                        })
                        + resolution
                            .blight_copy
                            .as_ref()
                            .map_or(0, |_| std::mem::size_of::<CopyRecipe>())
                        + resolution.linked_copy.as_ref().map_or(0, |_| {
                            std::mem::size_of::<linked_copies::LinkedCopyCapture>()
                        })
                        + resolution
                            .cascade
                            .as_ref()
                            .map_or(0, |row| row.owned_bytes())
                        + resolution
                            .explore
                            .as_ref()
                            .map_or(0, |_| std::mem::size_of::<explore::ExploreSequence>())
                        + resolution
                            .manifest_sequence
                            .as_ref()
                            .map_or(0, |sequence| sequence.owned_bytes())
                        + resolution
                            .exile_continuation
                            .as_deref()
                            .map_or(0, return_links::ExileContinuation::owned_bytes)
                        + resolution
                            .milled_selection
                            .as_ref()
                            .map_or(0, |f| f.bytes())
                        + resolution
                            .exile_name_search
                            .as_deref()
                            .map_or(0, std::mem::size_of_val)
                        + resolution
                            .optional_searches
                            .as_ref()
                            .map_or(0, |_| std::mem::size_of::<search::OptionalSearchSequence>())
                        + resolution
                            .color_sequence
                            .as_ref()
                            .map_or(0, |f| f.owned_bytes())
                        + resolution
                            .simultaneous_scry
                            .as_deref()
                            .map_or(0, std::mem::size_of_val)
                        + resolution.target_library.as_ref().map_or(0, |f| f.bytes())
                        + resolution.forage.as_ref().map_or(0, |f| f.bytes())
                        + resolution
                            .repeated_life_choice
                            .as_deref()
                            .map_or(0, std::mem::size_of_val)
                        + resolution.evidence.as_ref().map_or(0, |f| f.bytes())
                        + resolution.connive.as_ref().map_or(0, |c| c.bytes())
                        + resolution.proliferate.as_ref().map_or(0, |p| p.bytes())
                        + resolution.mana_payment.as_ref().map_or(0, |p| p.bytes())
                        + resolution.milled.len() * std::mem::size_of::<ObjectRef>()
                        + resolution.linked_owner_casts.as_deref().map_or(0, |batch| {
                            std::mem::size_of_val(batch)
                                + batch.1.len() * std::mem::size_of::<ObjectRef>()
                        })
                        + resolution
                            .remembered_resolution_casts
                            .as_ref()
                            .map_or(0, |rows| {
                                std::mem::size_of::<Vec<u64>>()
                                    + rows.len() * std::mem::size_of::<u64>()
                            })
                        + resolution.remembered_objects.as_ref().map_or(0, |rows| {
                            std::mem::size_of::<Vec<ObjectRef>>()
                                + rows.len() * std::mem::size_of::<ObjectRef>()
                        })
                        + resolution
                            .remembered_copy_recipes
                            .as_ref()
                            .map_or(0, |rows| {
                                std::mem::size_of::<Vec<CopyRecipe>>()
                                    + rows.len() * std::mem::size_of::<CopyRecipe>()
                            })
                        + resolution
                            .choice
                            .as_ref()
                            .map(|choice| choice.bytes())
                            .unwrap_or(0)
                        + resolution
                            .search
                            .as_ref()
                            .map(|choice| {
                                std::mem::size_of::<search::SearchChoice>()
                                    + (choice.selected.len()
                                        + choice
                                            .distributed
                                            .as_ref()
                                            .map_or(0, legality_work::Rows::len))
                                        * std::mem::size_of::<CardId>()
                                    + choice
                                        .partition_cohort
                                        .as_deref()
                                        .map_or(0, std::mem::size_of_val)
                            })
                            .unwrap_or(0)
                        + resolution
                            .library_search_window
                            .as_deref()
                            .map_or(0, std::mem::size_of_val)
                        + resolution
                            .search_result
                            .as_ref()
                            .map_or(0, |result| result.owned_bytes())
                        + resolution
                            .library
                            .as_ref()
                            .map_or(0, |choice| choice.owned_bytes())
                        + resolution.selection.as_ref().map_or(0, |f| f.bytes())
                        + resolution
                            .return_attachment
                            .as_ref()
                            .map_or(0, |frame| frame.owned_bytes())
                        + resolution
                            .selected_discards
                            .iter()
                            .map(legality_work::Rows::len)
                            .sum::<usize>()
                            * std::mem::size_of::<CardId>()
                })
                .unwrap_or(0)
            + s.announcing.as_ref().map_or(0, |a| {
                casualty::bytes(&a.casualty)
                    + conspire::bytes(&a.conspire)
                    + a.cast_costs.as_ref().map_or(0, |c| c.bytes())
                    + a.defiler_selection.as_ref().map_or(0, |cost| cost.bytes())
            })
            + s.announcing
                .as_ref()
                .and_then(|a| a.convoke.as_ref())
                .map_or(0, |f| f.bytes())
            + s.announcing
                .as_ref()
                .and_then(|a| a.evidence.as_ref())
                .map_or(0, |e| e.bytes())
            + s.announcing
                .as_ref()
                .and_then(|a| a.forage.as_ref())
                .map_or(0, |f| f.bytes())
            + s.announcing
                .as_ref()
                .and_then(|a| a.additional_group.as_ref())
                .map_or(0, |v| {
                    std::mem::size_of::<Vec<ObjectRef>>()
                        + v.len() * std::mem::size_of::<ObjectRef>()
                })
            + s.announcing
                .as_ref()
                .and_then(|a| a.creature_counter_cost.as_ref())
                .map_or(0, |v| {
                    std::mem::size_of::<Vec<(ObjectRef, CounterKind)>>()
                        + v.len() * std::mem::size_of::<(ObjectRef, CounterKind)>()
                })
            + s.stack
                .iter()
                .chain(&s.pending_triggers)
                .chain(&s.ordering_triggers)
                .chain(s.resolving.iter().map(|resolution| &resolution.item))
                .chain(s.announcing.iter().map(|announcement| &announcement.item))
                .map(SpellView::owned_bytes)
                .sum::<usize>()
            + s.attackers.len() * std::mem::size_of::<Attacker>()
            + s.blocking.len() * std::mem::size_of::<CardId>()
            + s.blocks.len() * std::mem::size_of::<(CardId, CardId)>()
            + s.selected_attackers.len() * std::mem::size_of::<Attacker>()
            + s.attack_enlist
                .as_ref()
                .map_or(0, |enlist| enlist.owned_bytes())
            + s.attack_exert
                .as_ref()
                .map_or(0, |exert| exert.owned_bytes())
            + s.selected_blocks.len() * std::mem::size_of::<(CardId, CardId)>()
            + s.hits.len() * std::mem::size_of::<DamageEvent>()
            + s.permanent_damage_history.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<event_counter_core::PermanentDamageRecord>>()
                    + rows.len() * std::mem::size_of::<event_counter_core::PermanentDamageRecord>()
            })
            + s.first_strikers.len() * std::mem::size_of::<CardId>()
            + s.damage_choices.len() * std::mem::size_of::<DamageChoice>()
            + s.damage_choices
                .iter()
                .map(|d| d.recipients.len() * std::mem::size_of::<DamageRecipient>())
                .sum::<usize>()
    }
}

#[doc(hidden)]
#[path = "engine_equipment.rs"]
pub mod equipment;

#[path = "engine_entry_choices.rs"]
pub mod entry_choices;
#[doc(hidden)]
#[path = "engine_entry_counter_events.rs"]
pub mod entry_counter_events;
#[path = "engine_entry_modes.rs"]
pub mod entry_modes;
pub use entry_choices::EntryChoiceView;

#[doc(hidden)]
#[path = "engine_death_entries.rs"]
pub mod death_entries;
#[doc(hidden)]
#[path = "engine_entries.rs"]
pub mod entries;
#[doc(hidden)]
#[path = "engine_entry_tap.rs"]
pub mod entry_tap;
pub use entries::{
    AuraAttachmentView, AuraEntryView, AuraPlayerAttachmentView, EntryLifeSelection, EntryLifeView,
    EntryTimestampObjectView, EntryTimestampView,
};
pub use entry_tap::{EntryTapEffect, EntryTapKind, EntryTapView};

pub use resolution_mana::{ResolutionCostView, ResolutionPaymentView, StackPaymentView};

pub use discard_events::{CyclingHistoryView, DiscardTriggerView};

pub use draw_events::DrawTriggerView;

pub use connive::{ConniveChoiceView, ConniverView};

#[doc(hidden)]
#[path = "engine_emblems.rs"]
pub mod emblems;

#[doc(hidden)]
#[path = "engine_granted_abilities.rs"]
pub mod granted_abilities;

#[doc(hidden)]
#[path = "engine_death_exile.rs"]
pub mod death_exile;
pub use death_exile::ExileDeathReplacementView;

#[doc(hidden)]
#[path = "engine_backup.rs"]
pub mod backup;
#[doc(hidden)]
#[path = "engine_temporary_abilities.rs"]
pub mod temporary_abilities;
pub use temporary_abilities::TemporaryAbilityView;

#[doc(hidden)]
#[path = "engine_case.rs"]
pub mod case;
#[doc(hidden)]
#[path = "engine_suspect.rs"]
pub mod suspect;

#[doc(hidden)]
#[path = "engine_zone_effects.rs"]
pub mod zone_effects;
pub use zone_effects::{NextTurnControlExpiry, TemporaryControlView};

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    fn no_maximum_hand_size(&self, player: Player) -> bool {
        self.maximum_hand_size(player).is_none()
    }
    /// Shared by ordinary plays and explicit instructions to play a card
    /// during resolution. Timing and permission to use a zone are separate.
    fn land_play_available(&self, player: Player) -> bool {
        ability_evaluation::land_play_available(self, player, || {
            !cast_origins::has_fragment(self, player, |fragment| {
                matches!(
                    fragment,
                    crate::cards::StaticAbilityFragment::ControllerLandPlaysProhibited
                )
            }) && (!self.state.land_played
                || self
                    .count_continuous_land_plays(player)
                    .checked_add(self.state.players[player.index()].extra_land_plays_granted)
                    .capacity("land allowance exhausted")
                    > self.state.continuous_land_plays_used)
        })
    }

    fn count_continuous_land_plays(&self, player: Player) -> u64 {
        legality_work::relation_reads(self.state.static_sources.len());
        let printed: u64 = self.state
            .static_sources
            .iter()
            .map(|&id| {
                let source = &self.state.objects[id as usize];
                source.card.static_fragments().filter_map(|f| match f {
                        crate::cards::StaticAbilityFragment::AdditionalLandPlaysForEachPlayer(n)
                            if source.zone == Zone::Battlefield && self.continuous_fragment_available(id, |x| {
                                matches!(x, crate::cards::StaticAbilityFragment::AdditionalLandPlaysForEachPlayer(_))
                            }) =>
                        {
                            Some(u64::from(*n))
                        }
                        crate::cards::StaticAbilityFragment::AdditionalLandPlays(n)
                            if source.controller == player && self.continuous_fragment_available(id, |x| {
                                matches!(
                                    x,
                                    crate::cards::StaticAbilityFragment::AdditionalLandPlays(_)
                                )
                            }) =>
                        {
                            Some(u64::from(*n))
                        }
                        crate::cards::StaticAbilityFragment::ConditionalAdditionalLandPlays {
                            condition,
                            amount,
                        } if source.controller == player && self.continuous_fragment_available(id, |candidate| {
                            matches!(candidate,
                                crate::cards::StaticAbilityFragment::ConditionalAdditionalLandPlays {
                                    condition: candidate_condition,
                                    amount: candidate_amount,
                                } if candidate_condition == condition && candidate_amount == amount)
                        })
                            && self.stat_value(*condition, self.object_ref(id), player) != 0 =>
                        {
                            Some(u64::from(*amount))
                        }
                        _ => None,
                    })
                    .sum::<u64>()
            })
            .sum();
        let Some(rows) = self.state.self_granted_abilities.as_deref() else {
            return printed;
        };
        if !rows.iter().any(|row| {
            matches!(
                row.kind,
                self_granted::SelfGrantedAbilityKind::AdditionalLandPlays(_)
            )
        }) {
            return printed;
        }
        let query = self.characteristic_query();
        let granted: u64 = rows
            .iter()
            .filter_map(|row| {
                let self_granted::SelfGrantedAbilityKind::AdditionalLandPlays(amount) = row.kind
                else {
                    return None;
                };
                let object = &self.state.objects[row.recipient.card as usize];
                (object.zone == Zone::Battlefield
                    && self.object_ref(row.recipient.card) == row.recipient
                    && object.controller == player
                    && row.expires_turn.is_none_or(|turn| turn == self.state.turn)
                    && query.self_grant_available(row.recipient, row.timestamp))
                .then_some(u64::from(amount))
            })
            .sum();
        printed
            .checked_add(granted)
            .capacity("land play allowance exhausted")
    }
}

#[doc(hidden)]
#[path = "engine_card_quantities.rs"]
pub mod card_quantities;
pub use card_quantities::SourceCounterQuantityView;
pub use event_objects::{CreatureComparisonFacts, EventObjectFacts, EventObjectView};
pub use source_quantities::SourceQuantityView;
#[doc(hidden)]
#[path = "engine_cast_entry_counters.rs"]
pub mod cast_entry_counters;
#[doc(hidden)]
#[path = "engine_event_objects.rs"]
pub mod event_objects;
#[doc(hidden)]
#[path = "engine_source_quantities.rs"]
pub mod source_quantities;
pub use cast_entry_counters::CastEntryCounterView;
#[doc(hidden)]
#[path = "engine_counter_placement_history.rs"]
pub mod counter_placement_history;
pub use counter_placement_history::CounterPlacementHistoryView;

pub use search::OptionalSearchSequence;
#[doc(hidden)]
#[path = "engine_event_counter_core.rs"]
pub mod event_counter_core;
pub use event_counter_core::{
    CreatureDamageHistoryView, PermanentDamageHistoryView, PlayerDamageHistoryView,
};

#[doc(hidden)]
#[path = "engine_continuous_control.rs"]
pub mod continuous_control;

#[doc(hidden)]
#[path = "engine_attachment_death.rs"]
pub mod attachment_death;

#[doc(hidden)]
#[path = "engine_sos_graveyard.rs"]
pub mod sos_graveyard;

#[doc(hidden)]
#[path = "engine_cast_rollback.rs"]
pub mod cast_rollback;

#[doc(hidden)]
#[path = "engine_tap_history.rs"]
pub mod tap_history;

#[doc(hidden)]
#[path = "engine_hand_size.rs"]
pub mod hand_size;
pub use hand_size::{
    HandSizeReductionView, HandSizeSourceView, HandSizeTimelineView, LinkedHandSizeView,
};

#[doc(hidden)]
#[path = "engine_cast_symbol_quantities.rs"]
pub mod cast_symbol_quantities;

#[doc(hidden)]
#[path = "engine_library_top.rs"]
pub mod library_top;
use library_top::LibraryTopCost;
pub use library_top::{LibraryRevealEvent, LibraryTopCastPermission, LibraryTopCastUse};

#[doc(hidden)]
#[path = "engine_graveyard_symbol_cost.rs"]
pub mod graveyard_symbol_cost;

#[doc(hidden)]
#[path = "engine_battlefield_departures.rs"]
mod battlefield_departures;
pub use battlefield_departures::ChosenCreatureLinkView;

#[doc(hidden)]
#[path = "engine_death_return.rs"]
pub mod death_return;

#[doc(hidden)]
#[path = "engine_attacking_exile.rs"]
pub mod attacking_exile;

#[doc(hidden)]
#[path = "engine_mayhem.rs"]
pub mod mayhem;

#[doc(hidden)]
#[path = "engine_jump_start.rs"]
mod jump_start;

#[path = "engine_escape.rs"]
mod escape;
