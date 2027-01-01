//! Shared values that appear in both printed rules and live game state.
//! Keep the original paths used by authored card definitions.
pub use crate::cards::CopyExceptions;
use crate::cards::{CounterKind, Keywords, ManaProduction};
use serde::{Deserialize, Serialize};

/// Read an object's current subtypes without depending on game state or layers.
pub trait SubtypeQuery: Copy {
    fn has(self, card: crate::Card, name: &str) -> bool;
}

/// Stable physical-card slot; ceased token slots may be reused.
/// Use `ObjectRef` for a particular game-object incarnation.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub type CardId = u32;

/// Rules identity within a game branch. Every zone change creates a new incarnation.
/// References are scoped to their game/snapshot; revision guards still protect actions.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ObjectRef {
    pub card: CardId,
    pub generation: u64,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Player {
    P0,
    P1,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Player {
    #[inline]
    pub fn other(self) -> Self {
        match self {
            Self::P0 => Self::P1,
            Self::P1 => Self::P0,
        }
    }
    #[inline]
    pub fn index(self) -> usize {
        self as usize
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Zone {
    Library,
    Hand,
    Battlefield,
    /// Internal status for a permanent still on the battlefield under CR 702.26.
    /// Phasing never uses the zone-change machinery or changes object identity.
    PhasedOut,
    Stack,
    Graveyard,
    Exile,
    Command,
    /// Internal token or meld-component slot; never a game zone.
    Outside,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct CopyTypes {
    pub replace: bool,
    pub human_villain: bool,
    pub mercenary: bool,
    pub nightmare: bool,
    pub golem: bool,
    pub fractal: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub zombie: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub mutant: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct CopyOverrides {
    pub name: Option<&'static str>,
    pub legendary: Option<bool>,
    pub kinds: Option<u16>,
    pub types: Option<CopyTypes>,
    pub keywords: Keywords,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[doc(hidden)]
impl CopyOverrides {
    pub const NONE: Self = Self {
        name: None,
        legendary: None,
        kinds: None,
        types: None,
        keywords: Keywords::NONE,
    };
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ManaValueParity {
    Odd,
    Even,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[doc(hidden)]
impl ManaValueParity {
    pub fn matches(self, value: u64) -> bool {
        (value % 2 == 1) == (self == Self::Odd)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum SelfGrantedAbilityKind {
    /// A self-granted base-power setter is layer7b, not a CDA (CR604.3a).
    ControllerHandPower,
    /// Self-granted layer7b setter for both axes, using current controlled lands.
    ControllerLandStats,
    /// A gained layer-7b setter using the current number of this counter on its source.
    SourceCounterStats(CounterKind),
    /// Source-owned layer7c bonus, counting current controlled artifacts.
    ControllerArtifactBonus,
    /// Source-independent granted attack requirement while this exact permanent remains.
    AttacksEachCombat,
    /// This creature's controller may assign its combat damage as though it were unblocked.
    CombatDamageAsUnblocked,
    /// Blockers must be artifacts or share a color with this attacker.
    Intimidate,
    /// The protection belongs to this exact permanent while the grant is active.
    ProtectionFrom(crate::cards::ProtectionQuality),
    /// Replace this permanent's departure from the battlefield with exile.
    ExileOnLeavingBattlefield,
    /// Replace this exact permanent’s move from battlefield to graveyard with exile.
    ExileOnDeath,
    /// This permanent has first strike on its current controller's turn.
    OwnTurnFirstStrike,
    /// Other creatures controlled by the current controller of this exact permanent.
    OtherControlledCreatureKeywords(Keywords),
    /// A resolved static ability allowing the current controller to play lands
    /// from their graveyard while this exact permanent retains the grant.
    PlayLandFromGraveyard,
    /// Each acquired instance increases the current controller's land allowance.
    AdditionalLandPlays(u16),
    /// A static ability granting controlled permanents one of these tap mana colors.
    ControlledPermanentTapMana { kinds: u16, colors: u8 },
    /// A real immutable activated template, independently acquired per grant.
    Activated { ability: u16 },
    /// Equip and the static bonus granted by the same Equipment form.
    EquipAndBoost {
        equip: u16,
        power: i32,
        toughness: i32,
    },
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[doc(hidden)]
impl SelfGrantedAbilityKind {
    pub fn controlled_tap_mana(self) -> Option<(u16, ManaProduction)> {
        match self {
            Self::ControlledPermanentTapMana { kinds, colors } => Some((
                kinds,
                ManaProduction::Choice {
                    mask: colors,
                    amount: 1,
                },
            )),
            _ => None,
        }
    }

    pub fn activation(self) -> Option<u16> {
        match self {
            Self::Activated { ability } => Some(ability),
            Self::EquipAndBoost { equip, .. } => Some(equip),
            _ => None,
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RoomChange {
    Unlock,
    Lock,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RoomOperation {
    Unlock,
    Lock,
    Either,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[doc(hidden)]
impl RoomOperation {
    pub fn permits(self, change: RoomChange) -> bool {
        self == Self::Either
            || matches!(
                (self, change),
                (Self::Unlock, RoomChange::Unlock) | (Self::Lock, RoomChange::Lock)
            )
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoomSelection {
    /// Choose one locked or unlocked door of an already targeted Room.
    Target,
    /// Choose a legal Room and door without targeting during resolution.
    Controlled,
}

pub mod temporary_tokens {
    #[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum TokenCleanup {
        None,
        NextUpkeepSacrifice,
        EndCombatSacrifice,
        EndCombatExile { ability: u16 },
        NextEndStepSacrifice,
        OwnEndStepSacrifice,
        NextOwnTurnEndStepSacrifice,
        NextEndStepDestroy,
        NextEndStepExile { ability: u16 },
    }
}

pub mod replacements {
    use crate::Card;
    use serde::Serialize;
    #[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
    pub struct TokenGroupView {
        pub token: Card,
        pub amount: u128,
        pub tapped: bool,
    }
}

pub mod embalm {
    use crate::cards::*;
    #[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
    pub const ACTIVATION_INDEX: u16 = crate::cards::activation_slots::EMBALM;
    #[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
    pub const TEMPLATE: ActivatedAbility = ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Graveyard,
        cycling: false,
        cost: ActivationCost {
            mana_component: true,
            exile_self: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateEmbalmedSourceCopy],
        sorcery: true,
        once_per_turn: false,
    };
}

// Complete pinned XMage SubType.PlaneswalkerType inventory, revision
// 492369c7844b8d76479f0393ff9eb6b0b0cf30d7, SubType.java SHA256
// be30aa51ffe000d8bfffe5038b5df426d285a78fdc07061029c9d8d7a01892d2.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub const PLANESWALKER_TYPES: &[&str] = &[
    "Ajani",
    "Aminatou",
    "Angrath",
    "Arlinn",
    "Arzakon",
    "Ashiok",
    "Aurra",
    "Bahamut",
    "Basri",
    "Bolas",
    "Calix",
    "Chandra",
    "Comet",
    "Dack",
    "Dakkon",
    "Daretti",
    "Davriel",
    "Dellian",
    "Dihada",
    "Domri",
    "Dooku",
    "Dovin",
    "Dyfed",
    "Ellywick",
    "Elminster",
    "Elspeth",
    "Estrid",
    "Feroz",
    "Freyalise",
    "Garruk",
    "Gideon",
    "Greensleeves",
    "Grist",
    "Guff",
    "Huatli",
    "Inzerva",
    "Jace",
    "Jared",
    "Jaya",
    "Jeska",
    "Kaito",
    "Karn",
    "Kasmina",
    "Kaya",
    "Kiora",
    "Koth",
    "Liliana",
    "Lolth",
    "Luke",
    "Lukka",
    "Minsc",
    "Mordenkainen",
    "Nahiri",
    "Narset",
    "Niko",
    "Nissa",
    "Nixilis",
    "Obi-Wan",
    "Oko",
    "Quintorius",
    "Ral",
    "Rey",
    "Rowan",
    "Saheeli",
    "Samut",
    "Sarkhan",
    "Serra",
    "Sidious",
    "Sivitri",
    "Snoke",
    "Sorin",
    "Szat",
    "Tamiyo",
    "Tasha",
    "Teferi",
    "Teyo",
    "Tezzeret",
    "Tibalt",
    "Tyvar",
    "Ugin",
    "Urza",
    "Venser",
    "Vivien",
    "Vraska",
    "Vronos",
    "Will",
    "Windgrace",
    "Worzel",
    "Wrenn",
    "Xenagos",
    "Yanggu",
    "Yanling",
    "Yoda",
    "Zariel",
];
#[path = "outside_names.rs"]
pub mod outside_names;
