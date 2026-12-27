//! Owned WUBRG recipient choices and actual simultaneous placement receipts.
use super::*;
use crate::cards::ChoiceColor;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ColorCounterSequence {
    pub player: Player,
    pub subtype: &'static str,
    pub next: usize,
    pub selected: legality_work::Rows<(ChoiceColor, ObjectRef)>,
    pub successful: legality_work::Rows<ObjectRef>,
    pub placed: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ColorCounterSequence {
    pub(super) fn owned_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.selected.len() * std::mem::size_of::<(ChoiceColor, ObjectRef)>()
            + self.successful.len() * std::mem::size_of::<ObjectRef>()
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn color_counter_candidate(
        &self,
        player: Player,
        color: ChoiceColor,
        subtype: &str,
        object: ObjectRef,
    ) -> bool {
        self.on_battlefield(object.card)
            && self.object_ref(object.card) == object
            && self.state.objects[object.card as usize].controller == player
            && ability_world::CharacteristicWorld::colors(self, object.card) & (1 << color.index())
                != 0
            && self.has_subtype(object.card, subtype)
    }
    pub(super) fn choose_color_counter_recipient(&mut self, object: ObjectRef) {
        let r = self.state.active_resolution_mut();
        let sequence = r.color_sequence.as_mut().or_rollback("color sequence");
        let color = ChoiceColor::ALL[sequence.next];
        sequence.selected.push((color, object));
        sequence.next += 1;
        r.choice = None;
    }
    pub(super) fn record_color_counter_recipients(
        &mut self,
        packet: u64,
        recipients: &[ObjectRef],
    ) {
        let r = self
            .state
            .resolving
            .as_mut()
            .or_rollback("owned color result");
        assert_eq!(r.item.id, packet, "color receipt belongs to another packet");
        let sequence = r
            .color_sequence
            .as_mut()
            .or_rollback("owned color sequence");
        for &object in recipients {
            if !sequence.successful.contains(&object) {
                sequence.successful.push(object);
            }
        }
    }
    pub(super) fn advance_color_counter_sequence(&mut self) -> bool {
        loop {
            let Some(sequence) = self
                .state
                .resolving
                .as_ref()
                .and_then(|r| r.color_sequence.as_ref())
            else {
                return false;
            };
            if sequence.placed {
                let sequence = self
                    .state
                    .resolving
                    .as_mut()
                    .or_rollback("active resolution")
                    .color_sequence
                    .take()
                    .or_rollback("color sequence");
                if sequence.successful.len() >= 5 {
                    self.try_win_game(sequence.player);
                }
                return self.state.outcome.is_some();
            }
            if let Some(&color) = ChoiceColor::ALL.get(sequence.next) {
                let player = sequence.player;
                let subtype = sequence.subtype;
                if (0..self.state.objects.len()).any(|id| {
                    self.color_counter_candidate(
                        player,
                        color,
                        subtype,
                        self.object_ref(id as CardId),
                    )
                }) {
                    self.start_color_counter_choice(color, subtype);
                    return true;
                }
                self.state
                    .active_resolution_mut()
                    .color_sequence
                    .as_mut()
                    .or_rollback("color sequence")
                    .next += 1;
                continue;
            }
            let r = self.state.active_resolution_mut();
            let sequence = r.color_sequence.as_mut().or_rollback("color sequence");
            sequence.placed = true;
            let mut changes: Vec<(ObjectRef, Counters)> = Vec::new();
            for &(_, object) in &sequence.selected {
                if let Some((_, counters)) =
                    changes.iter_mut().find(|(previous, _)| *previous == object)
                {
                    counters.add(CounterKind::PlusOne, 1);
                } else {
                    changes.push((object, Counters::of(CounterKind::PlusOne, 1)));
                }
            }
            let player = sequence.player;
            let packet = r.item.id;
            self.place_color_counter_batch(player, packet, changes);
            if self.advance_replacements(false) {
                return true;
            }
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct RememberedCounterDistribution {
    remaining: RemainingCounterChoices,
    chosen: legality_work::Rows<(ObjectRef, Counters)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum RemainingCounterChoices {
    RecipientsForKinds(legality_work::Rows<CounterKind>),
    KindsForRecipients {
        next: usize,
        kinds: &'static [CounterKind],
    },
}

impl RememberedCounterDistribution {
    pub(super) fn owned_bytes(&self) -> usize {
        std::mem::size_of_val(self.chosen.as_slice())
            + match &self.remaining {
                RemainingCounterChoices::RecipientsForKinds(kinds) => {
                    std::mem::size_of_val(kinds.as_slice())
                }
                RemainingCounterChoices::KindsForRecipients { .. } => 0,
            }
            + self
                .chosen
                .iter()
                .map(|(_, counters)| counters.owned_bytes())
                .sum::<usize>()
    }
}

impl Game {
    pub(super) fn start_remembered_counter_distribution(&mut self, player: Player) {
        if self
            .state
            .resolving
            .as_ref()
            .or_rollback("active resolution")
            .remembered_objects
            .is_none()
        {
            return;
        }

        let mut present = [false; CounterKind::ALL.len()];
        for (id, object) in self.state.objects.iter().enumerate() {
            let id = id as CardId;
            if object.zone == Zone::Battlefield
                && object.controller == player
                && self.is_creature(id)
            {
                let counters = self.counter_amounts(id);
                for (index, kind) in CounterKind::ALL.into_iter().enumerate() {
                    present[index] |= counters.get(kind) != 0;
                }
            }
        }
        let remaining = CounterKind::ALL
            .into_iter()
            .zip(present)
            .rev()
            .filter_map(|(kind, present)| present.then_some(kind))
            .collect();

        self.begin_counter_choices(RemainingCounterChoices::RecipientsForKinds(remaining));
    }

    pub(super) fn choose_entry_result_counter(&mut self, kind: CounterKind) {
        let Some(frame) = self
            .state
            .resolving
            .as_ref()
            .and_then(|r| r.search_result.as_ref())
        else {
            return;
        };
        let entrants = frame
            .entered
            .into_iter()
            .chain(
                frame
                    .blink_companions
                    .iter()
                    .filter_map(|(_, result)| result.map(|(r, _)| r)),
            )
            .filter(|r| self.on_battlefield(r.card) && self.object_ref(r.card) == *r)
            .collect::<Vec<_>>();
        if !entrants.is_empty() {
            self.state.active_resolution_mut().remembered_objects = Some(entrants.into());
            // Separate instructions mean separate events, including replacement choices.
            self.begin_counter_choices(RemainingCounterChoices::RecipientsForKinds(
                vec![kind].into(),
            ));
        }
    }

    pub(super) fn choose_counter_kinds_for_entrants(&mut self, kinds: &'static [CounterKind]) {
        if !kinds.is_empty() {
            self.begin_counter_choices(RemainingCounterChoices::KindsForRecipients {
                next: 0,
                kinds,
            });
        }
    }

    fn begin_counter_choices(&mut self, remaining: RemainingCounterChoices) {
        let facts = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .facts
            .get_or_insert_with(Default::default);
        facts.remembered_counter_distribution = Some(RememberedCounterDistribution {
            remaining,
            chosen: Default::default(),
        });
    }

    pub(super) fn record_remembered_counter_recipient(
        &mut self,
        kind: CounterKind,
        recipient: ObjectRef,
    ) {
        let distribution = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .facts
            .as_mut()
            .or_rollback("facts")
            .remembered_counter_distribution
            .as_mut()
            .or_rollback("remembered counter distribution");
        if matches!(
            distribution.remaining,
            RemainingCounterChoices::RecipientsForKinds(_)
        ) && let Some((_, counters)) = distribution
            .chosen
            .iter_mut()
            .find(|(object, _)| *object == recipient)
        {
            counters.add(kind, 1);
            return;
        }
        distribution.chosen.push((recipient, Counters::of(kind, 1)));
    }

    pub(super) fn advance_remembered_counter_distribution(&mut self) -> bool {
        loop {
            let Some(resolution) = self.state.resolving.as_mut() else {
                return false;
            };
            let Some(facts) = resolution.facts.as_mut() else {
                return false;
            };
            let Some(distribution) = facts.remembered_counter_distribution.as_mut() else {
                return false;
            };
            match &mut distribution.remaining {
                RemainingCounterChoices::RecipientsForKinds(kinds) => {
                    if let Some(kind) = kinds.pop() {
                        let item = resolution.item.clone();
                        if self.start_effect_choice(
                            &item,
                            EffectChoiceKind::RememberedEntrantCounter(kind),
                            PlayerSet::Controller,
                            evidence::cost(0).filter,
                            1,
                            None,
                        ) {
                            return true;
                        }
                        continue;
                    }
                }
                RemainingCounterChoices::KindsForRecipients { next, kinds } => {
                    if let Some(&object) = resolution
                        .remembered_objects
                        .as_deref()
                        .and_then(|entrants| entrants.get(*next))
                    {
                        *next += 1;
                        let player = resolution.item.controller;
                        let kinds = *kinds;
                        if self.on_battlefield(object.card)
                            && self.object_ref(object.card) == object
                        {
                            self.state.pending = Pending::EntrantCounterKind {
                                player,
                                object,
                                kinds,
                            };
                            return true;
                        }
                        continue;
                    }
                }
            }
            let choices = facts
                .remembered_counter_distribution
                .take()
                .or_rollback("remembered counter distribution")
                .chosen;
            if choices.is_empty() {
                return false;
            }
            self.effect_counters(choices.into(), replacements::ResumeMode::Program);
            return self.advance_replacements(false);
        }
    }
}
