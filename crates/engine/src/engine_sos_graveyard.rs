//! Graveyard arrivals use committed objects. Departures observe the pre-event battlefield.
use super::*;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// A completed card-exile event needs no identity from a hidden source zone.
    pub(super) fn queue_card_exile_triggers(&mut self) {
        for (source, grant) in self.indexed_trigger_sources(&self.state.death_sources) {
            if source.zone == Zone::Battlefield {
                for (index, ability) in source.trigger_templates_from(grant.as_ref()) {
                    if ability.condition.event() == TriggerCondition::CardsPutIntoExile {
                        self.queue_trigger_from(&source, index, grant.map(Box::new));
                    }
                }
            }
        }
    }
    /// One triggered packet for the entire simultaneous exile event.
    pub(super) fn creatures_exiled_batch_triggers(&mut self, events: &[ZoneChange]) {
        self.cards_exiled_from_public_zones_triggers(events);
        // "Put into exile from anywhere" observes the battlefield after the event
        // (CR 603.6c). The trigger needs no identity from a face-down pile.
        if !self.state.death_sources.is_empty()
            && events
                .iter()
                .any(|event| event.moved && event.was_card && event.destination == Zone::Exile)
        {
            self.queue_card_exile_triggers();
        }
        if !events
            .iter()
            .any(|event| event.moved && event.destination == Zone::Exile)
        {
            return;
        }
        let Some(observers) = events
            .iter()
            .find_map(|event| event.graveyard_observers.as_ref())
        else {
            return;
        };
        // CR603.10a: both battlefield and graveyard departures look back.
        // A source entering or regaining its ability during this event cannot
        // observe it; a departing or newly blanked source can.
        for source in observers.iter().filter(|source| {
            source.printed_abilities_available()
                && source.trigger_templates().any(|(_, ability)| {
                    ability.condition.event()
                        == TriggerCondition::ControlledCreaturesOrGraveyardCardsExiled
                })
        }) {
            let qualifying: Vec<_> = events
                .iter()
                .filter(|event| {
                    event.moved
                        && event.destination == Zone::Exile
                        && ((event.before.zone == Zone::Battlefield
                            && event.before.controller == source.controller
                            && event.before.is_creature())
                            || (event.before.zone == Zone::Graveyard
                                && event.before.owner == source.controller
                                && event.was_card
                                && event.before.is_creature()))
                })
                .collect();
            if qualifying.is_empty() {
                continue;
            }
            let cards: Vec<_> = qualifying
                .iter()
                .filter(|event| event.was_card)
                .flat_map(|event| event.objects_after())
                .filter(|&object| {
                    self.object_ref(object.card) == object
                        && self.state.objects[object.card as usize].zone == Zone::Exile
                        && self.state.objects[object.card as usize].is_card()
                        && !self.exiled_face_down(object)
                        && self.current_kinds(object.card) & 1 != 0
                })
                .collect();
            for (index, ability) in source.trigger_templates() {
                if ability.condition.event()
                    == TriggerCondition::ControlledCreaturesOrGraveyardCardsExiled
                    && self.queue_trigger(source, index)
                {
                    let packet = self.state.pending_trigger_mut();
                    for event in &qualifying {
                        packet.refer_zone_event(event);
                    }
                    packet.exiled_trigger_cards = Some(Box::new(cards.clone()));
                }
            }
        }
    }
    /// Both public-zone departures use the same pre-event battlefield witnesses.
    fn cards_exiled_from_public_zones_triggers(&mut self, events: &[ZoneChange]) {
        if !events.iter().any(|event| {
            event.moved
                && event.was_card
                && event.destination == Zone::Exile
                && matches!(event.before.zone, Zone::Battlefield | Zone::Graveyard)
        }) {
            return;
        }
        let Some(observers) = events
            .iter()
            .find_map(|event| event.graveyard_observers.as_ref())
        else {
            return;
        };
        for source in observers
            .iter()
            .filter(|source| source.printed_abilities_available())
        {
            for (index, ability) in source.trigger_templates() {
                if ability.condition.event()
                    == TriggerCondition::CardsExiledFromBattlefieldOrGraveyard
                    && self.queue_trigger(source, index)
                {
                    let packet = self.state.pending_trigger_mut();
                    for event in events.iter().filter(|event| {
                        event.moved
                            && event.was_card
                            && event.destination == Zone::Exile
                            && matches!(event.before.zone, Zone::Battlefield | Zone::Graveyard)
                    }) {
                        packet.refer_zone_event(event);
                    }
                }
            }
        }
    }
    /// Freeze only when a battlefield observer needs an exile-batch witness.
    pub(super) fn freeze_exile_batch_observers(&self) -> Option<std::sync::Arc<[ObjectView]>> {
        self.state
            .death_sources
            .iter()
            .any(|&id| {
                self.has_trigger(id, |ability| {
                    matches!(
                        ability.condition.event(),
                        TriggerCondition::ControlledCreaturesOrGraveyardCardsExiled
                            | TriggerCondition::CardsExiledFromBattlefieldOrGraveyard
                    )
                })
            })
            .then(|| self.freeze_graveyard_observers())
            .flatten()
    }
    pub(super) fn freeze_graveyard_observers(&self) -> Option<std::sync::Arc<[ObjectView]>> {
        let sources: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(id, o)| {
                o.zone == Zone::Battlefield
                    && self.has_trigger(*id as CardId, |a| {
                        matches!(
                            a.condition.event(),
                            TriggerCondition::CardsLeaveGraveyard
                                | TriggerCondition::CardsLeaveGraveyardKinds(_)
                                | TriggerCondition::CardsExiledFromBattlefieldOrGraveyard
                                | TriggerCondition::CreatureCardLeavesYourGraveyard
                                | TriggerCondition::ControlledCreaturesOrGraveyardCardsExiled
                        )
                    })
            })
            .map(|(id, _)| self.object_view(id as CardId))
            .collect();
        (!sources.is_empty()).then(|| sources.into())
    }
    pub(super) fn graveyard_departure_triggers(
        &mut self,
        events: &[ZoneChange],
        entry_rules: entry_batch_triggers::EntryTriggerRules,
        entry_sources: &[ObjectView],
    ) {
        let Some(observers) = events.iter().find_map(|e| e.graveyard_observers.as_ref()) else {
            return;
        };
        let departed: Vec<_> = events
            .iter()
            .filter(|event| {
                event.moved
                    && event.before.zone == Zone::Graveyard
                    && event.destination != Zone::Graveyard
                    && event.was_card
                    && !entry_rules.suppresses_departure(self, event)
            })
            .collect();
        if departed.is_empty() {
            return;
        }
        for source in observers.iter() {
            let own = departed.iter().copied().filter(|event| {
                event.before.owner == source.controller
                    && (event.destination != Zone::Battlefield
                        || !entry_rules.suppresses_source(source))
            });
            for (index, ability) in source.trigger_templates() {
                match ability.condition.event() {
                    TriggerCondition::CardsLeaveGraveyardKinds(_)
                    | TriggerCondition::CardsLeaveGraveyard => {
                        let kinds = match ability.condition.event() {
                            TriggerCondition::CardsLeaveGraveyardKinds(kinds) => kinds,
                            _ => u16::MAX,
                        };
                        let matching: Vec<_> = own
                            .clone()
                            .filter(|event| event.before.kinds & kinds != 0)
                            .collect();
                        if !matching.is_empty() && self.queue_trigger(source, index) {
                            let packet = self.state.pending_trigger_mut();
                            let mut entrants = Vec::new();
                            for event in matching {
                                packet.refer_zone_event(event);
                                if event.destination == Zone::Battlefield {
                                    entrants.push(event.after);
                                }
                            }
                            if !entrants.is_empty() {
                                self.observe_graveyard_entry(source, &entrants, entry_sources);
                            }
                        }
                    }
                    TriggerCondition::CreatureCardLeavesYourGraveyard => {
                        for event in own.clone().filter(|event| event.before.is_creature()) {
                            // Preserve the original pre-event source and its multiplier
                            // witness; annotate each original before prepare expands it.
                            if self.queue_zone_trigger_from(source, index, event, None)
                                && event.destination == Zone::Battlefield
                            {
                                self.observe_graveyard_entry(source, &[event.after], entry_sources);
                            }
                        }
                    }
                    _ => (),
                }
            }
        }
    }

    // A graveyard departure and the resulting entry are one event. Keep the
    // pre-move observer for the trigger and use the actual entrants for the
    // entry rules. A "one or more" trigger has just one packet for its group.
    fn observe_graveyard_entry(
        &mut self,
        source: &ObjectView,
        entrants: &[ObjectRef],
        entry_sources: &[ObjectView],
    ) {
        let first = self.state.pending_triggers.len() - 1;
        self.add_entry_trigger_multiplicity(source, entrants);
        self.observe_entry_triggers(first, entry_sources);
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// Ordinary from-anywhere triggers inspect the committed new zone, not dying
    /// characteristics or pre-event observers. Tokens never become creature cards.
    pub(super) fn card_arrivals_in_graveyard(&mut self, events: &[ZoneChange]) {
        if self.state.death_sources.is_empty()
            || !events
                .iter()
                .any(|event| event.moved && event.destination == Zone::Graveyard && event.was_card)
        {
            return;
        }
        let sources = self.indexed_trigger_sources(&self.state.death_sources);
        for (source, grant) in sources {
            if source.zone != Zone::Battlefield {
                continue;
            }
            for (index, ability) in source.trigger_templates_from(grant.as_ref()) {
                let owner = Some(source.controller);
                let (kinds, from, per_card, owner) = match ability.condition.event() {
                    TriggerCondition::CreatureCardsEnterYourGraveyard => (1, None, false, owner),
                    TriggerCondition::CreatureCardsEnterAnyGraveyard => (1, None, false, None),
                    TriggerCondition::CreatureCardEntersAnyGraveyardExceptFromBattlefield => {
                        (1, None, true, None)
                    }
                    TriggerCondition::CreatureCardEntersYourGraveyard => (1, None, true, owner),
                    TriggerCondition::CardEntersGraveyard(relation) => (
                        u16::MAX,
                        None,
                        true,
                        match relation {
                            CastRelation::You => owner,
                            CastRelation::Opponent => Some(source.controller.other()),
                            CastRelation::Any => None,
                        },
                    ),
                    TriggerCondition::PermanentCardsEnterYourGraveyard => {
                        (crate::cards::PERMANENT_KINDS, None, false, owner)
                    }
                    TriggerCondition::PermanentCardEntersYourGraveyardFromLibrary => (
                        crate::cards::PERMANENT_KINDS,
                        Some(Zone::Library),
                        true,
                        owner,
                    ),
                    TriggerCondition::CreatureDiesOrCreatureCardEntersGraveyardFromLibrary => {
                        (1, Some(Zone::Library), true, None)
                    }
                    TriggerCondition::LandCardsEnterYourGraveyard => (2, None, false, owner),
                    TriggerCondition::LandCardEntersYourGraveyard => (2, None, true, owner),
                    TriggerCondition::CardsEnterYourGraveyardFromLibrary => {
                        (u16::MAX, Some(Zone::Library), false, owner)
                    }
                    TriggerCondition::LandCardsEnterYourGraveyardFromLibrary => {
                        (2, Some(Zone::Library), false, owner)
                    }
                    _ => continue,
                };
                let exclude_battlefield = ability.condition.event()
                    == TriggerCondition::CreatureCardEntersAnyGraveyardExceptFromBattlefield;
                let matching = self
                    .graveyard_arrivals(events, owner, kinds, from, exclude_battlefield)
                    .collect::<Vec<_>>();
                let width = if per_card { 1 } else { matching.len().max(1) };
                for group in matching.chunks(width) {
                    if !self.queue_trigger_from(&source, index, grant.map(Box::new)) {
                        continue;
                    }
                    if source.additional_creature_death_triggers != 0
                        && events.iter().any(|event| {
                            event.is_creature_death()
                                && event.objects_after().any(|object| group.contains(&object))
                        })
                    {
                        self.add_event_trigger_multiplicity(
                            source.additional_creature_death_triggers,
                        );
                    }
                    self.state
                        .pending_trigger_mut()
                        .refer_objects(group.iter().copied());
                }
            }
        }
    }
    /// Use the post-move identity for each actual library departure. A replacement
    /// to another zone and a later incarnation of the same card do not qualify.
    pub(super) fn self_library_graveyard_triggers(&mut self, events: &[ZoneChange]) {
        for event in events {
            if !event.moved
                || !event.was_card
                || event.before.zone != Zone::Library
                || event.destination != Zone::Graveyard
            {
                continue;
            }
            let card = event.after.card;
            let object = &self.state.objects[card as usize];
            if object.zone != Zone::Graveyard
                || self.object_ref(card) != event.after
                || !object.card.triggers().iter().any(|ability| {
                    ability.condition.event() == TriggerCondition::SelfEntersGraveyardFromLibrary
                })
            {
                continue;
            }
            let source = self.object_view(card);
            for (index, ability) in source.trigger_templates() {
                if ability.condition.event() == TriggerCondition::SelfEntersGraveyardFromLibrary {
                    self.queue_trigger(&source, index);
                }
            }
        }
    }

    fn graveyard_arrivals<'a>(
        &'a self,
        events: &'a [ZoneChange],
        owner: Option<Player>,
        kinds: u16,
        from: Option<Zone>,
        exclude_battlefield: bool,
    ) -> impl Iterator<Item = ObjectRef> + 'a {
        // From-anywhere triggers observe the post-event battlefield. A
        // prohibition source that died simultaneously no longer applies.
        let suppress_deaths = self.creature_death_triggers_suppressed();
        events
            .iter()
            .filter(move |event| {
                event.moved
                    && event.destination == Zone::Graveyard
                    && !(suppress_deaths && event.is_creature_death())
                    && event.before.zone != Zone::Graveyard
                    && from.is_none_or(|zone| event.before.zone == zone)
                    && !(exclude_battlefield && event.before.zone == Zone::Battlefield)
                    && owner.is_none_or(|owner| event.before.owner == owner)
                    && event.was_card
            })
            .flat_map(ZoneChange::objects_after)
            .filter(move |&object| {
                self.object_ref(object.card) == object
                    && self.state.objects[object.card as usize].zone == Zone::Graveyard
                    && (kinds == u16::MAX || self.current_kinds(object.card) & kinds != 0)
            })
    }

    pub(super) fn exile_graveyard_arrival_with_counter(
        &mut self,
        item: &SpellView,
        kind: CounterKind,
    ) {
        let Some(receipt) = item.event_object.as_ref().map(|event| event.object) else {
            return;
        };
        if self.object_ref(receipt.card) != receipt
            || self.state.objects[receipt.card as usize].zone != Zone::Graveyard
        {
            return;
        }
        let events = self.move_objects_raw(&[receipt.card], Zone::Exile);
        for event in &events {
            if event.moved && event.destination == Zone::Exile && event.was_card {
                self.add_counter(event.after.card, kind, 1);
            }
        }
        self.finish_zone_events(&events, &[]);
    }

    pub(super) fn return_graveyard_arrival_batch(&mut self, item: &SpellView, tapped: bool) {
        let Some(event) = &item.event_object else {
            return;
        };
        let arrivals = std::iter::once(event.object).chain(event.semantic_objects.iter().flat_map(
            |objects| {
                objects.iter().filter_map(|source| match source {
                    DamageSourceRef::Object(object) => Some(*object),
                    DamageSourceRef::StackObject { .. } => None,
                })
            },
        ));
        let moves = arrivals
            .filter_map(|reference| {
                let object = self.state.objects.get(reference.card as usize)?;
                (object.zone == Zone::Graveyard
                    && object.owner == item.controller
                    && object.is_card()
                    && self.object_ref(reference.card) == reference
                    && self.current_kinds(reference.card) & crate::cards::PERMANENT_KINDS != 0)
                    .then(|| self.entry_move(reference.card, Zone::Battlefield, tapped))
            })
            .collect();
        self.stage_entries(moves, None);
    }
}
