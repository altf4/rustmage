//! Combat assignment bounds for trample and creatures that share a blocker.
use super::*;

#[derive(Clone, Copy, Default)]
struct AssignedDamage {
    amount: i128,
    deathtouch: bool,
}

impl AssignedDamage {
    fn shortfall(self, lethal: i128) -> i128 {
        if self.deathtouch {
            0
        } else {
            lethal.saturating_sub(self.amount).max(0)
        }
    }
}

fn lethal_from(source: DamageSource, amount: i128) -> i128 {
    if source.keywords.contains(Keywords::DEATHTOUCH) {
        amount.min(1)
    } else {
        amount
    }
}

struct DamageReservation {
    choice: usize,
    recipient: usize,
    amount: i128,
}

struct TramplePlan {
    minimum: i128,
    reservations: Vec<DamageReservation>,
}

/// A read-only index over the choices that exist when a continuation
/// starts, plus the positive hits assigned since the index was built.
/// Only the last choice can advance, so an indexed position at or beyond
/// the current choice can no longer contribute to its assignments.
pub(super) struct CombatDamageIndex {
    assigned: linear::IdMap<AssignedDamage>,
    first_provider: linear::IdMap<(usize, usize)>,
    indexed_hits: usize,
}

impl CombatDamageIndex {
    fn new(game: &Game) -> Self {
        let mut index = Self {
            assigned: linear::IdMap::default(),
            first_provider: linear::IdMap::default(),
            indexed_hits: 0,
        };
        for (choice_index, choice) in game.state.damage_choices.iter().enumerate().rev() {
            if choice.source.controller != game.state.active {
                continue;
            }
            for (position, recipient) in choice
                .recipients
                .iter()
                .enumerate()
                .skip(choice.next_recipient)
            {
                // Two attackers may assign to the same creature, so the
                // earliest still-pending choice is its only future provider.
                *index.first_provider.entry(u128::from(recipient.card)) = (choice_index, position);
            }
        }
        index
    }

    fn capture_assigned_damage(&mut self, game: &Game) {
        for hit in &game.state.hits[self.indexed_hits..] {
            if let Target::Card(card) = hit.target {
                let record = self.assigned.entry(u128::from(card));
                record.amount = record.amount.saturating_add(hit.amount);
                record.deathtouch |= hit.source.keywords.contains(Keywords::DEATHTOUCH);
            }
        }
        self.indexed_hits = game.state.hits.len();
    }
}

impl Game {
    pub(super) fn combat_damage_recipients(
        &self,
        cards: &[CardId],
        lethal: &mut linear::IdMap<i128>,
    ) -> legality_work::Rows<DamageRecipient> {
        cards
            .iter()
            .copied()
            .map(|card| {
                let key = u128::from(card);
                let threshold = lethal.get(key).copied().unwrap_or_else(|| {
                    let threshold = self.lethal_damage_to_creature(card, false);
                    *lethal.entry(key) = threshold;
                    threshold
                });
                DamageRecipient {
                    card,
                    lethal: threshold,
                    minimum: 0,
                }
            })
            .collect()
    }

    pub(super) fn combat_damage_lethal_hint(&self, choice: &DamageChoice) -> i128 {
        let recipient = choice.recipients[choice.next_recipient];
        lethal_from(choice.source, recipient.lethal)
    }

    pub(super) fn combat_damage_range(&self) -> Option<DamageAssignmentRange> {
        self.combat_damage_range_with_index(&mut None)
    }

    pub(super) fn combat_damage_range_with_index(
        &self,
        index: &mut Option<CombatDamageIndex>,
    ) -> Option<DamageAssignmentRange> {
        let choice = self.state.damage_choices.last()?;
        let recipient = choice.recipients.get(choice.next_recipient)?;
        if choice.as_unblocked_available {
            return None;
        }
        let maximum = choice.remaining - (choice.reserved - recipient.minimum);
        let minimum = if choice.next_recipient + 1 < choice.recipients.len() {
            recipient.minimum
        } else if choice.trample {
            let minimum_lethal = if choice.tracks_other_damage {
                let index = index.get_or_insert_with(|| CombatDamageIndex::new(self));
                index.capture_assigned_damage(self);
                self.simultaneous_trample_plan(index, None)
                    .map(|plan| plan.minimum)
            } else {
                choice
                    .prior_blockers_lethal
                    .then(|| self.combat_damage_lethal_hint(choice))
            };
            minimum_lethal
                .unwrap_or(maximum)
                .clamp(recipient.minimum, maximum)
        } else {
            maximum
        };
        Some(DamageAssignmentRange {
            source: choice.source.reference,
            target: Target::Card(recipient.card),
            minimum,
            maximum,
        })
    }

    /// Once a source tramples over a shared blocker, its other attacker must
    /// assign enough to finish the lethal assignment. With two slots per
    /// blocker there is at most one such future source for each recipient.
    ///
    /// The index is shared for a continuation. A plan reads only its own
    /// recipients and existing future reservations, which keeps a series of
    /// forced choices proportional to the number of pairs it consumes.
    fn simultaneous_trample_plan(
        &self,
        index: &CombatDamageIndex,
        chosen: Option<i128>,
    ) -> Option<TramplePlan> {
        let current_index = self.state.damage_choices.len().checked_sub(1)?;
        let current = self.state.damage_choices.get(current_index)?;
        let mut reserved = linear::IdMap::<i128>::default();
        let mut plan = TramplePlan {
            minimum: 0,
            reservations: Vec::new(),
        };
        for (position, recipient) in current.recipients.iter().enumerate() {
            let key = u128::from(recipient.card);
            let record = index.assigned.get(key).copied().unwrap_or_default();
            let mut shortfall = record.shortfall(recipient.lethal);
            let provider = index
                .first_provider
                .get(key)
                .copied()
                .filter(|&(choice, _)| choice < current_index);
            if position == current.next_recipient {
                let after_future = provider.map_or(shortfall, |(choice, _)| {
                    let future = &self.state.damage_choices[choice];
                    let held = reserved.get(choice as u128).copied().unwrap_or_default();
                    let free = future.remaining - future.reserved - held;
                    if free >= lethal_from(future.source, shortfall) {
                        0
                    } else {
                        shortfall.saturating_sub(free).max(0)
                    }
                });
                plan.minimum = lethal_from(current.source, after_future).max(recipient.minimum);
                let amount = chosen.unwrap_or(plan.minimum);
                shortfall = if amount > 0 && current.source.keywords.contains(Keywords::DEATHTOUCH)
                {
                    0
                } else {
                    shortfall.saturating_sub(amount).max(0)
                };
            }
            if shortfall != 0 {
                let (choice, position) = provider?;
                let future = &self.state.damage_choices[choice];
                let amount = lethal_from(future.source, shortfall);
                let held = reserved.entry(choice as u128);
                if amount > future.remaining - future.reserved - *held {
                    return None;
                }
                *held += amount;
                plan.reservations.push(DamageReservation {
                    choice,
                    recipient: position,
                    amount,
                });
            }
        }
        Some(plan)
    }

    pub(super) fn commit_combat_damage_assignment(&mut self, card: CardId, amount: i128) {
        let choice = self
            .state
            .damage_choices
            .last()
            .or_rollback("damage choice");
        let recipient = choice.recipients[choice.next_recipient];
        let final_recipient = choice.next_recipient + 1 == choice.recipients.len();
        let spill = final_recipient && amount < choice.remaining;
        let reservations = if spill && choice.tracks_other_damage {
            let mut index = CombatDamageIndex::new(self);
            index.capture_assigned_damage(self);
            self.simultaneous_trample_plan(&index, Some(amount))
                .or_rollback("validated trample assignment")
                .reservations
        } else {
            Vec::new()
        };
        let source = choice.source;
        self.queue_hit(source, Target::Card(card), amount, true);
        let current = self.state.damage_choices.len() - 1;
        let choice = &mut self.state.damage_choices[current];
        choice.remaining -= amount;
        choice.reserved -= recipient.minimum;
        choice.next_recipient += 1;
        choice.prior_blockers_lethal &= amount >= lethal_from(source, recipient.lethal);
        if final_recipient {
            let choice = self
                .state
                .damage_choices
                .pop_last()
                .or_rollback("damage choice");
            if let Some(target) = self.combat_defender_target(choice.defender) {
                self.queue_hit(source, target, choice.remaining, true);
            }
            for reservation in reservations {
                let future = &mut self.state.damage_choices[reservation.choice];
                future.reserved += reservation.amount;
                future.recipients[reservation.recipient].minimum += reservation.amount;
            }
        }
    }
}
