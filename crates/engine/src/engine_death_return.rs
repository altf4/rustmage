//! Death triggers and conditional returns that can suspend resolution on a linked move.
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
                    self.capture_battlefield_departure_facts(event, trigger.program);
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
