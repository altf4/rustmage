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
        let choice = self.state.damage_choices.last()?;
        let recipient = choice.recipients.get(choice.next_recipient)?;
        if choice.as_unblocked_available {
            return None;
        }
        let maximum = choice.remaining - (choice.reserved - recipient.minimum);
        let minimum = if choice.next_recipient + 1 < choice.recipients.len() {
            recipient.minimum
        } else if choice.trample {
            let minimum_lethal = if choice.shared_blocker {
                self.shared_trample_plan(None).map(|plan| plan.minimum)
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
    /// One scan indexes the queued damage and one indexes future pairings.
    /// A future source's one power budget is shared across its reservations.
    fn shared_trample_plan(&self, chosen: Option<i128>) -> Option<TramplePlan> {
        let (current, future) = self.state.damage_choices.split_last()?;
        let mut assigned = linear::IdMap::<AssignedDamage>::default();
        for hit in legality_work::rows(&self.state.hits) {
            if let Target::Card(card) = hit.target {
                let record = assigned.entry(u128::from(card));
                record.amount = record.amount.saturating_add(hit.amount);
                record.deathtouch |= hit.source.keywords.contains(Keywords::DEATHTOUCH);
            }
        }
        let mut providers = linear::IdMap::<(usize, usize)>::default();
        let mut available = legality_work::table(0, future.len());
        legality_work::charge(future.len());
        for (index, choice) in future.iter().enumerate() {
            if choice.source.controller == current.source.controller {
                available[index] = choice.remaining - choice.reserved;
                legality_work::charge(choice.recipients.len());
                for (position, recipient) in choice
                    .recipients
                    .iter()
                    .enumerate()
                    .skip(choice.next_recipient)
                {
                    *providers.entry(u128::from(recipient.card)) = (index, position);
                }
            }
        }
        let mut plan = TramplePlan {
            minimum: 0,
            reservations: Vec::new(),
        };
        for (position, recipient) in legality_work::rows(&current.recipients).iter().enumerate() {
            let key = u128::from(recipient.card);
            let record = assigned.get(key).copied().unwrap_or_default();
            let mut shortfall = record.shortfall(recipient.lethal);
            let provider = providers.get(key).copied();
            if position == current.next_recipient {
                let after_future = provider.map_or(shortfall, |(choice, _)| {
                    let free = available[choice];
                    if free > 0
                        && future[choice]
                            .source
                            .keywords
                            .contains(Keywords::DEATHTOUCH)
                    {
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
                let amount = lethal_from(future[choice].source, shortfall);
                available[choice] = available[choice]
                    .checked_sub(amount)
                    .filter(|left| *left >= 0)?;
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
        let reservations = if spill && choice.shared_blocker {
            self.shared_trample_plan(Some(amount))
                .or_rollback("validated trample assignment")
                .reservations
        } else {
            Vec::new()
        };
        let source = choice.source;
        self.queue_hit(source, Target::Card(card), amount, true);
        let choice = self
            .state
            .damage_choices
            .last_mut()
            .or_rollback("damage choice");
        choice.remaining -= amount;
        choice.reserved -= recipient.minimum;
        choice.next_recipient += 1;
        choice.prior_blockers_lethal &= amount >= lethal_from(source, recipient.lethal);
        if final_recipient {
            let choice = self.state.damage_choices.pop().or_rollback("damage choice");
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
