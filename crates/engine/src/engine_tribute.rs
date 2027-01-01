//! Tribute is an optional as-entry placement by the chosen opponent.
//! Paying and actually receiving counters are separate facts.
use super::entries::{EntryBatch, EntryMove};
use super::replacements::CounterPlacement;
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
    pub counters: u8,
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

    /// Run substitutions that depend on who placed the counters separately.
    /// Both placements belong to one simultaneous entry and are committed once.
    pub(super) fn split_entry_counters(&self, mut own: CounterPlacement) -> Vec<CounterPlacement> {
        let Some(Outcome::Paid(n)) = self.tribute else {
            return vec![own];
        };
        own.amount
            .remove(CounterKind::PlusOne, n)
            .or_rollback("unmodified tribute");
        let other = CounterPlacement {
            placed_by: own.controller.other(),
            amount: Counters::of(CounterKind::PlusOne, n),
            phyrexian_life: 0,
            ..own.clone()
        };
        vec![own, other]
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn offer_entry_tribute(&mut self, index: usize) -> bool {
        let batch = self.state.entry_batch.as_ref().or_rollback("entry batch");
        let movement = &batch.moves[index];
        if movement.tribute.is_some() || movement.tribute_amount().is_none() {
            return false;
        }
        let controller = movement.controller;
        let mut kinds = movement.entry_kinds();
        let prohibited = if let Some(frozen) = &batch.frozen {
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
        };
        if prohibited {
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
            Pending::EntryTribute { .. } | Pending::EntryTributeOrder { .. }
        ) {
            return None;
        }
        let batch: &EntryBatch = self.state.entry_batch.as_deref()?;
        let movement = &batch.moves[batch.current_entry_keyword()?];
        let visible = entries::visible_mask(
            movement,
            self.information_mask(viewer),
            &self.state.known_hand,
        );
        Some(EntryTributeChoiceView {
            entrant: visible.then_some(movement.before.reference),
            card: movement.before.card,
            counters: movement.tribute_amount()?,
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
