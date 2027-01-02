//! Value types and JSON representation of player actions.
//! Legal action generation and state-dependent validation live in rustmage-core.
use rustmage_card_types::cards::{
    ChoiceColor, CounterKind, Counters, EntryChoiceValue, Mana, ManaCost, PlayerCounterKind,
    PlayerCounters, RoomDoor, SearchDestination,
};
use rustmage_card_types::engine::{CardId, ManaValueParity, ObjectRef, Player, RoomChange};
use rustmage_card_types::{Card, CardName, PermanentType, cards};
use serde::{Deserialize, Serialize};
use std::num::NonZeroU32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Target {
    Player(Player),
    Card(CardId),
    Spell(CardId),
    /// Exact identity of a spell copy or ability on the stack.
    Stack(u64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CastFace {
    Normal,
    Adventure,
    Omen,
    Back,
    RoomLeft,
    RoomRight,
    SplitLeft,
    SplitRight,
    Fused,
    Prototype,
    /// An Aura spell, available only by choosing the bestow alternative.
    Bestow,
}

#[doc(hidden)]
impl CastFace {
    pub fn choices(card: Card) -> impl Iterator<Item = Self> {
        let faces: &[Self] = if card.room().is_some() {
            &[Self::RoomLeft, Self::RoomRight]
        } else if card.split_faces().is_some() {
            &[Self::SplitLeft, Self::SplitRight]
        } else if card.prototype().is_some() {
            &[Self::Normal, Self::Prototype]
        } else {
            &[Self::Normal, Self::Adventure, Self::Omen, Self::Back]
        };
        faces.iter().copied()
    }

    /// Include bestow only for routes that permit payment of an alternative
    /// cost. Restrictions on the proposed spell see the Aura characteristics.
    pub fn paid_choices(card: Card) -> impl Iterator<Item = Self> {
        Self::choices(card).chain(card.bestow().map(|_| Self::Bestow))
    }

    pub fn definition(self, card: Card) -> Option<Card> {
        match self {
            Self::Normal => (card.room().is_none() && card.split_faces().is_none()).then_some(card),
            Self::Prototype => card.prototype(),
            Self::Bestow => Some(card.bestow()?.0),
            Self::Adventure => card.adventure_spell(),
            Self::Omen => card.omen_spell(),
            Self::Back => card.back_face(),
            Self::RoomLeft => Some(card.room()?.halves[RoomDoor::Left.index()]),
            Self::RoomRight => Some(card.room()?.halves[RoomDoor::Right.index()]),
            Self::SplitLeft => Some(card.split_faces()?[0]),
            Self::SplitRight => Some(card.split_faces()?[1]),
            Self::Fused => card.fuse_faces().map(|_| card),
        }
    }

    pub const fn from_split_half(half: crate::cards::SplitHalf) -> Self {
        match half {
            crate::cards::SplitHalf::Left => Self::SplitLeft,
            crate::cards::SplitHalf::Right => Self::SplitRight,
            crate::cards::SplitHalf::Both => Self::Fused,
        }
    }

    pub const fn split_half(self) -> Option<crate::cards::SplitHalf> {
        match self {
            Self::SplitLeft => Some(crate::cards::SplitHalf::Left),
            Self::SplitRight => Some(crate::cards::SplitHalf::Right),
            Self::Fused => Some(crate::cards::SplitHalf::Both),
            _ => None,
        }
    }

    pub const fn room_door(self) -> Option<RoomDoor> {
        match self {
            Self::RoomLeft => Some(RoomDoor::Left),
            Self::RoomRight => Some(RoomDoor::Right),
            _ => None,
        }
    }
}

/// How an actual spell was cast; abilities have no cast information.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CastMethod {
    Normal,
    GraveyardCounterCost,
    LinkedExileCounterCost,
    /// The card's own graveyard permission with independent added nonmana costs.
    GraveyardAdditionalCosts,
    Escape,
    GrantedEscape(u16),
    Free,
    ExileLife,
    Airbend,
    LinkedExileWaterbend,
    GrantedFlashback,
    GrantedZeroFlashback,
    GrantedFixedFlashback(ManaCost),
    Flashback,
    Harmonize,
    GrantedHarmonize,
    Mayhem,
    Miracle,
    ResolutionAlternative,
    Plot,
    Foretell,
    Disturb,
    Warp,
    Disguise,
    Sneak,
    GrantedMayhem,
    WebSlinging,
    BeamMeUp,
    BeamMeUpGranted(ObjectRef),
    LibraryLife,
    Madness,
    Blitz,
    Dash,
    Cleave,
    Overload,
    Mutate,
    Morph,
}

#[doc(hidden)]
impl CastMethod {
    pub fn is_face_down(self) -> bool {
        matches!(self, Self::Disguise | Self::Morph)
    }

    pub fn is_flashback(self) -> bool {
        matches!(
            self,
            Self::Flashback
                | Self::GrantedFlashback
                | Self::GrantedZeroFlashback
                | Self::GrantedFixedFlashback(_)
        )
    }

    pub fn fixed_granted_flashback(self) -> bool {
        matches!(
            self,
            Self::GrantedZeroFlashback | Self::GrantedFixedFlashback(_)
        )
    }

    pub fn allows_printed_alternative(self) -> bool {
        matches!(
            self,
            Self::Normal
                | Self::BeamMeUp
                | Self::BeamMeUpGranted(_)
                | Self::GraveyardCounterCost
                | Self::LinkedExileCounterCost
                | Self::GraveyardAdditionalCosts
        )
    }

    pub fn uses_resolution_alternative(self) -> bool {
        matches!(
            self,
            Self::Miracle | Self::Madness | Self::ResolutionAlternative
        )
    }

    pub fn pays_life_for_mana_value(self) -> bool {
        matches!(self, Self::ExileLife | Self::LibraryLife)
    }

    pub fn is_escape(self) -> bool {
        matches!(self, Self::Escape | Self::GrantedEscape(_))
    }

    pub fn is_harmonize(self) -> bool {
        matches!(self, Self::Harmonize | Self::GrantedHarmonize)
    }

    pub fn is_mayhem(self) -> bool {
        matches!(self, Self::Mayhem | Self::GrantedMayhem)
    }
}

/// The object being attacked; this is not a spell/ability target.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CombatDefender {
    Player(Player),
    Planeswalker(ObjectRef),
    Battle(ObjectRef),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BattlefieldPile {
    First,
    Second,
    Third,
}

#[doc(hidden)]
impl BattlefieldPile {
    pub const PAIR: [Self; 2] = [Self::First, Self::Second];
    pub const ALL: [Self; 3] = [Self::First, Self::Second, Self::Third];

    pub fn index(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CombinedSearchSource {
    Library,
    Graveyard,
    Outside,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConvokeContribution {
    Generic,
    White,
    Blue,
    Black,
    Red,
    Green,
}

#[doc(hidden)]
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ConvokeContribution {
    fn color(self) -> Option<usize> {
        match self {
            Self::Generic => None,
            Self::White => Some(0),
            Self::Blue => Some(1),
            Self::Black => Some(2),
            Self::Red => Some(3),
            Self::Green => Some(4),
        }
    }
    pub fn apply(self, colors: u8, cost: &mut ManaCost) -> bool {
        if let Some(i) = self.color() {
            if colors & (1 << i) == 0 || cost.colored[i] == 0 {
                return false;
            }
            cost.colored[i] -= 1;
        } else {
            if cost.generic == 0 {
                return false;
            }
            cost.generic -= 1;
        }
        true
    }
}

/// Damage prevention effects tracked separately from printed replacement slots.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DamagePreventionKind {
    ShieldCounter,
    CombatBySource,
    CombatToRecipient,
    ProtectionEverything,
    ProtectionInstantSorcery,
    ProtectionOpponents,
    ProtectionColor(crate::cards::ChoiceColor),
    ProtectionSubtype,
    ProtectionFrom(crate::cards::ProtectionQuality),
    SourceLinkedDamage,
    ChosenSource(u64),
    /// The recipient allocates a limited shield across simultaneous damage sources.
    RecipientThisTurn {
        id: u64,
        amount: u64,
    },
    CombatSourceForTokens(u64),
    /// Damage to the controller or their permanents, with a separate optional
    /// damage event from the shield's spell.
    OpposingDamageWithFollowUp(u64),
    UntilNextTurn,
    ThisTurn,
    ControlledCreaturesThisTurn(u64),
    CreatureSourcesThisTurn(u64),
    PermanentUntilNextTurn(u64),
    ProtectionColorless,
    ProtectionMulticolored,
    ProtectionPlaneswalkers,
    ProtectionManaValueParity,
    ProtectionManaValue,
    ProtectionCardName(crate::CardName),
}

/// The independently granted permission used to cast the spell from exile.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExileZeroOrigin {
    Ordinary,
    Taxed { surcharge: NonZeroU32 },
    LinkedPaid { source: ObjectRef },
    Allowance { allowance: u64 },
    LinkedCounters { source: ObjectRef },
    PaidResolution,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ForageRoute {
    ExileThree,
    Food,
    Black,
}

/// Within each destination, selected first is highest in that ordered group.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LibraryDestination {
    Top,
    Bottom,
    Graveyard,
    Shuffle,
    SecondFromTop,
    NthFromTop(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LibraryPile {
    FaceDown,
    FaceUp,
    First,
    Second,
}

#[doc(hidden)]
impl LibraryPile {
    pub fn index(self) -> usize {
        match self {
            Self::FaceDown | Self::First => 0,
            Self::FaceUp | Self::Second => 1,
        }
    }
}

/// One exact static ability supplying an independent library-top cast.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibraryTopCastPermission {
    pub source: ObjectRef,
    pub definition: Card,
    pub ability: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub copy_origin: Option<u64>,
}

/// Exact permission when a casting route has an independent cost or consequence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PaidCastOrigin {
    Ordinary,
    GraveyardMutate,
    GrantedOutsidePlay,
    BeamMeUp,
    BeamMeUpGranted(ObjectRef),
    LibraryTop {
        permission: LibraryTopCastPermission,
    },
    GraveyardType {
        permission: ObjectRef,
        permanent_type: PermanentType,
    },
    GraveyardFinality,
    SourcePlay {
        source: ObjectRef,
        kind: SourcePlayKind,
        outside: bool,
    },
    GraveyardAdditional,
    GraveyardCounters,
    JumpStart,
    GraveyardLife {
        life: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        entry_counter: Option<CounterKind>,
    },
    SelfGraveyardWithCounter {
        object: ObjectRef,
    },
    LinkedExileCounters {
        source: ObjectRef,
    },
    LinkedExilePaid {
        object: ObjectRef,
        source: ObjectRef,
    },
    ExileAllowance {
        object: ObjectRef,
        allowance: u64,
    },
    GraveyardPaid {
        object: ObjectRef,
        permission: u64,
    },
    TaxedExile {
        surcharge: std::num::NonZeroU32,
    },
    PaidResolution,
}

// Older actions only represented the filtered graveyard grant.
fn filtered_graveyard_play() -> SourcePlayKind {
    SourcePlayKind::FilteredGraveyardPlay
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SourcePlayKind {
    GraveyardArtifactCreatureFinality,
    GraveyardOrOutsidePermanent,
    GraveyardAuraOrEquipment,
    FilteredGraveyardPlay,
    GraveyardCastSacrificeCreature,
    CollectedExile,
    LinkedExileSpellOnce,
}

/// A land play that must preserve the specific grant used for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LandPlayPermission {
    GraveyardType {
        source: ObjectRef,
    },
    GraveyardSource {
        source: ObjectRef,
        kind: SourcePlayKind,
    },
    CollectedExile {
        source: ObjectRef,
    },
    ExileAllowance {
        allowance: u64,
    },
    TaxedExile,
}

/// Keep the original tuple representation for type-based permissions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SneakPermission {
    GraveyardType(ObjectRef, PermanentType),
    Source {
        source: ObjectRef,
        kind: SourcePlayKind,
    },
}

/// The existing Web-slinging action uses the same independent paid origins.
pub type WebSlingingOrigin = PaidCastOrigin;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ZoneReplacementKind {
    RevealShuffle,
    DreamExile,
    Rebound,
    /// Replace this spell's move to the graveyard as it resolves with a return to hand.
    ReturnToHandOnResolution,
    ExileOnResolutionReturn {
        trigger: u64,
    },
    Plot,
    AdventureExile,
    OmenShuffle,
    LibraryBottom,
    /// Reveal the discarded card and put it on top of its owner's library.
    RevealDiscardToLibraryTop,
    /// Carry out the original discard when the optional library move is declined.
    DeclineDiscardToLibraryTop,
    /// The event is prevented; the object remains in its original zone.
    Prevent,
    /// Consume a shield counter instead of destroying a permanent.
    DestructionShield,
    /// Remove +1/+1 counters and heal damage instead of destruction.
    DestructionHeal,
    /// Consume one regeneration shield from this effect instead of destroying the permanent.
    Regeneration {
        source: Option<ObjectRef>,
        controller: Player,
    },
    /// Sacrifice this exact attached permanent and grant its host indestructible.
    SacrificeAttachment {
        source: ObjectRef,
    },
    Exile,
    /// Distinct replacement identity; only the selected source creates a reflexive packet.
    ExileReflexive {
        source: ObjectRef,
        ability: u16,
    },
    /// This provider replaces the death itself, including the token creation.
    ExileCreateToken {
        source: ObjectRef,
    },
    /// Distinct from other exile replacements: this source receives the link.
    ExileLinked {
        source: ObjectRef,
    },
    /// Exile the departing permanent and grant its controller an extra turn.
    ExileForExtraTurn,
    ExileWithCounter {
        source: ObjectRef,
        counter: CounterKind,
    },
    Battlefield,
    Shuffle,
    Madness,
    /// Madness granted for the discarded card's immutable printed mana cost.
    MadnessForPrintedMana,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Selection {
    Pool(u16),
    Basic(Card),
}

// Internally tagged Serde enums buffer through Content, which does not expose
// deserialize_i128. Number's visitor preserves both small and large JSON integers.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn deserialize_damage_amount<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<i128, D::Error> {
    let number = serde_json::Number::deserialize(deserializer)?;
    number.as_i128().ok_or_else(|| {
        serde::de::Error::custom("damage amount is outside the signed 128-bit integer range")
    })
}

/// Choices are incremental for declarations and multi-blocker damage; no combinatorial
/// enumeration of attacker subsets, blocking configurations, or damage partitions.
// Keep one variant/field list for the public enum and its JSON wire decoder.
// Serde's internally tagged Content buffer lacks a u128/i128 visitor. Replaying
// the exact JSON number tokens through the wire decoder also supports from_value
// and nested protocol requests without narrowing large integers.
macro_rules! define_actions {
    ($($variant:ident $( { $($(#[$attribute:meta])* $field:ident: $ty:ty),* $(,)? } )?),* $(,)?) => {
        #[derive(Clone, Debug, PartialEq, Eq, Serialize)]
        #[serde(tag="kind")]
        pub enum Action { $($variant $( { $($(#[$attribute])* $field: $ty),* } )?),* }
        // Use one concrete decoder for both direct JSON and nested requests.
        // Keeping the generated wire enum out of the generic Serde entry point
        // prevents each caller from instantiating it again.
        fn decode_action(value: serde_json::Value) -> serde_json::Result<Action> {
            #[derive(Deserialize)]
            #[serde(tag = "kind")]
            enum Wire { $($variant $( { $($(#[$attribute])* $field: $ty),* } )?),* }
            let wide = value.get("amount").and_then(serde_json::Value::as_number)
                .is_some_and(|n| n.as_i64().is_none() && n.as_u64().is_none());
            let wire: Wire = if wide {
                serde_json::from_str(&serde_json::to_string(&value)?)?
            } else {
                serde_json::from_value(value)?
            };
            Ok(match wire {
                $(Wire::$variant $( { $($field),* } )? => Action::$variant $( { $($field),* } )?),*
            })
        }

        impl<'de> Deserialize<'de> for Action {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                decode_action(serde_json::Value::deserialize(deserializer)?)
                    .map_err(serde::de::Error::custom)
            }
        }
    }
}
define_actions! {
    ChooseCompanion { index: Option<u16> },
    BeginCompanion,
    PayCompanion { payment: Mana },
    AbortCompanion,
    AssignLibraryPile { object: ObjectRef, pile: LibraryPile },
    ChooseLibraryPile { pile: LibraryPile },
    AssignBattlefieldPile { object: ObjectRef, pile: BattlefieldPile },
    ChooseBattlefieldPile { pile: BattlefieldPile },
    KeepPermanentType { object: ObjectRef },
    ChooseZoneReplacement { effect: ZoneReplacementKind },
    // Choose the next highest exact card among a simultaneous library-top discard batch.
    OrderDiscardedLibraryTop { object: ObjectRef },
    ChooseGameLossReplacement { source: ObjectRef },
    ChooseGameLossDestination { exile: bool },
    ChooseManaExpiryReplacement { color: ChoiceColor },
    ChooseColorlessManaExpiryReplacement,
    ChooseMeldOrder { first: ObjectRef },
    ChooseMergeOrder { first: ObjectRef },
    ChooseMutationPlacement { on_top: bool },
    FinishStackTargets,
    ChooseSpellCopyOrder { original: u64 },
    FinishCraftMaterials,
    FinishAdditionalCostGroup,
    AllocateTargetAmount { amount: u64 },
    RestoreStackTarget { index: u32 },
    SetStackTarget { index: u32, target: Target },
    ChooseCollectEvidence { collect: bool },
    ChooseEvidence { object: ObjectRef },
    FinishEvidence,
    DeclineEvidence,
    ChooseReplacement { source: ObjectRef, ability: u16 },
    ChooseResolvedDamageReplacement { effect: u64 },
    ChooseResolvedCounterReplacement { effect: u64 },
    ChooseResolvedTokenReplacement { effect: u64 },
    ChooseDrawReplacement { source: ObjectRef },
    ChooseEmptyHandDrawReplacement { source: ObjectRef },
    ChooseDrawRedirect { source: ObjectRef },
    ChooseDrawExileReplacement { source: ObjectRef },
    ChoosePersistentDrawExile { source: ObjectRef, amount: u16 },
    ChooseFaceDownDrawExile { source: ObjectRef },
    ChooseDrawLookReplacement { source: ObjectRef },
    ChooseCyclingDrawExile { source: ObjectRef, kinds: u16 },
    ChooseSkipEmptyDrawReplacement { source: ObjectRef },
    ChooseWinEmptyDrawReplacement { source: ObjectRef },
    ChooseSelfCounterReplacement { effect: u16 },
    ChooseDamagePrevention { source: ObjectRef, prevention: DamagePreventionKind },
    ChooseDamageEvent { index: u32 },
    ChooseDamageSource { source: ObjectRef },
    ChooseStackDamageSource { id: u64 },
    ChooseCreatedToken { object: ObjectRef },
    ChooseCopiedSagaLore { object: ObjectRef, amount: u8 },
    ChooseEndure { put_counters: bool },
    ChooseDungeon { dungeon: Card },
    ChooseDungeonRoom { room: u16 },
    BeginConvoke,
    ChooseHarmonizer { object: Option<ObjectRef> },
    BeginImprovise,
    BeginDelve,
    BeginWaterbend,
    BeginCreatureTapPayment,
    BeginOrderedCosts,
    ChooseImproviser { object: ObjectRef },
    ChooseDelver { object: ObjectRef },
    ChooseWaterbender { object: ObjectRef },
    ChooseCreatureTapPayment { object: ObjectRef },
    ChooseConvoker { object: ObjectRef, contribution: ConvokeContribution },
    ChooseMobilizeDefender { defender: CombatDefender },
    ChooseEntryAttackingDefender { defender: CombatDefender },
    ChooseLibraryCastPermission { with_counter: bool },
    ChooseToken { token: Card },
    ChooseKeyword { index: u16 },
    ChooseSourceCounterKind { counter: CounterKind },
    ChooseTargetCounterKindToPut { counter: CounterKind },
    ChooseEntrantCounterKind { object: ObjectRef, counter: CounterKind },
    ChooseTargetExistingCounterKindToPut { counter: CounterKind },
    AdjustTargetCounter { target: ObjectRef, counter: CounterKind, add: bool },
    ChooseResolutionColor { color: crate::cards::ChoiceColor },
    ChooseResolutionColors { colors: u8 },
    ChooseResolutionCardType { card_type: crate::cards::CardTypeChoice },
    ChooseBasicLandType { land_type: crate::cards::BasicLandType },
    ReplaceColorWord { from: ChoiceColor, to: ChoiceColor },
    ReplaceLandWord { from: cards::BasicLandType, to: cards::BasicLandType },
    ChoosePermanentType { permanent_type: PermanentType },
    ChoosePowerThreshold { value: u16 },
    ChooseSacrificeNumber { value: u16 },
    PutHandCreature { object: ObjectRef },
    PutHandPermanent { object: ObjectRef },
    PutHandLand { object: ObjectRef },
    SelectLand { object: ObjectRef },
    SelectGraveyardReturn { object: ObjectRef },
    FinishGraveyardReturn,
    ChooseEffectObject { object: ObjectRef },
    ProcessExiledCard { object: ObjectRef },
    ProcessExiledPile { pile: u64 },
    DeclineProcessing,
    FinishEffectChoice,
    AnnounceSourceGrant { source: ObjectRef, ability: u16 },
    SelectResolutionExile { object: ObjectRef },
    ProliferatePermanent { object: ObjectRef },
    ProliferatePlayer { player: Player },
    FinishProliferate,
    ChooseArmy { object: ObjectRef },
    ChooseColorCounter { object: ObjectRef },
    ChooseJace { object: ObjectRef },
    FinishLandSelection,
    DeclineHandEntry,
    FinishHandSelection,
    BottomHandCard { object: ObjectRef },
    ChooseHandDefender { defender: CombatDefender },
    ChooseBlight { pay: bool },
    PayBlight { object: ObjectRef },
    Blight { object: ObjectRef },
    PaySneakReturn { object: ObjectRef },
    PayWebSlingingReturn { object: ObjectRef },
    PayBeamMeUpReturn { object: ObjectRef },
    ChooseTeamwork { pay: bool },
    ChooseTeammate { object: ObjectRef },
    FinishTeamwork,
    ChooseSaddler { object: ObjectRef },
    ChooseCrewer { object: ObjectRef },
    FinishCrew,
    FinishSaddle,
    ChooseLibraryDestination { object: ObjectRef, destination: LibraryDestination },
    ChooseManaValueParity { parity: ManaValueParity },
    ChooseLinkedExile { object: ObjectRef },
    ChooseForageRoute { route: ForageRoute },
    ChooseForage { object: ObjectRef },
    DeclineForage,
    RevealMiracle,
    DeclineMiracle,
    RevealDrawnCard,
    DeclineDrawnCardReveal,
    AnnounceCounterGraveyard { card: CardId },
    AnnounceGraveyardAdditionalCosts { card: CardId },
    AnnounceGraveyardFinality { card: CardId, sneak: bool },
    AnnounceGraveyardFace { object: ObjectRef, face: CastFace, flash_surcharge: bool, origin: PaidCastOrigin },
    AnnounceSourceGraveyard { card: CardId, source: ObjectRef, play_kind: SourcePlayKind, face: CastFace, flash_surcharge: bool },
    AnnounceSourceGraveyardDisguise {
        card: CardId,
        source: ObjectRef,
        #[serde(default = "filtered_graveyard_play")]
        play_kind: SourcePlayKind,
    },
    PlaySourceGraveyardLand { card: CardId, source: ObjectRef, play_kind: SourcePlayKind },
    SelectOutsideSourcePlay { source: ObjectRef, selection: Selection },
    SelectGrantedOutsidePlay { selection: Selection },
    CancelOutsideSourcePlay,
    AnnounceSelectedOutsidePermanent { face: CastFace, flash_surcharge: bool },
    AnnounceSelectedOutsideSpell { face: CastFace, flash_surcharge: bool },
    PlaySelectedOutsideLand,
    AnnounceExiledCopyGrant { source: ObjectRef },
    AnnounceGraveyardPaid { object: ObjectRef, permission: u64, face: CastFace, method: CastMethod, flash_surcharge: bool },
    PlayGrantedGraveyardLand { object: ObjectRef, permission: u64, face: CastFace },
    AnnounceJumpStart { object: ObjectRef, face: CastFace, method: CastMethod, flash_surcharge: bool },
    // None selects the printed escape cost, Some(n) a grant using this face's mana cost.
    AnnounceEscape { object: ObjectRef, face: CastFace, granted: Option<u16>, flash_surcharge: bool },
    AnnounceGraveyardWithLife {
        object: ObjectRef,
        face: CastFace,
        method: CastMethod,
        flash_surcharge: bool,
        life: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        entry_counter: Option<CounterKind>,
    },
    AnnounceSelfGraveyardWithCounter {
        object: ObjectRef,
        method: CastMethod,
        flash_surcharge: bool,
    },
    // One counter for a distributed payment. Keep the existing wire tag.
    ChooseCreatureCounterCost { object: ObjectRef, counter: CounterKind },
    AnnounceAttachedAbility { grantor: ObjectRef, ability: u16 },
    AnnounceReturnedAuraAbility { grantor: ObjectRef },
    AnnouncePlaneswalkerGrant { source: ObjectRef, grantor: ObjectRef, ability: u16 },
    AnnounceArtifactFood { source: ObjectRef, grantor: ObjectRef, ability: u16 },
    AnnounceGraveyardGrant { source: ObjectRef, grantor: ObjectRef, ability: u16 },
    AnnounceCreatureGrant { source: ObjectRef, grantor: ObjectRef, ability: u16 },
    AnnounceLandGrant { source: ObjectRef, grantor: ObjectRef, ability: u16 },
    AnnounceSubtypeGrant { source: ObjectRef, grantor: ObjectRef, ability: u16 },
    AnnounceRetainedCopyAbility { source: ObjectRef },
    AnnounceEmbalm { source:ObjectRef, acquisition:u64 },
    AnnounceSelfGrantedAbility {
        source: ObjectRef,
        grant_timestamp: u64,
        #[serde(default, skip_serializing_if = "Counters::is_empty")]
        counter_payment: Counters,
    },
    AnnounceSelfGrantedMana { source: ObjectRef, grant_timestamp: u64, counter_payment: Counters, production: Mana },
    ChooseAdditionalCost {
        object: ObjectRef,
    },
    ChooseAdditionalLife,
    ChooseExplore { object: ObjectRef, graveyard: bool },
    ChooseManifest { object: ObjectRef },
    ChooseCasualty { pay: bool },
    ChooseConspire { pay: bool },
    ChooseBeholdType { creature_type: Option<crate::cards::CreatureType> },
    PayConspire { objects: [ObjectRef; 2] },
    ChooseCastCost {clause:u16},
    PayCasualty {object:ObjectRef},
    ChooseBargain {
        sacrifice: Option<ObjectRef>,
    },
    ChooseX { value: u32 },
    ChooseSourceCounterAmount { amount: u64 },
    ChoosePlayerCounterAmount { amount: u64 },
    ChooseKicker {
        pay: bool,
    },
    // A bit per printed once-only kicker cost; bit 0 is the first cost.
    ChooseKickerCosts { slots: u8 },
    ChooseDefiler { pay: bool },
    ChooseWaterbendCost {
        pay: bool,
    },
    ChooseGift {
        beneficiary: Option<Player>,
    },
    ChooseOffspring {
        pay: bool,
    },
    ChooseSpellCost {
        cost: u16,
    },
    ChooseSpellReductionOrder { generic: u32 },
    ChooseActivationCost {
        cost: u16,
    },
    ChooseConniver {
        object: ObjectRef,
    },
    PayResolutionMana {
        payment: Mana,
    },
    DeclineResolutionMana,
    SelectStackPayment { id: u64 },
    ConfirmStackPayments,
    // Required private reveal selection, revealed discard, or optional exile.
    ChooseHandCard { object: Option<ObjectRef> },
    ChooseRevealedDiscard { object: ObjectRef },
    SelectTargetCounter { counter: CounterKind },
    SelectTargetPlayerCounter { counter: PlayerCounterKind },
    FinishTargetCounterRemoval,
    ChooseSharedCreature { object: ObjectRef },
    ChooseEntryBatchCopy { object: ObjectRef },
    ChooseCounterRemoval { counters: Counters },
    ChoosePlayerCounterRemoval { counters: PlayerCounters },
    RecoverMilled {
        object: Option<ObjectRef>,
    },
    SelectMilled { object: ObjectRef },
    ChoosePowerDifferenceCreature { object: ObjectRef },
    FinishMilledSelection,
    ChooseEntryTimestamp { object: ObjectRef },
    ChooseEntryReplacementEntrant { object: ObjectRef },
    ChooseEntryReplacement { source: ObjectRef, intrinsic: bool },
    ChooseEntryBehold { object: Option<ObjectRef> },
    ChooseEntryValue { value: EntryChoiceValue },
    ChooseEntryCopy { object: Option<ObjectRef> },
    ChooseNextEntryCopy { effect: u64 },
    ChooseEntryExile { object: ObjectRef },
    FinishEntryExile,
    ChooseEntryDevour { object: ObjectRef },
    FinishEntryDevour,
    ChooseEntryRiot { counter: bool },
    ChooseEntryUnleash { counter: bool },
    ChooseEntryTributeOrder { tribute_first: bool },
    ChooseEntryTribute { pay: bool },
    ChooseCreatureType { creature_type: crate::cards::CreatureType },
    ChooseEntryLife {
        pay: bool,
    },
    ChooseAuraAttachment {
        object: ObjectRef,
    },
    ChooseTransformCopy { object: ObjectRef },
    ChooseAuraPlayerAttachment { player: Player },
    Keep,
    BeginOnBattlefield { object: ObjectRef },
    RevealOpeningHand { object: ObjectRef },
    FinishOpeningHand,
    CastExiledDuringResolution { object: ObjectRef, face: CastFace },
    CastRevealedDuringResolution { object: ObjectRef, face: CastFace },
    CastFreeDuringResolution { object: ObjectRef, face: CastFace },
    FinishResolutionCasts,
    // Play the land back face of an offered modal double-faced card.
    PlayResolutionLandBack { object: ObjectRef },
    AnnounceLinkedFree { card: CardId, source: ObjectRef, face: CastFace, flash_surcharge: bool },
    AnnounceLinkedPaid { object: ObjectRef, source: ObjectRef, face: CastFace, flash_surcharge: bool },
    AnnounceExileAllowance { object: ObjectRef, allowance: u64, face: CastFace, flash_surcharge: bool },
    AnnounceExileAllowanceBlitz { object: ObjectRef, allowance: u64 },
    AnnounceExileAllowanceAlternative { object: ObjectRef, allowance: u64, method: CastMethod },
    PlayExileAllowanceLand { object: ObjectRef, allowance: u64 },
    PlayCollectedExileLand { object: ObjectRef, source: ObjectRef },
    PlayLinkedFreeLand { object: ObjectRef, source: ObjectRef, face: CastFace },
    PlayLinkedPaidLand { object: ObjectRef, source: ObjectRef, face: CastFace },
    AttemptHiddenLinkedPlay { source: ObjectRef, marker: u64 },
    AttemptHiddenLinkedDisguise { source: ObjectRef, marker: u64 },
    AnnounceLinkedWaterbend { object: ObjectRef, source: ObjectRef, face: CastFace, flash_surcharge: bool },
    AnnounceLinkedExileCounterCost { card: CardId, source: ObjectRef, face: CastFace, flash_surcharge: bool },
    FinishGraveyardSymbolCost,
    Mulligan,
    Bottom {
        card: CardId,
    },
    Pass,
    PlayLand {
        card: CardId,
    },
    // Play the land back face of a modal double-faced card from an authorized zone.
    PlayLandBack { card: CardId },
    PlayPermittedLandBack { object: ObjectRef, permission: LandPlayPermission },
    TapMana {
        card: CardId,
    },
    // Mana ability granted to this permanent by an exact source.
    TapGrantedMana { card: CardId, grantor: ObjectRef, production: Mana },
    AnnounceGrantedMana { card: CardId, grantor: ObjectRef, production: Mana },
    AnnounceGrantedManaTemplate { source: ObjectRef, grantor: ObjectRef, ability: u16, production: Mana },
    AnnounceCast {
        card: CardId,
    },
    ChooseCastBehold { pay: bool },
    ChooseBeholdCost { object: ObjectRef },
    PlayGraveyardPermanent { card: CardId, permission: ObjectRef, permanent_type: PermanentType },
    AnnounceGraveyardBack { card: CardId, permission: ObjectRef, permanent_type: PermanentType },
    AnnounceGraveyardRoom { card: CardId, door: RoomDoor, flash_surcharge: bool, permission: ObjectRef, permanent_type: PermanentType },
    AnnounceFree { card: CardId, face: CastFace, flash_surcharge: bool },
    AnnounceFreeCounterGraveyard { card: CardId, face: CastFace, flash_surcharge: bool },
    AnnounceFreeGraveyardAdditionalCosts { card: CardId, face: CastFace, flash_surcharge: bool },
    AnnounceFreeGraveyardPermanent { card: CardId, face: CastFace, flash_surcharge: bool, permission: ObjectRef, permanent_type: PermanentType },
    AnnounceExileFree { card: CardId, face: CastFace, flash_surcharge: bool },
    // A free exile cast with a replacement for this spell's graveyard move.
    AnnounceExileFreeWithBottomReplacement {
        card: CardId,
        face: CastFace,
        flash_surcharge: bool,
    },
    AnnounceFreeFromPermission { card: CardId, face: CastFace, flash_surcharge: bool, permission: ObjectRef },
    AnnounceGrantedFlashback { card: CardId, flash_surcharge: bool },
    AnnounceGrantedZeroFlashback { card: CardId, flash_surcharge: bool },
    AnnounceFaceFlashback { card: CardId, face: CastFace, flash_surcharge: bool },
    AnnounceGrantedFixedFlashback { card: CardId, cost: ManaCost, flash_surcharge: bool },
    PayResolutionLife,
    DeclineResolutionLife,
    ChooseResolutionCost { index: u16 },
    AnnounceExile {
        card: CardId,
    },
    AnnounceTaxedExile {
        object: ObjectRef,
        face: CastFace,
        method: CastMethod,
        flash_surcharge: bool,
        surcharge: std::num::NonZeroU32,
    },
    PlayTaxedExileLand { object: ObjectRef },
    AnnounceExileLife { card: CardId, face: CastFace, flash_surcharge: bool },
    AnnounceExileForZero { object: ObjectRef, provider: ObjectRef, face: CastFace, flash_surcharge: bool, origin: ExileZeroOrigin },
    // A free alternative with a separate permission to cast from this zone.
    AnnounceFreeWithOrigin { object: ObjectRef, face: CastFace, flash_surcharge: bool, origin: PaidCastOrigin },
    AnnounceCounterLimitedZeroCast {
        object: ObjectRef,
        provider: ObjectRef,
        face: CastFace,
        flash_surcharge: bool,
        origin: PaidCastOrigin,
    },
    AnnounceCastWithManaAlternative {
        object: ObjectRef,
        provider: ObjectRef,
        face: CastFace,
        cost: ManaCost,
        flash_surcharge: bool,
        origin: PaidCastOrigin,
    },
    AnnouncePrintedManaAndGraveyardExile {
        object: ObjectRef, face: CastFace, cost: ManaCost, kinds: u8,
        flash_surcharge: bool, origin: PaidCastOrigin,
    },
    AnnounceEmerge {
        object: ObjectRef,
        face: CastFace,
        sacrifice: ObjectRef,
        flash_surcharge: bool,
        origin: PaidCastOrigin,
    },
    AnnouncePrintedManaAlternative {
        object: ObjectRef,
        face: CastFace,
        cost: ManaCost,
        flash_surcharge: bool,
        origin: PaidCastOrigin,
    },
    AnnounceCastWithTreasureAlternative {
        object: ObjectRef,
        face: CastFace,
        cost: ManaCost,
        flash_surcharge: bool,
        origin: PaidCastOrigin,
    },
    AnnounceCastWithEvidenceAlternative {
        object: ObjectRef,
        provider: ObjectRef,
        face: CastFace,
        threshold: u64,
        flash_surcharge: bool,
        origin: PaidCastOrigin,
    },
    AnnounceLibraryLife { card: CardId, face: CastFace, flash_surcharge: bool },
    AnnounceLibraryTop {
        object: ObjectRef,
        face: CastFace,
        method: CastMethod,
        flash_surcharge: bool,
        permission: LibraryTopCastPermission,
    },
    AnnounceAirbend { card: CardId, face: CastFace, flash_surcharge: bool },
    AnnounceFlashSurcharge { card: CardId },
    AnnounceGraveyardFlashSurcharge { card: CardId },
    AnnounceWarp { card: CardId },
    AnnounceBlitz { object: ObjectRef },
    AnnounceDash { object: ObjectRef, face: CastFace, origin: PaidCastOrigin, flash_surcharge: bool },
    AnnounceBlitzWithOrigin { object: ObjectRef, origin: PaidCastOrigin, flash_surcharge: bool },
    AnnounceGrantedWarp {
        card: CardId,
        face: CastFace,
        flash_surcharge: bool,
        cost: ManaCost,
    },
    AnnounceDisguise { card: CardId },
    AnnounceLinkedAlternative { object: ObjectRef, source: ObjectRef, method: CastMethod },
    AnnounceDisguiseGraveyard { card: CardId, permission: ObjectRef, permanent_type: PermanentType },
    AnnounceSneak { card: CardId,
        #[serde(skip_serializing_if = "Option::is_none")]
        permission: Option<SneakPermission> },
    AnnounceAdventure { card: CardId },
    AnnounceCleave { card: CardId, face: CastFace, flash_surcharge: bool, origin: PaidCastOrigin },
    AnnounceOverload { card: CardId, face: CastFace, flash_surcharge: bool, origin: PaidCastOrigin },
    AnnounceMutate {
        card: CardId,
        face: CastFace,
        cost: ManaCost,
        flash_surcharge: bool,
        origin: PaidCastOrigin,
    },
    AnnounceWebSlinging {
        card: CardId,
        face: CastFace,
        cost: ManaCost,
        flash_surcharge: bool,
        origin: WebSlingingOrigin,
    },
    AnnounceBeamMeUp {
        card: CardId,
        face: CastFace,
        cost: ManaCost,
        flash_surcharge: bool,
        provider: Option<ObjectRef>,
    },
    AnnounceOmen { card: CardId },
    AnnounceRoom { card: CardId, door: RoomDoor, flash_surcharge: bool },
    AnnounceSplit { card: CardId, half: crate::cards::SplitHalf, method: CastMethod, flash_surcharge: bool },
    BeginRoomUnlock { object: ObjectRef, door: RoomDoor, cost: ManaCost },
    PayRoomUnlock { payment: Mana },
    AbortRoomUnlock,
    ChooseRoomDoor { object: ObjectRef, door: RoomDoor, change: RoomChange },
    AnnounceBack { card: CardId },
    // Cast using CR 718 alternative characteristics and the ordinary mana cost.
    AnnouncePrototype { card: CardId, flash_surcharge: bool },
    AnnouncePlot { card: CardId },
    AnnounceForetell { object: ObjectRef },
    PayForetell { payment: Mana },
    AnnounceSuspend { object: ObjectRef },
    PaySuspend { payment: Mana },
    AnnounceDisturb { object: ObjectRef, flash_surcharge: bool },
    AnnounceForetold { object: ObjectRef, face: CastFace, flash_surcharge: bool },
    AnnounceLibraryTopPlot {
        object: ObjectRef,
        cost: ManaCost,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        phyrexian_life: Option<std::num::NonZeroU16>,
        x_symbols: Option<std::num::NonZeroU32>,
    },
    PayPlot { payment: Mana },
    BeginFaceUp { object: ObjectRef, cost: ManaCost },
    BeginFaceUpX { object: ObjectRef, cost: ManaCost, x_symbols: std::num::NonZeroU8 },
    PayFaceUp { payment: Mana },
    AbortFaceUpPayment,
    AnnouncePlotted { card: CardId },
    AnnouncePlottedFace { card: CardId, face: CastFace },
    AnnounceFlashback {
        card: CardId,
    },
    AnnounceHarmonize { card: CardId },
    // Use an exact temporary grant, independently of the card's own harmonize cost.
    AnnounceGrantedHarmonize { card: CardId, face: CastFace },
    AnnounceMayhem { card: CardId },
    AnnounceGrantedMayhem { card: CardId, face: CastFace, flash_surcharge: bool },
    AnnounceGraveyardBorrowedAbility { card: CardId, graveyard: ObjectRef, ability: u16, counter_payment: Counters },
    AnnounceGraveyardBorrowedMana { card: CardId, graveyard: ObjectRef, ability: u16, counter_payment: Counters, production: Mana },
    ActivateGraveyardBorrowedMana { card: CardId, graveyard: ObjectRef, ability: u16, counter_payment: Counters, payment: Mana, production: Mana },
    AnnounceBorrowedAbility { card: CardId, exiled: ObjectRef, ability: u16, counter_payment: Counters },
    AnnounceBorrowedMana { card: CardId, exiled: ObjectRef, ability: u16, counter_payment: Counters, production: Mana },
    ActivateBorrowedMana { card: CardId, exiled: ObjectRef, ability: u16, counter_payment: Counters, payment: Mana, production: Mana },
    AnnounceInheritedAbility { source: ObjectRef, slot: u64, counter_payment: Counters },
    AnnounceInheritedMana { source: ObjectRef, slot: u64, counter_payment: Counters, production: Mana },
    ActivateInheritedMana { source: ObjectRef, slot: u64, counter_payment: Counters, payment: Mana, production: Mana },
    AnnounceActivate {
        card: CardId,
        ability: u16,
        counter_payment: Counters,
    },
    AnnounceMana {
        card: CardId,
        ability: u16,
        counter_payment: Counters,
        production: Mana,
    },
    AnnounceManaWithSacrifice {
        source: ObjectRef,
        ability: u16,
        sacrifice: ObjectRef,
    },
    PayCosts {
        payment: Mana,
    },
    ChooseManaRollback { keep: bool },
    Cast {
        card: CardId,
        target: Option<Target>,
        payment: Mana,
    },
    BeginCast {
        card: CardId,
        payment: Mana,
    },
    Activate {
        card: CardId,
        ability: u16,
        target: Option<Target>,
        payment: Mana,
        counter_payment: Counters,
    },
    ActivateMana {
        card: CardId,
        ability: u16,
        payment: Mana,
        counter_payment: Counters,
        production: Mana,
    },
    ChooseManaLotSpend { amount: u32 },
    ChooseMana {
        production: Mana,
    },
    BeginActivate {
        card: CardId,
        ability: u16,
        payment: Mana,
        counter_payment: Counters,
    },
    ChooseMode {
        mode: u16,
    },
    ChooseTarget {
        target: Target,
    },
    // Select one target and its chosen distinct card-type bit.
    ChooseTargetCardType { target: Target, type_mask: u16 },
    ChooseTargetColor { target: Target, color: ChoiceColor },
    FinishTargets,
    Attack {
        card: CardId,
    },
    // Declare an attack on an exact opposing planeswalker incarnation.
    AttackPlaneswalker {
        card: CardId,
        defender: ObjectRef,
    },
    AttackBattle { card: CardId, defender: ObjectRef },
    FinishAttackers,
    ChooseEnlist { contributor: Option<ObjectRef> },
    ChooseAttackExert { exert: bool },
    CancelAttackDeclaration,
    PayAttackCost { payment: Mana },
    // Pay an announced optional cost before the next enchantment return.
    PayAttackExert { attacker: ObjectRef, ability_line: u16 },
    PayEnlist { contributor: ObjectRef },
    ChooseAttackReturn { object: ObjectRef },
    AbortAttackPayment,
    CancelBlockDeclaration,
    PayBlockCost { payment: Mana },
    AbortBlockPayment,
    Block {
        blocker: CardId,
        attacker: CardId,
    },
    FinishBlockers,
    ChooseDamageAsUnblocked { source: ObjectRef, accept: bool },
    AssignDamage {
        target: Target,
        #[serde(deserialize_with = "deserialize_damage_amount")]
        amount: i128,
    },
    Discard {
        card: CardId,
    },
    PutTrigger {
        id: u64,
    },
    ChooseOutsideCard { index: u16 },
    ChooseLegendarySearchZones { library: bool, outside: bool },
    ChooseLegendaryFound { index: u16 },
    ChooseOutsideBasic { card: Card },
    CancelOutsideCard,
    DeclineOutsideCards,
    ChooseOutsideRevealed { index: u8 },
    ChooseOutsideEntryReplacement { source: ObjectRef, ability: u16 },
    ChooseOutsideSelfReplacement { effect: u16 },
    ChooseSearch {
        card: CardId,
    },
    ChooseSearchZones { library:bool, graveyard:bool },
    OpenCombinedSearchSource { source: CombinedSearchSource },
    ChooseCombinedOutsideCard { index: u16 },
    ChooseHandLibrarySearchZones { hand: bool, library: bool },
    ChooseGraveyardHandLibrarySearchZones { graveyard: bool, hand: bool, library: bool },
    FinishSearch,
    ChooseSearchBattlefield { card: CardId },
    ChooseSearchGraveyard { card: CardId },
    ChooseSearchHand { object: ObjectRef },
    ChooseSearchShuffle { object: ObjectRef },
    ChooseSearchDestination { destination: SearchDestination },
    SelectLibrary { card: CardId },
    FinishLibrarySelection,
    ChooseEquipmentAttachment { equipment: Option<ObjectRef> },
    ChooseEquipmentRecipient { recipient: ObjectRef },
    ChooseLinkedCreature { object: ObjectRef },
    OrderLibraryBottom { card: CardId },
    ArrangeLibrary {
        card: CardId,
        destination: LibraryDestination,
    },
    ChooseOptional {
        accept: bool,
    },
    Sacrifice {
        object: ObjectRef,
    },
    DeclineEffectPayment,
    KeepRole { object: ObjectRef },
    KeepLegend {
        object: ObjectRef,
    },
    Concede,
    AnnounceMorph { card: CardId },
    AnnounceMorphGraveyard { card: CardId, permission: ObjectRef, permanent_type: PermanentType },
    AnnounceSourceGraveyardMorph { card: CardId, source: ObjectRef, play_kind: SourcePlayKind },
    BeginMorphFaceUp { object: ObjectRef, cost: ManaCost },
    AttemptHiddenLinkedMorph { source: ObjectRef, marker: u64 },
    ChooseGraveyardSourceReturn { face_down: bool },
    TurnFaceUpRevealing { object: ObjectRef, reveal: ObjectRef },
}
