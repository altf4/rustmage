//! Trusted decision coverage for game simulators and rule fixtures.

use super::{Game, Pending};
use serde::Serialize;

// Name every field so adding a payload or a variant forces a coverage review.
// The rules reconstruct each payload by replay. No private fields are exported.
macro_rules! decision_kinds {
    ($($kind:ident($($field:tt),*),)+) => {
        /// Which rules decision is pending, without its payload.
        ///
        /// This is a trusted diagnostic. Even the kind of a private choice can
        /// reveal information, so keep it out of player observations and evidence.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Ord, PartialOrd, Serialize)]
        pub enum DecisionKind {
            $($kind,)+
        }

        impl DecisionKind {
            /// Every nonterminal decision kind, in engine declaration order.
            pub const ALL: &'static [Self] = &[$(Self::$kind,)+];
        }

        impl Game {
            /// Identify the current decision for trusted coverage checks.
            /// Terminal games have no decision.
            pub fn decision_kind(&self) -> Option<DecisionKind> {
                match &self.state.pending {
                    $(Pending::$kind { $($field: _,)* } => Some(DecisionKind::$kind),)+
                    Pending::Terminal => None,
                }
            }
        }
    };
}

decision_kinds! {
    CompanionChoice(player, minimum),
    CompanionPayment(player),
    Dungeon(player, choices),
    DungeonRoom(player),
    AsTransform(player),
    OutsideSourcePlay(player),
    UntapStepChoice(0),
    Proliferate(player),
    EntryBatchCopy(player),
    TargetCounterRemoval(player),
    AttackPayment(player),
    Enlist(player),
    BlockPayment(player),
    SourceCounterAmount(player),
    ManaRollback(player),
    LinkedChoice(player),
    MiracleReveal(player),
    ResolutionCasts(player),
    ResolutionX(player),
    TargetAmount(player),
    ZoneReplacement(player),
    LifeLossReplacement(player),
    LifeGainReplacement(player),
    ManaExpiryReplacement(player),
    MeldOrdering(player),
    MergeOrdering(player),
    MutationPlacement(choice),
    Retarget(player),
    SpellCopyOrder(player),
    ManaLotSpend(player),
    Replacement(player),
    CreatedToken(player),
    CopiedSagaLore(player),
    Endure(player, source, amount, token, sampled_size),
    PlotX(player),
    PlotPayment(player),
    FaceUpPayment(player),
    RoomUnlockPayment(player),
    RoomChoice(player),
    Improvise(player),
    Delve(player),
    Waterbend(player),
    CreatureTapPayment(player),
    Convoke(player),
    Harmonize(player),
    EvidenceIntent(player),
    Evidence(player),
    Mobilize(player),
    BlightIntent(player),
    BlightPayment(player),
    SneakReturnCost(player),
    WebSlingingReturnCost(player),
    BeamMeUpReturnCost(player),
    TeamworkIntent(player),
    TeamworkPayment(player),
    Saddle(player),
    Crew(player),
    Explore(player),
    Manifest(player),
    TargetLibrary(player),
    ManaValueParity(player),
    LinkedExile(player),
    DamageSource(player),
    ForageMethod(player),
    Forage(player),
    Casualty(player),
    BeholdType(player),
    Conspire(player),
    ConspirePayment(player, instance),
    CastCosts(player),
    CasualtyPayment(player, instance),
    Bargain(player),
    X(player),
    Kicker(player),
    Defiler(player),
    WaterbendCost(player),
    LibraryCastPermission(player),
    Gift(player),
    Offspring(player),
    SpellCost(player),
    ActivationCost(player),
    ConniveOrder(player),
    ResolutionMana(player),
    ResolutionLife(player),
    MilledSelection(player),
    HandCardChoice(player),
    RevealedDiscard(player, victim, excluded_kinds, minimum, maximum),
    RecoverMilled(player, filter),
    EntryTimestamp(player),
    EntryReplacementEntrant(player),
    EntryReplacement(player),
    EntryCopy(player),
    EntryExile(player),
    EntryDevour(player),
    EntryRiot(player),
    EntryValue(player),
    EntryAttackingDefender(player),
    LandCardName(player),
    CardName(player, kind),
    EntryLife(player),
    EntryBehold(player),
    CastBehold(player),
    BeholdCost(player),
    AuraEntry(player),
    OpeningHand(player, eligible),
    OptionalSearch(0),
    Mulligan(0),
    Bottom(player, remaining),
    Priority(),
    Role(player),
    Legend(player),
    EquipmentAttachment(player),
    EffectLibrarySelection(player),
    EffectLibrary(player),
    SurveilIncrease(player),
    EffectSearch(player),
    CreatureTypeChoice(player),
    HandLibrarySearch(player),
    LibraryGraveyardSearch(player),
    EffectMana(player, production, recipients),
    Targets(player),
    Modes(player),
    AdditionalCost(player),
    PayCosts(player),
    OrderTriggers(player),
    EffectOptional(player, skip_to),
    TokenChoice(player, tokens),
    ResolutionCardType(player),
    ResolutionColor(player),
    ResolutionColors(player),
    ResolutionBasicLandType(player),
    ResolutionPermanentType(player),
    SacrificeNumber(player, minimum, maximum),
    RevealedLinkedPlay(player, source, object),
    PowerThreshold(player, minimum, maximum),
    KeywordChoice(player, recipients, choices),
    SourceCounterKind(player, source, choices),
    TargetCounterKindToPut(player, target, choice),
    AdjustTargetCounters(player, target, choices),
    EntrantCounterKind(player, object, kinds),
    TargetExistingCounterKindToPut(player, target),
    EffectChoice(player),
    HandDefender(player),
    EffectDiscard(player, remaining),
    OutsideGameChoice(player),
    LegendarySplitSearch(player),
    OutsideEntryReplacement(player),
    Attackers(),
    Blockers(),
    Damage(),
    Discard(),
}
