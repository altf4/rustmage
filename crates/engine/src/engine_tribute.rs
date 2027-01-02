//! Tribute is an optional as-entry placement by the chosen opponent.
//! Paying and actually receiving counters are separate facts.
use super::entries::{EntryBatch, EntryMove};
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Outcome {
    Declined,
    Paid(u64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct EntryTributeChoiceView {
    /// Hidden-zone references remain private during the replacement.
    pub entrant: Option<ObjectRef>,
    /// The face-up entrant is visible before choosing a replacement (CR 400.6).
    pub card: Card,
    /// Printed tribute amount, before replacements.
    pub counters: u8,
    /// Earlier choices are public to the next player applying a replacement.
    pub paid: Option<bool>,
    pub pending_plus_one: u64,
    pub riot_haste: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl EntryMove {
    pub(super) fn tribute_amount(&self) -> Option<u8> {
        if self.skipped
            || self.before.zone == Zone::Battlefield
            || self.destination != Zone::Battlefield
            || self.face_down.is_some()
        {
            return None;
        }
        self.intrinsic_entry_card()?.tribute()
    }

    fn answer_tribute(&mut self, pay: bool) {
        let amount = self.tribute_amount().or_rollback("entrant with tribute");
        self.tribute = Some(if pay {
            self.counters.add(CounterKind::PlusOne, u64::from(amount));
            Outcome::Paid(u64::from(amount))
        } else {
            Outcome::Declined
        });
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// Both Tribute and Unleash use the prospective recipient, including
    /// entry type changes and the frozen providers of a simultaneous batch.
    pub(super) fn entry_plus_one_prohibited(
        &self,
        batch: &EntryBatch,
        movement: &EntryMove,
    ) -> bool {
        let controller = movement.controller;
        let mut kinds = movement.entry_kinds();
        if let Some(frozen) = &batch.frozen {
            let mut count = Counters::of(CounterKind::PlusOne, 1);
            let mut subtypes = Self::entry_replacement_subtypes(movement);
            frozen
                .entries
                .apply_types(controller, &mut kinds, &mut subtypes);
            frozen
                .entries
                .remove_prohibited(kinds, controller, &mut count);
            count.plus_one == 0
        } else {
            if movement.requires_characteristic_preview(self)
                && let Some(preview) = self.ghost_entry_preview(&movement.replacement_preview())
            {
                kinds = preview.kinds;
            }
            replacements::entry_counter_kind_prohibited(
                self,
                kinds,
                controller,
                CounterKind::PlusOne,
            )
        }
    }

    pub(super) fn offer_entry_tribute(&mut self, index: usize) -> bool {
        let batch = self.state.entry_batch.as_ref().or_rollback("entry batch");
        let movement = &batch.moves[index];
        if movement.tribute.is_some() || movement.tribute_amount().is_none() {
            return false;
        }
        let controller = movement.controller;
        if self.entry_plus_one_prohibited(batch, movement) {
            self.choose_entry_tribute(false);
            return false;
        }
        // This engine has exactly two players. Choosing the sole opponent does
        // not target them or pass priority.
        self.state.pending = Pending::EntryTribute {
            player: controller.other(),
        };
        true
    }

    pub(super) fn choose_entry_tribute_order(&mut self, tribute_first: bool) {
        let batch = self.state.entry_batch.as_mut().or_rollback("entry batch");
        batch
            .keyword_choices
            .as_mut()
            .or_rollback("entry keywords")
            .tribute_first = Some(tribute_first);
    }

    pub(super) fn choose_entry_tribute(&mut self, pay: bool) {
        let batch = self.state.entry_batch.as_mut().or_rollback("entry batch");
        let index = batch.current_entry_keyword().or_rollback("current tribute");
        batch
            .keyword_choices
            .as_mut()
            .or_rollback("entry keywords")
            .tribute_first = None;
        batch.moves[index].answer_tribute(pay);
    }

    pub(super) fn entry_tribute_view(&self, viewer: Player) -> Option<EntryTributeChoiceView> {
        if !matches!(
            self.state.pending,
            Pending::EntryTribute { .. }
                | Pending::EntryTributeOrder { .. }
                | Pending::EntryRiot { .. }
        ) {
            return None;
        }
        let batch: &EntryBatch = self.state.entry_batch.as_deref()?;
        let movement = &batch.moves[batch.current_entry_keyword()?];
        Self::tribute_choice(
            movement,
            self.entry_keyword_reference_visible(movement, viewer),
        )
    }

    pub(super) fn entry_tribute_answers(&self, viewer: Player) -> Vec<EntryTributeChoiceView> {
        let Some(batch) = self.state.entry_batch.as_deref() else {
            return Vec::new();
        };
        let Some(order) = &batch.keyword_choices else {
            return Vec::new();
        };
        // A later entrant or counter replacement can pause this event after
        // another player has already answered. Keep the public answers, but
        // never project the slot of a private card to identify the entrant.
        let visible =
            entries::batch_visibility(self.information_mask(viewer), &self.state.known_hand);
        order
            .order
            .iter()
            .take(order.next + 1)
            .filter_map(|&index| {
                let movement = &batch.moves[index];
                movement.tribute?;
                let show = visible(movement)
                    && (movement.before.zone != Zone::Library
                        || self.may_see_library_top_reference(viewer, movement.before.owner));
                Self::tribute_choice(movement, show)
            })
            .collect()
    }

    fn tribute_choice(movement: &EntryMove, visible: bool) -> Option<EntryTributeChoiceView> {
        Some(EntryTributeChoiceView {
            entrant: visible.then_some(movement.before.reference),
            card: movement.before.card,
            counters: movement.tribute_amount()?,
            paid: movement
                .tribute
                .map(|answer| matches!(answer, Outcome::Paid(_))),
            pending_plus_one: movement.counters.plus_one,
            riot_haste: movement.has_riot_haste(),
        })
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ZoneChange {
    pub(super) fn tribute_paid_counters(&self) -> u64 {
        match self.tribute {
            Some(Outcome::Paid(n)) => n,
            _ => 0,
        }
    }

    pub(super) fn entry_placements(
        &self,
        mut counters: Counters,
    ) -> impl Iterator<Item = (ObjectRef, Counters, Player)> + Clone {
        let controller = self
            .entry_counter_player
            .or_rollback("battlefield entry controller");
        let amount = self.tribute_paid_counters();
        let opponent = (amount > 0).then(|| {
            counters
                .remove(CounterKind::PlusOne, amount)
                .or_rollback("actual tribute counters");
            (
                self.after,
                Counters::of(CounterKind::PlusOne, amount),
                controller.other(),
            )
        });
        std::iter::once((self.after, counters, controller)).chain(opponent)
    }
}
