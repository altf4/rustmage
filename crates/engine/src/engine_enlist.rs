//! Enlist is an optional attack cost and a linked, untargeted trigger.
use super::ability_world::CharacteristicWorld;
use super::funding::AttackReturnWorld;
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct EnlistSlot {
    source: ObjectView,
    ability: usize,
    contributor: Option<ObjectRef>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct AttackEnlist {
    slots: legality_work::Rows<EnlistSlot>,
    next: usize,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl AttackEnlist {
    pub(super) fn owned_bytes(&self) -> usize {
        std::mem::size_of::<Self>() + std::mem::size_of_val(self.slots.as_slice())
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct EnlistChoiceView {
    pub attacker: ObjectRef,
}

// Scope the cache to one payment world and player. A copy choice changes
// the batch and cannot share these post-entry characteristics.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) struct EnlistPreview {
    pub(super) models: usize,
    natural: linear::IdMap<Option<ReleasedForm>>,
    limits: EnlistLimits,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
struct EnlistLimits {
    departures: usize,
    hosts: usize,
    partial: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy)]
struct ReleasedForm {
    source: ObjectRef,
    creature: bool,
    enchantment: bool,
    haste: bool,
}

// CR 508.1j. A contributor may tap and then return, but its controller
// gets only one choice of what it copies as it enters.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum EnlistUse {
    Tap,
    TapThenReturn,
    BeforeRelease(ObjectRef),
}

impl EnlistPreview {
    pub(super) fn new() -> Self {
        Self {
            models: combat_menu::CLASSES,
            natural: Default::default(),
            limits: EnlistLimits {
                departures: combat_menu::CLASSES,
                hosts: combat_menu::CLASSES,
                partial: false,
            },
        }
    }

    pub(super) fn limited(&self) -> bool {
        self.models == 0 || self.limits.partial
    }

    pub(super) fn mark_partial(&mut self) {
        self.limits.partial = true;
    }
}

/// CR 508.1j. The player can return an enchantment before paying an enlist
/// tap. An already present creature might gain haste, or recover its type
/// when an Aura leaves. Keep its original identity through the whole cost.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Default)]
struct EnlistReturns {
    required: linear::IdSet,
    waiting: Vec<ObjectRef>,
}

// Keep one witness, never a tree of alternative payment orders. Removing
// two independent effects may take two departures before the first tap.
struct EnlistProgress {
    board: Game,
    waiting: Vec<ObjectRef>,
    reserved: usize,
}

// One copy choice can depend on a second payment. Freeze the order once,
// then use the ordinary entry model budget on the actual pre-entry board.
struct EnlistCopy {
    player: Player,
    source: ObjectRef,
    object: ObjectRef,
}

impl EnlistCopy {
    fn with_partner<W: AttackReturnWorld + ?Sized>(
        &self,
        world: &W,
        partner: ObjectRef,
        fixed: Option<ObjectRef>,
        preview: &mut EnlistPreview,
    ) -> bool {
        if preview.limits.departures < 2 || preview.models == 0 {
            preview.limits.partial = true;
            return false;
        }
        preview.limits.departures -= 1;
        let payment = world.attack_return_projection(self.player);
        if fixed == Some(self.source) {
            // The copy is entering first. A later release can grant haste,
            // but cannot supply the object to copy.
            let board = payment.projected_event_game();
            return ability_evaluation::during_visit(&board, || {
                board.returning_enlist_candidate(
                    self.source,
                    self.object.card,
                    self.player,
                    EnlistUse::BeforeRelease(partner),
                    preview,
                )
            });
        }
        // Pay the partner first so its entrants can serve as models. Use a
        // new board-local cache while sharing the visit's remaining limits.
        let mut check = |after: &funding::FundingState<'_>| {
            if after.reference(partner.card) == partner {
                return false;
            }
            let board = after.projected_event_game();
            let Some(first) = (EnlistBatch {
                board: &board,
                player: self.player,
                source: partner,
                candidate: None,
            })
            .first_board(&mut preview.limits) else {
                return false;
            };
            if first.object_ref(self.object.card) != self.object
                || first.object_ref(self.source.card) != self.source
                || !Game::attack_return_candidate(&first, self.player, self.source.card)
            {
                return false;
            }
            preview.limits.departures -= 1;
            let saved = std::mem::take(&mut preview.natural);
            let usable = first
                .attack_return_projection(self.player)
                .can_release_contributor(self.source, self.object.card, self.player, preview);
            preview.natural = saved;
            usable
        };
        if fixed == Some(partner) {
            check(&payment)
        } else {
            payment.cost_departures(&[partner], Zone::Hand, &mut check)
        }
    }
}

impl EnlistReturns {
    fn payable<W: AttackReturnWorld + ?Sized>(
        &self,
        world: &W,
        player: Player,
        mut due: usize,
        departing: Option<ObjectRef>,
        proposed: Option<ObjectRef>,
        preview: &mut EnlistPreview,
    ) -> bool {
        let required = |source| self.required.contains(linear::identity(Some(source)));
        let used = self.required.len() + usize::from(proposed.is_some_and(|s| !required(s)));
        if used > due {
            return false;
        }
        if self.waiting.is_empty() {
            return true;
        }
        // A proposed return has already removed its source and consumed a
        // payment. Apply its linked entries before considering the next cost.
        let mut fixed = departing.filter(|s| world.reference(s.card) != *s);
        // A natural-form preview cannot discover that the second prison
        // releases a legal copy model. Check a single pair of payments,
        // respecting any first payment already proposed by the player.
        if due + usize::from(fixed.is_some()) == 2
            && let [object] = self.waiting.as_slice()
            && world.object(object.card).zone == Zone::Exile
            && world.object(object.card).card.entry_copy().is_some()
            && let Some(link) = legality_work::rows(&world.game().state.exile_links)
                .iter()
                .find(|l| {
                    l.return_zone == Zone::Battlefield
                        && l.exiled == *object
                        && (Some(l.source) == fixed
                            || Some(l.source) == proposed
                            || required(l.source))
                })
        {
            let source = link.source;
            let partner = fixed.filter(|&s| s != source).or_else(|| {
                Game::attack_return_candidates(world, player)
                    .map(|id| world.reference(id))
                    .find(|&s| s != source && (used < due || Some(s) == proposed || required(s)))
            });
            if let Some(partner) = partner
                && (EnlistCopy {
                    player,
                    source,
                    object: *object,
                })
                .with_partner(world, partner, fixed, preview)
            {
                return true;
            }
        }
        let limits = &mut preview.limits;
        let mut progress: Option<EnlistProgress> = None;
        while due > 0 || fixed.is_some() {
            if limits.departures == 0 {
                limits.partial = true;
                break;
            }
            let (payment, waiting, reserved) = match &progress {
                None => (world.attack_return_projection(player), &self.waiting, used),
                Some(step) => (
                    step.board.attack_return_projection(player),
                    &step.waiting,
                    step.reserved,
                ),
            };
            let mut best: Option<EnlistProgress> = None;
            let forced = fixed.take();
            if forced.is_none() {
                due -= 1;
            }
            // Prefer a direct proof. Otherwise retain just the departure
            // enabling the most taps, breaking ties in ordinary menu order.
            let mut deferred = false;
            let mut consider =
                |board: &funding::FundingState<'_>, waiting: &[ObjectRef], left: usize| {
                    if due == 0 {
                        return ability_evaluation::during_visit(board, || {
                            legality_work::rows(waiting)
                                .iter()
                                .all(|&r| eligible_contributor(board, player, r))
                        });
                    }
                    let remaining = ability_evaluation::during_visit(board, || {
                        let mut left = Vec::new();
                        // Always check a possible direct witness in full. After a
                        // failure, only score the bounded prefix. Keep unchecked
                        // contributors as obligations on the next board.
                        for (i, &object) in legality_work::rows(waiting).iter().enumerate() {
                            if i >= combat_menu::CLASSES && !left.is_empty() {
                                deferred = true;
                                left.push(object);
                            } else if !eligible_contributor(board, player, object) {
                                left.push(object);
                            }
                        }
                        left
                    });
                    if remaining.is_empty() {
                        return true;
                    }
                    if best
                        .as_ref()
                        .is_none_or(|b| remaining.len() < b.waiting.len())
                    {
                        best = Some(EnlistProgress {
                            board: board.projected_event_game(),
                            waiting: remaining,
                            reserved: left,
                        });
                    }
                    false
                };
            let paid = if let Some(source) = forced {
                limits.departures -= 1;
                Self::with_enlist_entries(
                    &payment,
                    player,
                    source,
                    waiting,
                    limits,
                    &mut |after, next| consider(after, next, reserved),
                )
            } else {
                ability_evaluation::during_visit(&payment, || {
                    for card in Game::attack_return_candidates(&payment, player) {
                        if limits.departures == 0 {
                            limits.partial = true;
                            break;
                        }
                        let source = payment.reference(card);
                        let needed = Some(source) == proposed || required(source);
                        let left = reserved - usize::from(needed);
                        if left > due {
                            continue;
                        }
                        limits.departures -= 1;
                        if payment.cost_departures(&[source], Zone::Hand, &mut |after| {
                            after.reference(card) != source
                                && Self::with_enlist_entries(
                                    after,
                                    player,
                                    source,
                                    waiting,
                                    limits,
                                    &mut |board, next| consider(board, next, left),
                                )
                        }) {
                            return true;
                        }
                    }
                    false
                })
            };
            limits.partial |= deferred;
            if paid {
                return true;
            }
            if best.is_none() {
                return false;
            }
            progress = best;
        }
        false
    }

    fn with_enlist_entries(
        after: &funding::FundingState<'_>,
        player: Player,
        source: ObjectRef,
        waiting: &[ObjectRef],
        limits: &mut EnlistLimits,
        visit: &mut dyn FnMut(&funding::FundingState<'_>, &[ObjectRef]) -> bool,
    ) -> bool {
        if !legality_work::rows(&after.game().state.exile_links)
            .iter()
            .any(|link| link.source == source && link.return_zone == Zone::Battlefield)
        {
            return visit(after, waiting);
        }
        let board = after.projected_event_game();
        EnlistBatch {
            board: &board,
            player,
            source,
            candidate: None,
        }
        .visit_forms(waiting, limits, &mut |world, batch| {
            visit(world, batch.waiting)
        })
    }
}

// An attachment's host can supply or remove haste. Assess legal hosts on
// the pre-entry battlefield, and read abilities only after the entire batch.
struct EnlistBatch<'a> {
    board: &'a Game,
    player: Player,
    source: ObjectRef,
    candidate: Option<&'a entries::EntryMove>,
}

struct EnlistArrivals<'a> {
    exiled: &'a [ObjectRef],
    waiting: &'a [ObjectRef],
    cacheable: bool,
}

impl EnlistBatch<'_> {
    // Keep one assignment for the first release in a paired copy preview.
    fn first_board(&self, limits: &mut EnlistLimits) -> Option<Game> {
        let mut first = None;
        self.visit_forms(&[], limits, &mut |world, _| {
            first = Some(world.projected_event_game());
            true
        });
        first
    }

    fn moves(
        &self,
        preferred: Option<ObjectRef>,
        auras: &mut Vec<entries::EntryMove>,
    ) -> Option<Vec<entries::EntryMove>> {
        ability_evaluation::during_visit(self.board, || {
            let mut moves = self.board.project_enlist_companions(
                self.source,
                self.candidate.map(|entry| entry.before.id),
                preferred,
                auras,
            )?;
            if let Some(entry) = self.candidate {
                moves.push(entry.clone());
            }
            Some(moves)
        })
    }

    // Two simultaneous attachments may need different bearers. Try one
    // assignment in link order, with the same pre-entry eligibility check
    // as a real host choice. Never enumerate permutations of the batch.
    fn split_hosts(
        &self,
        moves: &[entries::EntryMove],
        waiting: &[ObjectRef],
    ) -> Option<Vec<entries::EntryMove>> {
        let mut split = None;
        let auras = legality_work::rows(moves)
            .iter()
            .enumerate()
            .filter(|(_, m)| m.attachment.is_some());
        for ((i, movement), &host) in auras
            .zip(legality_work::rows(waiting))
            .take(combat_menu::CLASSES)
        {
            if movement.attachment == Some(host) {
                continue;
            }
            let mut aura = movement.clone();
            aura.attachment = None;
            if self.board.aura_hosts(&aura, Some(host)).next().is_some() {
                split.get_or_insert_with(|| legality_work::rows(moves).to_vec())[i].attachment =
                    Some(host);
            }
        }
        split
    }

    // An exiled reservation follows only its exact move into play. Check
    // entry restrictions before the batch, then check haste after each
    // departure. Repeated natural forms share the pre-entry lookup.
    fn returned_reservations(
        &self,
        moves: &[entries::EntryMove],
        waiting: &[ObjectRef],
        limits: &mut EnlistLimits,
    ) -> Option<Vec<usize>> {
        let mut slots = linear::IdIndex::default();
        let mut linked = false;
        for (i, &object) in legality_work::rows(waiting).iter().enumerate() {
            if self.board.object(object.card).zone == Zone::Exile {
                slots.insert(linear::identity(Some(object)), i);
                linked = true;
            }
        }
        let mut arriving = Vec::new();
        if !linked {
            return Some(arriving);
        }
        let mut checked = Vec::new();
        for entry in legality_work::rows(moves) {
            let before = &entry.before;
            let Some(slot) = slots.get(linear::identity(Some(before.reference))) else {
                continue;
            };
            let key = (
                before.card,
                entry.controller,
                before.owner,
                before.kinds,
                before.copy_recipe.is_some().then_some(before.id),
            );
            if !legality_work::rows(&checked).contains(&key) {
                if checked.len() == combat_menu::CLASSES {
                    limits.partial = true;
                    return None;
                }
                if !self.board.untapped_enlist_entry(entry, self.player) {
                    return None;
                }
                checked.push(key);
            }
            arriving.push(slot);
        }
        Some(arriving)
    }

    fn visit_forms(
        &self,
        waiting: &[ObjectRef],
        limits: &mut EnlistLimits,
        emit: &mut dyn FnMut(&funding::FundingState<'_>, EnlistArrivals<'_>) -> bool,
    ) -> bool {
        let mut auras = Vec::new();
        // Resolve a single waiting contributor's exact attachment first.
        // An unrelated first host would require a second whole projection.
        let preferred = (waiting.len() == 1).then(|| waiting[0]);
        let Some(moves) = self.moves(preferred, &mut auras) else {
            // One over-wide form must not hide a later cheap departure.
            limits.partial = true;
            return false;
        };
        let payment = self.board.attack_return_projection(self.player);
        if moves.is_empty() {
            return emit(
                &payment,
                EnlistArrivals {
                    exiled: &[],
                    waiting,
                    cacheable: true,
                },
            );
        }
        let Some(arriving) = ability_evaluation::during_visit(self.board, || {
            self.returned_reservations(&moves, waiting, limits)
        }) else {
            return false;
        };
        let cacheable = auras.is_empty() && self.candidate.is_none_or(|m| m.attachment.is_none());
        let objects: Vec<_> = legality_work::rows(&moves)
            .iter()
            .map(|m| m.before.reference)
            .collect();
        let mut send = |world: &funding::FundingState<'_>, cacheable| {
            let mut next = std::borrow::Cow::Borrowed(legality_work::rows(waiting));
            for &slot in legality_work::rows(&arriving) {
                next.to_mut()[slot] = world.reference(waiting[slot].card);
            }
            emit(
                world,
                EnlistArrivals {
                    exiled: &objects,
                    waiting: &next,
                    cacheable,
                },
            )
        };
        let order: Vec<_> = (0..moves.len()).collect();
        if waiting.len() > 1
            && !auras.is_empty()
            && limits.hosts != 0
            && let Some(split) = self.split_hosts(&moves, waiting)
        {
            limits.hosts -= 1;
            if payment.commit_projected_entries(split, &order, &mut |state| send(state, false)) {
                return true;
            }
        }
        if payment.commit_projected_entries(moves, &order, &mut |state| send(state, cacheable)) {
            return true;
        }
        if auras.is_empty() {
            return false;
        }
        // With several distinct Auras, the first legal host for each may
        // also be a useful combination that no single preference recreates.
        if preferred.is_some()
            && auras.len() > 1
            && let Some(ordinary) = self.moves(None, &mut Vec::new())
            && payment.commit_projected_entries(ordinary, &order, &mut |state| send(state, false))
        {
            return true;
        }
        // Prefer a waiting body, then allow other hosts. For example, a
        // harmful Aura may need to avoid the only haste provider. This is
        // one bounded list of representatives, never a product of choices.
        // Test each distinct Aura form lazily. A successful exact proposal
        // should never pay to evaluate every unrelated host's protection.
        ability_evaluation::during_visit(self.board, || {
            let tests: Vec<_> = auras
                .iter_mut()
                .map(|aura| (aura.attachment.take(), self.board.aura_host_test(aura)))
                .collect();
            let candidates = self
                .board
                .entry_candidate_ids(None)
                .map(|id| self.board.object_ref(id as CardId));
            let mut seen = linear::IdSet::default();
            for host in legality_work::rows(waiting)
                .iter()
                .copied()
                .chain(candidates)
            {
                legality_work::charge(1);
                if self.board.object_ref(host.card) != host
                    || !seen.insert(host.card)
                    || !legality_work::rows(&tests)
                        .iter()
                        .any(|(default, legal)| *default != Some(host) && legal(&host))
                {
                    continue;
                }
                if limits.hosts == 0 {
                    limits.partial = true;
                    break;
                }
                limits.hosts -= 1;
                let Some(moves) = self.moves(Some(host), &mut Vec::new()) else {
                    limits.partial = true;
                    return false;
                };
                if payment.commit_projected_entries(moves, &order, &mut |state| send(state, false))
                {
                    return true;
                }
            }
            false
        })
    }
}

pub(super) fn eligible_contributor<W: CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    reference: ObjectRef,
) -> bool {
    let object = world.object(reference.card);
    object.zone == Zone::Battlefield
        && object.generation == reference.generation
        && object.controller == player
        && !object.tapped
        && world.kinds(reference.card) & 1 != 0
        && (!object.summoning_sick
            || characteristic_query::CharacteristicQuery::in_world(world)
                .keywords(reference.card)
                .contains(Keywords::HASTE))
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn begin_attack_declaration(&mut self, player: Player) {
        let may_enlist = self
            .state
            .selected_attackers
            .iter()
            .any(|attack| self.has_enlist(attack.card));
        let may_exert = self
            .state
            .selected_attackers
            .iter()
            .any(|attack| self.has_attack_exert(attack.card));
        if !may_enlist && !may_exert && !self.attack_payment_required() {
            self.finish_attack_declaration(player, false);
            return;
        }

        // If funding is later aborted, undo the turn-based taps, the optional
        // cost declarations and all resulting packets with the same checkpoint.
        self.begin_combat_rollback(player);
        self.tap_selected_attackers();
        self.refresh_continuous_designations();

        if !may_exert || !self.begin_attack_exert(player) {
            self.begin_attack_enlist(player);
        }
    }

    pub(super) fn begin_attack_enlist(&mut self, player: Player) {
        if self
            .state
            .selected_attackers
            .iter()
            .any(|attack| self.has_enlist(attack.card))
        {
            let slots: Vec<_> = self
                .state
                .selected_attackers
                .iter()
                .filter(|a| self.has_enlist(a.card))
                .flat_map(|a| {
                    let source = self.object_view(a.card);
                    source
                        .trigger_templates()
                        .filter(move |(_, ability)| {
                            ability.condition.event() == TriggerCondition::EnlistBonus
                        })
                        .filter_map(move |(ability, _)| {
                            if !source.printed_abilities_available()
                                || (ability < granted_abilities::ACQUIRED_TRIGGER_INDEX
                                    && (!entry_modes::trigger_available(
                                        &source,
                                        source.card,
                                        ability,
                                    ) || !rooms::printed_trigger_available(
                                        &source,
                                        source.card,
                                        ability,
                                    )))
                            {
                                return None;
                            }
                            Some(EnlistSlot {
                                source: source.clone(),
                                ability,
                                contributor: None,
                            })
                        })
                })
                .collect();
            if !slots.is_empty() {
                self.state.attack_enlist = Some(Box::new(AttackEnlist {
                    slots: slots.into(),
                    next: 0,
                }));
                self.state.pending = Pending::Enlist { player };
                return;
            }
        }
        self.begin_attack_payment_or_commit(player);
    }

    fn has_enlist(&self, id: CardId) -> bool {
        self.has_trigger(id, |a| a.condition.event() == TriggerCondition::EnlistBonus)
    }

    pub(super) fn enlist_choice_view(&self) -> Option<EnlistChoiceView> {
        let Pending::Enlist { .. } = self.state.pending else {
            return None;
        };
        let enlist = self.state.attack_enlist.as_ref()?;
        Some(EnlistChoiceView {
            attacker: enlist.slots[enlist.next].source.reference,
        })
    }

    // CR 508.1g–j, 610.3. A mandatory return cost can supply the creature
    // that will pay enlist. Index only public, exact links into play. During
    // a projected return the source has already left the funding world.
    fn enlist_release_sources<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        player: Player,
        departing: Option<ObjectRef>,
    ) -> Vec<Option<ObjectRef>> {
        if self.state.exile_links.is_empty() {
            return Vec::new();
        }
        let hidden = self.face_down_exile_identities();
        let mut releases = legality_work::table(None, self.state.objects.len());
        let mut sources = linear::IdMap::<Option<bool>>::default();
        for link in &self.state.exile_links {
            let id = link.exiled.card;
            if link.return_zone != Zone::Battlefield
                || hidden.contains(linear::identity(Some(link.exiled)))
                || world.reference(id) != link.exiled
            {
                continue;
            }
            let object = world.object(id);
            if !Self::possible_attack_release(object, player) {
                continue;
            }
            // A printed noncreature can be animated after the batch enters.
            if world.battlefield_entry_prohibited(id, object.card.front_face().kind_mask(), false) {
                continue;
            }
            let source = link.source;
            let valid = sources
                .entry(linear::identity(Some(source)))
                .get_or_insert_with(|| {
                    if world.reference(source.card) != source {
                        return departing == Some(source);
                    }
                    let prison = world.object(source.card);
                    prison.zone == Zone::Battlefield
                        && prison.controller == player
                        && world.kinds(source.card) & crate::cards::ENCHANTMENT_KIND != 0
                });
            if *valid {
                releases[id as usize] = Some(source);
            }
        }
        releases
    }

    // CR 614.12. Each entry is assessed against the same pre-return board.
    // Share only that assessment; every actual move retains its own object.
    pub(super) fn project_enlist_companions(
        &self,
        source: ObjectRef,
        exclude: Option<CardId>,
        preferred_host: Option<ObjectRef>,
        auras: &mut Vec<entries::EntryMove>,
    ) -> Option<Vec<entries::EntryMove>> {
        let hidden = self.face_down_exile_identities();
        let query = self.characteristic_query();
        let exiles = self.exiles_uncast_creature_entries();
        let layers = self.roles().is_some_and(|roles| {
            !roles.characteristic_sources.is_empty() || !roles.ability_removal_sources.is_empty()
        });
        let mut others = Vec::new();
        let mut named = None;
        let mut seen = linear::IdSet::default();
        let mut checked = Vec::new();
        for link in legality_work::rows(&self.state.exile_links) {
            let id = link.exiled.card;
            if link.source != source
                || Some(id) == exclude
                || link.return_zone != Zone::Battlefield
                || hidden.contains(linear::identity(Some(link.exiled)))
                || self.object_ref(id) != link.exiled
                || !seen.insert(id)
            {
                continue;
            }
            let object = &self.state.objects[id as usize];
            if object.zone != Zone::Exile
                || !object.is_card()
                || self.battlefield_entry_prohibited(
                    id,
                    object.card.front_face().kind_mask(),
                    false,
                )
            {
                continue;
            }
            let mut entry =
                entries::EntryMove::from_view(query.object_view(id), Zone::Battlefield, false);
            let card = entry.before.card;
            if !layers
                && !entry.needs_aura_attachment()
                && !card.enters_under_opponent_control()
                && (!exiles
                    || (card.bound_face().is_none()
                        && !entry.requires_characteristic_preview(self)))
            {
                if !exiles || !entry.before.is_creature() {
                    others.push(entry);
                }
                continue;
            }
            // An Aura host search or a hypothetical entry can read the whole
            // board. Bound distinct forms before doing either kind of work.
            let key = (
                card,
                entry.controller,
                entry.before.owner,
                entry.before.kinds,
                entry.before.copy_recipe.is_some().then_some(id),
            );
            let result = if let Some((_, result)) = legality_work::rows(&checked)
                .iter()
                .find(|(k, _)| *k == key)
            {
                *result
            } else {
                if checked.len() == combat_menu::CLASSES {
                    return None;
                }
                entry.refresh_printed_entry_abilities(self, &mut named, |m| {
                    self.ghost_entry_preview(&m.replacement_preview())
                });
                self.replace_entry_controller(&mut entry);
                let enters = !(exiles && self.uncast_entry_is_projected_creature(&entry))
                    && self.stage_projected_enlist_attachment(&mut entry, preferred_host);
                if entry.attachment.is_some() && enters {
                    auras.push(entry.clone());
                }
                let result = enters.then_some((
                    entry.controller,
                    entry.opponent_controller_replaced,
                    entry.loses_printed_entry_abilities,
                    entry.attachment,
                    entry.player_attachment,
                ));
                checked.push((key, result));
                result
            };
            if let Some((controller, replaced, loses, attachment, player_attachment)) = result {
                entry.controller = controller;
                entry.opponent_controller_replaced = replaced;
                entry.loses_printed_entry_abilities = loses;
                entry.attachment = attachment;
                entry.player_attachment = player_attachment;
                others.push(entry);
            }
        }
        Some(others)
    }

    fn stage_projected_enlist_attachment(
        &self,
        entry: &mut entries::EntryMove,
        preferred_host: Option<ObjectRef>,
    ) -> bool {
        if !entry.needs_aura_attachment() {
            return true;
        }
        if entry.before.card.enchants_player() {
            entry.player_attachment = [entry.controller, entry.controller.other()]
                .into_iter()
                .find(|&host| {
                    ability_world::player_aura_can_enchant(
                        self,
                        entry.before.card,
                        entry.before.name,
                        entry.controller,
                        host,
                    )
                });
            return entry.player_attachment.is_some();
        }
        entry.attachment = preferred_host
            .and_then(|host| self.aura_hosts(entry, Some(host)).next())
            .or_else(|| self.aura_hosts(entry, None).next());
        entry.attachment.is_some()
    }

    fn untapped_enlist_entry(&self, candidate: &entries::EntryMove, player: Player) -> bool {
        if candidate.controller != player
            || candidate.tapped
            || candidate.intrinsic_entry_card().is_some_and(|card| {
                self.self_entry_definition_requires_tapped(card, candidate.before.id, player)
            })
        {
            return false;
        }
        let Some(view) = self.ghost_entry_preview(candidate) else {
            return false;
        };
        !self.external_entry_kinds_require_tapped(
            view.kinds,
            player,
            view.card.is_basic_land(),
            view.snow,
        ) && !self
            .state
            .static_sources
            .iter()
            .any(|&source| entry_tap::subtype_entry_tap_provider(self, source, Some(&view)))
    }

    pub(super) fn returning_enlist_candidate(
        &self,
        source: ObjectRef,
        id: CardId,
        player: Player,
        purpose: EnlistUse,
        preview: &mut EnlistPreview,
    ) -> bool {
        let exiles = self.exiles_uncast_creature_entries();
        // CR 614.12. Assess replacements without the other entrants. After
        // CR 610.3's simultaneous return, their static abilities all apply.
        let kinds = if purpose == EnlistUse::TapThenReturn {
            crate::cards::ENCHANTMENT_KIND
        } else {
            u16::MAX
        };
        self.released_attack_cost_form(id, kinds, &mut preview.models, |movement| {
            if matches!(purpose, EnlistUse::BeforeRelease(_)) && movement.copy_preparation.is_none()
            {
                return false;
            }
            let mut candidate = movement.clone();
            if exiles && self.uncast_entry_is_projected_creature(&candidate)
                || !self.stage_projected_enlist_attachment(&mut candidate, None)
                || !self.untapped_enlist_entry(&candidate, player)
            {
                return false;
            }
            let batch = EnlistBatch {
                board: self,
                player,
                source,
                candidate: Some(&candidate),
            };
            if let EnlistUse::BeforeRelease(other) = purpose {
                if preview.limits.departures == 0 {
                    preview.limits.partial = true;
                    return false;
                }
                let Some(first) = batch.first_board(&mut preview.limits) else {
                    return false;
                };
                if first.object_ref(other.card) != other
                    || !Self::attack_return_candidate(&first, player, other.card)
                {
                    return false;
                }
                preview.limits.departures -= 1;
                let arrival = first.object_ref(id);
                return first.attack_return_projection(player).cost_departures(
                    &[other],
                    Zone::Hand,
                    &mut |after| {
                        after.reference(other.card) != other
                            && EnlistReturns::with_enlist_entries(
                                after,
                                player,
                                other,
                                &[arrival],
                                &mut preview.limits,
                                &mut |final_board, _| {
                                    eligible_contributor(final_board, player, arrival)
                                },
                            )
                    },
                );
            }
            let usable = |form: ReleasedForm| {
                form.creature
                    && (purpose != EnlistUse::TapThenReturn || form.enchantment)
                    && (form.haste || self.preview_entry_riot(movement).is_some())
            };
            let natural = candidate.copy_preparation.is_none();
            if natural
                && let Some(Some(form)) = preview
                    .natural
                    .get(linear::identity(Some(candidate.before.reference)))
                && form.source == source
            {
                return usable(*form);
            }
            batch.visit_forms(&[], &mut preview.limits, &mut |world, batch| {
                ability_evaluation::during_visit(world, || {
                    let query = characteristic_query::CharacteristicQuery::in_world(world);
                    let form = |card| {
                        let kinds = if world.object(card).controller == player {
                            CharacteristicWorld::kinds(world, card)
                        } else {
                            0
                        };
                        let creature = kinds & crate::cards::CREATURE_KIND != 0;
                        ReleasedForm {
                            source,
                            creature,
                            enchantment: kinds & crate::cards::ENCHANTMENT_KIND != 0,
                            haste: creature && query.keywords(card).contains(Keywords::HASTE),
                        }
                    };
                    if natural && batch.cacheable {
                        for &object in batch.exiled.iter().take(combat_menu::CLASSES) {
                            *preview.natural.entry(linear::identity(Some(object))) =
                                Some(form(object.card));
                        }
                    }
                    usable(form(id))
                })
            })
        })
    }

    pub(super) fn visit_enlist_actions(
        &self,
        player: Player,
        proposed: Option<&Action>,
        partial: &mut bool,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let enlist = self
            .state
            .attack_enlist
            .as_ref()
            .filter(|e| e.next < e.slots.len())
            .or_rollback("attack enlist");
        if emit(Action::ChooseEnlist { contributor: None }) {
            return true;
        }
        let only = match proposed {
            Some(Action::ChooseEnlist {
                contributor: Some(r),
            }) => Some(*r),
            Some(_) => return false,
            None => None,
        };
        let tax = self.selected_attack_tax();
        let due = self.attack_returns_due();
        let releases = if due == 0 {
            Vec::new()
        } else {
            self.enlist_release_sources(self, player, None)
        };
        let mut reserved = linear::IdSet::default();
        for attack in &self.state.selected_attackers {
            reserved.insert(attack.card);
        }
        for contributor in enlist.slots.iter().filter_map(|slot| slot.contributor) {
            reserved.insert(contributor.card);
        }
        let mut projections = 0;
        let mut preview = EnlistPreview::new();
        let returns = self.enlist_reservations(
            self,
            player,
            None,
            |id| releases.get(id as usize).copied().flatten(),
            &mut preview,
        );
        *partial |= preview.limited();
        let Some(mut returns) = returns else {
            return false;
        };
        let payment = std::cell::LazyCell::new(|| self.attack_return_projection(player));
        for index in self.entry_candidate_ids(only) {
            legality_work::charge(1);
            let reference = self.object_ref(index as CardId);
            if reserved.contains(reference.card) {
                continue;
            }
            if let Some(Some(source)) = releases.get(index) {
                // Several contributors can share a release, but two distinct
                // prisons cannot be returned for a single Serpent.
                if returns.required.len() == due
                    && !returns.required.contains(linear::identity(Some(*source)))
                {
                    continue;
                }
                // A prospective Haste query can read the entire board. Bound
                // indexed projections and check raw proposals individually.
                if projections == combat_menu::CLASSES {
                    *partial = true;
                    continue;
                }
                projections += 1;
                let direct =
                    payment.can_release_contributor(*source, reference.card, player, &mut preview);
                // Raw proposals start with their own copy-model allowance.
                *partial |= preview.limited();
                if !direct && due == 1 {
                    continue;
                }
                // The same creature can gain haste from another release,
                // either before its entry or while it waits on the battlefield.
                if !direct {
                    returns.waiting.push(reference);
                }
                if !returns.waiting.is_empty() {
                    let legal =
                        returns.payable(self, player, due, None, Some(*source), &mut preview);
                    if !direct {
                        returns.waiting.pop();
                    }
                    *partial |= preview.limited();
                    if !legal {
                        continue;
                    }
                }
                // With a tax, the funding check below sees the proposed
                // reservation in each actual payment world. Without one,
                // check it here before admitting an incompatible copy.
                if tax == 0 && due > 1 && self.object(reference.card).card.entry_copy().is_some() {
                    let legal = Self::enough_attack_returns(
                        self,
                        player,
                        due,
                        None,
                        Some(reference),
                        &mut preview,
                    );
                    *partial |= preview.limited();
                    if !legal {
                        continue;
                    }
                }
            } else if !eligible_contributor(self, player, reference) {
                let object = &self.state.objects[index];
                if due == 0
                    || object.zone != Zone::Battlefield
                    || object.tapped
                    || object.controller != player
                {
                    continue;
                }
                if preview.limits.departures == 0 {
                    *partial = true;
                    continue;
                }
                returns.waiting.push(reference);
                let legal = returns.payable(self, player, due, None, None, &mut preview);
                returns.waiting.pop();
                *partial |= preview.limits.partial;
                if !legal {
                    continue;
                }
            }
            if tax != 0 {
                let mut preview = self.clone();
                let enlist = preview
                    .state
                    .attack_enlist
                    .as_mut()
                    .or_rollback("attack enlist");
                enlist.slots[enlist.next].contributor = Some(reference);
                if !preview.combat_tax_menu_fundable(player, tax, partial) {
                    continue;
                }
            }
            if emit(Action::ChooseEnlist {
                contributor: Some(reference),
            }) {
                return true;
            }
        }
        false
    }

    pub(super) fn choose_enlist(&mut self, player: Player, contributor: Option<ObjectRef>) {
        let enlist = self
            .state
            .attack_enlist
            .as_mut()
            .or_rollback("attack enlist");
        enlist.slots[enlist.next].contributor = contributor;
        enlist.next += 1;
        if enlist.next == enlist.slots.len() {
            self.begin_attack_payment_or_commit(player);
        }
    }

    fn begin_attack_payment_or_commit(&mut self, player: Player) {
        let generic = self.selected_attack_tax();
        if generic == 0 && self.attack_returns_due() == 0 {
            self.pay_enlist_contributors(player);
            self.state.cast_rollback = None;
            self.finish_attack_declaration(player, true);
        } else {
            let attackers = self
                .state
                .selected_attackers
                .iter()
                .map(|a| self.object_ref(a.card))
                .collect();
            self.start_combat_payment(player, generic, CombatDeclaration::Attack(attackers));
        }
    }

    pub(super) fn enlist_contributors(&self) -> impl Iterator<Item = ObjectRef> + '_ {
        self.state
            .attack_enlist
            .iter()
            .flat_map(|enlist| enlist.slots.iter().filter_map(|slot| slot.contributor))
    }

    pub(super) fn enlist_payable_in<W: AttackReturnWorld + ?Sized>(
        &self,
        world: &W,
        player: Player,
    ) -> bool {
        self.enlist_costs_payable(world, player, None, &mut false)
    }

    pub(super) fn enlist_costs_payable<W: AttackReturnWorld + ?Sized>(
        &self,
        world: &W,
        player: Player,
        projection: Option<(usize, ObjectRef)>,
        partial: &mut bool,
    ) -> bool {
        let departing = projection.map(|(_, source)| source);
        let releases =
            std::cell::LazyCell::new(|| self.enlist_release_sources(world, player, departing));
        let mut preview = EnlistPreview::new();
        let returns = self.enlist_reservations(
            world,
            player,
            departing,
            |id| releases.get(id as usize).copied().flatten(),
            &mut preview,
        );
        *partial |= preview.limited();
        let Some(returns) = returns else { return false };
        if returns.waiting.is_empty() && returns.required.len() == 0 {
            return true;
        }
        let due = projection.map_or_else(|| self.attack_returns_due(), |(due, _)| due);
        let legal = returns.payable(world, player, due, departing, None, &mut preview);
        *partial |= preview.limited();
        legal
    }

    // The next enlist choice and every payment preview must retain the
    // same earlier reservations, including those requiring several returns.
    fn enlist_reservations<W: AttackReturnWorld + ?Sized>(
        &self,
        world: &W,
        player: Player,
        departing: Option<ObjectRef>,
        release: impl Fn(CardId) -> Option<ObjectRef>,
        preview: &mut EnlistPreview,
    ) -> Option<EnlistReturns> {
        let payment = std::cell::LazyCell::new(|| world.attack_return_projection(player));
        let several = std::cell::LazyCell::new(|| self.attack_returns_due() > 1);
        let mut checked = Vec::new();
        let mut returns = EnlistReturns::default();
        for object in self.enlist_contributors() {
            if eligible_contributor(world, player, object) {
                continue;
            }
            if world.reference(object.card) != object {
                return None;
            }
            let body = world.object(object.card);
            if body.zone == Zone::Battlefield && body.controller == player && !body.tapped {
                returns.waiting.push(object);
                continue;
            }
            if body.zone != Zone::Exile {
                return None;
            }
            let source = release(object.card)?;
            let key = (body.card, body.owner, source);
            let direct = if let Some((_, direct)) = legality_work::rows(&checked)
                .iter()
                .find(|(prior, _)| *prior == key)
            {
                *direct
            } else {
                if checked.len() == combat_menu::CLASSES {
                    preview.limits.partial = true;
                    return None;
                }
                let direct = payment.can_release_contributor(source, object.card, player, preview);
                checked.push((key, direct));
                direct
            };
            if !direct {
                if !*several {
                    return None;
                }
                returns.waiting.push(object);
            }
            if Some(source) != departing || world.reference(source.card) == source {
                returns.required.insert(linear::identity(Some(source)));
            }
        }
        Some(returns)
    }

    // Follow only the reserved exile incarnation through a committed return.
    // A replacement that prevented entry, or another card reusing a slot,
    // can never stand in for that contributor.
    pub(super) fn bind_returned_enlist_contributors(&mut self, events: &[ZoneChange]) {
        let Some(enlist) = self.state.attack_enlist.as_mut() else {
            return;
        };
        let mut arrivals = linear::IdMap::<Option<ObjectRef>>::default();
        for event in events {
            if event.moved
                && event.before.zone == Zone::Exile
                && event.destination == Zone::Battlefield
            {
                *arrivals.entry(linear::identity(Some(event.before.reference))) = Some(event.after);
            }
        }
        for slot in &mut enlist.slots {
            if let Some(arrival) = arrivals.get(linear::identity(slot.contributor)) {
                slot.contributor = *arrival;
            }
        }
    }

    pub(super) fn pay_one_enlist_contributor(&mut self, player: Player, contributor: ObjectRef) {
        let enlist = self
            .state
            .attack_enlist
            .as_mut()
            .or_rollback("enlist payment");
        let slot = (&mut enlist.slots)
            .into_iter()
            .find(|slot| slot.contributor == Some(contributor))
            .or_rollback("announced contributor");
        slot.contributor = None;
        let slot = slot.clone();
        self.pay_enlist_slot(player, slot, contributor);
    }

    pub(super) fn pay_enlist_contributors(&mut self, player: Player) {
        assert!(self.enlist_payable_in(self, player));
        let Some(enlist) = self.state.attack_enlist.take() else {
            return;
        };
        for slot in enlist.slots {
            let Some(contributor) = slot.contributor else {
                continue;
            };
            self.pay_enlist_slot(player, slot, contributor);
        }
    }

    fn pay_enlist_slot(&mut self, player: Player, mut slot: EnlistSlot, contributor: ObjectRef) {
        self.tap_objects_as(player, &[contributor.card]);
        // The linked bonus exists even if subsequent mana funding removed
        // the original ability. A surviving source uses its live controller.
        let source_id = slot.source.reference.card;
        let live_source = (self.on_battlefield(source_id)
            && self.object_ref(source_id) == slot.source.reference)
            .then(|| self.object_view(source_id));
        if let Some(source) = &live_source {
            slot.source.controller = source.controller;
        }
        if self.queue_trigger(&slot.source, slot.ability) {
            let power = self.stats(contributor.card).power;
            self.state.pending_trigger_mut().event_object = Some(Box::new(EventObjectView {
                object: contributor,
                facts: EventObjectFacts::ChosenCostCreaturePower(power),
                semantic_objects: None,
                conniver_creature: None,
                subtype_lki: None,
            }));
        }
        if let Some(source) = live_source {
            for (index, ability) in source.trigger_templates() {
                if ability.condition.event() == TriggerCondition::SelfEnlists {
                    self.queue_trigger(&source, index);
                }
            }
        }
    }

    pub(super) fn resolve_enlist_bonus(&mut self, item: &SpellView) {
        let Some(source) = item.source else {
            return;
        };
        if self.on_battlefield(source.id) && self.object_ref(source.id) == source.object {
            let power = self.chosen_cost_creature_power(item);
            self.state.objects[source.id as usize].growth += Stats {
                power,
                toughness: 0,
            };
        }
    }
}
