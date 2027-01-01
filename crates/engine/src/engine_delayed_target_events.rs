//! Delayed clauses keep their original controller and source independently of
//! the watched creature's control, abilities, or exact source's later departure.
use super::*;
use crate::cards::DelayedTargetEvent;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DelayedTargetTriggerView {
    pub subject: ObjectRef,
    pub event: DelayedTargetEvent,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_turn: Option<u32>,
    pub packet: SpellView,
}
impl DelayedTargetTriggerView {
    pub(super) fn observation_copy(&self, game: &Game, viewer: Player) -> Self {
        Self {
            subject: self.subject,
            event: self.event,
            expires_turn: self.expires_turn,
            packet: self.packet.observation_copy(game, viewer),
        }
    }

    fn watches_departure(&self, subject: ObjectRef) -> bool {
        if self.event == DelayedTargetEvent::CreatureDamagedBySubjectDies {
            return false;
        }
        self.subject == subject
            || self.event == DelayedTargetEvent::FirstRememberedEntrantLeaves
                && self
                    .packet
                    .event_object
                    .as_ref()
                    .and_then(|event| event.semantic_objects.as_deref())
                    .is_some_and(|others| others.contains(&DamageSourceRef::Object(subject)))
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn delay_target_event(
        &mut self,
        item: &SpellView,
        event: DelayedTargetEvent,
        ability: u16,
    ) {
        Self::check_delayed_target_template(item, event, ability);
        let mut subjects = Vec::new();
        for &bound in &item.targets {
            if let Target::Card(id) = bound.target
                && self.same_target_object(bound)
                && self.on_battlefield(id)
            {
                let subject = self.object_ref(id);
                if !subjects.contains(&subject) {
                    subjects.push(subject);
                }
            }
        }
        let expires_turn = (!matches!(
            event,
            DelayedTargetEvent::LeavesBattlefieldOnce
                | DelayedTargetEvent::FirstRememberedEntrantLeaves
                | DelayedTargetEvent::CombatDamageUntilControllerNextTurn
        ))
        .then_some(self.state.turn);
        for subject in subjects {
            self.delay_subject_event(item, event, ability, subject, expires_turn);
        }
    }

    pub(super) fn delay_source_dies_this_turn(&mut self, item: &SpellView, ability: u16) {
        let Some(subject) = item.source.map(|source| source.object).filter(|source| {
            self.on_battlefield(source.card) && self.object_ref(source.card) == *source
        }) else {
            return;
        };
        let event = DelayedTargetEvent::DiesOnce;
        Self::check_delayed_target_template(item, event, ability);
        self.delay_subject_event(item, event, ability, subject, Some(self.state.turn));
    }

    fn delay_subject_event(
        &mut self,
        item: &SpellView,
        event: DelayedTargetEvent,
        ability: u16,
        subject: ObjectRef,
        expires_turn: Option<u32>,
    ) {
        let mut packet = self.delayed_target_packet(item, ability);
        packet.refer_objects([subject]);
        self.state
            .delayed_target_events
            .get_or_insert_default()
            .push(DelayedTargetTriggerView {
                subject,
                event,
                expires_turn,
                packet,
            });
    }

    pub(super) fn watch_entered_creatures_dying(
        &mut self,
        item: &SpellView,
        ability: u16,
        entrants: impl IntoIterator<Item = ObjectRef>,
    ) {
        let event = DelayedTargetEvent::DiesOnce;
        Self::check_delayed_target_template(item, event, ability);
        for subject in entrants {
            self.delay_subject_event(item, event, ability, subject, None);
        }
    }

    pub(super) fn delay_entrants_leaving(&mut self, item: &SpellView, ability: u16) {
        let Some(entrants) = self
            .state
            .resolving
            .as_ref()
            .or_rollback("active resolution")
            .remembered_objects
            .clone()
        else {
            return;
        };
        self.watch_first_entrant_departure(item, ability, &entrants, item.return_link.clone());
    }

    pub(super) fn watch_first_entrant_departure(
        &mut self,
        item: &SpellView,
        ability: u16,
        entrants: &[ObjectRef],
        returning: Option<Box<ReturnLinkView>>,
    ) {
        let event = DelayedTargetEvent::FirstRememberedEntrantLeaves;
        Self::check_delayed_target_template(item, event, ability);
        let Some(&subject) = entrants.first() else {
            return;
        };
        let mut packet = self.delayed_target_packet(item, ability);
        packet.return_link = returning;
        packet.set_reflexive_action_objects(item.reflexive_action_objects());
        packet.refer_objects(entrants.iter().copied());
        self.state
            .delayed_target_events
            .get_or_insert_default()
            .push(DelayedTargetTriggerView {
                subject,
                event,
                expires_turn: None,
                packet,
            });
    }

    pub(super) fn return_paid_exiled_permanents(&mut self, item: &SpellView) {
        let moves = item
            .reflexive_action_objects()
            .filter_map(|object| {
                let card = &self.state.objects[object.card as usize];
                if self.object_ref(object.card) != object
                    || card.zone != Zone::Exile
                    || !card.is_card()
                {
                    return None;
                }
                let mut movement = self.entry_move(object.card, Zone::Battlefield, true);
                movement.controller = card.owner;
                Some(movement)
            })
            .collect();
        self.stage_entries(moves, None);
    }

    fn check_delayed_target_template(item: &SpellView, event: DelayedTargetEvent, ability: u16) {
        let definition = item.trigger_definition();
        let trigger = &definition.triggers()[usize::from(ability)];
        let condition = match event {
            DelayedTargetEvent::ControlLostWhileAttached => {
                TriggerCondition::DelayedTargetControlLostWhileAttached
            }
            _ => TriggerCondition::DelayedTargetEvent,
        };
        assert_eq!(trigger.condition, condition);
        assert!(
            event == DelayedTargetEvent::DiesOnce || !trigger.targets.has_targets(),
            "only delayed death templates may choose targets"
        );
    }

    fn delayed_target_packet(&mut self, item: &SpellView, ability: u16) -> SpellView {
        let mut packet = item.clone();
        packet.id = self.next_stack_id();
        packet.kind = StackKind::TriggeredAbility { ability };
        packet.targets.clear();
        packet.clear_initiating_event_references();
        packet.target_type_slots = None;
        packet.mode = None;
        packet.cast = None;
        packet.related_stack = None;
        packet.is_copy = false;
        packet.additional_triggers = 0;
        packet
    }

    pub(super) fn watch_linked_exile_returns(
        &mut self,
        item: &SpellView,
        ability: u16,
        events: &[ZoneChange],
    ) {
        let event = DelayedTargetEvent::LinkedExileReturnUnderController;
        Self::check_delayed_target_template(item, event, ability);
        for subject in events
            .iter()
            .filter(|change| {
                change.moved
                    && change.was_card
                    && change.before.zone == Zone::Battlefield
                    && change.destination == Zone::Exile
            })
            .flat_map(ZoneChange::objects_after)
        {
            let packet = self.delayed_target_packet(item, ability);
            self.state
                .delayed_target_events
                .get_or_insert_default()
                .push(DelayedTargetTriggerView {
                    subject,
                    event,
                    expires_turn: None,
                    packet,
                });
        }
    }

    pub(super) fn discard_linked_exile_return_watches(&mut self, events: &[ZoneChange]) {
        let Some(rows) = &mut self.state.delayed_target_events else {
            return;
        };
        if !events
            .iter()
            .any(|event| event.moved && event.before.zone == Zone::Exile)
        {
            return;
        }
        rows.retain(|row| {
            row.event != DelayedTargetEvent::LinkedExileReturnUnderController
                || !events
                    .iter()
                    .any(|event| event.moved && event.before.reference == row.subject)
        });
        if rows.is_empty() {
            self.state.delayed_target_events = None;
        }
    }

    pub(super) fn take_linked_exile_return_triggers(
        &mut self,
        returning: &[ExileLink],
    ) -> Vec<DelayedTargetTriggerView> {
        let Some(rows) = &mut self.state.delayed_target_events else {
            return Vec::new();
        };
        let triggers = rows
            .extract_if(.., |row| {
                row.event == DelayedTargetEvent::LinkedExileReturnUnderController
                    && returning.iter().any(|link| {
                        link.exiled == row.subject
                            && link.return_zone == Zone::Battlefield
                            && row
                                .packet
                                .source
                                .is_some_and(|source| source.object == link.source)
                            && row.packet.source_ability_origin == link.ability_origin
                    })
            })
            .collect();
        if rows.is_empty() {
            self.state.delayed_target_events = None;
        }
        triggers
    }

    pub(super) fn queue_linked_exile_return_triggers(
        &mut self,
        triggers: Vec<DelayedTargetTriggerView>,
        events: &[ZoneChange],
    ) {
        let rules = self.entry_trigger_rules(&[]);
        let first = self.state.pending_triggers.len();
        for row in triggers {
            let Some(event) = events.iter().find(|event| {
                event.moved
                    && event.destination == Zone::Battlefield
                    && event.before.reference == row.subject
            }) else {
                continue;
            };
            let entrant = self.object_view(event.after.card);
            if entrant.controller != row.packet.controller || rules.suppresses_entrant(&entrant) {
                continue;
            }
            let mut packet = row.packet;
            packet.id = self.next_stack_id();
            packet.refer_objects([event.after]);
            self.state.pending_triggers.push(packet);
        }
        if first < self.state.pending_triggers.len() {
            let observers: Vec<_> = self
                .state
                .objects
                .iter()
                .enumerate()
                .filter_map(|(index, object)| {
                    let id = index as CardId;
                    (object.zone == Zone::Battlefield
                        && self.has_trigger(id, |ability| {
                            ability.condition.event()
                                == TriggerCondition::PermanentEntryCausedAbilityToTrigger
                        }))
                    .then(|| self.object_view(id))
                })
                .collect();
            self.observe_entry_triggers(first, &observers);
        }
    }

    pub(super) fn register_created_token_departure(
        &mut self,
        item: &SpellView,
        ability: u16,
        created: Vec<ObjectRef>,
    ) {
        let Some(source) = item.source else { return };
        if !self.on_battlefield(source.id) || self.object_ref(source.id) != source.object {
            return;
        }
        let event = DelayedTargetEvent::LeavesBattlefieldOnce;
        Self::check_delayed_target_template(item, event, ability);
        let mut packet = self.delayed_target_packet(item, ability);
        // Keep the exact created objects distinct from the later source move.
        packet.set_reflexive_action_objects(created);
        self.state
            .delayed_target_events
            .get_or_insert_default()
            .push(DelayedTargetTriggerView {
                subject: source.object,
                event,
                expires_turn: None,
                packet,
            });
    }

    pub(super) fn exile_delayed_created_tokens(&mut self, item: &SpellView) {
        let ids: Vec<_> = item
            .reflexive_action_objects()
            .filter(|object| {
                self.on_battlefield(object.card) && self.object_ref(object.card) == *object
            })
            .map(|object| object.card)
            .collect();
        if !ids.is_empty() {
            let events = self.move_objects_raw(&ids, Zone::Exile);
            self.finish_zone_events(&events, &[]);
        }
    }

    pub(super) fn expire_turn_delayed_target_events(&mut self) {
        if let Some(rows) = &mut self.state.delayed_target_events {
            let active = self.state.active;
            rows.retain(|row| {
                row.expires_turn.is_none()
                    && (row.event != DelayedTargetEvent::CombatDamageUntilControllerNextTurn
                        || row.packet.controller != active)
            });
            if rows.is_empty() {
                self.state.delayed_target_events = None;
            }
        }
    }

    pub(super) fn delayed_target_departure(&mut self, event: &ZoneChange) {
        if !event.moved || event.before.zone != Zone::Battlefield {
            return;
        }
        if !self
            .state
            .delayed_target_events
            .as_ref()
            .is_some_and(|rows| {
                rows.iter()
                    .any(|row| row.watches_departure(event.before.reference))
            })
        {
            return;
        }
        let Some(rows) = self.state.delayed_target_events.take() else {
            return;
        };
        let dies = event.destination == Zone::Graveyard;
        let mut retained = Vec::new();
        for row in *rows {
            if row.expires_turn.is_some_and(|turn| turn != self.state.turn) {
                continue;
            }
            if !row.watches_departure(event.before.reference) {
                retained.push(row);
                continue;
            }
            let matches = !event.death_triggers_suppressed()
                && match row.event {
                    DelayedTargetEvent::LeavesBattlefieldOnce
                    | DelayedTargetEvent::FirstRememberedEntrantLeaves => true,
                    DelayedTargetEvent::DiesOnce => dies,
                    DelayedTargetEvent::GraveyardUnderControllerOnce => {
                        event.destination == Zone::Graveyard
                            && event.before.controller == row.packet.controller
                    }
                    DelayedTargetEvent::CombatDamageToPlayer
                    | DelayedTargetEvent::CombatDamage
                    | DelayedTargetEvent::CombatDamageUntilControllerNextTurn
                    | DelayedTargetEvent::DealsDamage
                    | DelayedTargetEvent::ReceivesDamage
                    | DelayedTargetEvent::CreatureDamagedBySubjectDies
                    | DelayedTargetEvent::LinkedExileReturnUnderController
                    | DelayedTargetEvent::ControlLostWhileAttached => false,
                };
            if matches {
                let mut packet = row.packet;
                packet.id = self.next_stack_id();
                packet.refer_zone_event(event);
                if row.event == DelayedTargetEvent::DiesOnce {
                    if row.expires_turn.is_none() {
                        packet.event_player = Some(event.before.owner);
                    }
                    if packet
                        .source
                        .is_some_and(|source| source.object == event.before.reference)
                    {
                        packet.source_move = Some(Box::new(event.source_movement()));
                    }
                }
                let program = packet.trigger_definition().triggers()[match packet.kind {
                    StackKind::TriggeredAbility { ability } => usize::from(ability),
                    _ => unreachable!(),
                }]
                .program;
                let counter = program.iter().find_map(|instruction| match instruction {
                    Instruction::ScheduleDelayedDeathReturnWithCounter(counter) => {
                        Some((*counter, 1))
                    }
                    _ => None,
                });
                if dies
                    && (counter.is_some() || program.contains(&Instruction::ResolveDelayedReturn))
                {
                    packet.return_link = Some(Box::new(return_links::ReturnLinkView::from_event(
                        event,
                        event.before.owner,
                        counter,
                        false,
                        false,
                    )));
                }
                self.state.pending_triggers.push(packet);
                self.capture_battlefield_departure_facts(event, program);
            } else if row.event != DelayedTargetEvent::DiesOnce || row.expires_turn.is_some() {
                // CR603.7b/c: now-inert exact subjects are still referred to by
                // this turn-duration delayed ability; a new incarnation cannot
                // match it, and the turn advance ends its lifetime.
                retained.push(row);
            }
        }
        if !retained.is_empty() {
            self.state.delayed_target_events = Some(Box::new(retained.into()));
        }
    }
    pub(super) fn creatures_damaged_by_delayed_subjects_died(&mut self, events: &[ZoneChange]) {
        let Some(rows) = self.state.delayed_target_events.as_ref() else {
            return;
        };
        let Some(damage) = self.state.permanent_damage_history.as_ref() else {
            return;
        };
        let mut by_victim = linear::IdMap::<usize>::default();
        let mut victims = Vec::new();
        for event in events
            .iter()
            .filter(|event| event.is_creature_death() && !event.death_triggers_suppressed())
        {
            *by_victim.entry(linear::identity(Some(event.before.reference))) = victims.len();
            victims.push((event, Vec::new()));
        }
        if victims.is_empty() {
            return;
        }
        let mut dealers = linear::IdMap::<Vec<usize>>::default();
        for (index, row) in rows.iter().enumerate() {
            if row.event == DelayedTargetEvent::CreatureDamagedBySubjectDies
                && row.expires_turn == Some(self.state.turn)
            {
                dealers
                    .entry(linear::identity(Some(row.subject)))
                    .push(index);
            }
        }
        if dealers.values().is_empty() {
            return;
        }
        for record in damage.iter() {
            if let Some(watched) = dealers.get(linear::identity(Some(record.view.source)))
                && let Some(&victim) = by_victim.get(linear::identity(Some(record.view.recipient)))
            {
                victims[victim].1.extend(watched.iter().copied());
            }
        }
        let mut matches = Vec::new();
        for (event, mut watched) in victims {
            // Keep registration order for a casualty hit by several watched dealers.
            linear::order(&mut watched, |index| *index as u128);
            matches.extend(
                watched
                    .into_iter()
                    .map(|index| (event, rows[index].packet.clone())),
            );
        }
        for (event, mut packet) in matches {
            packet.id = self.next_stack_id();
            packet.refer_zone_event(event);
            packet.event_player = Some(event.before.controller);
            self.state.pending_triggers.push(packet);
        }
    }

    pub(super) fn delayed_target_control_losses(
        &mut self,
        losses: &[(ObjectRef, Player)],
        attached_before: &[(ObjectRef, Player)],
    ) {
        if attached_before.is_empty() {
            return;
        }
        let packets: Vec<_> = self
            .state
            .delayed_target_events
            .iter()
            .flat_map(|rows| rows.iter())
            .filter(|row| {
                let loss = (row.subject, row.packet.controller);
                row.event == DelayedTargetEvent::ControlLostWhileAttached
                    && row.expires_turn == Some(self.state.turn)
                    && losses.contains(&loss)
                    && attached_before.contains(&loss)
            })
            .map(|row| row.packet.clone())
            .collect();
        for mut packet in packets {
            packet.id = self.next_stack_id();
            self.state.pending_triggers.push(packet);
        }
    }
    pub(super) fn delayed_target_damage(&mut self, events: &[DamageEvent]) {
        let Some(rows) = self.state.delayed_target_events.as_ref() else {
            return;
        };
        let watch_combat = rows.iter().any(|row| {
            matches!(
                row.event,
                DelayedTargetEvent::CombatDamage
                    | DelayedTargetEvent::CombatDamageUntilControllerNextTurn
            )
        });
        let watch_any = rows
            .iter()
            .any(|row| row.event == DelayedTargetEvent::DealsDamage);
        let watch_player = rows
            .iter()
            .any(|row| row.event == DelayedTargetEvent::CombatDamageToPlayer);
        let watch_received = rows
            .iter()
            .any(|row| row.event == DelayedTargetEvent::ReceivesDamage);
        if !watch_combat && !watch_any && !watch_player && !watch_received {
            return;
        }
        let mut received = linear::IdMap::<u128>::default();
        let mut dealers = linear::IdSet::default();
        let mut player_hits = linear::IdMap::<[u128; 2]>::default();
        let mut amounts = linear::IdMap::<u128>::default();
        for event in legality_work::rows(events)
            .iter()
            .filter(|event| event.amount > 0)
        {
            let dealer = linear::identity(Some(event.source.reference));
            if watch_received && let Target::Card(id) = event.target {
                let amount = received.entry(linear::identity(Some(self.object_ref(id))));
                *amount = amount
                    .checked_add(event.amount as u128)
                    .capacity("damage received amount exhausted");
            }
            if watch_any {
                dealers.insert(dealer);
            }
            if !event.combat {
                continue;
            }
            if watch_player && let Target::Player(player) = event.target {
                let amount = &mut player_hits.entry(dealer)[player.index()];
                *amount = amount
                    .checked_add(event.amount as u128)
                    .capacity("combat damage amount exhausted");
            }
            if watch_combat {
                let amount = amounts.entry(dealer);
                *amount = amount
                    .checked_add(event.amount as u128)
                    .capacity("combat damage amount exhausted");
            }
        }
        let mut packets = Vec::new();
        for row in rows.iter().filter(|row| {
            row.expires_turn == Some(self.state.turn)
                || row.event == DelayedTargetEvent::CombatDamageUntilControllerNextTurn
        }) {
            let dealer = linear::identity(Some(row.subject));
            match row.event {
                DelayedTargetEvent::CombatDamageToPlayer => {
                    if let Some(hits) = player_hits.get(dealer) {
                        for player in [Player::P0, Player::P1] {
                            let amount = hits[player.index()];
                            if amount != 0 {
                                let mut packet = row.packet.clone();
                                packet.damage_event = Some(DamageTriggerView {
                                    dealer: Some(row.subject),
                                    player,
                                    amount,
                                    combat: true,
                                });
                                packet.event_player = Some(player);
                                packets.push(packet);
                            }
                        }
                    }
                }
                DelayedTargetEvent::CombatDamage
                | DelayedTargetEvent::CombatDamageUntilControllerNextTurn => {
                    if let Some(&amount) = amounts.get(dealer) {
                        let mut packet = row.packet.clone();
                        packet.creature_combat_event = Some(Box::new(CreatureCombatEventView {
                            dealer: row.subject,
                            amount,
                        }));
                        packets.push(packet);
                    }
                }
                DelayedTargetEvent::ReceivesDamage => {
                    if let Some(&amount) = received.get(dealer) {
                        // The spell still controls the trigger. Its exact subject becomes
                        // the damage source, with LKI refreshed on subsequent departure.
                        let recipient = row.subject;
                        let mut packet = row.packet.clone();
                        packet.damage_received =
                            Some(Box::new(DamageReceivedView { recipient, amount }));
                        packet.set_event_object(EventObjectView {
                            object: recipient,
                            facts: EventObjectFacts::DamageActor(
                                self.damage_source(recipient.card),
                            ),
                            semantic_objects: None,
                            conniver_creature: None,
                            subtype_lki: None,
                        });
                        packets.push(packet);
                    }
                }
                DelayedTargetEvent::DealsDamage if dealers.contains(dealer) => {
                    packets.push(row.packet.clone());
                }
                _ => (),
            }
        }
        for mut packet in packets {
            packet.id = self.next_stack_id();
            self.state.pending_triggers.push(packet);
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn owned_bytes(rows: &[DelayedTargetTriggerView]) -> usize {
    std::mem::size_of::<Vec<DelayedTargetTriggerView>>()
        + rows
            .iter()
            .map(|row| std::mem::size_of::<DelayedTargetTriggerView>() + row.packet.owned_bytes())
            .sum::<usize>()
}
