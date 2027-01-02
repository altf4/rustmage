//! Independent one-shot step triggers retain the creating controller and exact links.
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DelayedStep {
    pub steps: &'static [Step],
    pub active_player: Option<Player>,
    /// Dormant through this turn and opponents' turns. Arm and assign
    /// the expiration only at the start of the next actual matching turn.
    #[serde(skip_serializing_if = "is_false")]
    pub wait_for_next_turn: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_turn: Option<u32>,
    pub item: SpellView,
}

impl DelayedStep {
    pub(super) fn tracks_departing_equipment(&self) -> bool {
        self.item
            .event_object
            .as_ref()
            .is_some_and(|event| matches!(event.facts, EventObjectFacts::AttachedEquipment(_)))
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn reveal_opening_hand_card(&mut self, object: ObjectRef) {
        let source = self.object_view(object.card);
        let ability = source
            .card
            .opening_hand_upkeep_trigger()
            .or_rollback("opening hand reveal template");
        self.remember_public_hand(object);
        assert!(self.queue_trigger(&source, usize::from(ability)));
        let mut item = self
            .state
            .pending_triggers
            .pop()
            .or_rollback("opening hand upkeep packet");
        item.additional_triggers = 0;
        let relation = if source.card.opening_hand_first_global_upkeep() {
            CastRelation::Any
        } else {
            CastRelation::You
        };
        self.push_delayed_step(item, TriggerStep::Upkeep, relation, None);
    }

    pub(super) fn schedule_delayed_step(
        &mut self,
        item: &SpellView,
        step: TriggerStep,
        relation: CastRelation,
        ability: u16,
        objects: impl IntoIterator<Item = ObjectRef>,
        expires_turn: Option<u32>,
    ) {
        let packet = self.delayed_step_packet(item, ability, objects);
        self.push_delayed_step(packet, step, relation, expires_turn);
    }

    pub(super) fn schedule_next_end_step_with_entry_and_departed_source(
        &mut self,
        item: &SpellView,
        ability: u16,
    ) {
        let Some(entrant) = self.captured_entry_result() else {
            return;
        };
        let mut packet = self.delayed_step_packet(item, ability, [entrant]);
        // Keep the Aura's movement distinct from the creature's death. The
        // original return link has already been used by the creating ability.
        packet.return_link = None;
        packet.source_move = item.source_move.clone();
        self.push_delayed_step(packet, TriggerStep::End, CastRelation::Any, None);
    }

    pub(super) fn schedule_step_with_count(
        &mut self,
        item: &SpellView,
        step: TriggerStep,
        relation: CastRelation,
        ability: u16,
    ) {
        let count = self
            .state
            .active_resolution()
            .moved_count
            .or_rollback("remember a count before scheduling");
        let mut packet = self.delayed_step_packet(item, ability, []);
        packet.set_event_object(EventObjectView {
            object: item.source.or_rollback("delayed count source").object,
            facts: EventObjectFacts::DelayedCount(count),
            semantic_objects: None,
            conniver_creature: None,
            subtype_lki: None,
        });
        self.push_delayed_step(packet, step, relation, None);
    }

    pub(super) fn schedule_step_for_target_player(
        &mut self,
        item: &SpellView,
        step: TriggerStep,
        ability: u16,
    ) {
        if let Some(player) = self.program_players(PlayerSet::Targeted, item).next() {
            let mut packet = self.delayed_step_packet(item, ability, None);
            packet.event_player = Some(player);
            self.push_delayed_step(packet, step, CastRelation::Any, None);
        }
    }

    pub(super) fn schedule_delayed_event_equipment(
        &mut self,
        item: &SpellView,
        step: TriggerStep,
        ability: u16,
    ) {
        let Some(event) = item
            .event_object
            .as_ref()
            .filter(|event| matches!(event.facts, EventObjectFacts::AttachedEquipment(_)))
        else {
            return;
        };
        let mut packet = self.delayed_step_packet(item, ability, None);
        packet.event_object = Some(event.clone());
        self.push_delayed_step(packet, step, CastRelation::Any, Some(self.state.turn));
    }

    fn push_delayed_step(
        &mut self,
        packet: SpellView,
        step: TriggerStep,
        relation: CastRelation,
        expires_turn: Option<u32>,
    ) {
        let steps: &'static [Step] = match step {
            TriggerStep::Upkeep => &[Step::Upkeep],
            TriggerStep::Draw => &[Step::Draw],
            TriggerStep::Main1 => &[Step::Main1],
            TriggerStep::Main2 => &[Step::Main2],
            TriggerStep::MainPhases => &[Step::Main1, Step::Main2],
            TriggerStep::BeginCombat => &[Step::BeginCombat],
            TriggerStep::EndCombat => &[Step::EndCombat],
            TriggerStep::End => &[Step::End],
        };
        let active_player = match relation {
            CastRelation::You => Some(packet.controller),
            CastRelation::Opponent => Some(packet.controller.other()),
            CastRelation::Any => None,
        };
        self.state
            .linked_choices
            .get_or_insert_default()
            .delayed_steps
            .push(DelayedStep {
                steps,
                active_player,
                wait_for_next_turn: false,
                expires_turn,
                item: packet,
            });
    }

    pub(super) fn delayed_step_packet(
        &mut self,
        item: &SpellView,
        ability: u16,
        objects: impl IntoIterator<Item = ObjectRef>,
    ) -> SpellView {
        let mut packet = item.clone();
        packet.id = self.next_stack_id();
        packet.kind = StackKind::TriggeredAbility { ability };
        packet.targets.clear();
        packet.clear_initiating_event_references();
        packet.refer_objects(objects);
        packet.mode = None;
        packet.target_type_slots = None;
        packet.additional_triggers = 0;
        packet.cast = None;
        packet.is_copy = false;
        self.capture_delayed_transform_serial(&mut packet);
        packet
    }

    pub(super) fn queue_delayed_steps(&mut self, step: Step) {
        let Some(state) = self.state.linked_choices.as_mut() else {
            return;
        };
        if state.delayed_steps.is_empty() {
            return;
        }
        let rows = std::mem::take(&mut state.delayed_steps);
        let (ready, retained): (Vec<_>, Vec<_>) = rows.into_iter().partition(|row| {
            !row.wait_for_next_turn
                && row.steps.contains(&step)
                && row.active_player.is_none_or(|p| p == self.state.active)
        });
        state.delayed_steps = retained.into();
        for row in ready {
            let item = row.item;
            let conditional = matches!(item.kind, StackKind::TriggeredAbility { ability }
                if item.trigger_definition().triggers().get(usize::from(ability)).is_some_and(|trigger|
                    trigger.condition.event() == TriggerCondition::DelayedStepIfAnyExiledCards));
            if !conditional || self.count_delayed_exiled_cards(&item) != 0 {
                self.state.pending_triggers.push(item);
            }
        }
    }

    fn delayed_object_refs(item: &SpellView) -> impl Iterator<Item = ObjectRef> + '_ {
        item.event_object.iter().flat_map(|group| {
            let additional = group
                .semantic_objects
                .iter()
                .flat_map(|rows| rows.iter())
                .filter_map(|reference| match *reference {
                    DamageSourceRef::Object(object) => Some(object),
                    DamageSourceRef::StackObject { .. } => None,
                });
            std::iter::once(group.object).chain(additional)
        })
    }

    pub(super) fn tap_creatures_blocked_by_delayed_objects(&mut self, item: &SpellView) {
        // A remembered blocker need not still be a creature or even in play.
        // The recipients, including already-tapped attackers, are sampled now.
        let ids = self.creatures_blocked_by_this_turn(Self::delayed_object_refs(item));
        self.tap_objects_as(item.controller, &ids);
        self.prevent_next_controller_untaps(ids);
    }

    fn delayed_objects_in_zone<'a>(
        &'a self,
        item: &'a SpellView,
        zone: Zone,
    ) -> impl Iterator<Item = CardId> + 'a {
        Self::delayed_object_refs(item)
            .filter(move |&object| {
                self.state
                    .objects
                    .get(object.card as usize)
                    .is_some_and(|current| {
                        current.zone == zone && current.generation == object.generation
                    })
            })
            .map(|object| object.card)
    }

    pub(super) fn sacrifice_delayed_battlefield_objects_at_most_mana_value(
        &mut self,
        item: &SpellView,
        maximum: u64,
    ) {
        let sacrifices: Vec<_> = self
            .delayed_objects_in_zone(item, Zone::Battlefield)
            .filter(|&id| {
                self.state.objects[id as usize].controller == item.controller
                    && self.object_mana_value(id) <= maximum
            })
            .map(|id| (item.controller, id))
            .collect();
        self.sacrifice_batch(&sacrifices);
    }

    pub(super) fn count_delayed_exiled_cards(&self, item: &SpellView) -> usize {
        self.delayed_objects_in_zone(item, Zone::Exile)
            .filter(|&id| self.state.objects[id as usize].is_card())
            .count()
    }

    pub(super) fn destroy_delayed_battlefield_objects(&mut self, item: &SpellView) {
        let objects: Vec<_> = self
            .delayed_objects_in_zone(item, Zone::Battlefield)
            .map(|id| self.object_ref(id))
            .collect();
        self.destroy_objects_outcome(objects);
    }
    pub(super) fn exile_delayed_battlefield_objects(&mut self, item: &SpellView) {
        let ids = self
            .delayed_objects_in_zone(item, Zone::Battlefield)
            .collect::<Vec<_>>();
        let events = self.move_objects_raw(&ids, Zone::Exile);
        self.finish_zone_events(&events, &[]);
    }

    pub(super) fn remove_delayed_object_counters(
        &mut self,
        item: &SpellView,
        kind: CounterKind,
        amount: u64,
    ) {
        let ids = self
            .delayed_objects_in_zone(item, Zone::Battlefield)
            .collect::<Vec<_>>();
        for id in ids {
            let removed = self.counter_count(id, kind).min(amount);
            self.pay_counters(id, &Counters::of(kind, removed));
        }
    }

    pub(super) fn put_delayed_object_counters(
        &mut self,
        item: &SpellView,
        kind: CounterKind,
        amount: u64,
    ) {
        let placements = self
            .delayed_objects_in_zone(item, Zone::Battlefield)
            .map(|id| (self.object_ref(id), Counters::of(kind, amount)))
            .collect();
        self.effect_counters(placements, replacements::ResumeMode::Program);
    }

    pub(super) fn move_delayed_objects(&mut self, item: &SpellView, from: Zone, to: Zone) {
        let ids = self.delayed_objects_in_zone(item, from).collect::<Vec<_>>();
        let events = self.move_objects_raw(&ids, to);
        self.finish_zone_events(&events, &[]);
    }

    pub(super) fn return_delayed_graveyard_objects(
        &mut self,
        item: &SpellView,
        controller: Option<Player>,
        tapped: bool,
    ) {
        let moves: Vec<_> = self
            .delayed_objects_in_zone(item, Zone::Graveyard)
            .filter_map(|id| {
                let mut entry = self.source_return_entry(
                    self.object_ref(id),
                    Zone::Graveyard,
                    false,
                    controller,
                )?;
                entry.tapped |= tapped;
                Some(entry)
            })
            .collect();
        if !moves.is_empty() {
            self.stage_entries(moves, None);
        }
    }

    pub(super) fn return_delayed_objects(
        &mut self,
        item: &SpellView,
        transformed: bool,
        controller: Option<Player>,
    ) {
        let moves: Vec<_> = [Zone::Graveyard, Zone::Exile]
            .into_iter()
            .flat_map(|zone| {
                self.delayed_objects_in_zone(item, zone)
                    .map(move |id| (zone, id))
            })
            .filter_map(|(zone, id)| {
                let object = self.object_ref(id);
                if zone == Zone::Exile && self.exiled_face_down(object) {
                    return None;
                }
                self.source_return_entry(object, zone, transformed, controller)
            })
            .collect();
        if !moves.is_empty() {
            self.stage_entries(moves, None);
        }
    }
    pub(super) fn exile_source_until_next_turn_attackers(
        &mut self,
        item: &SpellView,
        ability: u16,
    ) {
        let Some(source) = item.source else { return };
        let Some(event) = self.exile_moving_source(source.object, Zone::Battlefield) else {
            return;
        };
        let packet = self.delayed_step_packet(item, ability, event.objects_after());
        self.state
            .linked_choices
            .get_or_insert_default()
            .delayed_steps
            .push(DelayedStep {
                steps: &[Step::Attackers],
                active_player: Some(item.controller),
                wait_for_next_turn: true,
                expires_turn: None,
                item: packet,
            });
    }

    pub(super) fn return_delayed_exiles_attacking(&mut self, item: &SpellView) {
        let moves: Vec<_> = self
            .delayed_objects_in_zone(item, Zone::Exile)
            .filter_map(|id| {
                let mut entry = self.source_return_entry(
                    self.object_ref(id),
                    Zone::Exile,
                    false,
                    Some(item.controller),
                )?;
                entry.tapped = true;
                entry.choose_attacking_defender = true;
                Some(entry)
            })
            .collect();
        if !moves.is_empty() {
            self.stage_entries(moves, None);
        }
    }

    pub(super) fn return_delayed_exiled_permanents_to_owners(
        &mut self,
        item: &SpellView,
        rules: &'static [crate::cards::TypeEntryCounter],
        remember: bool,
    ) {
        let moves = self
            .delayed_objects_in_zone(item, Zone::Exile)
            .filter_map(|id| {
                let object = &self.state.objects[id as usize];
                let permanent = object.card.kind_mask()
                    & (1 | 2 | 16 | 32 | 64 | crate::cards::BATTLE_KIND)
                    != 0;
                if !object.is_card() || !permanent {
                    return None;
                }
                let mut movement = self.entry_move(id, Zone::Battlefield, false);
                movement.controller = object.owner;
                if !rules.is_empty() {
                    movement.type_entry_counters = Some(Box::new((rules, 0)));
                }
                Some(movement)
            })
            .collect::<Vec<_>>();
        if remember {
            // Record only successful returns after the entire entry batch, including
            // any replacements or choices that suspended the delayed trigger.
            self.state.active_resolution_mut().remembered_objects = None;
            if !moves.is_empty() {
                self.stage_entries_remembering_permanents(moves, None);
            }
        } else if !moves.is_empty() {
            self.stage_entries(moves, None);
        }
    }

    pub(super) fn take_delayed_battlefield_objects_until_end_turn(&mut self, item: &SpellView) {
        let ids = self
            .delayed_objects_in_zone(item, Zone::Battlefield)
            .collect::<Vec<_>>();
        self.take_and_ready_until_end_turn(item, &ids);
    }

    pub(super) fn capture_delayed_return_target(&mut self, item: &SpellView) {
        let Some(id) = item.targets.iter().find_map(|bound| match bound.target {
            Target::Card(id) if self.same_target_object(*bound) && self.on_battlefield(id) => {
                Some(id)
            }
            _ => None,
        }) else {
            return;
        };
        let events = self.move_objects_raw(&[id], Zone::Exile);
        let returning = events.iter().find_map(|event| {
            (event.moved
                && event.was_card
                && matches!(
                    event.destination,
                    Zone::Exile | Zone::Graveyard | Zone::Command
                ))
            .then(|| {
                Box::new(ReturnLinkView::from_event(
                    event,
                    event.before.owner,
                    None,
                    false,
                    false,
                ))
            })
        });
        self.state.active_resolution_mut().item.return_link = returning;
        self.finish_zone_events(&events, &[]);
    }
}
