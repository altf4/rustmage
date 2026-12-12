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
                    )
                })
            }),
        _ => false,
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn bind_first_public_source_moves(&mut self, events: &[ZoneChange]) {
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
    pub(super) fn return_departed_source_transformed_attached(
        &mut self,
        item: &SpellView,
        to_player: bool,
    ) {
        let Some(movement) = item.source_move.as_deref() else {
            return;
        };
        if !item
            .source
            .is_some_and(|source| source.object == movement.before)
            || !matches!(movement.destination, Zone::Graveyard | Zone::Exile)
        {
            return;
        }
        let Some(target) = item.targets.first() else {
            return;
        };
        let moves: Vec<_> = movement
            .objects_after()
            .filter_map(|object| {
                let mut entry = self.source_return_entry(
                    object,
                    movement.destination,
                    true,
                    Some(item.controller),
                )?;
                match (to_player, target.target) {
                    (true, Target::Player(player))
                        if ability_world::player_aura_can_enchant(
                            self,
                            entry.before.card,
                            item.controller,
                            player,
                        ) =>
                    {
                        entry.player_attachment = Some(player)
                    }
                    (false, Target::Card(_)) if movement.destination == Zone::Graveyard => {
                        entry.specified_aura_attachment = Some(target.object?);
                    }
                    _ => return None,
                }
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
        let (reference, zone) = item
            .source_move
            .as_ref()
            .map_or((source.object, Zone::Battlefield), |movement| {
                (movement.after, movement.destination)
            });
        if matches!(zone, Zone::Battlefield | Zone::Graveyard | Zone::Exile)
            && self.object_ref(reference.card) == reference
            && self.state.objects[reference.card as usize].zone == zone
        {
            self.move_object(reference.card, Zone::Hand);
        }
    }
}
