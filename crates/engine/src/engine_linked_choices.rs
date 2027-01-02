//! Owned pile/type choices and exact links shared by the Foundations choice batch.
use super::*;
use crate::PermanentType;
use std::collections::BTreeMap;

pub use rustmage_actions::BattlefieldPile;
pub use rustmage_actions::LibraryPile;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Piles {
    controller: Player,
    remaining: legality_work::Rows<ObjectRef>,
    separated: [legality_work::Rows<ObjectRef>; 2],
    partition: PilePartition,
    step: PileStep,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PilePartition {
    Hidden,
    HiddenByOpponent,
    Revealed,
    RevealedByOpponent,
    ExiledByOpponentForBattlefield,
    Battlefield { target: Player },
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PileStep {
    Partition,
    RevealOne,
    Choose,
}
impl Piles {
    fn splitter(&self) -> Player {
        if matches!(
            self.partition,
            PilePartition::HiddenByOpponent
                | PilePartition::RevealedByOpponent
                | PilePartition::ExiledByOpponentForBattlefield
        ) {
            self.controller.other()
        } else {
            self.controller
        }
    }

    fn chooser(&self) -> Player {
        if let PilePartition::Battlefield { target } = self.partition {
            target
        } else {
            self.splitter().other()
        }
    }

    fn both_revealed(&self) -> bool {
        !matches!(
            self.partition,
            PilePartition::Hidden | PilePartition::HiddenByOpponent
        )
    }

    fn labels(&self) -> [LibraryPile; 2] {
        if self.both_revealed() || self.step == PileStep::RevealOne {
            [LibraryPile::First, LibraryPile::Second]
        } else {
            [LibraryPile::FaceDown, LibraryPile::FaceUp]
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct LibraryPilesView {
    pub controller: Player,
    pub choosing: bool,
    pub remaining: Vec<ObjectView>,
    pub face_down: Option<Vec<ObjectView>>,
    pub face_down_count: usize,
    pub face_up: Vec<ObjectView>,
    /// The first and second piles of an entirely revealed partition.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revealed_piles: Option<[Vec<ObjectView>; 2]>,
    /// Both sizes are public during the controller's choice of which pile to reveal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub concealed_pile_sizes: Option<[usize; 2]>,
    /// Only a viewer with look access sees the contents before that choice.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub concealed_piles: Option<[Vec<ObjectView>; 2]>,
}
/// The sampled battlefield cohort and its public partition during resolution.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BattlefieldPilesView {
    pub controller: Player,
    pub target: Player,
    pub choosing: bool,
    pub remaining: Vec<ObjectRef>,
    pub piles: [Vec<ObjectRef>; 2],
}
/// Public assignments by player index. References do not expose the identities
/// of face-down permanents. No random outcome is selected during partitioning.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SacrificePilesView {
    pub controller: Player,
    pub remaining: [Vec<ObjectRef>; 2],
    pub piles: [[Vec<ObjectRef>; 3]; 2],
}

impl SacrificePilesView {
    fn next_player(&self) -> Option<Player> {
        [self.controller, self.controller.other()]
            .into_iter()
            .find(|player| !self.remaining[player.index()].is_empty())
    }

    fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self
                .remaining
                .iter()
                .chain(self.piles.iter().flatten())
                .map(|items| std::mem::size_of_val(items.as_slice()))
                .sum::<usize>()
    }
}

impl LibraryPilesView {
    pub(crate) fn counts(&self) -> [usize; 2] {
        if let Some(sizes) = self.concealed_pile_sizes {
            return sizes;
        }
        self.revealed_piles
            .as_ref()
            .map_or([self.face_down_count, self.face_up.len()], |piles| {
                [piles[0].len(), piles[1].len()]
            })
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct KeepTypes {
    player: Player,
    next_type: usize,
    selected: legality_work::Rows<(PermanentType, ObjectRef)>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct KeepTypesView {
    pub player: Player,
    pub permanent_type: PermanentType,
    pub selected: Vec<(PermanentType, ObjectRef)>,
    pub candidates: Vec<ObjectRef>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct LinkedExileView {
    pub exiled_turn: u32,
    pub source: ObjectRef,
    pub exiled: ObjectRef,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ability_origin: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acquired_link_cohort: Option<u64>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct AbilityExileLinkView {
    pub link: u16,
    #[serde(flatten)]
    pub exile: LinkedExileView,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct NullCastLink {
    pub exiled_turn: u32,
    pub source: ObjectRef,
    pub exiled: ObjectRef,
    pub ability_origin: Option<u64>,
}
/// Public, noncopiable choices of one linked ability pair. Keep departed sources
/// through this turn so an already stacked chapter can still use the choice.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct LinkedCardName {
    pub source: ObjectRef,
    pub definition: Card,
    pub ability_origin: Option<u64>,
    pub name: crate::CardName,
}
/// The player whose ability exiled this exact collection card.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct CollectedExile {
    pub object: ObjectRef,
    pub player: Player,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct HiddenExile {
    public_marker: u64,
    pile: u64,
    public_source: Option<ObjectRef>,
    viewers: u8,
    /// Only hideaway extends look permission to future controllers of the source.
    hideaway_source: Option<ObjectRef>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct ChoiceState {
    pub hand: Option<Box<super::hand_choices::HandInteraction>>,
    pub hand_library_search: Option<Box<super::hand_library_search::HandLibrarySearch>>,
    pub zone_search: Option<Box<super::zone_search::ZoneSearch>>,
    pub library_cast: Option<Box<super::library_cast_look::LibraryCastLook>>,
    pub deployment: Option<Box<super::library_hand_exchange::HandDeployment>>,
    piles: Option<Piles>,
    sacrifice_piles: Option<Box<SacrificePilesView>>,
    keep_types: Option<KeepTypes>,
    // Some(None) means tracking this instruction but no successful own sacrifice.
    sacrifice: Option<Option<ObjectRef>>,
    pub links: legality_work::Rows<LinkedExileView>,
    pub ability_exile_links: legality_work::Rows<AbilityExileLinkView>,
    pub card_names: legality_work::Rows<LinkedCardName>,
    pub entry_emblems: legality_work::Rows<EntryEmblemLink>,
    /// Cost exiles use the same public link view and a separate ability identity.
    pub evidence_links: legality_work::Rows<evidence::LinkedEvidenceExile>,
    /// Materials of a craft activation tied to its actual returned incarnation.
    pub craft_links: legality_work::Rows<LinkedExileView>,
    pub free_cast_uses: legality_work::Rows<LinkedFreeCastUseView>,
    pub free_cast_approvals: legality_work::Rows<LinkedFreeCastApprovalView>,
    pub exile_zero_uses: Option<Box<exile_zero::ExileZeroUses>>,
    pub graveyard_paid_permissions: legality_work::Rows<PaidGraveyardCastPermission>,
    /// Exact permission rows sorted by CardId, shared across owned branches.
    pub ordinary_graveyard_plays: Option<SharedVec<PaidGraveyardCastPermission>>,
    pub paid_exile_allowances: legality_work::Rows<exile_allowances::ExileAllowance>,
    pub collected_exiles: legality_work::Rows<CollectedExile>,
    pub linked_exile_mode: Option<linked_exile_effects::LinkedExileMode>,
    pub linked_exile_selected: Option<ObjectRef>,
    pub legendary_search: Option<Box<legendary_split_search::LegendarySplitSearch>>,
    pub delayed_steps: legality_work::Rows<delayed_steps::DelayedStep>,
    pub play_grants: legality_work::Rows<limited_exile::LimitedExilePlay>,
    pub play_approvals: legality_work::Rows<(u64, limited_exile::LimitedExilePlay, bool)>,
    pub library_entry_counter: Option<library_entry_counter::LibraryEntryCounter>,
    pub null_cast_links: legality_work::Rows<NullCastLink>,
    pub secret_creature_types: legality_work::Rows<creature_type_tokens::SecretCreatureType>,
    hidden: BTreeMap<ObjectRef, HiddenExile>,
    last_public_exile_marker: u64,
}
/// Only alive during one immutable visit. Keys include the incarnation of
/// both ends. The same physical card may return with different permissions.
#[derive(Default)]
pub(super) struct ExileIndex {
    objects: linear::IdMap<ExileGrants>,
    free_used: linear::IdMap<linear::IdSet>,
    paid_used: linear::IdMap<linear::IdSet>,
}
#[derive(Default)]
pub(super) struct ExileGrants {
    hidden: Option<HiddenExile>,
    collected_by: u8,
    allowances: linear::IdSet,
    links: legality_work::Rows<usize>,
    by_source: linear::IdMap<legality_work::Rows<usize>>,
    pub(super) providers: legality_work::Rows<CardId>,
}
impl ExileIndex {
    pub(super) fn grants(&self, object: ObjectRef) -> Option<&ExileGrants> {
        self.objects.get(linear::identity(Some(object)))
    }
    fn entry(&mut self, object: ObjectRef) -> &mut ExileGrants {
        self.objects.entry(linear::identity(Some(object)))
    }
    pub(super) fn allowance(&self, object: ObjectRef, id: u64) -> bool {
        self.grants(object)
            .is_some_and(|row| row.allowances.contains(id))
    }
    pub(super) fn collected(&self, object: ObjectRef, player: Player) -> bool {
        self.grants(object)
            .is_some_and(|row| row.collected_by & (1 << player.index()) != 0)
    }
    fn usage_key(player: Player, origin: Option<u64>) -> u128 {
        ((player.index() as u128) << 65) | origin.map_or(0, |n| u128::from(n) + 1)
    }
}

impl ChoiceState {
    pub(super) fn index_exiles(&self, game: &Game) -> ExileIndex {
        let mut index = ExileIndex::default();
        legality_work::charge(self.hidden.len());
        for (&object, &hidden) in &self.hidden {
            index.entry(object).hidden = Some(hidden);
        }
        for row in &self.collected_exiles {
            index.entry(row.object).collected_by |= 1 << row.player.index();
        }
        for allowance in &self.paid_exile_allowances {
            let grant = &allowance.view;
            legality_work::relation_reads(grant.objects.len());
            for &object in legality_work::rows(&grant.objects) {
                index.entry(object).allowances.insert(grant.id);
            }
        }
        for used in &self.free_cast_uses {
            if used.turn == game.state.turn {
                index
                    .free_used
                    .entry(linear::identity(Some(used.source)))
                    .insert(ExileIndex::usage_key(used.player, used.ability_origin));
            }
        }
        if let Some(uses) = &game.state.source_play_uses {
            for used in legality_work::rows(uses) {
                if used.kind == SourcePlayKind::LinkedExileSpellOnce
                    && used.turn == game.state.turn
                    && let Some(player) = used.player
                {
                    index
                        .paid_used
                        .entry(linear::identity(Some(used.source)))
                        .insert(ExileIndex::usage_key(player, used.ability_origin));
                }
            }
        }
        if !self.links.is_empty() {
            let mut by_source = linear::IdMap::<legality_work::Rows<ObjectRef>>::default();
            legality_work::relation_reads(self.links.len());
            for (i, link) in self.links.iter().enumerate() {
                let source = linear::identity(Some(link.source));
                let row = index.entry(link.exiled);
                row.links.push(i);
                row.by_source.entry(source).push(i);
                if link.acquired_link_cohort.is_none() {
                    by_source.entry(source).push(link.exiled);
                }
            }
            // Distribute providers in menu order, including copy effects.
            // Multiple links to one permanent must still emit it only once.
            for id in ability_world::CharacteristicWorld::static_source_candidates(game) {
                if let Some(objects) = by_source.get(linear::identity(Some(game.object_ref(id)))) {
                    for &object in objects {
                        let providers = &mut index.entry(object).providers;
                        if providers.last() != Some(&id) {
                            providers.push(id);
                        }
                    }
                }
            }
        }
        index
    }
}

impl Game {
    fn hidden_exile(&self, object: ObjectRef) -> Option<HiddenExile> {
        let state = self.state.linked_choices.as_ref()?;
        if state.hidden.is_empty() {
            return None;
        }
        if let Some(index) = ability_evaluation::exile_index(self) {
            return index.grants(object)?.hidden;
        }
        // A mutation or a temporary proposal outside the shared visit
        // observes its own map. Reserve the lookup before accessing it.
        legality_work::relation_reads(1);
        legality_work::charge(state.hidden.len());
        state.hidden.get(&object).copied()
    }
    pub(super) fn linked_free_used(
        &self,
        source: ObjectRef,
        player: Player,
        origin: Option<u64>,
    ) -> bool {
        if let Some(index) = ability_evaluation::exile_index(self) {
            return index
                .free_used
                .get(linear::identity(Some(source)))
                .is_some_and(|used| used.contains(ExileIndex::usage_key(player, origin)));
        }
        self.state.linked_choices.as_ref().is_some_and(|state| {
            state.free_cast_uses.iter().any(|used| {
                used.source == source
                    && used.ability_origin == origin
                    && used.player == player
                    && used.turn == self.state.turn
            })
        })
    }
    pub(super) fn linked_paid_spell_used(
        &self,
        source: ObjectRef,
        player: Player,
        origin: Option<u64>,
    ) -> bool {
        if let Some(index) = ability_evaluation::exile_index(self) {
            return index
                .paid_used
                .get(linear::identity(Some(source)))
                .is_some_and(|used| used.contains(ExileIndex::usage_key(player, origin)));
        }
        self.state.source_play_uses.as_ref().is_some_and(|uses| {
            legality_work::rows(uses).iter().any(|used| {
                used.source == source
                    && used.kind == SourcePlayKind::LinkedExileSpellOnce
                    && used.ability_origin == origin
                    && used.player == Some(player)
                    && used.turn == self.state.turn
            })
        })
    }

    pub(super) fn any_exile_link(
        &self,
        object: ObjectRef,
        source: Option<ObjectRef>,
        mut matches: impl FnMut(&LinkedExileView) -> bool,
    ) -> bool {
        let Some(state) = self.state.linked_choices.as_ref() else {
            return false;
        };
        if let Some(index) = ability_evaluation::exile_index(self) {
            let Some(row) = index.grants(object) else {
                return false;
            };
            let links = if let Some(source) = source {
                let Some(rows) = row.by_source.get(linear::identity(Some(source))) else {
                    return false;
                };
                rows
            } else {
                &row.links
            };
            legality_work::relation_reads(links.len());
            return links.iter().any(|&i| matches(&state.links[i]));
        }
        legality_work::relation_reads(state.links.len());
        state.links.iter().any(|link| {
            link.exiled == object && source.is_none_or(|s| s == link.source) && matches(link)
        })
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ChoiceState {
    // Suspended interactions may own packets; the remaining bookkeeping owns only references.
    #[cfg(feature = "test-support")]
    pub(super) fn has_opaque_interaction(&self) -> bool {
        self.hand.is_some()
            || self.hand_library_search.is_some()
            || self.zone_search.is_some()
            || self.library_cast.is_some()
            || self.deployment.is_some()
    }
    pub(super) fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.hand_library_search.as_ref().map_or(0, |_| {
                std::mem::size_of::<super::hand_library_search::HandLibrarySearch>()
            })
            + self
                .zone_search
                .as_ref()
                .map_or(0, |_| std::mem::size_of::<super::zone_search::ZoneSearch>())
            + self.hand.as_ref().map_or(0, |h| h.bytes())
            + self.library_cast.as_ref().map_or(0, |h| h.bytes())
            + self.deployment.as_ref().map_or(0, |h| h.bytes())
            + self.hidden.len() * std::mem::size_of::<(ObjectRef, HiddenExile)>()
            + (self.links.len() + self.craft_links.len()) * std::mem::size_of::<LinkedExileView>()
            + self.ability_exile_links.len() * std::mem::size_of::<AbilityExileLinkView>()
            + std::mem::size_of_val(self.entry_emblems.as_slice())
            + std::mem::size_of_val(self.card_names.as_slice())
            + self.evidence_links.len() * std::mem::size_of::<evidence::LinkedEvidenceExile>()
            + self.free_cast_uses.len() * std::mem::size_of::<LinkedFreeCastUseView>()
            + self.free_cast_approvals.len() * std::mem::size_of::<LinkedFreeCastApprovalView>()
            + self.exile_zero_uses.as_ref().map_or(0, |uses| uses.bytes())
            + self.graveyard_paid_permissions.len()
                * std::mem::size_of::<PaidGraveyardCastPermission>()
            + self.ordinary_graveyard_plays.as_ref().map_or(0, |plays| {
                std::mem::size_of::<Vec<PaidGraveyardCastPermission>>()
                    + plays.len() * std::mem::size_of::<PaidGraveyardCastPermission>()
            })
            + std::mem::size_of_val(self.paid_exile_allowances.as_slice())
            + std::mem::size_of_val(self.collected_exiles.as_slice())
            + self
                .paid_exile_allowances
                .iter()
                .map(|grant| std::mem::size_of_val(grant.view.objects.as_slice()))
                .sum::<usize>()
            + self
                .legendary_search
                .as_ref()
                .map_or(0, |state| state.owned_bytes())
            + self.delayed_steps.len() * std::mem::size_of::<delayed_steps::DelayedStep>()
            + self
                .delayed_steps
                .iter()
                .map(|row| row.item.owned_bytes())
                .sum::<usize>()
            + self.play_grants.len() * std::mem::size_of::<limited_exile::LimitedExilePlay>()
            + self.play_approvals.len()
                * std::mem::size_of::<(u64, limited_exile::LimitedExilePlay, bool)>()
            + self.null_cast_links.len() * std::mem::size_of::<NullCastLink>()
            + std::mem::size_of_val(self.secret_creature_types.as_slice())
            + self.sacrifice_piles.as_ref().map_or(0, |p| p.bytes())
            + self.piles.as_ref().map_or(0, |p| {
                (p.remaining.len() + p.separated[0].len() + p.separated[1].len())
                    * std::mem::size_of::<ObjectRef>()
            })
            + self.keep_types.as_ref().map_or(0, |p| {
                p.selected.len() * std::mem::size_of::<(PermanentType, ObjectRef)>()
            })
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn abandon_linked_choices(&mut self) {
        if let Some(data) = self.state.linked_choices.as_mut() {
            data.hand = None;
            data.zone_search = None;
            data.hand_library_search = None;
            data.library_cast = None;
            data.deployment = None;
            data.piles = None;
            data.keep_types = None;
            data.sacrifice = None;
            data.linked_exile_mode = None;
            data.linked_exile_selected = None;
            data.legendary_search = None;
            if **data == ChoiceState::default() {
                self.state.linked_choices = None;
            }
        }
    }
    pub(super) fn start_library_piles(
        &mut self,
        player: Player,
        maximum: u128,
        partition: PilePartition,
    ) -> bool {
        let cards = exile::top_library_cards(self, player, maximum);
        if cards.is_empty()
            && matches!(
                partition,
                PilePartition::HiddenByOpponent | PilePartition::RevealedByOpponent
            )
        {
            return false;
        }
        if matches!(
            partition,
            PilePartition::Revealed | PilePartition::RevealedByOpponent
        ) {
            for &id in &cards {
                self.record_zone_reveal(
                    self.state.objects[id as usize].card,
                    player,
                    Zone::Library,
                );
            }
        }
        self.state.linked_choices.get_or_insert_default().piles = Some(Piles {
            controller: player,
            remaining: cards.into_iter().map(|id| self.object_ref(id)).collect(),
            separated: Default::default(),
            partition,
            step: PileStep::Partition,
        });
        self.advance_piles();
        true
    }
    pub(super) fn start_exiled_return_piles(&mut self, controller: Player) -> bool {
        let remembered = std::mem::take(&mut self.state.active_resolution_mut().milled);
        let remaining: legality_work::Rows<_> = remembered
            .into_iter()
            .filter(|&object| self.is_exact_face_up_exile_card(object))
            .collect();
        if remaining.is_empty() {
            return false;
        }
        self.state.linked_choices.get_or_insert_default().piles = Some(Piles {
            controller,
            remaining,
            separated: Default::default(),
            partition: PilePartition::ExiledByOpponentForBattlefield,
            step: PileStep::Partition,
        });
        self.advance_piles();
        true
    }
    pub(super) fn start_random_sacrifice_piles(&mut self, controller: Player) -> bool {
        let mut data = SacrificePilesView {
            controller,
            remaining: Default::default(),
            piles: Default::default(),
        };
        for (i, object) in self.state.objects.iter().enumerate() {
            if object.zone == Zone::Battlefield {
                data.remaining[object.controller.index()].push(self.object_ref(i as CardId));
            }
        }
        self.state
            .linked_choices
            .get_or_insert_default()
            .sacrifice_piles = Some(Box::new(data));
        self.advance_random_sacrifice_piles()
    }

    fn advance_random_sacrifice_piles(&mut self) -> bool {
        let data = &mut self
            .state
            .linked_choices
            .as_mut()
            .or_rollback("linked choices")
            .sacrifice_piles;
        if let Some(player) = data.as_ref().and_then(|p| p.next_player()) {
            self.state.pending = Pending::LinkedChoice { player };
            return true;
        }
        let data = data.take().or_rollback("completed sacrifice partitions");
        // Both partitions are final before either random selection. Empty
        // piles remain in the distribution, including for an empty board.
        let mut sacrifices = Vec::new();
        for player in [data.controller, data.controller.other()] {
            let index = self.state.rng.below(3) as usize;
            for &object in &data.piles[player.index()][index] {
                if self.on_battlefield(object.card)
                    && self.object_ref(object.card) == object
                    && self.state.objects[object.card as usize].controller == player
                {
                    sacrifices.push((player, object.card));
                }
            }
        }
        if !sacrifices.is_empty() {
            self.sacrifice_batch(&sacrifices);
        }
        false
    }

    pub(super) fn sacrifice_piles_view(&self) -> Option<Box<SacrificePilesView>> {
        self.state.linked_choices.as_ref()?.sacrifice_piles.clone()
    }

    pub(super) fn start_battlefield_piles(&mut self, controller: Player, target: Player) {
        let remaining = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(_, object)| object.zone == Zone::Battlefield && object.controller == target)
            .map(|(id, _)| self.object_ref(id as CardId))
            .collect();
        self.state.linked_choices.get_or_insert_default().piles = Some(Piles {
            controller,
            remaining,
            separated: Default::default(),
            partition: PilePartition::Battlefield { target },
            step: PileStep::Partition,
        });
        self.advance_piles();
    }
    pub(super) fn start_exiled_piles(&mut self, player: Player, size: u16) {
        let mut separated = [Vec::new(), Vec::new()];
        for pile in &mut separated {
            let cards = exile::top_library_cards(self, player, u128::from(size));
            let moves = self.move_objects_raw(&cards, Zone::Exile);
            for event in &moves {
                if event.moved && event.destination == Zone::Exile {
                    self.remember_face_down_exile(event.after, 1 << player.index(), None);
                    pile.push(event.after);
                }
            }
            self.group_face_down_exiles(pile.iter().copied());
            self.finish_zone_events(&moves, &[]);
        }
        self.state.linked_choices.get_or_insert_default().piles = Some(Piles {
            controller: player,
            remaining: Default::default(),
            separated: separated.map(Into::into),
            partition: PilePartition::Hidden,
            step: PileStep::RevealOne,
        });
        self.state.pending = Pending::LinkedChoice { player };
    }
    fn advance_piles(&mut self) {
        let piles = self
            .state
            .linked_choices
            .as_mut()
            .or_rollback("linked choice")
            .piles
            .as_mut()
            .or_rollback("piles");
        if piles.remaining.is_empty() {
            piles.step = PileStep::Choose;
        }
        self.state.pending = Pending::LinkedChoice {
            player: if piles.step == PileStep::Choose {
                piles.chooser()
            } else {
                piles.splitter()
            },
        };
    }
    pub(super) fn assign_linked_pile(&mut self, object: ObjectRef, index: usize) {
        if let Some(data) = self
            .state
            .linked_choices
            .as_mut()
            .and_then(|c| c.sacrifice_piles.as_mut())
        {
            let actor = data
                .next_player()
                .or_rollback("partitioning player")
                .index();
            let remaining = &mut data.remaining[actor];
            let at = remaining
                .iter()
                .position(|&o| o == object)
                .or_rollback("unassigned permanent");
            remaining.remove(at);
            data.piles[actor][index].push(object);
            if !self.advance_random_sacrifice_piles() {
                self.run_program();
            }
            return;
        }
        let piles = self
            .state
            .linked_choices
            .as_mut()
            .or_rollback("linked choice")
            .piles
            .as_mut()
            .or_rollback("piles");
        let at = piles
            .remaining
            .iter()
            .position(|&o| o == object)
            .or_rollback("assign linked pile");
        piles.remaining.remove(at);
        piles.separated[index].push(object);
        self.advance_piles();
    }
    pub(super) fn choose_linked_pile(&mut self, index: usize) {
        let mut piles = self
            .state
            .linked_choices
            .as_mut()
            .or_rollback("linked choice")
            .piles
            .take()
            .or_rollback("piles");
        if let PilePartition::Battlefield { target } = piles.partition {
            let sacrifices = piles.separated[index]
                .iter()
                .filter(|&&object| {
                    self.on_battlefield(object.card)
                        && self.object_ref(object.card) == object
                        && self.state.objects[object.card as usize].controller == target
                })
                .map(|object| (target, object.card))
                .collect::<Vec<_>>();
            if !sacrifices.is_empty() {
                self.sacrifice_batch(&sacrifices);
            }
            self.run_program();
            return;
        }
        if piles.step == PileStep::RevealOne {
            // Existing face-up/face-down choice semantics use index 1 for face up.
            if index == 0 {
                piles.separated.swap(0, 1);
            }
            for &object in &piles.separated[1] {
                if self.object_ref(object.card) != object {
                    continue;
                }
                self.reveal_hideaway_object(object);
                self.record_zone_reveal(
                    self.state.objects[object.card as usize].card,
                    piles.controller,
                    Zone::Exile,
                );
            }
            piles.step = PileStep::Choose;
            self.state.pending = Pending::LinkedChoice {
                player: piles.controller.other(),
            };
            self.state
                .linked_choices
                .as_mut()
                .or_rollback("linked choice")
                .piles = Some(piles);
            return;
        }
        if piles.partition == PilePartition::ExiledByOpponentForBattlefield {
            let moves = piles
                .separated
                .into_iter()
                .enumerate()
                .flat_map(|(side, objects)| objects.into_iter().map(move |object| (side, object)))
                .filter(|&(_, object)| self.is_exact_face_up_exile_card(object))
                .map(|(side, object)| {
                    if side == index {
                        let mut movement = self.entry_move(object.card, Zone::Battlefield, false);
                        movement.controller = piles.controller;
                        movement
                    } else {
                        self.entry_move(object.card, Zone::Graveyard, false)
                    }
                })
                .collect();
            self.stage_entries(moves, None);
            self.run_program();
            return;
        }
        // A partition still in the library can hide its former known top.
        if piles.separated.iter().flatten().any(|r| {
            self.object_ref(r.card) == *r
                && self.state.objects[r.card as usize].zone == Zone::Library
        }) {
            self.forget_library_top(piles.controller);
        }
        // In a two-player game the opponent who privately made both piles
        // already knows the cards now entering the controller's hand.
        let both_known =
            piles.both_revealed() || piles.partition == PilePartition::HiddenByOpponent;
        let moves = piles
            .separated
            .into_iter()
            .enumerate()
            .flat_map(|(side, objects)| objects.into_iter().map(move |object| (side, object)))
            .filter(|(_, object)| self.object_ref(object.card) == *object)
            .map(|(side, object)| {
                let destination = if side == index {
                    Zone::Hand
                } else {
                    Zone::Graveyard
                };
                let mut movement = self.entry_move(object.card, destination, false);
                movement.reveal_hand = both_known
                    || (side == LibraryPile::FaceUp.index() && destination == Zone::Hand);
                movement
            })
            .collect();
        if piles.partition == PilePartition::Revealed {
            self.stage_entries_remembering_moves(moves, Zone::Graveyard);
        } else {
            self.stage_entries(moves, None);
        }
        self.run_program();
    }
    pub(super) fn library_piles_view(&self, viewer: Player) -> Option<LibraryPilesView> {
        let p = self.state.linked_choices.as_ref()?.piles.as_ref()?;
        if matches!(p.partition, PilePartition::Battlefield { .. }) {
            return None;
        }
        let both_revealed = p.both_revealed();
        let sees_all = both_revealed || self.shares_information(viewer, p.splitter());
        // A split with a hidden pile is private until both piles have been made.
        if !sees_all && p.step == PileStep::Partition {
            return None;
        }
        let views = |objects: &[ObjectRef]| {
            objects
                .iter()
                .copied()
                .filter(|o| self.object_ref(o.card) == *o)
                .map(|o| self.object_view(o.card))
                .collect()
        };
        Some(LibraryPilesView {
            controller: p.controller,
            choosing: p.step == PileStep::Choose,
            remaining: if sees_all {
                views(&p.remaining)
            } else {
                Vec::new()
            },
            face_down: (!both_revealed && sees_all && p.step != PileStep::RevealOne)
                .then(|| views(&p.separated[0])),
            face_down_count: if both_revealed || p.step == PileStep::RevealOne {
                0
            } else {
                p.separated[0].len()
            },
            face_up: if both_revealed || p.step == PileStep::RevealOne {
                Vec::new()
            } else {
                views(&p.separated[1])
            },
            revealed_piles: both_revealed.then(|| [views(&p.separated[0]), views(&p.separated[1])]),
            concealed_pile_sizes: (p.step == PileStep::RevealOne)
                .then(|| [p.separated[0].len(), p.separated[1].len()]),
            concealed_piles: (p.step == PileStep::RevealOne && sees_all)
                .then(|| [views(&p.separated[0]), views(&p.separated[1])]),
        })
    }
    pub(super) fn battlefield_piles_view(&self) -> Option<BattlefieldPilesView> {
        let piles = self.state.linked_choices.as_ref()?.piles.as_ref()?;
        let PilePartition::Battlefield { target } = piles.partition else {
            return None;
        };
        Some(BattlefieldPilesView {
            controller: piles.controller,
            target,
            choosing: piles.step == PileStep::Choose,
            remaining: piles.remaining.to_vec(),
            piles: piles.separated.each_ref().map(|pile| pile.to_vec()),
        })
    }
    pub(super) fn start_keep_types(&mut self, player: Player) -> bool {
        self.state.linked_choices.get_or_insert_default().keep_types = Some(KeepTypes {
            player,
            next_type: 0,
            selected: Default::default(),
        });
        self.advance_keep_types()
    }
    fn keep_type_candidates(
        &self,
        choice: &KeepTypes,
        proposed: Option<&Action>,
    ) -> Vec<ObjectRef> {
        let kind = PermanentType::ALL[choice.next_type];
        self.state
            .objects
            .iter()
            .enumerate()
            .filter(|(id, o)| {
                o.zone == Zone::Battlefield
                    && o.controller == choice.player
&& proposed.is_none_or(|a| matches!(a, Action::KeepPermanentType{object} if *object==self.object_ref(*id as CardId)))
                    && self.current_kinds(*id as CardId) & kind.mask() != 0
            })
            .map(|(id, _)| self.object_ref(id as CardId))
            .collect()
    }
    fn advance_keep_types(&mut self) -> bool {
        loop {
            let choice = self
                .state
                .linked_choices
                .as_ref()
                .or_rollback("linked choice")
                .keep_types
                .as_ref()
                .or_rollback("keep types");
            if choice.next_type == PermanentType::ALL.len() {
                break;
            }
            if !self.keep_type_candidates(choice, None).is_empty() {
                self.state.pending = Pending::LinkedChoice {
                    player: choice.player,
                };
                return true;
            }
            self.state
                .linked_choices
                .as_mut()
                .or_rollback("linked choice")
                .keep_types
                .as_mut()
                .or_rollback("keep types")
                .next_type += 1;
        }
        let choice = self
            .state
            .linked_choices
            .as_mut()
            .or_rollback("linked choice")
            .keep_types
            .take()
            .or_rollback("keep types");
        let sacrifices: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(id, o)| {
                o.zone == Zone::Battlefield
                    && o.controller == choice.player
                    && !choice
                        .selected
                        .iter()
                        .any(|(_, saved)| *saved == self.object_ref(*id as CardId))
            })
            .map(|(id, _)| (choice.player, id as CardId))
            .collect();
        if !sacrifices.is_empty() {
            self.sacrifice_batch(&sacrifices);
        }
        false
    }
    pub(super) fn choose_kept_type(&mut self, object: ObjectRef) {
        let choice = self
            .state
            .linked_choices
            .as_mut()
            .or_rollback("linked choice")
            .keep_types
            .as_mut()
            .or_rollback("keep types");
        choice
            .selected
            .push((PermanentType::ALL[choice.next_type], object));
        choice.next_type += 1;
        if !self.advance_keep_types() {
            self.run_program();
        }
    }
    pub(super) fn keep_types_view(&self, rows: &[Action]) -> Option<KeepTypesView> {
        let choice = self.state.linked_choices.as_ref()?.keep_types.as_ref()?;
        Some(KeepTypesView {
            player: choice.player,
            permanent_type: PermanentType::ALL[choice.next_type],
            selected: choice.selected.to_vec(),
            candidates: Self::listed_objects(rows),
        })
    }
    pub(super) fn visit_linked_choices(
        &self,
        proposed: Option<&Action>,
        mut emit: impl FnMut(Action) -> bool,
    ) -> bool {
        let Some(data) = self.state.linked_choices.as_ref() else {
            return false;
        };
        if let Some(partition) = &data.sacrifice_piles {
            let actor = partition.next_player().or_rollback("partitioning player");
            return legality_work::rows(&partition.remaining[actor.index()])
                .iter()
                .any(|&object| {
                    BattlefieldPile::ALL
                        .into_iter()
                        .any(|pile| emit(Action::AssignBattlefieldPile { object, pile }))
                });
        }
        if let Some(piles) = &data.piles {
            if matches!(piles.partition, PilePartition::Battlefield { .. }) {
                if piles.step == PileStep::Choose {
                    return BattlefieldPile::PAIR
                        .into_iter()
                        .any(|pile| emit(Action::ChooseBattlefieldPile { pile }));
                }
                return piles.remaining.iter().any(|&object| {
                    BattlefieldPile::PAIR
                        .into_iter()
                        .any(|pile| emit(Action::AssignBattlefieldPile { object, pile }))
                });
            }
            if piles.step != PileStep::Partition {
                return piles
                    .labels()
                    .into_iter()
                    .any(|pile| emit(Action::ChooseLibraryPile { pile }));
            }
            return piles.remaining.iter().any(|&object| {
                piles
                    .labels()
                    .into_iter()
                    .any(|pile| emit(Action::AssignLibraryPile { object, pile }))
            });
        }
        let Some(choice) = data.keep_types.as_ref() else {
            return false;
        };
        self.keep_type_candidates(choice, proposed)
            .into_iter()
            .any(|object| emit(Action::KeepPermanentType { object }))
    }
    pub(super) fn remember_own_sacrifice(&mut self) {
        self.state.linked_choices.get_or_insert_default().sacrifice = Some(None);
    }
    pub(super) fn record_own_sacrifices(&mut self, events: &[ZoneChange]) {
        let Some(controller) = self.state.resolving.as_ref().map(|r| r.item.controller) else {
            return;
        };
        let Some(record) = self
            .state
            .linked_choices
            .as_mut()
            .and_then(|c| c.sacrifice.as_mut())
        else {
            return;
        };
        for e in events {
            if e.moved && e.sacrificed_by == Some(controller) {
                *record = Some(e.after);
            }
        }
    }
    pub(super) fn recover_another_permanent(&mut self, player: Player) -> bool {
        let Some(Some(excluded)) = self
            .state
            .linked_choices
            .as_mut()
            .and_then(|s| s.sacrifice.take())
        else {
            return false;
        };
        let candidates: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(id, o)| {
                o.zone == Zone::Graveyard
                    && o.owner == player
                    && o.is_card()
                    && self.matches_recovery_filter(crate::RecoveryFilter::Permanent, *id as CardId)
                    && self.object_ref(*id as CardId) != excluded
            })
            .map(|(id, _)| self.object_ref(id as CardId))
            .collect();
        if candidates.is_empty() {
            return false;
        }
        self.state.active_resolution_mut().milled = candidates.into();
        self.state.pending = Pending::RecoverMilled {
            player,
            filter: RecoveryFilter::Permanent,
        };
        true
    }
    fn record_hidden_exile(
        &mut self,
        object: ObjectRef,
        viewers: u8,
        hideaway_source: Option<ObjectRef>,
    ) -> &mut HiddenExile {
        let data = self.state.linked_choices.get_or_insert_default();
        let hidden = data.hidden.entry(object).or_insert_with(|| {
            data.last_public_exile_marker = data
                .last_public_exile_marker
                .checked_add(1)
                .capacity("face-down exile marker exhausted");
            HiddenExile {
                public_marker: data.last_public_exile_marker,
                pile: data.last_public_exile_marker,
                public_source: None,
                viewers: 0,
                hideaway_source,
            }
        });
        hidden.viewers |= viewers;
        hidden
    }
    pub(super) fn copy_face_down_exile_knowledge(&mut self, from: ObjectRef, to: ObjectRef) {
        if let Some(hidden) = self
            .state
            .linked_choices
            .as_ref()
            .and_then(|data| data.hidden.get(&from))
            .copied()
        {
            let row = self.record_hidden_exile(to, hidden.viewers, hidden.hideaway_source);
            row.public_source = hidden.public_source;
            row.pile = hidden.pile;
        }
    }
    /// Evaluate a proposed play with only this card turned face up (CR 406.3a).
    /// Restore its exact pile marker, viewers and link after querying legality.
    pub(super) fn with_exile_face_up<R>(
        &mut self,
        object: ObjectRef,
        query: impl FnOnce(&Game) -> R,
    ) -> R {
        let hidden = self
            .state
            .linked_choices
            .as_mut()
            .and_then(|choices| choices.hidden.remove(&object));
        let result = query(self);
        if let Some(hidden) = hidden {
            self.state
                .linked_choices
                .as_mut()
                .or_rollback("linked choice")
                .hidden
                .insert(object, hidden);
        }
        result
    }
    pub(super) fn reveal_hideaway_object(&mut self, object: ObjectRef) {
        if let Some(data) = self.state.linked_choices.as_mut() {
            data.hidden.remove(&object);
        }
    }
    pub(super) fn remember_linked_face_down_exile(
        &mut self,
        source: ObjectRef,
        origin: Option<u64>,
        object: ObjectRef,
    ) {
        self.record_linked_face_down_pile(object, 0, Some(source));
        self.link_exile_to_ability(source, origin, object);
    }
    pub(super) fn record_linked_face_down_pile(
        &mut self,
        object: ObjectRef,
        viewers: u8,
        source: Option<ObjectRef>,
    ) {
        self.record_hidden_exile(object, viewers, None)
            .public_source = source;
    }
    pub(super) fn face_down_exile_links(&self) -> Vec<FaceDownExileLinkView> {
        let mut links: Vec<_> = self
            .state
            .linked_choices
            .iter()
            .flat_map(|state| &state.hidden)
            .filter_map(|(&object, hidden)| {
                let source = hidden.public_source?;
                let card = &self.state.objects[object.card as usize];
                (card.zone == Zone::Exile && self.object_ref(object.card) == object).then_some(
                    FaceDownExileLinkView {
                        marker: hidden.public_marker,
                        source,
                        owner: card.owner,
                    },
                )
            })
            .collect();
        linear::order(&mut links, |r| u128::from(r.marker));
        links
    }
    pub(super) fn face_down_exile_counters(
        &self,
        viewer: Player,
    ) -> Vec<FaceDownExileCountersView> {
        let mut markers: Vec<_> = self
            .state
            .linked_choices
            .as_ref()
            .into_iter()
            .flat_map(|data| &data.hidden)
            .filter_map(|(&object, hidden)| {
                let card = &self.state.objects[object.card as usize];
                if card.zone != Zone::Exile || self.object_ref(object.card) != object {
                    return None;
                }
                let counters = self.counter_amounts(object.card);
                counters.has_any().then(|| FaceDownExileCountersView {
                    marker: hidden.public_marker,
                    object: self.can_view_hideaway(viewer, object).then_some(object),
                    owner: card.owner,
                    counters: counters.to_owned(),
                })
            })
            .collect();
        // Physical arena order can identify a card publicly known before a shuffle.
        linear::order(&mut markers, |r| u128::from(r.marker));
        markers
    }
    pub(super) fn face_down_exile_marker(&self, object: ObjectRef) -> Option<u64> {
        Some(self.hidden_exile(object)?.public_marker)
    }
    pub(super) fn unseen_exile_pile(&self, object: ObjectRef, viewers: u8) -> Option<u64> {
        let row = self.hidden_exile(object)?;
        (row.viewers & viewers == 0).then_some(row.pile)
    }
    /// Keep the hidden arrivals of one exile event in the same pile (CR 406.4).
    /// Its identity survives the departure of the first card.
    pub(super) fn group_face_down_exiles(&mut self, objects: impl IntoIterator<Item = ObjectRef>) {
        let Some(data) = self.state.linked_choices.as_mut() else {
            return;
        };
        let mut pile = None;
        for object in objects {
            if let Some(hidden) = data.hidden.get_mut(&object) {
                hidden.pile = *pile.get_or_insert(hidden.public_marker);
            }
        }
    }
    pub(super) fn group_face_down_exile_arrivals(&mut self, events: &[ZoneChange]) {
        self.group_face_down_exiles(
            events
                .iter()
                .filter(|event| event.was_card && event.moved && event.destination == Zone::Exile)
                .flat_map(ZoneChange::objects_after),
        );
    }
    pub(super) fn exiled_face_down(&self, object: ObjectRef) -> bool {
        self.hidden_exile(object).is_some()
    }
    pub(super) fn face_down_exile_identities(&self) -> linear::IdSet {
        let mut hidden = linear::IdSet::default();
        if let Some(choices) = &self.state.linked_choices {
            for &object in choices.hidden.keys() {
                legality_work::charge(1);
                hidden.insert(linear::identity(Some(object)));
            }
        }
        hidden
    }
    pub(super) fn can_view_hideaway(&self, viewer: Player, object: ObjectRef) -> bool {
        if self.outcome().is_some() && self.is_foretold(object) {
            return true;
        }
        self.hidden_exile(object)
            .is_none_or(|row| row.viewers & self.information_mask(viewer) != 0)
    }
    pub(super) fn remember_face_down_exile(
        &mut self,
        object: ObjectRef,
        mut viewers: u8,
        hideaway_source: Option<ObjectRef>,
    ) {
        // CR 702.75a grants the current controller access as the card is exiled.
        // CR 406.3 preserves access already granted for that exact exile object.
        if let Some(source) = hideaway_source
            && self.on_battlefield(source.card)
            && self.object_ref(source.card) == source
        {
            let controller = self.state.objects[source.card as usize].controller;
            viewers |= 1 << controller.index();
        }
        self.record_hidden_exile(object, viewers, hideaway_source);
    }
    pub(super) fn remember_hideaway_controller(&mut self, source: ObjectRef, player: Player) {
        if let Some(data) = self
            .state
            .linked_choices
            .as_mut()
            .filter(|data| !data.hidden.is_empty())
        {
            for link in &data.links {
                if link.source == source
                    && let Some(row) = data.hidden.get_mut(&link.exiled)
                    && row.hideaway_source == Some(source)
                {
                    row.viewers |= 1 << player.index();
                }
            }
        }
    }
    pub(super) fn has_coven(&self, player: Player) -> bool {
        ability_world::CharacteristicWorld::distinct_controlled_creature_powers(self, player) >= 3
    }
    pub(super) fn play_hideaway(&mut self, item: &SpellView) -> bool {
        let Some(source) = item.source else {
            return false;
        };
        let Some(data) = self.state.linked_choices.as_ref() else {
            return false;
        };
        let mut remaining = self.linked_exile_for_item(item);
        remaining.retain(|object| {
            data.hidden
                .get(object)
                .is_some_and(|row| row.hideaway_source == Some(source.object))
        });
        if remaining.is_empty() {
            return false;
        }
        self.offer_resolution_casts(ResolutionFreeCasts {
            allow_lands: true,
            ..ResolutionFreeCasts::new(item.controller, Zone::Exile, remaining, None)
        });
        true
    }
    pub(super) fn create_sized_tokens_for_linked_exile_owners(
        &mut self,
        item: &SpellView,
        token: Card,
    ) {
        let linked = self.linked_exile_for_item(item);
        let mut owners = 0u8;
        let mut size = 0u128;
        for object in linked {
            let exiled = &self.state.objects[object.card as usize];
            owners |= 1 << exiled.owner.index();
            size = size
                .checked_add(u128::from(exiled.card.fixed_mana_value()))
                .capacity("linked mana value exhausted");
        }
        if owners == 0 {
            return;
        }
        let _ = i128::try_from(size).capacity("linked token base size exhausted");
        let recipe = item
            .described_token(token)
            .with_sampled_size(copies::SampledTokenSize::new(size));
        let players: Vec<_> = [self.state.active, self.state.active.other()]
            .into_iter()
            .filter(|p| owners & (1 << p.index()) != 0)
            .collect();
        self.stage_simultaneous_copy_creation(&players, recipe);
    }
    pub(super) fn link_chosen_card_name(&mut self, item: &SpellView, name: crate::CardName) {
        let row = LinkedCardName {
            source: item.source.or_rollback("name choice source").object,
            definition: item.trigger_definition(),
            ability_origin: item.source_ability_origin,
            name,
        };
        let names = &mut self.state.linked_choices.get_or_insert_default().card_names;
        if !names.contains(&row) {
            names.push(row);
        }
    }

    pub(super) fn linked_card_names(&self, item: &SpellView) -> Vec<crate::CardName> {
        let Some(source) = item.source else {
            return Vec::new();
        };
        self.state
            .linked_choices
            .iter()
            .flat_map(|state| state.card_names.iter())
            .filter(|link| {
                link.source == source.object
                    && link.definition == item.trigger_definition()
                    && link.ability_origin == item.source_ability_origin
            })
            .map(|link| link.name)
            .collect()
    }

    pub(super) fn remember_linked_exile(&mut self, selected: &[CardId]) {
        let Some(item) = self.state.resolving.as_ref().map(|r| &r.item) else {
            return;
        };
        let Some(source) = item.source else { return };
        let origin = item.source_ability_origin;
        let cohort = item.linked_activation_cohort();
        for &id in selected {
            if self.state.objects[id as usize].zone == Zone::Exile {
                self.link_exile_with_cohort(source.object, origin, cohort, self.object_ref(id));
            }
        }
    }
    pub(super) fn random_linked_exile_to_battlefield(&mut self, item: &SpellView) {
        let mut shuffled = self.linked_exile_for_item(item);
        if shuffled.is_empty() {
            return;
        }
        self.state.rng.shuffle(&mut shuffled);
        let mut movement = self.entry_move(shuffled[0].card, Zone::Battlefield, true);
        movement.controller = item.controller;
        self.stage_entries(vec![movement], None);
    }
    pub(super) fn choose_linked_exile(&mut self, object: ObjectRef) {
        let Some(source) = self
            .state
            .resolving
            .as_ref()
            .and_then(|r| r.item.source)
            .map(|s| s.object)
        else {
            return;
        };
        assert!(
            self.resolution_linked_exile_candidates(source)
                .contains(&object)
        );
        if let Some(mode) = self
            .state
            .linked_choices
            .as_mut()
            .and_then(|state| state.linked_exile_mode.take())
        {
            self.finish_linked_exile_effect(mode, object);
            self.run_program();
            return;
        }
        let movement = self.entry_move(object.card, Zone::Hand, false);
        self.stage_entries(vec![movement], None);
        self.run_program();
    }
    pub(super) fn return_linked_exile(
        &mut self,
        item: &SpellView,
        destination: Zone,
        remember_count: bool,
        controller: Option<Player>,
        kinds: u16,
    ) {
        // A new copy effect acquires a new pair of linked abilities. The queued
        // packet retains its own acquisition identity after source departure.
        let linked = self.linked_exile_for_item(item);
        let moves = linked
            .iter()
            .filter_map(|object| {
                let card = &self.state.objects[object.card as usize];
                if destination == Zone::Battlefield
                    && (!card.is_card() || card.card.kind_mask() & kinds == 0)
                {
                    return None;
                }
                let mut movement = self.entry_move(object.card, destination, false);
                movement.controller = controller.unwrap_or(card.owner);
                Some(movement)
            })
            .collect();
        if remember_count {
            self.state.active_resolution_mut().moved_count = Some(0);
            self.stage_entries_remembering_moves(moves, destination);
        } else {
            self.stage_entries(moves, None);
        }
    }
    pub(super) fn prune_linked_exiles(&mut self) {
        self.prune_linked_evidence();
        let Some(data) = self.state.linked_choices.as_mut() else {
            return;
        };
        let objects = &self.state.objects;
        data.collected_exiles.retain(|collected| {
            let o = &objects[collected.object.card as usize];
            o.zone == Zone::Exile && o.generation == collected.object.generation
        });
        data.hidden.retain(|exiled, _| {
            let o = &objects[exiled.card as usize];
            o.zone == Zone::Exile && o.generation == exiled.generation
        });
        data.null_cast_links.retain(|link| {
            let o = &objects[link.exiled.card as usize];
            matches!(o.zone, Zone::Exile | Zone::Stack) && o.generation == link.exiled.generation
        });
        data.ability_exile_links.retain(|row| {
            let object = row.exile.exiled;
            let card = &objects[object.card as usize];
            card.zone == Zone::Exile && card.generation == object.generation
        });
        for links in [&mut data.links, &mut data.craft_links] {
            links.retain(|link| {
                let o = &objects[link.exiled.card as usize];
                o.zone == Zone::Exile && o.generation == link.exiled.generation
            });
        }
    }
}
