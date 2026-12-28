//! Batch death observers retain pre-event source facts; return conditions commit
//! their program branch before linked zone events can suspend the resolution.
use super::*;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ZoneChange {
    pub(super) fn is_creature_death(&self) -> bool {
        self.moved
            && self.before.zone == Zone::Battlefield
            && self.destination == Zone::Graveyard
            && self.before.is_creature()
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn conditional_self_death_triggers(&mut self, event: &ZoneChange) {
        if !event.moved
            || event.before.zone != Zone::Battlefield
            || event.destination != Zone::Graveyard
        {
            return;
        }
        // CR 603.10a: the departure's frozen layer-six result contains the
        // instances that existed before any member of the batch moved.
        let source = &event.before;
        let Some(abilities) = &source.abilities else {
            return;
        };
        for instance in &abilities.grants {
            if !instance.conditional_self_death {
                continue;
            }
            let index = usize::from(
                instance
                    .ability
                    .or_rollback("conditional deaths have a template"),
            );
            let trigger = instance.granting_card.triggers()[index];
            debug_assert!(trigger.condition.is_granted());
            let return_filter = match trigger.condition.event() {
                TriggerCondition::SelfDies => None,
                TriggerCondition::ReturnDeath(filter)
                    if self.return_death_matches(filter, source, event) =>
                {
                    Some(filter)
                }
                _ => continue,
            };
            let grant = Box::new(AttachmentTriggerView {
                grantor: instance.grantor,
                granting_card: instance.granting_card,
                recipient: source.reference,
                defender: None,
                static_origin: None,
                granted: true,
                origin: source.copied_grant_origin(),
            });
            if self.queue_zone_trigger_from(source, index, event, Some(grant)) {
                if let Some(filter) = return_filter {
                    self.capture_return_death(event, filter);
                } else {
                    self.capture_token_entry_departure_facts(event, trigger.program);
                }
            }
        }
    }

    pub(super) fn death_batch_triggers(&mut self, events: &[ZoneChange], sources: &[ObjectView]) {
        for source in sources {
            for (index, ability) in source.trigger_templates() {
                let condition = ability.condition.event();
                if !matches!(
                    condition,
                    TriggerCondition::CreatureDiesBatch { .. }
                        | TriggerCondition::PermanentDiesBatch { .. }
                ) {
                    continue;
                }
                let matching: Vec<_> = events
                    .iter()
                    .filter(|event| {
                        event.moved
                            && event.before.zone == Zone::Battlefield
                            && event.destination == Zone::Graveyard
                            && !event.death_triggers_suppressed()
                            && match condition {
                                TriggerCondition::CreatureDiesBatch { filter } => {
                                    event.before.is_creature()
                                        && filter.matches_characteristics(
                                            event.before.card,
                                            event.before.is_token(),
                                            event.before.kinds,
                                            event.before.granted_subtypes,
                                            event.before.controller == source.controller,
                                            event.before.reference == source.reference,
                                            event.before.attacking,
                                        )
                                        && event.before.keywords.contains(filter.keyword)
                                }
                                TriggerCondition::PermanentDiesBatch {
                                    kinds,
                                    relation,
                                    other,
                                } => {
                                    let controlled = event.before.controller == source.controller;
                                    let related = match relation {
                                        CastRelation::You => controlled,
                                        CastRelation::Opponent => !controlled,
                                        CastRelation::Any => true,
                                    };
                                    related
                                        && (!other || event.before.reference != source.reference)
                                        && (kinds == 0 || event.before.kinds & kinds != 0)
                                }
                                _ => unreachable!("batch departure condition"),
                            }
                    })
                    .collect();
                if let Some(event) = matching.first() {
                    // This queues one annotated original. Its frozen multiplicity
                    // witness expands only after all event annotations are complete.
                    if self.queue_zone_trigger_from(source, index, event, None) {
                        if source.additional_creature_death_triggers != 0
                            && !event.is_creature_death()
                            && matching.iter().any(|event| event.is_creature_death())
                        {
                            self.add_event_trigger_multiplicity(
                                source.additional_creature_death_triggers,
                            );
                        }
                        let packet = self.state.pending_trigger_mut();
                        if ability.program.iter().any(|instruction| {
                            matches!(
                                instruction,
                                Instruction::CreateSizedTokenFromDeathBatchPower { .. }
                            )
                        }) {
                            let power = matching
                                .iter()
                                .filter(|event| event.before.is_creature())
                                .try_fold(0i128, |sum, event| sum.checked_add(event.before.power))
                                .capacity("death batch power exhausted");
                            packet
                                .event_object
                                .as_mut()
                                .or_rollback("batch death receipt")
                                .facts = EventObjectFacts::DeathBatchPower(power);
                        }
                        for event in matching {
                            packet.refer_zone_event(event);
                        }
                    }
                }
            }
        }
    }
    pub(super) fn return_targets_to_hand_or_skip(&mut self, item: &SpellView, skip: usize) {
        let mut ids = Vec::new();
        for bound in &item.targets {
            if self.same_target_object(*bound)
                && let Target::Card(id) = bound.target
                && self.on_battlefield(id)
                && !ids.contains(&id)
            {
                ids.push(id);
            }
        }
        let events = self.move_objects_raw(&ids, Zone::Hand);
        if !events.iter().any(|event| {
            event.moved && event.before.zone == Zone::Battlefield && event.destination == Zone::Hand
        }) {
            self.state.active_resolution_mut().pc += skip;
        }
        // Exact success is already committed, including returned tokens. A linked
        // return can now pause for entry choices without repeating this movement.
        self.finish_zone_events(&events, &[]);
    }
}
