//! Owned, event-local replacement ordering. Immutable programs stay in the catalogue.
use super::*;
use crate::cards::{AnimationSpec, PlayerCounterKind, ReplacementFilter, ReplacementSpec};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, VecDeque, btree_map::Entry};

/// Printed provider locations for one uninterrupted multi-hit pass. Exact
/// incoming modifiers are sparse. General providers stay in battlefield order
/// and every matching slot is still checked against the live ability layers.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Default)]
struct DamageProviderIndex {
    has_damage_cap: bool,
    players: [Vec<CardId>; 2],
    general: Vec<(usize, CardId)>,
    walkers: [Vec<(usize, CardId)>; 2],
    exact: linear::IdMap<Vec<(usize, CardId)>>,
}

impl DamageProviderIndex {
    fn new(game: &Game) -> Self {
        use crate::cards::StaticAbilityFragment as Fragment;
        let mut index = Self::default();
        for (position, &id) in legality_work::rows(&game.state.static_sources)
            .iter()
            .enumerate()
        {
            let object = &game.state.objects[id as usize];
            if object.zone != Zone::Battlefield
                && !(object.zone == Zone::Command && object.card.is_emblem())
            {
                continue;
            }
            let mut general = false;
            let mut controller = false;
            let mut walker = false;
            let mut exact = false;
            let mut equipment = false;
            for fragment in object.card.static_fragments() {
                match fragment {
                    Fragment::Replacement(
                        _,
                        ReplacementSpec::DoubleDamageToController
                        | ReplacementSpec::PreventCreatureDamageToController(_),
                    ) => controller = true,
                    Fragment::Replacement(
                        _,
                        ReplacementSpec::CapDamageToControllerOrPlaneswalker(_),
                    ) => {
                        controller = true;
                        walker = true;
                        index.has_damage_cap = true;
                    }
                    Fragment::Replacement(
                        _,
                        ReplacementSpec::CapDamageToOtherControlledSubtype { .. },
                    ) => {
                        general = true;
                        index.has_damage_cap = true;
                    }
                    Fragment::Replacement(
                        _,
                        ReplacementSpec::DoubleDamageToSelf
                        | ReplacementSpec::PreventSelfDamageAndRemoveOneCounter(_),
                    ) => exact = true,
                    Fragment::Replacement(
                        _,
                        ReplacementSpec::PreventDamageToEquippedCreature(_)
                        | ReplacementSpec::PreventEquippedDamageByControlledCreatureCount,
                    ) => equipment = true,
                    Fragment::Replacement(..) => general = true,
                    _ => {}
                }
            }
            // A provider with overlapping scopes must occur only once per recipient.
            if general || (walker && (exact || equipment)) || (exact && equipment) {
                index.general.push((position, id));
                for player in &mut index.players {
                    player.push(id);
                }
            } else {
                if controller {
                    index.players[object.controller.index()].push(id);
                }
                if walker {
                    index.walkers[object.controller.index()].push((position, id));
                }
                if exact {
                    index.exact.entry(u128::from(id)).push((position, id));
                }
                if equipment && let Some(bearer) = object.attached_to {
                    index
                        .exact
                        .entry(u128::from(bearer.card))
                        .push((position, id));
                }
            }
        }
        index
    }

    fn candidates(
        &self,
        target: Target,
        walker: impl FnOnce() -> Option<Player>,
    ) -> impl Iterator<Item = CardId> + '_ {
        let mut players = &[][..];
        let mut lists: [&[(usize, CardId)]; 3] = [&[]; 3];
        match target {
            Target::Player(player) => players = &self.players[player.index()],
            Target::Card(id) => {
                lists[0] = &self.general;
                if let Some(exact) = self.exact.get(u128::from(id)) {
                    lists[1] = exact;
                }
                if self.walkers.iter().any(|row| !row.is_empty())
                    && let Some(player) = walker()
                {
                    lists[2] = &self.walkers[player.index()];
                }
            }
            _ => lists[0] = &self.general,
        }
        // Merge only these three ordered streams, preserving the original action order.
        let mut lists = lists.map(legality_work::rows);
        legality_work::rows(players)
            .iter()
            .copied()
            .chain(std::iter::from_fn(move || {
                let (_, slot) = lists
                    .iter()
                    .enumerate()
                    .filter_map(|(slot, row)| row.first().map(|&(position, _)| (position, slot)))
                    .min()?;
                let (&(_, id), rest) = lists[slot].split_first()?;
                lists[slot] = rest;
                Some(id)
            }))
    }
}

#[derive(PartialEq, Eq)]
struct DamageHitKey<'a>(Target, bool, bool, &'a DamageSource);

impl PartialOrd for DamageHitKey<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for DamageHitKey<'_> {
    fn cmp(&self, other: &Self) -> Ordering {
        legality_work::damage_batch_key_comparison();
        Ord::cmp(
            &(self.0, self.1, self.2, self.3),
            &(other.0, other.1, other.2, other.3),
        )
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn loyalty_removed_by_damage(&self, id: CardId, damage: i128) -> u64 {
        use crate::cards::StaticAbilityFragment::ChosenPlaneswalkerDamageLoyaltyFloor;
        use ability_world::CharacteristicWorld as _;

        let loyalty = self.counter_count(id, CounterKind::Loyalty);
        let damage = u128::try_from(damage).capacity("positive damage");
        if damage < u128::from(loyalty) || loyalty == 0 {
            return damage.min(u128::from(loyalty)) as u64;
        }

        let protected = self.state.static_sources.iter().any(|&source| {
            self.state.objects[source as usize]
                .card
                .static_ability_groups()
                .iter()
                .any(|group| {
                    group
                        .fragments
                        .iter()
                        .any(|fragment| matches!(fragment, ChosenPlaneswalkerDamageLoyaltyFloor))
                })
                && self.chosen_controlled_planeswalker(self.object_ref(source), id)
                && self.continuous_fragment_available(source, |fragment| {
                    matches!(fragment, ChosenPlaneswalkerDamageLoyaltyFloor)
                })
        });
        let controller = self.state.objects[id as usize].controller;
        let controls_creature = protected
            && self.state.objects.iter().enumerate().any(|(id, object)| {
                object.zone == Zone::Battlefield
                    && object.controller == controller
                    && self.is_creature(id as CardId)
            });
        loyalty - u64::from(controls_creature)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ResumeMode {
    Program,
    Pending,
    CastCosts,
    ActivationCosts,
    ManaEffects,
    Entry,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ReplacementEffectView {
    pub source: ObjectRef,
    pub source_card: Card,
    pub ability: u16,
}

impl ReplacementEffectView {
    fn spec(self) -> ReplacementSpec {
        *self
            .source_card
            .replacement_effects()
            .nth(usize::from(self.ability))
            .or_rollback("printed replacement ability")
    }
}

/// An instance of a resolved token replacement, lasting through this turn's cleanup.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct TokenDoublerView {
    pub id: u64,
    pub source: ObjectRef,
    pub source_card: Card,
    pub controller: Player,
}

/// An independent replacement that changes who creates a token batch.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct TokenRedirectionView {
    pub id: u64,
    pub source: ObjectRef,
    pub source_card: Card,
    pub controller: Player,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
enum TokenReplacement {
    Printed(ReplacementEffectView),
    Resolved(TokenDoublerView),
    Redirect(TokenRedirectionView),
}

impl TokenReplacement {
    fn action(self) -> Action {
        match self {
            Self::Printed(effect) => Action::ChooseReplacement {
                source: effect.source,
                ability: effect.ability,
            },
            Self::Resolved(effect) => Action::ChooseResolvedTokenReplacement { effect: effect.id },
            Self::Redirect(effect) => Action::ChooseResolvedTokenReplacement { effect: effect.id },
        }
    }
}

/// A resolved effect that doubles damage to a player and their current permanents.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct DamageDoublerView {
    pub id: u64,
    pub source: ObjectRef,
    pub source_card: Card,
    /// The player whose next actual turn expires the effect.
    pub controller: Player,
    pub recipient: Player,
}
/// A resolved replacement that doubles damage from the player's sources through cleanup.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ControlledDamageDoublerView {
    pub id: u64,
    pub source: ObjectRef,
    pub source_card: Card,
    pub controller: Player,
}

/// A resolution-created replacement whose recipient can change controller.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct CreatureDamageRedirectionView {
    pub id: u64,
    pub source: ObjectRef,
    pub source_card: Card,
    pub controller: Player,
    pub recipient: ObjectRef,
    /// Protective scope includes the player and all their permanents, through cleanup.
    #[serde(skip_serializing_if = "is_false")]
    pub player_and_permanents_this_turn: bool,
    /// Use the exact originating Aura's current or last creature attachment.
    #[serde(skip_serializing_if = "is_false")]
    pub follow_source_attachment: bool,
}
/// A resolved noncombat damage increase, independent of its original source.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct NoncombatDamageIncreaseView {
    pub id: u64,
    pub source: ObjectRef,
    pub source_card: Card,
    pub controller: Player,
    pub amount: u32,
}
/// A source-independent increase to damage from the controller's sources of one color.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ColorDamageIncreaseView {
    pub id: u64,
    pub source: ObjectRef,
    pub source_card: Card,
    pub controller: Player,
    pub color: ChoiceColor,
    pub amount: u16,
}
/// Add to positive damage from any source to players or Battles through this turn.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct PlayerOrBattleDamageIncreaseView {
    pub id: u64,
    pub source: ObjectRef,
    pub source_card: Card,
    pub amount: u16,
}
/// A source-independent replacement for counters placed by the controller on their creatures.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct CreatureCounterIncreaseView {
    pub id: u64,
    pub source: ObjectRef,
    pub source_card: Card,
    pub controller: Player,
    pub kind: CounterKind,
    pub amount: u32,
}
/// A resolved, source-independent addition to each positive counter kind on
/// permanents currently controlled by the resolving effect's controller.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct PermanentCounterIncreaseView {
    pub id: u64,
    pub source: ObjectRef,
    pub source_card: Card,
    pub controller: Player,
    pub amount: u32,
}
/// The original spell deals the additional damage. Its target and source facts
/// are captured while the spell is resolving, independently of later card moves.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct PreventionDamageShieldView {
    pub id: u64,
    pub source: DamageSource,
    pub recipient: ObjectRef,
    /// For a finite recipient shield the follow-up is mandatory and has
    /// its own endpoint, independent of the protected permanent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mandatory_target: Option<BoundTarget>,
    pub from_white_spell: bool,
    pub cause_spell_colors: u8,
}
/// A resolved effect preventing damage to its controller or their current creatures this turn.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct CreatureDamageShieldView {
    pub id: u64,
    pub source: ObjectRef,
    pub source_card: Card,
    pub controller: Player,
    #[serde(skip_serializing_if = "CreatureDamageShieldScope::is_default")]
    pub scope: CreatureDamageShieldScope,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum CreatureDamageShieldScope {
    Source,
    NextDamage {
        recipient: BoundTarget,
        remaining: u64,
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        combat_only: bool,
    },
    ToPermanent(ObjectRef),
    /// The shield's source is its exact recipient. This reference identifies the dealer.
    FromPermanentToSource(ObjectRef),
    ToPermanentFromColorless(ObjectRef),
    ToRecipientFromColor {
        recipient: BoundTarget,
        color: crate::cards::ChoiceColor,
    },
    FromPermanent {
        object: ObjectRef,
        combat_only: bool,
    },
    CombatFromOrTo(ObjectRef),
    CombatToPermanent(ObjectRef),
    CreatureSources,
    NonhumanSources,
    SourcesWithColor(u8),
    AllCreatures,
    CombatWithoutKeyword(Keywords),
    CombatWithoutColor(u8),
    ControlledCreatures,
    PlayerAndCreaturesFromCreatures,
    OpposingCreatureSources,
    ControlledCreaturesFromColors(u8),
    CombatSourcesWithPowerAtMost(i128),
    CombatFromCreaturesControlledBy(Player),
    CombatFromAttackers,
    CombatToPlayers,
    CombatExceptEnchantedOrEnchantmentCreatures,
    CombatToControlledSubtype(&'static str),
    ToArtifactCreatures,
    CombatFromOtherCreatures,
    FromPermanentUntilNextTurn(ObjectRef),
    FromOrToPermanentUntilNextTurn(ObjectRef),
}
impl CreatureDamageShieldScope {
    fn is_default(&self) -> bool {
        *self == Self::ControlledCreatures
    }

    pub(super) fn lasts_until_next_turn(self) -> bool {
        matches!(
            self,
            Self::FromPermanentUntilNextTurn(_) | Self::FromOrToPermanentUntilNextTurn(_)
        )
    }
}
pub use rustmage_actions::DamagePreventionKind;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct DamagePreventionView {
    pub source: ObjectRef,
    pub source_card: Card,
    pub kind: DamagePreventionKind,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct DamageEventOrderView {
    pub index: u32,
    pub event: DamageEvent,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct ReplacementChoiceView {
    pub kind: &'static str,
    pub object: Option<ObjectRef>,
    pub counters: Option<Counters>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub player_counters: Option<PlayerCounterPlacementView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proliferate: Option<ProliferateReplacementView>,
    pub tokens: Vec<TokenGroupView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub copy_recipes: Vec<Option<CopyRecipe>>,
    /// Parallel to tokens for Role events; None denotes an unbound replacement addition.
    /// Ordinary token and counter events use an empty vector.
    pub role_attachments: Vec<Option<ObjectRef>>,
    pub effects: Vec<ReplacementEffectView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub resolved_token_effects: Vec<TokenDoublerView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub token_redirections: Vec<TokenRedirectionView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub self_counter_effects: Vec<SelfPlayerCounterReplacement>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub resolved_counter_effects: Vec<CreatureCounterIncreaseView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub resolved_permanent_counter_effects: Vec<PermanentCounterIncreaseView>,
    /// Current public damage event, before the next chosen replacement.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub damage: Option<DamageEvent>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub resolved_damage_effects: Vec<DamageDoublerView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub controlled_damage_doublers: Vec<ControlledDamageDoublerView>,
    /// Exact minus-one counters that already replaced hits in this damage batch.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub damage_replaced_with_minus_counters: Vec<CounterPlacementView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub creature_damage_redirections: Vec<CreatureDamageRedirectionView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub noncombat_damage_increases: Vec<NoncombatDamageIncreaseView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub color_damage_increases: Vec<ColorDamageIncreaseView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub player_or_battle_damage_increases: Vec<PlayerOrBattleDamageIncreaseView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub damage_preventions: Vec<DamagePreventionView>,
    /// Exact pending heals applied before the simultaneous final damage batch.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub heals_before_damage: Vec<ObjectRef>,
    /// Exact additional effects of applied prevention, performed after damage.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub damage_counters: Vec<(ObjectRef, Player, u64)>,
    /// Pending counters owed once per prevention ability and exact damage source.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub damage_source_counters: Vec<DamageSourceCounterView>,
    /// Simultaneous damage already replaced, before clamping to counters remaining.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub damage_counter_removals: Vec<(ObjectRef, CounterKind, u128)>,
    /// Opponent and amount for each mill scheduled by damage prevention.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub damage_mills: Vec<(Player, u128)>,
    /// Actual prevention accumulated by shield in the current simultaneous batch.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub prevented_for_damage: Vec<(u64, i128)>,
    /// Guaranteed follow-up events from prevention in the current batch.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub reflected_damage: Vec<DamageEvent>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub damage_event_order: Vec<DamageEventOrderView>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct DamageSourceCounterView {
    pub recipient: ObjectRef,
    pub placed_by: Player,
    pub kind: CounterKind,
    pub prevention_ability: u16,
    pub damage_source: ObjectRef,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ProliferateReplacementView {
    pub player: Player,
    pub amount: u128,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct PlayerCounterPlacementView {
    pub player: Player,
    pub kind: crate::cards::PlayerCounterKind,
    pub amount: u64,
    /// All still-pending positive kinds when the affected player's event contains several.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub simultaneous: Option<crate::cards::PlayerCounters>,
    pub placed_by: Player,
    /// False for a cost event, including after amount replacements.
    pub effect: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct CounterPlacement {
    pub object: ObjectRef,
    pub placed_by: Player,
    pub card: Card,
    pub owner: Player,
    pub controller: Player,
    pub protector: Option<Player>,
    pub subtypes: GrantedSubtypes,
    pub kind: u16,
    pub power: i128,
    pub amount: Counters,
    pub effect: bool,
    pub entry_index: Option<usize>,
    /// Life paid for Phyrexian mana symbols by this exact entrant's cast.
    pub phyrexian_life: u16,
    pub private: bool,
}
/// A replacement owned by the exact resolving effect that produced its event.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct SelfPlayerCounterReplacement {
    pub origin_stack_id: u64,
    pub effect: u16,
    pub player: Player,
    pub kind: crate::cards::PlayerCounterKind,
    pub factor: u32,
    pub add: u32,
    pub redirect_player: Option<Player>,
    pub redirect_kind: Option<crate::cards::PlayerCounterKind>,
    pub split: &'static [crate::cards::PlayerCounterSplit],
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct CounterBatch {
    // Player poison additions commit with the permanent placements after all
    // permanent replacement choices have completed.
    player_events: player_counter_events::PlayerCounterEvents,
    self_effects: legality_work::Rows<SelfPlayerCounterReplacement>,
    player_placed_by: Option<Player>,
    player_effect: [bool; 2],
    next_player: usize,
    proliferated: Option<Player>,
    completion: Option<Box<CounterCompletion>>,
    placements: legality_work::Rows<CounterPlacement>,
    next: usize,
    used: legality_work::Rows<CounterReplacementId>,
}

impl CounterBatch {
    fn current_player_events(&self) -> &[player_counter_events::PlayerCounterEvent] {
        let pending = &self.player_events.events()[self.next_player..];
        if !self.self_effects.is_empty() {
            // A self-replacement can split or redirect an individual event.
            // Its descendants keep independent event identities.
            return &pending[..1];
        }
        // Plain arrivals are staged in APNAP order with at most one row per
        // kind for each player. Toxic stages one poison total per player.
        let count = pending
            .iter()
            .take_while(|event| event.player == pending[0].player)
            .count();
        &pending[..count]
    }

    fn simultaneous_player_counters(&self) -> Option<crate::cards::PlayerCounters> {
        let mut counters = crate::cards::PlayerCounters::default();
        let mut kinds = 0;
        for event in self
            .current_player_events()
            .iter()
            .filter(|event| event.amount != 0)
        {
            counters.set(event.kind, event.amount);
            kinds += 1;
        }
        (kinds > 1).then_some(counters)
    }

    // A replacement can be used at most once for this event. Preserve
    // the original identities across redirected and split events.
    fn remaining_self_effects(
        &self,
        player: Player,
        kind: PlayerCounterKind,
    ) -> Vec<SelfPlayerCounterReplacement> {
        let event = &self.player_events.events()[self.next_player];
        if event.amount == 0 {
            return Vec::new();
        }
        let key = |origin: u64, effect: u16| (u128::from(origin) << 16) | u128::from(effect);
        let mut applied = linear::IdSet::default();
        for e in &event.applied_self {
            applied.insert(key(e.origin_stack_id, e.index));
        }
        legality_work::rows(&self.self_effects)
            .iter()
            .filter(|e| {
                e.player == player
                    && e.kind == kind
                    && !applied.contains(key(e.origin_stack_id, e.effect))
            })
            .copied()
            .collect()
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CounterReplacementId {
    Printed(ObjectRef, u16),
    Resolved(u64),
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy)]
pub(super) enum CounterReplacement {
    Printed(ReplacementEffectView),
    Resolved(CreatureCounterIncreaseView),
    ResolvedPermanent(PermanentCounterIncreaseView),
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CounterReplacement {
    fn id(self) -> CounterReplacementId {
        match self {
            Self::Printed(effect) => CounterReplacementId::Printed(effect.source, effect.ability),
            Self::Resolved(effect) => CounterReplacementId::Resolved(effect.id),
            Self::ResolvedPermanent(effect) => CounterReplacementId::Resolved(effect.id),
        }
    }
    fn key(self) -> u128 {
        match self.id() {
            CounterReplacementId::Printed(source, slot) => printed_key((source, slot)),
            CounterReplacementId::Resolved(id) => resolved_key(id),
        }
    }

    fn spec(self) -> ReplacementSpec {
        match self {
            Self::Printed(effect) => effect.spec(),
            Self::Resolved(effect) => ReplacementSpec::Counters {
                filter: ReplacementFilter::Creature,
                kind: Some(effect.kind),
                factor: 1,
                add: effect.amount,
                effects_only: false,
            },
            Self::ResolvedPermanent(effect) => ReplacementSpec::Counters {
                filter: ReplacementFilter::Permanent,
                kind: None,
                factor: 1,
                add: effect.amount,
                effects_only: false,
            },
        }
    }

    fn apply(self, placement: &mut CounterPlacement) {
        modify_counter(self.spec(), placement);
    }
    fn action(self) -> Action {
        match self.id() {
            CounterReplacementId::Printed(source, ability) => {
                Action::ChooseReplacement { source, ability }
            }
            CounterReplacementId::Resolved(effect) => {
                Action::ChooseResolvedCounterReplacement { effect }
            }
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn apply_own_player_counter_replacement(
    batch: &mut CounterBatch,
    effect: SelfPlayerCounterReplacement,
    active: Player,
) {
    let event = &batch.player_events.events()[batch.next_player];
    let event_id = event.id;
    let player = event.player;
    let kind = event.kind;
    let amount = event.amount;
    let scale = |factor: u32, add: u32| {
        amount
            .checked_mul(u64::from(factor))
            .and_then(|n| n.checked_add(u64::from(add)))
            .capacity("self counter replacement exhausted")
    };
    let outcomes: Vec<_> = if effect.split.is_empty() {
        vec![player_counter_events::CounterDestination {
            player: effect.redirect_player.unwrap_or(player),
            kind: effect.redirect_kind.unwrap_or(kind),
            amount: scale(effect.factor, effect.add),
        }]
    } else {
        effect
            .split
            .iter()
            .map(|out| player_counter_events::CounterDestination {
                player: if out.to_opponent {
                    player.other()
                } else {
                    player
                },
                kind: out.kind.unwrap_or(kind),
                amount: scale(out.factor, out.add),
            })
            .collect()
    };
    assert!(batch.player_events.apply_self(
        event_id,
        player_counter_events::EffectIdentity {
            origin_stack_id: effect.origin_stack_id,
            index: effect.effect
        },
        &outcomes
    ));
    batch
        .player_events
        .prioritize_active_from(batch.next_player, active);
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn current_player_counter(
    batch: &CounterBatch,
    active: Player,
) -> Option<(Player, crate::cards::PlayerCounterKind)> {
    let event = batch.player_events.events().get(batch.next_player)?;
    if batch.next < batch.placements.len()
        && !(event.player == active && batch.placements[batch.next].controller != active)
    {
        return None;
    }
    Some((event.player, event.kind))
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(
    clippy::large_enum_variant,
    reason = "The completion is already boxed as a whole; keep one allocation for reflexive packets"
)]
enum CounterCompletion {
    Keyword {
        object: ObjectRef,
        event: TriggerCondition,
    },
    Monstrosity {
        object: ObjectRef,
        amount: u32,
    },
    Reflexive(CounterTriggerCompletion),
    NextEndStep(CounterTriggerCompletion),
    ColorRecipients {
        packet: u64,
    },
    MoveFromSource {
        source: ObjectRef,
        requested: Counters,
    },
    MovePlusOneFromCohort {
        donors: SharedVec<(ObjectRef, u64)>,
    },
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct CounterTriggerCompletion {
    item: SpellView,
    kind: CounterKind,
    ability: u16,
}
pub use rustmage_card_types::engine::replacements::TokenGroupView;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct RoleReflexiveCompletion {
    pub recipient: ObjectRef,
    pub token: Card,
    pub item: SpellView,
    pub ability: u16,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum TokenCompletion {
    None,
    /// The first copy group was created by embalm. Added groups are independent.
    Embalm,
    /// Internal result of one owner's part of a simultaneous creation event.
    CollectSimultaneous,
    AttackThisCombat(Option<(ObjectRef, Keywords)>),
    CounterOtherWizards,
    Suspect,
    RememberEntrants,
    /// Each actual created object deals the original sampled amount to the creator.
    DamageCreator(i128),
    /// Only tokens actually created from this recipe acquire these exile links.
    LinkExilesToCopiedTrigger {
        group: std::num::NonZeroU32,
        exiled: Box<[ObjectRef]>,
    },
    RecordCreatedAura,
    Counters {
        kind: CounterKind,
        amount: u64,
    },
    /// The creation instruction supplies counters to all resulting tokens on entry.
    EntryCounters {
        kind: CounterKind,
        amount: u64,
    },
    PostEntryCounters {
        kind: CounterKind,
        amount: AmountValue,
    },
    CounterSet(Box<Counters>),
    /// Evaluate the controller's graveyard after this creation event completes.
    GraveyardGroups(std::num::NonZeroU16),
    TemporaryCopy(Box<SpellView>),
    CopiedSagaLore {
        maximum: u8,
    },
    TemporaryTokens(Box<temporary_tokens::TokenInstructions>),
    AnimateNoncreatures(AnimationSpec),
    Keywords {
        source: ObjectRef,
        keywords: Keywords,
    },
    Reflexive {
        item: Box<SpellView>,
        ability: u16,
    },
    ReflexiveCreated {
        item: Box<SpellView>,
        ability: u16,
    },
    SourceDeparture {
        item: Box<SpellView>,
        ability: u16,
    },
    WatchForPrivateExileReturn {
        item: Box<SpellView>,
        ability: u16,
        returning: Option<Box<ReturnLinkView>>,
    },
    JobAttach(ObjectRef),
    OptionalAttachSource(ObjectRef),
    /// Creation precedes attachment; an absent/illegal recipient leaves tokens intact.
    AttachCreatedTo(ObjectRef),
    RoleAttach(ObjectRef),
    RoleReflexive(Box<RoleReflexiveCompletion>),
    /// One mass creation event; original group indices retain exact recipients.
    RoleAttachMany(legality_work::Rows<ObjectRef>),
    Mobilize,
    Attacking,
    AttackingOpponentOrPlaneswalker,
    Blocking(ObjectRef),
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl TokenCompletion {
    fn visit_owned_packets(&mut self, visit: &mut impl FnMut(&mut SpellView)) {
        match self {
            Self::TemporaryCopy(item)
            | Self::Reflexive { item, .. }
            | Self::ReflexiveCreated { item, .. }
            | Self::SourceDeparture { item, .. }
            | Self::WatchForPrivateExileReturn { item, .. } => visit(item),
            Self::TemporaryTokens(context) => visit(&mut context.item),
            Self::RoleReflexive(context) => visit(&mut context.item),
            _ => (),
        }
    }

    fn owned_bytes(&self) -> usize {
        match self {
            TokenCompletion::TemporaryTokens(context) => {
                std::mem::size_of::<temporary_tokens::TokenInstructions>()
                    + context.item.owned_bytes()
            }
            TokenCompletion::CounterSet(counters) => {
                std::mem::size_of::<Counters>() + counters.owned_bytes()
            }
            TokenCompletion::TemporaryCopy(item)
            | TokenCompletion::Reflexive { item, .. }
            | TokenCompletion::ReflexiveCreated { item, .. }
            | TokenCompletion::SourceDeparture { item, .. } => {
                std::mem::size_of::<SpellView>() + item.owned_bytes()
            }
            TokenCompletion::WatchForPrivateExileReturn {
                item, returning, ..
            } => {
                std::mem::size_of::<SpellView>()
                    + item.owned_bytes()
                    + returning.as_ref().map_or(0, |link| {
                        std::mem::size_of::<ReturnLinkView>() + link.companions_bytes()
                    })
            }
            TokenCompletion::RoleReflexive(c) => {
                std::mem::size_of::<RoleReflexiveCompletion>() + c.item.owned_bytes()
            }
            TokenCompletion::RoleAttachMany(recipients) => {
                std::mem::size_of_val(recipients.as_slice())
            }
            TokenCompletion::LinkExilesToCopiedTrigger { exiled, .. } => {
                std::mem::size_of_val(exiled.as_ref())
            }
            _ => 0,
        }
    }
}
/// Printed replacement abilities that were active immediately before a
/// simultaneous departure. The exact source and any copy information can
/// disappear before a player chooses the order of the modified event.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct FrozenTokenSource {
    player: Player,
    effect: ReplacementEffectView,
    words: TextChanges,
    attached: Option<Box<CopyRecipe>>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct TokenSources {
    printed: legality_work::Rows<FrozenTokenSource>,
    pub(super) entries: death_entries::Sources,
}

impl TokenSources {
    pub(super) fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.entries.bytes()
            + self.printed.len() * std::mem::size_of::<FrozenTokenSource>()
            + self
                .printed
                .iter()
                .filter(|row| row.attached.is_some())
                .count()
                * std::mem::size_of::<CopyRecipe>()
    }
}
pub(super) type FrozenTokenSources = std::sync::Arc<TokenSources>;

/// A death replacement describes the token before any simultaneous departures.
/// Carry the compact source words until the group needs its copiable recipe.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct DeathToken {
    player: Player,
    token: Card,
    words: TextChanges,
}

impl DeathToken {
    pub(super) fn new(provider: &Object, token: Card) -> Self {
        Self {
            player: provider.controller,
            token,
            words: provider.text_changes,
        }
    }
}

type TokenCreation = (Player, TokenGroupView, Option<CopyRecipe>);

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct TokenBatch {
    frozen: Option<FrozenTokenSources>,
    first_this_turn: Option<bool>,
    optional: Option<ReplacementEffectView>,
    /// Exact applicable effects for this suspended decision, in menu order.
    offered: Option<Box<[TokenReplacement]>>,
    recipes: legality_work::Rows<Option<CopyRecipe>>,
    player: Player,
    /// The intended player before any change to who creates the tokens.
    original_player: Player,
    groups: legality_work::Rows<TokenGroupView>,
    effect: bool,
    used: legality_work::Rows<TokenReplacement>,
    completion: TokenCompletion,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl TokenBatch {
    fn fixed(
        player: Player,
        token: Card,
        amount: u128,
        tapped: bool,
        completion: TokenCompletion,
    ) -> Self {
        Self {
            first_this_turn: None,
            optional: None,
            offered: None,
            frozen: None,
            recipes: Default::default(),
            player,
            original_player: player,
            groups: vec![TokenGroupView {
                token,
                amount,
                tapped,
            }]
            .into(),
            effect: true,
            used: Default::default(),
            completion,
        }
    }
    fn copy(
        player: Player,
        recipe: CopyRecipe,
        amount: u128,
        tapped: bool,
        completion: TokenCompletion,
    ) -> Self {
        Self {
            first_this_turn: None,
            optional: None,
            offered: None,
            frozen: None,
            recipes: vec![Some(recipe)].into(),
            player,
            original_player: player,
            groups: vec![TokenGroupView {
                token: recipe.definition,
                amount,
                tapped,
            }]
            .into(),
            effect: true,
            used: Default::default(),
            completion,
        }
    }

    fn offered_replacements(&self) -> &[TokenReplacement] {
        legality_work::rows(
            self.offered
                .as_deref()
                .or_rollback("token replacement offers"),
        )
    }

    fn replace_embalmed_group(&mut self) {
        if matches!(self.completion, TokenCompletion::Embalm) {
            self.completion = TokenCompletion::None;
        }
    }

    // An empty recipe list represents an entire batch of printed tokens.
    // Materialize its parallel rows only when a replacement needs exceptions.
    fn prepare_token_recipes(&mut self, replacement: Option<CopyRecipe>) {
        if replacement.is_some() && self.recipes.is_empty() {
            self.recipes = legality_work::table(None, self.groups.len()).into();
        }
    }

    fn replace_matching_token_recipes(
        &mut self,
        kinds: u16,
        token: Card,
        replacement: Option<CopyRecipe>,
    ) {
        self.prepare_token_recipes(replacement);
        for index in 0..self.groups.len() {
            if self.group_matches_kinds(index, kinds) {
                if index == 0 {
                    self.replace_embalmed_group();
                }
                self.groups[index].token = token;
                if let Some(recipe) = self.recipes.get_mut(index) {
                    *recipe = replacement;
                }
            }
        }
    }

    fn group_matches_kinds(&self, index: usize, kinds: u16) -> bool {
        kinds == 0
            || self
                .recipes
                .get(index)
                .and_then(|recipe| *recipe)
                .map_or_else(|| self.groups[index].token.kind_mask(), CopyRecipe::kinds)
                & kinds
                != 0
    }

    fn has_matching_group(&self, kinds: u16) -> bool {
        legality_work::rows(&self.groups)
            .iter()
            .enumerate()
            .any(|(index, group)| group.amount > 0 && self.group_matches_kinds(index, kinds))
    }

    fn first_group_with_subtype(&self, subtype: &str) -> Option<&TokenGroupView> {
        legality_work::rows(&self.groups)
            .iter()
            .enumerate()
            .find_map(|(index, group)| {
                (group.amount > 0
                    && self.recipes.get(index).copied().flatten().map_or_else(
                        || group.token.has_subtype(subtype),
                        |recipe| subtypes::token_recipe_has_subtype(recipe, subtype),
                    ))
                .then_some(group)
            })
    }

    fn multiply_groups(&mut self, kinds: u16, factor: u32) {
        for index in 0..self.groups.len() {
            if self.group_matches_kinds(index, kinds) {
                let group = &mut self.groups[index];
                group.amount = group
                    .amount
                    .checked_mul(u128::from(factor))
                    .capacity("replacement token quantity exhausted");
            }
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DamageReplacementId {
    Printed(ObjectRef, u16),
    Resolved(u64),
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DamageReplacement {
    Printed(ReplacementEffectView),
    Resolved(DamageDoublerView),
    DoubleControlled(ControlledDamageDoublerView),
    Redirect(CreatureDamageRedirectionView),
    Increase(NoncombatDamageIncreaseView),
    IncreaseByColor(ColorDamageIncreaseView),
    IncreaseToPlayerOrBattle(PlayerOrBattleDamageIncreaseView),
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
enum DamageStep {
    Done,
    Choose(Player),
    Replace(DamageReplacement),
    Prevent(DamagePreventionView),
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl DamageReplacement {
    fn id(self) -> DamageReplacementId {
        match self {
            Self::Printed(effect) => DamageReplacementId::Printed(effect.source, effect.ability),
            Self::Resolved(effect) => DamageReplacementId::Resolved(effect.id),
            Self::DoubleControlled(effect) => DamageReplacementId::Resolved(effect.id),
            Self::Redirect(effect) => DamageReplacementId::Resolved(effect.id),
            Self::Increase(effect) => DamageReplacementId::Resolved(effect.id),
            Self::IncreaseByColor(effect) => DamageReplacementId::Resolved(effect.id),
            Self::IncreaseToPlayerOrBattle(effect) => DamageReplacementId::Resolved(effect.id),
        }
    }
}
// Record the result when the event pauses. Reading the offer must never
// rerun every replacement and prevention rule for each simultaneous hit.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DamageOrder {
    Undecided,
    Choosing,
    Ordered,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct DamageHistory {
    index: usize,
    used: legality_work::Rows<DamageReplacementId>,
    preventions: legality_work::Rows<(ObjectRef, DamagePreventionKind)>,
}
/// Counts positive unprocessed hits, including the current hit. A witness
/// for a different target can ignore the current hit because it shares
/// the recipient being queried.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct DamageRedirectionRecipients {
    by_player: [usize; 2],
    by_target: linear::IdMap<usize>,
    counter_prevention: Option<Box<CounterPreventionIndex>>,
}

/// The printed fixed-one effects cover each currently affected recipient as a
/// group. Index their hits only in batches that actually enter that path.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct CounterPreventionIndex {
    positions: linear::IdMap<BTreeSet<usize>>,
    applied: linear::IdMap<bool>,
}

impl CounterPreventionIndex {
    const CLASSES: u128 = 4;

    fn target_key(target: Target) -> u128 {
        linear::target(target) * Self::CLASSES
    }

    fn position_key(event: &DamageEvent) -> Option<u128> {
        if !event.preventable {
            return None;
        }
        // These are the source distinctions in DamageProhibitions. A rule
        // can change during the batch without reclassifying its pending hits.
        let class = if !event.combat {
            0
        } else if !event.source.facts.is_creature() {
            1
        } else {
            2 + event.source.controller.index() as u128
        };
        Some(Self::target_key(event.target) + class)
    }
}

impl DamageRedirectionRecipients {
    fn record(&mut self, player: Player, event: &DamageEvent, position: usize) {
        self.by_player[player.index()] += 1;
        *self.by_target.entry(linear::target(event.target)) += 1;
        if let Some(prevention) = &mut self.counter_prevention
            && let Some(key) = CounterPreventionIndex::position_key(event)
        {
            prevention.positions.entry(key).insert(position);
        }
    }

    fn remove(&mut self, player: Player, event: &DamageEvent, position: usize) {
        self.remove_count(player, event.target, 1);
        if let Some(prevention) = &mut self.counter_prevention
            && let Some(key) = CounterPreventionIndex::position_key(event)
        {
            prevention.positions.entry(key).remove(&position);
        }
    }

    fn remove_count(&mut self, player: Player, target: Target, amount: usize) {
        self.by_player[player.index()] -= amount;
        *self.by_target.entry(linear::target(target)) -= amount;
    }

    fn has_other(&self, player: Player, target: Target) -> bool {
        legality_work::damage_redirection_suffix_rows(1);
        self.by_player[player.index()]
            > self
                .by_target
                .get(linear::target(target))
                .copied()
                .unwrap_or(0)
    }

    fn owned_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.by_target.owned_bytes()
            + self.counter_prevention.as_ref().map_or(0, |index| {
                std::mem::size_of::<CounterPreventionIndex>()
                    + index.applied.owned_bytes()
                    + index.positions.owned_bytes()
                    + index
                        .positions
                        .values()
                        .iter()
                        .map(|rows| {
                            // Account for sparse tree nodes as well as the stored slots.
                            if rows.is_empty() {
                                0
                            } else {
                                (16 + 6 * rows.len()) * std::mem::size_of::<usize>()
                            }
                        })
                        .sum::<usize>()
            })
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct DamageBatch {
    // Only needed when a player switches between simultaneous hits after
    // applying a replacement to one of them.
    paused: Option<SharedVec<DamageHistory>>,
    events: legality_work::Rows<DamageEvent>,
    /// Exact resolving instruction which owns the player-damage result.
    remembering: Option<u64>,
    cause_spell_colors: u8,
    heals: legality_work::Rows<ObjectRef>,
    damage_counters: legality_work::Rows<DamageCounterReceipt>,
    replacement_counter_placements: legality_work::Rows<CounterPlacement>,
    damage_mills: legality_work::Rows<(Player, u128)>,
    prevention_triggers: Option<SharedVec<DamagePreventionReceipt>>,
    prevented_for_tokens: Option<SharedVec<(u64, u128)>>,
    prevented_for_damage: Option<SharedVec<(u64, i128)>>,
    reflected_damage: Option<SharedVec<(DamageEvent, u8)>>,
    /// A fresh, single-hit batch awaiting its source controller's decision.
    optional_damage_recipient: Option<ObjectRef>,
    /// Retire each whole-event shield after all simultaneous recipients.
    whole_event_shields: Option<SharedVec<(u64, DamageEvent)>>,
    used_preventions: legality_work::Rows<(ObjectRef, DamagePreventionKind)>,
    /// Each protected player chooses one such destination for the whole simultaneous batch.
    chosen_player_redirection: [Option<u64>; 2],
    redirect_recipients: Option<Box<DamageRedirectionRecipients>>,
    order: DamageOrder,
    next: usize,
    used: legality_work::Rows<DamageReplacementId>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DamageCounterReceipt {
    DamageAmount(ObjectRef, Player, u64),
    OncePerSource(DamageSourceCounterView),
}
impl DamageBatch {
    fn ordered(events: Vec<DamageEvent>, remembering: Option<u64>, cause_spell_colors: u8) -> Self {
        Self {
            paused: None,
            events: events.into(),
            remembering,
            cause_spell_colors,
            heals: Default::default(),
            damage_counters: Default::default(),
            replacement_counter_placements: Default::default(),
            damage_mills: Default::default(),
            prevention_triggers: None,
            prevented_for_tokens: None,
            prevented_for_damage: None,
            reflected_damage: None,
            optional_damage_recipient: None,
            whole_event_shields: None,
            used_preventions: Default::default(),
            chosen_player_redirection: [None; 2],
            redirect_recipients: None,
            order: DamageOrder::Undecided,
            next: 0,
            used: Default::default(),
        }
    }

    fn index_redirection_recipients(&mut self, game: &Game) {
        if !game.state.roles.as_ref().is_some_and(|roles| {
            roles
                .creature_damage_redirections
                .as_ref()
                .is_some_and(|rows| {
                    rows.iter()
                        .any(|effect| effect.player_and_permanents_this_turn)
                })
        }) {
            return;
        }
        self.index_unfinished_recipients(game);
    }

    fn index_unfinished_recipients(&mut self, game: &Game) {
        let remaining = &self.events[self.next..];
        legality_work::damage_redirection_suffix_rows(remaining.len());
        let mut recipients = DamageRedirectionRecipients::default();
        for (slot, event) in remaining
            .iter()
            .enumerate()
            .filter(|(_, event)| event.amount > 0)
        {
            recipients.record(
                game.damage_recipient_controller(event),
                event,
                self.next + slot,
            );
        }
        self.redirect_recipients = Some(Box::new(recipients));
    }

    fn index_counter_prevention(&mut self, game: &Game) {
        if self.redirect_recipients.is_none() {
            self.index_unfinished_recipients(game);
        }
        let recipients = self
            .redirect_recipients
            .as_mut()
            .or_rollback("damage recipient inventory");
        if recipients.counter_prevention.is_none() {
            let mut index = CounterPreventionIndex::default();
            let remaining = &self.events[self.next..];
            legality_work::damage_redirection_suffix_rows(remaining.len());
            for (slot, event) in remaining
                .iter()
                .enumerate()
                .filter(|(_, event)| event.amount > 0)
            {
                if let Some(key) = CounterPreventionIndex::position_key(event) {
                    index.positions.entry(key).insert(self.next + slot);
                }
            }
            recipients.counter_prevention = Some(Box::new(index));
        }
    }

    fn change_redirection_recipient(&mut self, game: &Game, before: DamageEvent) {
        let Some(recipients) = &mut self.redirect_recipients else {
            return;
        };
        let after = self.events[self.next];
        if before.target == after.target && (before.amount > 0) == (after.amount > 0) {
            return;
        }
        if before.amount > 0 {
            recipients.remove(
                game.damage_recipient_controller(&before),
                &before,
                self.next,
            );
        }
        if after.amount > 0 {
            recipients.record(game.damage_recipient_controller(&after), &after, self.next);
        }
    }

    fn finish_hit(&mut self, game: &Game) {
        if let Some(recipients) = &mut self.redirect_recipients {
            let event = self.events[self.next];
            if event.amount > 0 {
                recipients.remove(game.damage_recipient_controller(&event), &event, self.next);
            }
        }
        self.next += 1;
    }

    fn recipient_index_bytes(&self) -> usize {
        self.redirect_recipients
            .as_deref()
            .map_or(0, DamageRedirectionRecipients::owned_bytes)
    }

    fn same_recipient_hits(&self) -> impl Iterator<Item = (usize, &DamageEvent)> + Clone {
        let target = self.events[self.next].target;
        self.events
            .iter()
            .enumerate()
            .skip(self.next)
            .filter(move |(_, hit)| hit.target == target && hit.amount > 0)
    }

    fn offers_damage_event(&self, index: u32) -> bool {
        let index = index as usize;
        self.order == DamageOrder::Choosing
            && index >= self.next
            && self
                .events
                .get(index)
                .is_some_and(|hit| hit.amount > 0 && hit.target == self.events[self.next].target)
    }

    fn damage_event_order(&self) -> Vec<DamageEventOrderView> {
        if self.order != DamageOrder::Choosing {
            return Vec::new();
        }
        self.same_recipient_hits()
            .map(|(index, &event)| DamageEventOrderView {
                index: u32::try_from(index).capacity("owned damage event index"),
                event,
            })
            .collect()
    }

    fn take_history(&mut self, index: usize) -> Option<DamageHistory> {
        let paused = self.paused.as_mut()?;
        let slot = paused.iter().position(|h| h.index == index)?;
        let history = paused.swap_remove(slot);
        if paused.is_empty() {
            self.paused = None;
        }
        Some(history)
    }

    fn resume_hit(&mut self, history: Option<DamageHistory>) {
        if let Some(history) = history {
            self.used = history.used;
            self.used_preventions.extend(history.preventions);
        }
    }

    fn select_hit(&mut self, index: usize) {
        if index != self.next {
            let next = self.take_history(index);
            // A shield counter covers every simultaneous hit to its permanent.
            // Other replacement histories belong only to their individual hit.
            let preventions: legality_work::Rows<_> = self
                .used_preventions
                .iter()
                .copied()
                .filter(|(_, kind)| *kind != DamagePreventionKind::ShieldCounter)
                .collect();
            if !self.used.is_empty() || !preventions.is_empty() {
                self.paused
                    .get_or_insert_with(Default::default)
                    .push(DamageHistory {
                        index,
                        used: std::mem::take(&mut self.used),
                        preventions,
                    });
                self.used_preventions
                    .retain(|(_, kind)| *kind == DamagePreventionKind::ShieldCounter);
            }
            self.resume_hit(next);
            // The two positive hits keep their recipient, but their prevention
            // classes can differ when the player orders them.
            if let Some(prevention) = self
                .redirect_recipients
                .as_mut()
                .and_then(|recipients| recipients.counter_prevention.as_mut())
            {
                let first = CounterPreventionIndex::position_key(&self.events[self.next]);
                let second = CounterPreventionIndex::position_key(&self.events[index]);
                if first != second {
                    for (key, from, to) in [(first, self.next, index), (second, index, self.next)] {
                        if let Some(key) = key {
                            let positions = prevention.positions.entry(key);
                            positions.remove(&from);
                            positions.insert(to);
                        }
                    }
                }
            }
            self.events.swap(self.next, index);
        }
        self.order = DamageOrder::Ordered;
    }

    fn paused_bytes(&self) -> usize {
        self.paused
            .iter()
            .flat_map(|rows| rows.iter())
            .map(|history| {
                std::mem::size_of::<DamageHistory>()
                    + history.used.len() * std::mem::size_of::<DamageReplacementId>()
                    + history.preventions.len()
                        * std::mem::size_of::<(ObjectRef, DamagePreventionKind)>()
            })
            .sum()
    }

    fn source_receipt_bytes(&self) -> usize {
        self.prevented_for_tokens
            .as_ref()
            .map_or(0, |rows| rows.len() * std::mem::size_of::<(u64, u128)>())
            + self
                .prevented_for_damage
                .as_ref()
                .map_or(0, |rows| rows.len() * std::mem::size_of::<(u64, i128)>())
            + self.reflected_damage.as_ref().map_or(0, |rows| {
                rows.len() * std::mem::size_of::<(DamageEvent, u8)>()
            })
            + self.whole_event_shields.as_ref().map_or(0, |rows| {
                rows.len() * std::mem::size_of::<(u64, DamageEvent)>()
            })
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct DamagePreventionReceipt {
    effect: ReplacementEffectView,
    amount: u128,
    removal: Option<CounterKind>,
    packet: Option<Box<SpellView>>,
}
fn visit_prevention_triggers(
    receipts: &mut Option<SharedVec<DamagePreventionReceipt>>,
    visit: &mut impl FnMut(&mut SpellView),
) {
    if let Some(receipts) = receipts {
        for receipt in receipts {
            if let Some(packet) = &mut receipt.packet {
                visit(packet);
            }
        }
    }
}

fn prevention_trigger_bytes(receipts: &Option<SharedVec<DamagePreventionReceipt>>) -> usize {
    receipts.as_ref().map_or(0, |receipts| {
        receipts.len() * std::mem::size_of::<DamagePreventionReceipt>()
            + receipts
                .iter()
                .filter_map(|receipt| receipt.packet.as_deref())
                .map(|packet| std::mem::size_of::<SpellView>() + packet.owned_bytes())
                .sum::<usize>()
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct ProliferateBatch {
    player: Player,
    amount: u128,
    used: legality_work::Rows<(ObjectRef, u16)>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
enum Event {
    Proliferate(ProliferateBatch),
    Damage(DamageBatch),
    Counters(CounterBatch),
    Tokens(TokenBatch),
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
enum Work {
    /// Exact links captured on departure. Build their entry previews only once
    /// the preceding token batch has committed every entry replacement.
    LinkedExileReturns(legality_work::Rows<ExileLink>),
    SimultaneousTokens {
        ready: legality_work::Rows<TokenBatch>,
        remaining: VecDeque<TokenBatch>,
    },
    /// Exact token results; surrounding instructions wait for entry choices.
    CreatedTokens {
        player: Player,
        created: legality_work::Rows<ObjectRef>,
        completion: Box<TokenCompletion>,
    },
    /// Continue only after token creation and entry replacements have committed.
    CopiedSagaLore {
        player: Player,
        created: legality_work::Rows<ObjectRef>,
        next: usize,
        maximum: u8,
    },
    AmassSubtype {
        source: ObjectRef,
        recipient: ObjectRef,
        subtype: &'static [&'static str; 1],
    },
    CreatedGraveyardCounters {
        player: Player,
        created: legality_work::Rows<ObjectRef>,
        group: std::num::NonZeroU16,
    },
    Damage(DamageBatch),
    DamageCounters(legality_work::Rows<DamageCounterReceipt>),
    DamageMills(legality_work::Rows<(Player, u128)>),
    /// Other simultaneous damage results wait for their counter placements.
    DamageResults {
        events: legality_work::Rows<DamageEvent>,
        remembering: Option<u64>,
        results: DamageResults,
        prevention_triggers: Option<SharedVec<DamagePreventionReceipt>>,
    },
    Counters(CounterBatch),
    Tokens(TokenBatch),
    RandomGraveyardCopy {
        player: Player,
    },
    Proliferate(ProliferateBatch),
    DestroyAndCreate {
        targets: legality_work::Rows<BoundTarget>,
        token: Card,
        amount: u16,
    },
    EmptyExplore {
        explorer: ExplorerView,
        counter_added: bool,
    },
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ReplacementState {
    work: VecDeque<Work>,
    active: Option<Event>,
    attachment: Option<(ObjectRef, legality_work::Rows<ObjectRef>, bool)>,
    resume: Option<Pending>,
    mode: ResumeMode,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ReplacementState {
    pub(super) fn defer_linked_exile_returns(&mut self, links: Vec<ExileLink>) {
        self.work.push_back(Work::LinkedExileReturns(links.into()));
    }

    pub(super) fn visit_owned_packets(&mut self, visit: &mut impl FnMut(&mut SpellView)) {
        if let Some(Event::Tokens(batch)) = &mut self.active {
            batch.completion.visit_owned_packets(visit);
        }
        if let Some(Event::Counters(batch)) = &mut self.active
            && let Some(completion) = &mut batch.completion
            && let CounterCompletion::Reflexive(context) | CounterCompletion::NextEndStep(context) =
                completion.as_mut()
        {
            visit(&mut context.item);
        }
        if let Some(Event::Damage(batch)) = &mut self.active {
            visit_prevention_triggers(&mut batch.prevention_triggers, visit);
        }
        for work in &mut self.work {
            match work {
                Work::Tokens(batch) => batch.completion.visit_owned_packets(visit),
                Work::CreatedTokens { completion, .. } => completion.visit_owned_packets(visit),
                Work::SimultaneousTokens { ready, remaining } => {
                    for batch in ready.iter_mut().chain(remaining.iter_mut()) {
                        batch.completion.visit_owned_packets(visit);
                    }
                }
                Work::Counters(batch) => {
                    if let Some(completion) = &mut batch.completion
                        && let CounterCompletion::Reflexive(context)
                        | CounterCompletion::NextEndStep(context) = completion.as_mut()
                    {
                        visit(&mut context.item);
                    }
                }
                Work::Damage(batch) => {
                    visit_prevention_triggers(&mut batch.prevention_triggers, visit);
                }
                Work::DamageResults {
                    prevention_triggers,
                    ..
                } => {
                    visit_prevention_triggers(prevention_triggers, visit);
                }
                _ => (),
            }
        }
    }

    pub fn bytes(&self) -> usize {
        let counter_bytes = |b: &CounterBatch| {
            b.player_events.owned_bytes()
                + b.self_effects.len() * std::mem::size_of::<SelfPlayerCounterReplacement>()
                + b.placements.len() * std::mem::size_of::<CounterPlacement>()
                + b.placements
                    .iter()
                    .map(|p| p.amount.owned_bytes())
                    .sum::<usize>()
                + b.used.len() * std::mem::size_of::<CounterReplacementId>()
                + b.completion.as_ref().map_or(0, |c| {
                    std::mem::size_of::<CounterCompletion>()
                        + match c.as_ref() {
                            CounterCompletion::Reflexive(r) | CounterCompletion::NextEndStep(r) => {
                                r.item.owned_bytes()
                            }
                            CounterCompletion::Monstrosity { .. }
                            | CounterCompletion::Keyword { .. }
                            | CounterCompletion::ColorRecipients { .. } => 0,
                            CounterCompletion::MoveFromSource { requested, .. } => {
                                requested.owned_bytes()
                            }
                            CounterCompletion::MovePlusOneFromCohort { donors } => {
                                donors.len() * std::mem::size_of::<(ObjectRef, u64)>()
                            }
                        }
                })
        };
        let token_bytes = |b: &TokenBatch| {
            b.groups.len() * std::mem::size_of::<TokenGroupView>()
                + b.recipes.len() * std::mem::size_of::<Option<CopyRecipe>>()
                + (b.used.len() + b.offered.as_ref().map_or(0, |offered| offered.len()))
                    * std::mem::size_of::<TokenReplacement>()
                + b.frozen.as_ref().map_or(0, |sources| sources.bytes())
                + b.completion.owned_bytes()
        };
        std::mem::size_of::<Self>()
            + self.work.len() * std::mem::size_of::<Work>()
            + self
                .work
                .iter()
                .map(|w| match w {
                    Work::CreatedTokens {
                        created,
                        completion,
                        ..
                    } => {
                        created.len() * std::mem::size_of::<ObjectRef>()
                            + std::mem::size_of::<TokenCompletion>()
                            + completion.owned_bytes()
                    }
                    Work::Damage(b) => {
                        b.events.len() * std::mem::size_of::<DamageEvent>()
                            + b.heals.len() * std::mem::size_of::<ObjectRef>()
                            + b.damage_counters.len() * std::mem::size_of::<DamageCounterReceipt>()
                            + b.replacement_counter_placements.len()
                                * std::mem::size_of::<CounterPlacement>()
                            + b.damage_mills.len() * std::mem::size_of::<(Player, u128)>()
                            + prevention_trigger_bytes(&b.prevention_triggers)
                            + b.source_receipt_bytes()
                            + b.paused_bytes()
                            + b.recipient_index_bytes()
                            + b.used_preventions.len()
                                * std::mem::size_of::<(ObjectRef, DamagePreventionKind)>()
                            + b.used.len() * std::mem::size_of::<DamageReplacementId>()
                    }
                    Work::DamageCounters(rows) => {
                        rows.len() * std::mem::size_of::<DamageCounterReceipt>()
                    }
                    Work::DamageMills(rows) => rows.len() * std::mem::size_of::<(Player, u128)>(),
                    Work::DamageResults {
                        events,
                        results,
                        prevention_triggers,
                        ..
                    } => {
                        events.len() * std::mem::size_of::<DamageEvent>()
                            + results
                                .gains
                                .iter()
                                .map(|row| std::mem::size_of_val(row) + row.heap_bytes())
                                .sum::<usize>()
                            + results.excess_recipients.len()
                                * std::mem::size_of::<ExcessDamageRecipient>()
                            + prevention_trigger_bytes(prevention_triggers)
                    }
                    Work::Proliferate(b) => b.used.len() * std::mem::size_of::<(ObjectRef, u16)>(),
                    Work::Counters(b) => counter_bytes(b),
                    Work::Tokens(b) => token_bytes(b),
                    Work::LinkedExileReturns(links) => {
                        links.len() * std::mem::size_of::<ExileLink>()
                    }
                    Work::SimultaneousTokens { ready, remaining } => {
                        (ready.len() + remaining.len()) * std::mem::size_of::<TokenBatch>()
                            + ready
                                .iter()
                                .chain(remaining)
                                .map(&token_bytes)
                                .sum::<usize>()
                    }
                    Work::CreatedGraveyardCounters { created, .. }
                    | Work::CopiedSagaLore { created, .. } => {
                        created.len() * std::mem::size_of::<ObjectRef>()
                    }
                    Work::DestroyAndCreate { targets, .. } => {
                        targets.len() * std::mem::size_of::<BoundTarget>()
                    }
                    _ => 0,
                })
                .sum::<usize>()
            + self.active.as_ref().map_or(0, |b| {
                // The inline Option<Event> storage is already in size_of::<Self>().
                match b {
                    Event::Proliferate(b) => b.used.len() * std::mem::size_of::<(ObjectRef, u16)>(),
                    Event::Damage(b) => {
                        b.events.len() * std::mem::size_of::<DamageEvent>()
                            + b.heals.len() * std::mem::size_of::<ObjectRef>()
                            + b.damage_counters.len() * std::mem::size_of::<DamageCounterReceipt>()
                            + b.replacement_counter_placements.len()
                                * std::mem::size_of::<CounterPlacement>()
                            + b.damage_mills.len() * std::mem::size_of::<(Player, u128)>()
                            + prevention_trigger_bytes(&b.prevention_triggers)
                            + b.source_receipt_bytes()
                            + b.paused_bytes()
                            + b.recipient_index_bytes()
                            + b.used_preventions.len()
                                * std::mem::size_of::<(ObjectRef, DamagePreventionKind)>()
                            + b.used.len() * std::mem::size_of::<DamageReplacementId>()
                    }
                    Event::Counters(b) => counter_bytes(b),
                    Event::Tokens(b) => token_bytes(b),
                }
            })
            + self
                .attachment
                .as_ref()
                .map_or(0, |(_, r, _)| r.len() * std::mem::size_of::<ObjectRef>())
    }
}
/// Fast-path guard: project an entrant only when a power-sensitive counter
/// replacement could apply, including its own as-entry replacement.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn entry_power_sensitive<W: super::ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    controller: Player,
    incoming: Card,
) -> bool {
    let has_filter = |spec: &ReplacementSpec| {
        matches!(
            spec,
            ReplacementSpec::Counters {
                filter: ReplacementFilter::CreaturePowerAtMost(_),
                ..
            }
        )
    };
    if let Some(frozen) = world
        .game()
        .state
        .entry_batch
        .as_ref()
        .and_then(|batch| batch.frozen.as_ref())
    {
        return incoming.replacement_effects().any(has_filter)
            || frozen
                .entries
                .counters
                .iter()
                .any(|&(player, effect)| player == controller && has_filter(&effect.spec()));
    }
    incoming.replacement_effects().any(has_filter)
        || world.static_sources().iter().any(|&id| {
            let object = world.object(id);
            object.zone == Zone::Battlefield && object.controller == controller
                && object.card.replacement_effects().enumerate().any(|(index, spec)| {
                    has_filter(spec) && world.fragment_available(id, |fragment| matches!(fragment,
                        crate::cards::StaticAbilityFragment::Replacement(slot, _) if usize::from(*slot) == index))
                })
        })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn global_counters_prohibited<W: super::ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    kinds: u16,
) -> bool {
    use crate::cards::StaticAbilityFragment;
    cast_origins::has_fragment_from(
        world,
        None,
        |_, fragment| matches!(fragment, StaticAbilityFragment::CounterProhibition(mask) if *mask & kinds != 0),
    )
}
fn prohibited_permanent_counter_kinds<W: super::ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    kinds: u16,
    controller: Player,
) -> impl Iterator<Item = CounterKind> + '_ {
    use crate::cards::StaticAbilityFragment;
    legality_work::rows(world.static_sources())
        .iter()
        .copied()
        .flat_map(move |id| {
            let source = world.object(id);
            source
                .card
                .static_fragments()
                .filter_map(move |fragment| {
                    let StaticAbilityFragment::PermanentCounterKindProhibition {
                        kinds: mask,
                        kind,
                        relation,
                    } = *fragment
                    else {
                        return None;
                    };
                    (source.zone == Zone::Battlefield
                        && mask & kinds != 0
                        && relation.matches(source.controller, controller)
                        && world.fragment_available(id, |candidate| {
                            matches!(
                                *candidate,
                                StaticAbilityFragment::PermanentCounterKindProhibition {
                                    kinds,
                                    kind: blocked_kind,
                                    relation: blocked_relation,
                                } if kinds == mask && blocked_kind == kind && blocked_relation == relation
                            )
                        }))
                    .then_some(kind)
                })
        })
}

pub(super) fn entry_counter_kind_prohibited<
    W: super::ability_world::CharacteristicWorld + ?Sized,
>(
    world: &W,
    kinds: u16,
    controller: Player,
    kind: CounterKind,
) -> bool {
    global_counters_prohibited(world, kinds)
        || prohibited_permanent_counter_kinds(world, kinds, controller)
            .any(|blocked| blocked == kind)
}

/// Evaluate effective entrant types for global prohibitions and resolved
/// creature-counter replacements. Incoming general providers are absent.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn entry_kind_sensitive<W: super::ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
) -> bool {
    if let Some(frozen) = world
        .game()
        .state
        .entry_batch
        .as_ref()
        .and_then(|batch| batch.frozen.as_ref())
    {
        return frozen.entries.kind_sensitive()
            || world.roles().is_some_and(|roles| {
                !roles.creature_counter_increases.is_empty()
                    || !roles.permanent_counter_increases.is_empty()
            });
    }
    global_counters_prohibited(world, u16::MAX)
        || [Player::P0, Player::P1].into_iter().any(|player| {
            prohibited_permanent_counter_kinds(world, u16::MAX, player)
                .next()
                .is_some()
        })
        || world.roles().is_some_and(|roles| {
            !roles.creature_counter_increases.is_empty()
                || !roles.permanent_counter_increases.is_empty()
        })
}
/// A positive minus-counter entry needs the prospective creature type.
pub(super) fn minus_counter_entry_kind_sensitive<
    W: super::ability_world::CharacteristicWorld + ?Sized,
>(
    world: &W,
    controller: Player,
) -> bool {
    world.static_source_candidates().into_iter().any(|id| {
        let provider = world.object(id);
        provider.zone == Zone::Battlefield
            && provider.controller == controller
            && world
                .recipe(id)
                .definition
                .replacement_effects()
                .any(|spec| {
                    matches!(
                        spec,
                        ReplacementSpec::ReduceControlledCreatureMinusOneCounterPlacement
                    )
                })
    })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn counters_prohibited<W: super::ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    object: ObjectRef,
) -> bool {
    let target = world.object(object.card);
    if target.zone != Zone::Battlefield || world.reference(object.card) != object {
        return false;
    }
    targeted_counters_prohibited(world, object)
        || (!world.static_sources().is_empty()
            && global_counters_prohibited(world, world.kinds(object.card)))
}
fn targeted_counters_prohibited<W: super::ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    object: ObjectRef,
) -> bool {
    source_linked_effects::permanent_counters_prohibited(world, object)
        || attached_counters_prohibited(world, object)
}

fn attached_counters_prohibited<W: super::ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    object: ObjectRef,
) -> bool {
    use crate::cards::StaticAbilityFragment;
    world.attachment_sources().iter().any(|&id| {
        let source = world.object(id);
        source.zone == Zone::Battlefield
            && source.attached_to == Some(object)
            && source
                .card
                .static_fragments()
                .any(|f| matches!(f, StaticAbilityFragment::AttachedCounterProhibition))
            && world.fragment_available(id, |f| {
                matches!(f, StaticAbilityFragment::AttachedCounterProhibition)
            })
    })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn counter_kind_prohibited<W: super::ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    object: ObjectRef,
    kind: CounterKind,
) -> bool {
    let target = world.object(object.card);
    target.zone == Zone::Battlefield
        && world.reference(object.card) == object
        && (targeted_counters_prohibited(world, object)
            || entry_counter_kind_prohibited(
                world,
                world.kinds(object.card),
                target.controller,
                kind,
            ))
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn remove_prohibited_counters<W: super::ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    placement: &mut CounterPlacement,
) {
    if !placement.amount.has_any() {
        return;
    }
    if placement.entry_index.is_some()
        && let Some(sources) = world
            .game()
            .state
            .entry_batch
            .as_ref()
            .and_then(|batch| batch.frozen.as_ref())
    {
        sources.entries.remove_prohibited(
            placement.kind,
            placement.controller,
            &mut placement.amount,
        );
        return;
    }
    if global_counters_prohibited(world, placement.kind)
        || (placement.entry_index.is_none()
            && targeted_counters_prohibited(world, placement.object))
    {
        placement.amount = Counters::default();
        return;
    }
    for kind in prohibited_permanent_counter_kinds(world, placement.kind, placement.controller) {
        placement.amount.set(kind, 0);
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn matches_filter(filter: ReplacementFilter, p: &CounterPlacement) -> bool {
    matches_filter_values(
        filter,
        p.kind,
        p.subtypes,
        p.card,
        p.power,
        p.protector,
        p.controller,
    )
}
pub(super) fn matches_filter_values(
    filter: ReplacementFilter,
    kinds: u16,
    subtypes: GrantedSubtypes,
    card: Card,
    power: i128,
    protector: Option<Player>,
    controller: Player,
) -> bool {
    let subtype = |s| subtypes.has(card, s);
    match filter {
        ReplacementFilter::CreaturePowerAtMost(maximum) => kinds & 1 != 0 && power <= maximum,
        ReplacementFilter::Permanent => true,
        ReplacementFilter::PermanentWithAnyKinds(mask) => kinds & mask != 0,
        ReplacementFilter::BattleProtectedByOpponent => {
            kinds & crate::cards::BATTLE_KIND != 0 && protector == Some(controller.other())
        }
        ReplacementFilter::Creature => kinds & 1 != 0,
        ReplacementFilter::CreatureOrVehicle => kinds & 1 != 0 || subtype("Vehicle"),
        ReplacementFilter::CreatureSpacecraftPlanet => {
            kinds & 1 != 0 || subtype("Spacecraft") || subtype("Planet")
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn entry_filter_matches<W: super::ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    filter: ReplacementFilter,
    id: CardId,
) -> bool {
    matches_filter_values(
        filter,
        world.kinds(id),
        world.subtypes(id),
        world.definition(id),
        if matches!(filter, ReplacementFilter::CreaturePowerAtMost(_)) {
            world.power(id)
        } else {
            0
        },
        world.battle_protector(world.reference(id)),
        world.object(id).controller,
    )
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn counter_applies(spec: ReplacementSpec, p: &CounterPlacement) -> bool {
    let (filter, kind, effects_only) = match spec {
        ReplacementSpec::Counters {
            filter,
            kind,
            effects_only,
            ..
        } => (filter, kind, effects_only),
        ReplacementSpec::SelfCounters { kind, .. } => {
            (ReplacementFilter::Permanent, Some(kind), false)
        }
        ReplacementSpec::ReduceControlledCreatureMinusOneCounterPlacement => {
            return p.kind & 1 != 0 && p.amount.minus_one > 0;
        }
        ReplacementSpec::CountersPlacedByController if p.placed_by == p.controller => {
            (ReplacementFilter::Permanent, None, false)
        }
        ReplacementSpec::ControlledArtifactCountersPlaced { kind, .. }
            if p.placed_by == p.controller && p.kind & 16 != 0 =>
        {
            (ReplacementFilter::Permanent, Some(kind), false)
        }
        ReplacementSpec::ControlledCreatureCountersPlacedByController { .. }
            if p.placed_by == p.controller =>
        {
            (ReplacementFilter::Creature, None, false)
        }
        _ => return false,
    };
    matches_filter(filter, p)
        && (!effects_only || p.effect)
        && kind.map_or_else(|| p.amount.has_any(), |k| p.amount.get(k) > 0)
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn modify_counter(spec: ReplacementSpec, p: &mut CounterPlacement) {
    if spec == ReplacementSpec::Compleated {
        p.amount.loyalty = p.amount.loyalty.saturating_sub(u64::from(p.phyrexian_life));
        return;
    }

    if spec == ReplacementSpec::ReduceControlledCreatureMinusOneCounterPlacement {
        p.amount.minus_one = p.amount.minus_one.saturating_sub(1);
        // A positive remainder was put by a replacement effect (CR 614.16).
        p.effect = true;
        return;
    }

    let (kind, factor, add) = match spec {
        ReplacementSpec::Counters {
            kind, factor, add, ..
        } => (kind, factor, add),
        ReplacementSpec::SelfCounters { kind, factor, add } => (Some(kind), factor, add),
        ReplacementSpec::CountersPlacedByController => (None, 1, 1),
        ReplacementSpec::ControlledArtifactCountersPlaced { kind, factor } => {
            (Some(kind), factor, 0)
        }
        ReplacementSpec::ControlledCreatureCountersPlacedByController { factor } => {
            (None, factor, 0)
        }
        ReplacementSpec::DoubleCountersPlacedByController { .. } => (None, 2, 0),
        ReplacementSpec::HalveCountersPlacedByOpponents => (None, 1, 0),
        _ => unreachable!(),
    };
    let mut result = Counters::default();
    for k in CounterKind::ALL {
        let n = p.amount.get(k);
        let n = if spec == ReplacementSpec::HalveCountersPlacedByOpponents {
            n / 2
        } else if n > 0 && kind.is_none_or(|only| only == k) {
            n.checked_mul(u64::from(factor))
                .and_then(|n| n.checked_add(u64::from(add)))
                .capacity("replacement counter quantity exhausted")
        } else {
            n
        };
        result.add(k, n);
    }
    p.amount = result;
    // CR614.16: a replacement effect itself can make a non-effect event eligible.
    p.effect = true;
}
// Each printed replacement is identified by its source incarnation and
// ability slot. A resolved effect has a separate, unique serial. Build
// these keys once per event, keeping the provider order of the menu.
fn printed_key((object, slot): (ObjectRef, u16)) -> u128 {
    (linear::identity(Some(object)) << 16) | u128::from(slot)
}
fn resolved_key(serial: u64) -> u128 {
    (1 << 127) | u128::from(serial)
}
fn applied<T: Copy>(rows: &[T], key: fn(T) -> u128) -> impl Fn(T) -> bool + use<T> {
    let mut seen = linear::IdSet::default();
    for &row in legality_work::rows(rows) {
        seen.insert(key(row));
    }
    move |row| seen.contains(key(row))
}
pub(super) fn applied_printed(
    rows: &[(ObjectRef, u16)],
) -> impl Fn((ObjectRef, u16)) -> bool + use<> {
    applied(rows, printed_key)
}

// Shield serials are unique within each kind of resolved prevention.
// Source-bound shields instead use the exact incarnation. Protection
// keywords never consult the event's list of consumed shields.
fn prevention_key(source: ObjectRef, kind: DamagePreventionKind) -> Option<u128> {
    use DamagePreventionKind::*;
    let (tag, value): (u8, u128) = match kind {
        ChosenSource(id) => (0, id.into()),
        RecipientThisTurn { id, .. } => (10, id.into()),
        CombatSourceForTokens(id) => (1, id.into()),
        OpposingDamageWithFollowUp(id) => (11, id.into()),
        ControlledCreaturesThisTurn(id) => (2, id.into()),
        CreatureSourcesThisTurn(id) => (3, id.into()),
        ShieldCounter => (4, linear::identity(Some(source))),
        ProtectionEverything => (5, linear::identity(Some(source))),
        ThisTurn => (6, linear::identity(Some(source))),
        UntilNextTurn => (7, linear::identity(Some(source))),
        SourceLinkedDamage => (8, linear::identity(Some(source))),
        PermanentUntilNextTurn(id) => (9, id.into()),
        _ => return None,
    };
    Some((u128::from(tag) << 120) | value)
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn counter_replacements<W: super::ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    p: &CounterPlacement,
    used: &[CounterReplacementId],
    entering_provider: Option<Card>,
) -> Vec<CounterReplacement> {
    let applied = applied(used, |effect| match effect {
        CounterReplacementId::Printed(source, slot) => printed_key((source, slot)),
        CounterReplacementId::Resolved(id) => resolved_key(id),
    });
    let mut out = Vec::new();
    if p.entry_index.is_some()
        && let Some(sources) = world
            .game()
            .state
            .entry_batch
            .as_ref()
            .and_then(|batch| batch.frozen.as_ref())
    {
        for &(controller, effect) in &sources.entries.counters {
            let applies = match effect.spec() {
                ReplacementSpec::DoubleCountersPlacedByController { .. } => {
                    controller == p.placed_by && p.amount.has_any()
                }
                ReplacementSpec::HalveCountersPlacedByOpponents => {
                    controller != p.placed_by && p.amount.has_any()
                }
                spec => controller == p.controller && counter_applies(spec, p),
            };
            if applies && !applied(CounterReplacementId::Printed(effect.source, effect.ability)) {
                out.push(CounterReplacement::Printed(effect));
            }
        }
    } else {
        for id in world.static_source_candidates() {
            let provider = world.object(id);
            if provider.zone != Zone::Battlefield {
                continue;
            }
            let reference = world.reference(id);
            let definition = world.recipe(id).definition;
            for (index, &spec) in definition.replacement_effects().enumerate() {
                let applies = match spec {
                    ReplacementSpec::SelfCounters { .. } => {
                        p.entry_index.is_none() && reference == p.object && counter_applies(spec, p)
                    }
                    ReplacementSpec::DoubleCountersPlacedByController { condition } => {
                        provider.controller == p.placed_by
                            && p.amount.has_any()
                            && world.value(condition, id) != 0
                    }
                    ReplacementSpec::HalveCountersPlacedByOpponents => {
                        provider.controller != p.placed_by && p.amount.has_any()
                    }
                    _ => provider.controller == p.controller && counter_applies(spec, p),
                };
                let ability = u16::try_from(index).capacity("immutable replacement index");
                if applies
                    && !applied(CounterReplacementId::Printed(reference, ability))
                    && (if definition != provider.card {
                        world.printed_abilities_available(id)
                    } else {
                        world.fragment_available(id, |fragment| {
                        matches!(fragment,
                        crate::cards::StaticAbilityFragment::Replacement(slot, _) if *slot == ability)
                    })
                    })
                {
                    out.push(CounterReplacement::Printed(ReplacementEffectView {
                        source: reference,
                        source_card: definition,
                        ability,
                    }));
                }
            }
        }
    }
    // Compleated is the entering permanent's own replacement effect. CR 616.1
    // lets its controller choose the order with external counter effects.
    if p.phyrexian_life != 0 && p.amount.loyalty > 0 {
        for (index, spec) in p.card.replacement_effects().enumerate() {
            let ability = u16::try_from(index).capacity("immutable replacement index");
            if *spec == ReplacementSpec::Compleated
                && !applied(CounterReplacementId::Printed(p.object, ability))
            {
                out.push(CounterReplacement::Printed(ReplacementEffectView {
                    source: p.object,
                    source_card: p.card,
                    ability,
                }));
            }
        }
    }
    // CR 614.12 includes a prospective entrant's own exact replacement.
    // The entry preview excludes general providers entering in the same event.
    if let Some(definition) = entering_provider {
        for (index, &spec) in definition.replacement_effects().enumerate() {
            let ability = u16::try_from(index).capacity("immutable replacement index");
            if matches!(spec, ReplacementSpec::SelfCounters { .. })
                && counter_applies(spec, p)
                && !applied(CounterReplacementId::Printed(p.object, ability))
            {
                out.push(CounterReplacement::Printed(ReplacementEffectView {
                    source: p.object,
                    source_card: definition,
                    ability,
                }));
            }
        }
    }
    if p.kind & 1 != 0
        && p.placed_by == p.controller
        && let Some(roles) = world.roles()
    {
        out.extend(
            roles
                .creature_counter_increases
                .iter()
                .copied()
                .filter_map(|effect| {
                    (effect.controller == p.controller
                        && p.amount.get(effect.kind) > 0
                        && !applied(CounterReplacementId::Resolved(effect.id)))
                    .then_some(CounterReplacement::Resolved(effect))
                }),
        );
    }
    if p.amount.has_any()
        && p.kind & crate::cards::PERMANENT_KINDS != 0
        && (p.entry_index.is_some() || world.object(p.object.card).zone == Zone::Battlefield)
        && let Some(roles) = world.roles()
    {
        out.extend(
            roles
                .permanent_counter_increases
                .iter()
                .copied()
                .filter_map(|effect| {
                    (effect.controller == p.controller
                        && !applied(CounterReplacementId::Resolved(effect.id)))
                    .then_some(CounterReplacement::ResolvedPermanent(effect))
                }),
        );
    }
    out
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn modify_proliferate(
    spec: ReplacementSpec,
    batch: &mut ProliferateBatch,
    source: ObjectRef,
    ability: u16,
) -> Option<proliferate::ProliferateGroup> {
    let ReplacementSpec::Proliferate { factor, add, .. } = spec else {
        unreachable!()
    };
    let created = u128::from(factor)
        .checked_add(u128::from(add))
        .capacity("proliferate quantity exhausted");
    batch.used.push((source, ability));
    batch.amount = u128::from(created != 0);
    (created > 1).then(|| proliferate::ProliferateGroup {
        count: created - 1,
        used: batch.used.clone(),
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    fn proliferate_replacements(&self, batch: &ProliferateBatch) -> Vec<ReplacementEffectView> {
        if batch.amount == 0 {
            return Vec::new();
        }
        let applied = applied_printed(&batch.used);
        let world = self.characteristic_query();
        let mut out = Vec::new();
        for &id in legality_work::rows(&self.state.static_sources) {
            let object = &self.state.objects[id as usize];
            if object.zone != Zone::Battlefield {
                continue;
            }
            let reference = self.object_ref(id);
            for (index, spec) in object.card.replacement_effects().enumerate() {
                let ReplacementSpec::Proliferate { relation, .. } = spec else {
                    continue;
                };
                let related = relation.matches(object.controller, batch.player);
                let ability = u16::try_from(index).capacity("replacement index");
                if related
                    && !applied((reference, ability))
                    && ability_world::CharacteristicWorld::fragment_available(
                        &world,
                        id,
                        |fragment| matches!(fragment, crate::cards::StaticAbilityFragment::Replacement(slot, _) if *slot == ability),
                    )
                {
                    out.push(ReplacementEffectView {
                        source: reference,
                        source_card: object.card,
                        ability,
                    });
                }
            }
        }
        out
    }
    pub(super) fn stage_proliferate_replacements(
        &mut self,
        player: Player,
        used: Vec<(ObjectRef, u16)>,
    ) {
        let batch = ProliferateBatch {
            player,
            amount: 1,
            used: used.into(),
        };
        if self.state.replacements.is_none() && self.proliferate_replacements(&batch).is_empty() {
            self.state
                .active_resolution_mut()
                .proliferate
                .as_mut()
                .or_rollback("proliferate")
                .ready = true;
            return;
        }
        let state = self.state.replacements.get_or_insert_with(|| {
            Box::new(ReplacementState {
                work: VecDeque::new(),
                active: None,
                attachment: None,
                resume: None,
                mode: ResumeMode::Program,
            })
        });
        assert_eq!(state.mode, ResumeMode::Program);
        state.work.push_back(Work::Proliferate(batch));
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn changes_all_player_counter_kinds(spec: ReplacementSpec) -> bool {
    matches!(
        spec,
        ReplacementSpec::AdditionalPlayerCounterOfEachKind
            | ReplacementSpec::DoubleCountersPlacedByController { .. }
            | ReplacementSpec::HalveCountersPlacedByOpponents
    )
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn modified_player_counters(spec: ReplacementSpec, amount: u64) -> u64 {
    let (factor, add) = match spec {
        ReplacementSpec::PlayerCounters { factor, add, .. } => (factor, add),
        ReplacementSpec::AdditionalPlayerCounterOfEachKind => (1, 1),
        ReplacementSpec::DoubleCountersPlacedByController { .. } => (2, 0),
        ReplacementSpec::HalveCountersPlacedByOpponents => return amount / 2,
        _ => unreachable!(),
    };
    amount
        .checked_mul(u64::from(factor))
        .and_then(|n| n.checked_add(u64::from(add)))
        .capacity("player counter replacement quantity exhausted")
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn player_counter_rule_matches(
    spec: ReplacementSpec,
    controller: Player,
    player: Player,
    placed_by: Player,
    effect: bool,
    actual_kind: crate::cards::PlayerCounterKind,
) -> bool {
    let ReplacementSpec::PlayerCounters {
        kind,
        relation,
        placed_by: placed_relation,
        effects_only,
        ..
    } = spec
    else {
        return false;
    };
    if kind != actual_kind {
        return false;
    }
    let matches = |r: CastRelation| r.matches(controller, player);
    let placer_matches = placed_relation.is_none_or(|r| r.matches(controller, placed_by));
    matches(relation) && placer_matches && (!effects_only || effect)
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    // CR 614.17b-c: a prohibited event cannot be paid as a cost and
    // ordinary replacement effects cannot replace the prohibited event.
    pub(super) fn player_counters_prohibited(
        &self,
        player: Player,
        kind: crate::cards::PlayerCounterKind,
    ) -> bool {
        self.turn_poison_prohibition_applies(player, kind)
            || self.player_counters_prohibited_by_continuous_effect(player, kind)
    }

    fn turn_poison_prohibition_applies(
        &self,
        player: Player,
        kind: crate::cards::PlayerCounterKind,
    ) -> bool {
        kind == crate::cards::PlayerCounterKind::Poison
            && self.state.players[player.index()].poison_counters_prohibited_until_cleanup
    }

    fn player_counters_prohibited_by_continuous_effect(
        &self,
        player: Player,
        kind: crate::cards::PlayerCounterKind,
    ) -> bool {
        let world = self.characteristic_query();
        if source_linked_effects::player_counters_prohibited(&world, player) {
            return true;
        }
        self.state.static_sources.iter().any(|&id| {
            let source = &self.state.objects[id as usize];
            source.zone == Zone::Battlefield && source.card.static_fragments().any(|fragment| {
                    let crate::cards::StaticAbilityFragment::PlayerCounterProhibition { kind: k, relation } = fragment else { return false; };
                    if *k != kind { return false; }
                    let related = relation.matches(source.controller, player);
                    related && ability_world::CharacteristicWorld::fragment_available(&world, id,
                        |f| matches!(f, crate::cards::StaticAbilityFragment::PlayerCounterProhibition { kind: candidate, relation: r } if candidate == k && r == relation))
                })
        })
    }
    fn player_counter_replacements(&self, batch: &CounterBatch) -> Vec<ReplacementEffectView> {
        let current = &batch.player_events.events()[batch.next_player];
        if current.amount == 0 {
            return Vec::new();
        }
        self.player_counter_replacements_for(
            current.player,
            current.kind,
            batch.player_placed_by.unwrap_or(current.player),
            batch.player_effect[current.player.index()],
            batch.simultaneous_player_counters().is_some(),
            &current.applied_external,
        )
    }

    fn player_counter_replacements_for(
        &self,
        player: Player,
        kind: PlayerCounterKind,
        placed_by: Player,
        effect: bool,
        mixed: bool,
        used: &[(ObjectRef, u16)],
    ) -> Vec<ReplacementEffectView> {
        let applied = applied_printed(used);
        let world = self.characteristic_query();
        let mut whole = Vec::new();
        let mut out = Vec::new();
        for &id in legality_work::rows(&self.state.static_sources) {
            let object = &self.state.objects[id as usize];
            if object.zone != Zone::Battlefield {
                continue;
            }
            let reference = self.object_ref(id);
            for (index, &spec) in object.card.replacement_effects().enumerate() {
                let ability = u16::try_from(index).capacity("replacement index");
                let applies = match spec {
                    ReplacementSpec::DoubleCountersPlacedByController { condition } => {
                        object.controller == placed_by
                            && ability_world::CharacteristicWorld::value(&world, condition, id) != 0
                    }
                    ReplacementSpec::HalveCountersPlacedByOpponents => {
                        object.controller != placed_by
                    }
                    ReplacementSpec::AdditionalPlayerCounterOfEachKind => {
                        player == object.controller
                    }
                    ReplacementSpec::FirstPoisonCountersToController => {
                        player == object.controller
                            && kind == crate::cards::PlayerCounterKind::Poison
                    }
                    _ => player_counter_rule_matches(
                        spec,
                        object.controller,
                        player,
                        placed_by,
                        effect,
                        kind,
                    ),
                };
                if applies
                    && !applied((reference, ability))
                    && ability_world::CharacteristicWorld::fragment_available(
                        &world,
                        id,
                        |fragment| matches!(fragment, crate::cards::StaticAbilityFragment::Replacement(slot, _) if *slot == ability),
                    )
                {
                    let choice = ReplacementEffectView {
                        source: reference,
                        source_card: object.card,
                        ability,
                    };
                    // CR 616.1g orders the whole event before a replacement
                    // that applies to just one kind within that event.
                    if mixed && changes_all_player_counter_kinds(spec) {
                        whole.push(choice);
                    } else {
                        out.push(choice);
                    }
                }
            }
        }
        if whole.is_empty() { out } else { whole }
    }

    fn apply_player_counter_replacement(
        &mut self,
        batch: &mut CounterBatch,
        choice: ReplacementEffectView,
    ) {
        let spec = choice.spec();
        let count = if changes_all_player_counter_kinds(spec) {
            batch.current_player_events().len()
        } else {
            1
        };
        for index in batch.next_player..batch.next_player + count {
            let event = batch.player_events.event_mut(index);
            if event.amount == 0 {
                continue;
            }
            if spec == ReplacementSpec::FirstPoisonCountersToController {
                self.state.players[event.player.index()].poison_counters_prohibited_until_cleanup =
                    true;
                event.applied_poison_limit = true;
                event.amount = 1;
            } else {
                event.amount = modified_player_counters(spec, event.amount);
            }
            let id = event.id;
            assert!(
                batch
                    .player_events
                    .mark_external(id, (choice.source, choice.ability))
            );
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn counter_outcomes<W: super::ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    placement: &CounterPlacement,
    used: &mut Vec<CounterReplacementId>,
    refresh: &dyn Fn(&CounterPlacement) -> CounterPlacement,
    emit: &mut dyn FnMut(&Counters) -> bool,
) -> bool {
    // The payer chooses replacement order during the real event. A preview
    // may follow a short, forced sequence. Never guess an order or build a tree.
    const MAX_FORCED: usize = 8;
    auto_tap::limits::manual_only();
    if used.len() > MAX_FORCED {
        return false;
    }
    let mut next = placement.clone();
    loop {
        next = refresh(&next);
        remove_prohibited_counters(world, &mut next);
        let choices = counter_replacements(world, &next, used, None);
        match choices.as_slice() {
            [] => return emit(&next.amount),
            [only] if used.len() < MAX_FORCED => {
                only.apply(&mut next);
                used.push(only.id());
            }
            _ => return false,
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn active_rule_fragment(
        &self,
        id: CardId,
        predicate: impl Fn(&crate::cards::StaticAbilityFragment) -> bool,
    ) -> bool {
        self.on_battlefield(id)
            && self.state.objects[id as usize]
                .card
                .static_fragments()
                .any(&predicate)
            && self.continuous_fragment_available(id, predicate)
    }
    pub(super) fn player_has_hexproof<W: ability_world::CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        player: Player,
    ) -> bool {
        use crate::cards::StaticAbilityFragment;
        self.state.players[player.index()].hexproof_until_end_turn
            || world.static_sources().iter().any(|&id| {
                let source = world.object(id);
                if source.zone != Zone::Battlefield || source.controller != player {
                    return false;
                }
                let grants = |fragment: &StaticAbilityFragment| match *fragment {
                    StaticAbilityFragment::PlayerHexproof => true,
                    StaticAbilityFragment::PlayerHexproofOnYourTurn => self.state.active == player,
                    StaticAbilityFragment::PlayerHexproofIfSourceCounter { kind, minimum } => {
                        world.counter_count(id, kind) >= minimum
                    }
                    _ => false,
                };
                world.definition(id).static_fragments().any(grants)
                    && characteristic_query::CharacteristicQuery::in_world(world)
                        .continuous_fragment_available(id, grants)
            })
    }
    pub(super) fn controlled_spells_uncounterable(
        &self,
        spell: &SpellView,
        source: CardId,
    ) -> bool {
        use crate::cards::StaticAbilityFragment;
        if self
            .player_cast_grants_view(spell.controller.index())
            .is_some_and(|grant| grant.controlled_spells_uncounterable)
        {
            return true;
        }
        if !spell.is_copy
            && spell.cast.is_some_and(|cast| {
                self.player_cast_grants_view(cast.caster.index())
                    .is_some_and(|grants| {
                        grants.cast_spell_uncounterable_kinds != 0
                            && self.current_kinds(source) & grants.cast_spell_uncounterable_kinds
                                != 0
                    })
            })
        {
            return true;
        }
        self.state.static_sources.iter().any(|&id| {
            let provider = self.state.objects[id as usize].controller;
            let controlled = provider == spell.controller;
            let cast_here =
                !spell.is_copy && spell.cast.is_some_and(|cast| cast.caster == provider);
            (controlled || cast_here)
                && self.active_rule_fragment(id, |fragment| match *fragment {
                    StaticAbilityFragment::SpellsCastByControllerUncounterableAtLeast(minimum) => {
                        cast_here && spell.mana_value() >= minimum
                    }
                    StaticAbilityFragment::ControlledSpellsUncounterable(kinds) => {
                        controlled && self.current_kinds(source) & kinds != 0
                    }
                    StaticAbilityFragment::ControlledNoncreatureSpellsCannotBeCountered => {
                        controlled && self.current_kinds(source) & 1 == 0
                    }
                    _ => false,
                })
        })
    }
    pub(super) fn double_controlled_token_creation_this_turn(&mut self, item: &SpellView) {
        let source = item.source.or_rollback("token replacement has a source");
        let roles = self.state.roles.get_or_insert_default();
        let id = roles.next_acquisition();
        roles.token_doublers.push(TokenDoublerView {
            id,
            source: source.object,
            source_card: source.card,
            controller: item.controller,
        });
    }

    pub(super) fn redirect_opponents_token_creation_this_turn(&mut self, item: &SpellView) {
        let source = item.source.or_rollback("token redirection has a source");
        let roles = self.state.roles.get_or_insert_default();
        let id = roles.next_acquisition();
        roles.token_redirections.push(TokenRedirectionView {
            id,
            source: source.object,
            source_card: source.card,
            controller: item.controller,
        });
    }

    pub(super) fn redirect_damage_to_remembered_permanent(
        &mut self,
        item: &SpellView,
        player_and_permanents_this_turn: bool,
    ) {
        let Some(recipient) = self.live_remembered_permanents().next() else {
            return;
        };
        self.record_damage_redirection(item, recipient, player_and_permanents_this_turn, false);
    }

    pub(super) fn redirect_damage_to_enchanted_creature_this_turn(&mut self, item: &SpellView) {
        let Some(recipient) = item.attachment_reference(&self.state.objects) else {
            return;
        };
        self.record_damage_redirection(item, recipient, true, true);
    }

    fn record_damage_redirection(
        &mut self,
        item: &SpellView,
        recipient: ObjectRef,
        player_and_permanents_this_turn: bool,
        follow_source_attachment: bool,
    ) {
        let source = item
            .source
            .or_rollback("resolved damage replacement source");
        let roles = self.state.roles.get_or_insert_default();
        let id = roles.next_acquisition();
        roles
            .creature_damage_redirections
            .get_or_insert_default()
            .push(CreatureDamageRedirectionView {
                id,
                source: source.object,
                source_card: source.card,
                controller: item.controller,
                recipient,
                player_and_permanents_this_turn,
                follow_source_attachment,
            });
    }

    pub(super) fn remember_damage_redirection_attachment(&mut self, before: &ObjectView) {
        let Some(roles) = &mut self.state.roles else {
            return;
        };
        let Some(rows) = &mut roles.creature_damage_redirections else {
            return;
        };
        let matches = |row: &CreatureDamageRedirectionView| {
            row.follow_source_attachment && row.source == before.reference
        };
        if !rows.iter().any(matches) {
            return;
        }
        rows.retain_mut(|row| {
            if !matches(row) {
                return true;
            }
            let Some(recipient) = before.attached_to else {
                return false;
            };
            row.recipient = recipient;
            true
        });
        if rows.is_empty() {
            roles.creature_damage_redirections = None;
        }
    }

    pub(super) fn double_damage_to_damaged_player_until_next_turn(&mut self, item: &SpellView) {
        let event = item.damage_event.or_rollback("player damage trigger");
        let source = item
            .source
            .or_rollback("resolved damage replacement source");
        let roles = self.state.roles.get_or_insert_default();
        let id = roles.next_acquisition();
        roles.damage_doublers.push(DamageDoublerView {
            id,
            source: source.object,
            source_card: source.card,
            controller: item.controller,
            recipient: event.player,
        });
    }
    pub(super) fn double_controlled_damage_this_turn(&mut self, item: &SpellView) {
        let source = item
            .source
            .or_rollback("resolved damage replacement source");
        let roles = self.state.roles.get_or_insert_default();
        let id = roles.next_acquisition();
        roles
            .controlled_damage_doublers
            .push(ControlledDamageDoublerView {
                id,
                source: source.object,
                source_card: source.card,
                controller: item.controller,
            });
    }

    pub(super) fn increase_damage_to_players_or_battles_this_turn(
        &mut self,
        item: &SpellView,
        amount: u16,
    ) {
        let source = item
            .source
            .or_rollback("resolved damage replacement source");
        let roles = self.state.roles.get_or_insert_default();
        let id = roles.next_acquisition();
        roles
            .player_or_battle_damage_increases
            .push(PlayerOrBattleDamageIncreaseView {
                id,
                source: source.object,
                source_card: source.card,
                amount,
            });
    }
    pub(super) fn increase_controlled_color_damage_this_turn(
        &mut self,
        item: &SpellView,
        color: ChoiceColor,
        amount: u16,
    ) {
        if amount == 0 {
            return;
        }
        let source = item
            .source
            .or_rollback("resolved damage replacement source");
        let roles = self.state.roles.get_or_insert_default();
        let id = roles.next_acquisition();
        roles
            .color_damage_increases
            .get_or_insert_default()
            .push(ColorDamageIncreaseView {
                id,
                source: source.object,
                source_card: source.card,
                controller: item.controller,
                color,
                amount,
            });
    }

    pub(super) fn increase_controlled_noncombat_damage_this_turn(&mut self, item: &SpellView) {
        let source = item
            .source
            .or_rollback("resolved damage replacement source");
        let roles = self.state.roles.get_or_insert_default();
        let id = roles.next_acquisition();
        roles
            .noncombat_damage_increases
            .push(NoncombatDamageIncreaseView {
                id,
                source: source.object,
                source_card: source.card,
                controller: item.controller,
                amount: item
                    .x
                    .or_rollback("damage increase activation has a chosen X"),
            });
    }
    pub(super) fn increase_own_creature_counters_this_turn(
        &mut self,
        item: &SpellView,
        kind: CounterKind,
        amount: u32,
    ) {
        if amount == 0 {
            return;
        }
        let source = item
            .source
            .or_rollback("resolved counter replacement source");
        let roles = self.state.roles.get_or_insert_default();
        let id = roles.next_acquisition();
        roles
            .creature_counter_increases
            .push(CreatureCounterIncreaseView {
                id,
                source: source.object,
                source_card: source.card,
                controller: item.controller,
                kind,
                amount,
            });
    }
    pub(super) fn increase_controlled_permanent_counters_this_turn(
        &mut self,
        item: &SpellView,
        amount: u32,
    ) {
        if amount == 0 {
            return;
        }
        let source = item
            .source
            .or_rollback("resolved counter replacement source");
        let roles = self.state.roles.get_or_insert_default();
        let id = roles.next_acquisition();
        roles
            .permanent_counter_increases
            .push(PermanentCounterIncreaseView {
                id,
                source: source.object,
                source_card: source.card,
                controller: item.controller,
                amount,
            });
    }
    pub(super) fn prevent_opposing_damage_with_follow_up(&mut self, item: &SpellView) {
        let Some(recipient) = item.targets.first().and_then(|target| target.object) else {
            return;
        };
        let source = self.program_damage_source(item);
        let cause_spell_colors = self.instant_or_sorcery_colors(item);
        let roles = self.state.roles.get_or_insert_default();
        let id = roles.next_acquisition();
        roles
            .prevention_damage_shields
            .get_or_insert_with(Default::default)
            .push(PreventionDamageShieldView {
                id,
                source,
                recipient,
                mandatory_target: None,
                from_white_spell: cause_spell_colors & crate::cards::colors::WHITE != 0,
                cause_spell_colors,
            });
    }

    pub(super) fn prevent_and_deal_to_second_target(&mut self, item: &SpellView, remaining: u64) {
        let Some(&recipient) = item.targets.iter().find(|bound| bound.group == 0) else {
            return;
        };
        if remaining == 0 {
            return;
        }
        let scope = CreatureDamageShieldScope::NextDamage {
            recipient,
            remaining,
            combat_only: false,
        };
        let id = self.install_creature_damage_shield(item, scope);
        // Losing only the second target still creates the prevention shield.
        let Some(&target) = item.targets.iter().find(|bound| bound.group == 1) else {
            return;
        };
        let cause_spell_colors = self.instant_or_sorcery_colors(item);
        let row = PreventionDamageShieldView {
            id,
            source: self.program_damage_source(item),
            recipient: recipient.object.or_rollback("protected creature"),
            mandatory_target: Some(target),
            from_white_spell: cause_spell_colors & crate::cards::colors::WHITE != 0,
            cause_spell_colors,
        };
        self.state
            .roles
            .get_or_insert_default()
            .prevention_damage_shields
            .get_or_insert_with(Default::default)
            .push(row);
    }

    pub(super) fn remove_spent_damage_follow_up(&mut self, id: u64) {
        if let Some(roles) = self.state.roles.as_mut()
            && let Some(rows) = roles.prevention_damage_shields.as_mut()
            && !roles
                .creature_damage_shields
                .iter()
                .any(|shield| shield.id == id)
        {
            rows.retain(|row| row.id != id);
            if rows.is_empty() {
                roles.prevention_damage_shields = None;
            }
        }
    }

    fn prevention_damage_follow_up(&mut self, id: u64, amount: i128) -> Option<DamageBatch> {
        let shield = self
            .state
            .roles
            .as_ref()
            .and_then(|roles| roles.prevention_damage_shields.as_ref())
            .and_then(|shields| shields.iter().find(|shield| shield.id == id))
            .copied()
            .or_rollback("applied prevention shield");
        let target = if let Some(target) = shield.mandatory_target {
            self.remove_spent_damage_follow_up(id);
            // No new target check: gaining hexproof cannot break the effect.
            let eligible = crate::cards::CREATURE_KIND
                | crate::cards::PLANESWALKER_KIND
                | crate::cards::BATTLE_KIND;
            if !self.same_target_object(target)
                || self.damage_recipient(target.target, eligible).is_none()
            {
                return None;
            }
            target.target
        } else {
            Target::Card(shield.recipient.card)
        };
        let event = DamageEvent {
            source: shield.source,
            target,
            amount,
            combat: false,
            preventable: true,
        };
        let mut batch = DamageBatch::ordered(vec![event], None, shield.cause_spell_colors);
        if shield.mandatory_target.is_none() {
            batch.optional_damage_recipient = Some(shield.recipient);
        }
        Some(batch)
    }

    pub(super) fn prevent_creature_damage_this_turn(
        &mut self,
        item: &SpellView,
        scope: CreatureDamageShieldScope,
    ) {
        self.install_creature_damage_shield(item, scope);
    }

    fn install_creature_damage_shield(
        &mut self,
        item: &SpellView,
        scope: CreatureDamageShieldScope,
    ) -> u64 {
        let source = item.source.or_rollback("prevention source");
        let roles = self.state.roles.get_or_insert_default();
        let id = roles.next_acquisition();
        let shields = if scope == CreatureDamageShieldScope::NonhumanSources {
            &mut roles.nonhuman_source_damage_shields
        } else {
            &mut roles.creature_damage_shields
        };
        shields.push(CreatureDamageShieldView {
            id,
            source: source.object,
            source_card: source.card,
            controller: item.controller,
            scope,
        });
        id
    }
    fn damage_recipient_controller(&self, event: &DamageEvent) -> Player {
        match event.target {
            Target::Player(p) => p,
            Target::Card(id) => self.state.objects[id as usize].controller,
            _ => unreachable!(),
        }
    }
    fn damage_replacements(
        &self,
        event: &DamageEvent,
        used: &[DamageReplacementId],
        batch: Option<&DamageBatch>,
        providers: Option<&DamageProviderIndex>,
    ) -> Vec<DamageReplacement> {
        if event.amount <= 0 {
            return Vec::new();
        }
        let applied = applied(used, |effect| match effect {
            DamageReplacementId::Printed(source, slot) => printed_key((source, slot)),
            DamageReplacementId::Resolved(id) => resolved_key(id),
        });
        let planeswalker_recipient = std::cell::LazyCell::new(|| match event.target {
            Target::Card(id)
                if self.on_battlefield(id)
                    && self.current_kinds(id) & crate::cards::PLANESWALKER_KIND != 0 =>
            {
                Some(self.state.objects[id as usize].controller)
            }
            _ => None,
        });
        let creature_recipient = std::cell::LazyCell::new(|| match event.target {
            Target::Card(id) if self.on_battlefield(id) && self.is_creature(id) => {
                Some(self.state.objects[id as usize].controller)
            }
            _ => None,
        });
        let mut out = Vec::new();
        let unindexed = if providers.is_none() {
            self.state.static_sources.as_slice()
        } else {
            &[]
        };
        let indexed = providers
            .into_iter()
            .flat_map(|index| index.candidates(event.target, || *planeswalker_recipient));
        let mut creature_counts = [None; 2];
        for id in legality_work::rows(unindexed)
            .iter()
            .copied()
            .chain(indexed)
        {
            let object = &self.state.objects[id as usize];
            if !self.on_battlefield(id)
                && !(object.zone == Zone::Command && object.card.is_emblem())
            {
                continue;
            }
            let source = self.object_ref(id);
            for (index, &spec) in object.card.replacement_effects().enumerate() {
                let ability = u16::try_from(index).capacity("immutable replacement index");
                if applied(DamageReplacementId::Printed(source, ability))
                    || !self.continuous_fragment_available(id, |f| {
                        matches!(f, crate::cards::StaticAbilityFragment::Replacement(slot, _) if usize::from(*slot) == index)
                    })
                {
                    continue;
                }
                let applies = match spec {
                    ReplacementSpec::DoubleControlledOddManaValueDamage => {
                        event.source.controller == object.controller
                            && event.source.facts.odd_mana_value
                    }
                    ReplacementSpec::DoubleControlledChosenTypeDamage => {
                        event.source.controller == object.controller
                            && matches!(ability_world::CharacteristicWorld::entry_value(self, source), Some(EntryChoiceValue::CreatureType(kind)) if event.source.facts.has_subtype(kind.name()))
                    }
                    ReplacementSpec::DoubleControlledSubtypeDamage(subtype) => {
                        event.source.controller == object.controller
                            && event.source.facts.has_subtype(subtype)
                    }
                    ReplacementSpec::ControlledSubtypeDamagePlus { subtypes, .. } => {
                        event.source.controller == object.controller
                            && event.source.facts.battlefield
                            && subtypes
                                .iter()
                                .any(|subtype| event.source.facts.has_subtype(subtype))
                    }
                    ReplacementSpec::MultiplyControlledDamage(_) => {
                        event.source.controller == object.controller
                    }
                    ReplacementSpec::ReplaceControlledNoncombatDamageToOpposingCreaturesWithCounters => {
                        !event.combat
                            && event.source.controller == object.controller
                            && *creature_recipient == Some(object.controller.other())
                    }
                    ReplacementSpec::ControlledNoncreatureDamageToCreatureBattleOrOpponentPlus(
                        _,
                    ) => {
                        event.source.controller == object.controller
                            && !event.source.facts.is_creature()
                            && match event.target {
                                Target::Player(player) => player != object.controller,
                                Target::Card(target) => {
                                    self.on_battlefield(target)
                                        && self.current_kinds(target)
                                            & (1 | crate::cards::BATTLE_KIND)
                                            != 0
                                }
                                _ => false,
                            }
                    }
                    ReplacementSpec::DoubleDamageToController => {
                        event.target == Target::Player(object.controller)
                    }
                    ReplacementSpec::DoubleDamageToSelf => event.target == Target::Card(id),
                    ReplacementSpec::DoubleSelfCombatDamageToPlayer => {
                        event.combat
                            && event.source.reference == source
                            && matches!(event.target, Target::Player(_))
                    }
                    ReplacementSpec::DoubleDamage => true,
                    ReplacementSpec::DoubleCreatureDamage => {
                        event.source.facts.battlefield
                            && event.source.facts.is_creature()
                            && event.source.controller == object.controller
                    }
                    ReplacementSpec::DoubleEnteredCreatureDamage => {
                        event.source.facts.battlefield
                            && event.source.facts.is_creature()
                            && event.source.controller == object.controller
                            && self.entered_this_turn(event.source.reference)
                    }
                    ReplacementSpec::DoubleOpponentDamage
                    | ReplacementSpec::DoubleOpponentNoncombatDamage => {
                        (matches!(spec, ReplacementSpec::DoubleOpponentDamage) || !event.combat)
                            && event.source.controller == object.controller
                            && self.damage_recipient_controller(event) != object.controller
                    }
                    ReplacementSpec::ConditionalDoubleControlledNoncombatDamage { condition } => {
                        !event.combat
                            && event.source.controller == object.controller
                            && self.stat_value(condition, source, object.controller) != 0
                    }
                    ReplacementSpec::ConditionalControlledDamageToOpponentPlus {
                        condition,
                        ..
                    } => {
                        event.source.controller == object.controller
                            && self.damage_recipient_controller(event) != object.controller
                            && self.stat_value(condition, source, object.controller) != 0
                    }
                    ReplacementSpec::ControlledDamageToOpponentPlusSourceCounters(kind) => {
                        event.source.controller == object.controller
                            && self.damage_recipient_controller(event) != object.controller
                            && self.counter_count(id, kind) != 0
                    }
                    ReplacementSpec::ConditionalNoncombatDamageToOpponentPlus {
                        condition, ..
                    } => {
                        !event.combat
                            && event.source.controller == object.controller
                            && self.damage_recipient_controller(event) != object.controller
                            && self.stat_value(condition, source, object.controller) != 0
                    }
                    ReplacementSpec::NoncombatDamagePlusSourcePower
                    | ReplacementSpec::NoncombatDamageToOpponentPlus(_) => {
                        !event.combat
                            && event.source.controller == object.controller
                            && self.damage_recipient_controller(event) != object.controller
                    }
                    ReplacementSpec::OtherControlledColorDamagePlus { color, .. } => {
                        event.source.controller == object.controller
                            && event.source.reference != source
                            && event.source.facts.has_color(object.text_changes.color(color))
                    }
                    ReplacementSpec::ControlledColorSpellOrPlaneswalkerDamagePlus { color, .. } => {
                        event.source.controller == object.controller
                            && event.source.facts.has_color(object.text_changes.color(color))
                            && event.source.facts.instant_sorcery_spell_or_planeswalker()
                    }
                    ReplacementSpec::NoncombatDamageToOpponentAtLeastSourcePower { color } => {
                        !event.combat
                            && event.target == Target::Player(object.controller.other())
                            && event.source.controller == object.controller
                            && event.source.facts.has_color(object.text_changes.color(color))
                            && self.is_creature(id)
                            && event.amount < self.stats(id).power
                    }
                    ReplacementSpec::DoubleEquippedDamage => {
                        object.attached_to.is_some_and(|recipient| {
                            recipient == event.source.reference
                                && self.on_battlefield(recipient.card)
                                && self.object_ref(recipient.card) == recipient
                                && self.is_creature(recipient.card)
                        })
                    }
                    ReplacementSpec::RedirectControlledDamageToSource => {
                        self.can_receive_damage(id)
                            && match event.target {
                                Target::Player(player) => player == object.controller,
                                Target::Card(target) => {
                                    target != id
                                        && self.can_receive_damage(target)
                                        && self.state.objects[target as usize].controller
                                            == object.controller
                                }
                                _ => false,
                            }
                    }
                    ReplacementSpec::RedirectControllerDamageToEnchantedCreature => {
                        matches!(event.target, Target::Player(player) if player == object.controller)
                            && self.enchanted_damage_recipient(id).is_some()
                    }
                    ReplacementSpec::PreventSelfDamageAndRemoveCounterIfPresent(_) => {
                        event.target == Target::Card(source.card)
                            && self.on_battlefield(source.card)
                            && self.object_ref(source.card) == source
                    }
                    ReplacementSpec::PreventSelfDamageAndRemoveOneCounter(kind) => {
                        matches!(event.target, Target::Card(target) if self.on_battlefield(target) && self.object_ref(target) == source && self.counter_count(target, kind) > 0)
                            && (self.damage_prevention_allowed(event)
                                // An unpreventable hit adds nothing once the extra
                                // counter removal has been recorded (CR 615.12a).
                                || batch.and_then(|batch| batch.redirect_recipients.as_ref()?.counter_prevention.as_deref())
                                    .is_none_or(|index| !index.applied.get(printed_key((source, ability))).copied().unwrap_or(false)))
                    }
                    ReplacementSpec::PreventSelfDamageRemovingCounters { kind, .. }
                    | ReplacementSpec::PreventSelfDamageAndRemoveCounters(kind) => {
                        matches!(event.target, Target::Card(target) if self.on_battlefield(target) && self.object_ref(target) == source && self.counter_count(target, kind) > 0)
                    }
                    ReplacementSpec::PreventSelfCreatureCombatDamageWithCounterPerSource(_) => {
                        event.combat
                            && event.source.facts.battlefield
                            && event.source.facts.is_creature()
                            && event.target == Target::Card(source.card)
                    }
                    ReplacementSpec::PreventSelfNoncombatDamageWithCounters => {
                        !event.combat
                            && event.target == Target::Card(source.card)
                            && self.damage_prevention_allowed(event)
                    }
                    ReplacementSpec::PreventSelfDamageWithCounters
                    | ReplacementSpec::HealPreviousDamageToSelf => {
                        matches!(event.target, Target::Card(target) if self.on_battlefield(target) && self.object_ref(target) == source)
                    }
                    ReplacementSpec::PreventCombatDamageToSelf => {
                        event.combat
                            && event.target == Target::Card(source.card)
                            && self.damage_prevention_allowed(event)
                    }
                    ReplacementSpec::PreventAllDamageToSelf
                    | ReplacementSpec::PreventAllDamageToSelfDuringOwnTurn
                    | ReplacementSpec::PreventSelfDamageWithReflexive { .. } => {
                        (spec != ReplacementSpec::PreventAllDamageToSelfDuringOwnTurn
                            || self.state.active == object.controller)
                            && self.damage_prevention_allowed(event)
                            && matches!(event.target, Target::Card(target) if self.on_battlefield(target) && self.object_ref(target) == source)
                    }
                    ReplacementSpec::ControlledColorOrKindDamageToOpponentPlus {
                        colors,
                        kinds,
                        ..
                    } => {
                        event.source.controller == object.controller
                            && (event.source.facts.colors & object.text_changes.colors(colors) != 0
                                || event.source.facts.kinds & kinds != 0)
                            && self.damage_recipient_controller(event) != object.controller
                    }
                    ReplacementSpec::SpellDamageToOpponentPlus(_) => {
                        event.source.facts.spell
                            && self.damage_recipient_controller(event) != object.controller
                    }
                    ReplacementSpec::PreventDamageToEquippedCreature(_)
                    | ReplacementSpec::PreventEquippedDamageByControlledCreatureCount => {
                        self.damage_prevention_allowed(event)
                            && matches!(event.target, Target::Card(target)
                                if object.attached_to == Some(self.object_ref(target)))
                            && creature_recipient.is_some()
                            && self.has_subtype(id, "Equipment")
                            && match spec {
                                ReplacementSpec::PreventDamageToEquippedCreature(amount) => amount > 0,
                                _ => {
                                    let amount = creature_counts[object.controller.index()]
                                        .get_or_insert_with(|| self.equipment_creature_count(source));
                                    *amount > 0
                                }
                            }
                    }
                    ReplacementSpec::CapDamageToControllerOrPlaneswalker(maximum) => {
                        event.amount > i128::from(maximum)
                            && self.damage_prevention_allowed(event)
                            && (event.target == Target::Player(object.controller)
                                || *planeswalker_recipient == Some(object.controller))
                    }
                    ReplacementSpec::PreventDamageToControlledPlaneswalkers(amount) => {
                        amount != 0
                            && *planeswalker_recipient == Some(object.controller)
                            && self.damage_prevention_allowed(event)
                    }
                    ReplacementSpec::PreventOpposingDamageToController(amount)
                    | ReplacementSpec::PreventCreatureDamageToController(amount) => {
                        let source_matches = match spec {
                            ReplacementSpec::PreventCreatureDamageToController(_) => {
                                event.source.facts.is_creature()
                            }
                            _ => event.source.controller != object.controller,
                        };
                        amount != 0
                            && source_matches
                            && event.target == Target::Player(object.controller)
                            && self.damage_prevention_allowed(event)
                    }
                    ReplacementSpec::PreventChosenNameDamageToControllerOrPermanent => {
                        self.damage_recipient_controller(event) == object.controller
                            && matches!(
                                ability_world::CharacteristicWorld::entry_value(self, source),
                                Some(EntryChoiceValue::CardName(name)) if name.matches(event.source.facts.name)
                            )
                            && self.damage_prevention_allowed(event)
                    }
                    ReplacementSpec::PreventOpposingDamageToControllerOrPermanent(amount) => {
                        amount != 0
                            && event.source.controller != object.controller
                            && self.damage_recipient_controller(event) == object.controller
                            && self.damage_prevention_allowed(event)
                    }
                    ReplacementSpec::PreventSpellDamageToYouOrOtherPermanent
                    | ReplacementSpec::PreventNoncombatDamageToYouOrOtherPermanent => {
                        (if spec == ReplacementSpec::PreventSpellDamageToYouOrOtherPermanent {
                            event.source.facts.spell
                        } else {
                            !event.combat
                        }) && self.damage_prevention_allowed(event)
                            && self.damage_recipient_controller(event) == object.controller
                            && event.target != Target::Card(id)
                    }
                    ReplacementSpec::CapDamageToOtherControlledSubtype { subtype, maximum } => {
                        event.amount > i128::from(maximum)
                            && self.damage_prevention_allowed(event)
                            && matches!(event.target, Target::Card(target)
                                if target != id && self.on_battlefield(target)
                                    && self.state.objects[target as usize].controller == object.controller
                                    && self.has_subtype(target, subtype))
                    }
                    ReplacementSpec::PreventDamageToControlledCreatureTokens => {
                        *creature_recipient == Some(object.controller)
                            && self.damage_prevention_allowed(event)
                            && matches!(event.target, Target::Card(target)
                                if self.state.objects[target as usize].is_token())
                    }
                    ReplacementSpec::PreventDamageToControlledAttackers => {
                        *creature_recipient == Some(object.controller)
                            && self.damage_prevention_allowed(event)
                            && matches!(event.target, Target::Card(target)
                                if ability_world::CharacteristicWorld::attacking(self, target))
                    }
                    ReplacementSpec::PreventDamageToOtherAttackingSubtype(subtype) => {
                        self.damage_prevention_allowed(event)
                            && matches!(event.target, Target::Card(target)
                                if target != id && self.state.objects[target as usize].controller == object.controller
                                    && ability_world::CharacteristicWorld::attacking(self, target)
                                    && self.has_subtype(target, subtype))
                    }
                    ReplacementSpec::PreventOtherCreatureNoncombatDamage => {
                        !event.combat
                            && self.damage_prevention_allowed(event)
                            && matches!(event.target, Target::Card(target) if self.on_battlefield(target) && self.is_creature(target) && self.object_ref(target) != source && self.state.objects[target as usize].controller == object.controller)
                    }
                    ReplacementSpec::PreventControlledOpponentDamageAndMill => {
                        event.source.controller == object.controller
                            && event.target == Target::Player(object.controller.other())
                    }
                    ReplacementSpec::PreventControllerDamageAndMill { .. }
                    | ReplacementSpec::PreventControllerDamageWithCounterPerSource(_) => {
                        event.target == Target::Player(object.controller)
                    }
                    _ => false,
                };
                if applies {
                    out.push(DamageReplacement::Printed(ReplacementEffectView {
                        source,
                        source_card: object.card,
                        ability,
                    }));
                }
            }
        }
        if let Some(roles) = &self.state.roles {
            if let Some(redirections) = &roles.creature_damage_redirections {
                let controller = self.damage_recipient_controller(event);
                let chosen =
                    batch.and_then(|batch| batch.chosen_player_redirection[controller.index()]);
                out.extend(redirections.iter().copied().filter_map(|mut effect| {
                    if effect.controller != controller
                        || (effect.player_and_permanents_this_turn && chosen.is_some_and(|id| id != effect.id))
                        || applied(DamageReplacementId::Resolved(effect.id))
                    {
                        return None;
                    }
                    if effect.follow_source_attachment {
                        effect.recipient = equipment::current_or_last_attachment(
                            &self.state.objects,
                            effect.source,
                            Some(effect.recipient),
                        )?;
                    }
                    let id = effect.recipient.card;
                    if !self.on_battlefield(id) || self.object_ref(id) != effect.recipient {
                        return None;
                    }
                    let recipient_kinds = self.current_kinds(id);
                    let eligible = if effect.follow_source_attachment {
                        1
                    } else if effect.player_and_permanents_this_turn {
                        1 | crate::cards::PLANESWALKER_KIND
                    } else {
                        1 | crate::cards::PLANESWALKER_KIND | crate::cards::BATTLE_KIND
                    };
                    if recipient_kinds & eligible == 0 {
                        return None;
                    }
                    let recipient = Target::Card(id);
                    let applies = if effect.player_and_permanents_this_turn {
                        event.target != recipient
                            || chosen.is_none()
                                && batch
                                    .and_then(|batch| batch.redirect_recipients.as_deref())
                                    .is_some_and(|recipients| recipients.has_other(controller, recipient))
                    } else {
                        matches!(event.target, Target::Card(target)
                            if target != effect.recipient.card && self.on_battlefield(target) && self.is_creature(target))
                    };
                    applies.then_some(DamageReplacement::Redirect(effect))
                }));
            }
            if !roles.damage_doublers.is_empty() {
                let recipient = self.damage_recipient_controller(event);
                out.extend(roles.damage_doublers.iter().copied().filter_map(|effect| {
                    (effect.recipient == recipient
                        && !applied(DamageReplacementId::Resolved(effect.id)))
                    .then_some(DamageReplacement::Resolved(effect))
                }));
            }
            out.extend(
                roles
                    .controlled_damage_doublers
                    .iter()
                    .copied()
                    .filter_map(|effect| {
                        (effect.controller == event.source.controller
                            && !applied(DamageReplacementId::Resolved(effect.id)))
                        .then_some(DamageReplacement::DoubleControlled(effect))
                    }),
            );
            if !roles.player_or_battle_damage_increases.is_empty()
                && match event.target {
                    Target::Player(_) => true,
                    Target::Card(target) => {
                        self.on_battlefield(target)
                            && self.current_kinds(target) & crate::cards::BATTLE_KIND != 0
                    }
                    _ => false,
                }
            {
                out.extend(
                    roles
                        .player_or_battle_damage_increases
                        .iter()
                        .copied()
                        .filter_map(|effect| {
                            (!applied(DamageReplacementId::Resolved(effect.id)))
                                .then_some(DamageReplacement::IncreaseToPlayerOrBattle(effect))
                        }),
                );
            }
            if let Some(increases) = &roles.color_damage_increases {
                out.extend(
                    legality_work::rows(increases)
                        .iter()
                        .copied()
                        .filter_map(|effect| {
                            (effect.controller == event.source.controller
                                && event.source.facts.has_color(effect.color)
                                && !applied(DamageReplacementId::Resolved(effect.id)))
                            .then_some(DamageReplacement::IncreaseByColor(effect))
                        }),
                );
            }
            if !event.combat {
                out.extend(
                    roles
                        .noncombat_damage_increases
                        .iter()
                        .copied()
                        .filter_map(|effect| {
                            (effect.controller == event.source.controller
                                && !applied(DamageReplacementId::Resolved(effect.id)))
                            .then_some(DamageReplacement::Increase(effect))
                        }),
                );
            }
        }
        out
    }
    fn recipient_prevention_remaining(&self, id: u64, event: &DamageEvent) -> Option<u64> {
        let shield = self
            .state
            .roles
            .as_ref()?
            .creature_damage_shields
            .iter()
            .find(|s| s.id == id)?;
        let CreatureDamageShieldScope::NextDamage {
            recipient,
            remaining,
            combat_only,
        } = shield.scope
        else {
            return None;
        };
        ((!combat_only || event.combat)
            && event.target == recipient.target
            && self.same_target_object(recipient))
        .then_some(remaining)
    }

    pub(super) fn consume_recipient_prevention(
        &mut self,
        id: u64,
        event: &DamageEvent,
        amount: u64,
    ) -> bool {
        if amount == 0
            || event.amount <= 0
            || amount > u64::try_from(event.amount).unwrap_or(u64::MAX)
            || !self.damage_prevention_allowed(event)
            || self
                .recipient_prevention_remaining(id, event)
                .is_none_or(|left| left < amount)
        {
            return false;
        }
        let rows = &mut self
            .state
            .roles
            .as_mut()
            .or_rollback("active prevention")
            .creature_damage_shields;
        let shield = rows
            .iter_mut()
            .find(|s| s.id == id)
            .or_rollback("recipient shield");
        let CreatureDamageShieldScope::NextDamage { remaining, .. } = &mut shield.scope else {
            unreachable!()
        };
        *remaining -= amount;
        if *remaining == 0 {
            rows.retain(|s| s.id != id);
        }
        true
    }

    fn batch_damage_preventions(&self, batch: &DamageBatch) -> Vec<DamagePreventionView> {
        let event = &batch.events[batch.next];
        let mut options = self.damage_preventions(event, &batch.used_preventions);
        // CR 615.7 permits splitting a shield across simultaneous hits. Ordering
        // alone covers zero or maximum prevention, but misses partial splits.
        if batch.order == DamageOrder::Ordered {
            // Index active finite shields and later preventable amounts once,
            // even if many independent shields cover the same recipient.
            let limits = std::cell::LazyCell::new(|| {
                let mut limits = linear::IdMap::default();
                let roles = self.state.roles.as_ref().or_rollback("recipient shield");
                for shield in legality_work::rows(&roles.creature_damage_shields) {
                    if let CreatureDamageShieldScope::NextDamage {
                        remaining,
                        combat_only,
                        ..
                    } = shield.scope
                    {
                        *limits.entry(u128::from(shield.id)) = (remaining, combat_only);
                    }
                }
                limits
            });
            let later = std::cell::LazyCell::new(|| {
                let mut amounts = [0u64; 2];
                for (_, hit) in batch.same_recipient_hits().skip(1) {
                    if self.damage_prevention_allowed(hit) {
                        let amount = u64::try_from(hit.amount).unwrap_or(u64::MAX);
                        amounts[0] = amounts[0].saturating_add(amount);
                        if hit.combat {
                            amounts[1] = amounts[1].saturating_add(amount);
                        }
                    }
                }
                amounts
            });
            for index in 0..options.len() {
                let choice = options[index];
                let DamagePreventionKind::RecipientThisTurn { id, amount } = choice.kind else {
                    continue;
                };
                if amount <= 1 {
                    continue;
                }
                let &(remaining, combat_only) =
                    limits.get(u128::from(id)).or_rollback("recipient shield");
                let available = later[usize::from(combat_only)];
                for share in remaining.saturating_sub(available).max(1)..amount {
                    legality_work::charge(1);
                    options.push(DamagePreventionView {
                        kind: DamagePreventionKind::RecipientThisTurn { id, amount: share },
                        ..choice
                    });
                }
            }
        }
        options
    }

    fn damage_preventions(
        &self,
        event: &DamageEvent,
        used: &[(ObjectRef, DamagePreventionKind)],
    ) -> Vec<DamagePreventionView> {
        if event.amount <= 0 {
            return Vec::new();
        }
        let mut consumed = linear::IdSet::default();
        for &(source, kind) in legality_work::rows(used) {
            if let Some(key) = prevention_key(source, kind) {
                consumed.insert(key);
            }
        }
        let applied = |source, kind| {
            consumed.contains(prevention_key(source, kind).or_rollback("consumable shield"))
        };
        let prevention_allowed = self.damage_prevention_allowed(event);
        let mut out = Vec::new();
        if let Target::Card(id) = event.target {
            let source = self.object_ref(id);
            let kind = DamagePreventionKind::ShieldCounter;
            let used_for_batch = applied(source, kind);
            if (!used_for_batch && self.counter_count(id, CounterKind::Shield) > 0)
                || (used_for_batch && prevention_allowed)
            {
                out.push(DamagePreventionView {
                    source,
                    source_card: self.state.objects[id as usize].card,
                    kind,
                });
            }
        }
        // CR615.12a still applies a next-instance effect once to an
        // unpreventable event. It neither prevents damage nor consumes the
        // shield: its event-local used key supplies termination.
        out.extend(
            self.source_prevention_candidates(event)
                .into_iter()
                .filter(|choice| !applied(choice.source, choice.kind)),
        );
        if !prevention_allowed {
            return out;
        }
        if let Target::Player(player) = event.target {
            for (source, protection) in ability_world::player_protections(self, player) {
                if !protection.matches(event.source.controller != player, || {
                    event.source.facts.name
                }) {
                    continue;
                }
                let kind = match protection {
                    ability_world::PlayerProtection::Opponents => {
                        DamagePreventionKind::ProtectionOpponents
                    }
                    ability_world::PlayerProtection::CardName(name) => {
                        DamagePreventionKind::ProtectionCardName(name)
                    }
                };
                if !legality_work::rows(&out)
                    .iter()
                    .any(|choice| choice.kind == kind)
                {
                    out.push(DamagePreventionView {
                        source: self.object_ref(source),
                        source_card: self.state.objects[source as usize].card,
                        kind,
                    });
                }
            }
        }
        if let Some(roles) = &self.state.roles {
            if let Some(shields) = &roles.prevention_damage_shields {
                let recipient = self.damage_recipient_controller(event);
                if event.source.controller != recipient {
                    out.extend(legality_work::rows(shields).iter().filter_map(|shield| {
                        let kind = DamagePreventionKind::OpposingDamageWithFollowUp(shield.id);
                        (shield.mandatory_target.is_none()
                            && shield.source.controller == recipient
                            && !applied(shield.source.reference, kind))
                        .then_some(DamagePreventionView {
                            source: shield.source.reference,
                            source_card: shield.source.facts.card,
                            kind,
                        })
                    }));
                }
            }
            if !roles.nonhuman_source_damage_shields.is_empty()
                && !event.source.facts.has_subtype("Human")
            {
                legality_work::relation_reads(roles.nonhuman_source_damage_shields.len());
                out.extend(
                    legality_work::rows(&roles.nonhuman_source_damage_shields)
                        .iter()
                        .map(|shield| DamagePreventionView {
                            source: shield.source,
                            source_card: shield.source_card,
                            kind: DamagePreventionKind::CreatureSourcesThisTurn(shield.id),
                        }),
                );
            }
            if !roles.creature_damage_shields.is_empty() {
                let creature_controller = match event.target {
                    Target::Card(id) if self.on_battlefield(id) && self.is_creature(id) => {
                        Some(self.state.objects[id as usize].controller)
                    }
                    _ => None,
                };
                let creature_source =
                    event.source.facts.battlefield && event.source.facts.is_creature();
                out.extend(legality_work::rows(&roles.creature_damage_shields).iter().filter_map(|shield| {
                    let controlled_creature = creature_controller == Some(shield.controller);
                    let (applies, kind) = match shield.scope {
                        CreatureDamageShieldScope::NextDamage { recipient, remaining, combat_only } => (
                            (!combat_only || event.combat)
                                && event.target == recipient.target && self.same_target_object(recipient),
                            DamagePreventionKind::RecipientThisTurn { id:shield.id, amount:remaining.min(u64::try_from(event.amount).unwrap_or(u64::MAX)) },
                        ),
                        CreatureDamageShieldScope::ToRecipientFromColor { recipient, color } => (
                            event.target == recipient.target
                                && self.same_target_object(recipient)
                                && event.source.facts.colors() & (1 << color.index()) != 0,
                            DamagePreventionKind::ControlledCreaturesThisTurn(shield.id),
                        ),
                        CreatureDamageShieldScope::ToPermanent(object) => (
                            matches!(event.target, Target::Card(id) if self.object_ref(id) == object),
                            DamagePreventionKind::ControlledCreaturesThisTurn(shield.id),
                        ),
                        CreatureDamageShieldScope::FromPermanentToSource(dealer) => (
                            event.source.reference == dealer
                                && matches!(event.target, Target::Card(id) if self.object_ref(id) == shield.source),
                            DamagePreventionKind::ControlledCreaturesThisTurn(shield.id),
                        ),
                        CreatureDamageShieldScope::ToPermanentFromColorless(object) => (
                            event.source.facts.colors() == 0
                                && matches!(event.target, Target::Card(id) if self.object_ref(id) == object),
                            DamagePreventionKind::ControlledCreaturesThisTurn(shield.id),
                        ),
                        CreatureDamageShieldScope::FromPermanent { object, combat_only } => (
                            event.source.reference==object && (!combat_only || event.combat),
                            DamagePreventionKind::CreatureSourcesThisTurn(shield.id),
                        ),
                        CreatureDamageShieldScope::CombatFromOrTo(object) => (
                            event.combat && (event.source.reference==object || matches!(event.target, Target::Card(id) if self.object_ref(id)==object)),
                            DamagePreventionKind::CreatureSourcesThisTurn(shield.id),
                        ),
                        CreatureDamageShieldScope::CombatToPermanent(object) => (
                            event.combat && matches!(event.target, Target::Card(id) if self.object_ref(id)==object),
                            DamagePreventionKind::ControlledCreaturesThisTurn(shield.id),
                        ),
                        CreatureDamageShieldScope::AllCreatures => (
                            creature_controller.is_some(),
                            DamagePreventionKind::ControlledCreaturesThisTurn(shield.id),
                        ),
                        CreatureDamageShieldScope::CreatureSources => (
                            creature_source,
                            DamagePreventionKind::CreatureSourcesThisTurn(shield.id),
                        ),
                        CreatureDamageShieldScope::NonhumanSources => unreachable!("non-Human shields have their own candidate list"),
                        CreatureDamageShieldScope::SourcesWithColor(color) => (
                            event.source.facts.colors & color != 0,
                            DamagePreventionKind::CreatureSourcesThisTurn(shield.id),
                        ),
                        CreatureDamageShieldScope::CombatWithoutKeyword(keyword) => (
                            event.combat && creature_source && !event.source.keywords.contains(keyword),
                            DamagePreventionKind::CreatureSourcesThisTurn(shield.id),
                        ),
                        CreatureDamageShieldScope::CombatWithoutColor(color) => (
                            event.combat && creature_source && event.source.facts.colors & color == 0,
                            DamagePreventionKind::CreatureSourcesThisTurn(shield.id),
                        ),
                        CreatureDamageShieldScope::Source => (
                            matches!(event.target, Target::Card(id) if self.object_ref(id) == shield.source),
                            DamagePreventionKind::ControlledCreaturesThisTurn(shield.id),
                        ),
                        CreatureDamageShieldScope::ControlledCreatures => (
                            controlled_creature,
                            DamagePreventionKind::ControlledCreaturesThisTurn(shield.id),
                        ),
                        CreatureDamageShieldScope::ControlledCreaturesFromColors(colors) => (
                            controlled_creature && event.source.facts.colors & colors != 0,
                            DamagePreventionKind::ControlledCreaturesThisTurn(shield.id),
                        ),
                        CreatureDamageShieldScope::CombatFromAttackers => (
                            event.combat && creature_source && event.source.facts.attacking,
                            DamagePreventionKind::CreatureSourcesThisTurn(shield.id),
                        ),
                        CreatureDamageShieldScope::CombatToPlayers => (
                            event.combat && matches!(event.target, Target::Player(_)),
                            DamagePreventionKind::CreatureSourcesThisTurn(shield.id),
                        ),
                        CreatureDamageShieldScope::CombatSourcesWithPowerAtMost(maximum) => (
                            event.combat && creature_source && event.source.facts.power <= maximum,
                            DamagePreventionKind::CreatureSourcesThisTurn(shield.id),
                        ),
                        CreatureDamageShieldScope::CombatFromCreaturesControlledBy(player) => (
                            event.combat && creature_source && event.source.controller == player,
                            DamagePreventionKind::CreatureSourcesThisTurn(shield.id),
                        ),
                        CreatureDamageShieldScope::CombatExceptEnchantedOrEnchantmentCreatures => (
                            event.combat
                                && !(creature_source
                                    && self.object_ref(event.source.reference.card)
                                        == event.source.reference
                                    && self
                                        .is_enchanted_or_enchantment(event.source.reference.card)),
                            DamagePreventionKind::CreatureSourcesThisTurn(shield.id),
                        ),
                        CreatureDamageShieldScope::ToArtifactCreatures => (
                            creature_controller.is_some()
                                && matches!(event.target, Target::Card(id) if self.current_kinds(id) & 16 != 0),
                            DamagePreventionKind::ControlledCreaturesThisTurn(shield.id),
                        ),
                        CreatureDamageShieldScope::CombatFromOtherCreatures => (
                            event.combat && creature_source && event.source.reference != shield.source,
                            DamagePreventionKind::CreatureSourcesThisTurn(shield.id),
                        ),
                        CreatureDamageShieldScope::CombatToControlledSubtype(subtype) => (
                            event.combat
                                && matches!(event.target, Target::Card(target)
                                    if self.on_battlefield(target)
                                        && self.state.objects[target as usize].controller
                                            == shield.controller
                                        && self.has_subtype(target, subtype)),
                            DamagePreventionKind::ControlledCreaturesThisTurn(shield.id),
                        ),
                        CreatureDamageShieldScope::FromPermanentUntilNextTurn(object) => (
                            event.source.reference == object,
                            DamagePreventionKind::PermanentUntilNextTurn(shield.id),
                        ),
                        CreatureDamageShieldScope::FromOrToPermanentUntilNextTurn(object) => (
                            event.source.reference == object
                                || matches!(event.target, Target::Card(id) if self.object_ref(id) == object),
                            DamagePreventionKind::PermanentUntilNextTurn(shield.id),
                        ),
                        CreatureDamageShieldScope::OpposingCreatureSources => (
                            creature_source && event.source.controller != shield.controller,
                            DamagePreventionKind::CreatureSourcesThisTurn(shield.id),
                        ),
                        CreatureDamageShieldScope::PlayerAndCreaturesFromCreatures => (
                            creature_source
                                && (controlled_creature
                                    || event.target == Target::Player(shield.controller)),
                            DamagePreventionKind::CreatureSourcesThisTurn(shield.id),
                        ),
                    };
                    (applies && !applied(shield.source, kind)).then_some(
                        DamagePreventionView {
                            source: shield.source,
                            source_card: shield.source_card,
                            kind,
                        },
                    )
                }));
            }
            for shield in legality_work::rows(&roles.player_damage_shields) {
                let kind = if shield.protection_from_everything {
                    DamagePreventionKind::ProtectionEverything
                } else if shield.expires_turn.is_some() {
                    DamagePreventionKind::ThisTurn
                } else {
                    DamagePreventionKind::UntilNextTurn
                };
                if event.target == Target::Player(shield.controller)
                    && !applied(shield.source, kind)
                {
                    out.push(DamagePreventionView {
                        source: shield.source,
                        source_card: shield.source_card,
                        kind,
                    });
                }
            }
            for row in legality_work::rows(&roles.source_linked_effects) {
                if row.kind == SourceLinkedEffectKind::PreventDamageBy
                    && source_linked_effects::active(self, row)
                    && row.recipient == event.source.reference
                    && !applied(row.source, DamagePreventionKind::SourceLinkedDamage)
                {
                    out.push(DamagePreventionView {
                        source: row.source,
                        source_card: self.state.objects[row.source.card as usize].card,
                        kind: DamagePreventionKind::SourceLinkedDamage,
                    });
                }
            }
        }
        for id in self.attached_damage_preventions(event) {
            let source = self.object_ref(id);
            let kind = DamagePreventionKind::SourceLinkedDamage;
            if !applied(source, kind) {
                out.push(DamagePreventionView {
                    source,
                    source_card: self.state.objects[id as usize].card,
                    kind,
                });
            }
        }
        if event.combat {
            for id in self.live_attachments_with(event.source.reference, |f| {
                matches!(
                    f,
                    crate::cards::StaticAbilityFragment::PreventAttachedCombatDamage
                )
            }) {
                out.push(DamagePreventionView {
                    source: self.object_ref(id),
                    source_card: self.state.objects[id as usize].card,
                    kind: DamagePreventionKind::CombatBySource,
                });
            }
        }
        if event.combat && event.source.keywords.contains(Keywords::PREVENT_COMBAT_BY) {
            out.push(DamagePreventionView {
                source: event.source.reference,
                source_card: event.source.facts.card,
                kind: DamagePreventionKind::CombatBySource,
            });
        }
        if let Target::Card(id) = event.target {
            let keywords = self.keywords(id);
            let mut add = |kind| {
                out.push(DamagePreventionView {
                    source: self.object_ref(id),
                    source_card: self.state.objects[id as usize].card,
                    kind,
                })
            };
            if event.combat && keywords.contains(Keywords::PREVENT_COMBAT_TO) {
                add(DamagePreventionKind::CombatToRecipient);
            }
            if keywords.contains(Keywords::PROTECTION_EVERYTHING) {
                add(DamagePreventionKind::ProtectionEverything);
            }
            if keywords.protects_from_parity(|| Some(event.source.facts.odd_mana_value)) {
                add(DamagePreventionKind::ProtectionManaValueParity);
            }
            if ability_world::CharacteristicWorld::protection_exception(self, id)
                .is_some_and(|allowed| allowed != event.source.facts.source_mana_value)
            {
                add(DamagePreventionKind::ProtectionManaValue);
            }
            if keywords.contains(Keywords::PROTECTION_COLORLESS) && event.source.facts.colors == 0 {
                add(DamagePreventionKind::ProtectionColorless);
            }
            if keywords.contains(Keywords::PROTECTION_MULTICOLORED)
                && event.source.facts.colors.count_ones() > 1
            {
                add(DamagePreventionKind::ProtectionMulticolored);
            }
            if keywords.contains(Keywords::PROTECTION_PLANESWALKERS)
                && event.source.facts.kinds & 64 != 0
            {
                add(DamagePreventionKind::ProtectionPlaneswalkers);
            }
            if keywords.contains(Keywords::PROTECTION_OPPONENTS)
                && self.state.objects[id as usize].controller != event.source.controller
            {
                add(DamagePreventionKind::ProtectionOpponents);
            }
            if keywords.contains(Keywords::PROTECTION_INSTANT_SORCERY)
                && event.source.facts.kinds & (4 | 8) != 0
            {
                add(DamagePreventionKind::ProtectionInstantSorcery);
            }
            let protections = ability_world::CharacteristicWorld::protections_from_source(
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
            );
            if protections.subtype {
                add(DamagePreventionKind::ProtectionSubtype);
            }
            for quality in protections.qualities() {
                add(DamagePreventionKind::ProtectionFrom(quality));
            }
            let protected_colors = if protections.each_color_preserving_auras {
                event.source.facts.colors
            } else {
                keywords.protection_colors() & event.source.facts.colors
            };
            for color in crate::cards::ChoiceColor::ALL {
                if protected_colors & (1 << color.index()) != 0 {
                    add(DamagePreventionKind::ProtectionColor(color));
                }
            }
        }
        out
    }
    pub(super) fn can_receive_damage(&self, id: CardId) -> bool {
        // CR 120.1a limits damage to these permanent types.
        self.on_battlefield(id)
            && self.current_kinds(id) & (1 | 64 | crate::cards::BATTLE_KIND) != 0
    }

    fn enchanted_damage_recipient(&self, aura: CardId) -> Option<CardId> {
        let recipient = self.state.objects[aura as usize].attached_to?;
        // CR 303.4m still identifies the exact attachment before the next SBA.
        (self.can_receive_damage(recipient.card) && self.object_ref(recipient.card) == recipient)
            .then_some(recipient.card)
    }

    fn equipment_creature_count(&self, provider: ObjectRef) -> i128 {
        self.stat_value(
            StatValue::Count(crate::cards::CountFilter::controlled(
                crate::cards::CREATURE_KIND,
            )),
            provider,
            self.state.objects[provider.card as usize].controller,
        )
    }

    fn modify_damage(&mut self, choice: ReplacementEffectView, batch: &mut DamageBatch) {
        let event = &mut batch.events[batch.next];
        match choice.spec() {
            ReplacementSpec::DoubleControlledChosenTypeDamage
            | ReplacementSpec::DoubleControlledOddManaValueDamage
            | ReplacementSpec::DoubleControlledSubtypeDamage(_)
            | ReplacementSpec::DoubleDamage
            | ReplacementSpec::DoubleCreatureDamage
            | ReplacementSpec::DoubleDamageToController
            | ReplacementSpec::DoubleDamageToSelf
            | ReplacementSpec::DoubleSelfCombatDamageToPlayer
            | ReplacementSpec::DoubleEnteredCreatureDamage
            | ReplacementSpec::DoubleOpponentDamage
            | ReplacementSpec::DoubleOpponentNoncombatDamage
            | ReplacementSpec::ConditionalDoubleControlledNoncombatDamage { .. }
            | ReplacementSpec::DoubleEquippedDamage => Self::double_damage(event),
            ReplacementSpec::ReplaceControlledNoncombatDamageToOpposingCreaturesWithCounters => {
                let Target::Card(recipient) = event.target else {
                    unreachable!("damage-to-counters replacement requires a creature recipient");
                };
                if let Some(placement) = self.damage_minus_one_counter_placement(event, recipient) {
                    batch.replacement_counter_placements.push(placement);
                }
                // The damage is replaced even if the placement is prohibited.
                event.amount = 0;
            }
            ReplacementSpec::MultiplyControlledDamage(factor) => {
                event.amount = event
                    .amount
                    .checked_mul(i128::from(factor))
                    .capacity("damage replacement quantity exhausted");
            }
            ReplacementSpec::ControlledNoncreatureDamageToCreatureBattleOrOpponentPlus(amount)
            | ReplacementSpec::SpellDamageToOpponentPlus(amount)
            | ReplacementSpec::NoncombatDamageToOpponentPlus(amount)
            | ReplacementSpec::OtherControlledColorDamagePlus { amount, .. }
            | ReplacementSpec::ControlledColorSpellOrPlaneswalkerDamagePlus { amount, .. }
            | ReplacementSpec::ControlledSubtypeDamagePlus { amount, .. }
            | ReplacementSpec::ControlledColorOrKindDamageToOpponentPlus { amount, .. }
            | ReplacementSpec::ConditionalNoncombatDamageToOpponentPlus { amount, .. }
            | ReplacementSpec::ConditionalControlledDamageToOpponentPlus { amount, .. } => {
                event.amount = event
                    .amount
                    .checked_add(i128::from(amount))
                    .capacity("damage replacement quantity exhausted");
            }
            ReplacementSpec::ControlledDamageToOpponentPlusSourceCounters(kind) => {
                event.amount = event
                    .amount
                    .checked_add(i128::from(self.counter_count(choice.source.card, kind)))
                    .capacity("damage replacement quantity exhausted");
            }
            ReplacementSpec::NoncombatDamagePlusSourcePower => {
                // CR107.1b uses signed intermediate values and clamps the final damage result.
                event.amount = event
                    .amount
                    .checked_add(self.stats(choice.source.card).power)
                    .capacity("damage replacement quantity exhausted")
                    .max(0);
            }
            ReplacementSpec::NoncombatDamageToOpponentAtLeastSourcePower { .. } => {
                event.amount = self.stats(choice.source.card).power;
            }
            ReplacementSpec::HealPreviousDamageToSelf => {
                if !batch.heals.contains(&choice.source) {
                    batch.heals.push(choice.source);
                }
            }
            ReplacementSpec::RedirectControlledDamageToSource => {
                event.target = Target::Card(choice.source.card);
            }
            ReplacementSpec::RedirectControllerDamageToEnchantedCreature => {
                event.target = Target::Card(
                    self.enchanted_damage_recipient(choice.source.card)
                        .or_rollback("applicable damage redirection has an enchanted recipient"),
                );
            }
            ReplacementSpec::PreventSelfDamageWithCounters
            | ReplacementSpec::PreventSelfNoncombatDamageWithCounters => {
                let amount = u64::try_from(event.amount)
                    .capacity("prevented damage counter quantity exhausted");
                let player = self.state.objects[choice.source.card as usize].controller;
                batch
                    .damage_counters
                    .push(DamageCounterReceipt::DamageAmount(
                        choice.source,
                        player,
                        amount,
                    ));
                // The noncombat variant requires actual prevention and is excluded
                // above when damage cannot be prevented. The other effect still
                // places counters under CR 615.12.
                if self.damage_prevention_allowed(event) {
                    event.amount = 0;
                }
            }
            ReplacementSpec::PreventControllerDamageWithCounterPerSource(kind)
            | ReplacementSpec::PreventSelfCreatureCombatDamageWithCounterPerSource(kind) => {
                let placed_by = self.state.objects[choice.source.card as usize].controller;
                let receipt = DamageCounterReceipt::OncePerSource(DamageSourceCounterView {
                    recipient: choice.source,
                    placed_by,
                    kind,
                    prevention_ability: choice.ability,
                    damage_source: event.source.reference,
                });
                // Separate fragments of the same source's simultaneous damage may
                // have different prevention eligibility or become redirected here.
                if !batch.damage_counters.contains(&receipt) {
                    batch.damage_counters.push(receipt);
                }
                // CR 615.12: the counter is still placed for unpreventable damage.
                if self.damage_prevention_allowed(event) {
                    event.amount = 0;
                }
            }
            spec @ (ReplacementSpec::PreventControlledOpponentDamageAndMill
            | ReplacementSpec::PreventControllerDamageAndMill { .. }) => {
                let Target::Player(recipient) = event.target else {
                    unreachable!("damage prevention with milling requires a player recipient");
                };
                let factor = match spec {
                    ReplacementSpec::PreventControllerDamageAndMill { factor } => factor,
                    _ => 1,
                };
                // CR 615.5, 615.12: use the amount at this choice and mill
                // after damage even when the prevention cannot reduce it.
                let amount = event
                    .amount
                    .unsigned_abs()
                    .checked_mul(u128::from(factor))
                    .capacity("damage prevention mill quantity exhausted");
                batch.damage_mills.push((recipient, amount));
                if self.damage_prevention_allowed(event) {
                    event.amount = 0;
                }
            }
            ReplacementSpec::PreventSelfDamageAndRemoveOneCounter(kind) => {
                self.prevent_damage_removing_one_counter(choice, kind, batch);
            }
            spec @ (ReplacementSpec::PreventSelfDamageRemovingCounters { kind, .. }
            | ReplacementSpec::PreventSelfDamageAndRemoveCounterIfPresent(kind)
            | ReplacementSpec::PreventSelfDamageAndRemoveCounters(kind)) => {
                let amount = u128::try_from(event.amount).capacity("positive damage");
                if self.damage_prevention_allowed(event) {
                    event.amount = 0;
                }
                // CR 615.12: even unpreventable damage performs the additional removal.
                let trigger = match spec {
                    ReplacementSpec::PreventSelfDamageRemovingCounters { ability, .. } => {
                        Some(ability)
                    }
                    _ => None,
                };
                self.capture_prevention_result(
                    choice,
                    trigger,
                    amount,
                    Some(kind),
                    &mut batch.prevention_triggers,
                );
            }
            ReplacementSpec::PreventSelfDamageWithReflexive { ability } => {
                let prevented = u128::try_from(std::mem::take(&mut event.amount))
                    .capacity("positive preventable damage");
                self.capture_prevention_result(
                    choice,
                    Some(ability),
                    prevented,
                    None,
                    &mut batch.prevention_triggers,
                );
            }
            ReplacementSpec::PreventOpposingDamageToController(amount)
            | ReplacementSpec::PreventCreatureDamageToController(amount)
            | ReplacementSpec::PreventOpposingDamageToControllerOrPermanent(amount)
            | ReplacementSpec::PreventDamageToEquippedCreature(amount)
            | ReplacementSpec::PreventDamageToControlledPlaneswalkers(amount) => {
                event.amount = (event.amount - i128::from(amount)).max(0);
            }
            ReplacementSpec::PreventEquippedDamageByControlledCreatureCount => {
                event.amount = (event.amount - self.equipment_creature_count(choice.source)).max(0);
            }
            ReplacementSpec::CapDamageToControllerOrPlaneswalker(maximum)
            | ReplacementSpec::CapDamageToOtherControlledSubtype { maximum, .. } => {
                event.amount = i128::from(maximum);
            }
            ReplacementSpec::PreventCombatDamageToSelf
            | ReplacementSpec::PreventOtherCreatureNoncombatDamage
            | ReplacementSpec::PreventSpellDamageToYouOrOtherPermanent
            | ReplacementSpec::PreventNoncombatDamageToYouOrOtherPermanent
            | ReplacementSpec::PreventDamageToControlledAttackers
            | ReplacementSpec::PreventDamageToControlledCreatureTokens
            | ReplacementSpec::PreventDamageToOtherAttackingSubtype(_)
            | ReplacementSpec::PreventAllDamageToSelfDuringOwnTurn
            | ReplacementSpec::PreventAllDamageToSelf
            | ReplacementSpec::PreventChosenNameDamageToControllerOrPermanent => event.amount = 0,
            _ => unreachable!(),
        }
    }

    /// Prevent this recipient's simultaneous hits and defer the counter removal.
    /// This changes the batch only, so immutable damage queries remain cached.
    fn prevent_damage_removing_one_counter(
        &self,
        choice: ReplacementEffectView,
        kind: CounterKind,
        batch: &mut DamageBatch,
    ) {
        let rules = ability_evaluation::damage_prohibitions(self);
        if batch.events.len() > 1 {
            batch.index_counter_prevention(self);
            // The selected effect covers all the current hits to this recipient.
            // finish_damage_replacement accounts for the current hit separately.
            self.prevent_recipient_damage(batch, batch.next + 1, rules);
        }
        let event = &mut batch.events[batch.next];
        if rules.allows_prevention(event) {
            event.amount = 0;
        }
        // Future hits redirected here can still be prevented, but do
        // not cause a second removal in the same simultaneous event.
        let first = batch
            .redirect_recipients
            .as_mut()
            .and_then(|recipients| recipients.counter_prevention.as_mut())
            .is_none_or(|index| {
                !std::mem::replace(
                    index
                        .applied
                        .entry(printed_key((choice.source, choice.ability))),
                    true,
                )
            });
        if first {
            batch
                .prevention_triggers
                .get_or_insert_with(Default::default)
                .push(DamagePreventionReceipt {
                    effect: choice,
                    amount: 1,
                    removal: Some(kind),
                    packet: None,
                });
        }
    }

    fn capture_prevention_result(
        &mut self,
        effect: ReplacementEffectView,
        ability: Option<u16>,
        amount: u128,
        removal: Option<CounterKind>,
        receipts: &mut Option<SharedVec<DamagePreventionReceipt>>,
    ) {
        let receipts = receipts.get_or_insert_with(Default::default);
        if let Some(receipt) = receipts.iter_mut().find(|receipt| receipt.effect == effect) {
            // CR 615.13: one occurrence per effect for simultaneous damage.
            receipt.amount = receipt
                .amount
                .checked_add(amount)
                .capacity("prevented damage amount exhausted");
            return;
        }

        let packet = ability.map(|ability| {
            let source = self.object_view(effect.source.card);
            let ability = usize::from(ability);
            assert_eq!(
                source.card.triggers()[ability].condition,
                TriggerCondition::Reflexive
            );
            assert!(self.queue_trigger(&source, ability));
            let mut packet = self
                .state
                .pending_triggers
                .pop()
                .or_rollback("queued reflexive trigger");
            // CR 603.12: a new reflexive ability is not a triggered ability of the permanent.
            packet.additional_triggers = 0;
            Box::new(packet)
        });
        receipts.push(DamagePreventionReceipt {
            effect,
            amount,
            removal,
            packet,
        });
    }

    fn commit_damage_prevention_results(
        &mut self,
        receipts: Option<SharedVec<DamagePreventionReceipt>>,
    ) {
        for receipt in receipts.into_iter().flatten() {
            let source = receipt.effect.source;
            let facts = if let Some(kind) = receipt.removal {
                if !self.on_battlefield(source.card) || self.object_ref(source.card) != source {
                    continue;
                }
                // The full batch is covered, even when the first hit alone
                // would exhaust the counters. Remove only those still present.
                let requested = match receipt.effect.spec() {
                    ReplacementSpec::PreventSelfDamageAndRemoveOneCounter(_)
                    | ReplacementSpec::PreventSelfDamageAndRemoveCounterIfPresent(_) => 1,
                    _ => receipt.amount,
                };
                let removed =
                    u128::from(self.counter_count(source.card, kind)).min(requested) as u64;
                if removed == 0 {
                    continue;
                }
                self.record_mana_damage_step(cast_rollback_mana::ManaDamageStep::RemoveCounters {
                    recipient: source,
                    kind,
                    amount: removed,
                });
                self.pay_counters(source.card, &Counters::of(kind, removed));
                EventObjectFacts::CountersRemovedByPrevention {
                    kind,
                    amount: u128::from(removed),
                }
            } else {
                EventObjectFacts::DamagePrevented {
                    amount: receipt.amount,
                }
            };
            if let Some(mut packet) = receipt.packet {
                packet.set_event_object(EventObjectView {
                    object: source,
                    facts,
                    semantic_objects: None,
                    conniver_creature: None,
                    subtype_lki: None,
                });
                self.state.pending_triggers.push(*packet);
            }
        }
    }
    fn add_damage(event: &mut DamageEvent, amount: u64) {
        event.amount = event
            .amount
            .checked_add(i128::from(amount))
            .capacity("damage replacement quantity exhausted");
    }
    fn double_damage(event: &mut DamageEvent) {
        event.amount = event
            .amount
            .checked_mul(2)
            .capacity("damage replacement quantity exhausted");
    }
    fn apply_damage_replacement(&mut self, choice: DamageReplacement, batch: &mut DamageBatch) {
        let before = batch.events[batch.next];
        match choice {
            DamageReplacement::Printed(effect) => self.modify_damage(effect, batch),
            DamageReplacement::Resolved(_) | DamageReplacement::DoubleControlled(_) => {
                Self::double_damage(&mut batch.events[batch.next]);
            }
            DamageReplacement::Redirect(effect) => {
                if effect.player_and_permanents_this_turn {
                    batch.chosen_player_redirection[effect.controller.index()] = Some(effect.id);
                }
                batch.events[batch.next].target = Target::Card(effect.recipient.card);
            }
            DamageReplacement::Increase(effect) => {
                Self::add_damage(&mut batch.events[batch.next], u64::from(effect.amount));
            }
            DamageReplacement::IncreaseByColor(effect) => {
                Self::add_damage(&mut batch.events[batch.next], u64::from(effect.amount));
            }
            DamageReplacement::IncreaseToPlayerOrBattle(effect) => {
                Self::add_damage(&mut batch.events[batch.next], u64::from(effect.amount));
            }
        }
        self.finish_damage_replacement(choice, batch, before);
    }
    fn finish_damage_replacement(
        &self,
        choice: DamageReplacement,
        batch: &mut DamageBatch,
        before: DamageEvent,
    ) {
        batch.change_redirection_recipient(self, before);
        // A limited shield can be allocated after applying replacements to
        // multiple hits. Re-evaluate the affected recipient after redirection.
        if self
            .recipient_shields_combat_only(&batch.events[batch.next])
            .is_some()
        {
            batch.order = DamageOrder::Undecided;
        } else if batch.events[batch.next].target != before.target {
            batch.order = DamageOrder::Ordered;
        }
        batch.used.push(choice.id());
    }
    fn apply_chosen_damage_replacement(
        &mut self,
        id: DamageReplacementId,
        batch: &mut DamageBatch,
    ) {
        let choice = self
            .damage_replacements(&batch.events[batch.next], &batch.used, Some(batch), None)
            .into_iter()
            .find(|choice| choice.id() == id)
            .or_rollback("legal damage replacement");
        self.apply_damage_replacement(choice, batch);
    }
    pub(super) fn damage_replacement_candidates_exist(&self, events: &[DamageEvent]) -> bool {
        let has_candidates = || {
            let index = (events.len() > 1).then(|| DamageProviderIndex::new(self));
            let has_replacement = |event: &DamageEvent| {
                !self
                    .damage_replacements(event, &[], None, index.as_ref())
                    .is_empty()
            };
            let mut totals = linear::IdMap::<i128>::default();
            legality_work::rows(events).iter().any(|event| {
                if has_replacement(event) || !self.damage_preventions(event, &[]).is_empty() {
                    return true;
                }
                if event.amount <= 0
                    || !event.preventable
                    || !index
                        .as_ref()
                        .is_some_and(|providers| providers.has_damage_cap)
                {
                    return false;
                }
                // A cap can first apply when fragments of one simultaneous hit
                // combine. Use a linear upper bound per source slot, recipient
                // and damage kind. Only staging merges exact DamageSource values,
                // so a reused slot can at most cause an extra staging pass.
                let key = (linear::target(event.target) << 33)
                    | (u128::from(event.source.reference.card) << 1)
                    | u128::from(event.combat);
                let total = totals.entry(key);
                let repeated = *total > 0;
                *total = total.saturating_add(event.amount);
                repeated
                    && has_replacement(&DamageEvent {
                        amount: *total,
                        ..*event
                    })
            })
        };
        if events.len() > 1 {
            ability_evaluation::during_visit(self, has_candidates)
        } else {
            has_candidates()
        }
    }
    pub(super) fn stage_damage_replacements(
        &mut self,
        events: &[DamageEvent],
        remembering: Option<u64>,
    ) {
        let resume = if self.state.resolving.is_some() {
            ResumeMode::Program
        } else {
            ResumeMode::Pending
        };
        self.stage_damage_in_mode(events, remembering, resume);
    }

    pub(super) fn apply_mana_damage(&mut self, event: DamageEvent) {
        if self.damage_replacement_candidates_exist(&[event]) {
            self.stage_damage_in_mode(&[event], None, ResumeMode::ManaEffects);
        } else {
            self.commit_damage_batch(&[event], None, 0);
        }
    }

    fn stage_damage_in_mode(
        &mut self,
        events: &[DamageEvent],
        remembering: Option<u64>,
        resume: ResumeMode,
    ) {
        let cause_spell_colors = if resume == ResumeMode::Program {
            self.resolving_cause_colors()
        } else {
            0
        };
        let state = self.state.replacements.get_or_insert_with(|| {
            Box::new(ReplacementState {
                work: VecDeque::new(),
                active: None,
                attachment: None,
                resume: None,
                mode: resume,
            })
        });
        // A single simultaneous damage batch may contain repeated rows for one
        // exact source/recipient. They are one damage instance for "next time"
        // prevention, rather than consuming the shield on only one fragment.
        let mut combined: Vec<DamageEvent> = Vec::with_capacity(events.len());
        // Keep the first slot for each exact hit. The index is used only for
        // lookup, so its key order never changes the order of the hit rows.
        let mut first_slots: BTreeMap<DamageHitKey<'_>, usize> = BTreeMap::new();
        for event in events {
            if events.len() > 1 && event.amount > 0 {
                let key =
                    DamageHitKey(event.target, event.combat, event.preventable, &event.source);
                match first_slots.entry(key) {
                    Entry::Occupied(slot) => {
                        let existing = &mut combined[*slot.get()];
                        existing.amount = existing
                            .amount
                            .checked_add(event.amount)
                            .capacity("simultaneous damage quantity exhausted");
                        continue;
                    }
                    Entry::Vacant(slot) => {
                        slot.insert(combined.len());
                    }
                }
            }
            combined.push(*event);
        }
        let mut events = combined;
        // Simultaneous affected-player choices are made in APNAP order.
        events.sort_by_key(|event| match event.target {
            Target::Player(p) => p != self.state.active,
            Target::Card(id) => self.state.objects[id as usize].controller != self.state.active,
            _ => unreachable!(),
        });
        state.work.push_back(Work::Damage(DamageBatch::ordered(
            events,
            remembering,
            cause_spell_colors,
        )));
    }
    fn counter_replacements(
        &self,
        p: &CounterPlacement,
        used: &[CounterReplacementId],
    ) -> Vec<CounterReplacement> {
        // Counter replacements for a face-up event see the prospective face,
        // including its copy and continuous effects, while the real object
        // remains face down until the event is ready to commit.
        if self
            .state
            .manifest
            .as_ref()
            .and_then(|state| state.face_up_completion.map(|turn| turn.object))
            == Some(p.object)
            && self.is_face_down(p.object)
        {
            let mut prospective = self.clone();
            prospective.materialize_face_up(p.object);
            return counter_replacements(&prospective, p, used, None);
        }
        let entering_provider = p.entry_index.and_then(|index| {
            let movement = self.state.entry_batch.as_ref()?.moves.get(index)?;
            if movement.face_down.is_some()
                || !movement.before.card.replacement_effects().any(|spec| {
                    matches!(*spec, ReplacementSpec::SelfCounters { kind, .. } if p.amount.get(kind) > 0)
                })
            {
                return None;
            }
            let mut preview = movement.replacement_preview();
            preview.counters = p.amount.clone();
            let entrant = self.ghost_entry_preview(&preview)?;
            entrant.printed_abilities_available().then_some(entrant.card)
        });
        let Some((own, other)) = self.tribute_placements(p) else {
            return counter_replacements(self, p, used, entering_provider);
        };
        // One entering creature, one event, one set of used replacement IDs.
        // An effect qualified by the placing player may see just one portion.
        let mut choices = counter_replacements(self, &own, used, entering_provider);
        let mut seen = linear::IdSet::default();
        for choice in &choices {
            seen.insert(choice.key());
        }
        for choice in counter_replacements(self, &other, used, entering_provider) {
            if !seen.contains(choice.key()) {
                choices.push(choice);
            }
        }
        choices
    }

    fn tribute_placements(
        &self,
        p: &CounterPlacement,
    ) -> Option<(CounterPlacement, CounterPlacement)> {
        let index = p.entry_index?;
        let movement = self.state.entry_batch.as_ref()?.moves.get(index)?;
        let tribute::Outcome::Paid(n) = movement.tribute? else {
            return None;
        };
        if n == 0 {
            return None;
        }
        let mut own = p.clone();
        own.amount
            .remove(CounterKind::PlusOne, n)
            .or_rollback("tribute share");
        let other = CounterPlacement {
            placed_by: p.controller.other(),
            amount: Counters::of(CounterKind::PlusOne, n),
            phyrexian_life: 0,
            ..p.clone()
        };
        Some((own, other))
    }

    fn replace_placement(&mut self, p: &mut CounterPlacement, choice: CounterReplacement) {
        let Some((mut own, mut other)) = self.tribute_placements(p) else {
            choice.apply(p);
            return;
        };
        let spec = choice.spec();
        match spec {
            // Apply unqualified replacements once to the combined event.
            // Multiplication scales each share. The additional counter
            // belongs to the sole placer when only one contributed.
            ReplacementSpec::Counters { factor, .. }
            | ReplacementSpec::SelfCounters { factor, .. }
                if !matches!(choice, CounterReplacement::Resolved(_)) =>
            {
                choice.apply(p);
                let affects_plus_one = match spec {
                    ReplacementSpec::Counters { kind, .. } => {
                        kind.is_none_or(|k| k == CounterKind::PlusOne)
                    }
                    ReplacementSpec::SelfCounters { kind, .. } => kind == CounterKind::PlusOne,
                    _ => false,
                };
                if affects_plus_one {
                    other.amount.plus_one = if own.amount.plus_one == 0 {
                        p.amount.plus_one
                    } else {
                        other
                            .amount
                            .plus_one
                            .checked_mul(u64::from(factor))
                            .capacity("tribute quantity exhausted")
                    };
                }
            }
            _ => {
                // Both halves of a payer-specific effect such as Vorinclex
                // are distinct printed replacement abilities.
                if counter_replacements(self, &other, &[], None)
                    .iter()
                    .any(|c| c.id() == choice.id())
                {
                    choice.apply(&mut other);
                } else {
                    choice.apply(&mut own);
                }
                p.amount = own.amount;
                p.amount.add(CounterKind::PlusOne, other.amount.plus_one);
                p.effect = true;
            }
        }
        let index = p.entry_index.or_rollback("tribute entry");
        self.state
            .entry_batch
            .as_mut()
            .or_rollback("entry batch")
            .moves[index]
            .tribute = Some(tribute::Outcome::Paid(other.amount.plus_one));
    }

    fn commit_counter_placements(
        &mut self,
        mut placements: Vec<CounterPlacement>,
        player_counters: [[player_counter_events::PlayerCounterReceipt; 5]; 2],
        player_placed_by: Option<Player>,
        proliferated: Option<Player>,
        completion: Option<Box<CounterCompletion>>,
        mode: ResumeMode,
    ) {
        for placement in &mut placements {
            remove_prohibited_counters(self, placement);
        }
        match mode {
            ResumeMode::ActivationCosts => self.record_cast_mana_counter_cost(&placements),
            ResumeMode::ManaEffects => self.record_cast_mana_counter_effect(&placements),
            _ => {}
        }
        let completed = completion.as_ref().is_some_and(|c| {
            let (object, kind) = match c.as_ref() {
                CounterCompletion::Reflexive(context) => {
                    (context.item.source.map(|s| s.object), context.kind)
                }
                CounterCompletion::Keyword { object, .. } => (Some(*object), CounterKind::PlusOne),
                _ => return false,
            };
            placements.iter().any(|p| {
                p.entry_index.is_none()
                    && Some(p.object) == object
                    && p.amount.get(kind) > 0
                    && self.on_battlefield(p.object.card)
                    && self.object_ref(p.object.card) == p.object
            })
        });
        let move_from = if let Some(CounterCompletion::MoveFromSource { source, requested }) =
            completion.as_deref()
            && let Some(placement) = placements.first_mut()
        {
            // CR 122.5. Pay each movable original quantity once, even when a
            // replacement changes the number put on the recipient.
            if self.on_battlefield(source.card)
                && self.object_ref(source.card) == *source
                && self.on_battlefield(placement.object.card)
                && self.object_ref(placement.object.card) == placement.object
            {
                let mut payment = Counters::default();
                for kind in CounterKind::ALL {
                    let amount = requested.get(kind);
                    if amount == 0 || placement.amount.get(kind) == 0 {
                        continue;
                    }
                    if self.counter_count(source.card, kind) >= amount {
                        payment.add(kind, amount);
                    } else {
                        placement.amount.set(kind, 0);
                    }
                }
                Some((source.card, payment))
            } else {
                placement.amount = Counters::default();
                None
            }
        } else {
            None
        };
        let move_cohort = if let Some(CounterCompletion::MovePlusOneFromCohort { donors }) =
            completion.as_deref()
            && let Some(placement) = placements.first_mut()
            && placement.amount.plus_one != 0
        {
            let cohort_live = self.on_battlefield(placement.object.card)
                && self.object_ref(placement.object.card) == placement.object
                && donors.iter().all(|&(donor, amount)| {
                    self.on_battlefield(donor.card)
                        && self.object_ref(donor.card) == donor
                        && self.state.objects[donor.card as usize].controller == placement.placed_by
                        && self.counter_count(donor.card, CounterKind::PlusOne) >= amount
                });
            if !cohort_live {
                placement.amount.plus_one = 0;
            }
            cohort_live.then_some(donors)
        } else {
            None
        };
        let mut lore = Vec::new();
        // As-turned-face-up counters and the status change are one event.
        // Keep the object face down throughout replacement choices, then expose
        // the face immediately before the final counters are committed.
        if let Some(object) = self
            .state
            .manifest
            .as_ref()
            .and_then(|state| state.face_up_completion.map(|turn| turn.object))
            && placements
                .iter()
                .any(|placement| placement.object == object && placement.entry_index.is_none())
            && self.is_face_down(object)
        {
            self.materialize_face_up(object);
        }
        // Commit the complete world before any placement observer sees it.
        let mut player_placements = [0u128; 2];
        let mut player_event_counts = [[0; 5]; 2];
        for player in [Player::P0, Player::P1] {
            for kind in crate::cards::PlayerCounterKind::ALL {
                let receipt = player_counters[player.index()][kind.index()];
                if receipt.amount > 0
                    && !self.player_counters_prohibited_by_continuous_effect(player, kind)
                {
                    self.state.players[player.index()].add_player_counter(kind, receipt.amount);
                    player_placements[player.index()] += u128::from(receipt.amount);
                    player_event_counts[player.index()][kind.index()] = receipt.events;
                }
            }
        }
        for p in &placements {
            if let Some(index) = p.entry_index {
                let movement = &mut self
                    .state
                    .entry_batch
                    .as_mut()
                    .or_rollback("owned entry counter batch")
                    .moves[index];
                movement.counters = p.amount.clone();
            } else if self.on_battlefield(p.object.card)
                && self.object_ref(p.object.card) == p.object
            {
                let before = self.state.objects[p.object.card as usize].counters.lore;
                for kind in CounterKind::ALL {
                    self.add_counter(p.object.card, kind, p.amount.get(kind));
                }
                if p.amount.lore > 0 {
                    lore.push((p.object, before));
                }
            }
        }
        if let Some((source, payment)) = move_from {
            self.pay_counters(source, &payment);
        }
        if let Some(donors) = move_cohort {
            for &(donor, amount) in donors.iter() {
                self.pay_counters(donor.card, &Counters::of(CounterKind::PlusOne, amount));
            }
        }
        if let Some(CounterCompletion::ColorRecipients { packet }) = completion.as_deref() {
            let recipients = placements
                .iter()
                .filter(|p| {
                    p.entry_index.is_none()
                        && p.amount.get(CounterKind::PlusOne) > 0
                        && self.on_battlefield(p.object.card)
                        && self.object_ref(p.object.card) == p.object
                })
                .map(|p| p.object)
                .collect::<Vec<_>>();
            self.record_color_counter_recipients(*packet, &recipients);
        }
        self.controlled_creature_counter_events(
            placements
                .iter()
                .filter(|p| p.entry_index.is_none())
                .map(|p| (p.object, &p.amount, p.placed_by)),
            false,
        );
        for p in &placements {
            if p.entry_index.is_none() {
                for kind in CounterKind::ALL {
                    self.self_counters_added(p.object, kind, p.amount.get(kind), p.placed_by);
                }
            }
        }
        let mut player_placements_iter = [self.state.active, self.state.active.other()]
            .into_iter()
            .filter_map(|player| {
                let amount = player_placements[player.index()];
                (amount != 0).then_some(CounterPlacementView {
                    recipient: CounterRecipient::Player(player),
                    placed_by: player_placed_by.unwrap_or(player),
                    amount,
                })
            });
        let player_placements = [player_placements_iter.next(), player_placements_iter.next()];
        self.counter_batch_added(
            placements
                .iter()
                .filter(|p| p.entry_index.is_none())
                .map(|p| (p.object, &p.amount, p.placed_by)),
            player_placements,
        );
        self.player_counter_receipt_triggers(player_event_counts);
        for (object, before) in lore {
            self.lore_counters_added(object, before);
        }
        if let Some(player) = proliferated {
            self.proliferated_event(player);
        }
        if let Some(CounterCompletion::Monstrosity { object, amount }) = completion.as_deref() {
            self.become_monstrous(*object, *amount);
        }
        if let Some(CounterCompletion::NextEndStep(context)) = completion.as_deref() {
            let objects: Vec<_> = placements
                .iter()
                .filter(|p| {
                    p.entry_index.is_none()
                        && p.amount.get(context.kind) > 0
                        && self.on_battlefield(p.object.card)
                        && self.object_ref(p.object.card) == p.object
                })
                .map(|p| p.object)
                .collect();
            if !objects.is_empty() {
                self.schedule_delayed_step(
                    &context.item,
                    TriggerStep::End,
                    CastRelation::Any,
                    context.ability,
                    objects,
                    None,
                );
            }
        }
        if completed {
            match *completion.or_rollback("completion") {
                CounterCompletion::Reflexive(context) => {
                    self.queue_reflexive(&context.item, context.ability, None)
                }
                CounterCompletion::Keyword { object, event } => {
                    let source = self.object_view(object.card);
                    for (index, ability) in source.trigger_templates() {
                        if ability.condition.event() == event {
                            self.queue_trigger(&source, index);
                        }
                    }
                }
                _ => unreachable!(),
            }
        }
    }
    pub(super) fn place_color_counter_batch(
        &mut self,
        player: Player,
        packet: u64,
        changes: Vec<(ObjectRef, Counters)>,
    ) {
        let placements = changes
            .into_iter()
            .filter_map(|(object, amount)| {
                if !self.on_battlefield(object.card) || self.object_ref(object.card) != object {
                    return None;
                }
                let o = &self.state.objects[object.card as usize];
                Some(CounterPlacement {
                    placed_by: player,
                    object,
                    amount,
                    card: o.card,
                    owner: o.owner,
                    controller: o.controller,
                    protector: self.battle_protector(object),
                    subtypes: self.granted_subtypes(object.card),
                    kind: self.current_kinds(object.card),
                    power: self.stats(object.card).power,
                    effect: true,
                    entry_index: None,
                    phyrexian_life: 0,
                    private: false,
                })
            })
            .collect();
        self.stage_counter_placements_inner(
            placements,
            [[0; 5]; 2],
            None,
            true,
            None,
            ResumeMode::Program,
            Some(Box::new(CounterCompletion::ColorRecipients { packet })),
            Vec::new(),
        );
    }
    pub(super) fn stage_counter_placements(
        &mut self,
        placements: Vec<CounterPlacement>,
        mode: ResumeMode,
    ) {
        self.stage_counter_placements_inner(
            placements,
            [[0; 5]; 2],
            None,
            true,
            None,
            mode,
            None,
            Vec::new(),
        );
    }
    #[allow(
        clippy::too_many_arguments,
        reason = "Counter batches retain distinct event and continuation context"
    )]
    fn stage_counter_placements_inner(
        &mut self,
        mut placements: Vec<CounterPlacement>,
        mut player_counters: [[u64; 5]; 2],
        player_placed_by: Option<Player>,
        player_effect: bool,
        proliferated: Option<Player>,
        mode: ResumeMode,
        completion: Option<Box<CounterCompletion>>,
        self_effects: Vec<SelfPlayerCounterReplacement>,
    ) {
        for placement in &mut placements {
            remove_prohibited_counters(self, placement);
        }
        for player in [Player::P0, Player::P1] {
            for kind in crate::cards::PlayerCounterKind::ALL {
                let amount = &mut player_counters[player.index()][kind.index()];
                if *amount > 0
                    && (self.turn_poison_prohibition_applies(player, kind)
                        || (self.player_counters_prohibited_by_continuous_effect(player, kind)
                            && !self_effects
                                .iter()
                                .any(|effect| effect.player == player && effect.kind == kind)))
                {
                    *amount = 0;
                }
            }
        }
        // Entry, face-up and monstrosity continuations still commit even if
        // no counters can be placed. Ordinary zero placements have no continuation.
        let turning_face_up = self
            .state
            .manifest
            .as_ref()
            .and_then(|state| state.face_up_completion.map(|turn| turn.object));
        placements.retain(|p| {
            p.entry_index.is_some()
                || p.amount.has_any()
                || turning_face_up == Some(p.object)
                || matches!(
                    completion.as_deref(),
                    Some(CounterCompletion::Monstrosity { .. })
                )
        });
        if placements.is_empty() && player_counters == [[0; 5]; 2] && proliferated.is_none() {
            if mode == ResumeMode::ActivationCosts {
                self.record_cast_mana_counter_cost(&[]);
            }
            return;
        }
        linear::order(&mut placements, |p| {
            (u128::from(p.controller != self.state.active) << 64) | u128::from(p.object.card)
        });
        if self.state.replacements.is_none()
            && self_effects.is_empty()
            && placements
                .iter()
                .all(|p| self.counter_replacements(p, &[]).is_empty())
            && [Player::P0, Player::P1].into_iter().all(|player| {
                crate::cards::PlayerCounterKind::ALL
                    .into_iter()
                    .all(|kind| {
                        player_counters[player.index()][kind.index()] == 0
                            || self
                                .player_counter_replacements_for(
                                    player,
                                    kind,
                                    player_placed_by.unwrap_or(player),
                                    player_effect,
                                    false,
                                    &[],
                                )
                                .is_empty()
                    })
            })
        {
            self.commit_counter_placements(
                placements,
                player_counters.map(|player| {
                    player.map(|amount| player_counter_events::PlayerCounterReceipt {
                        amount,
                        events: usize::from(amount != 0),
                    })
                }),
                player_placed_by,
                proliferated,
                completion,
                mode,
            );
            self.finish_face_up_counter_replacement();
            return;
        }
        let active = self.state.active;
        let state = self.state.replacements.get_or_insert_with(|| {
            Box::new(ReplacementState {
                work: VecDeque::new(),
                active: None,
                attachment: None,
                resume: None,
                mode,
            })
        });
        assert_eq!(
            state.mode, mode,
            "one owned replacement continuation at a time"
        );
        let mut player_events = player_counter_events::PlayerCounterEvents::default();
        let origin = self_effects
            .first()
            .map_or(0, |effect| effect.origin_stack_id);
        for player in [active, active.other()] {
            for kind in crate::cards::PlayerCounterKind::ALL {
                let amount = player_counters[player.index()][kind.index()];
                if amount != 0 {
                    player_events.push(player, kind, amount, origin);
                }
            }
        }
        state.work.push_back(Work::Counters(CounterBatch {
            player_events,
            self_effects: self_effects.into(),
            player_placed_by,
            player_effect: [player_effect; 2],
            next_player: 0,
            proliferated,
            completion,
            placements: placements.into(),
            next: 0,
            used: Default::default(),
        }));
    }
    pub(super) fn monstrosity(&mut self, item: &SpellView, amount: u32) {
        let Some(source) = item.source else {
            return;
        };
        let object = source.object;
        if !self.on_battlefield(object.card)
            || self.object_ref(object.card) != object
            || self.state.objects[object.card as usize]
                .incarnation_history
                .monstrous()
        {
            return;
        }
        if amount == 0 {
            self.become_monstrous(object, amount);
            return;
        }
        self.place_source_counters_with_completion(
            item,
            CounterKind::PlusOne,
            u64::from(amount),
            CounterCompletion::Monstrosity { object, amount },
        );
    }

    fn become_monstrous(&mut self, object: ObjectRef, amount: u32) {
        if !self.on_battlefield(object.card) || self.object_ref(object.card) != object {
            return;
        }
        self.state.objects[object.card as usize]
            .incarnation_history
            .mark_monstrous();
        let source = self.object_view(object.card);
        for (index, ability) in source.trigger_templates() {
            if ability.condition.event() == TriggerCondition::SelfBecomesMonstrous
                && self.queue_trigger(&source, index)
            {
                // Use the number announced, not the amount actually placed.
                self.state.pending_trigger_mut().x = Some(amount);
            }
        }
    }

    pub(super) fn place_keyword_counter(&mut self, item: &SpellView, event: TriggerCondition) {
        if let Some(source) = item.source {
            self.place_source_counters_with_completion(
                item,
                CounterKind::PlusOne,
                1,
                CounterCompletion::Keyword {
                    object: source.object,
                    event,
                },
            );
        }
    }

    pub(super) fn put_source_counter_reflexive(
        &mut self,
        item: &SpellView,
        kind: CounterKind,
        amount: u64,
        ability: u16,
    ) {
        let completion = CounterCompletion::Reflexive(CounterTriggerCompletion {
            item: item.clone(),
            kind,
            ability,
        });
        self.place_source_counters_with_completion(item, kind, amount, completion);
    }

    fn place_source_counters_with_completion(
        &mut self,
        item: &SpellView,
        kind: CounterKind,
        amount: u64,
        completion: CounterCompletion,
    ) {
        let Some(source) = item.source else {
            return;
        };
        if amount == 0
            || !self.on_battlefield(source.id)
            || self.object_ref(source.id) != source.object
        {
            return;
        }
        let o = &self.state.objects[source.id as usize];
        let placement = CounterPlacement {
            placed_by: item.controller,
            object: source.object,
            card: o.card,
            owner: o.owner,
            controller: o.controller,
            protector: self.battle_protector(source.object),
            subtypes: self.granted_subtypes(source.id),
            kind: self.current_kinds(source.id),
            power: self.stats(source.id).power,
            amount: Counters::of(kind, amount),
            effect: true,
            entry_index: None,
            phyrexian_life: 0,
            private: false,
        };
        self.stage_counter_placements_inner(
            vec![placement],
            [[0; 5]; 2],
            None,
            true,
            None,
            ResumeMode::Program,
            Some(Box::new(completion)),
            Vec::new(),
        );
    }
    pub(super) fn apply_frozen_mana_counter_placements(
        &mut self,
        object: ObjectRef,
        player: Player,
        placements: &[CounterPlacement],
    ) -> bool {
        // Replacement effects can set `effect` even on a cost event.
        if placements.len() > 1
            || !self.on_battlefield(object.card)
            || self.object_ref(object.card) != object
            || placements
                .iter()
                .any(|p| p.object != object || p.entry_index.is_some() || p.placed_by != player)
            || placements.iter().any(|p| {
                CounterKind::ALL.into_iter().any(|kind| {
                    self.counter_count(object.card, kind)
                        .checked_add(p.amount.get(kind))
                        .is_none()
                })
            })
        {
            return false;
        }
        // The receipt owns the original observer packets. Apply the physical
        // event without redispatching observers in the reconstructed world.
        for placement in placements {
            for kind in CounterKind::ALL {
                let amount = placement.amount.get(kind);
                if amount > 0 {
                    self.add_counter(object.card, kind, amount);
                    self.record_counter_kind_placement(object, kind);
                }
            }
            if placement.amount.has_any() {
                self.record_committed_counter_placement(
                    object,
                    player,
                    placement.amount.plus_one,
                    placement.amount.lore > 0,
                );
            }
        }
        true
    }
    pub(super) fn activation_cost_counters(
        &mut self,
        object: ObjectRef,
        kind: CounterKind,
        amount: u64,
        player: Player,
    ) {
        if let Some(receipt) = self.take_frozen_mana_counter_cost() {
            if let Some(placements) = receipt
                && !self.apply_frozen_mana_counter_placements(object, player, &placements)
            {
                self.fail_frozen_mana_replay();
            }
            return;
        }
        let o = &self.state.objects[object.card as usize];
        let placement = CounterPlacement {
            placed_by: player,
            object,
            card: o.card,
            owner: o.owner,
            controller: o.controller,
            protector: self.battle_protector(object),
            subtypes: self.granted_subtypes(object.card),
            kind: self.current_kinds(object.card),
            power: self.stats(object.card).power,
            amount: Counters::of(kind, amount),
            effect: false,
            entry_index: None,
            phyrexian_life: 0,
            private: false,
        };
        self.stage_counter_placements(vec![placement], ResumeMode::ActivationCosts);
    }
    /// Toxic applies once per source and recipient in one combat damage step.
    /// Combine those quantities into one poison counter event per recipient
    /// before applying the player's counter replacements.
    fn toxic_combat_counters(
        &self,
        events: &[DamageEvent],
    ) -> player_counter_events::PlayerCounterEvents {
        let mut seen = std::collections::BTreeSet::new();
        let mut totals = [0u64; 2];
        for event in events {
            let Target::Player(player) = event.target else {
                continue;
            };
            if event.combat
                && event.amount > 0
                && event.source.facts.toxic != 0
                && seen.insert((player, event.source.reference))
            {
                // In ordinary combat only the attacking player assigns combat damage to a player.
                assert_eq!(event.source.controller, self.state.active);
                totals[player.index()] = totals[player.index()]
                    .checked_add(event.source.facts.toxic)
                    .capacity("toxic combat counter total exhausted");
            }
        }
        let mut counters = player_counter_events::PlayerCounterEvents::default();
        for player in [self.state.active, self.state.active.other()] {
            let amount = totals[player.index()];
            if amount != 0 {
                counters.push(player, PlayerCounterKind::Poison, amount, 0);
            }
        }
        counters
    }
    fn wither_damage_counters(&self, events: &[DamageEvent]) -> Vec<CounterPlacement> {
        events
            .iter()
            .filter_map(|event| {
                if event.amount <= 0 || !event.source.keywords.contains(Keywords::WITHER) {
                    return None;
                }
                let Target::Card(id) = event.target else {
                    return None;
                };
                if !self.on_battlefield(id) || !self.is_creature(id) {
                    return None;
                }
                self.damage_minus_one_counter_placement(event, id)
            })
            .collect()
    }

    fn damage_minus_one_counter_placement(
        &self,
        event: &DamageEvent,
        recipient: CardId,
    ) -> Option<CounterPlacement> {
        let object = self.object_ref(recipient);
        let target = &self.state.objects[recipient as usize];
        let mut placement = CounterPlacement {
            placed_by: event.source.controller,
            object,
            card: target.card,
            owner: target.owner,
            controller: target.controller,
            protector: self.battle_protector(object),
            subtypes: self.granted_subtypes(recipient),
            kind: self.current_kinds(recipient),
            power: self.stats(recipient).power,
            amount: Counters::of(
                CounterKind::MinusOne,
                u64::try_from(event.amount).capacity("damage counter quantity exhausted"),
            ),
            // Combat damage is a turn-based action. Noncombat damage and a
            // replacement that substitutes counters are effects (CR 614.16).
            effect: !event.combat,
            entry_index: None,
            phyrexian_life: 0,
            private: false,
        };
        remove_prohibited_counters(self, &mut placement);
        placement.amount.has_any().then_some(placement)
    }

    /// The instructed player places the counters. Cost and effect placements
    /// share replacements while retaining their independent cause.
    pub(super) fn blight_counters(
        &mut self,
        choices: Vec<(Player, ObjectRef)>,
        amount: u32,
        effect: bool,
        mode: ResumeMode,
    ) {
        let placements = choices
            .into_iter()
            .filter_map(|(player, object)| {
                if !self.on_battlefield(object.card) || self.object_ref(object.card) != object {
                    return None;
                }
                let mut placements = self.create_counter_placements(
                    vec![(
                        object,
                        Counters::of(CounterKind::MinusOne, u64::from(amount)),
                    )],
                    Some(player),
                );
                let mut placement = placements.pop()?;
                placement.effect = effect;
                Some(placement)
            })
            .collect();
        self.stage_counter_placements(placements, mode);
    }
    pub(super) fn blight_cost_counters(&mut self, object: ObjectRef, amount: u16, player: Player) {
        let o = &self.state.objects[object.card as usize];
        let placement = CounterPlacement {
            placed_by: player,
            object,
            card: o.card,
            owner: o.owner,
            controller: o.controller,
            protector: self.battle_protector(object),
            subtypes: self.granted_subtypes(object.card),
            kind: self.current_kinds(object.card),
            power: self.stats(object.card).power,
            amount: Counters::of(CounterKind::MinusOne, u64::from(amount)),
            effect: false,
            entry_index: None,
            phyrexian_life: 0,
            private: false,
        };
        self.stage_counter_placements(vec![placement], ResumeMode::CastCosts);
        if self.state.replacements.is_none() {
            self.finish_announcement();
        }
    }
    pub(super) fn move_permanent_counters(
        &mut self,
        source: ObjectRef,
        recipient: ObjectRef,
        player: Player,
        requested: Counters,
    ) {
        let placements =
            self.create_counter_placements(vec![(recipient, requested.clone())], Some(player));
        self.stage_counter_placements_inner(
            placements,
            [[0; 5]; 2],
            None,
            true,
            None,
            ResumeMode::Program,
            Some(Box::new(CounterCompletion::MoveFromSource {
                source,
                requested,
            })),
            Vec::new(),
        );
    }
    pub(super) fn move_plus_one_counters_from_cohort(
        &mut self,
        recipient: ObjectRef,
        player: Player,
        donors: SharedVec<(ObjectRef, u64)>,
    ) {
        let amount = donors
            .iter()
            .try_fold(0u64, |total, &(_, amount)| total.checked_add(amount))
            .capacity("distributed counter movement total exhausted");
        let placements = self.create_counter_placements(
            vec![(recipient, Counters::of(CounterKind::PlusOne, amount))],
            Some(player),
        );
        self.stage_counter_placements_inner(
            placements,
            [[0; 5]; 2],
            None,
            true,
            None,
            ResumeMode::Program,
            Some(Box::new(CounterCompletion::MovePlusOneFromCohort {
                donors,
            })),
            Vec::new(),
        );
    }

    pub(super) fn resolution_counter_subject(
        &self,
        item: &SpellView,
        subject: Subject,
    ) -> Option<ObjectRef> {
        let ids = self.permanent_subjects(item, subject);
        let [id] = ids.as_slice() else {
            return None;
        };
        self.on_battlefield(*id).then(|| self.object_ref(*id))
    }
    pub(super) fn pay_resolution_counter_placement(
        &mut self,
        object: ObjectRef,
        player: Player,
        kind: CounterKind,
        amount: u64,
    ) {
        let mut placements = self
            .create_counter_placements(vec![(object, Counters::of(kind, amount))], Some(player));
        for placement in &mut placements {
            placement.effect = false;
        }
        self.stage_counter_placements(placements, ResumeMode::Program);
    }
    pub(super) fn apply_distributed_counters(
        &mut self,
        mut selected: [Vec<ObjectRef>; 2],
        kind: CounterKind,
    ) {
        let mut placements = Vec::new();
        // The chooser places the counters. In particular, a targeted player
        // can be different from the controller of the resolving ability.
        for player in [self.state.active, self.state.active.other()] {
            let objects = &mut selected[player.index()];
            objects.sort_unstable();
            let changes = objects
                .chunk_by(|left, right| left == right)
                .map(|group| (group[0], Counters::of(kind, group.len() as u64)))
                .collect();
            placements.extend(self.create_counter_placements(changes, Some(player)));
        }
        self.stage_counter_placements(placements, ResumeMode::Program);
    }

    pub(super) fn place_entry_replacement_counter(
        &mut self,
        recipient: ObjectRef,
        counter: CounterKind,
        player: Player,
    ) {
        let placements = self
            .create_counter_placements(vec![(recipient, Counters::of(counter, 1))], Some(player));
        self.stage_counter_placements(placements, ResumeMode::Entry);
    }

    pub(super) fn effect_counters(
        &mut self,
        changes: Vec<(ObjectRef, Counters)>,
        mode: ResumeMode,
    ) {
        self.effect_counters_by(changes, None, [[0; 5]; 2], true, None, mode);
    }
    pub(super) fn effect_counters_with_delayed_step(
        &mut self,
        item: &SpellView,
        changes: Vec<(ObjectRef, Counters)>,
        kind: CounterKind,
        ability: u16,
    ) {
        let placements = self.create_counter_placements(changes, Some(item.controller));
        self.stage_counter_placements_inner(
            placements,
            [[0; 5]; 2],
            None,
            true,
            None,
            ResumeMode::Program,
            Some(Box::new(CounterCompletion::NextEndStep(
                CounterTriggerCompletion {
                    item: item.clone(),
                    kind,
                    ability,
                },
            ))),
            Vec::new(),
        );
    }
    fn effect_counters_by(
        &mut self,
        changes: Vec<(ObjectRef, Counters)>,
        placed_by: Option<Player>,
        player_counters: [[u64; 5]; 2],
        player_effect: bool,
        proliferated: Option<Player>,
        mode: ResumeMode,
    ) {
        let placements = self.create_counter_placements(changes, placed_by);
        self.stage_counter_placements_inner(
            placements,
            player_counters,
            placed_by.or_else(|| self.state.resolving.as_ref().map(|r| r.item.controller)),
            player_effect,
            proliferated,
            mode,
            None,
            Vec::new(),
        );
    }
    fn create_counter_placements(
        &self,
        changes: Vec<(ObjectRef, Counters)>,
        placed_by: Option<Player>,
    ) -> Vec<CounterPlacement> {
        changes
            .into_iter()
            .filter_map(|(object, amount)| {
                if !self.on_battlefield(object.card) || self.object_ref(object.card) != object {
                    return None;
                }
                let o = &self.state.objects[object.card as usize];
                Some(CounterPlacement {
                    placed_by: placed_by.unwrap_or_else(|| {
                        self.state
                            .resolving
                            .as_ref()
                            .map_or(o.controller, |r| r.item.controller)
                    }),
                    object,
                    card: o.card,
                    owner: o.owner,
                    controller: o.controller,
                    protector: self.battle_protector(object),
                    subtypes: self.granted_subtypes(object.card),
                    kind: self.current_kinds(object.card),
                    power: self.stats(object.card).power,
                    amount,
                    effect: true,
                    entry_index: None,
                    phyrexian_life: 0,
                    private: false,
                })
            })
            .collect()
    }
    #[cfg(feature = "test-support")]
    pub(super) fn effect_mixed_counters_with_self(
        &mut self,
        changes: Vec<(ObjectRef, Counters)>,
        counters: [[u64; 5]; 2],
        placed_by: Player,
        origin_stack_id: u64,
        effects: Vec<SelfPlayerCounterReplacement>,
        mode: ResumeMode,
    ) {
        assert!(
            self.state
                .resolving
                .as_ref()
                .is_some_and(|r| r.item.id == origin_stack_id)
        );
        assert!(effects.iter().all(|e| e.origin_stack_id == origin_stack_id));
        assert!(
            effects.iter().enumerate().all(|(i, e)| effects[..i]
                .iter()
                .all(|prior| prior.effect != e.effect
                    || prior.player != e.player
                    || prior.kind != e.kind))
        );
        let placements = self.create_counter_placements(changes, Some(placed_by));
        self.stage_counter_placements_inner(
            placements,
            counters,
            Some(placed_by),
            true,
            None,
            mode,
            None,
            effects,
        );
    }
    /// Stage a mixed event from an existing poison-only caller.
    pub(super) fn effect_counters_with_poison(
        &mut self,
        changes: Vec<(ObjectRef, Counters)>,
        player_poison: [u64; 2],
        placed_by: Player,
        mode: ResumeMode,
    ) {
        let mut amounts = [[0; 5]; 2];
        for player in [Player::P0, Player::P1] {
            amounts[player.index()][0] = player_poison[player.index()];
        }
        self.effect_counters_by(changes, Some(placed_by), amounts, true, None, mode);
    }
    pub(super) fn effect_counters_with_players(
        &mut self,
        changes: Vec<(ObjectRef, Counters)>,
        counters: [[u64; 5]; 2],
        placed_by: Player,
        mode: ResumeMode,
    ) {
        self.effect_counters_by(changes, Some(placed_by), counters, true, None, mode);
    }
    #[cfg(feature = "test-support")]
    pub(super) fn effect_player_counters_with_self(
        &mut self,
        player: Player,
        kind: crate::cards::PlayerCounterKind,
        amount: u64,
        origin_stack_id: u64,
        effects: Vec<SelfPlayerCounterReplacement>,
        mode: ResumeMode,
    ) {
        assert!(
            self.state
                .resolving
                .as_ref()
                .is_some_and(|r| r.item.id == origin_stack_id)
        );
        assert!(
            effects.iter().all(|e| e.origin_stack_id == origin_stack_id
                && e.player == player
                && e.kind == kind)
        );
        assert!(
            effects.iter().enumerate().all(|(i, e)| effects[..i]
                .iter()
                .all(|prior| prior.effect != e.effect
                    || prior.player != e.player
                    || prior.kind != e.kind))
        );
        let mut counters = [[0; 5]; 2];
        counters[player.index()][kind.index()] = amount;
        self.stage_counter_placements_inner(
            Vec::new(),
            counters,
            Some(player),
            true,
            None,
            mode,
            None,
            effects,
        );
    }
    pub(super) fn effect_mixed_player_counters_with_self(
        &mut self,
        counters: [[u64; 5]; 2],
        placed_by: Player,
        origin_stack_id: u64,
        effects: Vec<SelfPlayerCounterReplacement>,
        mode: ResumeMode,
    ) {
        assert!(
            self.state
                .resolving
                .as_ref()
                .is_some_and(|r| r.item.id == origin_stack_id)
        );
        assert!(effects.iter().all(|e| e.origin_stack_id == origin_stack_id));
        assert!(
            effects.iter().enumerate().all(|(i, e)| effects[..i]
                .iter()
                .all(|prior| prior.effect != e.effect
                    || prior.player != e.player
                    || prior.kind != e.kind))
        );
        self.stage_counter_placements_inner(
            Vec::new(),
            counters,
            Some(placed_by),
            true,
            None,
            mode,
            None,
            effects,
        );
    }
    // CR 118.11: replacement-modified actions still pay the cost.
    // CR 614.16's effects-only exception does not extend to player counters.
    pub(super) fn pay_poison_counter_cost(&mut self, player: Player, amount: u16) {
        let mut counters = [[0; 5]; 2];
        counters[player.index()][0] = u64::from(amount);
        self.effect_counters_by(
            Vec::new(),
            Some(player),
            counters,
            false,
            None,
            ResumeMode::Program,
        );
    }
    pub(super) fn proliferate_counters(
        &mut self,
        changes: Vec<(ObjectRef, Counters)>,
        counters: [[u64; 5]; 2],
        player: Player,
    ) {
        // Construct permanent placements using the ordinary path, then attach the
        // event before replacement choices start, including for an empty event.
        self.effect_counters_by(
            changes,
            Some(player),
            counters,
            true,
            Some(player),
            ResumeMode::Program,
        );
    }
    pub(super) fn effect_counter(
        &mut self,
        id: CardId,
        kind: CounterKind,
        amount: u64,
        mode: ResumeMode,
    ) {
        if amount == 0 {
            return;
        }
        let placed_by = self
            .state
            .resolving
            .as_ref()
            .map_or(self.state.objects[id as usize].controller, |r| {
                r.item.controller
            });
        self.effect_counter_by(id, kind, amount, placed_by, mode);
    }
    pub(super) fn effect_counter_by(
        &mut self,
        id: CardId,
        kind: CounterKind,
        amount: u64,
        placed_by: Player,
        mode: ResumeMode,
    ) {
        if amount == 0 || counter_kind_prohibited(self, self.object_ref(id), kind) {
            return;
        }
        if mode != ResumeMode::ManaEffects
            && self.state.replacements.is_none()
            && !self.state.static_sources.iter().any(|&id| {
                self.state.objects[id as usize]
                    .card
                    .replacement_effects()
                    .any(|spec| spec.replaces_permanent_counters())
            })
        {
            let before = self.state.objects[id as usize].counters.lore;
            self.add_counter(id, kind, amount);
            let object = self.object_ref(id);
            self.controlled_creature_counter_events(
                std::iter::once((object, &Counters::of(kind, amount), placed_by)),
                false,
            );
            self.self_counters_added(object, kind, amount, placed_by);
            self.counter_batch_added(
                std::iter::once((object, &Counters::of(kind, amount), placed_by)),
                [None; 2],
            );
            if kind == CounterKind::Lore {
                self.lore_counters_added(self.object_ref(id), before);
            }
            return;
        }
        let mut counters = Counters::default();
        counters.add(kind, amount);
        self.effect_counters_by(
            vec![(self.object_ref(id), counters)],
            Some(placed_by),
            [[0; 5]; 2],
            true,
            None,
            mode,
        );
    }
    pub(super) fn defer_empty_explore(&mut self, explorer: ExplorerView, counter_added: bool) {
        self.state
            .replacements
            .as_mut()
            .or_rollback("replacements")
            .work
            .push_back(Work::EmptyExplore {
                explorer,
                counter_added,
            });
    }
    fn visit_printed_token_sources(
        &self,
        player: Option<Player>,
        visit: &mut dyn FnMut(Player, ReplacementEffectView, Option<CopyRecipe>),
    ) {
        for &id in self.state.token_replacement_sources.as_slice() {
            let o = &self.state.objects[id as usize];
            if o.zone != Zone::Battlefield || player.is_some_and(|player| o.controller != player) {
                continue;
            }
            let source = self.object_ref(id);
            for (i, &spec) in o.card.replacement_effects().enumerate() {
                if !spec.is_token_replacement()
                    || !self.continuous_fragment_available(id, |fragment| matches!(fragment,
                        crate::cards::StaticAbilityFragment::Replacement(slot, _) if usize::from(*slot) == i))
                {
                    continue;
                }
                let ability = u16::try_from(i).capacity("immutable replacement index");
                let attached = if spec == ReplacementSpec::FirstTokensCopyAttached {
                    self.attached_copy_recipe(source)
                } else {
                    None
                };
                visit(
                    o.controller,
                    ReplacementEffectView {
                        source,
                        source_card: o.card,
                        ability,
                    },
                    attached,
                );
            }
        }
    }

    pub(super) fn freeze_token_sources(&self) -> FrozenTokenSources {
        let mut sources = legality_work::Rows::default();
        self.visit_printed_token_sources(None, &mut |player, effect, attached| {
            sources.push(FrozenTokenSource {
                player,
                effect,
                words: self.text_at(effect.source),
                attached: attached.map(Box::new),
            });
        });
        std::sync::Arc::new(TokenSources {
            printed: sources,
            entries: death_entries::Sources::freeze(self),
        })
    }

    fn token_replacements(&self, b: &TokenBatch) -> Vec<TokenReplacement> {
        let mut out = Vec::new();
        if b.groups.iter().all(|g| g.amount == 0) {
            return out;
        }
        let applied = applied(&b.used, |effect| match effect {
            TokenReplacement::Printed(row) => printed_key((row.source, row.ability)),
            TokenReplacement::Resolved(row) => resolved_key(row.id),
            TokenReplacement::Redirect(row) => resolved_key(row.id),
        });
        if let Some(roles) = &self.state.roles {
            out.extend(
                legality_work::rows(&roles.token_redirections)
                    .iter()
                    .copied()
                    .filter(|effect| effect.controller != b.player)
                    .map(TokenReplacement::Redirect)
                    .filter(|choice| !applied(*choice)),
            );
            // Control-changing replacements have priority over other replacements.
            if !out.is_empty() {
                return out;
            }
        }
        let mut check = |player, effect: ReplacementEffectView, attached: Option<CopyRecipe>| {
            if player != b.player {
                return;
            }
            let spec = effect.spec();
            let applicable = match spec {
                ReplacementSpec::DoubleTokens { effects_only } => !effects_only || b.effect,
                ReplacementSpec::MultiplyTokens { kinds, .. } => b.has_matching_group(kinds),
                ReplacementSpec::AddToken(_) => true,
                ReplacementSpec::AddCreatureToken(_) => b.has_matching_group(1),
                ReplacementSpec::AddTokenForSubtype { subtype, .. } => {
                    b.first_group_with_subtype(subtype).is_some()
                }
                ReplacementSpec::ReplaceTokens(_) => true,
                ReplacementSpec::ReplaceCreatureTokens(_) => b.has_matching_group(1),
                ReplacementSpec::MayReplaceTokensWithOneOf(choices) => !choices.is_empty(),
                ReplacementSpec::FirstTokensCopyAttached => {
                    b.first_this_turn.unwrap_or(
                        !self.state.players[b.player.index()].token_creation_attempted_this_turn,
                    ) && attached.is_some()
                }
                ReplacementSpec::AddArtifactToken(_)
                | ReplacementSpec::ReplaceArtifactTokens(_) => b.has_matching_group(16),
                _ => false,
            };
            let choice = TokenReplacement::Printed(effect);
            if applicable && !applied(choice) {
                out.push(choice);
            }
        };
        if let Some(sources) = &b.frozen {
            for row in sources.printed.iter() {
                check(row.player, row.effect, row.attached.as_deref().copied());
            }
        } else {
            self.visit_printed_token_sources(Some(b.player), &mut check);
        }
        if let Some(roles) = &self.state.roles {
            out.extend(
                roles
                    .token_doublers
                    .iter()
                    .copied()
                    .filter(|effect| effect.controller == b.player)
                    .map(TokenReplacement::Resolved)
                    .filter(|choice| !applied(*choice)),
            );
        }
        out
    }
    fn replacement_token_recipe(
        &self,
        batch: &TokenBatch,
        choice: ReplacementEffectView,
        token: Card,
    ) -> Option<CopyRecipe> {
        let words = match &batch.frozen {
            Some(sources) => {
                sources
                    .printed
                    .iter()
                    .find(|row| row.effect == choice)
                    .or_rollback("frozen token replacement")
                    .words
            }
            None => self.text_at(choice.source),
        };
        words.token_recipe(token)
    }

    fn modify_tokens(&self, choice: TokenReplacement, b: &mut TokenBatch) {
        b.used.push(choice);
        b.effect = true;
        let choice = match choice {
            TokenReplacement::Printed(choice) => choice,
            TokenReplacement::Resolved(_) => {
                b.multiply_groups(0, 2);
                return;
            }
            TokenReplacement::Redirect(effect) => {
                b.player = effect.controller;
                return;
            }
        };
        match choice.spec() {
            ReplacementSpec::FirstTokensCopyAttached => {
                let recipe = match &b.frozen {
                    Some(sources) => sources
                        .printed
                        .iter()
                        .find(|row| row.effect == choice)
                        .and_then(|row| row.attached.as_deref().copied()),
                    None => self.attached_copy_recipe(choice.source),
                }
                .or_rollback("applicable attached permanent");
                b.replace_embalmed_group();
                b.recipes = b
                    .groups
                    .iter_mut()
                    .map(|group| {
                        group.token = recipe.definition;
                        Some(recipe)
                    })
                    .collect();
            }
            ReplacementSpec::DoubleTokens { .. } => b.multiply_groups(0, 2),
            ReplacementSpec::MultiplyTokens { kinds, factor } => b.multiply_groups(kinds, factor),
            addition @ (ReplacementSpec::AddToken(token)
            | ReplacementSpec::AddArtifactToken(token)
            | ReplacementSpec::AddTokenForSubtype { token, .. }
            | ReplacementSpec::AddCreatureToken(token)) => {
                let replacement = self.replacement_token_recipe(b, choice, token);
                // The addition inherits the tapped instruction from its qualified creation.
                let tapped = if let ReplacementSpec::AddTokenForSubtype { subtype, .. } = addition {
                    b.first_group_with_subtype(subtype)
                        .or_rollback("applicable token subtype")
                        .tapped
                } else if matches!(addition, ReplacementSpec::AddCreatureToken(_)) {
                    b.groups
                        .iter()
                        .enumerate()
                        .find(|(index, group)| group.amount > 0 && b.group_matches_kinds(*index, 1))
                        .or_rollback("qualified token group")
                        .1
                        .tapped
                } else {
                    b.groups[0].tapped
                };
                if let Some(index) = b.groups.iter().enumerate().position(|(index, g)| {
                    g.token == token
                        && g.tapped == tapped
                        && b.recipes.get(index).copied().flatten() == replacement
                }) {
                    let g = &mut b.groups[index];
                    g.amount = g
                        .amount
                        .checked_add(1)
                        .capacity("replacement token quantity exhausted");
                } else {
                    b.prepare_token_recipes(replacement);
                    b.groups.push(TokenGroupView {
                        token,
                        amount: 1,
                        tapped,
                    });
                    if !b.recipes.is_empty() {
                        b.recipes.push(replacement);
                    }
                }
            }
            spec @ (ReplacementSpec::ReplaceArtifactTokens(token)
            | ReplacementSpec::ReplaceCreatureTokens(token)
            | ReplacementSpec::ReplaceTokens(token)) => {
                let kinds = match spec {
                    ReplacementSpec::ReplaceArtifactTokens(_) => 16,
                    ReplacementSpec::ReplaceCreatureTokens(_) => 1,
                    _ => 0,
                };
                let replacement = self.replacement_token_recipe(b, choice, token);
                b.replace_matching_token_recipes(kinds, token, replacement);
            }
            _ => unreachable!(),
        }
    }
    /// Resolve each affected owner's token replacements before committing all
    /// created objects in one entry batch. No newly created provider can modify
    /// another owner's part of this same event.
    pub(super) fn stage_simultaneous_copy_creation(
        &mut self,
        players: &[Player],
        recipe: CopyRecipe,
    ) {
        self.stage_simultaneous_token_creation(
            players,
            TokenGroupView {
                token: recipe.definition,
                amount: 1,
                tapped: false,
            },
            Some(recipe),
        );
    }

    fn death_token_groups(&self, tokens: &[DeathToken]) -> linear::IdMap<Option<TokenCreation>> {
        // Each permanent contributes at most one result, independent of how
        // many cards represented it. Use the same group order for payments.
        let mut groups = linear::IdMap::<Option<TokenCreation>>::default();
        for player in [self.state.active, self.state.active.other()] {
            for &creation in tokens {
                if creation.player != player {
                    continue;
                }
                // Two providers can describe different colors of the same factory.
                let token = creation.token;
                let colors = creation.words.colors(token.colors());
                let key = ((token.index() as u128) << 9)
                    | (u128::from(colors) << 1)
                    | player.index() as u128;
                let (_, group, _) = groups.entry(key).get_or_insert_with(|| {
                    (
                        player,
                        TokenGroupView {
                            token,
                            amount: 0,
                            tapped: false,
                        },
                        creation.words.token_recipe(token),
                    )
                });
                group.amount += 1;
            }
        }
        groups
    }

    /// A death replacement can introduce token ordering or entry choices
    /// during payment. Resume the owning cost only once the batch drains.
    pub(super) fn wait_for_cost_tokens(&mut self, mode: ResumeMode) -> bool {
        let Some(state) = self.state.replacements.as_mut() else {
            return false;
        };
        if state.mode != ResumeMode::Program
            || !matches!(
                state.work.back(),
                Some(
                    Work::Tokens(_) | Work::SimultaneousTokens { .. } | Work::LinkedExileReturns(_)
                )
            )
        {
            return false;
        }
        state.mode = mode;
        true
    }

    pub(super) fn create_death_replacement_tokens(
        &mut self,
        tokens: &[DeathToken],
        sources: FrozenTokenSources,
    ) {
        let groups = self.death_token_groups(tokens);
        if let [Some((player, group, None))] = groups.values()
            && sources.printed.is_empty()
            && sources.entries.is_empty()
            && self.state.token_replacement_sources.as_slice().is_empty()
        {
            self.create_tokens(*player, group.token, group.amount, false);
        } else {
            self.stage_token_groups_with_sources(
                groups.values().iter().flatten().copied(),
                Some(sources),
            );
        }
    }

    /// Follow one legal replacement order for a payment preview. The actual
    /// player still makes each choice during payment. Bound both replacement
    /// passes and expanded token counts before allocating any object slots.
    pub(super) fn project_death_replacement_tokens(
        &mut self,
        tokens: &[DeathToken],
        sources: &FrozenTokenSources,
        limit: usize,
    ) -> bool {
        let groups = self.death_token_groups(tokens);
        let mut passes = limit;
        let mut capacity = limit as u128;
        let mut moves = Vec::new();
        for &(player, group, recipe) in groups.values().iter().flatten() {
            let mut batch = TokenBatch::fixed(
                player,
                group.token,
                group.amount,
                group.tapped,
                TokenCompletion::None,
            );
            batch.frozen = Some(sources.clone());
            batch.recipes.push(recipe);
            loop {
                let choices = self.token_replacements(&batch);
                if !matches!(choices.first(), Some(TokenReplacement::Redirect(_))) {
                    self.begin_token_batch(&mut batch);
                }
                let Some(&choice) = choices.first() else {
                    break;
                };
                if passes == 0 {
                    return false;
                }
                passes -= 1;
                if matches!(choice, TokenReplacement::Printed(effect) if effect.spec().optional_token_replacement())
                {
                    batch.used.push(choice);
                } else {
                    self.modify_tokens(choice, &mut batch);
                }
                if batch.groups.iter().any(|g| g.amount > capacity) {
                    return false;
                }
            }
            for group in &batch.groups {
                let Some(left) = capacity.checked_sub(group.amount) else {
                    return false;
                };
                capacity = left;
            }
            moves.extend(self.allocate_copy_group_entries(
                batch.player,
                &batch.groups,
                &batch.recipes,
            ));
        }
        if !moves.is_empty() {
            self.track_nightmare_copy_entries(&moves);
            self.stage_simultaneous_entries(moves, Some(sources.clone()));
            // Pick a legal witness for effect order, Riot and attacking entries.
            // The live payment still offers all choices to the affected player.
            let mut waiting = self.advance_entries_with_resume(false);
            while waiting {
                if passes == 0 {
                    return false;
                }
                passes -= 1;
                match self.state.pending {
                    Pending::EntryRiot { .. } => self.choose_entry_riot(false),
                    Pending::EntryUnleash { .. } => self.choose_entry_unleash(false),
                    Pending::EntryTributeOrder { .. } => self.choose_entry_tribute_order(true),
                    Pending::EntryTribute { .. } => self.choose_entry_tribute(false),
                    Pending::EntryAttackingDefender { player } => {
                        self.choose_entry_attacking_defender(CombatDefender::Player(
                            player.other(),
                        ));
                    }
                    Pending::EntryReplacement { .. } => {
                        let choices = self.entry_tap_candidates();
                        let Some(first) = choices.first() else {
                            return false;
                        };
                        if !choices.iter().all(|effect| {
                            matches!(effect.kind, EntryTapKind::Tapped | EntryTapKind::Untapped)
                        }) {
                            return false;
                        }
                        self.choose_entry_tap_effect(first.source, first.intrinsic);
                    }
                    Pending::Replacement { .. } => {
                        let Some(mut state) = self.state.replacements.take() else {
                            return false;
                        };
                        let Some(Event::Counters(batch)) = state.active.as_mut() else {
                            return false;
                        };
                        if state.mode != ResumeMode::Entry {
                            return false;
                        }
                        let Some(placement) = batch.placements.get_mut(batch.next) else {
                            return false;
                        };
                        let Some(choice) = self
                            .counter_replacements(placement, &batch.used)
                            .into_iter()
                            .next()
                        else {
                            return false;
                        };
                        self.replace_placement(placement, choice);
                        batch.used.push(choice.id());
                        self.state.replacements = Some(state);
                        if self.advance_replacements(false) {
                            continue;
                        }
                    }
                    _ => return false,
                }
                waiting = self.advance_entries_with_resume(false);
            }
        }
        true
    }

    pub(super) fn stage_simultaneous_token_creation(
        &mut self,
        players: &[Player],
        group: TokenGroupView,
        recipe: Option<CopyRecipe>,
    ) {
        self.stage_simultaneous_token_groups(players.iter().map(|&player| (player, group)), recipe);
    }

    pub(super) fn stage_simultaneous_token_groups(
        &mut self,
        groups: impl IntoIterator<Item = (Player, TokenGroupView)>,
        recipe: Option<CopyRecipe>,
    ) {
        self.stage_token_groups_with_sources(
            groups
                .into_iter()
                .map(|(player, group)| (player, group, recipe)),
            None,
        );
    }

    fn stage_token_groups_with_sources(
        &mut self,
        groups: impl IntoIterator<Item = TokenCreation>,
        frozen: Option<FrozenTokenSources>,
    ) {
        let remaining: VecDeque<_> = groups
            .into_iter()
            .filter(|(_, group, _)| group.amount != 0)
            .map(|(player, group, recipe)| TokenBatch {
                first_this_turn: None,
                optional: None,
                offered: None,
                frozen: frozen.clone(),
                recipes: vec![recipe].into(),
                player,
                original_player: player,
                groups: vec![group].into(),
                effect: true,
                used: Default::default(),
                completion: TokenCompletion::CollectSimultaneous,
            })
            .collect();
        if remaining.is_empty() {
            return;
        }
        let state = self.state.replacements.get_or_insert_with(|| {
            Box::new(ReplacementState {
                work: VecDeque::new(),
                active: None,
                attachment: None,
                resume: None,
                mode: ResumeMode::Program,
            })
        });
        state.work.push_back(Work::SimultaneousTokens {
            ready: Default::default(),
            remaining,
        });
    }
    pub(super) fn stage_copy_creation(&mut self, player: Player, recipe: CopyRecipe, amount: u128) {
        self.stage_copy_creation_inner(player, recipe, amount, TokenCompletion::None);
    }
    pub(super) fn stage_attacking_token_recipe(&mut self, player: Player, recipe: CopyRecipe) {
        let completion = if self.attacking_return_combat(player) {
            TokenCompletion::Attacking
        } else {
            TokenCompletion::None
        };
        self.stage_copy_token_batch(TokenBatch::copy(player, recipe, 1, true, completion));
    }

    /// Ordinary tokens and copies share recipients and replacement timing.
    /// Freeze a copy once, before either player creates anything.
    pub(super) fn stage_program_tokens(
        &mut self,
        item: &SpellView,
        players: PlayerSet,
        group: TokenGroupView,
        recipe: Option<CopyRecipe>,
    ) {
        if group.amount == 0 {
            return;
        }
        // A printed token description changes in layer three. Copying a token
        // instead uses its copiable values without another substitution.
        let recipe = recipe.or_else(|| item.words().token_recipe(group.token));
        let mut recipients = self.program_players(players, item);
        let Some(first) = recipients.next() else {
            return;
        };
        if let Some(second) = recipients.next() {
            if recipe.is_none_or(CopyRecipe::can_create_token) {
                self.stage_simultaneous_token_creation(&[first, second], group, recipe);
            }
        } else if let Some(recipe) = recipe {
            self.stage_copy_token_batch(TokenBatch::copy(
                first,
                recipe,
                group.amount,
                group.tapped,
                TokenCompletion::None,
            ));
        } else {
            self.create_tokens(first, group.token, group.amount, group.tapped);
        }
    }

    pub(super) fn stage_temporary_copy_creation(&mut self, item: &SpellView, recipe: CopyRecipe) {
        self.stage_copy_creation_inner(
            item.controller,
            recipe,
            1,
            TokenCompletion::TemporaryCopy(Box::new(item.clone())),
        );
    }
    pub(super) fn stage_copy_creation_inner(
        &mut self,
        player: Player,
        recipe: CopyRecipe,
        amount: u128,
        completion: TokenCompletion,
    ) {
        if amount == 0 {
            return;
        }
        self.stage_copy_token_batch(TokenBatch::copy(player, recipe, amount, false, completion));
    }

    pub(super) fn stage_tapped_attacking_copy(
        &mut self,
        item: &SpellView,
        recipe: CopyRecipe,
        amount: u128,
        post_entry_counters_from_source: Option<CounterKind>,
        cleanup: temporary_tokens::TokenCleanup,
    ) {
        self.stage_copy_token_batch(TokenBatch::copy(
            item.controller,
            recipe,
            amount,
            true,
            TokenCompletion::TemporaryTokens(Box::new(temporary_tokens::TokenInstructions {
                item: item.clone(),
                keywords: Keywords::NONE,
                permanent_keywords: false,
                death_trigger: None,
                attack: temporary_tokens::TokenAttack::ChooseDefender,
                cleanup,
                post_entry_counters_from_source,
            })),
        ));
    }

    pub(super) fn stage_random_graveyard_copy(&mut self, player: Player) {
        let state = self.state.replacements.get_or_insert_with(|| {
            Box::new(ReplacementState {
                work: VecDeque::new(),
                active: None,
                attachment: None,
                resume: None,
                mode: ResumeMode::Program,
            })
        });
        state.work.push_back(Work::RandomGraveyardCopy { player });
    }
    /// A single creation event may contain many unrelated frozen copy recipes.
    pub(super) fn stage_linked_attacking_recipes(
        &mut self,
        item: &SpellView,
        recipes: Vec<CopyRecipe>,
    ) {
        if recipes.is_empty() {
            return;
        }
        self.stage_copy_recipes_with_completion(
            item.controller,
            recipes,
            1,
            true,
            TokenCompletion::TemporaryTokens(Box::new(temporary_tokens::TokenInstructions {
                item: item.clone(),
                keywords: Keywords::NONE,
                permanent_keywords: false,
                death_trigger: None,
                post_entry_counters_from_source: None,
                attack: temporary_tokens::TokenAttack::DefendingPlayer,
                cleanup: temporary_tokens::TokenCleanup::OwnEndStepSacrifice,
            })),
        );
    }
    pub(super) fn stage_copy_recipes_until_own_end_step(
        &mut self,
        item: &SpellView,
        recipes: Vec<CopyRecipe>,
    ) {
        if recipes.is_empty() {
            return;
        }
        self.stage_copy_recipes_with_completion(
            item.controller,
            recipes,
            1,
            false,
            TokenCompletion::TemporaryTokens(Box::new(temporary_tokens::TokenInstructions {
                item: item.clone(),
                keywords: Keywords::NONE,
                permanent_keywords: false,
                death_trigger: None,
                post_entry_counters_from_source: None,
                attack: temporary_tokens::TokenAttack::None,
                cleanup: temporary_tokens::TokenCleanup::OwnEndStepSacrifice,
            })),
        );
    }
    pub(super) fn stage_copy_recipes(
        &mut self,
        player: Player,
        recipes: Vec<CopyRecipe>,
        amount: u128,
        tapped: bool,
    ) {
        self.stage_copy_recipes_with_completion(
            player,
            recipes,
            amount,
            tapped,
            TokenCompletion::None,
        );
    }
    pub(super) fn stage_copy_recipes_with_completion(
        &mut self,
        player: Player,
        recipes: Vec<CopyRecipe>,
        amount: u128,
        tapped: bool,
        completion: TokenCompletion,
    ) {
        if recipes.is_empty() || amount == 0 {
            return;
        }
        let groups = recipes
            .iter()
            .map(|recipe| TokenGroupView {
                token: recipe.definition,
                amount,
                tapped,
            })
            .collect();
        self.stage_copy_token_batch(TokenBatch {
            first_this_turn: None,
            optional: None,
            offered: None,
            frozen: None,
            recipes: recipes.into_iter().map(Some).collect(),
            player,
            original_player: player,
            groups,
            effect: true,
            used: Default::default(),
            completion,
        });
    }
    fn stage_copy_token_batch(&mut self, mut batch: TokenBatch) {
        assert_eq!(batch.groups.len(), batch.recipes.len());
        // Rejected copies do not cause a token-creation event. Remove them
        // before replacement applicability while retaining parallel alignment.
        {
            let mut recipes = batch.recipes.iter();
            batch.groups.retain(|_| {
                recipes
                    .next()
                    .or_rollback("stage copy token batch")
                    .is_none_or(CopyRecipe::can_create_token)
            });
        }
        batch
            .recipes
            .retain(|recipe| recipe.is_none_or(CopyRecipe::can_create_token));
        if batch.groups.is_empty() {
            return;
        }
        if matches!(
            batch.completion,
            TokenCompletion::None | TokenCompletion::TemporaryCopy(_) | TokenCompletion::Embalm
        ) && self.state.replacements.is_none()
            && self.token_replacements(&batch).is_empty()
        {
            self.begin_token_batch(&mut batch);
            if matches!(batch.completion, TokenCompletion::Embalm) {
                self.create_replacement_token_entries(&batch);
                return;
            }
            let temporary = match &batch.completion {
                TokenCompletion::TemporaryCopy(item) => Some(item.as_ref()),
                _ => None,
            };
            self.create_copy_groups_inner(batch.player, &batch.groups, &batch.recipes, temporary);
            return;
        }
        let state = self.state.replacements.get_or_insert_with(|| {
            Box::new(ReplacementState {
                work: VecDeque::new(),
                active: None,
                attachment: None,
                resume: None,
                mode: ResumeMode::Program,
            })
        });
        state.work.push_back(Work::Tokens(batch));
    }
    pub(super) fn stage_role_creation(
        &mut self,
        player: Player,
        token: Card,
        recipients: Vec<ObjectRef>,
    ) {
        if recipients.is_empty() {
            return;
        }
        let groups = recipients
            .iter()
            .map(|_| TokenGroupView {
                token,
                amount: 1,
                tapped: false,
            })
            .collect();
        let state = self.state.replacements.get_or_insert_with(|| {
            Box::new(ReplacementState {
                work: VecDeque::new(),
                active: None,
                attachment: None,
                resume: None,
                mode: ResumeMode::Program,
            })
        });
        state.work.push_back(Work::Tokens(TokenBatch {
            first_this_turn: None,
            optional: None,
            offered: None,
            frozen: None,
            recipes: Default::default(),
            player,
            original_player: player,
            groups,
            effect: true,
            used: Default::default(),
            completion: TokenCompletion::RoleAttachMany(recipients.into()),
        }));
    }

    pub(super) fn stage_fixed_token_batch(&mut self, player: Player, groups: &[TokenGroupView]) {
        let words = self
            .state
            .resolving
            .as_ref()
            .map_or_else(TextChanges::default, |r| r.item.words());
        let groups: Vec<_> = groups
            .iter()
            .copied()
            .filter(|group| group.amount > 0)
            .collect();
        let mut recipes = legality_work::table(None, groups.len());
        if !words.is_empty() {
            for (recipe, group) in recipes.iter_mut().zip(&groups) {
                *recipe = words.token_recipe(group.token);
            }
        }
        self.stage_copy_token_batch(TokenBatch {
            first_this_turn: None,
            optional: None,
            offered: None,
            frozen: None,
            recipes: recipes.into(),
            player,
            original_player: player,
            groups: groups.into(),
            effect: true,
            used: Default::default(),
            completion: TokenCompletion::None,
        });
    }

    /// Explicit token descriptions on abilities use the source's words.
    /// Implicit tokens from keyword actions keep their defined characteristics.
    pub(super) fn stage_described_tokens(
        &mut self,
        player: Player,
        words: TextChanges,
        token: Card,
        amount: u128,
        tapped: bool,
        completion: TokenCompletion,
    ) {
        if amount == 0 {
            return;
        }
        if let Some(recipe) = words.token_recipe(token) {
            self.stage_copy_token_batch(TokenBatch::copy(
                player, recipe, amount, tapped, completion,
            ));
        } else {
            self.stage_token_creation(player, token, amount, tapped, completion);
        }
    }

    pub(super) fn stage_token_creation(
        &mut self,
        player: Player,
        token: Card,
        amount: u128,
        tapped: bool,
        completion: TokenCompletion,
    ) {
        if amount == 0 {
            return;
        }
        let entry_required = self.fixed_token_entries_required(&[TokenGroupView {
            token,
            amount,
            tapped,
        }]);
        if !entry_required
            && self.state.replacements.is_none()
            && matches!(completion, TokenCompletion::None)
            && !self.state.roles.as_ref().is_some_and(|roles| {
                roles
                    .token_doublers
                    .iter()
                    .any(|effect| effect.controller == player)
                    || roles
                        .token_redirections
                        .iter()
                        .any(|effect| effect.controller != player)
            })
            && !self
                .state
                .token_replacement_sources
                .as_slice()
                .iter()
                .any(|&id| {
                    let o = &self.state.objects[id as usize];
                    o.zone == Zone::Battlefield
                        && o.controller == player
                        && o.card.replacement_effects().any(|s| {
                            matches!(
                                s,
                                ReplacementSpec::FirstTokensCopyAttached
                                    | ReplacementSpec::DoubleTokens { .. }
                                    | ReplacementSpec::AddToken(_)
                                    | ReplacementSpec::AddArtifactToken(_)
                                    | ReplacementSpec::ReplaceTokens(_)
                                    | ReplacementSpec::MayReplaceTokensWithOneOf(_)
                            ) || matches!(s, ReplacementSpec::MultiplyTokens { kinds, .. }
                                if *kinds == 0 || token.kind_mask() & *kinds != 0)
                                || matches!(s, ReplacementSpec::ReplaceArtifactTokens(_))
                                    && token.is_artifact()
                                || matches!(
                                    s,
                                    ReplacementSpec::AddCreatureToken(_)
                                        | ReplacementSpec::ReplaceCreatureTokens(_)
                                ) && token.is_creature()
                                || matches!(s, ReplacementSpec::AddTokenForSubtype { subtype, .. }
                                    if token.has_subtype(subtype))
                        })
                })
        {
            self.begin_token_event(player, amount);
            self.create_token_batch_capture(player, token, amount, tapped, None, false);
            return;
        }

        let batch = TokenBatch::fixed(player, token, amount, tapped, completion);
        if !entry_required
            && self.state.replacements.is_none()
            && matches!(batch.completion, TokenCompletion::None)
            && self.token_replacements(&batch).is_empty()
        {
            self.begin_token_event(player, amount);
            self.create_token_batch_capture(player, token, amount, tapped, None, false);
            return;
        }
        let state = self.state.replacements.get_or_insert_with(|| {
            Box::new(ReplacementState {
                work: VecDeque::new(),
                active: None,
                attachment: None,
                resume: None,
                mode: ResumeMode::Program,
            })
        });
        state.work.push_back(Work::Tokens(batch));
    }
    pub(super) fn destroy_and_create(
        &mut self,
        targets: Vec<BoundTarget>,
        token: Card,
        amount: u16,
    ) {
        let state = self.state.replacements.get_or_insert_with(|| {
            Box::new(ReplacementState {
                work: VecDeque::new(),
                active: None,
                attachment: None,
                resume: None,
                mode: ResumeMode::Program,
            })
        });
        state.work.push_back(Work::DestroyAndCreate {
            targets: targets.into(),
            token,
            amount,
        });
    }
    /// Evaluate consecutive hits in the same immutable provider world until
    /// a choice or a game mutation requires ending that borrow. Some effects
    /// update only the batch and can share this evaluation pass.
    fn advance_damage_hits(
        &self,
        batch: &mut DamageBatch,
        providers: Option<&DamageProviderIndex>,
    ) -> DamageStep {
        while batch.next < batch.events.len() {
            let event = batch.events[batch.next];
            if batch.order == DamageOrder::Choosing || self.needs_damage_order(batch) {
                batch.order = DamageOrder::Choosing;
                return DamageStep::Choose(self.damage_recipient_controller(&event));
            }
            let choices = self.damage_replacements(&event, &batch.used, Some(batch), providers);
            let preventions = self.batch_damage_preventions(batch);
            match (choices.as_slice(), preventions.as_slice()) {
                ([], []) => {
                    batch.finish_hit(self);
                    batch.used.clear();
                    batch
                        .used_preventions
                        .retain(|(_, kind)| *kind == DamagePreventionKind::ShieldCounter);
                    let history = batch.take_history(batch.next);
                    batch.resume_hit(history);
                    batch.order = DamageOrder::Undecided;
                }
                ([choice @ DamageReplacement::Printed(effect)], []) => {
                    match effect.spec() {
                        ReplacementSpec::DoubleDamage
                        | ReplacementSpec::DoubleDamageToController
                        | ReplacementSpec::DoubleDamageToSelf => {
                            Self::double_damage(&mut batch.events[batch.next]);
                        }
                        ReplacementSpec::PreventDamageToControlledAttackers
                        | ReplacementSpec::PreventDamageToControlledCreatureTokens => {
                            batch.events[batch.next].amount = 0;
                        }
                        ReplacementSpec::PreventSelfDamageAndRemoveOneCounter(kind) => {
                            self.prevent_damage_removing_one_counter(*effect, kind, batch);
                        }
                        ReplacementSpec::CapDamageToControllerOrPlaneswalker(maximum) => {
                            batch.events[batch.next].amount = i128::from(maximum);
                        }
                        ReplacementSpec::PreventEquippedDamageByControlledCreatureCount => {
                            // Continue within the same ability-evaluation scope so all hits
                            // against this board reuse its per-controller creature counts.
                            batch.events[batch.next].amount = (event.amount
                                - self.equipment_creature_count(effect.source))
                            .max(0);
                        }
                        _ => return DamageStep::Replace(*choice),
                    }
                    self.finish_damage_replacement(*choice, batch, event);
                }
                ([choice], []) => return DamageStep::Replace(*choice),
                ([], [choice]) => return DamageStep::Prevent(*choice),
                _ => return DamageStep::Choose(self.damage_recipient_controller(&event)),
            }
        }
        DamageStep::Done
    }

    pub(super) fn advance_replacements(&mut self, resume_program: bool) -> bool {
        let Some(mut state) = self.state.replacements.take() else {
            return false;
        };
        if state.resume.is_none() {
            state.resume = Some(self.state.pending.clone());
        }
        let mut damage_providers = std::cell::OnceCell::new();
        loop {
            if self.state.mobilize.is_some() || state.attachment.is_some() {
                self.state.replacements = Some(state);
                return true;
            }
            if state.active.is_none() {
                match state.work.pop_front() {
                    Some(Work::LinkedExileReturns(links)) => {
                        self.return_linked_exiles(&links);
                        if let Some(entry) = self.state.entry_batch.as_mut() {
                            assert!(entry.replacement_resume.is_none());
                            entry.replacement_resume = Some(state);
                            return self.advance_entries_with_resume(resume_program);
                        }
                        continue;
                    }
                    Some(Work::SimultaneousTokens {
                        mut ready,
                        mut remaining,
                    }) => {
                        if let Some(batch) = remaining.pop_front() {
                            state
                                .work
                                .push_front(Work::SimultaneousTokens { ready, remaining });
                            state.active = Some(Event::Tokens(batch));
                        } else {
                            let mut moves = Vec::new();
                            let frozen = ready.first().and_then(|batch| batch.frozen.clone());
                            for batch in ready.drain(..) {
                                moves.extend(self.allocate_copy_group_entries(
                                    batch.player,
                                    &batch.groups,
                                    &batch.recipes,
                                ));
                            }
                            if !moves.is_empty() {
                                self.track_nightmare_copy_entries(&moves);
                                self.stage_simultaneous_entries(moves, frozen);
                                if let Some(entry) = self.state.entry_batch.as_mut() {
                                    assert!(entry.replacement_resume.is_none());
                                    entry.replacement_resume = Some(state);
                                    return self.advance_entries_with_resume(resume_program);
                                }
                                // A choice-free batch can commit synchronously;
                                // the local replacement queue still owns resume.
                            }
                            continue;
                        }
                    }
                    Some(Work::CreatedTokens {
                        player,
                        created,
                        completion,
                    }) => {
                        self.complete_created_tokens(
                            &mut state,
                            player,
                            *completion,
                            created.into(),
                        );
                        continue;
                    }
                    Some(Work::CopiedSagaLore {
                        player,
                        created,
                        next,
                        maximum,
                    }) => {
                        if maximum != 0
                            && let Some(offset) = created[next..].iter().position(|&object| {
                                self.on_battlefield(object.card)
                                    && self.object_ref(object.card) == object
                                    && self.has_subtype(object.card, "Saga")
                            })
                        {
                            state.work.push_front(Work::CopiedSagaLore {
                                player,
                                created,
                                next: next + offset,
                                maximum,
                            });
                            self.state.pending = Pending::CopiedSagaLore { player };
                            self.state.replacements = Some(state);
                            return true;
                        }
                        let item = self.state.active_resolution().item.clone();
                        self.register_delayed_token_cleanup(
                            &item,
                            created.into(),
                            temporary_tokens::TokenCleanup::OwnEndStepSacrifice,
                        );
                        continue;
                    }
                    Some(Work::CreatedGraveyardCounters {
                        player,
                        created,
                        group,
                    }) => {
                        let cards = self
                            .state
                            .objects
                            .iter()
                            .filter(|object| {
                                object.zone == Zone::Graveyard
                                    && object.owner == player
                                    && !object.is_token()
                                    && !object.is_spell_copy()
                            })
                            .count();
                        let amount = u64::try_from(cards / usize::from(group.get()))
                            .capacity("graveyard counter quantity exhausted");
                        let counters = Counters::of(CounterKind::PlusOne, amount);
                        let placements =
                            self.created_token_counter_placements(player, &created, &counters);
                        if !placements.is_empty() {
                            state.work.push_front(Work::Counters(CounterBatch {
                                player_events: player_counter_events::PlayerCounterEvents::default(
                                ),
                                self_effects: Default::default(),
                                player_placed_by: None,
                                player_effect: [true; 2],
                                next_player: 0,
                                proliferated: None,
                                completion: None,
                                placements: placements.into(),
                                next: 0,
                                used: Default::default(),
                            }));
                        }
                        continue;
                    }
                    Some(Work::AmassSubtype {
                        source,
                        recipient,
                        subtype,
                    }) => {
                        self.grant_amass_subtype(source, recipient, subtype);
                        continue;
                    }
                    Some(Work::Proliferate(batch)) => {
                        state.active = Some(Event::Proliferate(batch))
                    }
                    Some(Work::Damage(mut batch)) => {
                        batch.index_redirection_recipients(self);
                        state.active = Some(Event::Damage(batch));
                    }
                    Some(Work::DamageCounters(rows)) => {
                        let mut placements: Vec<_> = rows
                            .into_iter()
                            .flat_map(|receipt| {
                                let (object, player, kind, amount) = match receipt {
                                    DamageCounterReceipt::DamageAmount(object, player, amount) => {
                                        (object, player, CounterKind::PlusOne, amount)
                                    }
                                    DamageCounterReceipt::OncePerSource(receipt) => {
                                        (receipt.recipient, receipt.placed_by, receipt.kind, 1)
                                    }
                                };
                                self.create_counter_placements(
                                    vec![(object, Counters::of(kind, amount))],
                                    Some(player),
                                )
                            })
                            .filter_map(|mut placement| {
                                remove_prohibited_counters(self, &mut placement);
                                placement.amount.has_any().then_some(placement)
                            })
                            .collect();
                        if placements.is_empty() {
                            continue;
                        }
                        placements
                            .sort_by_key(|p| (p.controller != self.state.active, p.object.card));
                        state.active = Some(Event::Counters(CounterBatch {
                            player_events: Default::default(),
                            self_effects: Default::default(),
                            player_placed_by: None,
                            player_effect: [false; 2],
                            next_player: 0,
                            proliferated: None,
                            completion: None,
                            placements: placements.into(),
                            next: 0,
                            used: Default::default(),
                        }));
                    }
                    Some(Work::DamageMills(rows)) => {
                        for (opponent, amount) in rows {
                            self.record_mana_damage_step(cast_rollback_mana::ManaDamageStep::Mill(
                                opponent, amount,
                            ));
                            self.mill_after_damage(opponent, amount);
                        }
                        continue;
                    }
                    Some(Work::DamageResults {
                        events,
                        remembering,
                        results,
                        prevention_triggers,
                    }) => {
                        self.commit_unprevented_damage_batch(&events, remembering, &results);
                        self.commit_damage_prevention_results(prevention_triggers);
                        continue;
                    }
                    Some(Work::Counters(batch)) => state.active = Some(Event::Counters(batch)),
                    Some(Work::Tokens(batch)) => state.active = Some(Event::Tokens(batch)),
                    Some(Work::RandomGraveyardCopy { player }) => {
                        let Some(card) = self.exile_random_graveyard_permanent(player) else {
                            continue;
                        };
                        if card.is_land() {
                            state.work.push_front(Work::RandomGraveyardCopy { player });
                        }
                        let recipe = CopyRecipe::new(card);
                        if !recipe.can_create_token() {
                            continue;
                        }
                        state.active = Some(Event::Tokens(TokenBatch::copy(
                            player,
                            recipe,
                            1,
                            true,
                            TokenCompletion::None,
                        )));
                    }
                    Some(Work::EmptyExplore {
                        explorer,
                        counter_added,
                    }) => {
                        self.explore_completed(explorer, None, None, None, counter_added);
                        continue;
                    }
                    Some(Work::DestroyAndCreate {
                        mut targets,
                        token,
                        amount,
                    }) => {
                        if !targets.is_empty() {
                            let bound = targets.remove(0);
                            state.work.push_front(Work::DestroyAndCreate {
                                targets,
                                token,
                                amount,
                            });
                            if self.same_target_object(bound)
                                && let Target::Card(id) = bound.target
                            {
                                let player = self.state.objects[id as usize].controller;
                                self.destroy_targets_outcome(&[bound]);
                                state.work.push_front(Work::Tokens(TokenBatch {
                                    first_this_turn: None,
                                    optional: None,
                                    offered: None,
                                    frozen: None,
                                    recipes: Default::default(),
                                    player,
                                    original_player: player,
                                    groups: vec![TokenGroupView {
                                        token,
                                        amount: u128::from(amount),
                                        tapped: false,
                                    }]
                                    .into(),
                                    effect: true,
                                    used: Default::default(),
                                    completion: TokenCompletion::None,
                                }));
                                // This destruction may itself have staged token creation.
                                // Finish that replacement before the spell's own tokens.
                                if let Some(mut nested) = self.state.replacements.take() {
                                    debug_assert!(
                                        nested.resume.is_none() && nested.active.is_none()
                                    );
                                    while let Some(work) = nested.work.pop_back() {
                                        state.work.push_front(work);
                                    }
                                }
                                // Leaving may immediately return an exiled permanent.
                                // Finish its entry (including private/replacement choices)
                                // before the next token event of the resolving effect.
                                if let Some(batch) = self.state.entry_batch.as_mut() {
                                    assert!(batch.replacement_resume.is_none());
                                    batch.replacement_resume = Some(state);
                                    return self.advance_entries_with_resume(resume_program);
                                }
                            }
                        }
                        continue;
                    }
                    None => {}
                }
            }
            let Some(active) = state.active.as_mut() else {
                self.state.pending = state.resume.take().or_rollback("resume");
                self.finish_face_up_counter_replacement();
                if state.mode == ResumeMode::ActivationCosts
                    && self.state.activation_payment.is_some()
                    && self.resume_activation_payment()
                {
                    return self.advance_replacements(resume_program);
                }
                if state.mode == ResumeMode::CastCosts && self.state.announcing.is_some() {
                    self.finish_announcement();
                }
                if resume_program
                    && state.mode == ResumeMode::Program
                    && self.state.resolving.is_some()
                {
                    self.run_program();
                }
                return self.state.replacements.is_some();
            };
            match active {
                Event::Proliferate(batch) => {
                    let choices = self.proliferate_replacements(batch);
                    match choices.as_slice() {
                        [] => {
                            let Some(Event::Proliferate(done)) = state.active.take() else {
                                unreachable!()
                            };
                            self.state
                                .active_resolution_mut()
                                .proliferate
                                .as_mut()
                                .or_rollback("proliferate")
                                .ready = done.amount != 0;
                        }
                        [only] => {
                            if let Some(siblings) =
                                modify_proliferate(only.spec(), batch, only.source, only.ability)
                            {
                                self.state
                                    .active_resolution_mut()
                                    .proliferate
                                    .as_mut()
                                    .or_rollback("proliferate")
                                    .pending
                                    .push_front(siblings);
                            }
                        }
                        _ => {
                            self.state.pending = Pending::Replacement {
                                player: batch.player,
                            };
                            self.state.replacements = Some(state);
                            return true;
                        }
                    }
                }
                Event::Damage(batch) => {
                    if let Some(recipient) = batch.optional_damage_recipient {
                        // CR 615.5. The prevention has already happened. This
                        // fresh event uses the same object without targeting again.
                        let eligible = crate::cards::CREATURE_KIND
                            | crate::cards::PLANESWALKER_KIND
                            | crate::cards::BATTLE_KIND;
                        if !self.on_battlefield(recipient.card)
                            || self.object_ref(recipient.card) != recipient
                            || self.current_kinds(recipient.card) & eligible == 0
                        {
                            state.active = None;
                            continue;
                        }
                        self.state.pending = Pending::Replacement {
                            player: batch.events[0].source.controller,
                        };
                        self.state.replacements = Some(state);
                        return true;
                    }
                    if batch.next == batch.events.len() {
                        damage_providers.take();
                        let Some(Event::Damage(batch)) = state.active.take() else {
                            unreachable!()
                        };
                        for reference in batch.heals {
                            if self.on_battlefield(reference.card)
                                && self.object_ref(reference.card) == reference
                            {
                                // Healing removes marked damage, not damage history or deathtouch facts.
                                let removed = self.state.objects[reference.card as usize].damage;
                                if removed > 0 {
                                    self.record_mana_damage_step(
                                        cast_rollback_mana::ManaDamageStep::Heal {
                                            recipient: reference,
                                            removed,
                                        },
                                    );
                                }
                                self.state.objects[reference.card as usize].damage = 0;
                            }
                        }
                        let events: Vec<_> = batch.events.into();
                        let events = self
                            .sample_damage_prevention(&events, true)
                            .unwrap_or(events);
                        if !batch.damage_mills.is_empty() {
                            state.work.push_front(Work::DamageMills(batch.damage_mills));
                        }
                        if !batch.damage_counters.is_empty() {
                            state
                                .work
                                .push_front(Work::DamageCounters(batch.damage_counters));
                        }
                        for (id, event) in batch.whole_event_shields.into_iter().flatten() {
                            let follow_up =
                                self.consume_prevention_with_receipt(id, &event, event.amount);
                            debug_assert!(
                                follow_up.is_none(),
                                "whole-event shields have no follow-up"
                            );
                        }
                        // One fresh event per shield, including opposing shields
                        // preventing each other's new damage.
                        if let Some(receipts) = batch.prevented_for_damage {
                            for (id, amount) in receipts.into_iter().rev() {
                                if let Some(hit) = self.prevention_damage_follow_up(id, amount) {
                                    state.work.push_front(Work::Damage(hit));
                                }
                            }
                        }
                        if let Some(receipts) = batch.prevented_for_tokens {
                            for (id, amount) in receipts.into_iter().rev() {
                                let (player, token) = self.consume_combat_prevention(id);
                                state.work.push_front(Work::Tokens(TokenBatch::fixed(
                                    player,
                                    token,
                                    amount,
                                    false,
                                    TokenCompletion::None,
                                )));
                            }
                        }
                        // Apply CR 615.5 immediately after the original damage,
                        // before priority. The new hit has its own prevention
                        // and replacement choices and uses the original spell.
                        if let Some(hits) = batch.reflected_damage {
                            for (hit, cause_spell_colors) in hits.into_iter().rev() {
                                state.work.push_front(Work::Damage(DamageBatch::ordered(
                                    vec![hit],
                                    None,
                                    cause_spell_colors,
                                )));
                            }
                        }
                        let results =
                            self.prepare_damage_results(&events, batch.cause_spell_colors);
                        let mut placements = self.wither_damage_counters(&events);
                        placements.extend(batch.replacement_counter_placements);
                        let player_events = self.toxic_combat_counters(&events);
                        if placements.is_empty() && player_events.events().is_empty() {
                            self.commit_unprevented_damage_batch(
                                &events,
                                batch.remembering,
                                &results,
                            );
                            self.commit_damage_prevention_results(batch.prevention_triggers);
                        } else {
                            state.work.push_front(Work::DamageResults {
                                events: events.into(),
                                remembering: batch.remembering,
                                results,
                                prevention_triggers: batch.prevention_triggers,
                            });
                            state.work.push_front(Work::Counters(CounterBatch {
                                player_events,
                                self_effects: Default::default(),
                                player_placed_by: Some(self.state.active),
                                player_effect: [false; 2],
                                next_player: 0,
                                proliferated: None,
                                completion: None,
                                placements: placements.into(),
                                next: 0,
                                used: Default::default(),
                            }));
                        }
                        continue;
                    }
                    let step = if batch.events.len() > 1 {
                        ability_evaluation::during_visit(self, || {
                            let index =
                                damage_providers.get_or_init(|| DamageProviderIndex::new(self));
                            self.advance_damage_hits(batch, Some(index))
                        })
                    } else {
                        self.advance_damage_hits(batch, None)
                    };
                    match step {
                        DamageStep::Done => continue,
                        DamageStep::Choose(player) => {
                            self.state.pending = Pending::Replacement { player };
                            self.state.replacements = Some(state);
                            return true;
                        }
                        DamageStep::Replace(only) => self.apply_damage_replacement(only, batch),
                        DamageStep::Prevent(only) => self.apply_damage_prevention(only, batch),
                    }
                }
                Event::Counters(batch) => {
                    if let Some((player, kind)) = current_player_counter(batch, self.state.active) {
                        let event = &batch.player_events.events()[batch.next_player];
                        if !event.applied_poison_limit
                            && self.turn_poison_prohibition_applies(player, kind)
                        {
                            batch.player_events.event_mut(batch.next_player).amount = 0;
                            batch.next_player += 1;
                            batch.used.clear();
                            continue;
                        }
                        let own = batch.remaining_self_effects(player, kind);
                        match own.as_slice() {
                            [only] => {
                                apply_own_player_counter_replacement(
                                    batch,
                                    *only,
                                    self.state.active,
                                );
                                continue;
                            }
                            [] => (),
                            _ => {
                                self.state.pending = Pending::Replacement { player };
                                self.state.replacements = Some(state);
                                return true;
                            }
                        }
                        if self.player_counters_prohibited_by_continuous_effect(player, kind) {
                            batch.player_events.event_mut(batch.next_player).amount = 0;
                            batch.next_player += 1;
                            batch.used.clear();
                            continue;
                        }
                        // Prohibited kinds cannot be made payable by a replacement
                        // of the player's remaining simultaneous event (CR 614.17).
                        let end = batch.next_player + batch.current_player_events().len();
                        for index in batch.next_player + 1..end {
                            let event = &batch.player_events.events()[index];
                            if event.amount != 0
                                && ((!event.applied_poison_limit
                                    && self.turn_poison_prohibition_applies(player, event.kind))
                                    || self.player_counters_prohibited_by_continuous_effect(
                                        player, event.kind,
                                    ))
                            {
                                batch.player_events.event_mut(index).amount = 0;
                            }
                        }
                        let choices = self.player_counter_replacements(batch);
                        match choices.as_slice() {
                            [] => {
                                batch.next_player += 1;
                                batch.used.clear();
                            }
                            [only] => self.apply_player_counter_replacement(batch, *only),
                            _ => {
                                self.state.pending = Pending::Replacement { player };
                                self.state.replacements = Some(state);
                                return true;
                            }
                        }
                        continue;
                    }
                    if batch.next == batch.placements.len() {
                        let Some(Event::Counters(batch)) = state.active.take() else {
                            unreachable!()
                        };
                        let receipts = batch.player_events.receipts();
                        self.commit_counter_placements(
                            batch.placements.into(),
                            receipts,
                            batch.player_placed_by,
                            batch.proliferated,
                            batch.completion,
                            state.mode,
                        );
                        continue;
                    }
                    let p = &mut batch.placements[batch.next];
                    if let Some(index) = p.entry_index
                        && let Some(mut movement) = self
                            .state
                            .entry_batch
                            .as_ref()
                            .and_then(|b| b.moves.get(index))
                            .cloned()
                        && (movement.requires_characteristic_preview(self)
                            || entry_kind_sensitive(self)
                            || (p.amount.minus_one > 0
                                && minus_counter_entry_kind_sensitive(self, movement.controller))
                            || entry_power_sensitive(
                                self,
                                movement.controller,
                                movement.before.card,
                            ))
                    {
                        movement.counters = p.amount.clone();
                        if let Some(view) =
                            self.ghost_entry_preview(&movement.replacement_preview())
                        {
                            p.subtypes = view.granted_subtypes;
                            p.kind = view.kinds;
                            p.power = view.power;
                            if let Some(frozen) = self
                                .state
                                .entry_batch
                                .as_ref()
                                .and_then(|b| b.frozen.as_ref())
                            {
                                frozen.entries.apply_types(
                                    p.controller,
                                    &mut p.kind,
                                    &mut p.subtypes,
                                );
                            }
                        }
                    }
                    remove_prohibited_counters(self, p);
                    let choices = self.counter_replacements(p, &batch.used);
                    match choices.as_slice() {
                        [] => {
                            batch.next += 1;
                            batch.used.clear();
                        }
                        [only] => {
                            self.replace_placement(&mut batch.placements[batch.next], *only);
                            batch.used.push(only.id());
                        }
                        _ => {
                            self.state.pending = Pending::Replacement {
                                player: p.controller,
                            };
                            self.state.replacements = Some(state);
                            return true;
                        }
                    }
                }
                Event::Tokens(batch) => {
                    if batch.offered.is_some() {
                        self.state.pending = Pending::Replacement {
                            player: batch.player,
                        };
                        self.state.replacements = Some(state);
                        return true;
                    }
                    let choices = self.token_replacements(batch);
                    if !matches!(choices.first(), Some(TokenReplacement::Redirect(_))) {
                        self.begin_token_batch(batch);
                    }
                    match choices.as_slice() {
                        [] => {
                            let Some(Event::Tokens(batch)) = state.active.take() else {
                                unreachable!()
                            };
                            if matches!(batch.completion, TokenCompletion::CollectSimultaneous) {
                                let Some(Work::SimultaneousTokens { ready, .. }) =
                                    state.work.front_mut()
                                else {
                                    unreachable!("owned simultaneous token continuation")
                                };
                                ready.push(batch);
                                continue;
                            }
                            if let TokenCompletion::TemporaryTokens(context) = &batch.completion {
                                let recipes = if batch.recipes.is_empty() {
                                    legality_work::table(None, batch.groups.len())
                                } else {
                                    batch.recipes.to_vec()
                                };
                                let created = self.create_copy_groups_with_instructions(
                                    batch.player,
                                    &batch.groups,
                                    &recipes,
                                    None,
                                    Some(context),
                                );
                                if let Some(entry) = self.state.entry_batch.as_mut() {
                                    if let Some(kind) = context.post_entry_counters_from_source {
                                        state.work.push_front(Work::CreatedTokens {
                                            player: batch.original_player,
                                            created: created.into(),
                                            completion: Box::new(
                                                TokenCompletion::PostEntryCounters {
                                                    kind,
                                                    amount: AmountValue::SourceCounterQuantity(
                                                        kind,
                                                    ),
                                                },
                                            ),
                                        });
                                    }
                                    assert!(entry.replacement_resume.is_none());
                                    entry.replacement_resume = Some(state);
                                    return self.advance_entries_with_resume(resume_program);
                                }

                                continue;
                            }
                            if !batch.recipes.is_empty()
                                || matches!(
                                    batch.completion,
                                    TokenCompletion::EntryCounters { .. }
                                        | TokenCompletion::Blocking(_)
                                )
                            {
                                let created = self.create_replacement_token_entries(&batch);
                                if let Some(entry) = self.state.entry_batch.as_mut() {
                                    let repeats = matches!(
                                        state.work.front(),
                                        Some(Work::RandomGraveyardCopy { .. })
                                    );
                                    state.work.push_front(Work::CreatedTokens {
                                        player: batch.original_player,
                                        created: created.into(),
                                        completion: Box::new(batch.completion),
                                    });
                                    assert!(entry.replacement_resume.is_none());
                                    entry.replacement_resume = Some(state);
                                    // Let the existing entry driver iterate the next
                                    // land copy without recursing through this call.
                                    return !repeats
                                        && self.advance_entries_with_resume(resume_program);
                                }
                                self.complete_created_tokens(
                                    &mut state,
                                    batch.original_player,
                                    batch.completion,
                                    created,
                                );
                                continue;
                            }
                            if matches!(
                                batch.completion,
                                TokenCompletion::Mobilize
                                    | TokenCompletion::Attacking
                                    | TokenCompletion::AttackingOpponentOrPlaneswalker
                            ) && batch.player == batch.original_player
                            {
                                let sacrifice =
                                    matches!(batch.completion, TokenCompletion::Mobilize);
                                self.start_mobilize_groups(
                                    batch.groups.into(),
                                    sacrifice,
                                    matches!(
                                        batch.completion,
                                        TokenCompletion::AttackingOpponentOrPlaneswalker
                                    ),
                                );
                                if let Some(entry) = self.state.entry_batch.as_mut() {
                                    assert!(entry.replacement_resume.is_none());
                                    entry.replacement_resume = Some(state);
                                    return self.advance_entries_with_resume(resume_program);
                                }
                            } else {
                                let capture = matches!(
                                    batch.completion,
                                    TokenCompletion::Mobilize
                                        | TokenCompletion::CounterOtherWizards
                                        | TokenCompletion::Suspect
                                        | TokenCompletion::RememberEntrants
                                        | TokenCompletion::DamageCreator(_)
                                        | TokenCompletion::LinkExilesToCopiedTrigger { .. }
                                        | TokenCompletion::RecordCreatedAura
                                        | TokenCompletion::AttackThisCombat(_)
                                        | TokenCompletion::AnimateNoncreatures(_)
                                        | TokenCompletion::JobAttach(_)
                                        | TokenCompletion::OptionalAttachSource(_)
                                        | TokenCompletion::AttachCreatedTo(_)
                                        | TokenCompletion::Counters { .. }
                                        | TokenCompletion::PostEntryCounters { .. }
                                        | TokenCompletion::CounterSet(_)
                                        | TokenCompletion::GraveyardGroups(_)
                                        | TokenCompletion::Keywords { .. }
                                        | TokenCompletion::Reflexive { .. }
                                        | TokenCompletion::ReflexiveCreated { .. }
                                        | TokenCompletion::SourceDeparture { .. }
                                        | TokenCompletion::WatchForPrivateExileReturn { .. }
                                );
                                let created = match &batch.completion {
                                    TokenCompletion::RoleAttach(recipient) => self
                                        .create_attached_role_groups(
                                            batch.player,
                                            &batch.groups,
                                            *recipient,
                                        ),
                                    TokenCompletion::RoleReflexive(c) => self
                                        .create_token_groups_attached(
                                            batch.player,
                                            &batch.groups,
                                            None,
                                            true,
                                            Some(c.recipient),
                                        ),
                                    TokenCompletion::RoleAttachMany(recipients) => self
                                        .create_token_groups_per_recipient(
                                            batch.player,
                                            &batch.groups,
                                            recipients,
                                        ),
                                    _ => self.create_token_groups(
                                        batch.player,
                                        &batch.groups,
                                        None,
                                        capture,
                                    ),
                                };
                                if let Some(entry) = self.state.entry_batch.as_mut() {
                                    state.work.push_front(Work::CreatedTokens {
                                        player: batch.original_player,
                                        created: created.into(),
                                        completion: Box::new(batch.completion),
                                    });
                                    assert!(entry.replacement_resume.is_none());
                                    entry.replacement_resume = Some(state);
                                    return self.advance_entries_with_resume(resume_program);
                                }
                                self.complete_created_tokens(
                                    &mut state,
                                    batch.original_player,
                                    batch.completion,
                                    created,
                                );
                            }
                        }
                        [TokenReplacement::Printed(only)]
                            if only.spec().optional_token_replacement() =>
                        {
                            batch.optional = Some(*only);
                            batch.offered = Some(choices.into_boxed_slice());
                            self.state.pending = Pending::Replacement {
                                player: batch.player,
                            };
                            self.state.replacements = Some(state);
                            return true;
                        }
                        [only] => self.modify_tokens(*only, batch),
                        _ => {
                            batch.offered = Some(choices.into_boxed_slice());
                            self.state.pending = Pending::Replacement {
                                player: batch.player,
                            };
                            self.state.replacements = Some(state);
                            return true;
                        }
                    }
                }
            }
        }
    }
    fn complete_created_tokens(
        &mut self,
        state: &mut ReplacementState,
        player: Player,
        completion: TokenCompletion,
        created: Vec<ObjectRef>,
    ) {
        let created: Vec<_> = created
            .into_iter()
            .filter(|object| {
                self.on_battlefield(object.card) && self.object_ref(object.card) == *object
            })
            .collect();
        if let TokenCompletion::DamageCreator(amount) = completion {
            if amount != 0 && !created.is_empty() {
                // Distinct live creation receipts supply distinct sources.
                // All damage has the same affected player, so this event is
                // already grouped and ordered for replacement processing.
                let events = created
                    .into_iter()
                    .map(|object| DamageEvent {
                        source: self.damage_source(object.card),
                        target: Target::Player(player),
                        amount,
                        combat: false,
                        preventable: true,
                    })
                    .collect();
                state.work.push_front(Work::Damage(DamageBatch::ordered(
                    events,
                    None,
                    self.resolving_cause_colors(),
                )));
            }
            return;
        }
        if let TokenCompletion::LinkExilesToCopiedTrigger { group, exiled } = completion {
            // Interning preserves cohort partitions and may reuse the original template's timestamp.
            let cohort = self
                .state
                .copied_trigger_groups
                .as_ref()
                .or_rollback("copied trigger groups")[(group.get() - 1) as usize]
                .templates()
                .last()
                .or_rollback("added linked trigger")
                .cohort;
            for token in created {
                let original = self
                    .temporary_copy_row(token)
                    .map_or_else(|| self.copy_recipe(token), |row| row.original_recipe);
                if original.and_then(|recipe| recipe.copied_trigger_group) == Some(group) {
                    for &card in &exiled {
                        if self.object_ref(card.card) == card
                            && self.state.objects[card.card as usize].zone == Zone::Exile
                        {
                            self.link_exile_with_cohort(token, None, Some(cohort), card);
                        }
                    }
                }
            }
            return;
        }
        if matches!(completion, TokenCompletion::RememberEntrants) {
            self.state.active_resolution_mut().remembered_objects =
                (!created.is_empty()).then(|| created.into());
            return;
        }
        if matches!(completion, TokenCompletion::Suspect) {
            for object in created {
                self.set_suspected(object, true);
            }
            return;
        }
        if matches!(completion, TokenCompletion::RecordCreatedAura) {
            let any_aura = created.iter().any(|object| {
                self.current_kinds(object.card) & 32 != 0 && self.has_subtype(object.card, "Aura")
            });
            self.state.active_resolution_mut().moved_count = Some(u64::from(any_aura));
            return;
        }
        if let TokenCompletion::SourceDeparture { item, ability } = completion {
            self.register_created_token_departure(&item, ability, created);
            return;
        }
        if let TokenCompletion::WatchForPrivateExileReturn {
            item,
            ability,
            returning,
        } = completion
        {
            if let (Some(subject), Some(link)) = (created.first().copied(), returning.as_deref())
                && self.object_ref(link.object.card) == link.object
                && self.exiled_face_down(link.object)
            {
                self.record_linked_face_down_pile(
                    link.object,
                    1 << item.controller.index(),
                    Some(subject),
                );
            }
            self.watch_first_entrant_departure(&item, ability, &created, returning);
            return;
        }
        if let TokenCompletion::CopiedSagaLore { maximum } = completion {
            if !created.is_empty() {
                state.work.push_front(Work::CopiedSagaLore {
                    player,
                    created: created.into(),
                    next: 0,
                    maximum,
                });
            }
            return;
        }
        if matches!(completion, TokenCompletion::Mobilize) {
            let item = self.state.active_resolution().item.clone();
            self.register_delayed_sacrifice(&item, created.clone());
        }
        if let TokenCompletion::AnimateNoncreatures(spec) = completion {
            self.animate_created_noncreatures(&created, spec);
        }
        if let TokenCompletion::AttackThisCombat(grant) = completion {
            if let Some((source, keywords)) = grant {
                let recipients: Vec<_> = created.iter().map(|object| object.card).collect();
                self.grant_keyword_effects(&recipients, source, keywords);
            }
            self.require_created_attacks_this_combat(&created);
        }
        if matches!(completion, TokenCompletion::CounterOtherWizards) {
            let others = self
                .state
                .objects
                .iter()
                .enumerate()
                .filter_map(|(id, object)| {
                    let id = id as CardId;
                    let reference = self.object_ref(id);
                    (object.zone == Zone::Battlefield
                        && object.controller == player
                        && object.is_token()
                        && !created.contains(&reference)
                        && self.has_subtype(id, "Wizard"))
                    .then_some(reference)
                })
                .collect::<Vec<_>>();
            let placements = self.created_token_counter_placements(
                player,
                &others,
                &Counters::of(CounterKind::PlusOne, 1),
            );
            if !placements.is_empty() {
                state.work.push_front(Work::Counters(CounterBatch {
                    player_events: player_counter_events::PlayerCounterEvents::default(),
                    self_effects: Default::default(),
                    player_placed_by: None,
                    player_effect: [true; 2],
                    next_player: 0,
                    proliferated: None,
                    completion: None,
                    placements: placements.into(),
                    next: 0,
                    used: Default::default(),
                }));
            }
        }
        let counters = match &completion {
            TokenCompletion::Counters { kind, amount } => Some(Counters::of(*kind, *amount)),
            TokenCompletion::PostEntryCounters { kind, amount } if !created.is_empty() => {
                let item = &self.state.active_resolution().item;
                let count = u64::try_from(self.item_amount(*amount, item))
                    .capacity("created token counter quantity exhausted");
                Some(Counters::of(*kind, count))
            }
            TokenCompletion::CounterSet(counters) => Some(counters.as_ref().clone()),
            _ => None,
        };
        if let TokenCompletion::GraveyardGroups(group) = completion {
            state.work.push_front(Work::CreatedGraveyardCounters {
                player,
                created: created.clone().into(),
                group,
            });
        }
        if let Some(counters) = counters {
            self.queue_created_token_counters(state, player, &created, &counters);
        }
        if let TokenCompletion::Keywords { source, keywords } = completion {
            let ids = created.iter().map(|r| r.card).collect::<Vec<_>>();
            self.grant_keyword_effects(&ids, source, keywords);
        }
        if let TokenCompletion::Reflexive { item, ability } = &completion
            && !created.is_empty()
        {
            self.queue_reflexive_objects(item, *ability, created.iter().copied());
        }
        if let TokenCompletion::ReflexiveCreated { item, ability } = &completion
            && let Some((&first, rest)) = created.split_first()
        {
            self.queue_reflexive(item, *ability, Some(first));
            self.state
                .pending_trigger_mut()
                .reflexive_subject
                .as_mut()
                .or_rollback("reflexive subject")
                .additional_objects = rest.to_vec();
        }
        if let TokenCompletion::RoleReflexive(c) = &completion
            && created.iter().any(|r| {
                self.object_view(r.card).card == c.token
                    && self.object_view(r.card).attached_to == Some(c.recipient)
            })
        {
            let subjects: Vec<_> = std::iter::once(c.recipient)
                .chain(created.iter().copied().filter(|r| {
                    self.object_view(r.card).card == c.token
                        && self.object_view(r.card).attached_to == Some(c.recipient)
                }))
                .collect();
            self.queue_reflexive_objects(&c.item, c.ability, subjects);
        }
        if let TokenCompletion::AttachCreatedTo(recipient) = completion {
            for &equipment in &created {
                self.attach_equipment(equipment, recipient);
            }
        }
        if let TokenCompletion::JobAttach(source) | TokenCompletion::OptionalAttachSource(source) =
            completion
        {
            let optional = matches!(completion, TokenCompletion::OptionalAttachSource(_));
            let eligible = created
                .into_iter()
                .filter(|&recipient| self.equipment_can_attach(source, recipient))
                .collect::<Vec<_>>();
            match eligible.as_slice() {
                [] => {}
                [only] if !optional => {
                    self.attach_equipment(source, *only);
                }
                _ => {
                    state.attachment = Some((source, eligible.into(), optional));
                    // CR 301.5c assigns a mandatory equipment-recipient choice
                    // to the Equipment's current controller.
                    let player = if optional {
                        player
                    } else {
                        self.state.objects[source.card as usize].controller
                    };
                    self.state.pending = Pending::CreatedToken { player };
                }
            }
        }
    }
    fn queue_created_token_counters(
        &self,
        state: &mut ReplacementState,
        player: Player,
        created: &[ObjectRef],
        counters: &Counters,
    ) {
        let placements = self.created_token_counter_placements(player, created, counters);
        if !placements.is_empty() {
            state.work.push_front(Work::Counters(CounterBatch {
                player_events: player_counter_events::PlayerCounterEvents::default(),
                self_effects: Default::default(),
                player_placed_by: None,
                player_effect: [true; 2],
                next_player: 0,
                proliferated: None,
                completion: None,
                placements: placements.into(),
                next: 0,
                used: Default::default(),
            }));
        }
    }

    pub(super) fn copied_saga_lore_choice(&self) -> Option<CopiedSagaLoreView> {
        if !matches!(self.state.pending, Pending::CopiedSagaLore { .. }) {
            return None;
        }
        let Work::CopiedSagaLore {
            created,
            next,
            maximum,
            ..
        } = self.state.replacements.as_ref()?.work.front()?
        else {
            return None;
        };
        Some(CopiedSagaLoreView {
            object: created[*next],
            maximum: *maximum,
        })
    }

    pub(super) fn choose_copied_saga_lore(&mut self, object: ObjectRef, amount: u8) {
        let mut state = self.state.replacements.take().or_rollback("replacements");
        let Some(Work::CopiedSagaLore { player, next, .. }) = state.work.front_mut() else {
            unreachable!("owned copy lore choice");
        };
        let player = *player;
        *next += 1;
        if amount != 0 && !counter_kind_prohibited(self, object, CounterKind::Lore) {
            self.queue_created_token_counters(
                &mut state,
                player,
                &[object],
                &Counters::of(CounterKind::Lore, u64::from(amount)),
            );
        }
        self.state.replacements = Some(state);
        self.advance_replacements(true);
    }

    pub(super) fn choose_created_token(&mut self, object: ObjectRef) {
        let state = self.state.replacements.as_mut().or_rollback("replacements");
        let (source, _, _) = state.attachment.take().or_rollback("attachment");
        self.attach_equipment(source, object);
        self.advance_replacements(true);
    }
    pub(super) fn visit_created_token_actions(
        &self,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let (_, recipients, optional) = match match self.state.replacements.as_ref() {
            Some(value) => value,
            None => return false,
        }
        .attachment
        .as_ref()
        {
            Some(value) => value,
            None => return false,
        };
        (*optional && emit(Action::ChooseOptional { accept: false }))
            || recipients
                .iter()
                .any(|&object| emit(Action::ChooseCreatedToken { object }))
    }
    pub(super) fn decline_created_attachment(&mut self) {
        let state = self.state.replacements.as_mut().or_rollback("replacements");
        let (_, _, optional) = state.attachment.take().or_rollback("attachment");
        assert!(optional, "mandatory creation attachment cannot be declined");
        self.advance_replacements(true);
    }
    pub(super) fn created_token_choice(&self) -> Option<CreatedTokenChoiceView> {
        let (source, candidates, _) = self.state.replacements.as_ref()?.attachment.as_ref()?;
        Some(CreatedTokenChoiceView {
            source: *source,
            candidates: candidates.to_vec(),
        })
    }
    pub(super) fn choose_self_counter_replacement(&mut self, effect: u16) {
        let mut state = self.state.replacements.take().or_rollback("replacements");
        let Event::Counters(batch) = state.active.as_mut().or_rollback("active") else {
            unreachable!()
        };
        let (player, kind) =
            current_player_counter(batch, self.state.active).or_rollback("current player counter");
        let selected = batch
            .remaining_self_effects(player, kind)
            .into_iter()
            .find(|e| e.effect == effect)
            .or_rollback("choose self counter replacement");
        apply_own_player_counter_replacement(batch, selected, self.state.active);
        self.state.replacements = Some(state);
        self.advance_replacements(true);
    }
    pub(super) fn choose_replacement(&mut self, source: ObjectRef, ability: u16) {
        if self.state.replacements.is_none() {
            self.apply_connive_replacement(source, ability);
            self.run_program();
            return;
        }
        let mut state = self.state.replacements.take().or_rollback("replacements");
        match state.active.as_mut().or_rollback("active") {
            Event::Proliferate(batch) => {
                let choice = self
                    .proliferate_replacements(batch)
                    .into_iter()
                    .find(|c| c.source == source && c.ability == ability)
                    .or_rollback("choose replacement");
                if let Some(siblings) = modify_proliferate(choice.spec(), batch, source, ability) {
                    self.state
                        .active_resolution_mut()
                        .proliferate
                        .as_mut()
                        .or_rollback("proliferate")
                        .pending
                        .push_front(siblings);
                }
            }
            Event::Damage(batch) => {
                self.apply_chosen_damage_replacement(
                    DamageReplacementId::Printed(source, ability),
                    batch,
                );
            }
            Event::Counters(batch)
                if current_player_counter(batch, self.state.active).is_some() =>
            {
                let choice = self
                    .player_counter_replacements(batch)
                    .into_iter()
                    .find(|c| c.source == source && c.ability == ability)
                    .or_rollback("choose replacement");
                self.apply_player_counter_replacement(batch, choice);
            }
            Event::Counters(batch) => {
                self.apply_counter_replacement(
                    batch,
                    CounterReplacementId::Printed(source, ability),
                );
            }
            Event::Tokens(batch) => {
                let choice = batch
                    .offered_replacements()
                    .iter()
                    .copied()
                    .find_map(|choice| match choice {
                        TokenReplacement::Printed(c)
                            if c.source == source && c.ability == ability =>
                        {
                            Some(c)
                        }
                        _ => None,
                    })
                    .or_rollback("choose replacement");
                if choice.spec().optional_token_replacement() {
                    batch.optional = Some(choice);
                    self.state.replacements = Some(state);
                    return;
                }
                batch.offered = None;
                self.modify_tokens(TokenReplacement::Printed(choice), batch);
            }
        }
        self.state.replacements = Some(state);
        self.advance_replacements(true);
    }
    fn apply_counter_replacement(&mut self, batch: &mut CounterBatch, id: CounterReplacementId) {
        let placement = &mut batch.placements[batch.next];
        let choice = self
            .counter_replacements(placement, &batch.used)
            .into_iter()
            .find(|choice| choice.id() == id)
            .or_rollback("offered counter replacement");
        self.replace_placement(placement, choice);
        batch.used.push(id);
    }

    pub(super) fn choose_resolved_token_replacement(&mut self, effect: u64) {
        let mut state = self.state.replacements.take().or_rollback("replacements");
        let Some(Event::Tokens(batch)) = state.active.as_mut() else {
            unreachable!("resolved token replacement event")
        };
        let chosen = batch
            .offered_replacements()
            .iter()
            .copied()
            .find(|choice| match choice {
                TokenReplacement::Resolved(row) => row.id == effect,
                TokenReplacement::Redirect(row) => row.id == effect,
                TokenReplacement::Printed(_) => false,
            })
            .or_rollback("applicable resolved token replacement");
        batch.offered = None;
        self.modify_tokens(chosen, batch);
        self.state.replacements = Some(state);
        self.advance_replacements(true);
    }
    pub(super) fn choose_resolved_counter_replacement(&mut self, effect: u64) {
        let mut state = self.state.replacements.take().or_rollback("replacements");
        let Some(Event::Counters(batch)) = state.active.as_mut() else {
            unreachable!("resolved counter replacement event");
        };
        self.apply_counter_replacement(batch, CounterReplacementId::Resolved(effect));
        self.state.replacements = Some(state);
        self.advance_replacements(true);
    }

    pub(super) fn choose_resolved_damage_replacement(&mut self, effect: u64) {
        let mut state = self.state.replacements.take().or_rollback("replacements");
        let Event::Damage(batch) = state.active.as_mut().or_rollback("active") else {
            unreachable!("resolved damage replacement requires a damage event");
        };
        self.apply_chosen_damage_replacement(DamageReplacementId::Resolved(effect), batch);
        self.state.replacements = Some(state);
        self.advance_replacements(true);
    }
    pub(super) fn choose_damage_prevention(
        &mut self,
        source: ObjectRef,
        kind: DamagePreventionKind,
    ) {
        let mut state = self.state.replacements.take().or_rollback("replacements");
        let Event::Damage(batch) = state.active.as_mut().or_rollback("active") else {
            unreachable!()
        };
        let choice = self
            .batch_damage_preventions(batch)
            .into_iter()
            .find(|choice| choice.source == source && choice.kind == kind)
            .or_rollback("choose damage prevention");
        self.apply_damage_prevention(choice, batch);
        self.state.replacements = Some(state);
        self.advance_replacements(true);
    }
    fn consume_prevention_with_receipt(
        &mut self,
        id: u64,
        event: &DamageEvent,
        prevented: i128,
    ) -> Option<(DamageEvent, u8)> {
        self.record_mana_damage_step(cast_rollback_mana::ManaDamageStep::ConsumePrevention {
            id,
            event: *event,
            prevented,
        });
        self.consume_source_prevention(id, event, prevented)
    }
    fn prevent_recipient_damage(
        &self,
        batch: &mut DamageBatch,
        first: usize,
        rules: ability_evaluation::DamageProhibitions,
    ) {
        let current = batch.events[batch.next];
        let mut removed = 0;
        if let Some(index) = batch
            .redirect_recipients
            .as_mut()
            .and_then(|recipients| recipients.counter_prevention.as_mut())
        {
            let target = CounterPreventionIndex::target_key(current.target);
            for key in target..target + CounterPreventionIndex::CLASSES {
                let Some(&sample) = index.positions.get(key).and_then(BTreeSet::first) else {
                    continue;
                };
                if !rules.allows_prevention(&batch.events[sample]) {
                    continue;
                }
                let positions = index.positions.entry(key);
                legality_work::damage_redirection_suffix_rows(positions.len());
                positions.retain(|&position| {
                    if position < first {
                        return true;
                    }
                    batch.events[position].amount = 0;
                    removed += 1;
                    false
                });
            }
        } else {
            // Shield counters also use this on batches without the position index.
            for event in &mut batch.events[first..] {
                if event.amount > 0
                    && event.target == current.target
                    && rules.allows_prevention(event)
                {
                    event.amount = 0;
                    removed += 1;
                }
            }
        }
        if removed != 0
            && let Some(recipients) = &mut batch.redirect_recipients
        {
            recipients.remove_count(
                self.damage_recipient_controller(&current),
                current.target,
                removed,
            );
        }
    }

    fn apply_damage_prevention(&mut self, choice: DamagePreventionView, batch: &mut DamageBatch) {
        fn record_prevented_damage(
            receipts: &mut Option<SharedVec<(u64, i128)>>,
            id: u64,
            amount: i128,
        ) {
            let receipts = receipts.get_or_insert_with(Default::default);
            if let Some((_, total)) = receipts.iter_mut().find(|(shield, _)| *shield == id) {
                *total = total
                    .checked_add(amount)
                    .capacity("prevented damage total exhausted");
            } else {
                receipts.push((id, amount));
            }
        }
        let key = (choice.source, choice.kind);
        if choice.kind == DamagePreventionKind::ShieldCounter {
            // CR 122.1c: one effect covers all simultaneous damage to the
            // permanent, including packets redirected here after the shield
            // counter was removed. CR 615.12 still removes the counter when
            // prevention is prohibited.
            let rules = ability_evaluation::damage_prohibitions(self);
            self.prevent_recipient_damage(batch, batch.next, rules);
            if !batch.used_preventions.contains(&key) {
                self.record_mana_damage_step(cast_rollback_mana::ManaDamageStep::RemoveShield(
                    choice.source,
                ));
                self.remove_shield(choice.source.card);
                batch.used_preventions.push(key);
            }
        } else {
            let before = batch.events[batch.next];
            let event = &mut batch.events[batch.next];
            if self.damage_prevention_allowed(event) {
                match choice.kind {
                    DamagePreventionKind::RecipientThisTurn { id, amount } => {
                        self.record_mana_damage_step(
                            cast_rollback_mana::ManaDamageStep::ConsumeRecipientPrevention {
                                id,
                                event: *event,
                                prevented: amount,
                            },
                        );
                        assert!(self.consume_recipient_prevention(id, event, amount));
                        if self
                            .state
                            .roles
                            .as_ref()
                            .and_then(|roles| roles.prevention_damage_shields.as_ref())
                            .is_some_and(|rows| rows.iter().any(|row| row.id == id))
                        {
                            record_prevented_damage(
                                &mut batch.prevented_for_damage,
                                id,
                                i128::from(amount),
                            );
                        }
                        event.amount -= i128::from(amount);
                    }
                    DamagePreventionKind::ChosenSource(id) => {
                        let prevented = self
                            .source_prevention_amount(id, event)
                            .or_rollback("applicable source prevention");
                        if self.whole_damage_event_shield(id) {
                            let used = batch
                                .whole_event_shields
                                .get_or_insert_with(Default::default);
                            if !used.iter().any(|(shield, _)| *shield == id) {
                                used.push((id, *event));
                            }
                        } else if let Some(hit) =
                            self.consume_prevention_with_receipt(id, event, prevented)
                        {
                            batch
                                .reflected_damage
                                .get_or_insert_with(Default::default)
                                .push(hit);
                        }
                        event.amount -= prevented;
                    }
                    DamagePreventionKind::OpposingDamageWithFollowUp(id) => {
                        let amount = std::mem::take(&mut event.amount);
                        record_prevented_damage(&mut batch.prevented_for_damage, id, amount);
                    }
                    DamagePreventionKind::CombatSourceForTokens(id) => {
                        let amount =
                            u128::try_from(event.amount).capacity("positive damage packet");
                        let receipts = batch
                            .prevented_for_tokens
                            .get_or_insert_with(Default::default);
                        if let Some((_, total)) =
                            receipts.iter_mut().find(|(shield, _)| *shield == id)
                        {
                            *total = total
                                .checked_add(amount)
                                .capacity("prevented damage quantity exhausted");
                        } else {
                            receipts.push((id, amount));
                        }
                        event.amount = 0;
                    }
                    _ => event.amount = 0,
                }
            }
            batch.change_redirection_recipient(self, before);
            batch.used_preventions.push(key);
        }
    }
    /// None when no finite shield applies, otherwise whether every eligible
    /// shield can be split only among simultaneous combat hits.
    fn recipient_shields_combat_only(&self, event: &DamageEvent) -> Option<bool> {
        let roles = self.state.roles.as_ref()?;
        let mut scope = None;
        for shield in legality_work::rows(&roles.creature_damage_shields) {
            if let CreatureDamageShieldScope::NextDamage {
                recipient,
                combat_only,
                ..
            } = shield.scope
                && (!combat_only || event.combat)
                && recipient.target == event.target
                && self.same_target_object(recipient)
            {
                if !combat_only {
                    return Some(false);
                }
                scope = Some(true);
            }
        }
        scope
    }

    fn needs_damage_order(&self, batch: &DamageBatch) -> bool {
        if batch.order != DamageOrder::Undecided {
            return false;
        }
        let event = batch.events[batch.next];
        if event.amount <= 0 {
            return false;
        }
        if let Some(combat_only) = self.recipient_shields_combat_only(&event)
            && batch
                .same_recipient_hits()
                .filter(|(_, hit)| {
                    (!combat_only || hit.combat) && self.damage_prevention_allowed(hit)
                })
                .nth(1)
                .is_some()
        {
            return true;
        }
        let Target::Card(id) = event.target else {
            return false;
        };
        if self.counter_count(id, CounterKind::Shield) == 0 {
            return false;
        }
        let shield = (self.object_ref(id), DamagePreventionKind::ShieldCounter);
        if batch.used_preventions.contains(&shield) {
            return false;
        }
        let mut hits = batch.same_recipient_hits();
        if hits.clone().nth(1).is_none() {
            return false;
        }
        // With a shield, the recipient can order simultaneous hits if another
        // effect could change the result. If checking every hit would exceed
        // the work limit, let the player order the hits explicitly.
        self.check_work(|| {
            ability_evaluation::during_visit(self, || {
                let index = DamageProviderIndex::new(self);
                hits.any(|(_, hit)| {
                    legality_work::charge(1);
                    #[cfg(feature = "test-support")]
                    legality_work::choice_check();
                    !self
                        .damage_replacements(hit, &[], Some(batch), Some(&index))
                        .is_empty()
                        || self
                            .damage_preventions(hit, &[])
                            .into_iter()
                            .any(|choice| choice.kind != DamagePreventionKind::ShieldCounter)
                })
            })
        })
        .unwrap_or(true)
    }
    pub(super) fn choose_damage_event(&mut self, index: u32) {
        let mut state = self.state.replacements.take().or_rollback("replacements");
        let Event::Damage(batch) = state.active.as_mut().or_rollback("active") else {
            unreachable!()
        };
        assert!(batch.offers_damage_event(index));
        batch.select_hit(index as usize);
        self.state.replacements = Some(state);
        self.advance_replacements(true);
    }
    pub(super) fn visit_replacement_actions(
        &self,
        proposed: Option<&Action>,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        if self.state.replacements.is_none() {
            return self.connive_replacements().into_iter().any(|c| {
                emit(Action::ChooseReplacement {
                    source: c.source,
                    ability: c.ability,
                })
            });
        }
        let active = match match self.state.replacements.as_ref() {
            Some(value) => value,
            None => return false,
        }
        .active
        .as_ref()
        {
            Some(value) => value,
            None => return false,
        };
        if let Event::Tokens(batch) = active
            && let Some(choice) = batch.optional
        {
            return emit(Action::ChooseOptional { accept: false })
                || match choice.spec() {
                    ReplacementSpec::MayReplaceTokensWithOneOf(choices) => choices
                        .iter()
                        .any(|&token| emit(Action::ChooseToken { token })),
                    ReplacementSpec::FirstTokensCopyAttached => {
                        emit(Action::ChooseOptional { accept: true })
                    }
                    _ => unreachable!("optional token replacement"),
                };
        }
        if let Event::Damage(batch) = active {
            if batch.optional_damage_recipient.is_some() {
                return emit(Action::ChooseOptional { accept: false })
                    || emit(Action::ChooseOptional { accept: true });
            }
            if batch.order == DamageOrder::Choosing
                && let Some(action) = proposed
            {
                let Action::ChooseDamageEvent { index } = *action else {
                    return false;
                };
                return batch.offers_damage_event(index) && emit(action.clone());
            }
            let choices = batch.damage_event_order();
            if !choices.is_empty() {
                return choices.into_iter().any(|choice| {
                    emit(Action::ChooseDamageEvent {
                        index: choice.index,
                    })
                });
            }
            let event = &batch.events[batch.next];
            return self
                .damage_replacements(event, &batch.used, Some(batch), None)
                .into_iter()
                .any(|choice| {
                    emit(match choice.id() {
                        DamageReplacementId::Printed(source, ability) => {
                            Action::ChooseReplacement { source, ability }
                        }
                        DamageReplacementId::Resolved(effect) => {
                            Action::ChooseResolvedDamageReplacement { effect }
                        }
                    })
                })
                || self
                    .batch_damage_preventions(batch)
                    .into_iter()
                    .any(|choice| {
                        emit(Action::ChooseDamagePrevention {
                            source: choice.source,
                            prevention: choice.kind,
                        })
                    });
        }
        if let Event::Counters(batch) = active
            && let Some((player, kind)) = current_player_counter(batch, self.state.active)
        {
            let own = batch.remaining_self_effects(player, kind);
            if !own.is_empty() {
                return own.into_iter().any(|effect| {
                    emit(Action::ChooseSelfCounterReplacement {
                        effect: effect.effect,
                    })
                });
            }
        }
        let choices = match active {
            Event::Proliferate(b) => self.proliferate_replacements(b),
            Event::Damage(_) => unreachable!("damage choices handled above"),
            Event::Counters(b) if current_player_counter(b, self.state.active).is_some() => {
                self.player_counter_replacements(b)
            }
            Event::Counters(b) => {
                return self
                    .counter_replacements(&b.placements[b.next], &b.used)
                    .into_iter()
                    .any(|choice| emit(choice.action()));
            }
            Event::Tokens(b) => {
                return b
                    .offered_replacements()
                    .iter()
                    .any(|choice| emit(choice.action()));
            }
        };
        choices.into_iter().any(|c| {
            emit(Action::ChooseReplacement {
                source: c.source,
                ability: c.ability,
            })
        })
    }
    pub(super) fn replacement_choice(&self, viewer: Player) -> Option<ReplacementChoiceView> {
        if !matches!(self.state.pending, Pending::Replacement { .. }) {
            return None;
        }
        self.choice_hint(|| self.read_replacement_choice(viewer))
    }
    fn read_replacement_choice(&self, viewer: Player) -> Option<ReplacementChoiceView> {
        if self.state.replacements.is_none() {
            return self.connive_replacement_choice();
        }
        match self.state.replacements.as_ref()?.active.as_ref()? {
            Event::Proliferate(batch) => Some(ReplacementChoiceView {
                resolved_counter_effects: Vec::new(),
                resolved_token_effects: Vec::new(),
                token_redirections: Vec::new(),
                resolved_permanent_counter_effects: Vec::new(),
                self_counter_effects: Vec::new(),
                resolved_damage_effects: Vec::new(),
                controlled_damage_doublers: Vec::new(),
                damage_replaced_with_minus_counters: Vec::new(),
                creature_damage_redirections: Vec::new(),
                noncombat_damage_increases: Vec::new(),
                color_damage_increases: Vec::new(),
                player_or_battle_damage_increases: Vec::new(),
                kind: "Proliferate",
                object: None,
                counters: None,
                player_counters: None,
                proliferate: Some(ProliferateReplacementView {
                    player: batch.player,
                    amount: batch.amount,
                }),
                tokens: Vec::new(),
                copy_recipes: Vec::new(),
                role_attachments: Vec::new(),
                effects: self.proliferate_replacements(batch),
                damage: None,
                damage_preventions: Vec::new(),
                heals_before_damage: Vec::new(),
                damage_counters: Vec::new(),
                damage_source_counters: Vec::new(),
                damage_counter_removals: Vec::new(),
                damage_mills: Vec::new(),
                prevented_for_damage: Vec::new(),
                reflected_damage: Vec::new(),
                damage_event_order: Vec::new(),
            }),
            Event::Damage(batch) => {
                let damage_event_order = batch.damage_event_order();
                let offering = batch.optional_damage_recipient.is_some();
                let choosing_replacement = !offering && damage_event_order.is_empty();
                let mut effects = Vec::new();
                let mut resolved_damage_effects = Vec::new();
                let mut controlled_damage_doublers = Vec::new();
                let mut creature_damage_redirections = Vec::new();
                let mut noncombat_damage_increases = Vec::new();
                let mut color_damage_increases = Vec::new();
                let mut player_or_battle_damage_increases = Vec::new();
                if choosing_replacement {
                    for choice in self.damage_replacements(
                        &batch.events[batch.next],
                        &batch.used,
                        Some(batch),
                        None,
                    ) {
                        match choice {
                            DamageReplacement::Printed(effect) => effects.push(effect),
                            DamageReplacement::Redirect(effect) => {
                                creature_damage_redirections.push(effect)
                            }
                            DamageReplacement::Resolved(effect) => {
                                resolved_damage_effects.push(effect)
                            }
                            DamageReplacement::DoubleControlled(effect) => {
                                controlled_damage_doublers.push(effect)
                            }
                            DamageReplacement::Increase(effect) => {
                                noncombat_damage_increases.push(effect)
                            }
                            DamageReplacement::IncreaseByColor(effect) => {
                                color_damage_increases.push(effect)
                            }
                            DamageReplacement::IncreaseToPlayerOrBattle(effect) => {
                                player_or_battle_damage_increases.push(effect)
                            }
                        }
                    }
                }
                Some(ReplacementChoiceView {
                    resolved_counter_effects: Vec::new(),
                    resolved_token_effects: Vec::new(),
                    token_redirections: Vec::new(),
                    resolved_permanent_counter_effects: Vec::new(),
                    self_counter_effects: Vec::new(),
                    kind: if offering {
                        "OptionalPreventionDamage"
                    } else if choosing_replacement {
                        "Damage"
                    } else {
                        "DamageEvent"
                    },
                    object: batch.optional_damage_recipient,
                    counters: None,
                    player_counters: None,
                    proliferate: None,
                    tokens: Vec::new(),
                    copy_recipes: Vec::new(),
                    role_attachments: Vec::new(),
                    effects,
                    resolved_damage_effects,
                    controlled_damage_doublers,
                    damage_replaced_with_minus_counters: batch
                        .replacement_counter_placements
                        .iter()
                        .map(|placement| CounterPlacementView {
                            recipient: CounterRecipient::Permanent(placement.object),
                            placed_by: placement.placed_by,
                            amount: u128::from(placement.amount.get(CounterKind::MinusOne)),
                        })
                        .collect(),
                    creature_damage_redirections,
                    noncombat_damage_increases,
                    color_damage_increases,
                    player_or_battle_damage_increases,
                    damage: (offering || choosing_replacement).then_some(batch.events[batch.next]),
                    damage_preventions: if choosing_replacement {
                        self.batch_damage_preventions(batch)
                    } else {
                        Vec::new()
                    },
                    heals_before_damage: batch.heals.to_vec(),
                    damage_counters: batch
                        .damage_counters
                        .iter()
                        .filter_map(|receipt| match *receipt {
                            DamageCounterReceipt::DamageAmount(object, player, amount) => {
                                Some((object, player, amount))
                            }
                            DamageCounterReceipt::OncePerSource(_) => None,
                        })
                        .collect(),
                    damage_source_counters: batch
                        .damage_counters
                        .iter()
                        .filter_map(|receipt| match *receipt {
                            DamageCounterReceipt::OncePerSource(receipt) => Some(receipt),
                            DamageCounterReceipt::DamageAmount(..) => None,
                        })
                        .collect(),
                    damage_counter_removals: batch
                        .prevention_triggers
                        .iter()
                        .flat_map(|rows| rows.iter())
                        .filter_map(|receipt| {
                            Some((receipt.effect.source, receipt.removal?, receipt.amount))
                        })
                        .collect(),
                    damage_mills: batch.damage_mills.to_vec(),
                    reflected_damage: batch
                        .reflected_damage
                        .iter()
                        .flat_map(|rows| rows.iter().map(|(hit, _)| *hit))
                        .collect(),
                    prevented_for_damage: batch
                        .prevented_for_damage
                        .as_ref()
                        .map_or_else(Vec::new, |rows| rows.to_vec()),
                    damage_event_order,
                })
            }
            Event::Counters(batch)
                if current_player_counter(batch, self.state.active).is_some() =>
            {
                let (player, kind) = current_player_counter(batch, self.state.active)?;
                let self_counter_effects = batch.remaining_self_effects(player, kind);
                let has_self_replacement = !self_counter_effects.is_empty();
                Some(ReplacementChoiceView {
                    resolved_damage_effects: Vec::new(),
                    controlled_damage_doublers: Vec::new(),
                    damage_replaced_with_minus_counters: Vec::new(),
                    creature_damage_redirections: Vec::new(),
                    noncombat_damage_increases: Vec::new(),
                    color_damage_increases: Vec::new(),
                    player_or_battle_damage_increases: Vec::new(),
                    resolved_counter_effects: Vec::new(),
                    resolved_token_effects: Vec::new(),
                    token_redirections: Vec::new(),
                    resolved_permanent_counter_effects: Vec::new(),
                    self_counter_effects,
                    kind: "PlayerCounters",
                    object: None,
                    counters: None,
                    player_counters: Some(PlayerCounterPlacementView {
                        player,
                        kind,
                        amount: batch.player_events.events()[batch.next_player].amount,
                        simultaneous: batch.simultaneous_player_counters(),
                        placed_by: batch.player_placed_by?,
                        effect: batch.player_effect[player.index()],
                    }),
                    proliferate: None,
                    tokens: Vec::new(),
                    copy_recipes: Vec::new(),
                    role_attachments: Vec::new(),
                    effects: if has_self_replacement {
                        Vec::new()
                    } else {
                        self.player_counter_replacements(batch)
                    },
                    damage: None,
                    damage_preventions: Vec::new(),
                    heals_before_damage: Vec::new(),
                    damage_counters: Vec::new(),
                    damage_source_counters: Vec::new(),
                    damage_counter_removals: Vec::new(),
                    damage_mills: Vec::new(),
                    prevented_for_damage: Vec::new(),
                    reflected_damage: Vec::new(),
                    damage_event_order: Vec::new(),
                })
            }
            Event::Counters(batch) => {
                let p = &batch.placements[batch.next];
                if p.private && !self.shares_information(viewer, p.owner) {
                    return None;
                }
                let mut effects = Vec::new();
                let mut resolved_counter_effects = Vec::new();
                let mut resolved_permanent_counter_effects = Vec::new();
                for choice in self.counter_replacements(p, &batch.used) {
                    match choice {
                        CounterReplacement::Printed(effect) => effects.push(effect),
                        CounterReplacement::Resolved(effect) => {
                            resolved_counter_effects.push(effect)
                        }
                        CounterReplacement::ResolvedPermanent(effect) => {
                            resolved_permanent_counter_effects.push(effect)
                        }
                    }
                }
                Some(ReplacementChoiceView {
                    self_counter_effects: Vec::new(),
                    resolved_counter_effects,
                    resolved_token_effects: Vec::new(),
                    token_redirections: Vec::new(),
                    resolved_permanent_counter_effects,
                    resolved_damage_effects: Vec::new(),
                    controlled_damage_doublers: Vec::new(),
                    damage_replaced_with_minus_counters: Vec::new(),
                    creature_damage_redirections: Vec::new(),
                    noncombat_damage_increases: Vec::new(),
                    color_damage_increases: Vec::new(),
                    player_or_battle_damage_increases: Vec::new(),
                    damage: None,
                    damage_preventions: Vec::new(),
                    heals_before_damage: Vec::new(),
                    damage_counters: Vec::new(),
                    damage_source_counters: Vec::new(),
                    damage_counter_removals: Vec::new(),
                    damage_mills: Vec::new(),
                    prevented_for_damage: Vec::new(),
                    reflected_damage: Vec::new(),
                    damage_event_order: Vec::new(),
                    kind: "Counters",
                    object: Some(p.object),
                    counters: Some(p.amount.clone()),
                    player_counters: None,
                    proliferate: None,
                    tokens: Vec::new(),
                    copy_recipes: Vec::new(),
                    role_attachments: Vec::new(),
                    effects,
                })
            }
            Event::Tokens(batch) => {
                let mut effects = Vec::new();
                let mut resolved_token_effects = Vec::new();
                let mut token_redirections = Vec::new();
                for &choice in batch.offered_replacements() {
                    match choice {
                        TokenReplacement::Printed(printed) => effects.push(printed),
                        TokenReplacement::Resolved(resolved) => {
                            resolved_token_effects.push(resolved)
                        }
                        TokenReplacement::Redirect(redirection) => {
                            token_redirections.push(redirection)
                        }
                    }
                }
                Some(ReplacementChoiceView {
                    resolved_counter_effects: Vec::new(),
                    resolved_permanent_counter_effects: Vec::new(),
                    self_counter_effects: Vec::new(),
                    resolved_damage_effects: Vec::new(),
                    controlled_damage_doublers: Vec::new(),
                    damage_replaced_with_minus_counters: Vec::new(),
                    creature_damage_redirections: Vec::new(),
                    noncombat_damage_increases: Vec::new(),
                    color_damage_increases: Vec::new(),
                    player_or_battle_damage_increases: Vec::new(),
                    damage: None,
                    damage_preventions: Vec::new(),
                    heals_before_damage: Vec::new(),
                    damage_counters: Vec::new(),
                    damage_source_counters: Vec::new(),
                    damage_counter_removals: Vec::new(),
                    damage_mills: Vec::new(),
                    prevented_for_damage: Vec::new(),
                    reflected_damage: Vec::new(),
                    damage_event_order: Vec::new(),
                    kind: if batch.optional.is_some() {
                        "TokensOptional"
                    } else {
                        "Tokens"
                    },
                    object: None,
                    counters: None,
                    player_counters: None,
                    proliferate: None,
                    tokens: batch.groups.to_vec(),
                    copy_recipes: batch.recipes.to_vec(),
                    role_attachments: match &batch.completion {
                        TokenCompletion::RoleAttach(recipient) => batch
                            .groups
                            .iter()
                            .map(|g| g.token.role().map(|_| *recipient))
                            .collect(),
                        TokenCompletion::RoleReflexive(completion) => batch
                            .groups
                            .iter()
                            .map(|group| group.token.role().map(|_| completion.recipient))
                            .collect(),
                        TokenCompletion::RoleAttachMany(recipients) => batch
                            .groups
                            .iter()
                            .enumerate()
                            .map(|(index, g)| {
                                g.token.role().and_then(|_| recipients.get(index).copied())
                            })
                            .collect(),
                        _ => Vec::new(),
                    },
                    effects,
                    resolved_token_effects,
                    token_redirections,
                })
            }
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct CopiedSagaLoreView {
    pub object: ObjectRef,
    pub maximum: u8,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct CreatedTokenChoiceView {
    pub source: ObjectRef,
    pub candidates: Vec<ObjectRef>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    fn jace_recipients(&self, player: Player) -> Vec<ObjectRef> {
        self.state
            .objects
            .iter()
            .enumerate()
            .filter(|(id, o)| {
                o.zone == Zone::Battlefield
                    && o.controller == player
                    && o.is_token()
                    && self.current_kinds(*id as CardId) & 64 != 0
                    && self.has_subtype(*id as CardId, "Jace")
            })
            .map(|(id, _)| self.object_ref(id as CardId))
            .collect()
    }
    pub(super) fn ensure_jace_token(&mut self, player: Player) {
        if self.jace_recipients(player).is_empty() {
            self.create_tokens(player, Card::JacePlaneswalkerToken, 1, false);
        }
    }
    pub(super) fn finish_empower_jace(
        &mut self,
        player: Player,
        recipient: ObjectRef,
        amount: u64,
    ) {
        self.effect_counters_by(
            vec![(recipient, Counters::of(CounterKind::Loyalty, amount))],
            Some(player),
            [[0; 5]; 2],
            true,
            None,
            ResumeMode::Program,
        );
    }
    pub(super) fn empower_jace(&mut self, item: &SpellView, amount: u64) -> bool {
        let player = item.controller;
        let recipients = self.jace_recipients(player);
        if recipients.len() == 1 {
            self.finish_empower_jace(player, recipients[0], amount);
        } else if recipients.len() > 1 {
            let mut filter = SacrificeFilter::ANY;
            filter.subtype = Some("Jace");
            filter.kinds = 64;
            filter.tokens = Some(true);
            return self.start_effect_choice(
                item,
                EffectChoiceKind::EmpowerJace(amount),
                PlayerSet::Controller,
                filter,
                1,
                None,
            );
        }
        false
    }
    fn army_recipients(&self, player: Player) -> impl Iterator<Item = ObjectRef> + '_ {
        use ability_world::CharacteristicWorld as _;

        let query = self.characteristic_query();
        self.state
            .objects
            .iter()
            .enumerate()
            .filter_map(move |(id, object)| {
                let id = id as CardId;
                (object.zone == Zone::Battlefield
                    && object.controller == player
                    && query.kinds(id) & 1 != 0
                    && query.subtypes(id).has(query.definition(id), "Army"))
                .then(|| query.object_ref(id))
            })
    }
    pub(super) fn ensure_army(&mut self, player: Player, token: Card) {
        if self.army_recipients(player).next().is_none() {
            self.create_tokens(player, token, 1, false);
        }
    }
    pub(super) fn amass_army(
        &mut self,
        item: &SpellView,
        player: Player,
        choice: EffectChoiceKind,
    ) -> bool {
        let (first, multiple) = {
            let mut armies = self.army_recipients(player);
            (armies.next(), armies.next().is_some())
        };
        if multiple {
            let filter = SacrificeFilter {
                subtype: Some("Army"),
                ..SacrificeFilter::CREATURE
            };
            let mut chooser = item.clone();
            chooser.controller = player;
            return self.start_effect_choice(
                &chooser,
                choice,
                PlayerSet::Controller,
                filter,
                1,
                None,
            );
        }
        if let Some(first) = first {
            self.finish_amass_choice(item, player, first, choice);
        }
        false
    }
    pub(super) fn finish_amass_choice(
        &mut self,
        item: &SpellView,
        player: Player,
        recipient: ObjectRef,
        choice: EffectChoiceKind,
    ) {
        let EffectChoiceKind::AmassArmy {
            amount,
            subtype,
            remember,
        } = choice
        else {
            unreachable!("army choice");
        };
        let Some(source) = item.source else {
            return;
        };
        if remember {
            self.state.active_resolution_mut().remembered_objects = Some(vec![recipient].into());
        }
        self.effect_counters_by(
            vec![(recipient, Counters::of(CounterKind::PlusOne, amount))],
            Some(player),
            [[0; 5]; 2],
            true,
            None,
            ResumeMode::Program,
        );
        if let Some(state) = self.state.replacements.as_mut() {
            state.work.push_back(Work::AmassSubtype {
                source: source.object,
                recipient,
                subtype,
            });
        } else {
            self.grant_amass_subtype(source.object, recipient, subtype);
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    fn attached_copy_recipe(&self, source: ObjectRef) -> Option<CopyRecipe> {
        if !self.on_battlefield(source.card) || self.object_ref(source.card) != source {
            return None;
        }
        self.attachment_recipient(source.card)
            .map(|recipient| self.copiable_recipe(recipient))
    }
    fn begin_token_event(&mut self, player: Player, amount: u128) -> bool {
        let history = &mut self.state.players[player.index()].token_creation_attempted_this_turn;
        let first = !*history;
        if amount > 0 {
            *history = true;
        }
        first
    }
    fn begin_token_batch(&mut self, batch: &mut TokenBatch) {
        if batch.first_this_turn.is_none() {
            batch.first_this_turn = Some(self.begin_token_event(
                batch.player,
                u128::from(batch.groups.iter().any(|group| group.amount > 0)),
            ));
        }
    }
    pub(super) fn choose_optional_replacement(&mut self, accept: bool, replacement: Option<Card>) {
        let mut state = self.state.replacements.take().or_rollback("replacements");
        if let Some(Event::Damage(batch)) = state.active.as_mut() {
            batch
                .optional_damage_recipient
                .take()
                .or_rollback("optional prevention damage");
            if !accept {
                state.active = None;
            }
            self.state.replacements = Some(state);
            self.advance_replacements(true);
            return;
        }
        let Some(Event::Tokens(batch)) = state.active.as_mut() else {
            unreachable!()
        };
        let choice = batch.optional.take().or_rollback("optional");
        batch.offered = None;
        if let Some(token) = replacement {
            let recipe = self.replacement_token_recipe(batch, choice, token);
            batch.replace_matching_token_recipes(0, token, recipe);
            batch.effect = true;
            batch.used.push(TokenReplacement::Printed(choice));
        } else if accept {
            self.modify_tokens(TokenReplacement::Printed(choice), batch);
        } else {
            batch.used.push(TokenReplacement::Printed(choice));
        }
        self.state.replacements = Some(state);
        self.advance_replacements(true);
    }
    fn create_replacement_token_entries(&mut self, batch: &TokenBatch) -> Vec<ObjectRef> {
        let fixed_recipes;
        let recipes = if batch.recipes.is_empty() {
            fixed_recipes = legality_work::table(None, batch.groups.len());
            &fixed_recipes
        } else {
            &batch.recipes
        };
        let mut moves = self.allocate_copy_group_entries(batch.player, &batch.groups, recipes);
        // Entry instructions still apply when a replacement adds or substitutes tokens.
        if let TokenCompletion::EntryCounters { kind, amount } = batch.completion {
            for movement in &mut moves {
                movement.effect_counter = Some((kind, amount));
            }
        }
        if matches!(batch.completion, TokenCompletion::CopiedSagaLore { .. }) {
            let source = self
                .state
                .resolving
                .as_ref()
                .or_rollback("active resolution")
                .item
                .source
                .or_rollback("object source")
                .object;
            for movement in &mut moves {
                movement.keywords_after = Some((source, Keywords::HASTE));
                movement.keywords_after_permanent = true;
            }
        }
        let mut index = 0;
        for (group_index, group) in batch.groups.iter().enumerate() {
            let recipient = match &batch.completion {
                TokenCompletion::RoleAttach(recipient) => Some(*recipient),
                TokenCompletion::RoleReflexive(context) => Some(context.recipient),
                TokenCompletion::RoleAttachMany(recipients) => recipients.get(group_index).copied(),
                _ => None,
            };
            let embalmed = group_index == 0 && matches!(batch.completion, TokenCompletion::Embalm);
            for _ in 0..group.amount {
                let movement = &mut moves[index];
                index += 1;
                movement.embalmed = embalmed;
                if let TokenCompletion::Blocking(attacker) = batch.completion {
                    movement.blocking = Some(attacker);
                }
                if movement.before.card.role().is_some() {
                    movement.attachment = recipient;
                }
                if matches!(
                    batch.completion,
                    TokenCompletion::Mobilize
                        | TokenCompletion::Attacking
                        | TokenCompletion::AttackingOpponentOrPlaneswalker
                ) {
                    movement.choose_attacking_defender = self.attacking_return_combat(batch.player);
                    movement.attacking_only_opponent_or_planeswalker = matches!(
                        batch.completion,
                        TokenCompletion::AttackingOpponentOrPlaneswalker
                    );
                }
            }
        }
        let created = moves
            .iter()
            .map(|movement| ObjectRef {
                card: movement.before.id,
                generation: movement
                    .before
                    .reference
                    .generation
                    .checked_add(1)
                    .capacity("object generation exhausted"),
            })
            .collect();
        if !moves.is_empty() {
            self.track_nightmare_copy_entries(&moves);
            if let TokenCompletion::TemporaryCopy(item) = &batch.completion {
                self.stage_temporary_copy_entries(moves, item);
            } else {
                self.stage_entries(moves, None);
            }
        }
        created
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn remember_blight_copy(&mut self, object: ObjectRef, _player: Player) {
        let recipe = self
            .copiable_recipe(object)
            .with_exceptions(CopyExceptions::SACRIFICE_ONLY);
        self.state.active_resolution_mut().blight_copy = Some(Box::new(recipe));
    }
    /// The frozen pre-payment blueprint survives all counter replacement choices.
    /// This is an intrinsic copied ability, never a delayed sacrifice or haste grant.
    pub(super) fn finish_blight_copy(&mut self) -> bool {
        let Some(recipe) = self
            .state
            .resolving
            .as_mut()
            .and_then(|r| r.blight_copy.take())
        else {
            return false;
        };
        let player = self.state.active_resolution().item.controller;
        self.stage_copy_token_batch(TokenBatch {
            first_this_turn: None,
            optional: None,
            offered: None,
            frozen: None,
            recipes: vec![Some(*recipe)].into(),
            player,
            original_player: player,
            groups: vec![TokenGroupView {
                token: recipe.definition,
                amount: 1,
                tapped: true,
            }]
            .into(),
            effect: true,
            used: Default::default(),
            completion: TokenCompletion::Attacking,
        });
        true
    }
}
