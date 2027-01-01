//! Opt-in tracking for an Aura's own return after its enchanted creature dies.
//! Reuse the existing source-movement packet; no generation arithmetic or new
//! return registry, and no accidental rebinding of unrelated death observers.
use super::*;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn follows_first_public_source_move(item: &SpellView) -> bool {
    match item.kind {
        StackKind::TriggeredAbility { ability } => item
            .trigger_definition()
            .triggers()
            .get(usize::from(ability))
            .is_some_and(|ability| {
                ability.program.iter().any(|instruction| {
                    matches!(
                        instruction,
                        Instruction::ReturnSourceFromFirstPublicZoneToHand
                            | Instruction::ReturnDepartedSourceTransformedAttachedToTargetPlayer
                            | Instruction::ReturnDepartedSourceTransformedUnderControl
                            | Instruction::ScheduleNextEndStepWithEntryAndDepartedSource { .. }
                    )
                })
            }),
        _ => false,
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn bind_first_public_source_moves(&mut self, events: &[ZoneChange]) {
        // Do not detach a shared stack for a batch with no possible binding.
        if !events.iter().any(|event| {
            event.moved
                && event.before.zone == Zone::Battlefield
                && matches!(event.destination, Zone::Graveyard | Zone::Exile)
        }) {
            return;
        }
        fn bind(item: &mut SpellView, events: &[ZoneChange]) {
            if item.source_move.is_some() || !follows_first_public_source_move(item) {
                return;
            }
            if let Some(event) = events.iter().find(|event| {
                event.moved
                    && item
                        .source
                        .is_some_and(|source| event.before.reference == source.object)
                    && event.before.zone == Zone::Battlefield
                    && matches!(event.destination, Zone::Graveyard | Zone::Exile)
            }) {
                item.source_move = Some(Box::new(event.source_movement()));
            }
        }
        for item in self
            .state
            .pending_triggers
            .iter_mut()
            .chain(&mut self.state.stack)
            .chain(&mut self.state.ordering_triggers)
        {
            bind(item, events);
        }
        if let Some(resolution) = &mut self.state.resolving {
            bind(&mut resolution.item, events);
        }
    }
    pub(super) fn return_delayed_source_attached_to_entry(&mut self, item: &SpellView) {
        let Some(entrant) = item.event_object.as_ref().map(|event| event.object) else {
            return;
        };
        if !self.on_battlefield(entrant.card) || self.object_ref(entrant.card) != entrant {
            return;
        }
        let moves: Vec<_> = self
            .departed_source_entries(item, Zone::Graveyard, false, Some(item.controller))
            .map(|mut entry| {
                // This is a specified, nontargeting attachment. Entry processing
                // checks enchant restrictions and protection after replacements.
                entry.specified_attachment =
                    Some(entries::EntryAttachmentTarget::Permanent(entrant));
                entry
            })
            .collect();
        if !moves.is_empty() {
            self.stage_entries(moves, None);
        }
    }
    pub(super) fn return_departed_source_transformed_attached(
        &mut self,
        item: &SpellView,
        to_player: bool,
    ) {
        let Some(movement) = item.source_move.as_deref() else {
            return;
        };
        if !matches!(movement.destination, Zone::Graveyard | Zone::Exile) {
            return;
        }
        let Some(target) = item.targets.first() else {
            return;
        };
        let moves: Vec<_> = self
            .departed_source_entries(item, movement.destination, true, Some(item.controller))
            .filter_map(|mut entry| {
                entry.specified_attachment = Some(match (to_player, target.target) {
                    (true, Target::Player(player)) => {
                        entries::EntryAttachmentTarget::Player(player)
                    }
                    (false, Target::Card(_)) if movement.destination == Zone::Graveyard => {
                        entries::EntryAttachmentTarget::Permanent(target.object?)
                    }
                    _ => return None,
                });
                Some(entry)
            })
            .collect();
        if !moves.is_empty() {
            self.stage_entries(moves, None);
        }
    }
    pub(super) fn return_source_from_first_public_zone_to_hand(&mut self, item: &SpellView) {
        let Some(source) = item.source else {
            return;
        };
        let Some(movement) = item.source_move.as_deref() else {
            if self.on_battlefield(source.id) && self.object_ref(source.id) == source.object {
                self.move_object(source.id, Zone::Hand);
            }
            return;
        };
        if movement.before != source.object
            || movement.origin != Zone::Battlefield
            || !matches!(movement.destination, Zone::Graveyard | Zone::Exile)
        {
            return;
        }
        let ids: Vec<_> = movement
            .objects_after()
            .filter_map(|object| {
                let card = &self.state.objects[object.card as usize];
                (card.generation == object.generation
                    && card.zone == movement.destination
                    && card.is_card())
                .then_some(object.card)
            })
            .collect();
        if !ids.is_empty() {
            let events = self.move_objects_raw(&ids, Zone::Hand);
            self.finish_zone_events(&events, &[]);
        }
    }
}
