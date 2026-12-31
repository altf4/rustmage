//! Processor payments choose public cards or opaque face-down piles (CR 406.4).
use super::*;
use entry_tap::EarlyEntryChoice;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Pick {
    Card(ObjectRef),
    Pile(u64),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Continuation {
    Resolution {
        skip_to: usize,
    },
    AdditionalCost,
    Entry {
        entrant: ObjectRef,
        spec: crate::cards::EntryProcessorSpec,
    },
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Selection {
    pub(super) amount: u16,
    pub(super) picked: legality_work::Rows<Pick>,
    pub(super) continuation: Continuation,
}

impl Selection {
    pub(super) fn owned_bytes(&self) -> usize {
        std::mem::size_of::<Self>() + self.picked.len() * std::mem::size_of::<Pick>()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ProcessorPileView {
    pub pile: u64,
    pub remaining: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ProcessorChoiceView {
    pub remaining: usize,
    pub optional: bool,
    pub cards: Vec<ObjectRef>,
    pub piles: Vec<ProcessorPileView>,
}

#[derive(Default)]
struct Options {
    exact: Vec<ObjectRef>,
    blind: linear::IdMap<BlindPile>,
}

#[derive(Default)]
struct BlindPile {
    id: u64,
    cards: Vec<CardId>,
    reserved: usize,
}

/// Exile capacity is stable while ordering one pass of pending entry effects.
#[derive(Default)]
pub(super) struct ExileCapacity(std::cell::OnceCell<[usize; 2]>);

impl ExileCapacity {
    pub(super) fn can_process(&self, game: &Game, player: Player, amount: u16) -> bool {
        assert!(amount > 0);
        let counts = self.0.get_or_init(|| {
            let mut counts = [0; 2];
            for object in legality_work::rows(&game.state.objects) {
                if object.zone == Zone::Exile && object.is_card() {
                    counts[object.owner.index()] += 1;
                }
            }
            counts
        });
        counts[player.other().index()] >= usize::from(amount)
    }
}

impl Options {
    fn pile(&mut self, id: u64) -> &mut BlindPile {
        let pile = self.blind.entry(u128::from(id));
        pile.id = id;
        pile
    }

    fn available_piles(&self) -> Vec<ProcessorPileView> {
        let mut available = legality_work::rows(self.blind.values())
            .iter()
            .filter_map(|pile| {
                let remaining = pile.cards.len() - pile.reserved;
                (remaining != 0).then_some(ProcessorPileView {
                    pile: pile.id,
                    remaining,
                })
            })
            .collect();
        linear::order(&mut available, |pile| u128::from(pile.pile));
        available
    }
}

pub(super) fn entry_spec(
    movement: &entries::EntryMove,
) -> Option<crate::cards::EntryProcessorSpec> {
    if movement.skipped
        || movement.destination != Zone::Battlefield
        || movement.before.zone == Zone::Battlefield
        || movement.face_down.is_some()
        || matches!(
            movement.early_entry_choice,
            Some(EarlyEntryChoice::ProcessorFinished(_))
        )
    {
        return None;
    }
    movement.intrinsic_entry_card()?.entry_processor()
}

pub(super) fn add_entry_counters(movement: &mut entries::EntryMove) {
    if movement.destination == Zone::Battlefield
        && let Some(EarlyEntryChoice::ProcessorFinished(Some((kind, amount)))) =
            movement.early_entry_choice
    {
        movement.counters.add(kind, u64::from(amount));
    }
}

impl Game {
    fn processor_cards(&self, player: Player) -> impl Iterator<Item = ObjectRef> + '_ {
        legality_work::rows(&self.state.objects)
            .iter()
            .enumerate()
            .filter(move |(_, card)| {
                card.zone == Zone::Exile && card.owner == player.other() && card.is_card()
            })
            .map(|(id, _)| self.object_ref(id as CardId))
    }

    fn processor_options(&self, player: Player, picked: &legality_work::Rows<Pick>) -> Options {
        let viewers = self.information_mask(self.decision_controller(player));
        ability_evaluation::during_visit(self, || {
            let mut options = Options::default();
            let mut selected = linear::IdSet::default();
            for &pick in picked.iter() {
                match pick {
                    Pick::Card(object) => {
                        selected.insert(linear::identity(Some(object)));
                    }
                    Pick::Pile(pile) => options.pile(pile).reserved += 1,
                }
            }
            let has_exact_picks = selected.len() != 0;
            for object in self.processor_cards(player) {
                if let Some(pile) = self.unseen_exile_pile(object, viewers) {
                    options.pile(pile).cards.push(object.card);
                } else if !has_exact_picks || !selected.contains(linear::identity(Some(object))) {
                    options.exact.push(object);
                }
            }
            options
        })
    }

    pub(super) fn can_process(&self, player: Player, amount: u16) -> bool {
        assert!(amount > 0);
        self.processor_cards(player)
            .nth(usize::from(amount) - 1)
            .is_some()
    }

    pub(super) fn offer_resolution_processing(
        &mut self,
        player: Player,
        amount: u16,
        skip: usize,
    ) -> bool {
        let resolution = self.state.active_resolution_mut();
        let skip_to = resolution
            .pc
            .checked_add(skip)
            .or_rollback("program offset");
        assert!(skip_to <= resolution.program.len());
        if !self.can_process(player, amount) {
            self.state.active_resolution_mut().pc = skip_to;
            return false;
        }
        self.start_processor_selection(player, amount, Continuation::Resolution { skip_to });
        true
    }

    pub(super) fn start_additional_processing(&mut self, player: Player) {
        assert!(self.can_process(player, 1), "funded processor payment");
        self.start_processor_selection(player, 1, Continuation::AdditionalCost);
    }

    pub(super) fn entry_processing_pending(&self) -> bool {
        matches!(&self.state.pending, Pending::ProcessExile { selection, .. }
            if matches!(selection.continuation, Continuation::Entry { .. }))
    }

    pub(super) fn start_entry_processing(&mut self, index: usize) {
        let movement = &self
            .state
            .entry_batch
            .as_ref()
            .or_rollback("entry batch")
            .moves[index];
        let spec = entry_spec(movement).or_rollback("entry processor ability");
        self.start_processor_selection(
            movement.controller,
            spec.amount,
            Continuation::Entry {
                entrant: movement.before.reference,
                spec,
            },
        );
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn advance_entry_processing(&mut self) -> bool {
        let batch = self.state.entry_batch.as_ref().or_rollback("entry batch");
        let mut candidates = batch
            .moves
            .iter()
            .enumerate()
            .filter_map(|(index, movement)| {
                let priority = 2 * u8::from(!movement.entry_replacement_selected)
                    + u8::from(movement.controller != self.state.active);
                Some((index, entry_spec(movement)?, priority))
            })
            .collect();
        // Preserve batch order within each selected-first, APNAP cohort.
        linear::order(&mut candidates, |(_, _, priority)| u128::from(*priority));
        let exile = ExileCapacity::default();
        for (index, spec, _) in candidates {
            let batch = self.state.entry_batch.as_ref().or_rollback("entry batch");
            let movement = &batch.moves[index];
            if exile.can_process(self, movement.controller, spec.amount)
                && self
                    .ghost_entry_preview(&movement.replacement_preview())
                    .is_some_and(|view| view.printed_abilities_available())
            {
                self.start_entry_processing(index);
                return true;
            }
            self.state
                .entry_batch
                .as_mut()
                .or_rollback("entry batch")
                .moves[index]
                .early_entry_choice = Some(EarlyEntryChoice::ProcessorFinished(None));
        }
        false
    }
}

impl Game {
    fn start_processor_selection(
        &mut self,
        player: Player,
        amount: u16,
        continuation: Continuation,
    ) {
        self.state.pending = Pending::ProcessExile {
            player,
            selection: Box::new(Selection {
                amount,
                picked: Default::default(),
                continuation,
            }),
        };
    }

    pub(super) fn visit_processor_choices(
        &self,
        player: Player,
        selection: &Selection,
        emit: &mut dyn FnMut(Action) -> bool,
    ) -> bool {
        if selection.continuation != Continuation::AdditionalCost && emit(Action::DeclineProcessing)
        {
            return true;
        }
        let options = self.processor_options(player, &selection.picked);
        options
            .exact
            .iter()
            .any(|&object| emit(Action::ProcessExiledCard { object }))
            || options
                .available_piles()
                .into_iter()
                .any(|pile| emit(Action::ProcessExiledPile { pile: pile.pile }))
    }

    pub(super) fn processor_choice_view(&self, viewer: Player) -> Option<ProcessorChoiceView> {
        let Pending::ProcessExile { player, selection } = &self.state.pending else {
            return None;
        };
        // The actor can look at both their own cards and those accessible to a
        // player they control. That player cannot look at the actor's cards.
        if self.actor() != Some(viewer) {
            return None;
        }
        let options = self.processor_options(*player, &selection.picked);
        let piles = options.available_piles();
        Some(ProcessorChoiceView {
            remaining: usize::from(selection.amount) - selection.picked.len(),
            optional: selection.continuation != Continuation::AdditionalCost,
            cards: options.exact,
            piles,
        })
    }

    pub(super) fn choose_processor_payment(&mut self, pick: Option<Pick>) {
        let Pending::ProcessExile {
            player,
            mut selection,
        } = std::mem::replace(&mut self.state.pending, Pending::Priority)
        else {
            unreachable!("processor decision")
        };
        let Some(pick) = pick else {
            self.finish_processor_selection(selection.continuation, None);
            return;
        };
        selection.picked.push(pick);
        if selection.picked.len() < usize::from(selection.amount) {
            self.state.pending = Pending::ProcessExile { player, selection };
            return;
        }
        let mut options = self.processor_options(player, &selection.picked);
        let ids: Vec<_> = selection
            .picked
            .into_iter()
            .map(|pick| match pick {
                Pick::Card(object) => object.card,
                Pick::Pile(pile) => {
                    let cards = &mut options.pile(pile).cards;
                    let index = if cards.len() == 1 {
                        0
                    } else {
                        self.state.rng.below(cards.len() as u64) as usize
                    };
                    cards.swap_remove(index)
                }
            })
            .collect();
        self.finish_processor_selection(selection.continuation, Some(ids));
    }

    fn finish_processor_selection(
        &mut self,
        continuation: Continuation,
        cards: Option<Vec<CardId>>,
    ) {
        match continuation {
            Continuation::Resolution { skip_to } => {
                if let Some(cards) = cards {
                    self.move_processed_cards(&cards);
                } else {
                    self.state.active_resolution_mut().pc = skip_to;
                }
                self.run_program();
            }
            Continuation::AdditionalCost => {
                self.move_processed_cards(&cards.or_rollback("required processor payment"));
                self.finish_additional_processing();
            }
            Continuation::Entry { entrant, spec } => {
                let mut batch = self
                    .state
                    .entry_batch
                    .take()
                    .or_rollback("processor entrant");
                let movement = batch
                    .moves
                    .iter_mut()
                    .find(|movement| movement.before.reference == entrant)
                    .or_rollback("exact processor entrant");
                movement.early_entry_choice = Some(EarlyEntryChoice::ProcessorFinished(
                    cards.as_ref().map(|_| (spec.kind, spec.counters)),
                ));
                if let Some(cards) = cards {
                    self.move_processed_cards(&cards);
                }
                self.resume_entry_after_nested(batch);
            }
        }
    }

    fn move_processed_cards(&mut self, cards: &[CardId]) {
        // Replacement effects can change the destination without undoing payment.
        let events = self.move_objects_raw(cards, Zone::Graveyard);
        self.finish_zone_events(&events, &[]);
    }
}
