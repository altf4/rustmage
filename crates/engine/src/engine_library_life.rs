//! One public reveal followed by separately resolving payments for its exact cards.
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct RevealedLibraryLife {
    remaining: legality_work::Rows<ObjectRef>,
    current: Option<ObjectRef>,
    paid: legality_work::Rows<ObjectRef>,
    life: u16,
}
impl RevealedLibraryLife {
    pub(super) fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + std::mem::size_of_val(self.remaining.as_slice())
            + std::mem::size_of_val(self.paid.as_slice())
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct RevealedLibraryLifeView {
    pub controller: Player,
    pub life: u16,
    pub remaining: Vec<ObjectView>,
    pub current: Option<ObjectView>,
    pub paid: Vec<ObjectView>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    fn library_life_sequence(&self) -> Option<&RevealedLibraryLife> {
        self.state
            .resolving
            .as_ref()?
            .facts
            .as_ref()?
            .revealed_library_life
            .as_deref()
    }

    fn exact_card_in_library(&self, object: ObjectRef, owner: Player) -> bool {
        let card = &self.state.objects[object.card as usize];
        card.generation == object.generation && card.zone == Zone::Library && card.owner == owner
    }

    pub(super) fn start_revealed_library_life(
        &mut self,
        controller: Player,
        count: u16,
        life: u16,
    ) {
        let remaining: legality_work::Rows<_> =
            exile::top_library_cards(self, controller, u128::from(count))
                .into_iter()
                .map(|id| self.object_ref(id))
                .collect();
        let Some(&top) = remaining.first() else {
            return;
        };
        self.remember_library_top(controller, top);
        for &object in &remaining {
            self.record_zone_reveal(
                self.state.objects[object.card as usize].card,
                controller,
                Zone::Library,
            );
        }
        self.state
            .active_resolution_mut()
            .facts
            .get_or_insert_default()
            .revealed_library_life = Some(Box::new(RevealedLibraryLife {
            remaining,
            current: None,
            paid: Default::default(),
            life,
        }));
    }

    /// Some(false) advances the program loop after completing a forced step.
    pub(super) fn advance_revealed_library_life(&mut self) -> Option<bool> {
        let sequence = self.library_life_sequence()?;
        let controller = self.state.active_resolution().item.controller;
        let mut candidates = sequence
            .remaining
            .iter()
            .copied()
            .filter(|&object| self.exact_card_in_library(object, controller));
        let first = candidates.next();
        let multiple = candidates.next().is_some();
        if multiple {
            self.state.pending = Pending::RevealedLibraryLifeChoice { player: controller };
            return Some(true);
        }
        if let Some(object) = first {
            return Some(self.begin_revealed_library_life_payment(object));
        }
        let sequence = self
            .state
            .active_resolution_mut()
            .facts
            .as_mut()?
            .revealed_library_life
            .take()?;
        let moves = sequence
            .paid
            .into_iter()
            .filter(|&object| self.exact_card_in_library(object, controller))
            .map(|object| {
                let mut movement = self.entry_move(object.card, Zone::Exile, false);
                movement.public_origin = true;
                movement
            })
            .collect::<Vec<_>>();
        if !moves.is_empty() {
            self.stage_entries(moves, None);
        }
        Some(false)
    }

    pub(super) fn visit_revealed_library_life_cards(
        &self,
        controller: Player,
        emit: &mut dyn FnMut(Action) -> bool,
    ) -> bool {
        self.library_life_sequence().is_some_and(|sequence| {
            sequence
                .remaining
                .iter()
                .copied()
                .filter(|&object| self.exact_card_in_library(object, controller))
                .any(|object| emit(Action::ChooseEffectObject { object }))
        })
    }

    pub(super) fn choose_revealed_library_life_card(&mut self, object: ObjectRef) {
        self.begin_revealed_library_life_payment(object);
        self.run_program();
    }

    fn begin_revealed_library_life_payment(&mut self, object: ObjectRef) -> bool {
        let resolution = self.state.active_resolution_mut();
        let payer = resolution.item.controller.other();
        let sequence = resolution
            .facts
            .as_mut()
            .and_then(|facts| facts.revealed_library_life.as_mut())
            .or_rollback("revealed library payment");
        let position = sequence
            .remaining
            .iter()
            .position(|&candidate| candidate == object)
            .or_rollback("revealed library payment card");
        sequence.remaining.remove(position);
        sequence.current = Some(object);
        let amount = i128::from(sequence.life);
        if self.start_optional_resolution_life(payer, amount, 0) {
            return true;
        }
        self.finish_revealed_library_life_card(false);
        false
    }

    pub(super) fn finish_revealed_library_life_card(&mut self, paid: bool) {
        let resolution = self.state.active_resolution_mut();
        let controller = resolution.item.controller;
        let Some(sequence) = resolution
            .facts
            .as_mut()
            .and_then(|facts| facts.revealed_library_life.as_mut())
        else {
            return;
        };
        let Some(object) = sequence.current.take() else {
            return;
        };
        if paid {
            sequence.paid.push(object);
        } else if self.exact_card_in_library(object, controller) {
            let mut movement = self.entry_move(object.card, Zone::Hand, false);
            movement.public_origin = true;
            movement.reveal_hand = true;
            self.stage_entries(vec![movement], None);
        }
    }

    pub(super) fn revealed_library_life_view(&self) -> Option<RevealedLibraryLifeView> {
        let sequence = self.library_life_sequence()?;
        let controller = self.state.active_resolution().item.controller;
        let view = |object: ObjectRef| {
            self.exact_card_in_library(object, controller)
                .then(|| self.object_view(object.card))
        };
        Some(RevealedLibraryLifeView {
            controller,
            life: sequence.life,
            remaining: sequence
                .remaining
                .iter()
                .copied()
                .filter_map(view)
                .collect(),
            current: sequence.current.and_then(view),
            paid: sequence.paid.iter().copied().filter_map(view).collect(),
        })
    }
}
