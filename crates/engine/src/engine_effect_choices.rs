//! Owned non-targeted effect choices and private resolution-cost payments.
use super::*;
use crate::cards::{DiscardCount, SacrificeValue, TransformationFilter};
use ability_world::CharacteristicWorld;
use std::collections::{BTreeMap, BTreeSet};

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ExileNameSearch {
    ExileMatches {
        owner: Player,
        name: &'static str,
        remember_exiles: bool,
        draw_for_hand: bool,
    },
    OwnLibraryToHand(Card),
    RegisteredMatch {
        owner: Player,
        name: crate::CardName,
        minimum_graveyard_types: u8,
    },
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum HandEntryFollowUp {
    None,
    Sacrifice,
    HasteAndSacrifice,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FilteredHandEntry {
    filter: crate::SearchFilter,
    follow_up: HandEntryFollowUp,
}
/// The chosen quantity and exact recipients survive interruptible draws.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PowerDifferenceView {
    pub recipients: Box<[ObjectRef]>,
    pub amount: i128,
    pub source: ObjectRef,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct VariableDiscardChoice {
    players: [bool; 2],
    finished: [bool; 2],
    /// A draw bonus requests per-player draws. Otherwise save the combined count.
    draw_bonus: Option<u16>,
    limit: Option<usize>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct RepeatedLifeChoice {
    payer: Player,
    remaining: u128,
    life: u16,
    excluded_sacrifice: Option<ObjectRef>,
}
/// The hand batch and all searches belong to one resolving instruction.
/// Keep exact arrivals in reverse order so each search consumes one, including
/// duplicate names. Only matching objects are indexed and no selections move
/// before the current batch closes.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct ExileSearch {
    pending: legality_work::Rows<ObjectRef>,
    by_name: BTreeMap<&'static str, BTreeSet<ObjectRef>>,
    remaining: BTreeSet<ObjectRef>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ExileSearch {
    fn charge_descent(&self) {
        // Both a lookup and the first step of an ordered traversal descend
        // the tree. A truncated menu must fund direct validation of its first row.
        legality_work::charge((usize::BITS - self.remaining.len().leading_zeros()) as usize);
    }

    fn offers(&self, object: ObjectRef) -> bool {
        self.charge_descent();
        self.remaining.contains(&object)
    }

    fn candidates(&self) -> impl Iterator<Item = ObjectRef> + '_ {
        self.charge_descent();
        self.remaining.iter().copied()
    }

    fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.by_name.len() * std::mem::size_of::<(&str, BTreeSet<ObjectRef>)>()
            + (self.pending.len()
                + self.remaining.len()
                + self.by_name.values().map(BTreeSet::len).sum::<usize>())
                * std::mem::size_of::<ObjectRef>()
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn printed_names(card: Card) -> impl Iterator<Item = &'static str> {
    let names = outside_names::names(card);
    names
        .into_iter()
        .flatten()
        .copied()
        .chain(names.is_none().then(|| card.name()))
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn search_name_keys(card: Card) -> impl Iterator<Item = &'static str> {
    printed_names(card).flat_map(linear::name_keys)
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn search_for_card_names(owner: Player, card: Card) -> Option<EffectChoiceKind> {
    let mut names = printed_names(card).filter_map(crate::CardName::from_name);
    Some(EffectChoiceKind::NamedSearch {
        owner,
        name: names.next()?,
        other_name: names.next(),
        maximum: None,
        draw_for_hand: false,
        hand_exile_token: None,
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct EffectChoice {
    variable_discard: Option<VariableDiscardChoice>,
    pub discarded: Option<Box<[ObjectRef]>>,
    pub kind: EffectChoiceKind,
    pub filter: SacrificeFilter,
    pub amount: u32,
    pub source: ObjectRef,
    pub required: [u32; 2],
    pub selected: [legality_work::Rows<ObjectRef>; 2],
    exile_search: Option<Box<ExileSearch>>,
    frozen_candidates: Option<Box<legality_work::Rows<ObjectRef>>>,
    pub skip_to: Option<usize>,
    pub greatest_value: [Option<i128>; 2],
    negative_power_totals: [i128; 2],
    pub discard_mana_value_life: Option<Player>,
    pub hand_defender: Option<CombatDefender>,
    pub entry_life_bonus: Option<(&'static str, u16)>,
    hand_entry_filter: Option<FilteredHandEntry>,
    pub equipment_recipient: Option<ObjectRef>,
    pub blight_copy_attacking: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SpellView {
    /// Keep a previously determined payer or chooser even on a copy
    /// with a different controller. Do not change who controls the effect.
    pub(super) fn player_set_for(&self, player: Player) -> PlayerSet {
        if player == self.controller {
            PlayerSet::Controller
        } else {
            PlayerSet::Opponent
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl EffectChoice {
    pub(super) fn has_exile_search(&self) -> bool {
        self.exile_search.is_some()
    }

    fn new(source: ObjectRef, kind: EffectChoiceKind, amount: u32) -> Self {
        Self {
            kind,
            amount,
            source,
            filter: SacrificeFilter::ANY,
            required: [0; 2],
            selected: Default::default(),
            exile_search: None,
            frozen_candidates: None,
            skip_to: None,
            variable_discard: None,
            discarded: None,
            greatest_value: [None; 2],
            negative_power_totals: [0; 2],
            discard_mana_value_life: None,
            hand_defender: None,
            entry_life_bonus: None,
            hand_entry_filter: None,
            equipment_recipient: None,
            blight_copy_attacking: false,
        }
    }

    fn for_item(item: &SpellView, kind: EffectChoiceKind, amount: u32) -> Self {
        let source = item
            .source
            .or_rollback("effect choice requires object source");
        Self::new(source.object, kind, amount)
    }

    pub fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + (self
                .selected
                .iter()
                .map(legality_work::Rows::len)
                .sum::<usize>()
                + self.discarded.as_ref().map_or(0, |rows| rows.len()))
                * std::mem::size_of::<ObjectRef>()
            + self.exile_search.as_deref().map_or(0, ExileSearch::bytes)
            + self.frozen_candidates.as_ref().map_or(0, |rows| {
                std::mem::size_of_val(&**rows) + rows.len() * std::mem::size_of::<ObjectRef>()
            })
    }
}
/// Per-decision index of previous, exact incarnations. Candidates are
/// always emitted in object order, independent of their index keys.
#[derive(Default)]
struct EffectPicks<'a> {
    selected: linear::IdSet,
    cohort: linear::IdSet,
    mana_values: linear::IdSet,
    names: std::collections::BTreeSet<&'static str>,
    owners: [usize; 2],
    controllers: [usize; 2],
    targets: [bool; 2],
    graveyard_exile_allowed: bool,
    graveyard_entry_prohibited: [std::cell::OnceCell<bool>; 4],
    library_search_prohibited: bool,
    sacrificed_creature_groups: u8,
    available_types: u16,
    prohibited_by_cause: bool,
    sacrifice_query: std::cell::OnceCell<Box<characteristic_query::CharacteristicQuery<'a>>>,
    spent: u64,
    power: i128,
    ordered_creature_query: Option<Box<characteristic_query::CharacteristicQuery<'a>>>,
}
fn artifact_group(kinds: u16) -> u8 {
    1 << u8::from(kinds & 16 != 0)
}

impl EffectPicks<'_> {
    fn contains(&self, object: ObjectRef) -> bool {
        self.selected.contains(linear::identity(Some(object)))
    }
    fn member(&self, object: ObjectRef) -> bool {
        self.cohort.contains(linear::identity(Some(object)))
    }
    fn shares_name(&self, name: &'static str) -> bool {
        linear::name_keys(name).any(|key| self.names.contains(key))
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn start_graveyard_source_return(&mut self, item: &SpellView) -> bool {
        let Some(source) = item.source.map(|source| source.object) else {
            return false;
        };
        if self.state.objects[source.card as usize].owner != item.controller
            || self
                .source_return_entry(source, Zone::Graveyard, false, None)
                .is_none()
        {
            return false;
        }
        let choice = EffectChoice::new(
            source,
            EffectChoiceKind::ReturnGraveyardSourceFaceUpOrDown,
            1,
        );
        self.state.active_resolution_mut().choice = Some(Box::new(choice));
        self.state.pending = Pending::EffectChoice {
            player: item.controller,
        };
        true
    }

    pub(super) fn finish_graveyard_source_return(&mut self, face_down: Option<bool>) {
        let resolution = self.state.active_resolution_mut();
        let choice = resolution
            .choice
            .take()
            .or_rollback("graveyard source return choice");
        let source = choice.source;
        let owner = resolution.item.controller;
        let Some(face_down) = face_down else {
            return;
        };
        let current = &self.state.objects[source.card as usize];
        if current.zone != Zone::Graveyard
            || current.owner != owner
            || self.object_ref(source.card) != source
        {
            return;
        }
        let entry = if face_down {
            self.face_down_entry(source, owner, manifest::FaceDownCause::OtherEffect, true)
        } else {
            self.source_return_entry(source, Zone::Graveyard, false, None)
        };
        if let Some(entry) = entry {
            self.stage_entries(vec![entry], None);
        }
    }

    pub(super) fn finish_power_difference_boost(&mut self) {
        let Some(effect) = self
            .state
            .resolving
            .as_mut()
            .and_then(|resolution| resolution.power_difference.take())
        else {
            return;
        };
        let recipients: Vec<_> = effect
            .recipients
            .iter()
            .copied()
            .filter(|recipient| {
                self.on_battlefield(recipient.card) && self.object_ref(recipient.card) == *recipient
            })
            .map(|recipient| recipient.card)
            .collect();
        for &id in &recipients {
            self.state.objects[id as usize].growth += Stats {
                power: effect.amount,
                toughness: effect.amount,
            };
        }
        self.grant_keyword_effects(&recipients, effect.source, Keywords::TRAMPLE);
    }
    pub(super) fn start_color_counter_choice(
        &mut self,
        color: crate::cards::ChoiceColor,
        subtype: &'static str,
    ) {
        let r = self.state.active_resolution();
        let sequence = r.color_sequence.as_ref().or_rollback("color sequence");
        let player = sequence.player;
        let mut required = [0; 2];
        required[player.index()] = sequence.selected.len() as u32 + 1;
        let mut selected = [Vec::new(), Vec::new()];
        selected[player.index()] = sequence
            .selected
            .iter()
            .map(|(_, object)| *object)
            .collect();
        let source = r
            .item
            .source
            .or_rollback("object-backed color choice")
            .object;
        self.state.active_resolution_mut().choice = Some(Box::new(EffectChoice {
            required,
            selected: selected.map(Into::into),
            ..EffectChoice::new(source, EffectChoiceKind::ColorCounter { color, subtype }, 1)
        }));
        self.state.pending = Pending::EffectChoice { player };
    }
    pub(super) fn start_ward_discard_choice(&mut self, item: &SpellView, payer: Player) {
        let mut required = [0; 2];
        required[payer.index()] = 1;
        self.state.active_resolution_mut().choice = Some(Box::new(EffectChoice {
            required,
            ..EffectChoice::for_item(item, EffectChoiceKind::Discard, 1)
        }));
    }
    pub(super) fn start_resolution_counter_payment(
        &mut self,
        item: &SpellView,
        kind: EffectChoiceKind,
        unpaid_skip: Option<usize>,
    ) -> bool {
        let bearer_kinds = kind
            .resolution_counter_kinds()
            .or_rollback("counter payment kind");
        let resolution = self.state.active_resolution();
        let skip_to = unpaid_skip.map(|skip| {
            let end = resolution
                .pc
                .checked_add(skip)
                .or_rollback("program offset");
            assert!(end <= resolution.program.len());
            end
        });
        if !self.visit_resolution_counter_payments(item.controller, bearer_kinds, &mut |_| true) {
            if let Some(end) = skip_to {
                self.state.active_resolution_mut().pc = end;
            }
            return false;
        }
        let mut required = [0; 2];
        required[item.controller.index()] = 1;
        self.state.active_resolution_mut().choice = Some(Box::new(EffectChoice {
            filter: Self::creature_counter_spec(1).filter,
            required,
            skip_to,
            ..EffectChoice::for_item(item, kind, 1)
        }));
        self.state.pending = Pending::EffectChoice {
            player: item.controller,
        };
        true
    }
    pub(super) fn start_keep_types_then_sacrifice(
        &mut self,
        item: &SpellView,
        by_controller: bool,
        include_lands: bool,
    ) -> bool {
        let query = self.characteristic_query();
        let filter = SacrificeFilter {
            nonland: !include_lands,
            ..SacrificeFilter::ANY
        };
        let mut available = [0; 2];
        for (index, object) in self.state.objects.iter().enumerate() {
            let card = index as CardId;
            if self.on_battlefield(card) {
                let kinds = query.kinds(card);
                if filter.matches_kinds_and_token(kinds, object.is_token()) {
                    available[object.controller.index()] |= kinds & (16 | 1 | 32 | 64);
                }
            }
        }
        self.start_effect_choice(
            item,
            EffectChoiceKind::KeepNonlandTypesThenSacrifice {
                by_controller,
                available,
            },
            PlayerSet::Each,
            filter,
            1,
            None,
        )
    }

    fn effect_picks(&self, choice: &EffectChoice, player: Player) -> EffectPicks<'_> {
        use EffectChoiceKind as K;
        if choice.exile_search.is_some() {
            // The ordered index already excludes every selected object.
            return EffectPicks::default();
        }
        let chosen = &choice.selected[player.index()];
        let mut picks = EffectPicks {
            selected: linear::IdSet::objects(chosen),
            available_types: match choice.kind {
                K::SacrificeDistinctCardTypes(slots) | K::ReturnGraveyardTypesToHand(slots) => {
                    self.available_distinct_types(chosen, slots)
                }
                _ => 0,
            },
            prohibited_by_cause: discard_events::is_discard_or_sacrifice(choice.kind)
                && self.resolution_discard_or_sacrifice_prohibited(player),
            power: choice.negative_power_totals[player.index()],
            ordered_creature_query: matches!(
                choice.kind,
                K::KeepCreaturesWithinTotalPower(_)
                    | K::KeepUpToCreaturesThenSacrificeOthers { .. }
            )
            .then(|| Box::new(self.characteristic_query().with_stat_provider_index())),
            graveyard_exile_allowed: choice.kind == K::ExileFromHandGraveyardOrControlledPermanent
                && !self.graveyard_exiles_prohibited(),
            library_search_prohibited: match choice.kind.payment_kind() {
                K::NamedSearch { owner, .. } | K::CoverUpSearch { owner, .. } => {
                    self.resolution_library_search_prohibited(player, owner)
                }
                _ => false,
            },
            ..EffectPicks::default()
        };
        for r in chosen {
            let o = &self.state.objects[r.card as usize];
            picks.owners[o.owner.index()] += 1;
            picks.controllers[o.controller.index()] += 1;
            match choice.kind {
                K::SacrificeArtifactAndNonartifactCreatures => {
                    picks.sacrificed_creature_groups |= artifact_group(self.current_kinds(r.card));
                }
                K::KeepCreaturesWithinTotalPower(_) => {
                    let query = picks
                        .ordered_creature_query
                        .as_deref()
                        .or_rollback("creature power choice query");
                    picks.power = picks
                        .power
                        .checked_add(query.stats(r.card).power.max(0))
                        .capacity("combined creature power exhausted")
                }
                K::ReturnDistinctManaValuesToHand => {
                    picks
                        .mana_values
                        .insert(u128::from(self.object_mana_value(r.card)));
                }
                K::CopyDifferentNamedPermanents | K::ReturnDifferentNamedPermanents => picks
                    .names
                    .extend(linear::name_keys(self.object_name(r.card))),
                _ if matches!(choice.kind.payment_kind(), K::GraveyardCreatures { .. }) => {
                    picks.spent = picks.spent.saturating_add(o.card.fixed_mana_value())
                }
                _ => {}
            }
        }
        if let Some(resolution) = &self.state.resolving {
            let item = &resolution.item;
            let cohort: Option<&[ObjectRef]> = match choice.kind {
                K::OrderOwnGraveyardTargetsOnTop | K::OrderOwnGraveyardTargetsOnBottom => {
                    // Forever Young can bind an entire graveyard. Recheck each
                    // binding once, then keep the normal card order for suggestions.
                    let targets = legality_work::rows(&item.targets);
                    legality_work::relation_reads(targets.len());
                    for &bound in targets {
                        if let Some(object) = bound.object
                            && self.valid_library_target(item, bound)
                        {
                            picks.cohort.insert(linear::identity(Some(object)));
                        }
                    }
                    None
                }
                K::ReturnUnchosenGraveyardTargetsToHand { group } => {
                    for target in self.graveyard_return_targets_in_group(item, Some(group)) {
                        picks.cohort.insert(linear::identity(Some(target)));
                    }
                    None
                }
                K::GraveyardTargetForHand | K::TargetGraveyardPermanentToBattlefield { .. } => {
                    for target in self.graveyard_return_targets(item) {
                        picks.cohort.insert(linear::identity(Some(target)));
                    }
                    None
                }
                _ if matches!(choice.kind.payment_kind(), K::LandCards { .. }) => {
                    for owner in [Player::P0, Player::P1] {
                        picks.targets[owner.index()] =
                            self.land_selection_owner_matches(player, owner);
                    }
                    None
                }
                K::ReturnTargetPlayersCreatures | K::ExileTargetPlayersGreatestPowerCreature => {
                    for target in self.program_players(PlayerSet::Targeted, item) {
                        picks.targets[target.index()] = true;
                    }
                    None
                }
                K::ReturnCombatDamageContributor | K::ExileBlockingOpponentLinked(_) => {
                    if let Some(event) = &item.event_object
                        && matches!(
                            (choice.kind, &event.facts),
                            (
                                K::ReturnCombatDamageContributor,
                                EventObjectFacts::CombatDamageCohort { .. }
                            ) | (
                                K::ExileBlockingOpponentLinked(_),
                                EventObjectFacts::BlockingOpponents
                            )
                        )
                    {
                        if choice.kind == K::ReturnCombatDamageContributor {
                            picks.cohort.insert(linear::identity(Some(event.object)));
                        }
                        if let Some(sources) = &event.semantic_objects {
                            for &source in sources.iter() {
                                if let DamageSourceRef::Object(object) = source {
                                    picks.cohort.insert(linear::identity(Some(object)));
                                }
                            }
                        }
                    }
                    None
                }
                K::SacrificeDeclaredCombatants => {
                    picks.cohort = linear::IdSet::objects(&self.state.attacked_this_turn);
                    for &object in self.declared_blockers_this_turn() {
                        picks.cohort.insert(linear::identity(Some(object)));
                    }
                    None
                }
                K::SacrificeCurrentAttacker => {
                    let attackers = legality_work::rows(&self.state.attackers);
                    legality_work::relation_reads(attackers.len());
                    for attacker in attackers {
                        let object = self.object_ref(attacker.card);
                        picks.cohort.insert(linear::identity(Some(object)));
                    }
                    None
                }
                K::SacrificeBlockingEventAttacker => {
                    if let Some(attacker) = item.entering_object
                        && self.object_ref(attacker.card) == attacker
                    {
                        for &(blocker, attacking) in &self.state.blocks {
                            if attacking == attacker.card {
                                picks
                                    .cohort
                                    .insert(linear::identity(Some(self.object_ref(blocker))));
                            }
                        }
                    }
                    None
                }
                K::ExcludeExiledCardFromCast { .. }
                | K::ReturnRememberedExileToLibrary
                | K::DeployAnyRememberedExiles { .. }
                | K::DeployRememberedExileUnderChooser => Some(&resolution.milled),
                K::RememberedEntrantCounter(_)
                | K::EnteringAuraRecipient { .. }
                | K::CopyCastSpellToOtherCreature
                | K::CopyCastSpellToEachOtherCreature
                | K::ReturnRememberedCreature
                | K::ReturnDiscardedByManaValue { .. } => resolution
                    .remembered_objects
                    .as_ref()
                    .map(|rows| rows.as_slice()),
                K::ReturnManifestGraveyardToHand => item
                    .manifest_event
                    .as_ref()
                    .filter(|e| e.player == player)
                    .map(|e| e.graveyard_cards.as_slice()),
                K::ExileDiscardBatchForCast => {
                    item.event_object.as_ref().and_then(|e| match &e.facts {
                        EventObjectFacts::DiscardGraveyardArrivals(arrivals) => Some(&arrivals[..]),
                        _ => None,
                    })
                }
                K::CountersOnTarget { group, .. }
                | K::DamageAmongTargetGroup { group, .. }
                | K::SacrificeAmongTargetGroup(group) => {
                    for bound in legality_work::rows(&item.targets) {
                        if bound.group == group
                            && let Some(object) = bound.object
                            && (bound.target == Target::Card(object.card)
                                || matches!(choice.kind, K::SacrificeAmongTargetGroup(_)))
                        {
                            picks.cohort.insert(linear::identity(Some(object)));
                        }
                    }
                    None
                }
                K::DeployRevealedSearchResult { .. } => {
                    for r in self.revealed_search_cards() {
                        picks.cohort.insert(linear::identity(Some(r)));
                    }
                    None
                }
                _ if choice.kind.payment_kind() == K::CopyExiledTriggerCreature => item
                    .exiled_trigger_cards
                    .as_ref()
                    .map(|rows| rows.as_slice()),
                _ if matches!(choice.kind.payment_kind(), K::DiscardedLand { .. }) => {
                    choice.discarded.as_deref()
                }
                _ => None,
            };
            if let Some(rows) = cohort {
                picks.cohort = linear::IdSet::objects(rows);
            }
        }
        picks
    }

    pub(super) fn effect_candidates<'a>(
        &'a self,
        choice: &'a EffectChoice,
        player: Player,
    ) -> impl Iterator<Item = ObjectRef> + 'a {
        let picks = self.effect_picks(choice, player);
        let (arena_len, remembered) = match choice.kind {
            EffectChoiceKind::DeployRememberedExileUnderChooser
            | EffectChoiceKind::DeployAnyRememberedExiles { .. } => {
                (0, self.state.active_resolution().milled.as_slice())
            }
            EffectChoiceKind::CopyCastSpellToEachOtherCreature
            | EffectChoiceKind::EnteringAuraRecipient { .. } => (
                0,
                self.state
                    .active_resolution()
                    .remembered_objects
                    .as_deref()
                    .map_or(&[][..], |rows| rows.as_slice()),
            ),
            _ if choice.frozen_candidates.is_some() || choice.exile_search.is_some() => {
                (0, &[][..])
            }
            _ => (self.state.objects.len(), &[][..]),
        };
        (0..arena_len)
            .map(|id| self.object_ref(id as CardId))
            .chain(remembered.iter().copied())
            .filter(move |&object| {
                self.indexed_effect_candidate(choice, player, object, true, &picks)
            })
            .chain(
                choice
                    .exile_search
                    .iter()
                    .flat_map(|search| search.candidates())
                    .filter(|&object| {
                        legality_work::charge(1);
                        self.object_ref(object.card) == object
                    }),
            )
            .chain(
                choice
                    .frozen_candidates
                    .iter()
                    .flat_map(|rows| (0..rows.len()).filter_map(|index| rows.get(index).copied()))
                    .filter(|&object| {
                        self.on_battlefield(object.card) && self.object_ref(object.card) == object
                    }),
            )
    }
    pub(super) fn effect_choice_candidate(
        &self,
        choice: &EffectChoice,
        player: Player,
        object: ObjectRef,
    ) -> bool {
        self.effect_choice_candidate_inner(choice, player, object, true)
    }

    fn effect_choice_candidate_inner(
        &self,
        choice: &EffectChoice,
        player: Player,
        object: ObjectRef,
        enforce_sacrifice_prohibition: bool,
    ) -> bool {
        self.indexed_effect_candidate(
            choice,
            player,
            object,
            enforce_sacrifice_prohibition,
            &self.effect_picks(choice, player),
        )
    }

    fn indexed_effect_candidate<'a>(
        &'a self,
        choice: &EffectChoice,
        player: Player,
        object: ObjectRef,
        enforce_sacrifice_prohibition: bool,
        picks: &EffectPicks<'a>,
    ) -> bool {
        if let Some(search) = &choice.exile_search {
            return search.offers(object) && self.object_ref(object.card) == object;
        }
        if let Some(candidates) = &choice.frozen_candidates {
            return self.on_battlefield(object.card)
                && self.object_ref(object.card) == object
                && candidates
                    .search_ordered_key(&object.card, |candidate| candidate.card)
                    .is_ok_and(|index| candidates.get(index) == Some(&object));
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::KeepGraveyardCardsThenExileOthers
                | EffectChoiceKind::ChooseCreatureForOpponentToControl
        ) {
            let Some(candidate) = self.state.objects.get(object.card as usize) else {
                return false;
            };
            if self.object_ref(object.card) != object || picks.contains(object) {
                return false;
            }
            return match choice.kind {
                EffectChoiceKind::KeepGraveyardCardsThenExileOthers => {
                    candidate.zone == Zone::Graveyard
                        && candidate.owner == player
                        && candidate.is_card()
                }
                EffectChoiceKind::ChooseCreatureForOpponentToControl => {
                    candidate.zone == Zone::Battlefield
                        && candidate.controller == player
                        && self.is_creature(object.card)
                }
                _ => unreachable!(),
            };
        }
        if picks.prohibited_by_cause {
            return false;
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::ExcludeExiledCardFromCast { .. }
                | EffectChoiceKind::ReturnRememberedExileToLibrary
                | EffectChoiceKind::DeployRememberedExileUnderChooser
                | EffectChoiceKind::DeployAnyRememberedExiles { .. }
        ) {
            let Some(resolution) = self.state.resolving.as_ref() else {
                return false;
            };
            let card = &self.state.objects[object.card as usize];
            return card.zone == Zone::Exile
                && self.object_ref(object.card) == object
                && picks.member(object)
                && !picks.contains(object)
                && if matches!(
                    choice.kind,
                    EffectChoiceKind::ExcludeExiledCardFromCast { .. }
                ) {
                    player == resolution.item.controller.other() && !card.card.is_land()
                } else if let EffectChoiceKind::DeployAnyRememberedExiles { kinds } = choice.kind {
                    card.is_card()
                        && !self.exiled_face_down(object)
                        && self.current_kinds(object.card) & kinds != 0
                        && self.matches_recovery_filter(
                            crate::cards::RecoveryFilter::Permanent,
                            object.card,
                        )
                } else {
                    card.is_card() && !self.exiled_face_down(object)
                };
        }
        if let EffectChoiceKind::ExileControlledUntilSourceLeaves {
            excluded_subtype: Some(subtype),
        } = choice.kind
            && self.has_subtype(object.card, subtype)
        {
            return false;
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::CopyRememberedExileCastFree { .. }
                | EffectChoiceKind::CopyRememberedExileCastFreeRepeated { .. }
        ) {
            return player
                == match self.state.resolving.as_ref() {
                    Some(value) => value,
                    None => return false,
                }
                .item
                .controller
                && self.remembered_exile_copy_candidate(object, choice.kind);
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::ReturnTargetPlayersCreatures
                | EffectChoiceKind::ExileTargetPlayersGreatestPowerCreature
        ) {
            let item = &match self.state.resolving.as_ref() {
                Some(value) => value,
                None => return false,
            }
            .item;
            return player == item.controller
                && self.object_ref(object.card) == object
                && self.on_battlefield(object.card)
                && self.is_creature(object.card)
                && picks.targets[self.state.objects[object.card as usize].controller.index()]
                && (choice.kind != EffectChoiceKind::ExileTargetPlayersGreatestPowerCreature
                    || choice.greatest_value[player.index()]
                        == Some(self.stats(object.card).power))
                && !picks.contains(object);
        }
        if choice.kind == EffectChoiceKind::CopyCastSpellToOtherCreature {
            return player == self.state.active_resolution().item.controller
                && picks.member(object);
        }
        if choice.kind == EffectChoiceKind::CopyCastSpellToEachOtherCreature {
            return choice.required[player.index()] != 0
                && !picks.contains(object)
                && picks.member(object);
        }
        if choice.kind == EffectChoiceKind::ReturnGreatestManaValueNonlandToHand {
            return self.on_battlefield(object.card)
                && self.object_ref(object.card) == object
                && self.state.objects[object.card as usize].controller == player
                && self.current_kinds(object.card) & 2 == 0
                && choice.greatest_value[player.index()]
                    == Some(i128::from(self.object_mana_value(object.card)))
                && !picks.contains(object);
        }
        if choice.kind == EffectChoiceKind::CopyOtherControlledCastTarget {
            let item = &match self.state.resolving.as_ref() {
                Some(value) => value,
                None => return false,
            }
            .item;
            return item.controller == player && self.is_other_controlled_cast_target(item, object);
        }
        if matches!(choice.kind, EffectChoiceKind::UnattachEquipmentTapBearer(_)) {
            return self.on_battlefield(object.card)
                && self.object_ref(object.card) == object
                && self.has_subtype(object.card, "Equipment")
                && self.state.objects[object.card as usize]
                    .attached_to
                    .is_some_and(|bearer| {
                        self.on_battlefield(bearer.card)
                            && self.object_ref(bearer.card) == bearer
                            && self.is_creature(bearer.card)
                            && self.state.objects[bearer.card as usize].controller == player
                    });
        }
        if let EffectChoiceKind::CopyControlledNonlegendaryPermanent { kinds } = choice.kind {
            let id = object.card;
            return self.on_battlefield(id)
                && self.object_ref(id) == object
                && self.state.objects[id as usize].controller == player
                && self.current_kinds(id) & kinds != 0
                && !CharacteristicWorld::legendary(self, id);
        }
        if choice.kind == EffectChoiceKind::KeepSharedCreatureTypes {
            return self.keep_shared_type_candidate(choice, object);
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::ReturnCombatDamageContributor
                | EffectChoiceKind::ExileBlockingOpponentLinked(_)
        ) {
            let item = &match self.state.resolving.as_ref() {
                Some(value) => value,
                None => return false,
            }
            .item;
            return item.controller == player
                && self.on_battlefield(object.card)
                && self.object_ref(object.card) == object
                && picks.member(object);
        }
        if let EffectChoiceKind::TransformAnyControlledWithSubtypes(subtypes) = choice.kind {
            return self.on_battlefield(object.card)
                && self.object_ref(object.card) == object
                && self.state.objects[object.card as usize].controller == player
                && subtypes
                    .iter()
                    .all(|subtype| self.has_subtype(object.card, subtype))
                && !picks.contains(object);
        }
        if let EffectChoiceKind::TransformPermanent(filter)
        | EffectChoiceKind::OrderTransformations(filter) = choice.kind
        {
            let item = &match self.state.resolving.as_ref() {
                Some(value) => value,
                None => return false,
            }
            .item;
            return self.transformation_candidate(item, object, filter)
                && match choice.kind {
                    EffectChoiceKind::TransformPermanent(_) => item.controller == player,
                    _ => {
                        self.state.objects[object.card as usize].controller == player
                            && !picks.contains(object)
                    }
                };
        }
        if let EffectChoiceKind::AttemptTransformPermanent(filter) = choice.kind {
            let item = &match self.state.resolving.as_ref() {
                Some(value) => value,
                None => return false,
            }
            .item;
            return item.controller == player
                && self.transformation_filter_matches(item, object, filter);
        }
        if let EffectChoiceKind::GrowEquippedOrControlledNamedByHand(name) = choice.kind {
            let item = &match self.state.resolving.as_ref() {
                Some(value) => value,
                None => return false,
            }
            .item;
            return item.controller == player
                && self.on_battlefield(object.card)
                && self.object_ref(object.card) == object
                && self.is_creature(object.card)
                && (self.attached_subject(item) == Some(object.card)
                    || self.state.objects[object.card as usize].controller == player
                        && crate::card_names::same_name(self.object_name(object.card), name));
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::Cipher { .. } | EffectChoiceKind::DrawChosenCreatureToxic
        ) {
            return self.on_battlefield(object.card)
                && self.object_ref(object.card) == object
                && self.state.objects[object.card as usize].controller == player
                && self.is_creature(object.card);
        }
        if choice.kind == EffectChoiceKind::TurnControlledCreatureFaceUp {
            let card = &self.state.objects[object.card as usize];
            return card.zone == Zone::Battlefield
                && card.controller == player
                && self.object_ref(object.card) == object
                && self.is_face_down(object)
                && self.is_creature(object.card)
                && !manifest::face_up_prohibited(self, object);
        }
        if choice.kind == EffectChoiceKind::CloakFromHand {
            let card = &self.state.objects[object.card as usize];
            return card.zone == Zone::Hand
                && card.owner == player
                && card.is_card()
                && self.object_ref(object.card) == object
                && choice.selected[player.index()].is_empty();
        }
        if let EffectChoiceKind::SaddleRider(effect) = choice.kind {
            return !picks.contains(object)
                && self.saddle_rider_candidate(choice.source, player, object, effect);
        }
        if let Some(bearer_kinds) = choice.kind.resolution_counter_kinds() {
            return self.resolution_counter_candidate(player, object, bearer_kinds)
                && self.counter_amounts(object.card).has_any();
        }
        if matches!(
            choice.kind.payment_kind(),
            EffectChoiceKind::TargetAttackingReturn { .. }
        ) {
            return false;
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::SacrificeBlockingEventAttacker
                | EffectChoiceKind::SacrificeDeclaredCombatants
                | EffectChoiceKind::SacrificeCurrentAttacker
        ) && !picks.member(object)
        {
            return false;
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::SacrificeCurrentCombatant
                | EffectChoiceKind::SacrificeCurrentAttacker
        ) && ability_evaluation::attacker(self, object.card).is_none()
            && !ability_evaluation::blocking(self, object.card)
        {
            return false;
        }
        if choice.kind == EffectChoiceKind::SacrificeCombatDamageDealer
            && self.live_combat_damage_dealer(
                &match self.state.resolving.as_ref() {
                    Some(value) => value,
                    None => return false,
                }
                .item,
            ) != Some(object.card)
        {
            return false;
        }
        let excluded = match choice.kind {
            EffectChoiceKind::SacrificeExceptAttackingAttachment => {
                match self.state.resolving.as_ref() {
                    Some(value) => value,
                    None => return false,
                }
                .item
                .attachment_trigger
                .as_ref()
                .map(|event| event.recipient)
            }
            EffectChoiceKind::SacrificeExceptSourceAttachment => self
                .attached_permanent(
                    &match self.state.resolving.as_ref() {
                        Some(value) => value,
                        None => return false,
                    }
                    .item,
                )
                .map(|id| self.object_ref(id)),
            _ => None,
        };
        if excluded == Some(object) {
            return false;
        }
        let o = &self.state.objects[object.card as usize];
        if choice.kind == EffectChoiceKind::ReturnTappedPermanentToHand && !o.tapped {
            return false;
        }
        if let EffectChoiceKind::PhaseOutControlledPermanents { kinds, maximum } = choice.kind {
            let selected = &choice.selected[player.index()];
            return self.on_battlefield(object.card)
                && o.controller == player
                && self.object_ref(object.card) == object
                && self.current_kinds(object.card) & kinds != 0
                && selected.len() < maximum as usize
                && !picks.contains(object);
        }
        if let EffectChoiceKind::KeepNonlandTypesThenSacrifice {
            by_controller,
            available,
        } = choice.kind
        {
            if !self.on_battlefield(object.card) || self.object_ref(object.card) != object {
                return false;
            }
            // Each slot is mandatory. A multitype permanent can fill several
            // slots, including two consecutive choices of the very same object.
            let first = if by_controller {
                player
            } else {
                self.state.active
            };
            let next = [first, first.other()]
                .into_iter()
                .filter(|&owner| by_controller || owner == player)
                .flat_map(|owner| {
                    [16u16, 1, 32, 64]
                        .into_iter()
                        .filter(move |kind| available[owner.index()] & kind != 0)
                        .map(move |kind| (owner, kind))
                })
                .nth(choice.selected[player.index()].len());
            let kinds = self.current_kinds(object.card);
            return next.is_some_and(|(owner, kind)| {
                o.controller == owner
                    && kinds & kind != 0
                    && choice.filter.matches_kinds_and_token(kinds, o.is_token())
            });
        }
        if let EffectChoiceKind::KeepOneOfKindsThenSacrificeOthers(kinds) = choice.kind {
            return self.on_battlefield(object.card)
                && o.controller == player
                && self.object_ref(object.card) == object
                && self.current_kinds(object.card) & kinds != 0
                && choice.selected[player.index()].is_empty();
        }
        if choice.kind == EffectChoiceKind::KeepNonlandThenReturnOthers {
            return self.on_battlefield(object.card)
                && o.controller == player
                && self.object_ref(object.card) == object
                && self.current_kinds(object.card) & 2 == 0
                && choice.selected[player.index()].is_empty();
        }
        if choice.kind == EffectChoiceKind::DestroyNonbasicLandsForEachPlayer {
            return self.nonbasic_land_choice(object)
                && picks.controllers[o.controller.index()] == 0;
        }
        if choice.kind.ordered_permanent_choice() {
            return self.ordered_permanent_candidate(choice, player, object, picks);
        }
        if choice.kind.chooses_one_creature_per_controller() {
            return self.object_ref(object.card) == object
                && self.creature_survives_sweep(object.card, choice.kind)
                && picks.controllers[o.controller.index()] == 0;
        }
        if let EffectChoiceKind::ReturnAttachmentRecipient { attachment } = choice.kind {
            return choice.selected[player.index()].is_empty()
                && self.returned_attachment_recipient(attachment, object, player);
        }
        if choice.kind == EffectChoiceKind::EquipmentRecipient {
            return o.controller == player
                && choice.selected[player.index()].is_empty()
                && self.equipment_can_attach(choice.source, object);
        }
        if choice.kind == EffectChoiceKind::RememberedEquipmentRecipient {
            return choice.selected[player.index()].is_empty()
                && self.remembered_equipment_recipient(player, object);
        }
        if let EffectChoiceKind::EnteringAuraRecipient { aura } = choice.kind {
            return choice.selected[player.index()].is_empty()
                && self.state.active_resolution().item.controller == player
                && picks.member(object)
                && self.can_move_exact_source_aura(aura, object);
        }
        if let EffectChoiceKind::ControlledAttachmentRecipient(subtype) = choice.kind {
            return self.on_battlefield(object.card)
                && self.object_ref(object.card) == object
                && o.controller == player
                && self.has_subtype(object.card, subtype)
                && choice.selected[player.index()].is_empty();
        }
        if let EffectChoiceKind::ReflexiveEquipmentRecipient { subtype } = choice.kind {
            return self.on_battlefield(object.card)
                && o.controller == player
                && choice.selected[player.index()].is_empty()
                && self.has_subtype(object.card, subtype)
                && self
                    .reflexive_equipment_for(
                        &match self.state.resolving.as_ref() {
                            Some(value) => value,
                            None => return false,
                        }
                        .item,
                        object,
                    )
                    .next()
                    .is_some();
        }
        if let EffectChoiceKind::AttachedEquipmentToDestroy { recipient } = choice.kind {
            return choice.selected[player.index()].is_empty()
                && self.state.resolving.as_ref().is_some_and(|resolution| {
                    self.equipment_attached_to_target(&resolution.item, recipient, object)
                });
        }
        if matches!(choice.kind, EffectChoiceKind::LinkedCreature { .. }) {
            return o.controller != player
                && self.on_battlefield(object.card)
                && self.object_ref(object.card) == object
                && self.is_creature(object.card)
                && choice.selected[player.index()].is_empty();
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::Blight(_) | EffectChoiceKind::BlightCost(_)
        ) {
            return o.zone == Zone::Battlefield
                && o.controller == player
                && self.object_ref(object.card) == object
                && self.is_creature(object.card)
                && !picks.contains(object)
                && (matches!(
                    choice.kind,
                    EffectChoiceKind::Blight(_) | EffectChoiceKind::BlightCost(0)
                ) || !replacements::counter_kind_prohibited(
                    self,
                    object,
                    CounterKind::MinusOne,
                ));
        }
        if let EffectChoiceKind::ColorCounter { color, subtype } = choice.kind {
            return self.color_counter_candidate(player, color, subtype, object);
        }
        if let EffectChoiceKind::CounterDistribution { filter, .. } = choice.kind {
            return self.object_ref(object.card) == object
                && self.battlefield_filter_matches(filter, player, object.card);
        }
        if let EffectChoiceKind::CounterDistributionForPlayer {
            player: subject,
            filters,
            ..
        } = choice.kind
        {
            return self.object_ref(object.card) == object
                && self.on_battlefield(object.card)
                && filters
                    .iter()
                    .any(|&filter| self.battlefield_filter_matches(filter, subject, object.card));
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::DeployRevealedSearchResult { .. }
        ) {
            return !picks.contains(object) && picks.member(object);
        }
        if matches!(choice.kind, EffectChoiceKind::RememberedEntrantCounter(_)) {
            return self.on_battlefield(object.card)
                && self.object_ref(object.card) == object
                && self
                    .state
                    .resolving
                    .as_ref()
                    .is_some_and(|resolution| resolution.item.controller == player)
                && picks.member(object);
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::CountersOnTarget { .. }
                | EffectChoiceKind::DamageAmongTargetGroup { .. }
        ) {
            // Resolution has already discarded illegal targets. This choice
            // follows those exact permanents through any earlier instructions.
            return o.zone == Zone::Battlefield
                && self.object_ref(object.card) == object
                && !picks.contains(object)
                && picks.member(object);
        }
        if matches!(choice.kind, EffectChoiceKind::SacrificeAmongTargetGroup(_))
            && !picks.member(object)
        {
            return false;
        }
        if choice.kind == EffectChoiceKind::ReturnCraftedCreatureAttacking {
            return choice.selected[player.index()].is_empty()
                && self.crafted_exiled_creature(choice.source, object);
        }
        if choice.kind == EffectChoiceKind::ExileFaceUpDisguiseCreatures {
            return !picks.contains(object) && self.face_up_disguise_creature(player, object);
        }
        if choice.kind == EffectChoiceKind::TransferSuspectToEventCreature {
            let item = &match self.state.resolving.as_ref() {
                Some(value) => value,
                None => return false,
            }
            .item;
            return player == item.controller
                && choice.selected[player.index()].is_empty()
                && self.can_transfer_suspect(item, object);
        }
        if choice.kind.payment_kind() == EffectChoiceKind::CopyExiledTriggerCreature {
            return o.zone == Zone::Exile
                && o.is_card()
                && self.object_ref(object.card) == object
                && self.current_kinds(object.card) & 1 != 0
                && picks.member(object)
                && !picks.contains(object);
        }
        if choice.kind.payment_kind() == EffectChoiceKind::CoverUpGraveyardCard {
            return o.zone == Zone::Graveyard
                && o.owner != player
                && o.is_card()
                && self.object_ref(object.card) == object
                && !picks.contains(object);
        }
        if let EffectChoiceKind::NamedSearch {
            owner,
            name,
            other_name,
            maximum,
            ..
        } = choice.kind.payment_kind()
        {
            return maximum.is_none_or(|maximum| {
                choice.selected[player.index()].len() < usize::from(maximum)
            }) && o.owner == owner
                && o.is_card()
                && matches!(o.zone, Zone::Graveyard | Zone::Hand | Zone::Library)
                && (o.zone != Zone::Library
                    || (self.library_search_contains(owner, object.card)
                        && !picks.library_search_prohibited))
                && self.object_ref(object.card) == object
                && (outside_names::matches(o.card, name)
                    || other_name.is_some_and(|name| outside_names::matches(o.card, name)))
                && !picks.contains(object);
        }
        if let EffectChoiceKind::CoverUpSearch { owner, name, .. } = choice.kind.payment_kind() {
            return o.owner == owner
                && o.is_card()
                && matches!(o.zone, Zone::Graveyard | Zone::Hand | Zone::Library)
                && (o.zone != Zone::Library
                    || (self.library_search_contains(owner, object.card)
                        && !picks.library_search_prohibited))
                && self.object_ref(object.card) == object
                && crate::card_names::same_name(o.card.name(), name)
                && !picks.contains(object);
        }
        if let Some((pair, condition)) = meld::selected_pair(choice.kind) {
            return meld::matching_partner(
                self,
                choice.source,
                object,
                player,
                pair.partner.name(),
                condition,
            ) && !picks.contains(object);
        }
        if choice.kind == EffectChoiceKind::ReturnManifestGraveyardToHand {
            return o.zone == Zone::Graveyard
                && o.owner == player
                && o.is_card()
                && self.object_ref(object.card) == object
                && choice.selected[player.index()].is_empty()
                && picks.member(object);
        }
        if let EffectChoiceKind::ReturnGraveyardToHandMatching(filter)
        | EffectChoiceKind::ReturnGraveyardToHandAsCost(filter)
        | EffectChoiceKind::ReturnControllerGraveyardToHandRememberManaValue(filter) =
            choice.kind
        {
            let owner = match choice.kind {
                EffectChoiceKind::ReturnControllerGraveyardToHandRememberManaValue(_) => {
                    match self.state.resolving.as_ref() {
                        Some(value) => value,
                        None => return false,
                    }
                    .item
                    .controller
                }
                _ => player,
            };
            return o.zone == Zone::Graveyard
                && o.owner == owner
                && o.is_card()
                && self.object_ref(object.card) == object
                && self.card_search_filter_matches(filter, owner, object.card)
                && (!matches!(
                    choice.kind,
                    EffectChoiceKind::ReturnGraveyardToHandAsCost(_)
                ) || !self.zone_move_prevented(object, Zone::Hand))
                && !picks.contains(object);
        }
        let graveyard_filter = match choice.kind {
            EffectChoiceKind::ReturnGraveyardToHand { kinds }
            | EffectChoiceKind::ReturnGraveyardToHandExcept { kinds, .. }
            | EffectChoiceKind::ReturnUpToGraveyardToHand { kinds } => Some((kinds, None)),
            EffectChoiceKind::ReturnGraveyardToHandOrSubtype { kinds, subtype } => {
                Some((kinds, Some(subtype)))
            }
            _ => None,
        };
        if let EffectChoiceKind::GraveyardPermanentFromEachPlayer { kinds }
        | EffectChoiceKind::ExileOnePerGraveyardLinked { kinds } = choice.kind
        {
            return self.graveyard_return_kind_matches(object, kinds)
                && (!matches!(
                    choice.kind,
                    EffectChoiceKind::ExileOnePerGraveyardLinked { .. }
                ) || !ability_world::CharacteristicWorld::graveyard_exile_prohibited(
                    self,
                    object.card,
                ))
                && picks.owners[o.owner.index()] == 0;
        }
        if choice.kind == EffectChoiceKind::ReturnOwnGraveyardLands {
            return o.owner == player
                && self.graveyard_return_kind_matches(object, 2)
                && !picks.contains(object);
        }
        if let EffectChoiceKind::GraveyardCreaturesOnePerManaValue { current, .. } = choice.kind {
            return o.owner == player
                && self.graveyard_return_kind_matches(object, 1)
                && current == Some(self.object_mana_value(object.card));
        }
        if let EffectChoiceKind::ReturnGraveyardTypesToHand(_) = choice.kind {
            return o.owner == player
                && self.graveyard_return_kind_matches(object, picks.available_types)
                && !picks.contains(object);
        }
        if choice.kind == EffectChoiceKind::ReturnDistinctManaValuesToHand {
            return o.owner == player
                && o.zone == Zone::Graveyard
                && o.is_card()
                && self.object_ref(object.card) == object
                && !picks
                    .mana_values
                    .contains(u128::from(self.object_mana_value(object.card)));
        }
        if choice.kind == EffectChoiceKind::ReturnDifferentNamedPermanents {
            if o.owner != player
                || !self.graveyard_return_kind_matches(object, crate::cards::PERMANENT_KINDS)
                || !self.graveyard_target_can_enter(object, player, u64::MAX)
            {
                return false;
            }
            let name = self.object_name(object.card);
            return !name.is_empty() && !picks.contains(object) && !picks.shares_name(name);
        }
        if choice.kind == EffectChoiceKind::GrantChosenGraveyardSpellCast {
            return o.zone == Zone::Graveyard
                && o.owner == player
                && o.is_card()
                && self.object_ref(object.card) == object
                && self.current_kinds(object.card) & (4 | 8) != 0
                && !picks.contains(object);
        }
        if choice.kind == EffectChoiceKind::ShuffleFromEachGraveyard {
            return o.zone == Zone::Graveyard
                && o.is_card()
                && self.object_ref(object.card) == object
                && !picks.contains(object)
                && picks.owners[o.owner.index()] < choice.amount as usize;
        }
        if let Some((kinds, subtype)) = graveyard_filter {
            return o.zone == Zone::Graveyard
                && o.owner == player
                && o.is_card()
                && self.object_ref(object.card) == object
                && ((kinds == 0 && subtype.is_none())
                    || self.current_kinds(object.card) & kinds != 0
                    || subtype.is_some_and(|subtype| self.has_subtype(object.card, subtype)))
                && !matches!(choice.kind,
                    EffectChoiceKind::ReturnGraveyardToHandExcept { excluded, .. }
                        if excluded == object)
                && !picks.contains(object);
        }
        let allowed_other_graveyard_card = || {
            !choice.filter.other
                || !self.state.resolving.as_ref().is_some_and(|resolution| {
                    self.departed_source_in_graveyard(&resolution.item)
                        .any(|id| id == object.card)
                })
        };
        if matches!(
            choice.kind,
            EffectChoiceKind::MoveOwnedGraveyardCard { .. }
                | EffectChoiceKind::PutOwnedGraveyardCardOnTop { .. }
                | EffectChoiceKind::ExileDiscardBatchForCast
        ) {
            if o.zone != Zone::Graveyard
                || o.owner != player
                || !o.is_card()
                || self.object_ref(object.card) != object
                || picks.contains(object)
            {
                return false;
            }
            return match choice.kind {
                EffectChoiceKind::PutOwnedGraveyardCardOnTop { kinds } => {
                    (kinds == 0 || self.current_kinds(object.card) & kinds != 0)
                        && allowed_other_graveyard_card()
                }
                EffectChoiceKind::MoveOwnedGraveyardCard { kinds, to_bottom } => {
                    (kinds == 0 || self.current_kinds(object.card) & kinds != 0)
                        && allowed_other_graveyard_card()
                        && (to_bottom
                            || !ability_world::CharacteristicWorld::graveyard_exile_prohibited(
                                self,
                                object.card,
                            ))
                }
                _ => {
                    picks.member(object)
                        && !ability_world::CharacteristicWorld::graveyard_exile_prohibited(
                            self,
                            object.card,
                        )
                }
            };
        }
        if choice.kind.payment_kind() == EffectChoiceKind::ExileCardFromAnyGraveyard {
            return o.zone == Zone::Graveyard
                && o.is_card()
                && self.object_ref(object.card) == object
                && !picks.contains(object)
                && match choice.kind {
                    EffectChoiceKind::ExileNoncreatureNonlandFromGraveyard { owner } => {
                        o.owner == owner && self.current_kinds(object.card) & 3 == 0
                    }
                    _ => true,
                }
                && (choice.kind != EffectChoiceKind::ExileCardFromAnyGraveyardRemember
                    || (!ability_world::CharacteristicWorld::graveyard_exile_prohibited(
                        self,
                        object.card,
                    ) && allowed_other_graveyard_card()));
        }
        if matches!(
            choice.kind.payment_kind(),
            EffectChoiceKind::DiscardedLand { .. }
        ) {
            return match self.state.resolving.as_ref() {
                Some(value) => value,
                None => return false,
            }
            .item
            .controller
                == player
                && self.object_ref(object.card) == object
                && picks.member(object)
                && matches!(
                    o.zone,
                    Zone::Graveyard | Zone::Exile | Zone::Battlefield | Zone::Stack | Zone::Command
                )
                && self.current_kinds(object.card) & 2 != 0
                && choice.selected[player.index()].is_empty();
        }
        if let EffectChoiceKind::ExileSourceAndNamed { name, .. } = choice.kind {
            return additional_costs::graveyard_exile_card_matches(
                self,
                player,
                object,
                Some(name),
            ) && !picks.contains(object);
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::ExileGraveyardCreaturesReflexive { .. }
        ) {
            return o.zone == Zone::Graveyard
                && o.owner == player
                && o.is_card()
                && o.card.is_creature()
                && self.object_ref(object.card) == object
                && !picks.contains(object)
                && !ability_world::CharacteristicWorld::graveyard_exile_prohibited(
                    self,
                    object.card,
                );
        }
        let graveyard_exile_filter = match choice.kind {
            EffectChoiceKind::ExileGraveyardAsCostMatching(filter) => Some(filter),
            EffectChoiceKind::ExileGraveyardCreatureForZombieCopy => {
                Some(crate::SearchFilter::Creature)
            }
            _ => None,
        };
        if let Some(filter) = graveyard_exile_filter {
            return o.zone == Zone::Graveyard
                && o.owner == player
                && o.is_card()
                && self.object_ref(object.card) == object
                && !picks.contains(object)
                && self.card_search_filter_matches(filter, player, object.card)
                && !ability_world::CharacteristicWorld::graveyard_exile_prohibited(
                    self,
                    object.card,
                )
                && !self.zone_move_prevented(object, Zone::Exile);
        }
        if choice.kind.payment_kind() == EffectChoiceKind::ExileGraveyard {
            if ability_world::CharacteristicWorld::graveyard_exile_prohibited(self, object.card) {
                return false;
            }
            return !picks.contains(object)
                && self.resolution_payment_candidate(
                    AdditionalCost {
                        kind: choice.kind,
                        filter: choice.filter,
                    },
                    player,
                    choice.source,
                    object,
                );
        }
        if matches!(
            choice.kind.payment_kind(),
            EffectChoiceKind::TapPermanents(_) | EffectChoiceKind::TapAnyUntappedPermanents
        ) && o.tapped
        {
            return false;
        }
        if let EffectChoiceKind::UntapLands {
            maximum,
            controlled_only,
        } = choice.kind.payment_kind()
        {
            return o.zone == Zone::Battlefield
                && (!controlled_only || o.controller == player)
                && self.untap_allowed(object.card, untap_rules::UntapCause::Effect)
                && self.current_kinds(object.card) & 2 != 0
                && self.object_ref(object.card) == object
                && !picks.contains(object)
                && choice.selected[player.index()].len() < usize::from(maximum);
        }
        if choice.kind == EffectChoiceKind::GraveyardTargetForHand {
            return choice.selected[player.index()].is_empty() && picks.member(object);
        }
        if let EffectChoiceKind::TargetGraveyardPermanentToBattlefield { maximum_mana_value } =
            choice.kind
        {
            return choice.selected[player.index()].is_empty()
                && picks.member(object)
                && self.graveyard_target_can_enter(object, player, maximum_mana_value);
        }
        if let EffectChoiceKind::ControllerGraveyardNonlegendaryCreature { .. } = choice.kind {
            let controller = match self.state.resolving.as_ref() {
                Some(value) => value,
                None => return false,
            }
            .item
            .controller;
            return choice.selected[player.index()].is_empty()
                && self.nonlegendary_creature_in_graveyard(object, controller);
        }
        if let EffectChoiceKind::GraveyardCreatures {
            kinds,
            maximum,
            total_mana_value,
            filter,
        } = choice.kind.payment_kind()
        {
            let selected = &choice.selected[player.index()];
            if o.zone != Zone::Graveyard
                || !o.is_card()
                || self.object_ref(object.card) != object
                || (o.owner != player && !self.graveyard_return_allows_either_owner())
                || picks.contains(object)
                || selected.len() >= maximum as usize
                || o.card.fixed_mana_value() > total_mana_value.saturating_sub(picks.spent)
            {
                return false;
            }
            let actual = self.current_kinds(object.card);
            if actual & kinds == 0
                || !self.matches_sacrifice_subtypes(object.card, o.card, choice.filter)
            {
                return false;
            }
            // A remembered choice also identifies the card excluded by a later
            // instruction, even if the battlefield move itself is impossible.
            let resolution = self.state.active_resolution();
            if !matches!(
                resolution.program.get(resolution.pc.saturating_sub(1)),
                Some(Instruction::ChooseGraveyardCreatureReturnRememberChoice)
            ) {
                // CR 608.2d. Direct prohibitions distinguish only creature and
                // land status among permanents in this graveyard selection.
                // Share each check across the menu, leaving replacements for entry.
                let class =
                    usize::from(actual & (crate::cards::CREATURE_KIND | crate::cards::LAND_KIND));
                if *picks.graveyard_entry_prohibited[class]
                    .get_or_init(|| self.direct_entry_prohibited(object.card))
                {
                    return false;
                }
            }
            return filter.is_none_or(|filter| {
                self.card_search_filter_matches(*filter, player, object.card)
                    && self.graveyard_target_can_enter(object, player, u64::MAX)
            }) && (self.graveyard_aura_return_delay().is_none()
                || self.can_offer_aura_for_controlled_creature(object.card, player));
        }
        if let EffectChoiceKind::ReturnDiscardedByManaValue {
            kinds,
            minimum,
            maximum,
        } = choice.kind
        {
            let value = self.object_mana_value(object.card);
            return self.object_ref(object.card) == object
                && matches!(o.zone, Zone::Graveyard | Zone::Exile | Zone::Command)
                && !self.exiled_face_down(object)
                && self.current_kinds(object.card) & kinds != 0
                && (u64::from(minimum)..=u64::from(maximum)).contains(&value)
                && picks.member(object)
                && choice.selected[player.index()]
                    .last()
                    .is_none_or(|last| self.object_mana_value(last.card) < value);
        }
        if choice.kind == EffectChoiceKind::ReturnRememberedCreature {
            return o.zone == Zone::Graveyard
                && o.is_card()
                && o.card.is_creature()
                && self.object_ref(object.card) == object
                && choice.selected[player.index()].is_empty()
                && picks.member(object);
        }
        if let EffectChoiceKind::LandCards { maximum, .. } = choice.kind.payment_kind() {
            return picks.targets[o.owner.index()]
                && o.is_card()
                && self.object_ref(object.card) == object
                && self.land_selection_zone(o.zone)
                && o.card.is_land()
                && !picks.contains(object)
                && choice.selected[player.index()].len() < maximum as usize;
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::DeployFromHandOrGraveyard { .. }
                | EffectChoiceKind::DeployFromHandOrGraveyardAtMost { .. }
                | EffectChoiceKind::DeployAttachmentToSource
        ) {
            if o.owner != player
                || !o.is_card()
                || self.object_ref(object.card) != object
                || !matches!(o.zone, Zone::Hand | Zone::Graveyard)
                || !choice.selected[player.index()].is_empty()
            {
                return false;
            }
            if let Some((filter, maximum, _)) = choice.kind.hand_or_graveyard_deployment() {
                return o.card.is_creature()
                    && self.card_search_filter_matches(filter, player, object.card)
                    && maximum.is_none_or(|maximum| {
                        self.object_mana_value(object.card) <= maximum
                            && self.can_offer_permanent_entry(object.card, player)
                    });
            }
            if self.has_subtype(object.card, "Aura") {
                return ability_world::aura_can_enchant(
                    self,
                    o.card,
                    player,
                    o.card.colors(),
                    || self.granted_subtypes(object.card),
                    choice.source,
                );
            }
            return self.has_subtype(object.card, "Equipment");
        }
        if let EffectChoiceKind::HandCreatures { maximum } = choice.kind {
            return o.zone == Zone::Hand
                && o.owner == player
                && o.is_card()
                && o.card.is_creature()
                && self.object_ref(object.card) == object
                && !picks.contains(object)
                && choice.selected[player.index()].len() < usize::from(maximum);
        }
        if choice.kind == EffectChoiceKind::BlinkControlledCreatures {
            return o.zone == Zone::Battlefield
                && o.controller == player
                && self.is_creature(object.card)
                && self.object_ref(object.card) == object
                && !picks.contains(object);
        }
        if let EffectChoiceKind::ReturnOwnedCounteredExileToHand(counter) = choice.kind {
            return o.zone == Zone::Exile
                && o.owner == player
                && o.is_card()
                && self.object_ref(object.card) == object
                && self.counter_count(object.card, counter) > 0
                && choice.selected[player.index()].is_empty();
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::ExileFromHandOrControlledPermanent
                | EffectChoiceKind::ExileFromHandGraveyardOrControlledPermanent
        ) {
            return !picks.contains(object)
                && (self.can_exile_from_hand_or_controlled_permanent(player, object)
                    || (picks.graveyard_exile_allowed
                        && o.generation == object.generation
                        && o.zone == Zone::Graveyard
                        && o.owner == player
                        && o.is_card()));
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::ReturnUnchosenGraveyardTargetsToHand { .. }
        ) {
            return !picks.contains(object) && picks.member(object);
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::OrderOwnGraveyardTargetsOnTop
                | EffectChoiceKind::OrderOwnGraveyardTargetsOnBottom
        ) {
            return o.zone == Zone::Graveyard
                && o.owner == player
                && !picks.contains(object)
                && picks.member(object);
        }
        if let EffectChoiceKind::MoveFaceUpExileToGraveyard { owner }
        | EffectChoiceKind::MoveExiledAdventureToGraveyard { owner } = choice.kind
        {
            return o.zone == Zone::Exile
                && o.owner == owner
                && o.is_card()
                && self.object_ref(object.card) == object
                && !self.exiled_face_down(object)
                && (!matches!(
                    choice.kind,
                    EffectChoiceKind::MoveExiledAdventureToGraveyard { .. }
                ) || self.is_adventurer_card(object.card, o))
                && choice.selected[player.index()].is_empty();
        }
        if let EffectChoiceKind::SacrificeOrDiscard { nonland } = choice.kind.payment_kind()
            && o.zone == Zone::Hand
        {
            return o.owner == player
                && o.is_card()
                && self.object_ref(object.card) == object
                && !picks.contains(object)
                && match choice.kind {
                    EffectChoiceKind::SacrificeOrDiscardCreature => o.card.is_creature(),
                    _ => !nonland || !o.card.is_land(),
                };
        }
        let hand_choice = matches!(
            choice.kind.payment_kind(),
            EffectChoiceKind::Discard
                | EffectChoiceKind::ExileFromHand
                | EffectChoiceKind::HandToTop
                | EffectChoiceKind::BottomHand
                | EffectChoiceKind::HandExileCopy
                | EffectChoiceKind::HandPlot { .. }
                | EffectChoiceKind::HandCreature
                | EffectChoiceKind::HandCreatureAttacking { .. }
                | EffectChoiceKind::HandCreatureHasteSacrifice { .. }
                | EffectChoiceKind::HandCreatureAndLand
                | EffectChoiceKind::HandPermanent { .. }
                | EffectChoiceKind::HandLand { .. }
        );
        if choice.kind == EffectChoiceKind::ExileOwnedControlledPermanentsRemember
            && o.owner != player
        {
            return false;
        }
        if let EffectChoiceKind::RememberOpposingPermanentsWithoutKinds(excluded) = choice.kind {
            return o.zone == Zone::Battlefield
                && o.controller != player
                && o.generation == object.generation
                && !picks.contains(object)
                && self.current_kinds(object.card) & excluded == 0;
        }
        if matches!(choice.kind, EffectChoiceKind::SacrificeOrDiscard { .. })
            && o.zone == Zone::Battlefield
            && self
                .state
                .active_resolution()
                .repeated_life_choice
                .as_ref()
                .is_some_and(|sequence| sequence.excluded_sacrifice == Some(object))
        {
            return false;
        }
        let entitled_player = if hand_choice { o.owner } else { o.controller };
        if (entitled_player != player && choice.kind != EffectChoiceKind::RememberAnyPermanents)
            || self.object_ref(object.card) != object
            || picks.contains(object)
        {
            return false;
        }
        if matches!(
            choice.kind.payment_kind(),
            EffectChoiceKind::Discard
                | EffectChoiceKind::ExileFromHand
                | EffectChoiceKind::HandToTop
                | EffectChoiceKind::BottomHand
                | EffectChoiceKind::HandExileCopy
                | EffectChoiceKind::HandPlot { .. }
                | EffectChoiceKind::HandCreature
                | EffectChoiceKind::HandCreatureAttacking { .. }
                | EffectChoiceKind::HandCreatureHasteSacrifice { .. }
                | EffectChoiceKind::HandCreatureAndLand
                | EffectChoiceKind::HandPermanent { .. }
                | EffectChoiceKind::HandLand { .. }
        ) {
            return o.zone == Zone::Hand
                && o.is_card()
                && match choice.kind.payment_kind() {
                    // Match the card in hand, including both halves of a split
                    // card, before exposing any legal selection to the chooser.
                    EffectChoiceKind::Discard | EffectChoiceKind::ExileFromHand => {
                        match choice.kind {
                            EffectChoiceKind::DiscardOneMatchingOr { filter, .. } => {
                                self.card_search_filter_matches(filter, player, object.card)
                            }
                            _ => self.resolution_payment_candidate(
                                AdditionalCost {
                                    kind: choice.kind,
                                    filter: choice.filter,
                                },
                                player,
                                choice.source,
                                object,
                            ),
                        }
                    }
                    EffectChoiceKind::HandCreature => o.card.is_creature(),
                    EffectChoiceKind::HandCreatureAttacking { maximum } => {
                        o.card.is_creature()
                            && o.card.fixed_mana_value() <= u64::from(maximum)
                            && self.matches_sacrifice_subtypes(object.card, o.card, choice.filter)
                    }
                    EffectChoiceKind::HandCreatureHasteSacrifice {
                        maximum_total_stats,
                    } => {
                        let view = self.object_view(object.card);
                        view.is_creature()
                            && match view.power.checked_add(view.toughness) {
                                Some(value) => value,
                                None => return false,
                            }
                            .max(0)
                                <= i128::from(maximum_total_stats)
                    }
                    EffectChoiceKind::HandCreatureAndLand => {
                        match choice.selected[player.index()].as_slice() {
                            [] => o.card.is_creature() || o.card.is_land(),
                            [first] => {
                                let first = self.state.objects[first.card as usize].card;
                                (first.is_creature() && o.card.is_land())
                                    || (first.is_land() && o.card.is_creature())
                            }
                            _ => false,
                        }
                    }
                    EffectChoiceKind::HandPermanent { maximum, .. } => {
                        o.card.fixed_mana_value() <= maximum
                            && choice.hand_entry_filter.is_none_or(|entry| {
                                self.card_search_filter_matches(entry.filter, player, object.card)
                            })
                            && self.can_offer_permanent_entry(object.card, player)
                    }
                    EffectChoiceKind::HandExileCopy => {
                        self.current_kinds(object.card) & (1 | 16) != 0
                    }
                    EffectChoiceKind::HandPlot { maximum } => {
                        !o.card.is_land() && o.card.fixed_mana_value() <= u64::from(maximum)
                    }
                    EffectChoiceKind::HandLand { .. } => o.card.is_land() && o.controller == player,
                    _ => true,
                };
        }
        if choice.greatest_value[player.index()].is_some_and(|max| {
            let value = if matches!(
                choice.kind.payment_kind(),
                EffectChoiceKind::ExileGreatestManaValue
                    | EffectChoiceKind::SacrificeGreatestManaValue
            ) {
                i128::from(self.object_mana_value(object.card))
            } else {
                self.object_view(object.card).power
            };
            value != max
        }) {
            return false;
        }
        let f = choice.filter;
        let kinds = self.current_kinds(object.card);
        if choice.kind == EffectChoiceKind::CopyDifferentNamedPermanents {
            let name = self.object_name(object.card);
            if name.is_empty() || picks.shares_name(name) {
                return false;
            }
        }
        if choice.kind == EffectChoiceKind::SacrificeArtifactAndNonartifactCreatures
            && (kinds & 1 == 0 || picks.sacrificed_creature_groups & artifact_group(kinds) != 0)
        {
            return false;
        }
        if matches!(choice.kind, EffectChoiceKind::SacrificeDistinctCardTypes(_))
            && (o.zone != Zone::Battlefield || kinds & picks.available_types == 0)
        {
            return false;
        }
        if matches!(choice.kind, EffectChoiceKind::SacrificeMatchingCardTypes(mask) if kinds & mask == 0)
        {
            return false;
        }
        let words = self.state.resolving.as_ref().map_or_else(
            || self.text_at(choice.source),
            |resolution| resolution.item.words(),
        );
        if !choice.kind.cost_matches_any(
            o.card,
            kinds,
            self.granted_subtypes(object.card),
            o.is_token(),
            choice.source == object,
            o.dealt_damage_this_turn(),
            || self.object_name(object.card),
            || ability_world::CharacteristicWorld::colors(self, object.card),
            || ability_world::CharacteristicWorld::legendary(self, object.card),
            || self.is_suspected(object.card),
            |mask| words.colors(mask),
            |name| words.subtype(name),
        ) {
            return false;
        }
        if matches!(
            choice.kind.payment_kind(),
            EffectChoiceKind::Sacrifice
                | EffectChoiceKind::SacrificeGreatestManaValue
                | EffectChoiceKind::SacrificeDifferentNames(_)
                | EffectChoiceKind::SacrificeOrDiscard { .. }
        ) && enforce_sacrifice_prohibition
            && picks
                .sacrifice_query
                .get_or_init(|| Box::new(self.characteristic_query()))
                .sacrifice_is_prohibited(object.card)
        {
            return false;
        }
        o.zone == Zone::Battlefield
            && f.matches_kinds_and_token(kinds, o.is_token())
            && (f.keywords == Keywords::NONE || self.keywords(object.card).contains(f.keywords))
            && (!f.source_only || object == choice.source)
            && (!f.other || object != choice.source)
            && self.matches_sacrifice_subtypes(object.card, o.card, f)
            && (!matches!(
                choice.kind,
                EffectChoiceKind::RemoveLoreForSourceCounters(_)
            ) || (self.counter_count(object.card, CounterKind::Lore) > 0
                && self.has_subtype(object.card, "Saga")))
    }

    fn can_exile_from_hand_or_controlled_permanent(
        &self,
        player: Player,
        object: ObjectRef,
    ) -> bool {
        let card = &self.state.objects[object.card as usize];
        card.generation == object.generation
            && match card.zone {
                Zone::Hand => card.owner == player && card.is_card(),
                Zone::Battlefield => card.controller == player,
                _ => false,
            }
    }

    pub(super) fn start_half_choice(
        &mut self,
        item: &SpellView,
        players: PlayerSet,
        kind: EffectChoiceKind,
        filter: SacrificeFilter,
        round_up: bool,
    ) -> bool {
        let payment = kind.payment_kind();
        assert!(matches!(
            payment,
            EffectChoiceKind::Discard
                | EffectChoiceKind::Sacrifice
                | EffectChoiceKind::ReturnToHand
        ));
        let mut choice = EffectChoice {
            filter: item.words().sacrifice_filter(filter),
            ..EffectChoice::for_item(item, kind, 0)
        };
        // Freeze all quotas before choices or replacements can move anything.
        for player in self.program_players(players, item) {
            let mut matching = 0usize;
            let mut available = 0usize;
            let zone = if payment == EffectChoiceKind::Discard {
                Zone::Hand
            } else {
                Zone::Battlefield
            };
            for (id, candidate) in self.state.objects.iter().enumerate() {
                if candidate.zone != zone {
                    continue;
                }
                let object = self.object_ref(id as CardId);
                if self.effect_choice_candidate_inner(&choice, player, object, false) {
                    matching += 1;
                    if payment != EffectChoiceKind::Sacrifice
                        || !self.sacrifice_prohibited(object.card)
                    {
                        available += 1;
                    }
                }
            }
            // Prohibited permanents count toward the amount to sacrifice.
            // If there are too few legal selections, do as much as possible.
            let half = if round_up {
                matching.div_ceil(2)
            } else {
                matching / 2
            };
            choice.required[player.index()] =
                u32::try_from(half.min(available)).capacity("half choice count exhausted");
        }
        self.state.active_resolution_mut().choice = Some(Box::new(choice));
        self.advance_effect_choice()
    }
    pub(super) fn start_discard_then_draw(
        &mut self,
        item: &SpellView,
        players: PlayerSet,
        count: DiscardCount,
        bonus: u16,
    ) -> bool {
        let participants = self.discard_participants(players, item);
        let limit = match count {
            DiscardCount::Any => None,
            DiscardCount::UpTo(value) => {
                Some(usize::try_from(self.item_amount(value, item)).unwrap_or(usize::MAX))
            }
        };
        self.start_variable_discard(item, participants, Some(bonus), limit)
    }

    pub(super) fn start_discard_any_remember_count(
        &mut self,
        item: &SpellView,
        players: PlayerSet,
    ) -> bool {
        self.start_variable_discard(item, self.discard_participants(players, item), None, None)
    }

    fn discard_participants(&self, players: PlayerSet, item: &SpellView) -> [bool; 2] {
        let mut participants = [false; 2];
        for player in self.program_players(players, item) {
            participants[player.index()] = true;
        }
        participants
    }

    fn start_variable_discard(
        &mut self,
        item: &SpellView,
        participants: [bool; 2],
        draw_bonus: Option<u16>,
        limit: Option<usize>,
    ) -> bool {
        let pc = self.state.active_resolution().pc;
        self.state.active_resolution_mut().choice = Some(Box::new(EffectChoice {
            variable_discard: Some(VariableDiscardChoice {
                players: participants,
                finished: [false; 2],
                draw_bonus,
                limit,
            }),
            skip_to: Some(pc),
            ..EffectChoice::for_item(
                item,
                EffectChoiceKind::Discard,
                u32::try_from(limit.unwrap_or(0)).unwrap_or(u32::MAX),
            )
        }));
        self.advance_effect_choice()
    }
    pub(super) fn start_greatest_power_choice(
        &mut self,
        item: &SpellView,
        players: PlayerSet,
    ) -> bool {
        self.state.active_resolution_mut().sacrificed_power = None;
        let filter = SacrificeFilter::CREATURE;
        self.start_effect_choice_inner(
            item,
            EffectChoiceKind::Sacrifice,
            players,
            filter,
            1,
            None,
            true,
            None,
        )
    }
    fn creature_survives_sweep(&self, card: CardId, kind: EffectChoiceKind) -> bool {
        self.on_battlefield(card)
            && self.is_creature(card)
            && match kind {
                EffectChoiceKind::KeepCreaturesByPowerForEachPlayer(maximum) => {
                    self.stats(card).power <= maximum
                }
                _ => true,
            }
    }

    pub(super) fn start_repeated_life_choice(
        &mut self,
        payer: Player,
        repetitions: u128,
        life: u16,
        excluded_sacrifice: Option<ObjectRef>,
    ) {
        if repetitions != 0 {
            self.state.active_resolution_mut().repeated_life_choice =
                Some(Box::new(RepeatedLifeChoice {
                    payer,
                    remaining: repetitions,
                    life,
                    excluded_sacrifice,
                }));
        }
    }
    pub(super) fn advance_repeated_life_choice(&mut self) -> bool {
        loop {
            let resolution = self.state.active_resolution_mut();
            let Some(sequence) = &mut resolution.repeated_life_choice else {
                return false;
            };
            if sequence.remaining == 0 {
                resolution.repeated_life_choice = None;
                return false;
            }
            sequence.remaining -= 1;
            let RepeatedLifeChoice { payer, life, .. } = **sequence;
            if self.resolution_discard_or_sacrifice_prohibited(payer) {
                self.lose_life(payer, i128::from(life));
                continue;
            }
            let item = self.state.active_resolution().item.clone();
            return self.start_effect_choice(
                &item,
                EffectChoiceKind::SacrificeOrDiscard { nonland: false },
                item.player_set_for(payer),
                SacrificeFilter {
                    nonland: true,
                    ..SacrificeFilter::ANY
                },
                1,
                Some(0),
            );
        }
    }

    pub(super) fn start_mandatory_graveyard_exile(
        &mut self,
        item: &SpellView,
        amount: u16,
        kinds: u16,
    ) -> bool {
        let filter = SacrificeFilter {
            kinds,
            ..SacrificeFilter::ANY
        };
        let eligible = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(id, card)| {
                card.zone == Zone::Graveyard
                    && card.owner == item.controller
                    && card.is_card()
                    && (kinds == 0 || self.current_kinds(*id as CardId) & kinds != 0)
                    && !ability_world::CharacteristicWorld::graveyard_exile_prohibited(
                        self,
                        *id as CardId,
                    )
            })
            .take(usize::from(amount))
            .count();
        eligible == usize::from(amount)
            && self.start_effect_choice(
                item,
                EffectChoiceKind::ExileGraveyard,
                PlayerSet::Controller,
                filter,
                amount,
                None,
            )
    }

    pub(super) fn start_cast_copy_creature_choice(&mut self, item: &SpellView) -> bool {
        let Some(source) = item.source else {
            return false;
        };
        let Some(template) = self.captured_copy_template(item) else {
            return false;
        };
        let mut candidates = Vec::new();
        self.visit_cast_copy_creature_destinations(
            template,
            item.controller,
            source.object,
            |object| {
                candidates.push(object);
                false
            },
        );
        if candidates.is_empty() {
            return false;
        }
        self.state.active_resolution_mut().remembered_objects = Some(candidates.into());
        self.start_effect_choice(
            item,
            EffectChoiceKind::CopyCastSpellToOtherCreature,
            PlayerSet::Controller,
            SacrificeFilter::ANY,
            1,
            None,
        )
    }

    pub(super) fn start_mandatory_cast_copy_order(
        &mut self,
        item: &SpellView,
        controller: Player,
    ) -> bool {
        let Some(source) = item.source else {
            return false;
        };
        let Some(template) = self.captured_copy_template(item) else {
            return false;
        };
        let mut recipients = Vec::new();
        self.visit_cast_copy_creature_destinations(template, controller, source.object, |object| {
            recipients.push(object);
            false
        });
        match recipients.as_slice() {
            [] => return false,
            [_] => {
                self.copy_cast_spell_to_creatures(item, controller, &recipients);
                return false;
            }
            _ => {}
        }
        let amount = u32::try_from(recipients.len()).capacity("spell copy cohort count exhausted");
        let mut choice = EffectChoice::new(
            source.object,
            EffectChoiceKind::CopyCastSpellToEachOtherCreature,
            amount,
        );
        choice.required[controller.index()] = amount;
        let resolution = self.state.active_resolution_mut();
        resolution.remembered_objects = Some(recipients.into());
        resolution.choice = Some(Box::new(choice));
        self.state.pending = Pending::EffectChoice { player: controller };
        true
    }

    pub(super) fn start_effect_choice(
        &mut self,
        item: &SpellView,
        kind: EffectChoiceKind,
        players: PlayerSet,
        filter: SacrificeFilter,
        amount: u16,
        optional_skip: Option<usize>,
    ) -> bool {
        self.start_effect_choice_inner(
            item,
            kind,
            players,
            filter,
            u32::from(amount),
            optional_skip,
            false,
            None,
        )
    }

    pub(super) fn bolster(&mut self, item: &SpellView, amount: AmountValue) -> bool {
        let amount = u64::try_from(self.item_amount(amount, item))
            .capacity("bolster counter amount exhausted");
        let candidates = ability_evaluation::during_visit(self, || {
            let query = self.characteristic_query().with_stat_provider_index();
            let mut minimum = i128::MAX;
            let mut candidates = Vec::new();
            for (index, object) in self.state.objects.iter().enumerate() {
                if object.zone != Zone::Battlefield || object.controller != item.controller {
                    continue;
                }
                let card = index as CardId;
                if !query.is_creature(card) {
                    continue;
                }
                let toughness = query.stats(card).toughness;
                if toughness < minimum {
                    minimum = toughness;
                    candidates.clear();
                }
                if toughness == minimum {
                    candidates.push(self.object_ref(card));
                }
            }
            candidates
        });
        match candidates.as_slice() {
            [] => false,
            [recipient] => {
                self.effect_counter(
                    recipient.card,
                    CounterKind::PlusOne,
                    amount,
                    replacements::ResumeMode::Program,
                );
                false
            }
            _ => {
                let player = item.controller;
                let mut choice = EffectChoice::for_item(
                    item,
                    EffectChoiceKind::CountersOnChosenPermanent {
                        kind: CounterKind::PlusOne,
                        amount,
                    },
                    1,
                );
                choice.required[player.index()] = 1;
                choice.frozen_candidates = Some(Box::new(candidates.into()));
                self.state.active_resolution_mut().choice = Some(Box::new(choice));
                self.state.pending = Pending::EffectChoice { player };
                true
            }
        }
    }
    pub(super) fn start_repeated_mixed_exile(
        &mut self,
        item: &SpellView,
        amount: AmountValue,
    ) -> bool {
        // Each exact candidate can be selected at most once. No world can
        // present more choices than its physical object IDs.
        let amount = u32::try_from(self.item_amount(amount, item)).unwrap_or(u32::MAX);
        amount > 0
            && self.start_effect_choice_inner(
                item,
                EffectChoiceKind::ExileFromHandGraveyardOrControlledPermanent,
                PlayerSet::Controller,
                SacrificeFilter::ANY,
                amount,
                None,
                false,
                None,
            )
    }

    pub(super) fn start_order_graveyard_targets(&mut self, item: &SpellView, bottom: bool) -> bool {
        let cards: Vec<_> = item
            .targets
            .iter()
            .filter(|bound| self.valid_library_target(item, **bound))
            .filter_map(|bound| bound.object)
            .filter(|object| {
                let card = &self.state.objects[object.card as usize];
                card.zone == Zone::Graveyard && card.owner == item.controller
            })
            .collect();
        if cards.len() <= 1 {
            self.put_ordered_graveyard_cards_in_library(item.controller, &cards, bottom);
            return false;
        }
        self.start_effect_choice_inner(
            item,
            if bottom {
                EffectChoiceKind::OrderOwnGraveyardTargetsOnBottom
            } else {
                EffectChoiceKind::OrderOwnGraveyardTargetsOnTop
            },
            PlayerSet::Controller,
            SacrificeFilter::ANY,
            u32::try_from(cards.len()).capacity("graveyard ordering count exhausted"),
            None,
            false,
            None,
        )
    }

    pub(super) fn start_transform_order(
        &mut self,
        item: &SpellView,
        filter: TransformationFilter,
    ) -> bool {
        self.start_effect_choice_inner(
            item,
            EffectChoiceKind::OrderTransformations(filter),
            PlayerSet::Each,
            SacrificeFilter::ANY,
            u32::MAX,
            None,
            false,
            None,
        )
    }
    pub(super) fn start_program_choice(
        &mut self,
        item: &SpellView,
        kind: EffectChoiceKind,
        players: PlayerSet,
        filter: SacrificeFilter,
        amount: AmountValue,
        optional_skip: Option<usize>,
    ) -> bool {
        let amount = self.item_amount(amount, item);
        if kind.counts_sacrifices() {
            // A zero count or no eligible sacrifices still produces a result.
            self.state.active_resolution_mut().moved_count = Some(0);
        }
        let count = match kind {
            // Sacrifice as many as possible. No board can supply more than u32::MAX.
            EffectChoiceKind::Sacrifice
            | EffectChoiceKind::SacrificeAndCount
            | EffectChoiceKind::SacrificeColorsAndCount(_) => {
                u32::try_from(amount).unwrap_or(u32::MAX)
            }
            _ => u32::try_from(amount).capacity("object choice quantity exhausted"),
        };
        // Other kinds can use a zero amount to request an unbounded choice.
        if count == 0
            && matches!(
                kind,
                EffectChoiceKind::Sacrifice
                    | EffectChoiceKind::SacrificeAndCount
                    | EffectChoiceKind::SacrificeColorsAndCount(_)
                    | EffectChoiceKind::CounterDistribution { .. }
            )
        {
            return false;
        }
        self.start_effect_choice_inner(
            item,
            kind,
            players,
            filter,
            count,
            optional_skip,
            false,
            None,
        )
    }

    pub(super) fn start_filtered_hand_entry(
        &mut self,
        item: &SpellView,
        filter: crate::SearchFilter,
        maximum: u64,
        skip: usize,
        follow_up: HandEntryFollowUp,
        tapped: bool,
    ) -> bool {
        // HandPermanent always retains its private optional phase even when empty.
        // Eligibility never changes the public phase or mandatory choice quota.
        let pending = self.start_effect_choice_inner(
            item,
            EffectChoiceKind::HandPermanent { maximum, tapped },
            PlayerSet::Controller,
            SacrificeFilter::ANY,
            1,
            Some(0),
            false,
            None,
        );
        let resolution = self.state.active_resolution_mut();
        let choice = resolution.choice.as_mut().or_rollback("private hand phase");
        choice.hand_entry_filter = Some(FilteredHandEntry { filter, follow_up });
        let next = resolution
            .pc
            .checked_add(skip)
            .filter(|&next| next <= resolution.program.len())
            .or_rollback("program offset");
        choice.skip_to = Some(next);
        pending
    }
    pub(super) fn start_hand_creature_haste_sacrifice(
        &mut self,
        item: &SpellView,
        maximum_total_stats: u64,
    ) -> bool {
        self.start_effect_choice_inner(
            item,
            EffectChoiceKind::HandCreatureHasteSacrifice {
                maximum_total_stats,
            },
            PlayerSet::Controller,
            SacrificeFilter::ANY,
            1,
            Some(0),
            false,
            None,
        )
    }
    pub(super) fn start_hand_creature(&mut self, item: &SpellView) -> bool {
        self.start_effect_choice_inner(
            item,
            EffectChoiceKind::HandCreature,
            PlayerSet::Controller,
            SacrificeFilter::ANY,
            1,
            Some(0),
            false,
            None,
        )
    }
    pub(super) fn start_hand_creatures(&mut self, item: &SpellView, maximum: u16) -> bool {
        maximum > 0
            && self.start_effect_choice_inner(
                item,
                EffectChoiceKind::HandCreatures { maximum },
                PlayerSet::Controller,
                SacrificeFilter::ANY,
                0,
                None,
                false,
                None,
            )
    }
    pub(super) fn enter_selected_cards(&mut self) {
        let resolution = self.state.active_resolution_mut();
        let player = resolution.item.controller;
        let choice = resolution.choice.take().or_rollback("pending choice");
        let moves = choice.selected[player.index()]
            .iter()
            .map(|reference| {
                let mut movement = self.entry_move(reference.card, Zone::Battlefield, false);
                movement.controller = player;
                movement
            })
            .collect::<Vec<_>>();
        if !moves.is_empty() {
            self.stage_entries(moves, None);
        }
    }
    pub(super) fn finish_repeat_blink_choice(&mut self) {
        let resolution = self.state.active_resolution_mut();
        let player = resolution.item.controller;
        let choice = resolution.choice.take().or_rollback("pending choice");
        let ids = choice.selected[player.index()]
            .iter()
            .map(|reference| reference.card)
            .collect::<Vec<_>>();
        let remaining = resolution
            .repeated_instruction_remaining
            .take()
            .or_rollback("repeat blink count");
        if remaining > 0 {
            resolution.repeated_instruction_remaining = Some(remaining - 1);
            resolution.pc -= 1;
        }
        if !ids.is_empty() {
            self.blink_battlefield_objects_immediately(&ids);
        }
    }

    pub(super) fn finish_transform_chosen_permanents(&mut self, player: Player) {
        let mut choice = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .choice
            .take()
            .or_rollback("pending choice");
        let chosen = std::mem::take(&mut choice.selected[player.index()]);
        let item = &self.state.active_resolution().item;
        let chosen = ability_evaluation::during_visit(self, || {
            chosen
                .into_iter()
                .filter(|&object| {
                    self.effect_choice_candidate(&choice, player, object)
                        && self.can_transform_in_resolution(item, object)
                })
                .collect::<Vec<_>>()
        });
        self.transform_permanents(&chosen);
    }
    pub(super) fn finish_copy_different_named_permanents(&mut self) {
        let resolution = self.state.active_resolution_mut();
        let player = resolution.item.controller;
        let mut choice = resolution.choice.take().or_rollback("pending choice");
        let selected = std::mem::take(&mut choice.selected[player.index()]);
        let recipes = selected
            .into_iter()
            .filter(|&object| self.effect_choice_candidate(&choice, player, object))
            .map(|object| self.copiable_recipe(object))
            .collect();
        self.stage_copy_recipes(player, recipes, 1, false);
    }
    pub(super) fn finish_selected_exile(&mut self) {
        let resolution = self.state.active_resolution_mut();
        let player = resolution.item.controller;
        let mut choice = resolution.choice.take().or_rollback("pending choice");
        let selected = std::mem::take(&mut choice.selected[player.index()]);
        let linked_source = match choice.kind {
            EffectChoiceKind::ExileControlledUntilSourceLeaves { .. } => resolution
                .item
                .source
                .map(|source| (source.object, resolution.item.source_ability_origin)),
            _ => None,
        };
        let chosen = selected
            .into_iter()
            .filter(|&object| self.effect_choice_candidate(&choice, player, object));
        if let Some((source, origin)) = linked_source {
            let objects = chosen.collect::<Vec<_>>();
            self.exile_objects_until_source_leaves_origin(source, &objects, origin);
            return;
        }
        let ids = chosen.map(|object| object.card).collect::<Vec<_>>();
        let events = self.move_objects_raw(&ids, Zone::Exile);
        if matches!(
            choice.kind,
            EffectChoiceKind::ExileOnePerGraveyardLinked { .. }
        ) {
            let item = self.state.active_resolution().item.clone();
            self.remember_linked_exile_events(&item, &events);
        }
        self.state.active_resolution_mut().milled = events
            .iter()
            .filter(|event| event.moved && event.destination == Zone::Exile && event.was_card)
            .flat_map(ZoneChange::objects_after)
            .collect();
        self.finish_zone_events(&events, &[]);
    }
    pub(super) fn start_hand_permanent(
        &mut self,
        item: &SpellView,
        maximum: AmountValue,
        tapped: bool,
    ) -> bool {
        let maximum = u64::try_from(self.item_amount(maximum, item)).unwrap_or(u64::MAX);
        self.start_effect_choice_inner(
            item,
            EffectChoiceKind::HandPermanent { maximum, tapped },
            PlayerSet::Controller,
            SacrificeFilter::ANY,
            1,
            Some(0),
            false,
            None,
        )
    }
    pub(super) fn start_hand_creature_attacking(
        &mut self,
        item: &SpellView,
        maximum: u32,
        subtype: Option<&'static str>,
    ) -> bool {
        self.start_effect_choice_inner(
            item,
            EffectChoiceKind::HandCreatureAttacking { maximum },
            PlayerSet::Controller,
            SacrificeFilter {
                subtype,
                ..SacrificeFilter::ANY
            },
            1,
            Some(0),
            false,
            None,
        )
    }
    pub(super) fn start_hand_land(&mut self, item: &SpellView, tapped: bool, skip: usize) -> bool {
        self.start_effect_choice_inner(
            item,
            EffectChoiceKind::HandLand { tapped },
            PlayerSet::Controller,
            SacrificeFilter::ANY,
            1,
            Some(skip),
            false,
            None,
        )
    }
    fn graveyard_aura_return_delay(&self) -> Option<u16> {
        let resolution = self.state.resolving.as_ref()?;
        match resolution.program.get(resolution.pc.saturating_sub(1))? {
            Instruction::ReturnGraveyardAurasToControlledCreatures { end_step_ability } => {
                Some(*end_step_ability)
            }
            _ => None,
        }
    }
    pub(super) fn start_graveyard_aura_return(&mut self, item: &SpellView) -> bool {
        let mut filter = SacrificeFilter::ANY;
        filter.subtype = Some("Aura");
        self.start_graveyard_return_with_filter(item, 32, u32::MAX, u64::MAX, true, filter)
    }
    pub(super) fn start_graveyard_return_selection(
        &mut self,
        item: &SpellView,
        maximum: u32,
        mana_budget: u64,
        optional: bool,
    ) -> bool {
        self.start_graveyard_return_for_kinds(item, 1, maximum, mana_budget, optional)
    }

    pub(super) fn start_graveyard_return_for_kinds(
        &mut self,
        item: &SpellView,
        kinds: u16,
        maximum: u32,
        mana_budget: u64,
        optional: bool,
    ) -> bool {
        self.start_graveyard_return_with_filter(
            item,
            kinds,
            maximum,
            mana_budget,
            optional,
            SacrificeFilter::ANY,
        )
    }

    pub(super) fn start_chosen_subtype_graveyard_return(
        &mut self,
        item: &SpellView,
        maximum: u32,
    ) -> bool {
        let chosen = self
            .state
            .resolving
            .as_ref()
            .or_rollback("active resolution")
            .chosen_creature_type
            .or_rollback("preceding creature-type choice");
        let mut filter = SacrificeFilter::ANY;
        filter.subtype = Some(chosen.name());
        self.start_graveyard_return_with_filter(item, 1, maximum, u64::MAX, true, filter)
    }

    fn start_graveyard_return_with_filter(
        &mut self,
        item: &SpellView,
        kinds: u16,
        maximum: u32,
        mana_budget: u64,
        optional: bool,
        filter: SacrificeFilter,
    ) -> bool {
        if maximum == 0 {
            return false;
        }
        self.start_effect_choice_inner(
            item,
            EffectChoiceKind::GraveyardCreatures {
                kinds,
                maximum,
                total_mana_value: mana_budget,
                filter: None,
            },
            PlayerSet::Controller,
            filter,
            0,
            optional.then_some(0),
            false,
            None,
        )
    }

    fn nonlegendary_creature_in_graveyard(&self, object: ObjectRef, controller: Player) -> bool {
        self.graveyard_return_kind_matches(object, 1)
            && self.state.objects[object.card as usize].owner == controller
            && !CharacteristicWorld::legendary(self, object.card)
    }

    /// A new pick can occupy any slot the previous picks can leave free. An
    /// augmenting path can then extend this matching to the maximum quota
    /// without dropping any selected object. Check once per type per prefix.
    fn available_distinct_types(&self, selected: &[ObjectRef], slots: u16) -> u16 {
        if selected.is_empty() {
            return slots;
        }
        if selected.len() >= slots.count_ones() as usize {
            return 0;
        }
        let mut masks = [0u16; u16::BITS as usize];
        for (mask, object) in masks.iter_mut().zip(legality_work::rows(selected)) {
            *mask = self.current_kinds(object.card) & slots;
        }
        let mut available = 0;
        let mut remaining = slots;
        while remaining != 0 {
            let slot = 1u16 << remaining.trailing_zeros();
            remaining &= remaining - 1;
            let others = legality_work::rows(&masks[..selected.len()])
                .iter()
                .map(|&mask| u64::from(mask & !slot));
            if linear::filled_slots(others, selected.len()) == selected.len() {
                available |= slot;
            }
        }
        available
    }

    fn graveyard_return_kind_matches(&self, object: ObjectRef, kinds: u16) -> bool {
        let o = &self.state.objects[object.card as usize];
        self.object_ref(object.card) == object
            && o.zone == Zone::Graveyard
            && o.is_card()
            && self.current_kinds(object.card) & kinds != 0
    }

    fn matching_graveyard_count(&self, matches: impl Fn(ObjectRef) -> bool) -> u32 {
        let mut eligible = [false; 2];
        for (id, card) in self.state.objects.iter().enumerate() {
            let owner = card.owner.index();
            if card.zone == Zone::Graveyard
                && !eligible[owner]
                && matches(self.object_ref(id as CardId))
            {
                eligible[owner] = true;
                if eligible == [true; 2] {
                    break;
                }
            }
        }
        eligible.into_iter().map(u32::from).sum()
    }

    pub(super) fn start_graveyard_return_from_each(
        &mut self,
        item: &SpellView,
        kinds: u16,
    ) -> bool {
        let kinds = kinds & crate::cards::PERMANENT_KINDS;
        let amount = self
            .matching_graveyard_count(|object| self.graveyard_return_kind_matches(object, kinds));
        amount != 0
            && self.start_effect_choice_inner(
                item,
                EffectChoiceKind::GraveyardPermanentFromEachPlayer { kinds },
                PlayerSet::Controller,
                SacrificeFilter::ANY,
                amount,
                None,
                false,
                None,
            )
    }

    fn graveyard_return_allows_either_owner(&self) -> bool {
        self.state.resolving.as_ref().is_some_and(|resolution| {
            matches!(
                resolution.program.get(resolution.pc.saturating_sub(1)),
                Some(
                    Instruction::ChooseGraveyardReturnFromEither
                        | Instruction::ChooseGraveyardReturnFromEitherUpTo(_)
                        | Instruction::ChooseGraveyardReturnFromEitherWithDeathTrigger { .. }
                )
            )
        })
    }

    fn graveyard_return_targets<'a>(
        &'a self,
        item: &'a SpellView,
    ) -> impl Iterator<Item = ObjectRef> + 'a {
        self.graveyard_return_targets_in_group(item, None)
    }

    fn graveyard_return_targets_in_group<'a>(
        &'a self,
        item: &'a SpellView,
        group: Option<u16>,
    ) -> impl Iterator<Item = ObjectRef> + 'a {
        legality_work::rows(&item.targets)
            .iter()
            .filter(move |bound| group.is_none_or(|group| bound.group == group))
            .filter_map(|bound| bound.object)
            .filter(move |&object| {
                let card = &self.state.objects[object.card as usize];
                self.object_ref(object.card) == object
                    && card.zone == Zone::Graveyard
                    && card.owner == item.controller
                    && card.is_card()
            })
    }

    pub(super) fn return_other_graveyard_targets(&mut self, item: &SpellView) {
        let chosen = self
            .state
            .resolving
            .as_ref()
            .or_rollback("active resolution")
            .remembered_objects
            .as_deref();
        let moves = self
            .graveyard_return_targets(item)
            .filter(|object| !chosen.is_some_and(|objects| objects.contains(object)))
            .map(|object| {
                let mut movement = self.entry_move(object.card, Zone::Battlefield, false);
                movement.controller = item.controller;
                movement
            })
            .collect();
        self.stage_entries(moves, None);
    }

    fn target_graveyard_return_entries(
        &self,
        item: &SpellView,
        battlefield: Option<ObjectRef>,
    ) -> Vec<entries::EntryMove> {
        let mut moves = Vec::<entries::EntryMove>::new();
        let mut seen = linear::IdSet::default();
        for object in self.graveyard_return_targets(item) {
            if !seen.insert(linear::identity(Some(object))) {
                continue;
            }
            let destination = if battlefield == Some(object) {
                Zone::Battlefield
            } else {
                Zone::Hand
            };
            let mut movement = self.entry_move(object.card, destination, false);
            movement.controller = item.controller;
            moves.push(movement);
        }
        moves
    }

    fn graveyard_target_can_enter(
        &self,
        object: ObjectRef,
        controller: Player,
        maximum_mana_value: u64,
    ) -> bool {
        let card = self.state.objects[object.card as usize].card;
        if card.kind_mask() & crate::cards::PERMANENT_KINDS == 0
            || card.fixed_mana_value() > maximum_mana_value
        {
            return false;
        }
        if card.enchants_player() {
            [Player::P0, Player::P1].into_iter().any(|player| {
                ability_world::player_aura_can_enchant(
                    self,
                    card,
                    self.object_name(object.card),
                    controller,
                    player,
                )
            })
        } else if card.aura().is_some() {
            self.state.objects.iter().enumerate().any(|(id, _)| {
                self.aura_can_enchant(card, controller, self.object_ref(id as CardId))
            })
        } else {
            true
        }
    }

    pub(super) fn start_target_graveyard_return(
        &mut self,
        item: &SpellView,
        maximum_mana_value: u64,
        bargain_only: bool,
    ) -> bool {
        if (!bargain_only || item.cast.is_some_and(|cast| cast.bargain == Some(true)))
            && self.graveyard_return_targets(item).any(|target| {
                self.graveyard_target_can_enter(target, item.controller, maximum_mana_value)
            })
        {
            return self.start_effect_choice_inner(
                item,
                EffectChoiceKind::TargetGraveyardPermanentToBattlefield { maximum_mana_value },
                PlayerSet::Controller,
                SacrificeFilter::ANY,
                1,
                Some(0),
                false,
                None,
            );
        }
        let moves = self.target_graveyard_return_entries(item, None);
        if !moves.is_empty() {
            self.stage_entries(moves, None);
        }
        false
    }

    pub(super) fn finish_graveyard_return_selection(&mut self) {
        let choice = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .choice
            .take()
            .or_rollback("pending choice");
        let resolution = self.state.active_resolution();
        let player = resolution.item.controller;
        let instruction = resolution
            .program
            .get(resolution.pc.saturating_sub(1))
            .copied();
        if instruction == Some(Instruction::ChooseGraveyardCreatureReturnRememberChoice) {
            let selected = choice.selected[player.index()]
                .first()
                .copied()
                .or_rollback("mandatory graveyard return choice");
            self.state.active_resolution_mut().remembered_objects = Some(vec![selected].into());
        }
        let item = &self.state.active_resolution().item;
        let entry_counter = match instruction {
            Some(Instruction::ChooseGraveyardReturnWithCounter(counter)) => Some((counter, 1)),
            _ => None,
        };
        let tapped = matches!(
            instruction,
            Some(
                Instruction::ChooseGraveyardCreatureReturnTapped
                    | Instruction::ChooseGraveyardCreatureReturnTappedAtMost(_)
            )
        );
        if matches!(
            choice.kind,
            EffectChoiceKind::ReturnUpToGraveyardToHand { .. }
        ) {
            self.return_effect_choice_to_hand(*choice);
            return;
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::TargetGraveyardPermanentToBattlefield { .. }
        ) {
            let battlefield = choice.selected[player.index()].first().copied();
            let moves = self.target_graveyard_return_entries(item, battlefield);
            if !moves.is_empty() {
                self.stage_entries(moves, None);
            }
            return;
        }
        let either_owner = self.graveyard_return_allows_either_owner();
        let aura_delay = self.graveyard_aura_return_delay();
        let movements = choice.selected[player.index()]
            .iter()
            .filter(|r| {
                if let EffectChoiceKind::GraveyardPermanentFromEachPlayer { kinds } = choice.kind {
                    return self.graveyard_return_kind_matches(**r, kinds);
                }
                let (kinds, filter) = match choice.kind {
                    EffectChoiceKind::ReturnDifferentNamedPermanents => {
                        (crate::cards::PERMANENT_KINDS, None)
                    }
                    EffectChoiceKind::GraveyardCreatures { kinds, filter, .. } => (kinds, filter),
                    _ => (1, None),
                };
                self.object_ref(r.card) == **r
                    && self.state.objects[r.card as usize].zone == Zone::Graveyard
                    && (self.state.objects[r.card as usize].owner == player || either_owner)
                    && self.state.objects[r.card as usize].is_card()
                    && self.current_kinds(r.card) & kinds != 0
                    && self.matches_sacrifice_subtypes(
                        r.card,
                        self.state.objects[r.card as usize].card,
                        choice.filter,
                    )
                    && filter.is_none_or(|filter| {
                        self.card_search_filter_matches(*filter, player, r.card)
                    })
            })
            .map(|r| {
                let mut movement = self.entry_move(r.card, Zone::Battlefield, tapped);
                movement.controller = player;
                movement.effect_counter = entry_counter;
                if aura_delay.is_some() {
                    movement.attach_to_controlled_creature = true;
                    movement.exile_on_exit = true;
                }
                movement
            })
            .collect::<Vec<_>>();
        if !movements.is_empty() {
            if let Some(ability) = aura_delay {
                let item = item.clone();
                self.stage_entries_with_cleanup(
                    movements,
                    &item,
                    entries::EntryCleanup::NextStep {
                        step: TriggerStep::End,
                        relation: CastRelation::You,
                        ability,
                    },
                );
            } else if let Some(Instruction::ChooseGraveyardReturnFromEitherWithDeathTrigger {
                ability,
            }) = instruction
            {
                let item = item.clone();
                self.stage_entries_with_cleanup(
                    movements,
                    &item,
                    entries::EntryCleanup::WatchDeath { ability },
                );
            } else {
                self.stage_entries(movements, None);
            }
        }
    }

    pub(super) fn graveyard_land_return_required(&self) -> bool {
        self.state.resolving.as_ref().is_some_and(|resolution| {
            matches!(
                resolution.program.get(resolution.pc.saturating_sub(1)),
                Some(Instruction::ChooseOwnGraveyardLandReturn { .. })
                    | Some(Instruction::ChooseTargetPlayerGraveyardLandReturn { .. })
            )
        })
    }

    fn land_selection_zone(&self, zone: Zone) -> bool {
        let Some(resolution) = self.state.resolving.as_ref() else {
            return false;
        };
        match resolution.program.get(resolution.pc.saturating_sub(1)) {
            Some(Instruction::ChooseOwnGraveyardLandReturn { .. })
            | Some(Instruction::ChooseTargetPlayerGraveyardLandReturn { .. })
            | Some(Instruction::MayChooseAnyGraveyardLandReturn { .. }) => zone == Zone::Graveyard,
            Some(Instruction::PutHandLands { .. }) => zone == Zone::Hand,
            _ => matches!(zone, Zone::Hand | Zone::Graveyard),
        }
    }

    fn land_selection_owner_matches(&self, player: Player, owner: Player) -> bool {
        let Some(resolution) = self.state.resolving.as_ref() else {
            return false;
        };
        match resolution.program.get(resolution.pc.saturating_sub(1)) {
            Some(Instruction::MayChooseAnyGraveyardLandReturn { .. }) => true,
            Some(Instruction::ChooseTargetPlayerGraveyardLandReturn { .. }) => {
                legality_work::rows(&resolution.item.targets)
                    .iter()
                    .any(|bound| {
                        bound.group == resolution.target_group
                            && bound.target == Target::Player(owner)
                    })
            }
            _ => owner == player,
        }
    }

    pub(super) fn start_graveyard_land_return(&mut self, item: &SpellView, tapped: bool) -> bool {
        if !self.state.objects.iter().any(|object| {
            object.zone == Zone::Graveyard
                && self.land_selection_owner_matches(item.controller, object.owner)
                && object.is_card()
                && object.card.is_land()
        }) {
            return false;
        }
        self.start_effect_choice(
            item,
            EffectChoiceKind::LandCards { maximum: 1, tapped },
            PlayerSet::Controller,
            SacrificeFilter::ANY,
            1,
            (!self.graveyard_land_return_required()).then_some(0),
        )
    }

    pub(super) fn start_land_selection(
        &mut self,
        item: &SpellView,
        maximum: u32,
        tapped: bool,
    ) -> bool {
        if maximum == 0 {
            return false;
        }
        self.start_effect_choice_inner(
            item,
            EffectChoiceKind::LandCards { maximum, tapped },
            PlayerSet::Controller,
            SacrificeFilter::ANY,
            0,
            Some(0),
            false,
            None,
        )
    }

    pub(super) fn start_discarded_land_choice(
        &mut self,
        player: Player,
        tapped: bool,
        objects: Vec<ObjectRef>,
    ) {
        if objects.is_empty() {
            return;
        }
        let source = self
            .state
            .resolving
            .as_ref()
            .or_rollback("active resolution")
            .item
            .source
            .or_rollback("effect choice requires object source")
            .object;
        let pc = self.state.active_resolution().pc;
        self.state.active_resolution_mut().choice = Some(Box::new(EffectChoice {
            discarded: Some(objects.into_boxed_slice()),
            skip_to: Some(pc),
            ..EffectChoice::new(source, EffectChoiceKind::DiscardedLand { tapped }, 1)
        }));
        self.state.pending = Pending::EffectChoice { player };
    }
    pub(super) fn finish_land_selection(&mut self) {
        let choice = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .choice
            .take()
            .or_rollback("pending choice");
        if matches!(
            choice.kind.payment_kind(),
            EffectChoiceKind::UntapLands { .. }
        ) {
            let ids: Vec<_> = choice
                .selected
                .iter()
                .flatten()
                .filter(|object| {
                    self.on_battlefield(object.card) && self.object_ref(object.card) == **object
                })
                .map(|object| object.card)
                .collect();
            self.untap_objects(&ids, untap_rules::UntapCause::Effect);
            return;
        }
        let (tapped, discarded) = match choice.kind.payment_kind() {
            EffectChoiceKind::LandCards { tapped, .. } => (tapped, false),
            EffectChoiceKind::DiscardedLand { tapped } => (tapped, true),
            _ => unreachable!(),
        };
        let player = self.state.active_resolution().item.controller;
        let movements = choice.selected[player.index()]
            .iter()
            .filter(|reference| {
                !discarded || self.state.objects[reference.card as usize].zone != Zone::Battlefield
            })
            .map(|reference| {
                assert_eq!(self.object_ref(reference.card), *reference);
                let object = &self.state.objects[reference.card as usize];
                assert!(if discarded {
                    choice
                        .discarded
                        .as_ref()
                        .or_rollback("discarded cards")
                        .contains(reference)
                        && self.current_kinds(reference.card) & 2 != 0
                } else {
                    self.land_selection_owner_matches(player, object.owner)
                        && self.land_selection_zone(object.zone)
                        && object.card.is_land()
                });
                let mut movement = self.entry_move(reference.card, Zone::Battlefield, tapped);
                movement.controller = player;
                movement
            })
            .collect::<Vec<_>>();
        if !movements.is_empty() {
            self.stage_entries(movements, None);
        }
    }

    pub(super) fn return_graveyard_tapped_attacking(
        &mut self,
        object: ObjectRef,
        player: Player,
        counter: Option<CounterKind>,
        delayed_sacrifice: Option<&SpellView>,
    ) {
        let card = &self.state.objects[object.card as usize];
        if self.object_ref(object.card) != object || card.zone != Zone::Graveyard {
            return;
        }
        let mut movement = self.entry_move(object.card, Zone::Battlefield, true);
        movement.controller = player;
        movement.choose_attacking_defender = true;
        movement.effect_counter = counter.map(|kind| (kind, 1));
        if let Some(item) = delayed_sacrifice {
            self.stage_entries_with_delayed_sacrifice(vec![movement], item);
        } else {
            self.stage_entries(vec![movement], None);
        }
    }

    pub(super) fn attacking_return_combat(&self, player: Player) -> bool {
        self.state.active == player
            && matches!(
                self.state.step,
                Step::BeginCombat
                    | Step::Attackers
                    | Step::Blockers
                    | Step::FirstStrikeDamage
                    | Step::CombatDamage
                    | Step::EndCombat
            )
    }
    pub(super) fn start_target_attacking_return(
        &mut self,
        item: &SpellView,
        counter: CounterKind,
    ) -> bool {
        let Some(bound) = item
            .targets
            .iter()
            .copied()
            .find(|&b| self.same_target_object(b) && matches!(b.target, Target::Card(_)))
        else {
            return false;
        };
        let Target::Card(id) = bound.target else {
            unreachable!()
        };
        let reference = self.object_ref(id);
        let player = item.controller;
        self.state.active_resolution_mut().choice = Some(Box::new(EffectChoice {
            selected: std::array::from_fn(|i| {
                if i == player.index() {
                    vec![reference].into()
                } else {
                    Default::default()
                }
            }),
            ..EffectChoice::for_item(item, EffectChoiceKind::TargetAttackingReturn { counter }, 1)
        }));
        self.advance_target_attacking_return()
    }
    fn advance_target_attacking_return(&mut self) -> bool {
        let resolution = self.state.active_resolution();
        let choice = resolution.choice.as_ref().or_rollback("pending choice");
        let EffectChoiceKind::TargetAttackingReturn { counter } = choice.kind.payment_kind() else {
            unreachable!()
        };
        let player = resolution.item.controller;
        let reference = choice.selected[player.index()][0];
        if self.object_ref(reference.card) != reference
            || self.state.objects[reference.card as usize].zone != Zone::Graveyard
        {
            self.state.active_resolution_mut().choice = None;
            return false;
        }
        let combat = self.attacking_return_combat(player);
        if combat
            && choice.hand_defender.is_none()
            && self.state.objects.iter().enumerate().any(|(id, o)| {
                o.zone == Zone::Battlefield
                    && o.controller == player.other()
                    && self.current_kinds(id as CardId) & 64 != 0
            })
        {
            self.state.pending = Pending::HandDefender { player };
            return true;
        }
        let choice = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .choice
            .take()
            .or_rollback("pending choice");
        let mut movement = self.entry_move(reference.card, Zone::Battlefield, true);
        movement.controller = player;
        movement.effect_counter = Some((counter, 1));
        if combat {
            movement.attacking = Some(
                choice
                    .hand_defender
                    .unwrap_or(CombatDefender::Player(player.other())),
            );
        }
        self.stage_entries(vec![movement], None);
        false
    }
    pub(super) fn choose_hand_defender(&mut self, defender: CombatDefender) {
        self.state
            .active_resolution_mut()
            .choice
            .as_mut()
            .or_rollback("pending choice")
            .hand_defender = Some(defender);
        if !self.advance_effect_choice() {
            self.run_program();
        }
    }
    pub(super) fn visit_hand_defenders(&self, emit: &mut impl FnMut(Action) -> bool) -> bool {
        let player = match self.state.resolving.as_ref() {
            Some(value) => value,
            None => return false,
        }
        .item
        .controller;
        if emit(Action::ChooseHandDefender {
            defender: CombatDefender::Player(player.other()),
        }) {
            return true;
        }
        for (id, o) in self.state.objects.iter().enumerate() {
            let battle = self.object_ref(id as CardId);
            if self.battle_can_be_attacked_by(battle, player)
                && emit(Action::ChooseHandDefender {
                    defender: CombatDefender::Battle(battle),
                })
            {
                return true;
            }
            if o.zone == Zone::Battlefield
                && o.controller == player.other()
                && self.current_kinds(id as CardId) & 64 != 0
                && emit(Action::ChooseHandDefender {
                    defender: CombatDefender::Planeswalker(self.object_ref(id as CardId)),
                })
            {
                return true;
            }
        }
        false
    }
    pub(super) fn start_discard_mana_value_life(&mut self, item: &SpellView) -> bool {
        self.start_effect_choice_inner(
            item,
            EffectChoiceKind::Discard,
            PlayerSet::Controller,
            SacrificeFilter::ANY,
            1,
            None,
            false,
            Some(item.damage_event.or_rollback("damaged player").player),
        )
    }
    #[allow(clippy::too_many_arguments)]
    fn start_effect_choice_inner(
        &mut self,
        item: &SpellView,
        kind: EffectChoiceKind,
        players: PlayerSet,
        filter: SacrificeFilter,
        amount: u32,
        optional_skip: Option<usize>,
        greatest: bool,
        discard_mana_value_life: Option<Player>,
    ) -> bool {
        if kind == EffectChoiceKind::SacrificeAsCost {
            assert_ne!(amount, 0, "nonempty sacrifice payment");
        }
        if matches!(
            kind,
            EffectChoiceKind::ExileControlledUntilSourceLeaves { .. }
        ) && !item
            .source
            .is_some_and(|source| self.has_not_left_battlefield(source.object))
        {
            return false;
        }
        if matches!(
            kind.payment_kind(),
            EffectChoiceKind::SacrificeOrDiscard { .. }
        ) {
            assert_eq!(amount, 1, "one alternative resolution cost");
            assert!(matches!(
                players,
                PlayerSet::Controller | PlayerSet::Opponent
            ));
        }
        if matches!(
            kind,
            EffectChoiceKind::RememberPermanents { .. }
                | EffectChoiceKind::RememberPermanentsMatching(_)
                | EffectChoiceKind::RememberOpposingPermanentsWithoutKinds(_)
                | EffectChoiceKind::RememberAnyPermanents
        ) {
            self.state.active_resolution_mut().remembered_objects = None;
            if matches!(
                kind,
                EffectChoiceKind::RememberPermanents {
                    require_battlefield_source: true
                }
            ) && !item.source.is_some_and(|source| {
                self.on_battlefield(source.id) && self.object_ref(source.id) == source.object
            }) {
                self.state.active_resolution_mut().pc += optional_skip.unwrap_or(0);
                return false;
            }
        }
        if matches!(
            kind,
            EffectChoiceKind::ExileCardFromAnyGraveyardRemember
                | EffectChoiceKind::ExileFaceUpDisguiseCreatures
                | EffectChoiceKind::MoveOwnedGraveyardCard {
                    to_bottom: false,
                    ..
                }
        ) {
            self.state.active_resolution_mut().remembered_objects = None;
        }
        if matches!(
            kind,
            EffectChoiceKind::ExileCardFromAnyGraveyardRemember
                | EffectChoiceKind::MoveOwnedGraveyardCard {
                    to_bottom: false,
                    ..
                }
        ) {
            self.state.active_resolution_mut().milled.clear();
        }
        if kind == EffectChoiceKind::ExileGraveyardCreatureForZombieCopy {
            self.state.active_resolution_mut().remembered_copy_recipes = None;
        }
        if kind == EffectChoiceKind::ReturnRememberedCreature {
            assert_eq!(amount, 1, "one remembered creature return");
            assert_eq!(players, PlayerSet::Controller, "captured return controller");
            assert!(optional_skip.is_none(), "remembered return is mandatory");
        }
        if let EffectChoiceKind::DamageAmongTargetGroup {
            group,
            amount: damage,
        } = kind
        {
            assert_eq!(amount, 1, "choose a single damage recipient");
            self.state.active_resolution_mut().remembered_objects = None;
            let mut targets = item.targets.iter().filter_map(|bound| {
                bound.object.filter(|object| {
                    bound.group == group
                        && bound.target == Target::Card(object.card)
                        && self.on_battlefield(object.card)
                        && self.object_ref(object.card) == *object
                })
            });
            let Some(first) = targets.next() else {
                return false;
            };
            if !targets.any(|object| object != first) {
                self.damage_chosen_target(first, damage);
                return false;
            }
        }
        let any_number = kind.any_number_selection();
        if matches!(
            kind,
            EffectChoiceKind::ExileControlledPermanentsRemember
                | EffectChoiceKind::ExileOwnedControlledPermanentsRemember
        ) {
            self.state.active_resolution_mut().milled.clear();
        }
        if any_number {
            assert_eq!(
                players,
                PlayerSet::Controller,
                "any-number resolution choice belongs to the controller"
            );
            assert_eq!(amount, 0, "any-number resolution choice has no minimum");
            assert!(
                optional_skip.is_none(),
                "any-number resolution choice finishes with any subset"
            );
        }
        if matches!(
            kind,
            EffectChoiceKind::ReturnToHandCounting
                | EffectChoiceKind::ReturnCombatDamageContributor
                | EffectChoiceKind::ReturnToHandCountingOtherSubtype(_)
                | EffectChoiceKind::ReturnGraveyardToHandMatching(_)
                | EffectChoiceKind::ReturnGraveyardToHandAsCost(_)
                | EffectChoiceKind::ExileGraveyardAsCostMatching(_)
                | EffectChoiceKind::ReturnControllerGraveyardToHandRememberManaValue(_)
                | EffectChoiceKind::TapAnyUntappedPermanents
                | EffectChoiceKind::BottomHandRememberCount
                | EffectChoiceKind::SacrificeAsCost
                | EffectChoiceKind::SacrificeCreatureCost { .. }
        ) {
            self.state.active_resolution_mut().moved_count = Some(0);
        }
        let resolution = self.state.active_resolution();
        let pc = resolution.pc;
        if matches!(kind, EffectChoiceKind::ExileSourceAndNamed { .. })
            && item.source.is_none_or(|source| {
                self.object_ref(source.id) != source.object
                    || self.state.objects[source.id as usize].zone != Zone::Stack
            })
        {
            self.state.active_resolution_mut().pc =
                pc + optional_skip.or_rollback("optional source cost");
            return false;
        }
        let source = if matches!(
            resolution.program.get(pc.saturating_sub(1)),
            Some(Instruction::MaySacrifice {
                relative_to_grantor: true,
                ..
            })
        ) {
            let Some(grant) = item
                .attachment_trigger
                .as_ref()
                .filter(|event| event.granted)
            else {
                self.state.active_resolution_mut().pc = pc + optional_skip.unwrap_or(0);
                return false;
            };
            grant.grantor
        } else {
            item.source
                .or_rollback("effect choice requires object source")
                .object
        };
        let mut choice = EffectChoice {
            filter: item.words().sacrifice_filter(filter),
            discard_mana_value_life,
            skip_to: optional_skip.map(|skip| pc.checked_add(skip).or_rollback("program offset")),
            ..EffectChoice::new(source, kind, amount)
        };
        if choice
            .skip_to
            .is_some_and(|pc| pc > self.state.active_resolution().program.len())
        {
            transaction::abort("invalid choice offset");
        }
        if let EffectChoiceKind::KeepNonlandTypesThenSacrifice {
            by_controller,
            available,
        } = kind
        {
            for player in [item.controller, item.controller.other()] {
                let chooser = if by_controller {
                    item.controller
                } else {
                    player
                };
                choice.required[chooser.index()] += available[player.index()].count_ones();
            }
            self.state.active_resolution_mut().choice = Some(Box::new(choice));
            return self.advance_effect_choice();
        }
        if matches!(
            kind,
            EffectChoiceKind::GraveyardCreaturesOnePerManaValue { .. }
        ) {
            self.state.active_resolution_mut().choice = Some(Box::new(choice));
            return self.advance_effect_choice();
        }
        if kind == EffectChoiceKind::ExileFromHandGraveyardOrControlledPermanent {
            choice.required[item.controller.index()] = amount;
            self.state.active_resolution_mut().choice = Some(Box::new(choice));
            return self.advance_effect_choice();
        }
        if kind.ordered_permanent_choice() {
            self.prepare_ordered_permanent_choices(&mut choice, item.controller);
            self.state.active_resolution_mut().choice = Some(Box::new(choice));
            return self.advance_effect_choice();
        }
        if kind.chooses_one_creature_per_controller() {
            let mut eligible = [false; 2];
            for (index, object) in self.state.objects.iter().enumerate() {
                let slot = &mut eligible[object.controller.index()];
                if !*slot && self.creature_survives_sweep(index as CardId, kind) {
                    *slot = true;
                }
            }
            choice.required[item.controller.index()] = eligible.into_iter().map(u32::from).sum();
            self.state.active_resolution_mut().choice = Some(Box::new(choice));
            return self.advance_effect_choice();
        }
        // Unfiltered affordability follows the public hand count. A typed
        // restriction makes eligibility private, so retain its phase and quota.
        let private_optional_hand_payment = optional_skip.is_some()
            && filter != SacrificeFilter::ANY
            && (kind == EffectChoiceKind::Discard
                || kind.payment_kind() == EffectChoiceKind::ExileFromHand);
        let mut prohibited = false;
        for player in self.program_players(players, item) {
            if discard_events::is_discard_or_sacrifice(kind)
                && self.resolution_discard_or_sacrifice_prohibited(player)
            {
                prohibited = true;
                continue;
            }
            if kind == EffectChoiceKind::ReturnGreatestManaValueNonlandToHand {
                choice.greatest_value[player.index()] = self
                    .state
                    .objects
                    .iter()
                    .enumerate()
                    .filter_map(|(id, object)| {
                        let id = id as CardId;
                        (object.controller == player && self.on_battlefield(id))
                            .then(|| i128::from(self.object_mana_value(id)))
                    })
                    .max();
            }
            if greatest
                || matches!(
                    kind,
                    EffectChoiceKind::ExileGreatestManaValue
                        | EffectChoiceKind::SacrificeGreatestManaValue
                        | EffectChoiceKind::ExileTargetPlayersGreatestPowerCreature
                )
            {
                let population =
                    if kind == EffectChoiceKind::ExileTargetPlayersGreatestPowerCreature {
                        self.program_players(PlayerSet::Targeted, item).next()
                    } else {
                        Some(player)
                    };
                choice.greatest_value[player.index()] = self
                    .state
                    .objects
                    .iter()
                    .enumerate()
                    .filter(|(id, o)| {
                        o.zone == Zone::Battlefield
                            && Some(o.controller) == population
                            && if kind == EffectChoiceKind::SacrificeGreatestManaValue {
                                // Greatest value describes the controlled set, not
                                // only the subset currently able to be sacrificed.
                                self.effect_choice_candidate_inner(
                                    &choice,
                                    player,
                                    self.object_ref(*id as CardId),
                                    false,
                                )
                            } else if kind == EffectChoiceKind::ExileGreatestManaValue {
                                self.current_kinds(*id as CardId) & 65 != 0
                            } else {
                                self.is_creature(*id as CardId)
                            }
                    })
                    .map(|(id, _)| {
                        if matches!(
                            kind,
                            EffectChoiceKind::ExileGreatestManaValue
                                | EffectChoiceKind::SacrificeGreatestManaValue
                        ) {
                            i128::from(self.object_mana_value(id as CardId))
                        } else {
                            self.object_view(id as CardId).power
                        }
                    })
                    .max();
            }
            if kind == EffectChoiceKind::SacrificeArtifactAndNonartifactCreatures {
                let groups = self
                    .effect_candidates(&choice, player)
                    .fold(0, |groups, object| {
                        groups | artifact_group(self.current_kinds(object.card))
                    });
                choice.required[player.index()] = amount.min(groups.count_ones());
                continue;
            }
            if let EffectChoiceKind::SacrificeDistinctCardTypes(slots)
            | EffectChoiceKind::ReturnGraveyardTypesToHand(slots) = kind
            {
                // Stream the initial matching and stop when every requested
                // slot has a witness, even on a board with many duplicate masks.
                let limit = amount.min(slots.count_ones()) as usize;
                choice.required[player.index()] = ability_evaluation::during_visit(self, || {
                    let masks = self
                        .effect_candidates(&choice, player)
                        .map(|object| u64::from(self.current_kinds(object.card) & slots));
                    linear::filled_slots(masks, limit) as u32
                });
                continue;
            }
            if matches!(kind, EffectChoiceKind::ExileOnePerGraveyardLinked { .. }) {
                choice.amount = self.matching_graveyard_count(|object| {
                    self.effect_choice_candidate(&choice, player, object)
                });
                if choice.amount == 0 {
                    return false;
                }
                continue;
            }
            if kind == EffectChoiceKind::ShuffleFromEachGraveyard {
                let mut counts = [0u32; 2];
                for card in self
                    .state
                    .objects
                    .iter()
                    .filter(|card| card.zone == Zone::Graveyard && card.is_card())
                {
                    let count = &mut counts[card.owner.index()];
                    if *count < amount {
                        *count += 1;
                    }
                }
                choice.required[player.index()] = counts[0]
                    .checked_add(counts[1])
                    .capacity("graveyard choice count exhausted");
                continue;
            }
            if kind == EffectChoiceKind::KeepGraveyardCardsThenExileOthers {
                assert!(amount > 0, "positive graveyard keep count");
                if self
                    .effect_candidates(&choice, player)
                    .nth(amount as usize)
                    .is_some()
                {
                    choice.required[player.index()] = amount;
                }
                continue;
            }
            let available = match kind {
                EffectChoiceKind::GraveyardCreatures { maximum, .. } => self
                    .effect_candidates(&choice, player)
                    .take(maximum as usize)
                    .count(),
                EffectChoiceKind::OrderExiledTypeReplacements => {
                    self.exiled_type_candidates(player).count()
                }
                EffectChoiceKind::TransformPermanent(_)
                | EffectChoiceKind::OrderTransformations(_)
                | EffectChoiceKind::EnteringAuraRecipient { .. }
                | EffectChoiceKind::SacrificeColorsAndCount(_)
                | EffectChoiceKind::FilteredCost {
                    action: crate::cards::CostAction::Sacrifice,
                    ..
                } => ability_evaluation::during_visit(self, || {
                    self.effect_candidates(&choice, player).count()
                }),
                _ => self.effect_candidates(&choice, player).count(),
            };
            if matches!(
                kind,
                EffectChoiceKind::CounterDistribution { .. }
                    | EffectChoiceKind::CounterDistributionForPlayer { .. }
            ) {
                choice.required[player.index()] = if available == 0 { 0 } else { amount };
                continue;
            }
            if let EffectChoiceKind::GraveyardCreatures {
                kinds,
                maximum,
                total_mana_value,
                filter,
            } = kind
                && optional_skip.is_none()
            {
                assert_eq!(
                    players,
                    PlayerSet::Controller,
                    "one exact graveyard return chooser"
                );
                assert!(
                    total_mana_value == u64::MAX || maximum == 1,
                    "a mandatory multi-card choice cannot use a combined mana budget"
                );
                let count = u32::try_from(available.min(maximum as usize))
                    .capacity("choice count exhausted");
                if count == 0 {
                    return false;
                }
                choice.amount = count;
                choice.required[player.index()] = count;
                choice.kind = EffectChoiceKind::GraveyardCreatures {
                    kinds,
                    maximum: count,
                    total_mana_value,
                    filter,
                };
                continue;
            }
            if matches!(
                kind,
                EffectChoiceKind::SacrificeAsCost
                    | EffectChoiceKind::SacrificeCreatureCost { .. }
                    | EffectChoiceKind::ReturnGraveyardToHandAsCost(_)
                    | EffectChoiceKind::ExileGraveyardAsCostMatching(_)
                    | EffectChoiceKind::ExileGraveyardCreatureForZombieCopy
            ) && optional_skip.is_none()
                && available < amount as usize
            {
                return false;
            }
            if available == 0
                && (any_number
                    || kind == EffectChoiceKind::PowerDifferenceBoost
                    || self.graveyard_aura_return_delay().is_some())
            {
                return false;
            }
            if any_number {
                choice.amount = if kind == EffectChoiceKind::DestroyNonbasicLandsForEachPlayer {
                    self.state
                        .objects
                        .iter()
                        .enumerate()
                        .filter(|(id, _)| self.nonbasic_land_choice(self.object_ref(*id as CardId)))
                        .fold(0u8, |seats, (_, land)| {
                            seats | (1 << land.controller.index())
                        })
                        .count_ones()
                } else if let EffectChoiceKind::PhaseOutControlledPermanents { maximum, .. } = kind
                {
                    u32::try_from(available.min(maximum as usize))
                        .capacity("choice count exhausted")
                } else if let EffectChoiceKind::ReturnUpToPermanentsToHand { maximum } = kind {
                    u32::try_from(available.min(maximum as usize))
                        .capacity("choice count exhausted")
                } else {
                    u32::try_from(available).capacity("choice count exhausted")
                };
                continue;
            }
            // Optional private choices always present the same actor/phase,
            // even with no eligible card. The player can decline without revealing
            // whether their hidden hand contains a matching card.
            let private_choice = private_optional_hand_payment
                || matches!(
                    kind,
                    EffectChoiceKind::SacrificeOrDiscard { .. }
                        | EffectChoiceKind::SacrificeOrDiscardCreature
                        | EffectChoiceKind::DiscardOneMatchingOr { .. }
                        | EffectChoiceKind::BottomHand
                        | EffectChoiceKind::HandExileCopy
                        | EffectChoiceKind::HandPlot { .. }
                        | EffectChoiceKind::HandCreature
                        | EffectChoiceKind::HandCreatureAttacking { .. }
                        | EffectChoiceKind::HandCreatureHasteSacrifice { .. }
                        | EffectChoiceKind::HandCreatureAndLand
                        | EffectChoiceKind::HandPermanent { .. }
                        | EffectChoiceKind::HandLand { .. }
                        | EffectChoiceKind::DeployFromHandOrGraveyard { .. }
                        | EffectChoiceKind::DeployFromHandOrGraveyardAtMost { .. }
                        | EffectChoiceKind::DeployAttachmentToSource
                );
            if let Some(skip_to) = choice.skip_to
                && !private_choice
                && available < amount as usize
            {
                self.state.active_resolution_mut().pc = skip_to;
                return false;
            }
            choice.required[player.index()] = if private_choice {
                amount
            } else {
                amount.min(u32::try_from(available).capacity("choice count exhausted"))
            };
        }
        if matches!(kind, EffectChoiceKind::OrderTransformations(_)) {
            choice.amount = choice.required.iter().sum();
        }
        if prohibited
            && choice.required == [0; 2]
            && let Some(skip_to) = choice.skip_to
        {
            self.state.active_resolution_mut().pc = skip_to;
            return false;
        }
        self.state.active_resolution_mut().choice = Some(Box::new(choice));
        self.advance_effect_choice()
    }

    fn prepare_ordered_permanent_choices(&self, choice: &mut EffectChoice, controller: Player) {
        match choice.kind {
            EffectChoiceKind::KeepUpToCreaturesThenSacrificeOthers { affected } => {
                let query = self.characteristic_query();
                for (index, object) in self.state.objects.iter().enumerate() {
                    let seat = object.controller.index();
                    if affected[seat]
                        && choice.required[seat] < choice.amount
                        && object.zone == Zone::Battlefield
                        && query.kinds(index as CardId) & 1 != 0
                    {
                        choice.required[seat] += 1;
                    }
                }
            }
            EffectChoiceKind::KeepCreaturesWithinTotalPower(_) => {
                let query = self.characteristic_query().with_stat_provider_index();
                for (index, object) in self.state.objects.iter().enumerate() {
                    let id = index as CardId;
                    if object.zone == Zone::Battlefield && query.kinds(id) & 1 != 0 {
                        let seat = object.controller.index();
                        choice.required[seat] += 1;
                        choice.negative_power_totals[seat] = choice.negative_power_totals[seat]
                            .checked_add(query.stats(id).power.min(0))
                            .capacity("combined creature power exhausted");
                    }
                }
            }
            EffectChoiceKind::ExileOpposingPermanentsByEachPlayer(minimum) => {
                let available = self
                    .state
                    .objects
                    .iter()
                    .enumerate()
                    .any(|(index, object)| {
                        object.zone == Zone::Battlefield
                            && object.controller != controller
                            && self.object_mana_value(index as CardId) >= minimum
                    });
                choice.required = [u32::from(available); 2];
            }
            _ => unreachable!("ordered permanent choice"),
        }
    }

    fn ordered_permanent_candidate(
        &self,
        choice: &EffectChoice,
        player: Player,
        object: ObjectRef,
        picks: &EffectPicks<'_>,
    ) -> bool {
        let candidate = &self.state.objects[object.card as usize];
        if candidate.zone != Zone::Battlefield
            || self.object_ref(object.card) != object
            || picks.contains(object)
        {
            return false;
        }
        match choice.kind {
            EffectChoiceKind::KeepUpToCreaturesThenSacrificeOthers { affected } => {
                affected[player.index()]
                    && candidate.controller == player
                    && picks
                        .ordered_creature_query
                        .as_deref()
                        .or_rollback("creature choice query")
                        .kinds(object.card)
                        & 1
                        != 0
            }
            EffectChoiceKind::KeepCreaturesWithinTotalPower(maximum) => {
                let query = picks
                    .ordered_creature_query
                    .as_deref()
                    .or_rollback("creature power choice query");
                if candidate.controller != player || query.kinds(object.card) & 1 == 0 {
                    return false;
                }
                // Every negative-power creature remains available when finding
                // a feasible completion. A positive prefix can exceed the cap.
                picks
                    .power
                    .checked_add(query.stats(object.card).power.max(0))
                    .capacity("combined creature power exhausted")
                    <= maximum
            }
            EffectChoiceKind::ExileOpposingPermanentsByEachPlayer(minimum) => {
                candidate.controller
                    != match self.state.resolving.as_ref() {
                        Some(value) => value,
                        None => return false,
                    }
                    .item
                    .controller
                    && self.object_mana_value(object.card) >= minimum
            }
            _ => unreachable!("ordered permanent choice"),
        }
    }

    pub(super) fn can_finish_ordered_permanent_choice(
        &self,
        choice: &EffectChoice,
        player: Player,
    ) -> bool {
        match choice.kind {
            EffectChoiceKind::KeepCreaturesWithinTotalPower(maximum) => {
                let query = self.characteristic_query().with_stat_provider_index();
                choice.selected[player.index()]
                    .iter()
                    .map(|reference| query.stats(reference.card).power)
                    .try_fold(0i128, i128::checked_add)
                    .capacity("combined creature power exhausted")
                    <= maximum
            }
            EffectChoiceKind::KeepUpToCreaturesThenSacrificeOthers { .. }
            | EffectChoiceKind::ExileOpposingPermanentsByEachPlayer(_) => true,
            _ => false,
        }
    }

    pub(super) fn finish_ordered_permanent_choice(&mut self, player: Player) -> bool {
        let choice = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .choice
            .as_mut()
            .or_rollback("pending choice");
        choice.required[player.index()] = u32::try_from(choice.selected[player.index()].len())
            .capacity("permanent choice count exhausted");
        self.advance_effect_choice()
    }

    fn apply_ordered_permanent_choices(&mut self, choice: EffectChoice) {
        match choice.kind {
            EffectChoiceKind::KeepCreaturesWithinTotalPower(_)
            | EffectChoiceKind::KeepUpToCreaturesThenSacrificeOthers { .. } => {
                let affected = match choice.kind {
                    EffectChoiceKind::KeepUpToCreaturesThenSacrificeOthers { affected } => affected,
                    _ => [true; 2],
                };
                let kept = choice
                    .selected
                    .each_ref()
                    .map(|cards| linear::IdSet::objects(cards));
                let query = self.characteristic_query();
                let sacrifices = self
                    .state
                    .objects
                    .iter()
                    .enumerate()
                    .filter_map(|(index, object)| {
                        let id = index as CardId;
                        (affected[object.controller.index()]
                            && object.zone == Zone::Battlefield
                            && query.kinds(id) & 1 != 0
                            && !kept[object.controller.index()]
                                .contains(linear::identity(Some(self.object_ref(id)))))
                        .then_some((object.controller, id))
                    })
                    .collect::<Vec<_>>();
                self.sacrifice_batch(&sacrifices);
            }
            EffectChoiceKind::ExileOpposingPermanentsByEachPlayer(_) => {
                let mut cards = choice
                    .selected
                    .into_iter()
                    .flatten()
                    .map(|reference| reference.card)
                    .collect::<Vec<_>>();
                linear::order(&mut cards, |&id| u128::from(id));
                cards.dedup();
                if !cards.is_empty() {
                    let events = self.move_objects_raw(&cards, Zone::Exile);
                    self.finish_zone_events(&events, &[]);
                }
            }
            _ => unreachable!("ordered permanent choice"),
        }
    }

    pub(super) fn finish_creature_and_land_selection(&mut self) {
        let resolution = self.state.active_resolution_mut();
        let player = resolution.item.controller;
        let choice = resolution.choice.take().or_rollback("pending choice");
        let moves = choice.selected[player.index()]
            .iter()
            .map(|r| {
                assert_eq!(self.object_ref(r.card), *r);
                self.entry_move(r.card, Zone::Battlefield, false)
            })
            .collect();
        self.stage_entries(moves, None);
    }

    fn advance_transform_order(&mut self) -> bool {
        // CR 613.7m. The battlefield stays fixed until all controllers have
        // ordered the timestamps of the exact objects they control.
        let active = self.state.active;
        for player in [active, active.other()] {
            let choice = self
                .state
                .resolving
                .as_ref()
                .or_rollback("active resolution")
                .choice
                .as_ref()
                .or_rollback("pending choice");
            let index = player.index();
            let remaining = choice.required[index] as usize - choice.selected[index].len();
            if remaining > 1 {
                self.state.pending = Pending::EffectChoice { player };
                return true;
            }
            if remaining == 1 {
                let object = ability_evaluation::during_visit(self, || {
                    self.effect_candidates(choice, player)
                        .next()
                        .or_rollback("last transformation timestamp candidate")
                });
                self.state
                    .active_resolution_mut()
                    .choice
                    .as_mut()
                    .or_rollback("pending choice")
                    .selected[index]
                    .push(object);
            }
        }
        let choice = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .choice
            .take()
            .or_rollback("pending choice");
        let objects: Vec<_> = choice.selected[active.index()]
            .iter()
            .chain(&choice.selected[active.other().index()])
            .copied()
            .collect();
        self.transform_permanents(&objects);
        false
    }

    fn advance_graveyard_mana_value_returns(&mut self, values: &'static [u64]) -> bool {
        let resolution = self.state.active_resolution();
        let player = resolution.item.controller;
        let choice = resolution.choice.as_ref().or_rollback("pending choice");
        let selected = &choice.selected[player.index()];
        let previous = selected
            .last()
            .map(|object| self.object_mana_value(object.card));
        let next = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(_, object)| object.zone == Zone::Graveyard && object.owner == player)
            .filter_map(|(id, _)| {
                let object = self.object_ref(id as CardId);
                self.graveyard_return_kind_matches(object, 1)
                    .then(|| self.object_mana_value(object.card))
            })
            .filter(|value| previous.is_none_or(|prior| prior < *value) && values.contains(value))
            .min();
        let Some(current) = next else {
            self.finish_graveyard_return_selection();
            return false;
        };
        let required = selected.len() as u32 + 1;
        let choice = self
            .state
            .active_resolution_mut()
            .choice
            .as_mut()
            .or_rollback("pending choice");
        choice.kind = EffectChoiceKind::GraveyardCreaturesOnePerManaValue {
            values,
            current: Some(current),
        };
        choice.required[player.index()] = required;
        self.state.pending = Pending::EffectChoice { player };
        true
    }

    pub(super) fn advance_effect_choice(&mut self) -> bool {
        if self
            .state
            .resolving
            .as_ref()
            .or_rollback("active resolution")
            .choice
            .as_ref()
            .is_some_and(|c| c.kind == EffectChoiceKind::KeepSharedCreatureTypes)
        {
            return self.advance_keep_shared_types();
        }
        if self
            .state
            .resolving
            .as_ref()
            .or_rollback("active resolution")
            .choice
            .as_ref()
            .is_some_and(|c| matches!(c.kind, EffectChoiceKind::TargetAttackingReturn { .. }))
        {
            return self.advance_target_attacking_return();
        }

        let choice = self
            .state
            .resolving
            .as_ref()
            .or_rollback("active resolution")
            .choice
            .as_ref()
            .or_rollback("pending choice");
        if choice.kind == EffectChoiceKind::ExileFromHandGraveyardOrControlledPermanent {
            let player = self.state.active_resolution().item.controller;
            if choice.selected[player.index()].len() < choice.amount as usize
                && self.effect_candidates(choice, player).next().is_some()
            {
                self.state.pending = Pending::EffectChoice { player };
                return true;
            }
            self.state.active_resolution_mut().choice = None;
            return false;
        }
        if matches!(choice.kind, EffectChoiceKind::OrderTransformations(_)) {
            return self.advance_transform_order();
        }
        if let Some(selection) = &choice.variable_discard {
            for player in [self.state.active, self.state.active.other()] {
                if selection.players[player.index()]
                    && !selection.finished[player.index()]
                    && !self.resolution_discard_or_sacrifice_prohibited(player)
                    && selection
                        .limit
                        .is_none_or(|limit| choice.selected[player.index()].len() < limit)
                    // A single optional discard needs an affirmative action.
                    && (selection.limit != Some(1)
                        || self.effect_candidates(choice, player).next().is_some())
                {
                    self.state.pending = Pending::EffectChoice { player };
                    return true;
                }
            }
        }
        if let EffectChoiceKind::ExileRevealedNonlands { owner } = choice.kind {
            let player = self.state.active_resolution().item.controller;
            if choice.selected[player.index()].len() >= choice.amount as usize {
                return self.finish_revealed_nonland_selection(owner);
            }
        }
        if let EffectChoiceKind::NamedSearch { maximum, .. } = choice.kind.payment_kind() {
            let player = self.state.active_resolution().item.controller;
            if maximum.is_some_and(|maximum| {
                choice.selected[player.index()].len() >= usize::from(maximum)
            }) {
                return self.complete_name_search();
            }
            self.state.pending = Pending::EffectChoice { player };
            return true;
        }
        if let EffectChoiceKind::HandCreatures { maximum } = choice.kind {
            let player = self.state.active_resolution().item.controller;
            if choice.selected[player.index()].len() >= usize::from(maximum) {
                self.enter_selected_cards();
                return false;
            }
            self.state.pending = Pending::EffectChoice { player };
            return true;
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::PhaseOutControlledPermanents { .. }
        ) {
            let controller = self.state.active_resolution().item.controller;
            if choice.selected[controller.index()].len() >= choice.amount as usize {
                self.finish_phase_out_selection();
                return false;
            }
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::ReturnUpToPermanentsToHand { .. }
        ) {
            let controller = self.state.active_resolution().item.controller;
            if choice.selected[controller.index()].len() >= choice.amount as usize {
                self.finish_permanent_return_selection();
                return false;
            }
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::DeployAnyRememberedExiles { .. }
        ) {
            let controller = self.state.active_resolution().item.controller;
            if choice.selected[controller.index()].len() >= choice.amount as usize {
                self.finish_exile_deployment();
                return false;
            }
        }
        if choice.kind.any_number_selection()
            || matches!(
                choice.kind.payment_kind(),
                EffectChoiceKind::CoverUpSearch { .. }
            )
        {
            self.state.pending = Pending::EffectChoice {
                player: self.state.active_resolution().item.controller,
            };
            return true;
        }
        if let EffectChoiceKind::GraveyardCreaturesOnePerManaValue { values, .. } = choice.kind {
            return self.advance_graveyard_mana_value_returns(values);
        }
        let graveyard_return_limit = match choice.kind.payment_kind() {
            EffectChoiceKind::GraveyardCreatures { maximum, .. } => Some(maximum),
            EffectChoiceKind::GraveyardPermanentFromEachPlayer { .. } => Some(choice.amount),
            _ => None,
        };
        if let Some(maximum) = graveyard_return_limit {
            let player = self.state.active_resolution().item.controller;
            if choice.selected[player.index()].len() >= maximum as usize {
                self.finish_graveyard_return_selection();
                return false;
            }
            self.state.pending = Pending::EffectChoice { player };
            return true;
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::TargetGraveyardPermanentToBattlefield { .. }
        ) {
            let player = self.state.active_resolution().item.controller;
            if choice.selected[player.index()].is_empty() {
                self.state.pending = Pending::EffectChoice { player };
                return true;
            }
            self.finish_graveyard_return_selection();
            return false;
        }
        if let EffectChoiceKind::UntapLands { maximum, .. } = choice.kind.payment_kind() {
            let player = self.state.active_resolution().item.controller;
            if choice.selected[player.index()].len() >= usize::from(maximum) {
                self.finish_land_selection();
                return false;
            }
            self.state.pending = Pending::EffectChoice { player };
            return true;
        }
        if matches!(
            choice.kind.payment_kind(),
            EffectChoiceKind::DiscardedLand { .. }
        ) {
            let player = self.state.active_resolution().item.controller;
            if !choice.selected[player.index()].is_empty() {
                self.finish_land_selection();
                return false;
            }
            self.state.pending = Pending::EffectChoice { player };
            return true;
        }
        if let EffectChoiceKind::LandCards { maximum, .. } = choice.kind.payment_kind() {
            let player = self.state.active_resolution().item.controller;
            if choice.selected[player.index()].len() >= maximum as usize {
                self.finish_land_selection();
                return false;
            }
            // The same optional phase is presented even when the hidden hand
            // contains no eligible land; no availability proof is required.
            self.state.pending = Pending::EffectChoice { player };
            return true;
        }
        let first = if matches!(
            choice.kind,
            EffectChoiceKind::ExileOpposingPermanentsByEachPlayer(_)
        ) {
            self.state.active_resolution().item.controller
        } else {
            self.state.active
        };
        for player in [first, first.other()] {
            if choice.selected[player.index()].len() < choice.required[player.index()] as usize {
                self.state.pending = Pending::EffectChoice { player };
                return true;
            }
        }
        if choice.kind == EffectChoiceKind::ReturnOwnGraveyardLands {
            let selected = self
                .state
                .active_resolution_mut()
                .choice
                .take()
                .or_rollback("pending choice")
                .selected;
            let movements = [first, first.other()]
                .into_iter()
                .flat_map(|player| {
                    selected[player.index()]
                        .iter()
                        .map(move |&card| (player, card))
                })
                .filter(|&(player, card)| {
                    self.state.objects[card.card as usize].owner == player
                        && self.graveyard_return_kind_matches(card, 2)
                })
                .map(|(player, card)| {
                    let mut entry = self.entry_move(card.card, Zone::Battlefield, false);
                    entry.controller = player;
                    entry
                })
                .collect::<Vec<_>>();
            if !movements.is_empty() {
                self.stage_entries(movements, None);
            }
            return false;
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::OrderOwnGraveyardTargetsOnTop
                | EffectChoiceKind::OrderOwnGraveyardTargetsOnBottom
        ) {
            let bottom = choice.kind == EffectChoiceKind::OrderOwnGraveyardTargetsOnBottom;
            let resolution = self.state.active_resolution_mut();
            let player = resolution.item.controller;
            let selected = resolution
                .choice
                .take()
                .or_rollback("pending choice")
                .selected;
            self.put_ordered_graveyard_cards_in_library(player, &selected[player.index()], bottom);
            return false;
        }
        if choice.kind == EffectChoiceKind::ShuffleFromEachGraveyard {
            let choice = self
                .state
                .resolving
                .as_mut()
                .or_rollback("active resolution")
                .choice
                .take()
                .or_rollback("pending choice");
            let cards = choice
                .selected
                .into_iter()
                .flatten()
                .filter_map(|object| {
                    let card = &self.state.objects[object.card as usize];
                    (card.zone == Zone::Graveyard
                        && card.is_card()
                        && self.object_ref(object.card) == object)
                        .then_some(object.card)
                })
                .collect::<Vec<_>>();
            self.shuffle_into_owners_libraries(&cards);
            return false;
        }
        if let EffectChoiceKind::DeployRevealedSearchResult {
            to_opponent,
            tapped,
        } = choice.kind
        {
            let owner = self.state.active_resolution().item.controller;
            let moves = choice.selected[owner.index()]
                .iter()
                .copied()
                .filter(|&r| self.exact_search_shuffle_card(owner, r))
                .map(|r| {
                    let mut movement = self.entry_move(r.card, Zone::Battlefield, tapped);
                    movement.controller = if to_opponent { owner.other() } else { owner };
                    movement.public_origin = true;
                    movement
                })
                .collect();
            self.state.active_resolution_mut().choice = None;
            self.stage_entries(moves, None);
            return false;
        }
        if choice.kind == EffectChoiceKind::OrderExiledTypeReplacements {
            let choice = self
                .state
                .resolving
                .as_mut()
                .or_rollback("active resolution")
                .choice
                .take()
                .or_rollback("pending choice");
            let (player, object) = [Player::P0, Player::P1]
                .into_iter()
                .find_map(|player| {
                    choice.selected[player.index()]
                        .first()
                        .map(|object| (player, *object))
                })
                .or_rollback("selected exile receipt");
            self.replace_exiled_type_permanent(player, object);
            return false;
        }
        if choice.kind == EffectChoiceKind::GraveyardTargetForHand {
            let resolution = self.state.active_resolution_mut();
            let selected = resolution
                .choice
                .take()
                .or_rollback("pending choice")
                .selected
                .into_iter()
                .flatten()
                .next();
            resolution.remembered_objects = selected.map(|object| vec![object].into());
            if let Some(object) = selected {
                let movement = self.entry_move(object.card, Zone::Hand, false);
                self.stage_entries(vec![movement], None);
            }
            return false;
        }
        if choice.kind == EffectChoiceKind::ReturnRememberedExileToLibrary {
            let resolution = self.state.active_resolution_mut();
            let selected = resolution
                .choice
                .take()
                .or_rollback("pending choice")
                .selected;
            // Exclude the chosen object even if a replacement keeps it in exile.
            resolution
                .milled
                .retain(|r| !selected.iter().any(|row| row.contains(r)));
            let ids = selected
                .into_iter()
                .flatten()
                .filter(|r| {
                    self.object_ref(r.card) == *r
                        && self.state.objects[r.card as usize].zone == Zone::Exile
                })
                .map(|r| r.card)
                .collect::<Vec<_>>();
            let events = self.move_objects_raw(&ids, Zone::Library);
            self.finish_zone_events(&events, &[]);
            return false;
        }
        if choice.kind == EffectChoiceKind::DeployRememberedExileUnderChooser {
            let resolution = self.state.active_resolution_mut();
            let choice = resolution.choice.take().or_rollback("pending choice");
            if let Some((controller, object)) =
                [first, first.other()].into_iter().find_map(|player| {
                    choice.selected[player.index()]
                        .first()
                        .map(|&object| (player, object))
                })
            {
                // The selected card cannot enter again as part of the remainder,
                // even when its first entry attempt was prohibited or replaced.
                resolution.milled.retain(|&r| r != object);
                if self.object_ref(object.card) == object
                    && self.state.objects[object.card as usize].zone == Zone::Exile
                    && !self.exiled_face_down(object)
                    && self.matches_recovery_filter(
                        crate::cards::RecoveryFilter::Permanent,
                        object.card,
                    )
                {
                    let mut movement = self.entry_move(object.card, Zone::Battlefield, false);
                    movement.controller = controller;
                    movement.public_origin = true;
                    self.stage_entries(vec![movement], None);
                }
            }
            return false;
        }
        if let EffectChoiceKind::ExcludeExiledCardFromCast { maximum_casts } = choice.kind {
            let resolution = self.state.active_resolution_mut();
            let controller = resolution.item.controller;
            let choice = resolution.choice.take().or_rollback("pending choice");
            let excluded = choice.selected[controller.other().index()].first().copied();
            return self.offer_free_casts_after_exclusion(controller, excluded, maximum_casts);
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::CopyRememberedExileCastFree { .. }
                | EffectChoiceKind::CopyRememberedExileCastFreeRepeated { .. }
        ) {
            let resolution = self.state.active_resolution_mut();
            let controller = resolution.item.controller;
            let choice = resolution.choice.take().or_rollback("pending choice");
            let selected = choice.selected[controller.index()].first().copied();
            return selected.is_some_and(|object| {
                self.offer_remembered_exile_copy(controller, object, choice.kind)
            });
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::TransformPermanent(_)
                | EffectChoiceKind::AttemptTransformPermanent(_)
        ) {
            let item = &self.state.active_resolution().item;
            let selected = choice.selected[item.controller.index()]
                .first()
                .copied()
                .filter(|&object| self.can_transform_in_resolution(item, object));
            self.state.active_resolution_mut().choice = None;
            if let Some(object) = selected {
                self.transform_permanent(object);
            }
            return false;
        }
        if choice.kind == EffectChoiceKind::TurnControlledCreatureFaceUp {
            let player = self.state.active_resolution().item.controller;
            let selected = choice.selected[player.index()].first().copied();
            self.state.active_resolution_mut().choice = None;
            if let Some(object) = selected {
                self.turn_manifest_face_up(object, player);
            }
            return false;
        }
        if let EffectChoiceKind::GrowEquippedOrControlledNamedByHand(_) = choice.kind {
            let player = self.state.active_resolution().item.controller;
            let recipient = choice.selected[player.index()].first().copied();
            self.state.active_resolution_mut().choice = None;
            if let Some(object) = recipient {
                let amount = self.hand_count(player) as i128;
                self.state.objects[object.card as usize].growth += Stats {
                    power: amount,
                    toughness: amount,
                };
            }
            return false;
        }
        if let EffectChoiceKind::UnattachEquipmentTapBearer(keywords) = choice.kind {
            let resolution = self.state.active_resolution_mut();
            let player = resolution.item.controller;
            let source = resolution.item.source.map(|source| source.object);
            let selected = resolution
                .choice
                .take()
                .or_rollback("pending choice")
                .selected;
            if let (Some(&equipment), Some(source)) = (selected[player.index()].first(), source)
                && let Some(bearer) = self.state.objects[equipment.card as usize].attached_to
                && self.unattach(equipment)
            {
                self.refresh_controllers();
                self.tap_objects_as(player, &[bearer.card]);
                self.grant_keyword_effects(&[bearer.card], source, keywords);
            }
            return false;
        }
        if choice.kind == EffectChoiceKind::GrantChosenGraveyardSpellCast {
            let resolution = self.state.active_resolution_mut();
            let choice = resolution.choice.take().or_rollback("pending choice");
            let item = &resolution.item;
            if let Some(&object) = choice.selected[item.controller.index()].first() {
                let item = item.clone();
                self.grant_paid_graveyard_cast_this_turn(
                    &item,
                    graveyard_paid_casts::PaidGraveyardGrant::ExactCard {
                        object,
                        own_creature_target_surcharge: 0,
                        play_tapped: false,
                    },
                );
            }
            return false;
        }
        if let EffectChoiceKind::Cipher { ability } = choice.kind {
            let item = self.state.active_resolution().item.clone();
            let selected = choice.selected[item.controller.index()].first().copied();
            self.state.active_resolution_mut().choice = None;
            if let Some(recipient) = selected {
                self.encode_spell(&item, recipient, ability);
            }
            return false;
        }
        if choice.kind == EffectChoiceKind::DrawChosenCreatureToxic {
            let controller = self.state.active_resolution().item.controller;
            let amount = choice.selected[controller.index()]
                .first()
                .map_or(0, |object| {
                    self.characteristic_query().toxic_value(object.card)
                });
            self.state.active_resolution_mut().choice = None;
            self.draw_many(controller, u128::from(amount));
            return false;
        }
        if choice.kind == EffectChoiceKind::CloakFromHand {
            let player = self.state.active_resolution().item.controller;
            let selected = choice.selected[player.index()].first().copied();
            self.state.active_resolution_mut().choice = None;
            if selected.is_some() {
                self.obscure_private_hand_selection(player);
            }
            self.stage_hidden_cloaks(player, selected);
            return false;
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::DeployFromHandOrGraveyard { .. }
                | EffectChoiceKind::DeployFromHandOrGraveyardAtMost { .. }
                | EffectChoiceKind::DeployAttachmentToSource
        ) {
            let player = self.state.active_resolution().item.controller;
            let object = choice.selected[player.index()][0];
            let kind = choice.kind;
            let source = choice.source;
            self.state.active_resolution_mut().choice = None;
            let mut entry = self.entry_move(object.card, Zone::Battlefield, false);
            assert_eq!(
                entry.before.reference, object,
                "selected exact deployment card"
            );
            entry.controller = player;
            if let Some((_, _, counters)) = kind.hand_or_graveyard_deployment() {
                entry.effect_counter = Some(counters);
            } else {
                entry.specified_attachment =
                    Some(entries::EntryAttachmentTarget::Permanent(source));
            }
            self.stage_entries(vec![entry], None);
            return false;
        }
        if let EffectChoiceKind::SaddleRider(effect) = choice.kind {
            self.finish_saddle_rider_choice(effect);
            return false;
        }
        if choice.kind == EffectChoiceKind::HandCreatureAndLand {
            self.finish_creature_and_land_selection();
            return false;
        }
        if choice.kind.payment_kind() == EffectChoiceKind::CoverUpGraveyardCard {
            let player = self.state.active_resolution().item.controller;
            let selected = choice.selected[player.index()].first().copied();
            if let Some(reference) = selected {
                let owner = self.state.objects[reference.card as usize].owner;
                let name = self.object_name(reference.card);
                let events = self.move_objects_raw(&[reference.card], Zone::Exile);
                self.finish_zone_events(&events, &[]);
                let choice = self
                    .state
                    .resolving
                    .as_mut()
                    .or_rollback("active resolution")
                    .choice
                    .as_mut()
                    .or_rollback("pending choice");
                choice.kind = EffectChoiceKind::CoverUpSearch {
                    owner,
                    name,
                    remember_exiles: false,
                    draw_for_hand: true,
                };
                choice.selected[player.index()].clear();
                self.state.pending = Pending::EffectChoice { player };
                return true;
            }
            self.state.active_resolution_mut().choice = None;
            return false;
        }
        if matches!(
            choice.kind.payment_kind(),
            EffectChoiceKind::HandToTop | EffectChoiceKind::BottomHand
        ) {
            self.finish_hand_library_choice();
            return false;
        }
        if matches!(
            choice.kind.payment_kind(),
            EffectChoiceKind::HandPlot { .. }
        ) {
            let player = self.state.active_resolution().item.controller;
            let reference = choice.selected[player.index()][0];
            self.state.active_resolution_mut().choice = None;
            let event = self.move_object(reference.card, Zone::Exile);
            self.commit_plotted_move(&event);
            return false;
        }
        if matches!(
            choice.kind.payment_kind(),
            EffectChoiceKind::HandExileCopy
                | EffectChoiceKind::HandCreature
                | EffectChoiceKind::HandCreatureAttacking { .. }
                | EffectChoiceKind::HandCreatureHasteSacrifice { .. }
                | EffectChoiceKind::HandPermanent { .. }
                | EffectChoiceKind::HandLand { .. }
        ) {
            let controller = self.state.active_resolution().item.controller;
            let player = match (choice.kind.payment_kind(), &self.state.pending) {
                (EffectChoiceKind::HandPermanent { .. }, Pending::EffectChoice { player }) => {
                    *player
                }
                _ => controller,
            };
            let Some(reference) = choice.selected[player.index()].first().copied() else {
                if let Some(frame) = self
                    .state
                    .resolving
                    .as_mut()
                    .or_rollback("active resolution")
                    .search_result
                    .as_mut()
                    && frame.capture_next_entry
                {
                    frame.capture_next_entry = false;
                    frame.closed = true;
                }
                self.state.active_resolution_mut().choice = None;
                return false;
            };
            if choice.kind.payment_kind() == EffectChoiceKind::HandExileCopy {
                let definition = self.state.objects[reference.card as usize].card;
                self.state.active_resolution_mut().choice = None;
                let events = self.move_objects_raw(&[reference.card], Zone::Exile);
                let copied = events
                    .iter()
                    .any(|e| e.moved && e.destination == Zone::Exile);
                self.finish_zone_events(&events, &[]);
                if copied {
                    let mut recipe = CopyRecipe::new(definition);
                    recipe.exceptions = CopyExceptions::GOLEM;
                    self.stage_copy_creation(player, recipe, 1);
                }
                return false;
            }
            let enchantment = choice.kind.payment_kind() == EffectChoiceKind::HandCreature
                && self.state.objects[reference.card as usize].card.kind_mask() & 32 != 0;
            let forced_tapped = matches!(
                choice.kind.payment_kind(),
                EffectChoiceKind::HandLand { tapped: true }
                    | EffectChoiceKind::HandPermanent { tapped: true, .. }
            );
            let tapped_and_attacking = enchantment
                || matches!(choice.kind, EffectChoiceKind::HandCreatureAttacking { .. });
            if tapped_and_attacking
                && self.attacking_return_combat(player)
                && choice.hand_defender.is_none()
            {
                let mut defenders = 0;
                self.visit_hand_defenders(&mut |_| {
                    defenders += 1;
                    defenders > 1
                });
                if defenders > 1 {
                    self.state.pending = Pending::HandDefender { player };
                    return true;
                }
                self.state
                    .active_resolution_mut()
                    .choice
                    .as_mut()
                    .or_rollback("pending choice")
                    .hand_defender = Some(CombatDefender::Player(player.other()));
            }
            let choice = self
                .state
                .resolving
                .as_mut()
                .or_rollback("active resolution")
                .choice
                .take()
                .or_rollback("pending choice");
            let mut movement = self.entry_move(
                reference.card,
                Zone::Battlefield,
                forced_tapped || tapped_and_attacking,
            );
            movement.controller = player;
            movement.attach_equipment_to = choice
                .equipment_recipient
                .map(entries::EquipmentAttachment::AfterEntry);
            movement.attacking = choice.hand_defender;
            movement.life_bonus = choice
                .entry_life_bonus
                .map(|(subtype, life)| (player, subtype, life));
            let follow_up = if matches!(
                choice.kind.payment_kind(),
                EffectChoiceKind::HandCreatureHasteSacrifice { .. }
            ) {
                HandEntryFollowUp::HasteAndSacrifice
            } else {
                choice
                    .hand_entry_filter
                    .map_or(HandEntryFollowUp::None, |entry| entry.follow_up)
            };
            if follow_up == HandEntryFollowUp::None {
                self.stage_entries(vec![movement], None);
            } else {
                if follow_up == HandEntryFollowUp::HasteAndSacrifice {
                    movement.keywords_after = Some((choice.source, Keywords::HASTE));
                    movement.keywords_after_permanent = true;
                }
                let item = self.state.active_resolution().item.clone();
                self.stage_entries_with_delayed_sacrifice(vec![movement], &item);
            }
            return false;
        }
        let choice = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .choice
            .take()
            .or_rollback("pending choice");
        if choice.kind == EffectChoiceKind::KeepGraveyardCardsThenExileOthers {
            let ids: Vec<_> = self
                .state
                .objects
                .iter()
                .enumerate()
                .filter_map(|(id, object)| {
                    let seat = object.owner.index();
                    (choice.required[seat] != 0
                        && object.zone == Zone::Graveyard
                        && object.is_card()
                        && !choice.selected[seat].contains(&self.object_ref(id as CardId)))
                    .then_some(id as CardId)
                })
                .collect();
            let events = self.move_objects_raw(&ids, Zone::Exile);
            self.finish_zone_events(&events, &[]);
            return false;
        }
        if choice.kind == EffectChoiceKind::ChooseCreatureForOpponentToControl {
            let controller = self.state.active_resolution().item.controller;
            let transfers: Vec<_> = [Player::P0, Player::P1]
                .into_iter()
                .flat_map(|player| {
                    choice.selected[player.index()]
                        .iter()
                        .copied()
                        .map(move |object| (player, object))
                })
                .filter(|&(player, object)| {
                    self.on_battlefield(object.card)
                        && self.object_ref(object.card) == object
                        && self.state.objects[object.card as usize].controller == player
                        && self.is_creature(object.card)
                })
                .map(|(_, object)| (object, controller))
                .collect();
            self.record_fixed_control_batch(transfers);
            return false;
        }
        if let EffectChoiceKind::SacrificeUnlessLoseLife { affected, life, .. } = choice.kind {
            let sacrifices: Vec<_> = [self.state.active, self.state.active.other()]
                .into_iter()
                .filter_map(|player| {
                    choice.selected[player.index()]
                        .first()
                        .map(|object| (player, object.card))
                })
                .collect();
            if !sacrifices.is_empty() {
                // No game actions can intervene between these APNAP selections.
                assert!(self.sacrifice_cost_batch_atomic(&sacrifices));
            }
            self.lose_life_simultaneously(std::array::from_fn(|i| {
                if affected[i] && choice.selected[i].is_empty() {
                    i128::from(life)
                } else {
                    0
                }
            }));
            return false;
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::KeepNonlandTypesThenSacrifice { .. }
        ) {
            let query = self.characteristic_query();
            let sacrifices = self
                .state
                .objects
                .iter()
                .enumerate()
                .filter_map(|(i, o)| {
                    let card = i as CardId;
                    (self.on_battlefield(card)
                        && query.kinds(card) & 2 == 0
                        && !choice
                            .selected
                            .iter()
                            .any(|kept| kept.contains(&self.object_ref(card))))
                    .then_some((o.controller, card))
                })
                .collect::<Vec<_>>();
            self.sacrifice_batch(&sacrifices);
            return false;
        }
        if let EffectChoiceKind::KeepOneOfKindsThenSacrificeOthers(kinds) = choice.kind {
            let query = self.characteristic_query();
            let sacrifices = self
                .state
                .objects
                .iter()
                .enumerate()
                .filter_map(|(index, object)| {
                    let id = index as CardId;
                    (object.zone == Zone::Battlefield
                        && query.kinds(id) & kinds != 0
                        && !choice.selected[object.controller.index()]
                            .contains(&self.object_ref(id)))
                    .then_some((object.controller, id))
                })
                .collect::<Vec<_>>();
            self.sacrifice_batch(&sacrifices);
            return false;
        }
        if choice.kind == EffectChoiceKind::KeepNonlandThenReturnOthers {
            let query = self.characteristic_query();
            let cards: Vec<_> = self
                .state
                .objects
                .iter()
                .enumerate()
                .filter_map(|(index, object)| {
                    let id = index as CardId;
                    (self.on_battlefield(id)
                        && query.kinds(id) & 2 == 0
                        && !choice.selected[object.controller.index()]
                            .contains(&self.object_ref(id)))
                    .then_some(id)
                })
                .collect();
            let events = self.move_objects_raw(&cards, Zone::Hand);
            self.finish_zone_events(&events, &[]);
            return false;
        }
        if choice.kind.ordered_permanent_choice() {
            self.apply_ordered_permanent_choices(*choice);
            return false;
        }
        if choice.kind == EffectChoiceKind::CopyCastSpellToOtherCreature {
            let resolution = self.state.active_resolution_mut();
            resolution.remembered_objects = None;
            let item = resolution.item.clone();
            if let Some(&recipient) = choice.selected[item.controller.index()].first() {
                self.copy_cast_spell_to_creature(&item, recipient);
            }
            return false;
        }
        if choice.kind == EffectChoiceKind::CopyCastSpellToEachOtherCreature {
            let resolution = self.state.active_resolution_mut();
            resolution.remembered_objects = None;
            let item = resolution.item.clone();
            // The sole required seat already records who ordered and controls the copies.
            let controller = [Player::P0, Player::P1]
                .into_iter()
                .find(|player| choice.required[player.index()] != 0)
                .or_rollback("controller of the ordered spell copies");
            self.copy_cast_spell_to_creatures(
                &item,
                controller,
                &choice.selected[controller.index()],
            );
            return false;
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::CopyControlledNonlegendaryPermanent { .. }
                | EffectChoiceKind::CopyOtherControlledCastTarget
        ) {
            let item = self.state.active_resolution().item.clone();
            if let Some(&object) = choice.selected[item.controller.index()].first() {
                let recipe = self.copiable_recipe(object);
                if choice.kind != EffectChoiceKind::CopyOtherControlledCastTarget {
                    self.record_optional_ability_use(&item);
                }
                self.stage_copy_creation(item.controller, recipe, 1);
            }
            return false;
        }
        if choice.kind.chooses_one_creature_per_controller() {
            let player = self.state.active_resolution().item.controller;
            let survivors = &choice.selected[player.index()];
            let remaining = self
                .state
                .objects
                .iter()
                .enumerate()
                .filter_map(|(index, object)| {
                    let card = index as CardId;
                    let reference = self.object_ref(card);
                    (object.zone == Zone::Battlefield
                        && self.is_creature(card)
                        && !survivors.contains(&reference))
                    .then_some((object.controller, reference))
                });
            if choice.kind == EffectChoiceKind::KeepOneCreatureForEachPlayerThenSacrifice {
                let sacrifices = remaining
                    .map(|(controller, object)| (controller, object.card))
                    .collect::<Vec<_>>();
                self.sacrifice_batch(&sacrifices);
            } else {
                let destroyed = remaining.map(|(_, object)| object).collect::<Vec<_>>();
                self.destroy_objects_outcome(destroyed);
            }
            return false;
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::RememberPermanents { .. }
                | EffectChoiceKind::RememberPermanentsMatching(_)
                | EffectChoiceKind::RememberOpposingPermanentsWithoutKinds(_)
                | EffectChoiceKind::RememberAnyPermanents
        ) {
            let mut selected: Vec<_> = choice.selected.into_iter().flatten().collect();
            linear::order(&mut selected, |&r| linear::identity(Some(r)));
            self.state.active_resolution_mut().remembered_objects =
                (!selected.is_empty()).then(|| selected.into());
            return false;
        }
        if let EffectChoiceKind::ControllerGraveyardNonlegendaryCreature { types, counter } =
            choice.kind
        {
            let item = &self.state.active_resolution().item;
            if let Some(object) = choice.selected.iter().flatten().copied().next()
                && self.nonlegendary_creature_in_graveyard(object, item.controller)
            {
                let movement =
                    self.return_adding_creature_types(item, object.card, types, Some(counter));
                self.stage_entries(vec![movement], None);
            }
            return false;
        }
        if let EffectChoiceKind::ReturnAttachmentRecipient { attachment } = choice.kind {
            let player = self.state.active_resolution().item.controller;
            self.finish_returned_attachment(
                attachment,
                choice.selected[player.index()].first().copied(),
                player,
            );
            return false;
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::MoveOwnedGraveyardCard { .. }
                | EffectChoiceKind::PutOwnedGraveyardCardOnTop { .. }
                | EffectChoiceKind::ExileDiscardBatchForCast
        ) {
            let player = self.state.active_resolution().item.controller;
            let Some(&object) = choice.selected[player.index()].first() else {
                return false;
            };
            let destination = match choice.kind {
                EffectChoiceKind::PutOwnedGraveyardCardOnTop { .. } => {
                    Some(LibraryDestination::Top)
                }
                EffectChoiceKind::MoveOwnedGraveyardCard {
                    to_bottom: true, ..
                } => Some(LibraryDestination::Bottom),
                _ => None,
            };
            let moved = if let Some(destination) = destination {
                self.move_object_to_library_position(object, destination)
                    .is_some()
            } else {
                let event = self.move_object(object.card, Zone::Exile);
                let moved = event.moved && event.destination == Zone::Exile;
                if moved {
                    if choice.kind == EffectChoiceKind::ExileDiscardBatchForCast {
                        let expiry = ExilePlayExpiry::Turn(self.state.turn);
                        if let Some(permission) = self.grant_exile_play_permission_with_expiry(
                            player,
                            event.after,
                            None,
                            expiry,
                        ) {
                            permission.cast_only = true;
                        }
                    } else {
                        let resolution = self.state.active_resolution_mut();
                        resolution.milled.push(event.after);
                        resolution.remembered_objects = Some(vec![event.after].into());
                    }
                }
                moved
            };
            if !moved && let Some(skip) = choice.skip_to {
                self.state.active_resolution_mut().pc = skip;
            }
            return false;
        }
        if choice.kind == EffectChoiceKind::EquipmentRecipient {
            let player = self.state.active_resolution().item.controller;
            if let Some(&recipient) = choice.selected[player.index()].first() {
                self.attach_equipment(choice.source, recipient);
            }
            return false;
        }
        if let EffectChoiceKind::EnteringAuraRecipient { aura } = choice.kind {
            let player = self.state.active_resolution().item.controller;
            if let Some(&recipient) = choice.selected[player.index()].first() {
                self.move_exact_source_aura(aura, recipient);
            }
            return false;
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::ControlledAttachmentRecipient(_)
                | EffectChoiceKind::RememberedEquipmentRecipient
        ) {
            let selection = if choice.kind == EffectChoiceKind::RememberedEquipmentRecipient {
                return_attachment::ControlledEquipmentSelection::One(None)
            } else {
                return_attachment::ControlledEquipmentSelection::Any
            };
            let item = self.state.active_resolution().item.clone();
            return choice.selected[item.controller.index()]
                .first()
                .is_some_and(|&recipient| {
                    self.start_controlled_equipment_selection(&item, recipient, selection)
                });
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::ReflexiveEquipmentRecipient { .. }
        ) {
            let item = self.state.active_resolution().item.clone();
            if let Some(&recipient) = choice.selected[item.controller.index()].first() {
                return self.choose_reflexive_equipment(&item, recipient);
            }
            return false;
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::AttachedEquipmentToDestroy { .. }
        ) {
            let player = self.state.active_resolution().item.controller;
            if let Some(&equipment) = choice.selected[player.index()].first() {
                self.destroy_objects_outcome([equipment]);
            }
            return false;
        }
        if choice.kind == EffectChoiceKind::ReturnRememberedCreature {
            let resolution = self.state.active_resolution_mut();
            let player = resolution.item.controller;
            resolution.remembered_objects = None;
            if let Some(&object) = choice.selected[player.index()].first() {
                let mut movement = self.entry_move(object.card, Zone::Battlefield, false);
                movement.controller = player;
                self.stage_entries(vec![movement], None);
            }
            return false;
        }
        if choice.kind == EffectChoiceKind::ReturnCraftedCreatureAttacking {
            let player = self.state.active_resolution().item.controller;
            if let Some(&object) = choice.selected[player.index()].first()
                && self.crafted_exiled_creature(choice.source, object)
            {
                let mut movement = self.entry_move(object.card, Zone::Battlefield, true);
                movement.controller = player;
                movement.choose_attacking_defender = true;
                self.stage_entries(vec![movement], None);
            }
            return false;
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::ExileControlledLinked
                | EffectChoiceKind::ExileBlockingOpponentLinked(_)
                | EffectChoiceKind::ExileGraveyardLinked
                | EffectChoiceKind::ExileFromHandLinked
                | EffectChoiceKind::ExileFromHandLinkedFaceDownLook
        ) {
            let item = self.state.active_resolution().item.clone();
            let origin = match choice.kind {
                EffectChoiceKind::ExileControlledLinked
                | EffectChoiceKind::ExileBlockingOpponentLinked(_) => Zone::Battlefield,
                EffectChoiceKind::ExileGraveyardLinked => Zone::Graveyard,
                EffectChoiceKind::ExileFromHandLinked
                | EffectChoiceKind::ExileFromHandLinkedFaceDownLook => Zone::Hand,
                _ => unreachable!(),
            };
            let ids = choice
                .selected
                .into_iter()
                .flatten()
                .filter(|&object| {
                    self.state.objects[object.card as usize].zone == origin
                        && self.object_ref(object.card) == object
                })
                .map(|object| object.card)
                .collect::<Vec<_>>();
            if let EffectChoiceKind::ExileBlockingOpponentLinked(link) = choice.kind {
                let events = self.move_objects_raw(&ids, Zone::Exile);
                self.remember_ability_linked_exile_events(&item, link, &events);
                self.finish_zone_events(&events, &[]);
                return false;
            }
            let viewers = (choice.kind == EffectChoiceKind::ExileFromHandLinkedFaceDownLook)
                .then_some(1 << item.controller.index());
            self.exile_objects_linked_with_visibility(&item, &ids, viewers);
            return false;
        }
        if let EffectChoiceKind::LinkedCreature {
            other_power,
            other_toughness,
        } = choice.kind
        {
            let controller = self.state.active_resolution().item.controller;
            let selected = choice.selected[controller.index()].first().copied();
            self.finish_chosen_creature(
                selected,
                Stats {
                    power: i128::from(other_power),
                    toughness: i128::from(other_toughness),
                },
            );
            return false;
        }
        let resolution = self.state.active_resolution();
        let instruction = resolution.program.get(resolution.pc.saturating_sub(1));
        if instruction == Some(&Instruction::Exploit) {
            let item = resolution.item.clone();
            if let Some(&victim) = choice.selected[item.controller.index()].first() {
                self.complete_exploit(&item, victim);
            }
            return false;
        }
        match instruction.copied() {
            Some(Instruction::MaySacrifice { remember, .. }) => {
                let player = resolution.item.controller;
                let reflexive = matches!(
                    resolution.program.get(resolution.pc),
                    Some(Instruction::Reflexive { .. })
                );
                let selected = choice.selected[player.index()].first().copied();
                let paid = selected.and_then(|object| self.paid_sacrifice(player, object));
                let active = self.state.active_resolution_mut();
                let Some(event) = paid else {
                    active.pc = choice.skip_to.or_rollback("optional sacrifice cost");
                    return false;
                };
                let before = &event.before;
                match remember {
                    SacrificeValue::None => {}
                    SacrificeValue::ManaValue => {
                        active.sacrificed_mana_value = Some(before.source_mana_value)
                    }
                    SacrificeValue::CardTypes => {
                        active
                            .facts
                            .get_or_insert_with(Default::default)
                            .sacrificed_card_types = Some(before.kinds);
                    }
                    SacrificeValue::Power { double_for } => {
                        let power = if double_for.is_some_and(|subtype| before.has_subtype(subtype))
                        {
                            before
                                .power
                                .checked_mul(2)
                                .capacity("sacrificed power exhausted")
                        } else {
                            before.power
                        };
                        if reflexive {
                            active.item.sacrificed_power = Some(Box::new(power));
                        } else {
                            active.sacrificed_power = Some(Box::new(power));
                        }
                    }
                }
                return false;
            }
            Some(Instruction::MaySacrificeMatchingTargetCardType { .. }) => {
                let player = resolution.item.controller;
                if choice.selected[player.index()]
                    .first()
                    .and_then(|&object| self.paid_sacrifice(player, object))
                    .is_none()
                {
                    self.state.active_resolution_mut().pc =
                        choice.skip_to.or_rollback("optional sacrifice");
                }
                return false;
            }
            Some(Instruction::OpponentMaySacrificeMatchingCardType { skip_if_paid }) => {
                let player = resolution.item.controller.other();
                if choice.selected[player.index()]
                    .first()
                    .and_then(|&object| self.paid_sacrifice(player, object))
                    .is_some()
                {
                    let resolution = self.state.active_resolution_mut();
                    let skip_to = resolution
                        .pc
                        .checked_add(skip_if_paid)
                        .or_rollback("program offset");
                    assert!(skip_to <= resolution.program.len());
                    resolution.pc = skip_to;
                }
                return false;
            }
            _ => {}
        }
        // A ward cost is paid as one event: revalidate the complete selection
        // before making any sacrifice, including live restrictions.
        let ward = self
            .state
            .resolving
            .as_ref()
            .or_rollback("active resolution")
            .program
            .get(self.state.active_resolution().pc.saturating_sub(1))
            .is_some_and(|i| matches!(i, Instruction::CounterRelatedUnlessSacrifice { .. }));
        if ward {
            let valid = choice.selected.iter().enumerate().all(|(seat, rows)| {
                let player = if seat == 0 { Player::P0 } else { Player::P1 };
                let mut empty = choice.clone();
                empty.selected = Default::default();
                rows.iter()
                    .all(|&r| self.effect_choice_candidate(&empty, player, r))
            });
            let sacrifices: Vec<_> = [self.state.active, self.state.active.other()]
                .into_iter()
                .flat_map(|p| choice.selected[p.index()].iter().map(move |r| (p, r.card)))
                .collect();
            if !valid || !self.sacrifice_cost_batch_atomic(&sacrifices) {
                let related = self.state.active_resolution().item.related_stack;
                if let Some(related) = related {
                    self.counter_stack_item(related.id, false);
                }
            }
            return false;
        }
        if matches!(
            choice.kind.payment_kind(),
            EffectChoiceKind::ReturnToHand
                | EffectChoiceKind::ReturnCombatDamageContributor
                | EffectChoiceKind::ReturnToHandCounting
                | EffectChoiceKind::ReturnToHandCountingOtherSubtype(_)
                | EffectChoiceKind::ReturnGraveyardToHand { .. }
        ) {
            self.return_effect_choice_to_hand(*choice);
            return false;
        }
        let exile_destination = match choice.kind {
            EffectChoiceKind::MoveFaceUpExileToGraveyard { .. }
            | EffectChoiceKind::MoveExiledAdventureToGraveyard { .. } => Some(Zone::Graveyard),
            EffectChoiceKind::ReturnOwnedCounteredExileToHand(_) => Some(Zone::Hand),
            _ => None,
        };
        if let Some(destination) = exile_destination {
            let player = self.state.active_resolution().item.controller;
            if let Some(&object) = choice.selected[player.index()].first()
                && self.object_ref(object.card) == object
                && self.state.objects[object.card as usize].zone == Zone::Exile
            {
                self.move_object(object.card, destination);
            }
            return false;
        }
        if let Some((pair, condition)) = meld::selected_pair(choice.kind) {
            let player = self.state.active_resolution().item.controller;
            let partner = choice.selected[player.index()].first().copied();
            self.meld_chosen_pair(player, choice.source, partner, pair, condition);
            return false;
        }
        if choice.kind == EffectChoiceKind::ExileFromHandOrControlledPermanent {
            let ids: Vec<_> = [Player::P0, Player::P1]
                .into_iter()
                .flat_map(|player| {
                    choice.selected[player.index()]
                        .iter()
                        .map(move |&object| (player, object))
                })
                .filter_map(|(player, object)| {
                    self.can_exile_from_hand_or_controlled_permanent(player, object)
                        .then_some(object.card)
                })
                .collect();
            let events = self.move_objects_raw(&ids, Zone::Exile);
            self.finish_zone_events(&events, &[]);
            return false;
        }
        if let EffectChoiceKind::ReturnUnchosenGraveyardTargetsToHand { group } = choice.kind {
            let item = &self.state.active_resolution().item;
            let mut kept = linear::IdSet::default();
            for &object in choice.selected.iter().flatten() {
                kept.insert(linear::identity(Some(object)));
            }
            let mut returned = linear::IdSet::default();
            let ids: Vec<_> = self
                .graveyard_return_targets_in_group(item, Some(group))
                .filter_map(|object| {
                    let exact = linear::identity(Some(object));
                    (!kept.contains(exact) && returned.insert(exact)).then_some(object.card)
                })
                .collect();
            let events = self.move_objects_raw(&ids, Zone::Hand);
            self.finish_zone_events(&events, &[]);
            return false;
        }
        if let EffectChoiceKind::CountersOnChosenPermanent { kind, amount } = choice.kind {
            let player = self.state.active_resolution().item.controller;
            if let Some(&recipient) = choice.selected[player.index()].first()
                && self.on_battlefield(recipient.card)
                && self.object_ref(recipient.card) == recipient
            {
                self.effect_counter_by(
                    recipient.card,
                    kind,
                    amount,
                    player,
                    replacements::ResumeMode::Program,
                );
            }
            return false;
        }
        if let EffectChoiceKind::CountersOnTarget { kind, amount, .. } = choice.kind {
            let changes = choice
                .selected
                .iter()
                .flatten()
                .map(|&object| (object, Counters::of(kind, u64::from(amount))))
                .collect();
            self.effect_counters(changes, replacements::ResumeMode::Program);
            return false;
        }
        if let EffectChoiceKind::CounterDistribution { kind, .. }
        | EffectChoiceKind::CounterDistributionForPlayer { kind, .. } = choice.kind
        {
            self.apply_distributed_counters(choice.selected.map(Into::into), kind);
            return false;
        }
        if let EffectChoiceKind::RememberedEntrantCounter(kind) = choice.kind {
            if let Some(&recipient) = choice.selected.iter().flatten().next() {
                self.record_remembered_counter_recipient(kind, recipient);
            }
            return false;
        }
        if let EffectChoiceKind::DamageAmongTargetGroup { amount, .. }
        | EffectChoiceKind::DamageChosenPermanent(amount) = choice.kind
        {
            if let Some(&target) = choice.selected.iter().flatten().next() {
                self.damage_chosen_target(target, amount);
            }
            return false;
        }
        if choice.kind == EffectChoiceKind::TransferSuspectToEventCreature {
            if let Some(&object) = choice.selected.iter().flatten().next() {
                self.transfer_suspect(choice.source, object);
            }
            return false;
        }
        if choice.kind.payment_kind() == EffectChoiceKind::PowerDifferenceBoost {
            let controller = self.state.active_resolution().item.controller;
            let selected = &choice.selected[controller.index()];
            let amount = match selected.as_slice() {
                [one, other] => self
                    .stats(one.card)
                    .power
                    .abs_diff(self.stats(other.card).power),
                [_] => 0,
                _ => unreachable!("the mandatory choice selects one or two creatures"),
            };
            self.state.active_resolution_mut().power_difference =
                Some(Box::new(PowerDifferenceView {
                    recipients: Box::from(selected.as_slice()),
                    amount: i128::try_from(amount).capacity("power difference exhausted"),
                    source: choice.source,
                }));
            self.draw_many(controller, amount);
        } else if choice.kind.payment_kind() == EffectChoiceKind::CopyExiledTriggerCreature {
            let item = self.state.active_resolution().item.clone();
            if let Some(&card) = choice.selected[item.controller.index()].first()
                && self.object_ref(card.card) == card
                && self.state.objects[card.card as usize].zone == Zone::Exile
                && let Some(recipient) = item.targets.iter().find_map(|bound| {
                    if self.same_target_object(*bound) {
                        bound.object.filter(|r| {
                            self.on_battlefield(r.card)
                                && self.state.objects[r.card as usize].is_token()
                        })
                    } else {
                        None
                    }
                })
            {
                let mut recipe = CopyRecipe::new(self.state.objects[card.card as usize].card);
                recipe.overrides = Some(CopyOverrides {
                    keywords: Keywords::FLYING,
                    ..CopyOverrides::NONE
                });
                self.apply_temporary_copy(recipient, recipe, CopyDeadline::EndOfTurn);
            }
        } else if let EffectChoiceKind::ExileSourceAndNamed { amount, .. } = choice.kind {
            let item = self.state.active_resolution().item.clone();
            let selected = &choice.selected[item.controller.index()];
            // Validate every component before committing any movement. An
            // interrupted/replayed choice must not partially pay a stale cost.
            let source_valid = item.source.is_some_and(|source| {
                self.object_ref(source.id) == source.object
                    && self.state.objects[source.id as usize].zone == Zone::Stack
            });
            let eligible = EffectChoice {
                selected: Default::default(),
                ..(*choice).clone()
            };
            let unique = linear::IdSet::objects(selected).len() == selected.len();
            if !source_valid
                || selected.len() != usize::from(amount)
                || !unique
                || !selected
                    .iter()
                    .all(|&r| self.effect_choice_candidate(&eligible, item.controller, r))
            {
                self.state.active_resolution_mut().pc =
                    choice.skip_to.or_rollback("optional resolution cost");
                return false;
            }
            let failure_pc = choice.skip_to.or_rollback("optional resolution cost");
            let checkpoint = self.atomic_zone_cost_checkpoint(Some(failure_pc));
            let mut moves = Vec::with_capacity(selected.len() + 1);
            moves.push((
                item.source
                    .or_rollback("valid resolution cost source")
                    .object,
                Zone::Exile,
            ));
            moves.extend(selected.iter().map(|&reference| (reference, Zone::Exile)));
            let Some(plans) = self.plan_atomic_zone_cost(&moves) else {
                self.state.active_resolution_mut().pc = failure_pc;
                return false;
            };
            if plans
                .iter()
                .any(|(_, plan)| !plan.prevented && plan.destination == Zone::Battlefield)
            {
                self.stage_atomic_zone_cost(plans, checkpoint);
            } else if let Some(events) = self.commit_atomic_zone_cost(plans) {
                self.finish_zone_events(&events, &[]);
            } else {
                self.state.active_resolution_mut().pc = failure_pc;
            }
        } else if let EffectChoiceKind::Blight(amount) | EffectChoiceKind::BlightCost(amount) =
            choice.kind
        {
            let choices: Vec<_> = [self.state.active, self.state.active.other()]
                .into_iter()
                .flat_map(|p| {
                    choice.selected[p.index()]
                        .iter()
                        .copied()
                        .map(move |object| (p, object))
                })
                .collect();
            if choice.blight_copy_attacking
                && let Some((player, object)) = choices.first().copied()
            {
                self.remember_blight_copy(object, player);
            }
            self.blight_counters(
                choices,
                amount,
                matches!(choice.kind, EffectChoiceKind::Blight(_)),
                replacements::ResumeMode::Program,
            );
        } else if let kind @ EffectChoiceKind::AmassArmy { .. } = choice.kind.payment_kind() {
            let item = self.state.active_resolution().item.clone();
            // The owned selection seat is the amassing player. The resolving
            // ability retains its original controller, which can be another player.
            if let Some((player, recipient)) =
                [Player::P0, Player::P1].into_iter().find_map(|player| {
                    choice.selected[player.index()]
                        .first()
                        .copied()
                        .map(|recipient| (player, recipient))
                })
            {
                self.finish_amass_choice(&item, player, recipient, kind);
            }
        } else if let EffectChoiceKind::EmpowerJace(amount) = choice.kind.payment_kind() {
            if let Some(recipient) = choice.selected[self
                .state
                .resolving
                .as_ref()
                .or_rollback("active resolution")
                .item
                .controller
                .index()]
            .first()
            .copied()
            {
                let player = self.state.active_resolution().item.controller;
                self.finish_empower_jace(player, recipient, amount);
            }
        } else if choice.kind.payment_kind() == EffectChoiceKind::ExileCreatureAndGraveyard {
            let item = &self.state.active_resolution().item;
            let player = item
                .targets
                .iter()
                .find_map(|bound| match bound.target {
                    Target::Player(player) => Some(player),
                    _ => None,
                })
                .or_rollback("targeted player");
            let mut ids: Vec<_> = self
                .state
                .objects
                .iter()
                .enumerate()
                .filter(|(_, object)| {
                    object.zone == Zone::Graveyard && object.owner == player && object.is_card()
                })
                .map(|(id, _)| id as CardId)
                .collect();
            ids.extend(
                choice.selected[player.index()]
                    .iter()
                    .map(|reference| reference.card),
            );
            let events = self.move_objects_raw(&ids, Zone::Exile);
            self.finish_zone_events(&events, &[]);
        } else if matches!(
            choice.kind.payment_kind(),
            EffectChoiceKind::ExileGraveyard
                | EffectChoiceKind::ExileControlled
                | EffectChoiceKind::ExileFromHand
                | EffectChoiceKind::ExileCardFromAnyGraveyard
                | EffectChoiceKind::ExileGreatestManaValue
        ) || matches!(
            choice.kind.payment_kind(),
            EffectChoiceKind::TapPermanents(_)
        ) {
            if matches!(
                choice.kind.payment_kind(),
                EffectChoiceKind::ExileGraveyard
                    | EffectChoiceKind::ExileControlled
                    | EffectChoiceKind::ExileFromHand
                    | EffectChoiceKind::ExileCardFromAnyGraveyard
                    | EffectChoiceKind::ExileGreatestManaValue
            ) {
                let ids: Vec<_> = choice
                    .selected
                    .iter()
                    .flat_map(|rows| rows.iter().map(|r| r.card))
                    .collect();
                if choice.kind == EffectChoiceKind::ExileGraveyardCreatureForZombieCopy
                    && !ids.is_empty()
                {
                    let recipes: Vec<_> = ids
                        .iter()
                        .map(|&id| {
                            CopyRecipe::black_zombie_from_card(self.state.objects[id as usize].card)
                        })
                        .collect();
                    // A paid cost still counts if a replacement modifies its destination.
                    self.state.active_resolution_mut().remembered_copy_recipes =
                        Some(recipes.into());
                }
                let events = self.move_objects_raw(&ids, Zone::Exile);
                if matches!(
                    choice.kind,
                    EffectChoiceKind::ExileGraveyardAsCostMatching(_)
                ) {
                    self.state.active_resolution_mut().moved_count = Some(ids.len() as u64);
                }
                if matches!(
                    choice.kind,
                    EffectChoiceKind::ExileFromHand
                        | EffectChoiceKind::ExileFromHandWithPlaySurcharge(_)
                ) {
                    let moved = events
                        .iter()
                        .filter(|event| {
                            event.moved
                                && event.before.zone == Zone::Hand
                                && event.destination == Zone::Exile
                        })
                        .count();
                    self.state.active_resolution_mut().moved_count = Some(moved as u64);
                }
                if choice.kind == EffectChoiceKind::ExileCardFromAnyGraveyardRemember {
                    let mut actual: Vec<_> = events
                        .iter()
                        .filter(|event| event.moved && event.destination == Zone::Exile)
                        .map(|event| event.after)
                        .collect();
                    linear::order(&mut actual, |&r| linear::identity(Some(r)));
                    let resolving = self.state.active_resolution_mut();
                    // Both conditional exile instructions and linked-object instructions
                    // can follow this choice. Remember only completed moves.
                    resolving.milled = actual.as_slice().into();
                    resolving.remembered_objects = (!actual.is_empty()).then(|| actual.into());
                }
                if let EffectChoiceKind::ExileFromHandWithPlaySurcharge(surcharge) = choice.kind {
                    for event in &events {
                        if event.moved && event.destination == Zone::Exile {
                            self.grant_taxed_exile_play(event.before.owner, event.after, surcharge);
                        }
                    }
                }
                if matches!(
                    choice.kind,
                    EffectChoiceKind::ExileNoncreatureNonlandFromGraveyard { .. }
                ) {
                    let item = self.state.active_resolution().item.clone();
                    for event in &events {
                        if event.moved && event.destination == Zone::Exile {
                            self.grant_linked_waterbend_cast(&item, event.after);
                        }
                    }
                }
                self.finish_zone_events(&events, &[]);
            } else {
                let taps = [Player::P0, Player::P1].into_iter().flat_map(|player| {
                    choice.selected[player.index()]
                        .iter()
                        .map(move |object| (player, object.card))
                });
                self.tap_objects_by(taps);
            }
        } else if matches!(
            choice.kind.payment_kind(),
            EffectChoiceKind::SacrificeOrDiscard { .. }
        ) {
            // The resolving packet captures the payer/cause. A legal chosen cost
            // is paid even if its zone-change destination is replaced.
            let controller = self.state.active_resolution().item.controller;
            let (payer, reference) = [Player::P0, Player::P1]
                .into_iter()
                .find_map(|player| {
                    choice.selected[player.index()]
                        .first()
                        .map(|&object| (player, object))
                })
                .or_rollback("one chosen payer");
            assert_eq!(self.object_ref(reference.card), reference);
            if self.state.objects[reference.card as usize].zone == Zone::Hand {
                self.discard_batch_caused(&[reference.card], None, Some(controller));
            } else {
                self.sacrifice_batch(&[(payer, reference.card)]);
            }
        } else if choice.kind.payment_kind() == EffectChoiceKind::Discard {
            let ids: Vec<_> = [self.state.active, self.state.active.other()]
                .into_iter()
                .flat_map(|p| choice.selected[p.index()].iter().map(|object| object.card))
                .collect();
            let mana_value: i128 = ids
                .iter()
                .map(|&id| i128::from(self.object_mana_value(id)))
                .sum();
            let cause = self.state.active_resolution().item.controller;
            let after = choice
                .variable_discard
                .map(|selection| match selection.draw_bonus {
                    Some(bonus) => discard_events::DiscardAfter::DrawActual {
                        players: selection.players,
                        bonus,
                    },
                    None => discard_events::DiscardAfter::RememberActual,
                });
            self.discard_batch_with_after(&ids, None, Some(cause), after);
            if let Some(player) = choice.discard_mana_value_life {
                if let Some(context) = self
                    .state
                    .entry_batch
                    .as_mut()
                    .and_then(|b| b.discard_context.as_mut())
                {
                    context.after =
                        Some(discard_events::DiscardAfter::LoseLife(player, mana_value));
                } else {
                    self.lose_life(player, mana_value);
                }
            }
        } else {
            let sacrifices: Vec<_> = [self.state.active, self.state.active.other()]
                .into_iter()
                .flat_map(|p| {
                    choice.selected[p.index()]
                        .iter()
                        .map(move |object| (p, object.card))
                })
                .collect();
            if choice.kind == EffectChoiceKind::Sacrifice
                && choice.greatest_value.iter().any(Option::is_some)
            {
                let power = self
                    .sacrifice_effect_batch_outcome(&sacrifices)
                    .into_iter()
                    .filter(|event| event.sacrificed_by.is_some())
                    .map(|event| event.before.power)
                    .try_fold(0i128, |sum, power| sum.checked_add(power))
                    .capacity("sacrificed power exhausted");
                self.state.active_resolution_mut().sacrificed_power = Some(Box::new(power));
                return false;
            }
            if choice.kind == EffectChoiceKind::SacrificeElseDiscard {
                // Save which players could select before any simultaneous departure.
                // The regular discard continuation runs after the entire sacrifice event.
                self.state.active_resolution_mut().discards =
                    choice.required.map(|amount| usize::from(amount == 0));
                self.sacrifice_batch(&sacrifices);
                return false;
            }
            if choice.kind.counts_sacrifices() {
                let actual = self
                    .sacrifice_effect_batch_outcome(&sacrifices)
                    .iter()
                    .filter(|event| event.sacrificed_by.is_some())
                    .count();
                self.state.active_resolution_mut().moved_count = Some(actual as u64);
                return false;
            }
            if matches!(
                choice.kind,
                EffectChoiceKind::SacrificeAsCost
                    | EffectChoiceKind::SacrificeCreatureCost { .. }
                    | EffectChoiceKind::SacrificeCombatDamageDealer
            ) {
                let exact = choice
                    .selected
                    .iter()
                    .flatten()
                    .all(|&object| self.object_ref(object.card) == object);
                if exact && !sacrifices.is_empty() && self.sacrifice_cost_batch_atomic(&sacrifices)
                {
                    let paid = u64::try_from(sacrifices.len())
                        .capacity("sacrifice payment count exhausted");
                    self.state.active_resolution_mut().moved_count = Some(paid);
                } else if let Some(skip_to) = choice.skip_to {
                    self.state.active_resolution_mut().pc = skip_to;
                }
                return false;
            }
            let remembers_controller_sacrifice = self
                .state
                .resolving
                .as_ref()
                .or_rollback("active resolution")
                .program
                .iter()
                .any(|instruction| {
                    matches!(
                        instruction,
                        Instruction::CreateTokenIfControllerSacrificed(_)
                    )
                });
            let controller = self.state.active_resolution().item.controller;
            let controller_subject = choice.selected[controller.index()].first().copied();
            if remembers_controller_sacrifice {
                self.state.active_resolution_mut().moved_count = Some(0);
            }
            if !sacrifices.is_empty() {
                if self
                    .state
                    .resolving
                    .as_ref()
                    .or_rollback("active resolution")
                    .program
                    .iter()
                    .any(|instruction| {
                        instruction.reads_amount(|value| value == AmountValue::SacrificedPower)
                    })
                {
                    // Capture before ANY selected permanent leaves (including lords),
                    // and before linked zone events can suspend this program.
                    let power = sacrifices
                        .iter()
                        .map(|&(_, id)| self.stats(id).power)
                        .try_fold(0i128, |sum, value| sum.checked_add(value))
                        .capacity("sacrificed power exhausted");
                    self.state.active_resolution_mut().sacrificed_power = Some(Box::new(power));
                }
                if self
                    .state
                    .resolving
                    .as_ref()
                    .or_rollback("active resolution")
                    .program
                    .iter()
                    .any(Instruction::reads_sacrificed_toughness)
                {
                    let toughness = sacrifices
                        .iter()
                        .map(|&(_, id)| self.stats(id).toughness)
                        .try_fold(0i128, |sum, n| sum.checked_add(n))
                        .capacity("sacrificed toughness exhausted");
                    self.state.active_resolution_mut().item.sacrificed_toughness =
                        Some(Box::new(toughness));
                }
                self.sacrifice_batch(&sacrifices);
                if remembers_controller_sacrifice {
                    let succeeded = controller_subject.is_some_and(|object| {
                        self.object_ref(object.card) != object || !self.on_battlefield(object.card)
                    });
                    self.state.active_resolution_mut().moved_count = Some(u64::from(succeeded));
                }
            }
        }
        false
    }

    pub(super) fn finish_permanent_return_selection(&mut self) {
        let choice = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .choice
            .take()
            .or_rollback("pending choice");
        self.return_effect_choice_to_hand(*choice);
    }

    fn return_effect_choice_to_hand(&mut self, mut choice: EffectChoice) {
        let selected = std::mem::take(&mut choice.selected);
        let ids: Vec<_> = [self.state.active, self.state.active.other()]
            .into_iter()
            .flat_map(|player| {
                selected[player.index()]
                    .iter()
                    .copied()
                    .map(move |object| (player, object))
            })
            .filter_map(|(player, object)| {
                self.effect_choice_candidate(&choice, player, object)
                    .then_some(object.card)
            })
            .collect();
        if matches!(
            choice.kind,
            EffectChoiceKind::ReturnControllerGraveyardToHandRememberManaValue(_)
        ) && let Some(&chosen) = ids.first()
        {
            let value = self.object_mana_value(chosen);
            self.state.active_resolution_mut().moved_count = Some(value);
        }
        if !ids.is_empty() {
            let events = self.move_objects_raw(&ids, Zone::Hand);
            if matches!(
                choice.kind,
                EffectChoiceKind::ReturnCombatDamageContributor
                    | EffectChoiceKind::ReturnGraveyardToHandAsCost(_)
            ) {
                // The chosen return is a resolution cost (CR 118.11–12).
                // A replacement can modify the move without undoing its payment.
                self.state.active_resolution_mut().moved_count = Some(ids.len() as u64);
            }
            if matches!(
                choice.kind,
                EffectChoiceKind::ReturnToHandCounting
                    | EffectChoiceKind::ReturnToHandCountingOtherSubtype(_)
                    | EffectChoiceKind::ReturnGraveyardToHandMatching(_)
            ) {
                let count = events
                    .iter()
                    .filter(|event| {
                        event.moved
                            && event.destination == Zone::Hand
                            && match choice.kind {
                                EffectChoiceKind::ReturnToHandCountingOtherSubtype(subtype) => {
                                    event.before.reference != choice.source
                                        && event.before.has_subtype(subtype)
                                }
                                _ => true,
                            }
                    })
                    .count();
                self.state.active_resolution_mut().moved_count = Some(count as u64);
            }
            self.finish_zone_events(&events, &[]);
        }
    }

    pub(super) fn finish_hand_library_choice(&mut self) {
        let choice = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .choice
            .take()
            .or_rollback("pending choice");
        let bottom = choice.kind.payment_kind() == EffectChoiceKind::BottomHand;
        let mut ids = Vec::new();
        for player in [self.state.active, self.state.active.other()] {
            let previous_len = ids.len();
            ids.extend(
                choice.selected[player.index()]
                    .iter()
                    .filter_map(|reference| {
                        let object = &self.state.objects[reference.card as usize];
                        (object.zone == Zone::Hand
                            && object.owner == player
                            && object.generation == reference.generation
                            && object.is_card())
                        .then_some(reference.card)
                    }),
            );
            if ids.len() != previous_len {
                self.obscure_private_hand_selection(player);
                if !bottom {
                    self.forget_library_top(player);
                }
            }
        }
        if ids.is_empty() {
            return;
        }
        let events = if bottom {
            let events = self.move_objects_to_library_bottom(&ids, false);
            if choice.kind == EffectChoiceKind::BottomHandRememberCount {
                let moved = events
                    .iter()
                    .filter(|event| event.moved && event.destination == Zone::Library)
                    .count() as u64;
                self.state.active_resolution_mut().moved_count = Some(moved);
            }
            events
        } else {
            self.move_objects_raw(&ids, Zone::Library)
        };
        if !bottom {
            for event in &events {
                let owner = event.before.owner;
                if event.moved
                    && event.destination == Zone::Library
                    && self.top_library_card(owner) == Some(event.after.card)
                    && self.object_ref(event.after.card) == event.after
                {
                    self.remember_private_library_top(owner, owner, event.after);
                }
            }
        }
        self.finish_zone_events(&events, &[]);
    }

    pub(super) fn finish_sacrifice_selection(&mut self) {
        let resolution = self.state.active_resolution_mut();
        let player = resolution.item.controller;
        let choice = resolution.choice.take().or_rollback("pending choice");
        let spec = AdditionalCost {
            kind: EffectChoiceKind::Sacrifice,
            filter: choice.filter,
        };
        let sacrifices: Vec<_> = choice.selected[player.index()]
            .iter()
            .copied()
            .filter(|&object| {
                self.resolution_payment_candidate(spec, player, choice.source, object)
            })
            .map(|object| (player, object.card))
            .collect();
        if !sacrifices.is_empty() {
            let events = self
                .sacrifice_cost_batch_events(&sacrifices)
                .or_rollback("validated sacrifice selections");
            let actual = events
                .iter()
                .filter(|event| event.sacrificed_by == Some(player));
            let resolution = self.state.active_resolution_mut();
            resolution.moved_count = Some(actual.clone().count() as u64);
            if choice.kind == EffectChoiceKind::SacrificeSelectionForPower {
                let power = actual
                    .map(|event| event.before.power)
                    .try_fold(0i128, |sum, power| sum.checked_add(power))
                    .capacity("sacrificed power exhausted");
                resolution.sacrificed_power = Some(Box::new(power));
            }
        }
    }

    fn damage_chosen_target(&mut self, object: ObjectRef, amount: i32) {
        let resolution = self.state.active_resolution_mut();
        resolution.remembered_objects = Some(vec![object].into());
        let source = self.program_damage_source(&self.state.active_resolution().item);
        if self.on_battlefield(object.card) && self.object_ref(object.card) == object {
            self.apply_damage_batch(&[DamageEvent {
                source,
                target: Target::Card(object.card),
                amount: i128::from(amount),
                combat: false,
                preventable: true,
            }]);
        }
    }

    pub(super) fn finish_exile_deployment(&mut self) {
        let resolution = self.state.active_resolution_mut();
        let controller = resolution.item.controller;
        let choice = resolution.choice.take().or_rollback("pending choice");
        let selected = linear::IdSet::objects(&choice.selected[controller.index()]);
        // Keep batch order independent of click order, including replacement
        // decisions for two or more simultaneous entrants.
        let moves = self
            .state
            .active_resolution()
            .milled
            .iter()
            .copied()
            .filter(|&object| {
                selected.contains(linear::identity(Some(object)))
                    && self.object_ref(object.card) == object
                    && self.state.objects[object.card as usize].zone == Zone::Exile
                    && !self.exiled_face_down(object)
            })
            .map(|object| {
                let mut movement = self.entry_move(object.card, Zone::Battlefield, false);
                movement.controller = controller;
                movement.public_origin = true;
                movement
            })
            .collect();
        self.state.active_resolution_mut().milled.clear();
        self.stage_entries(moves, None);
    }

    pub(super) fn finish_tap_selection(&mut self) {
        let resolution = self.state.active_resolution_mut();
        let player = resolution.item.controller;
        let mut choice = resolution.choice.take().or_rollback("pending choice");
        let selected = std::mem::take(&mut choice.selected[player.index()]);
        let taps = selected
            .into_iter()
            .filter(|&object| self.effect_choice_candidate(&choice, player, object))
            .map(|object| (player, object.card))
            .collect::<Vec<_>>();
        let count = self.tap_objects_by(taps) as u64;
        self.state.active_resolution_mut().moved_count = Some(count);
    }

    pub(super) fn finish_reflexive_graveyard_exile(&mut self, ability: u16) {
        let resolution = self.state.active_resolution_mut();
        let player = resolution.item.controller;
        let choice = resolution.choice.take().or_rollback("pending choice");
        let ids: Vec<_> = choice.selected[player.index()]
            .iter()
            .map(|object| object.card)
            .collect();
        if ids.is_empty() {
            return;
        }
        let events = self.move_objects_raw(&ids, Zone::Exile);
        self.finish_zone_events(&events, &[]);
        let item = self.state.active_resolution().item.clone();
        self.queue_reflexive_objects(
            &item,
            ability,
            events.iter().filter_map(|event| {
                (event.moved && event.destination == Zone::Exile).then_some(event.after)
            }),
        );
    }

    pub(super) fn finish_lore_counter_selection(&mut self) {
        let resolution = self.state.active_resolution_mut();
        let player = resolution.item.controller;
        let mut choice = resolution.choice.take().or_rollback("pending choice");
        let EffectChoiceKind::RemoveLoreForSourceCounters(kind) = choice.kind else {
            unreachable!("lore counter selection");
        };
        let selected = std::mem::take(&mut choice.selected[player.index()]);
        let lore = Counters::of(CounterKind::Lore, 1);
        let mut removed = 0;
        for object in selected {
            if self.effect_choice_candidate(&choice, player, object) {
                self.pay_counters(object.card, &lore);
                removed += 1;
            }
        }
        if removed != 0 {
            self.effect_counters(
                vec![(choice.source, Counters::of(kind, removed))],
                replacements::ResumeMode::Program,
            );
        }
    }

    pub(super) fn choose_effect_object(&mut self, player: Player, object: ObjectRef) {
        if self
            .state
            .resolving
            .as_ref()
            .or_rollback("active resolution")
            .choice
            .as_ref()
            .is_some_and(|c| matches!(c.kind, EffectChoiceKind::ColorCounter { .. }))
        {
            self.choose_color_counter_recipient(object);
            self.run_program();
            return;
        }
        let choice = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .choice
            .as_mut()
            .or_rollback("pending choice");
        if matches!(
            choice.kind,
            EffectChoiceKind::CounterDistribution { .. }
                | EffectChoiceKind::CounterDistributionForPlayer { .. }
        ) {
            choice.skip_to = None;
        }
        if let Some(search) = &mut choice.exile_search {
            search.remaining.remove(&object);
        }
        let sequential_exile =
            choice.kind == EffectChoiceKind::ExileFromHandGraveyardOrControlledPermanent;
        choice.selected[player.index()].push(object);
        if sequential_exile {
            let events = self.move_objects_raw(&[object.card], Zone::Exile);
            self.finish_zone_events(&events, &[]);
        }
        if !self.advance_effect_choice() {
            self.run_program();
        }
    }

    pub(super) fn paid_sacrifice(
        &mut self,
        player: Player,
        object: ObjectRef,
    ) -> Option<ZoneChange> {
        if self.object_ref(object.card) != object {
            return None;
        }
        // “If you do” checks payment (CR 118.12). “When you do” needs the
        // actual sacrifice (CR 603.12), even if a replacement changes its destination.
        let event = self
            .sacrifice_cost_batch_events(&[(player, object.card)])?
            .pop()?;
        let resolution = self.state.active_resolution();
        let reflexive = matches!(
            resolution.program.get(resolution.pc),
            Some(Instruction::Reflexive { .. })
        );
        (!reflexive || event.sacrificed_by.is_some()).then_some(event)
    }

    pub(super) fn decline_effect_payment(&mut self) {
        let player = self.semantic_actor().or_rollback("effect choice actor");
        let choice = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .choice
            .as_mut()
            .or_rollback("pending choice");
        if matches!(
            choice.kind,
            EffectChoiceKind::SacrificeUnlessLoseLife {
                required: false,
                ..
            }
        ) {
            choice.required[player.index()] = 0;
            if !self.advance_effect_choice() {
                self.run_program();
            }
            return;
        }
        if let Some(selection) = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .choice
            .as_mut()
            .or_rollback("pending choice")
            .variable_discard
            .as_mut()
        {
            selection.finished[player.index()] = true;
            if !self.advance_effect_choice() {
                self.run_program();
            }
            return;
        }
        let choice = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .choice
            .take()
            .or_rollback("pending choice");
        if let EffectChoiceKind::DiscardOneMatchingOr { otherwise, .. } = choice.kind {
            self.state.active_resolution_mut().discards[player.index()] = usize::from(otherwise);
            self.run_program();
            return;
        }
        if matches!(
            choice.kind,
            EffectChoiceKind::HandPermanent { .. }
                | EffectChoiceKind::HandCreature
                | EffectChoiceKind::HandCreatureAttacking { .. }
                | EffectChoiceKind::HandCreatureHasteSacrifice { .. }
                | EffectChoiceKind::HandLand { .. }
                | EffectChoiceKind::DeployFromHandOrGraveyard { .. }
                | EffectChoiceKind::DeployFromHandOrGraveyardAtMost { .. }
                | EffectChoiceKind::DeployAttachmentToSource
        ) && let Some(frame) = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .search_result
            .as_mut()
            && frame.capture_next_entry
        {
            frame.capture_next_entry = false;
            frame.closed = true;
        }
        let resolution = self.state.active_resolution();
        if matches!(choice.kind, EffectChoiceKind::SacrificeOrDiscard { .. })
            && let Some(sequence) = &resolution.repeated_life_choice
        {
            self.lose_life(player, i128::from(sequence.life));
            self.run_program();
            return;
        }
        let ward_victim = resolution
            .program
            .get(resolution.pc.saturating_sub(1))
            .is_some_and(|instruction| {
                matches!(
                    instruction,
                    Instruction::CounterRelatedUnlessSacrifice { .. }
                )
            })
            .then_some(resolution.item.related_stack)
            .flatten();
        self.state.active_resolution_mut().pc = choice.skip_to.or_rollback("optional payment");
        if let Some(victim) = ward_victim {
            self.counter_stack_item(victim.id, false);
        }
        self.run_program();
    }

    pub(super) fn exile_then_search_same_name(
        &mut self,
        item: &SpellView,
        instruction: Instruction,
    ) {
        let [bound] = item.targets.as_slice() else {
            return;
        };
        let Target::Card(id) = bound.target else {
            return;
        };
        let object = &self.state.objects[id as usize];
        let expected_zone = match instruction {
            Instruction::ExileTargetAndSearchItsController { .. }
            | Instruction::ExileTargetAndSearchControllerIfExiledSubtype(_) => Zone::Battlefield,
            _ => Zone::Graveyard,
        };
        if !self.same_target_object(*bound) || object.zone != expected_zone {
            return;
        }
        if let Instruction::ExileTargetAndSearchControllerIfExiledSubtype(subtype) = instruction {
            // Only the controller comes from the battlefield. CR 400.7 and
            // 608.2 track the physical card, including in a merged permanent.
            let owner = object.controller;
            let events = self.move_objects_raw(&[id], Zone::Exile);
            let search = events
                .iter()
                .filter(|event| event.moved && event.destination == Zone::Exile)
                .flat_map(ZoneChange::objects_after)
                .find(|reference| {
                    let card = &self.state.objects[reference.card as usize];
                    card.is_card()
                        && card.zone == Zone::Exile
                        && self.object_ref(reference.card) == *reference
                        && self.has_subtype(reference.card, subtype)
                })
                .map(|reference| ExileNameSearch::ExileMatches {
                    owner,
                    name: self.object_name(reference.card),
                    remember_exiles: false,
                    draw_for_hand: false,
                });
            self.state.active_resolution_mut().exile_name_search = search.map(Box::new);
            self.finish_zone_events(&events, &[]);
            return;
        }
        let remember_exiles = matches!(
            instruction,
            Instruction::ExileGraveTargetAndRememberSameNameSearch
        );
        let search = if matches!(
            instruction,
            Instruction::ExileGraveTargetAndSearchOwnLibraryForSameName
        ) {
            // This effect searches even if a replacement changes the target's destination.
            ExileNameSearch::OwnLibraryToHand(object.card)
        } else {
            ExileNameSearch::ExileMatches {
                owner: if remember_exiles {
                    object.owner
                } else {
                    object.controller
                },
                name: self.object_name(id),
                remember_exiles,
                draw_for_hand: matches!(
                    instruction,
                    Instruction::ExileTargetAndSearchItsController {
                        draw_for_hand: true
                    }
                ),
            }
        };
        self.state.active_resolution_mut().exile_name_search = Some(Box::new(search));
        let events = self.move_objects_raw(&[id], Zone::Exile);
        if remember_exiles {
            self.state.active_resolution_mut().milled = events
                .iter()
                .filter(|event| event.moved && event.destination == Zone::Exile)
                .map(|event| event.after)
                .collect();
        }
        self.finish_zone_events(&events, &[]);
    }

    pub(super) fn counter_then_search_spell_controller(
        &mut self,
        item: &SpellView,
        minimum_graveyard_types: Option<u8>,
    ) {
        let Some(victim) = item
            .targets
            .first()
            .and_then(|bound| self.bound_stack_item(bound))
        else {
            return;
        };
        if victim.kind != StackKind::Spell {
            return;
        }
        let id = victim.id;
        let owner = victim.controller;
        let source = victim.source.or_rollback("spell object");
        let search = if let Some(minimum_graveyard_types) = minimum_graveyard_types {
            // The stack packet keeps the chosen face even for a virtual copy
            // whose original card has already moved.
            crate::CardName::from_name(source.card.name())
                .or_else(|| {
                    outside_names::names(source.card)?
                        .first()
                        .and_then(|name| crate::CardName::from_name(name))
                })
                .map(|name| ExileNameSearch::RegisteredMatch {
                    owner,
                    name,
                    minimum_graveyard_types,
                })
        } else {
            Some(ExileNameSearch::ExileMatches {
                owner,
                name: self.object_name(source.id),
                remember_exiles: false,
                draw_for_hand: true,
            })
        };
        self.state.active_resolution_mut().exile_name_search = search.map(Box::new);
        self.counter_stack_item(id, false);
    }

    pub(super) fn search_target_player_for_remembered_exile_name(
        &mut self,
        item: &SpellView,
    ) -> bool {
        let Some(owner) = self.program_players(PlayerSet::Targeted, item).next() else {
            return false;
        };
        let Some(object) = self.exact_remembered_exile() else {
            return false;
        };
        let card = self.state.objects[object.card as usize].card;
        search_for_card_names(owner, card)
            .is_some_and(|kind| self.start_resolved_name_search(item, owner, kind))
    }

    pub(super) fn start_hand_exile_and_search(
        &mut self,
        item: &SpellView,
        amount: AmountValue,
    ) -> bool {
        let Some(owner) = self.program_players(PlayerSet::Targeted, item).next() else {
            return false;
        };
        let hand = self.exact_hand(owner);
        self.remember_public_hand_batch(&hand);
        let maximum = self.item_amount(amount, item);
        let mut search = Box::<ExileSearch>::default();
        if maximum > 0 {
            let query = self.characteristic_query();
            search.remaining.extend(
                hand.into_iter()
                    .filter(|object| query.kinds(object.card) & crate::cards::LAND_KIND == 0),
            );
        }
        if search.remaining.is_empty() {
            self.shuffle_library_cards(owner);
            return false;
        }
        let mut choice = EffectChoice::for_item(
            item,
            EffectChoiceKind::ExileRevealedNonlands { owner },
            u32::try_from(maximum.min(search.remaining.len() as u128))
                .capacity("revealed hand count exhausted"),
        );
        choice.exile_search = Some(search);
        self.state.active_resolution_mut().choice = Some(Box::new(choice));
        self.state.pending = Pending::EffectChoice {
            player: item.controller,
        };
        true
    }

    pub(super) fn finish_revealed_nonland_selection(&mut self, owner: Player) -> bool {
        let resolution = self.state.active_resolution_mut();
        let player = resolution.item.controller;
        let mut choice = resolution.choice.take().or_rollback("revealed hand choice");
        let selected = std::mem::take(&mut choice.selected[player.index()]);
        let ids = selected
            .into_iter()
            .filter(|object| {
                self.object_ref(object.card) == *object
                    && self.state.objects[object.card as usize].zone == Zone::Hand
                    && self.current_kinds(object.card) & crate::cards::LAND_KIND == 0
            })
            .map(|object| object.card)
            .collect::<Vec<_>>();
        let events = self.move_objects_raw(&ids, Zone::Exile);
        self.finish_zone_events(&events, &[]);
        let search = choice
            .exile_search
            .as_mut()
            .or_rollback("linked name index");
        for event in events
            .iter()
            .rev()
            .filter(|event| event.moved && event.destination == Zone::Exile && event.was_card)
        {
            search.pending.push(event.after);
            for key in search_name_keys(event.before.card) {
                search.by_name.entry(key).or_default();
            }
        }
        if search.pending.is_empty() {
            self.shuffle_library_cards(owner);
            return false;
        }
        // Index all three zones once after the simultaneous hand exile. An
        // object with two names can appear in both buckets, but only once in
        // the ordered choices for a particular search.
        for (id, object) in self.state.objects.iter().enumerate() {
            if object.owner != owner
                || !object.is_card()
                || !matches!(object.zone, Zone::Hand | Zone::Graveyard | Zone::Library)
            {
                continue;
            }
            for key in search_name_keys(object.card) {
                if let Some(matches) = search.by_name.get_mut(key) {
                    matches.insert(self.object_ref(id as CardId));
                }
            }
        }
        self.start_next_exile_search(owner, choice)
    }

    fn start_next_exile_search(&mut self, owner: Player, mut choice: Box<EffectChoice>) -> bool {
        let player = self.state.active_resolution().item.controller;
        let search = choice
            .exile_search
            .as_mut()
            .or_rollback("linked name index");
        let Some(source) = search.pending.pop_last() else {
            self.shuffle_library_cards(owner);
            return false;
        };
        self.begin_library_search_window(player, owner);
        let prohibited = self.resolution_library_search_prohibited(player, owner);
        let card = self.state.objects[source.card as usize].card;
        choice.kind =
            search_for_card_names(owner, card).unwrap_or(EffectChoiceKind::CoverUpSearch {
                owner,
                name: card.name(),
                remember_exiles: false,
                draw_for_hand: false,
            });
        choice.amount = 0;
        search.remaining.clear();
        for key in search_name_keys(card) {
            if let Some(matches) = search.by_name.get(key) {
                legality_work::charge(matches.len());
                search
                    .remaining
                    .extend(matches.iter().copied().filter(|object| {
                        self.object_ref(object.card) == *object
                            && (self.state.objects[object.card as usize].zone != Zone::Library
                                || (!prohibited
                                    && self.library_search_contains(owner, object.card)))
                    }));
            }
        }
        // Keep the window even with no matches. A searcher sees the entire
        // permitted part of the library and may decline every match.
        self.state.active_resolution_mut().choice = Some(choice);
        self.state.pending = Pending::EffectChoice { player };
        true
    }

    pub(super) fn resume_exile_name_search(&mut self) -> bool {
        let resolution = self.state.active_resolution_mut();
        let Some(search) = resolution.exile_name_search.take() else {
            return false;
        };
        let (owner, name, remember_exiles, draw_for_hand) = match *search {
            ExileNameSearch::OwnLibraryToHand(card) => {
                let player = resolution.item.controller;
                return self.start_library_search(
                    player,
                    search::SearchChoice {
                        spec: SearchSpec {
                            filter: crate::SearchFilter::NameOfCard(card),
                            maximum: u64::MAX,
                            destination: crate::SearchDestination::Hand,
                            tapped: false,
                            reveal: true,
                        },
                        defer_shuffle: false,
                        entry_counters: &[],
                        minimum: 0,
                        different_names: false,
                        include_graveyard: false,
                        require_graveyard_matches: false,
                        library_prohibited: false,
                        distinct_colors: 0,
                        distinct_powers: false,
                        paired_qualities: None,
                        selected: Default::default(),
                        distributed: None,
                        partition_cohort: None,
                        destination_pending: false,
                    },
                );
            }
            ExileNameSearch::RegisteredMatch {
                owner,
                name,
                minimum_graveyard_types,
            } => {
                let item = resolution.item.clone();
                let types = self.graveyard_card_type_masks()[item.controller.index()];
                return types.count_ones() >= u32::from(minimum_graveyard_types)
                    && self.start_resolved_name_search(
                        &item,
                        owner,
                        EffectChoiceKind::NamedSearch {
                            owner,
                            name,
                            other_name: None,
                            maximum: None,
                            draw_for_hand: false,
                            hand_exile_token: None,
                        },
                    );
            }
            ExileNameSearch::ExileMatches {
                owner,
                name,
                remember_exiles,
                draw_for_hand,
            } => (owner, name, remember_exiles, draw_for_hand),
        };
        let item = resolution.item.clone();
        self.start_resolved_name_search(
            &item,
            owner,
            EffectChoiceKind::CoverUpSearch {
                owner,
                name,
                remember_exiles,
                draw_for_hand,
            },
        )
    }

    pub(super) fn start_named_card_search(
        &mut self,
        item: &SpellView,
        maximum: Option<u16>,
        draw_for_hand: bool,
        hand_exile_token: Option<Card>,
    ) -> bool {
        let Some(owner) = self.program_players(PlayerSet::Targeted, item).next() else {
            return false;
        };
        let name = self
            .state
            .resolving
            .as_ref()
            .or_rollback("active resolution")
            .chosen_card_name
            .or_rollback("preceding card-name choice");
        self.start_resolved_name_search(
            item,
            owner,
            EffectChoiceKind::NamedSearch {
                owner,
                name,
                other_name: None,
                maximum,
                draw_for_hand,
                hand_exile_token,
            },
        )
    }

    fn start_resolved_name_search(
        &mut self,
        item: &SpellView,
        owner: Player,
        kind: EffectChoiceKind,
    ) -> bool {
        self.begin_library_search_window(item.controller, owner);
        self.start_effect_choice(
            item,
            kind,
            PlayerSet::Controller,
            SacrificeFilter::ANY,
            0,
            None,
        )
    }
    pub(super) fn finish_cover_up_search(&mut self) {
        if !self.complete_name_search() {
            self.run_program();
        }
    }
    fn complete_name_search(&mut self) -> bool {
        let mut choice = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .choice
            .take()
            .or_rollback("pending choice");
        let (owner, draws_for_hand, hand_exile_token) = match choice.kind.payment_kind() {
            EffectChoiceKind::CoverUpSearch {
                owner,
                draw_for_hand,
                ..
            } => (owner, draw_for_hand, None),
            EffectChoiceKind::NamedSearch {
                owner,
                draw_for_hand,
                hand_exile_token,
                ..
            } => (owner, draw_for_hand, hand_exile_token),
            _ => unreachable!(),
        };
        let player = self.state.active_resolution().item.controller;
        self.clear_library_search_window();
        if owner == player && !self.resolution_library_search_prohibited(player, owner) {
            self.library_searched(player);
        }
        let ids: Vec<_> = std::mem::take(&mut choice.selected[player.index()])
            .into_iter()
            .filter(|reference| self.object_ref(reference.card) == *reference)
            .map(|reference| reference.card)
            .collect();
        let events = self.move_objects_raw(&ids, Zone::Exile);
        if matches!(
            choice.kind,
            EffectChoiceKind::CoverUpSearch {
                remember_exiles: true,
                ..
            }
        ) {
            self.state.active_resolution_mut().milled.extend(
                events
                    .iter()
                    .filter(|event| event.moved && event.destination == Zone::Exile)
                    .map(|event| event.after),
            );
        }
        let hand_count = events
            .iter()
            .filter(|event| {
                event.moved && event.destination == Zone::Exile && event.before.zone == Zone::Hand
            })
            .count();
        self.finish_zone_events(&events, &[]);
        if let Some(search) = &mut choice.exile_search {
            for movement in events.iter().filter(|movement| movement.moved) {
                for key in search_name_keys(movement.before.card) {
                    if let Some(matches) = search.by_name.get_mut(key) {
                        matches.remove(&movement.before.reference);
                        // A replacement can leave a new incarnation in a zone
                        // that a subsequent search will inspect.
                        if matches!(
                            movement.destination,
                            Zone::Hand | Zone::Graveyard | Zone::Library
                        ) {
                            matches.insert(movement.after);
                        }
                    }
                }
            }
            return self.start_next_exile_search(owner, choice);
        }
        self.shuffle_library_cards(owner);
        if draws_for_hand {
            self.draw_many(owner, hand_count as u128);
        } else if let Some(token) = hand_exile_token {
            self.create_tokens(owner, token, hand_count as u128, false);
        }
        false
    }
    pub(super) fn effect_choice_view(&self, viewer: Player) -> Option<EffectChoiceView> {
        let choice = self.state.resolving.as_ref()?.choice.as_ref()?;
        let actor = self.semantic_actor()?;
        if matches!(
            choice.kind,
            EffectChoiceKind::ExileRevealedNonlands { .. }
                | EffectChoiceKind::ExileOnePerGraveyardLinked { .. }
                | EffectChoiceKind::OrderOwnGraveyardTargetsOnTop
                | EffectChoiceKind::OrderOwnGraveyardTargetsOnBottom
        ) && !self.shares_information(viewer, actor)
        {
            return None;
        }
        if matches!(
            choice.kind.payment_kind(),
            EffectChoiceKind::Discard
                | EffectChoiceKind::ExileFromHand
                | EffectChoiceKind::SacrificeOrDiscard { .. }
                | EffectChoiceKind::HandToTop
                | EffectChoiceKind::BottomHand
                | EffectChoiceKind::HandExileCopy
                | EffectChoiceKind::HandPlot { .. }
                | EffectChoiceKind::HandCreature
                | EffectChoiceKind::HandCreatureAttacking { .. }
                | EffectChoiceKind::HandCreatureHasteSacrifice { .. }
                | EffectChoiceKind::HandCreatureAndLand
                | EffectChoiceKind::HandPermanent { .. }
                | EffectChoiceKind::HandLand { .. }
                | EffectChoiceKind::HandCreatures { .. }
                | EffectChoiceKind::CloakFromHand
        ) && !self.shares_information(viewer, actor)
        {
            return None;
        }
        if matches!(
            choice.kind.payment_kind(),
            EffectChoiceKind::CoverUpSearch { .. } | EffectChoiceKind::NamedSearch { .. }
        ) && !self.shares_information(viewer, actor)
        {
            return None;
        }
        let inspected_cards = match choice.kind.payment_kind() {
            EffectChoiceKind::CoverUpSearch { owner, .. }
            | EffectChoiceKind::NamedSearch { owner, .. }
                if self.shares_information(viewer, actor) =>
            {
                let library_prohibited = self.resolution_library_search_prohibited(actor, owner);
                Some(
                    self.state
                        .objects
                        .iter()
                        .enumerate()
                        .filter(|(id, object)| {
                            object.owner == owner
                                && object.is_card()
                                && (object.zone == Zone::Hand
                                    || (!library_prohibited
                                        && object.zone == Zone::Library
                                        && self.library_search_contains(owner, *id as CardId)))
                        })
                        .map(|(id, _)| self.object_view(id as CardId))
                        .collect(),
                )
            }
            _ => None,
        };
        let mixed_exile = matches!(
            choice.kind,
            EffectChoiceKind::ExileFromHandOrControlledPermanent
                | EffectChoiceKind::ExileFromHandGraveyardOrControlledPermanent
        );
        let shares_choice = self.shares_information(viewer, actor);
        let hide_exile_hand = mixed_exile && !shares_choice;
        let public_only = !shares_choice
            && matches!(
                choice.kind.payment_kind(),
                EffectChoiceKind::LandCards { .. }
                    | EffectChoiceKind::DeployFromHandOrGraveyard { .. }
                    | EffectChoiceKind::DeployFromHandOrGraveyardAtMost { .. }
                    | EffectChoiceKind::DeployAttachmentToSource
            );
        let candidates = self.choice_hint(|| {
            if choice.kind == EffectChoiceKind::OrderExiledTypeReplacements {
                self.exiled_type_candidates(actor).collect()
            } else if choice.kind == EffectChoiceKind::ReturnGraveyardSourceFaceUpOrDown {
                vec![choice.source]
            } else {
                self.effect_candidates(choice, actor)
                    .filter(|object| {
                        let zone = self.state.objects[object.card as usize].zone;
                        (!public_only || zone == Zone::Graveyard)
                            && (!hide_exile_hand || zone != Zone::Hand)
                    })
                    .collect()
            }
        });
        Some(EffectChoiceView {
            kind: match choice.kind {
                // Existing public candidates show the available sacrifices.
                EffectChoiceKind::SacrificeMatchingCardTypes(_) => EffectChoiceKind::Sacrifice,
                EffectChoiceKind::ReturnTappedPermanentToHand
                | EffectChoiceKind::FilteredCost {
                    action: crate::cards::CostAction::ReturnToHand,
                    ..
                } => EffectChoiceKind::ReturnToHand,
                EffectChoiceKind::ReturnGraveyardToHandExcept { kinds, .. } => {
                    EffectChoiceKind::ReturnGraveyardToHand { kinds }
                }
                kind => kind,
            },
            amount: choice.amount,
            optional: choice.skip_to.is_some()
                || choice.exile_search.is_some()
                || matches!(
                    choice.kind,
                    EffectChoiceKind::SacrificeUnlessLoseLife {
                        required: false,
                        ..
                    }
                )
                || choice.kind.any_number_selection()
                || choice.kind.ordered_permanent_choice()
                || matches!(
                    choice.kind,
                    EffectChoiceKind::ReturnUpToGraveyardToHand { .. }
                        | EffectChoiceKind::ReturnGraveyardSourceFaceUpOrDown
                        | EffectChoiceKind::HandCreatures { .. }
                        | EffectChoiceKind::SaddleRider(SaddleRiderEffect::BlinkSourceAndUpToOne)
                ),
            required: choice.required,
            selected: std::array::from_fn(|index| {
                choice.selected[index]
                    .iter()
                    .filter(|&&object| {
                        let private = matches!(
                            choice.kind.payment_kind(),
                            EffectChoiceKind::Discard | EffectChoiceKind::ExileFromHand
                        ) || mixed_exile
                            && self.state.objects[object.card as usize].zone == Zone::Hand;
                        !private
                            || self.shares_information(
                                viewer,
                                if index == 0 { Player::P0 } else { Player::P1 },
                            )
                    })
                    .copied()
                    .filter(|object| {
                        !public_only
                            || self.state.objects[object.card as usize].zone == Zone::Graveyard
                    })
                    .collect()
            }),
            candidates: if matches!(self.state.pending, Pending::HandDefender { .. }) {
                Vec::new()
            } else {
                candidates
            },
            defender_choice: matches!(self.state.pending, Pending::HandDefender { .. }),
            inspected_cards,
        })
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn keep_shared_type_player(
        &self,
        choice: &effect_choices::EffectChoice,
    ) -> Option<Player> {
        [self.state.active, self.state.active.other()]
            .into_iter()
            .find(|player| {
                choice.selected[player.index()].len() < choice.required[player.index()] as usize
            })
    }
    pub(super) fn keep_shared_type_candidate(
        &self,
        choice: &effect_choices::EffectChoice,
        object: ObjectRef,
    ) -> bool {
        self.keep_shared_type_player(choice).is_some_and(|player| {
            self.on_battlefield(object.card)
                && self.object_ref(object.card) == object
                && self.state.objects[object.card as usize].controller == player
                && self.is_creature(object.card)
        })
    }
    pub(super) fn start_keep_shared_types(&mut self, item: &SpellView) -> bool {
        let required = std::array::from_fn(|index| {
            u32::from(self.state.objects.iter().enumerate().any(|(id, object)| {
                object.zone == Zone::Battlefield
                    && object.controller.index() == index
                    && self.is_creature(id as CardId)
            }))
        });
        self.state.active_resolution_mut().choice = Some(Box::new(EffectChoice {
            required,
            ..EffectChoice::for_item(item, EffectChoiceKind::KeepSharedCreatureTypes, 1)
        }));
        self.advance_keep_shared_types()
    }
    pub(super) fn advance_keep_shared_types(&mut self) -> bool {
        let resolution = self.state.active_resolution();
        let choice = resolution.choice.as_ref().or_rollback("pending choice");
        if self.keep_shared_type_player(choice).is_some() {
            self.state.pending = Pending::EffectChoice {
                player: resolution.item.controller,
            };
            return true;
        }
        let choice = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .choice
            .take()
            .or_rollback("pending choice");
        // Freeze characteristics before any sacrifice can remove a subtype provider.
        let anchors: [Option<ObjectView>; 2] = std::array::from_fn(|index| {
            choice.selected[index]
                .first()
                .map(|r| self.object_view(r.card))
        });
        let sacrifices: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, object)| {
                let id = id as CardId;
                if object.zone != Zone::Battlefield || !self.is_creature(id) {
                    return None;
                }
                let anchor = anchors[object.controller.index()].as_ref()?;
                if anchor.reference == self.object_ref(id) {
                    return None;
                }
                let recipient = self.object_view(id);
                let shares = crate::cards::CREATURE_TYPES
                    .iter()
                    .any(|kind| anchor.has_subtype(kind) && recipient.has_subtype(kind));
                (!shares).then_some((object.controller, id))
            })
            .collect();
        self.sacrifice_batch(&sacrifices);
        false
    }
}
