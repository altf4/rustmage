//! Owned, non-targeting Devour choices and one simultaneous sacrifice event.
use super::*;
use ability_world::CharacteristicWorld;
use entry_tap::{EarlyEntryChoice, EntryTapEvent, ObservableEntryEffect};

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Preparation {
    pub(super) selected: legality_work::Rows<ObjectRef>,
    pub(super) closed: bool,
    sacrificed: Option<u64>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Preparation {
    pub(super) fn bytes(&self) -> usize {
        std::mem::size_of::<Self>() + self.selected.len() * std::mem::size_of::<ObjectRef>()
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct EntryDevourChoiceView {
    pub entrant: ObjectRef,
    pub selected: Vec<ObjectRef>,
    pub candidates: Vec<ObjectRef>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum EntryReplacementEffectKind {
    Devour,
    Reveal,
    PayLife,
    LookAtOpponentHand,
    RevealOpponentHand,
    Value,
    Processor,
    Exile,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct EntryReplacementEffect {
    pub source: ObjectRef,
    pub intrinsic: bool,
    pub kind: EntryReplacementEffectKind,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct EntryReplacementOrderView {
    pub entrant: ObjectRef,
    pub effects: [EntryReplacementEffect; 2],
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) enum Advance {
    Choosing,
    NestedEntry,
    Ready,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn needs_devour(movement: &entries::EntryMove) -> bool {
    movement.destination == Zone::Battlefield
        && movement.before.zone != Zone::Battlefield
        && !movement.skipped
        && movement.face_down.is_none()
        && movement
            .intrinsic_entry_card()
            .is_some_and(|card| card.devour().is_some())
        && movement
            .devour_preparation
            .as_ref()
            .is_none_or(|prep| prep.sacrificed.is_none())
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn selection_index(moves: &[entries::EntryMove], active: Player) -> Option<usize> {
    moves
        .iter()
        .enumerate()
        .filter(|(_, movement)| {
            needs_devour(movement)
                && movement
                    .devour_preparation
                    .as_ref()
                    .is_none_or(|prep| !prep.closed)
        })
        .min_by_key(|(index, movement)| {
            (
                !movement.entry_replacement_selected,
                movement.controller != active,
                *index,
            )
        })
        .map(|(index, _)| index)
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn replacement_entrant_group(
    moves: &[entries::EntryMove],
    active: Player,
    mut kind: impl FnMut(usize, &entries::EntryMove) -> Option<EntryReplacementEffectKind>,
) -> Vec<usize> {
    if moves
        .iter()
        .any(|movement| movement.entry_replacement_selected)
        || selection_index(moves, active).is_none() && moves.iter().any(needs_devour)
    {
        return Vec::new();
    }
    let kinds: Vec<_> = moves
        .iter()
        .enumerate()
        .filter_map(|(i, m)| kind(i, m).map(|kind| (i, kind)))
        .collect();
    let devour = kinds
        .iter()
        .any(|(_, kind)| *kind == EntryReplacementEffectKind::Devour);
    let controller = kinds
        .iter()
        .filter(|(_, kind)| devour || *kind != EntryReplacementEffectKind::Exile)
        .map(|(index, _)| moves[*index].controller)
        .min_by_key(|&player| player != active);
    kinds
        .into_iter()
        .filter(|(index, kind)| {
            Some(moves[*index].controller) == controller
                && (devour || *kind != EntryReplacementEffectKind::Exile)
        })
        .map(|(index, _)| index)
        .collect()
}

// Each old incarnation can be reserved by just one entrant.
// Index the batch once, including previous selections on skipped moves.
pub(super) fn reserved_objects(moves: &[entries::EntryMove]) -> linear::IdSet {
    let mut ids = linear::IdSet::default();
    for other in moves {
        if !other.skipped {
            ids.insert(linear::identity(Some(other.before.reference)));
        }
        if let Some(prep) = &other.devour_preparation {
            for &reference in &prep.selected {
                ids.insert(linear::identity(Some(reference)));
            }
        }
    }
    ids
}
fn is_candidate(
    world: &impl CharacteristicWorld,
    moves: &[entries::EntryMove],
    index: usize,
    id: CardId,
    reserved: &linear::IdSet,
) -> bool {
    let object = world.object(id);
    let movement = &moves[index];
    if object.zone != Zone::Battlefield || object.controller != movement.controller {
        return false;
    }
    let reference = world.reference(id);
    let Some(spec) = movement.before.card.devour() else {
        return false;
    };
    world.kinds(id) & spec.kinds != 0
        && !world.sacrifice_prohibited(id)
        && !reserved.contains(linear::identity(Some(reference)))
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn selections(
    moves: &[entries::EntryMove],
) -> impl Iterator<Item = (Player, ObjectRef)> + '_ {
    moves
        .iter()
        .filter(|movement| needs_devour(movement))
        .flat_map(|movement| {
            movement
                .devour_preparation
                .as_ref()
                .or_rollback("Devour selections are closed")
                .selected
                .iter()
                .copied()
                .map(|object| (movement.controller, object))
        })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn record_results(
    moves: &mut [entries::EntryMove],
    was_sacrificed: impl Fn(ObjectRef) -> bool,
) {
    for movement in moves.iter_mut().filter(|movement| needs_devour(movement)) {
        let prep = movement
            .devour_preparation
            .as_mut()
            .or_rollback("devour preparation");
        let count = prep
            .selected
            .iter()
            .filter(|&&object| was_sacrificed(object))
            .count();
        prep.sacrificed = Some(u64::try_from(count).capacity("devour sacrifice count exhausted"));
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn entry_counters(movement: &entries::EntryMove) -> u64 {
    let Some(count) = movement
        .devour_preparation
        .as_ref()
        .and_then(|prep| prep.sacrificed)
    else {
        return 0;
    };
    let spec = movement.before.card.devour().or_rollback("Devour result");
    count
        .checked_mul(u64::from(spec.counters_per_permanent))
        .capacity("devour counter amount exhausted")
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn current_entry_devour_index(&self) -> Option<usize> {
        selection_index(&self.state.entry_batch.as_ref()?.moves, self.state.active)
    }

    pub(super) fn entry_devour_candidates(&self) -> Vec<ObjectRef> {
        let Some(index) = self.current_entry_devour_index() else {
            return Vec::new();
        };
        let moves = &self
            .state
            .entry_batch
            .as_ref()
            .or_rollback("entry batch")
            .moves;
        let reserved = reserved_objects(moves);
        (0..self.state.objects.len())
            .map(|id| id as CardId)
            .filter(|&id| is_candidate(self, moves, index, id, &reserved))
            .map(|id| self.object_ref(id))
            .collect()
    }

    pub(super) fn choose_entry_devour(&mut self, object: ObjectRef) {
        let index = self
            .current_entry_devour_index()
            .or_rollback("current entry devour index");
        self.state
            .entry_batch
            .as_mut()
            .or_rollback("entry batch")
            .moves[index]
            .devour_preparation
            .get_or_insert_default()
            .selected
            .push(object);
    }

    pub(super) fn finish_entry_devour(&mut self) {
        let index = self
            .current_entry_devour_index()
            .or_rollback("current entry devour index");
        let movement = &mut self
            .state
            .entry_batch
            .as_mut()
            .or_rollback("entry batch")
            .moves[index];
        movement.entry_replacement_selected = false;
        movement.devour_preparation.get_or_insert_default().closed = true;
    }

    fn competing_entry_replacements(
        &self,
        index: usize,
        kind: EntryReplacementEffectKind,
    ) -> Option<EntryReplacementOrderView> {
        let movement = &self.state.entry_batch.as_ref()?.moves[index];
        let is_card = self.state.objects[movement.before.id as usize].is_card();
        let exile = if is_card {
            self.uncast_creature_entry_exile_source()?
        } else {
            self.uncast_creature_token_entry_exile_source()?
        };
        if !movement.is_uncast_entry(self, !is_card) {
            return None;
        }
        if !self.uncast_entry_is_projected_creature(movement) {
            return None;
        }
        let entrant = movement.before.reference;
        Some(EntryReplacementOrderView {
            entrant,
            effects: [
                EntryReplacementEffect {
                    source: entrant,
                    intrinsic: true,
                    kind,
                },
                EntryReplacementEffect {
                    source: exile,
                    intrinsic: false,
                    kind: EntryReplacementEffectKind::Exile,
                },
            ],
        })
    }

    fn competing_devour_replacements(&self, index: usize) -> Option<EntryReplacementOrderView> {
        let movement = &self.state.entry_batch.as_ref()?.moves[index];
        if movement.devour_preparation.is_some() {
            return None;
        }
        self.competing_entry_replacements(index, EntryReplacementEffectKind::Devour)
    }

    fn competing_observable_entry_replacements(
        &self,
        exile: &processor::ExileCapacity,
    ) -> Option<(usize, EntryReplacementOrderView)> {
        let batch = self.state.entry_batch.as_ref()?;
        self.uncast_creature_entry_exile_source()?;
        let include_tokens = self.uncast_creature_token_entry_exile_source().is_some();
        let selected = batch.moves.iter().any(|m| m.entry_replacement_selected);
        [self.state.active, self.state.active.other()]
            .into_iter()
            .find_map(|player| {
                batch
                    .moves
                    .iter()
                    .enumerate()
                    .find_map(|(index, movement)| {
                        if movement.controller != player
                            || selected && !movement.entry_replacement_selected
                            || movement.early_entry_choice.is_some()
                            || !movement.is_uncast_entry(self, include_tokens)
                        {
                            return None;
                        }
                        let effect = ObservableEntryEffect::for_move(movement)?;
                        if !effect.is_available(self, movement, exile) {
                            return None;
                        }
                        let order =
                            self.competing_entry_replacements(index, effect.order_kind())?;
                        // Never use the presence of a private reveal candidate to decide
                        // whether to show this public order choice.
                        self.ghost_entry_preview(&movement.replacement_preview())
                            .is_some_and(|view| view.printed_abilities_available())
                            .then_some((index, order))
                    })
            })
    }

    fn entry_replacement_precedes(&self, earlier: usize, later: usize) -> bool {
        let moves = &match self.state.entry_batch.as_ref() {
            Some(value) => value,
            None => return false,
        }
        .moves;
        let key = |index: usize| {
            (
                !moves[index].entry_replacement_selected,
                moves[index].controller != self.state.active,
                index,
            )
        };
        key(earlier) < key(later)
    }

    pub(super) fn entry_replacement_entrant_indices(&self) -> &[usize] {
        match self
            .state
            .entry_batch
            .as_ref()
            .and_then(|b| b.offer.as_ref())
        {
            Some(entries::EntryOffer::Entrants(indices)) => indices,
            _ => &[],
        }
    }
    fn next_entry_replacement_entrant_indices(
        &self,
        exile: &processor::ExileCapacity,
    ) -> Vec<usize> {
        let batch = self.state.entry_batch.as_ref().or_rollback("entry batch");
        if !batch.copying
            || batch.moves.len() < 2
            || self.uncast_creature_entry_exile_source().is_none()
        {
            return Vec::new();
        }
        replacement_entrant_group(&batch.moves, self.state.active, |index, movement| {
            self.entry_replacement_entrant_kind(index, movement, exile)
        })
    }

    fn entry_replacement_entrant_kind(
        &self,
        index: usize,
        movement: &entries::EntryMove,
        exile: &processor::ExileCapacity,
    ) -> Option<EntryReplacementEffectKind> {
        let include_tokens = self.uncast_creature_token_entry_exile_source().is_some();
        if !movement.is_uncast_entry(self, include_tokens)
            || !self.uncast_entry_is_projected_creature(movement)
        {
            return None;
        }
        let abilities = || {
            self.ghost_entry_preview(&movement.replacement_preview())
                .is_some_and(|view| view.printed_abilities_available())
        };
        let moves = &self.state.entry_batch.as_ref()?.moves;
        if needs_devour(movement) && movement.devour_preparation.is_none() && abilities() && {
            let reserved = reserved_objects(moves);
            (0..self.state.objects.len())
                .any(|id| is_candidate(self, moves, index, id as CardId, &reserved))
        } {
            return Some(EntryReplacementEffectKind::Devour);
        }
        if movement.early_entry_choice.is_none()
            && let Some(effect) = ObservableEntryEffect::for_move(movement)
            && effect.is_available(self, movement, exile)
            && abilities()
        {
            return Some(effect.order_kind());
        }
        Some(EntryReplacementEffectKind::Exile)
    }

    pub(super) fn advance_entry_replacement_entrant(&mut self) -> bool {
        let exile = processor::ExileCapacity::default();
        loop {
            let batch = self.state.entry_batch.as_ref().or_rollback("entry batch");
            if let Some((index, movement)) = batch
                .moves
                .iter()
                .enumerate()
                .find(|(_, m)| m.entry_replacement_selected)
            {
                if movement.early_entry_choice == Some(EarlyEntryChoice::Selected)
                    || needs_devour(movement) && movement.devour_preparation.is_some()
                {
                    return false;
                }
                let kind = self
                    .uncast_creature_entry_exile_source()
                    .and_then(|_| self.entry_replacement_entrant_kind(index, movement, &exile));
                match kind {
                    Some(EntryReplacementEffectKind::Exile) => {
                        self.apply_uncast_creature_entry_exile(index);
                    }
                    None => {
                        self.state
                            .entry_batch
                            .as_mut()
                            .or_rollback("entry batch")
                            .moves[index]
                            .entry_replacement_selected = false;
                    }
                    _ => return false,
                }
                continue;
            }
            let candidates = self.next_entry_replacement_entrant_indices(&exile);
            match candidates.as_slice() {
                [] => return false,
                &[index] => {
                    self.state
                        .entry_batch
                        .as_mut()
                        .or_rollback("entry batch")
                        .moves[index]
                        .entry_replacement_selected = true
                }
                &[first, ..] => {
                    let player = batch.moves[first].controller;
                    self.state
                        .entry_batch
                        .as_mut()
                        .or_rollback("entry batch")
                        .offer = Some(entries::EntryOffer::Entrants(candidates.into()));
                    self.state.pending = Pending::EntryReplacementEntrant { player };
                    return true;
                }
            }
        }
    }

    pub(super) fn entry_replacement_entrant_view(&self, viewer: Player) -> Option<Vec<ObjectRef>> {
        let Pending::EntryReplacementEntrant { player } = self.state.pending else {
            return None;
        };
        if !self.shares_information(viewer, player) {
            return None;
        }
        let batch = self.state.entry_batch.as_ref()?;
        let visible =
            entries::batch_visibility(self.information_mask(viewer), &self.state.known_hand);
        self.choice_hint(|| {
            Some(
                self.entry_replacement_entrant_indices()
                    .iter()
                    .filter_map(|&index| {
                        let movement = &batch.moves[index];
                        visible(movement).then_some(movement.before.reference)
                    })
                    .collect(),
            )
        })
    }

    pub(super) fn current_entry_replacement_order(
        &self,
    ) -> Option<(usize, EntryReplacementOrderView)> {
        match self.state.entry_batch.as_ref()?.offer.as_ref()? {
            entries::EntryOffer::Order { index, order } => Some((*index, order.clone())),
            _ => None,
        }
    }

    pub(super) fn advance_observable_entry_order(&mut self, before: Option<usize>) -> bool {
        if self.advance_entry_tap_effects() {
            return true;
        }
        let exile = processor::ExileCapacity::default();
        loop {
            if let Some(index) = self.early_entry_value_index() {
                if self.offer_entry_value(index) {
                    return true;
                }
                continue;
            }
            let batch = self.state.entry_batch.as_ref().or_rollback("entry batch");
            let selected = batch.moves.iter().any(|m| m.entry_replacement_selected);
            let entry_return = batch
                .moves
                .iter()
                .enumerate()
                .filter(|(_, movement)| {
                    (!selected || movement.entry_replacement_selected)
                        && movement.early_entry_choice.is_none()
                        && entry_choices::needs_early_object_choice(movement)
                })
                .min_by_key(|(index, movement)| (movement.controller != self.state.active, *index))
                .map(|(index, _)| index);
            if let Some((index, order)) = self.competing_observable_entry_replacements(&exile)
                && entry_return.is_none_or(|other| !self.entry_replacement_precedes(other, index))
            {
                if before.is_some_and(|later| !self.entry_replacement_precedes(index, later)) {
                    return false;
                }
                let player = batch.moves[index].controller;
                self.state
                    .entry_batch
                    .as_mut()
                    .or_rollback("entry batch")
                    .offer = Some(entries::EntryOffer::Order { index, order });
                self.state.pending = Pending::EntryReplacement { player };
                return true;
            }

            let Some(index) = entry_return else {
                return false;
            };
            if before.is_some_and(|later| !self.entry_replacement_precedes(index, later)) {
                return false;
            }
            let movement = &batch.moves[index];
            let available = ObservableEntryEffect::for_move(movement)
                .is_some_and(|effect| effect.is_available(self, movement, &exile))
                && self
                    .ghost_entry_preview(&movement.replacement_preview())
                    .is_some_and(|view| view.printed_abilities_available());
            let choice = if available {
                EarlyEntryChoice::Selected
            } else if matches!(
                movement.intrinsic_entry_choice(),
                Some(crate::cards::EntryChoiceKind::PutCounterOnControlledPermanent { .. })
            ) {
                EarlyEntryChoice::ValueFinished
            } else {
                EarlyEntryChoice::ReturnFinished(None)
            };
            self.state
                .entry_batch
                .as_mut()
                .or_rollback("entry batch")
                .moves[index]
                .early_entry_choice = Some(choice);
        }
    }

    pub(super) fn choose_intrinsic_entry_first(
        &mut self,
        index: usize,
        kind: EntryReplacementEffectKind,
    ) {
        let batch = self.state.entry_batch.as_mut().or_rollback("entry batch");
        let movement = &mut batch.moves[index];
        if kind == EntryReplacementEffectKind::Devour {
            movement.devour_preparation.get_or_insert_default();
            return;
        }
        if kind == EntryReplacementEffectKind::Processor {
            self.start_entry_processing(index);
            return;
        }
        movement.early_entry_choice = Some(EarlyEntryChoice::Selected);
        if matches!(
            kind,
            EntryReplacementEffectKind::LookAtOpponentHand
                | EntryReplacementEffectKind::RevealOpponentHand
                | EntryReplacementEffectKind::Value
        ) {
            return;
        }
        let mut event = EntryTapEvent {
            index,
            effects: Default::default(),
            payment: None,
            reveal: None,
        };
        match ObservableEntryEffect::for_move(movement)
            .or_rollback("chosen observable entry effect")
        {
            ObservableEntryEffect::Reveal(reveal) => event.reveal = Some(reveal),
            ObservableEntryEffect::PayLife(cost) => event.payment = Some(cost),
            ObservableEntryEffect::Value(_) => unreachable!("entry value choice"),
            ObservableEntryEffect::Processor(_) => unreachable!("processor entry choice"),
        }
        batch.tap_events.push(event);
    }

    pub(super) fn advance_entry_devour(&mut self) -> Advance {
        while let Some(index) = self.current_entry_devour_index() {
            if self.advance_observable_entry_order(Some(index)) {
                return Advance::Choosing;
            }
            let movement = &self
                .state
                .entry_batch
                .as_ref()
                .or_rollback("entry batch")
                .moves[index];
            if !self.entry_devour_candidates().is_empty()
                && self
                    .ghost_entry_preview(&movement.replacement_preview())
                    .is_some_and(|view| view.printed_abilities_available())
            {
                let player = movement.controller;
                self.state.pending = if let Some(order) = self.competing_devour_replacements(index)
                {
                    self.state
                        .entry_batch
                        .as_mut()
                        .or_rollback("entry batch")
                        .offer = Some(entries::EntryOffer::Order { index, order });
                    Pending::EntryReplacement { player }
                } else {
                    Pending::EntryDevour { player }
                };
                return Advance::Choosing;
            }
            self.finish_entry_devour();
        }
        if !self
            .state
            .entry_batch
            .as_ref()
            .or_rollback("entry batch")
            .moves
            .iter()
            .any(needs_devour)
        {
            return Advance::Ready;
        }

        // No state changes during selection. Freeze and perform all selected
        // sacrifices together. Their zone events can immediately return linked
        // cards, so suspend this still-uncommitted batch during that entry.
        let mut batch = self.state.entry_batch.take().or_rollback("entry batch");
        let sacrifices = selections(&batch.moves)
            .map(|(controller, object)| (controller, object.card))
            .collect::<Vec<_>>();
        if !sacrifices.is_empty() {
            assert!(
                self.sacrifice_cost_batch_outcome(&sacrifices).is_some(),
                "valid Devour selections"
            );
        }
        record_results(&mut batch.moves, |object| {
            self.object_ref(object.card) != object
        });
        let nested = self.state.entry_batch.is_some();
        self.resume_entry_after_nested(batch);
        if nested {
            Advance::NestedEntry
        } else {
            Advance::Ready
        }
    }

    pub(super) fn resume_entry_after_nested(&mut self, batch: Box<entries::EntryBatch>) {
        let mut next = &mut self.state.entry_batch;
        while let Some(nested) = next {
            next = &mut nested.resume_entry;
        }
        *next = Some(batch);
    }

    pub(super) fn entry_devour_view(&self, viewer: Player) -> Option<EntryDevourChoiceView> {
        if !matches!(self.state.pending, Pending::EntryDevour { .. }) {
            return None;
        }
        let movement =
            &self.state.entry_batch.as_ref()?.moves[self.current_entry_devour_index()?];
        if !entries::visible_mask(
            movement,
            self.information_mask(viewer),
            &self.state.known_hand,
        ) {
            return None;
        }
        Some(EntryDevourChoiceView {
            entrant: movement.before.reference,
            selected: movement
                .devour_preparation
                .as_ref()
                .map_or_else(Vec::new, |prep| prep.selected.to_vec()),
            candidates: self.choice_hint(|| self.entry_devour_candidates()),
        })
    }

    pub(super) fn entry_replacement_order_view(
        &self,
        viewer: Player,
    ) -> Option<EntryReplacementOrderView> {
        if !matches!(self.state.pending, Pending::EntryReplacement { .. }) {
            return None;
        }
        let (index, order) = self.current_entry_replacement_order()?;
        let movement = &self.state.entry_batch.as_ref()?.moves[index];
        entries::visible_mask(
            movement,
            self.information_mask(viewer),
            &self.state.known_hand,
        )
        .then_some(order)
    }
}
