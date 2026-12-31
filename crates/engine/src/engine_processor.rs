//! Processor payments choose public cards or opaque face-down piles (CR 406.4).
use super::*;
use entry_tap::EarlyEntryChoice;
use std::collections::BTreeMap;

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
    pub(super) picked: Vec<Pick>,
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
    blind: BTreeMap<u64, Vec<ObjectRef>>,
}

impl Options {
    fn remaining(&self, pile: u64, picked: &[Pick]) -> usize {
        self.blind[&pile].len()
            - picked
                .iter()
                .filter(|&&choice| choice == Pick::Pile(pile))
                .count()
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

    fn processor_options(&self, player: Player) -> Options {
        let viewer = self.decision_controller(player);
        let mut options = Options::default();
        for object in self.processor_cards(player) {
            if self.can_view_hideaway(viewer, object) {
                options.exact.push(object);
            } else {
                let pile = self
                    .face_down_exile_pile(object)
                    .or_rollback("blind exile pile");
                options.blind.entry(pile).or_default().push(object);
            }
        }
        options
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

    pub(super) fn advance_entry_processing(&mut self) -> bool {
        loop {
            let batch = self.state.entry_batch.as_ref().or_rollback("entry batch");
            let Some((index, movement, spec)) = batch
                .moves
                .iter()
                .enumerate()
                .filter_map(|(index, movement)| Some((index, movement, entry_spec(movement)?)))
                .min_by_key(|(index, movement, _)| {
                    (
                        !movement.entry_replacement_selected,
                        movement.controller != self.state.active,
                        *index,
                    )
                })
            else {
                return false;
            };
            if self.can_process(movement.controller, spec.amount)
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
    }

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
                picked: Vec::new(),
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
        let options = self.processor_options(player);
        options.exact.iter().any(|&object| {
            !selection.picked.contains(&Pick::Card(object))
                && emit(Action::ProcessExiledCard { object })
        }) || options.blind.keys().any(|&pile| {
            options.remaining(pile, &selection.picked) > 0
                && emit(Action::ProcessExiledPile { pile })
        })
    }

    pub(super) fn processor_choice_view(&self, viewer: Player) -> Option<ProcessorChoiceView> {
        let Pending::ProcessExile { player, selection } = &self.state.pending else {
            return None;
        };
        if !self.shares_information(viewer, *player) {
            return None;
        }
        let options = self.processor_options(*player);
        Some(ProcessorChoiceView {
            remaining: usize::from(selection.amount) - selection.picked.len(),
            optional: selection.continuation != Continuation::AdditionalCost,
            cards: options
                .exact
                .iter()
                .copied()
                .filter(|object| !selection.picked.contains(&Pick::Card(*object)))
                .collect(),
            piles: options
                .blind
                .keys()
                .filter_map(|&pile| {
                    let remaining = options.remaining(pile, &selection.picked);
                    (remaining != 0).then_some(ProcessorPileView { pile, remaining })
                })
                .collect(),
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
        let mut options = self.processor_options(player);
        let ids: Vec<_> = selection
            .picked
            .into_iter()
            .map(|pick| match pick {
                Pick::Card(object) => object.card,
                Pick::Pile(pile) => {
                    let cards = options
                        .blind
                        .get_mut(&pile)
                        .or_rollback("selected exile pile");
                    let index = if cards.len() == 1 {
                        0
                    } else {
                        self.state.rng.below(cards.len() as u64) as usize
                    };
                    cards.swap_remove(index).card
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
