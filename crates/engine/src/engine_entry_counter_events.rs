//! Counter events qualify recipients, independently of the player placing them.
use super::*;
use crate::cards::AnimationSpec;
use ability_world::CharacteristicWorld as _;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn return_targets_with_counter_events(
        &mut self,
        item: &SpellView,
        amounts: &'static [(CounterKind, u64)],
        origin: Zone,
        tapped: bool,
        after_entry: bool,
    ) {
        let mut moves = self.target_entry_moves(item, origin, tapped);
        for movement in &mut moves {
            if after_entry {
                movement.post_entry_counters = Some((item.controller, amounts));
            } else {
                movement.effect_counters = amounts;
            }
        }
        self.stage_entries(moves, None);
    }

    pub(super) fn graveyard_return_adding_creature_types(
        &self,
        item: &SpellView,
        card: CardId,
        types: &'static [&'static str],
        counter: Option<CounterKind>,
    ) -> entries::EntryMove {
        assert!(
            types
                .iter()
                .all(|subtype| crate::cards::is_creature_type(subtype))
        );
        let source = item
            .source
            .or_rollback("creature type effect source")
            .object;
        let mut movement = self.entry_move(card, Zone::Battlefield, false);
        movement.controller = item.controller;
        movement.return_modification = Some((ReturnKind::AdditionalCreatureTypes(types), source));
        movement.effect_counter = counter.map(|kind| (kind, 1));
        movement
    }

    pub(super) fn return_graveyard_targets_with_characteristics(
        &mut self,
        item: &SpellView,
        addition: crate::cards::CharacteristicAddition,
    ) {
        let source = item
            .source
            .or_rollback("characteristic effect source")
            .object;
        let mut moves = self.target_entry_moves(item, Zone::Graveyard, false);
        for movement in &mut moves {
            movement.return_modification = Some((ReturnKind::Characteristics(addition), source));
        }
        self.stage_entries(moves, None);
    }

    pub(super) fn return_graveyard_targets_with_counter_and_exile_on_exit(
        &mut self,
        item: &SpellView,
        kind: CounterKind,
    ) {
        let mut moves = self.target_entry_moves(item, Zone::Graveyard, false);
        for movement in &mut moves {
            movement.effect_counter = Some((kind, 1));
            movement.exile_on_exit = true;
        }
        self.stage_entries(moves, None);
    }

    pub(super) fn return_graveyard_targets_animated(
        &mut self,
        item: &SpellView,
        animation: &'static AnimationSpec,
        x_counters: Option<CounterKind>,
    ) {
        let amount = u64::from(item.x.unwrap_or(0));
        let mut moves = self.target_entry_moves(item, Zone::Graveyard, false);
        for movement in &mut moves {
            movement.animation = Some(animation);
            movement.effect_counter = x_counters
                .filter(|_| amount != 0)
                .map(|kind| (kind, amount));
        }
        self.stage_entries(moves, None);
    }

    pub(super) fn graveyard_target_entries_with_keywords(
        &self,
        item: &SpellView,
        keywords: Keywords,
        permanent: bool,
    ) -> Vec<entries::EntryMove> {
        let mut moves = self.target_entry_moves(item, Zone::Graveyard, false);
        if let Some(source) = item.source {
            for movement in &mut moves {
                movement.keywords_after = Some((source.object, keywords));
                movement.keywords_after_permanent = permanent;
            }
        }
        moves
    }

    pub(super) fn return_equipment_targets_attached_to_source(&mut self, item: &SpellView) {
        let mut moves = self.target_entry_moves(item, Zone::Graveyard, false);
        for movement in &mut moves {
            movement.attach_equipment_to = item
                .source
                .map(|source| entries::EquipmentAttachment::AsEnters(source.object));
        }
        self.stage_entries(moves, None);
    }

    fn target_entry_moves(
        &self,
        item: &SpellView,
        origin: Zone,
        tapped: bool,
    ) -> Vec<entries::EntryMove> {
        let mut moves = Vec::new();
        let mut seen = linear::IdSet::default();
        for bound in &item.targets {
            if !self.same_target_object(*bound) {
                continue;
            }
            let Target::Card(id) = bound.target else {
                continue;
            };
            if self.state.objects[id as usize].zone != origin
                || !seen.insert(linear::identity(bound.object))
            {
                continue;
            }
            let mut movement = self.entry_move(id, Zone::Battlefield, tapped);
            movement.controller = item.controller;
            moves.push(movement);
        }
        moves
    }

    pub(super) fn controlled_planeswalker_loyalty(&self, controller: Player) -> u64 {
        let query = self.characteristic_query();
        self.state
            .objects
            .iter()
            .enumerate()
            .filter(|&(id, object)| {
                object.zone == Zone::Battlefield
                    && object.controller == controller
                    && object.counters.loyalty != 0
                    && query.kinds(id as CardId) & crate::cards::PLANESWALKER_KIND != 0
            })
            .try_fold(0u64, |sum, (_, object)| {
                sum.checked_add(object.counters.loyalty)
            })
            .capacity("entry loyalty total exhausted")
    }

    pub(super) fn placed_planeswalker_loyalty<'a>(
        &self,
        placements: impl Iterator<Item = (ObjectRef, &'a Counters, Player)>,
    ) -> [u128; 2] {
        let mut totals = [0u128; 2];
        let query = self.characteristic_query();
        for (recipient, amount, _) in placements {
            let permanent = &self.state.objects[recipient.card as usize];
            if amount.loyalty != 0
                && permanent.zone == Zone::Battlefield
                && permanent.generation == recipient.generation
                && query.kinds(recipient.card) & crate::cards::PLANESWALKER_KIND != 0
            {
                let total = &mut totals[permanent.controller.index()];
                *total = total
                    .checked_add(u128::from(amount.loyalty))
                    .capacity("placed loyalty total exhausted");
            }
        }
        totals
    }

    pub(super) fn self_loyalty_counters_removed(&mut self, object: ObjectRef, amount: u64) {
        if amount == 0
            || !self.on_battlefield(object.card)
            || self.object_ref(object.card) != object
            || !self.has_trigger(object.card, |ability| {
                ability.condition.event() == TriggerCondition::SelfLoyaltyCountersRemoved
            })
        {
            return;
        }
        let source = self.object_view(object.card);
        for (index, ability) in source.trigger_templates() {
            if ability.condition.event() == TriggerCondition::SelfLoyaltyCountersRemoved
                && self.queue_trigger(&source, index)
            {
                self.state
                    .pending_trigger_mut()
                    .set_event_object(EventObjectView {
                        object,
                        facts: EventObjectFacts::CountersRemoved { amount },
                        semantic_objects: None,
                        conniver_creature: None,
                        subtype_lki: None,
                    });
            }
        }
    }

    /// An event is first for an exact recipient, regardless of kind, controller,
    /// creature status, placing player, or whether an observer existed earlier.
    /// Entry commits already recorded their fresh incarnation before ETB facts.
    pub(super) fn controlled_creature_counter_events<'a>(
        &mut self,
        placements: impl Iterator<Item = (ObjectRef, &'a Counters, Player)> + Clone,
        fresh_entry: bool,
    ) {
        if !self.state.counter_sources.iter().any(|&id| {
            self.has_trigger(id, |ability| {
                matches!(
                    ability.condition.event(),
                    TriggerCondition::ControlledCreatureCountersPlaced { .. }
                        | TriggerCondition::ControlledCreatureCounterPlaced(_)
                        | TriggerCondition::OtherControlledCreatureCounterPlaced(_)
                )
            })
        }) {
            return;
        }
        let mut recipients = Vec::new();
        for (object, amounts, _) in placements.clone() {
            if amounts.has_any()
                && self.on_battlefield(object.card)
                && self.object_ref(object.card) == object
                && !recipients.iter().any(|(prior, _)| *prior == object)
            {
                let first = fresh_entry
                    || !counter_placement_history::any_player_placed(
                        &self.state.counter_placement_history,
                        object,
                    );
                recipients.push((object, first));
            }
        }
        // Commit all history before any observer can queue a recursive event.
        for (object, amounts, player) in placements.clone() {
            if amounts.has_any()
                && self.on_battlefield(object.card)
                && self.object_ref(object.card) == object
            {
                self.record_counter_placement(
                    object,
                    player,
                    amounts.plus_one > 0,
                    amounts.lore > 0,
                );
            }
        }
        let sources: Vec<_> = self
            .state
            .counter_sources
            .iter()
            .copied()
            .map(|id| self.object_view(id))
            .collect();
        for (object, first) in recipients {
            let recipient = self.object_view(object.card);
            if !recipient.is_creature() {
                continue;
            }
            let recipient_placements = std::cell::LazyCell::new(|| {
                placements
                    .clone()
                    .filter(|(affected, _, _)| *affected == object)
                    .map(|(_, counters, _)| counters)
                    .collect::<Vec<_>>()
            });
            for source in &sources {
                if source.controller != recipient.controller {
                    continue;
                }
                for (index, ability) in source.trigger_templates() {
                    let amount = match ability.condition.event() {
                        TriggerCondition::ControlledCreatureCountersPlaced { first_only }
                            if !first_only || first =>
                        {
                            None
                        }
                        condition @ (TriggerCondition::ControlledCreatureCounterPlaced(kind)
                        | TriggerCondition::OtherControlledCreatureCounterPlaced(
                            kind,
                        )) => {
                            if source.reference == object
                                && matches!(
                                    condition,
                                    TriggerCondition::OtherControlledCreatureCounterPlaced(_)
                                )
                            {
                                continue;
                            }
                            let amount = recipient_placements
                                .iter()
                                .map(|counters| u128::from(counters.get(kind)))
                                .sum::<u128>();
                            if amount == 0 {
                                continue;
                            }
                            Some(amount)
                        }
                        _ => continue,
                    };
                    if self.queue_trigger(source, index) {
                        // This is an untargeted event-bound exact recipient. The
                        // historical first qualification is never rechecked.
                        let trigger = self.state.pending_trigger_mut();
                        trigger.entering_object = Some(object);
                        if let Some(amount) = amount {
                            trigger.set_event_object(EventObjectView {
                                object,
                                facts: EventObjectFacts::CounterPlacementGroup { amount },
                                semantic_objects: None,
                                conniver_creature: None,
                                subtype_lki: None,
                            });
                        }
                    }
                }
            }
        }
    }
}
